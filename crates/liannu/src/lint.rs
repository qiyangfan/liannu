//! lint 的纯文本预处理与统一分析入口。

use crate::dialect::Dialect;

pub(crate) fn analyze(
    engine: &crate::Engine,
    sql: &str,
    policy: &crate::Policy,
    catalog: Option<&crate::catalog::Catalog>,
    options: &crate::advisory::AdvisoryOptions,
) -> crate::Analysis {
    let (lint_sql, notices) = preprocess_lint_sql(sql, engine.dialect());
    let mut analysis = engine.analyze_with_options(&lint_sql, policy, catalog, options);
    for notice in notices {
        let (rule, message) = match notice.kind {
            LintNoticeKind::RoutineBody => ("LINT.001", "procedure body was not audited"),
            LintNoticeKind::MysqlDelimiterIgnored => (
                "LINT.002",
                "DELIMITER is a MySQL client directive and was ignored for this dialect",
            ),
        };
        let start = lint_position(sql, notice.offset);
        let end = lint_position(sql, (notice.offset + 1).min(sql.len()));
        analysis
            .advisory
            .advisories
            .push(crate::advisory::Advisory {
                rule,
                level: crate::advisory::AdvisoryLevel::Hint,
                message: message.to_string(),
                statement: notice.statement,
                location: Some(crate::Span { start, end }),
                params: std::collections::BTreeMap::new(),
                suggestion: None,
                fix: None,
            });
    }
    analysis
}

fn preprocess_lint_sql(sql: &str, dialect: Dialect) -> (String, Vec<LintNotice>) {
    // 引号内的反斜杠转义跟随方言事实位（lex.backslash_escapes）：Postgres 族
    // standard_conforming_strings 下反斜杠是字面量，不该跳过下一字符——曾经两个
    // 扫描器都硬编码「反斜杠转义、反引号除外」，与规范扫描器（parse::depth
    // 消费同一事实位）口径分叉（评审 2026-12-27 C-7）。
    let allow_backslash = dialect.pack().lex.backslash_escapes;
    let bytes = sql.as_bytes();
    let mut output = bytes.to_vec();
    let mut notices = Vec::new();
    let mut delimiter = b";".to_vec();
    let mut statement_start = 0;
    let mut statement = 1;
    let mut line_start = 0;
    let mut index = 0;
    let mut quote = None;
    let mut block_comment = false;
    let mut line_comment = false;

    while index < bytes.len() {
        if index == line_start && quote.is_none() && !block_comment && !line_comment {
            let mut line_end = line_start;
            while line_end < bytes.len() && bytes[line_end] != b'\n' {
                line_end += 1;
            }
            let line = &bytes[line_start..line_end];
            if lint_prefix_is_trivia(&bytes[statement_start..line_start]) {
                if let Some(next_delimiter) = parse_delimiter_directive(line) {
                    // DELIMITER 指令只属于把它当语法的方言（能力位）；其余方言
                    // 该行是普通标识符误用，保留原文并出提示。
                    if !dialect.pack().client_delimiter_directive {
                        notices.push(LintNotice {
                            kind: LintNoticeKind::MysqlDelimiterIgnored,
                            offset: line_start,
                            statement,
                        });
                    } else {
                        delimiter = next_delimiter;
                    }
                    for byte in &mut output[line_start..line_end] {
                        if !matches!(*byte, b'\r' | b'\n') {
                            *byte = b' ';
                        }
                    }
                    statement_start =
                        (line_end + usize::from(line_end < bytes.len())).min(bytes.len());
                    index = statement_start;
                    line_start = statement_start;
                    continue;
                }
            }
        }

        let byte = bytes[index];
        if line_comment {
            if byte == b'\n' {
                line_comment = false;
                line_start = index + 1;
            }
            index += 1;
            continue;
        }
        if block_comment {
            if byte == b'*' && bytes.get(index + 1) == Some(&b'/') {
                block_comment = false;
                index += 2;
            } else {
                if byte == b'\n' {
                    line_start = index + 1;
                }
                index += 1;
            }
            continue;
        }
        if let Some(active_quote) = quote {
            if allow_backslash && byte == b'\\' && active_quote != b'`' {
                if bytes.get(index + 1) == Some(&b'\n') {
                    line_start = index + 2;
                }
                index = (index + 2).min(bytes.len());
            } else if byte == active_quote {
                if bytes.get(index + 1) == Some(&active_quote) {
                    index += 2;
                } else {
                    quote = None;
                    index += 1;
                }
            } else {
                if byte == b'\n' {
                    line_start = index + 1;
                }
                index += 1;
            }
            continue;
        }

        if byte == b'-' && bytes.get(index + 1) == Some(&b'-') {
            line_comment = true;
            index += 2;
            continue;
        }
        if byte == b'#' {
            line_comment = true;
            index += 1;
            continue;
        }
        if byte == b'/' && bytes.get(index + 1) == Some(&b'*') {
            block_comment = true;
            index += 2;
            continue;
        }
        if matches!(byte, b'\'' | b'"' | b'`') {
            quote = Some(byte);
            index += 1;
            continue;
        }
        if !delimiter.is_empty() && bytes[index..].starts_with(&delimiter) {
            let end = index + delimiter.len();
            // 自定义分隔符替换是 DELIMITER 指令的后续语义，同一能力位管辖。
            if dialect.pack().client_delimiter_directive {
                if let Some(routine_offset) =
                    create_routine_type_offset(&bytes[statement_start..index], allow_backslash)
                {
                    notices.push(LintNotice {
                        kind: LintNoticeKind::RoutineBody,
                        offset: statement_start + routine_offset,
                        statement,
                    });
                    mask_sql_range(&mut output, statement_start, end);
                    let placeholder_start = statement_start + routine_offset;
                    output[placeholder_start..placeholder_start + 8].copy_from_slice(b"SELECT 1");
                    output[index] = b';';
                } else if delimiter.as_slice() != b";" {
                    output[index] = b';';
                    for byte in &mut output[index + 1..end] {
                        *byte = b' ';
                    }
                }
            }
            statement_start = end;
            statement += 1;
            index = end;
            continue;
        }
        if byte == b'\n' {
            line_start = index + 1;
        }
        index += 1;
    }

    (
        String::from_utf8(output).expect("masking preserves UTF-8"),
        notices,
    )
}

fn lint_prefix_is_trivia(bytes: &[u8]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_whitespace() {
            index += 1;
        } else if bytes[index] == b'#'
            || (bytes[index] == b'-' && bytes.get(index + 1) == Some(&b'-'))
        {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
        } else if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'*') {
            index += 2;
            while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/') {
                index += 1;
            }
            if index + 1 == bytes.len() {
                return false;
            }
            index += 2;
        } else {
            return false;
        }
    }
    true
}

fn parse_delimiter_directive(line: &[u8]) -> Option<Vec<u8>> {
    let start = line.iter().position(|byte| !byte.is_ascii_whitespace())?;
    let trimmed = &line[start..];
    let word = b"DELIMITER";
    if trimmed.len() <= word.len()
        || !trimmed[..word.len()].eq_ignore_ascii_case(word)
        || !trimmed[word.len()].is_ascii_whitespace()
    {
        return None;
    }
    let value = trimmed[word.len()..]
        .split(|byte| byte.is_ascii_whitespace())
        .find(|value| !value.is_empty())?;
    Some(value.to_vec())
}

fn create_routine_type_offset(statement: &[u8], allow_backslash: bool) -> Option<usize> {
    let mut index = 0;
    let mut words = 0;
    loop {
        while index < statement.len() {
            let byte = statement[index];
            if matches!(byte, b'\'' | b'"' | b'`') {
                let quote = byte;
                index += 1;
                while index < statement.len() {
                    if allow_backslash && statement[index] == b'\\' && quote != b'`' {
                        index = (index + 2).min(statement.len());
                    } else if statement[index] == quote {
                        if statement.get(index + 1) == Some(&quote) {
                            index += 2;
                        } else {
                            index += 1;
                            break;
                        }
                    } else {
                        index += 1;
                    }
                }
            } else if byte.is_ascii_whitespace() || !byte.is_ascii_alphanumeric() {
                if byte == b'/' && statement.get(index + 1) == Some(&b'*') {
                    index += 2;
                    while index + 1 < statement.len()
                        && !(statement[index] == b'*' && statement[index + 1] == b'/')
                    {
                        index += 1;
                    }
                    index = (index + 2).min(statement.len());
                } else if byte == b'#' || (byte == b'-' && statement.get(index + 1) == Some(&b'-'))
                {
                    while index < statement.len() && statement[index] != b'\n' {
                        index += 1;
                    }
                } else {
                    index += 1;
                }
            } else {
                break;
            }
        }
        if index >= statement.len() {
            return None;
        }
        let start = index;
        while index < statement.len()
            && (statement[index].is_ascii_alphanumeric() || matches!(statement[index], b'_' | b'$'))
        {
            index += 1;
        }
        if index == start {
            return None;
        }
        let word = &statement[start..index];
        if words == 0 && !word.eq_ignore_ascii_case(b"CREATE") {
            return None;
        }
        if words > 0
            && [b"PROCEDURE".as_slice(), b"FUNCTION", b"TRIGGER"]
                .iter()
                .any(|kind| word.eq_ignore_ascii_case(kind))
        {
            return Some(start);
        }
        if words > 0
            && [
                b"TABLE".as_slice(),
                b"VIEW",
                b"INDEX",
                b"DATABASE",
                b"SCHEMA",
                b"EVENT",
            ]
            .iter()
            .any(|kind| word.eq_ignore_ascii_case(kind))
        {
            return None;
        }
        words += 1;
        if words > 48 {
            return None;
        }
    }
}

fn mask_sql_range(output: &mut [u8], start: usize, end: usize) {
    for byte in &mut output[start..end] {
        if !matches!(*byte, b'\r' | b'\n') {
            *byte = b' ';
        }
    }
}

fn lint_position(sql: &str, offset: usize) -> crate::Position {
    let prefix = &sql[..offset];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap_or(prefix).chars().count() + 1;
    crate::Position {
        line,
        column,
        offset,
    }
}

#[derive(Clone, Copy)]
enum LintNoticeKind {
    RoutineBody,
    MysqlDelimiterIgnored,
}

struct LintNotice {
    kind: LintNoticeKind,
    offset: usize,
    statement: usize,
}
