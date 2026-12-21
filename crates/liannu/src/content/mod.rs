//! 内容候选校验器（029；content-scan 规格「个人信息只报线索」）：手机号号段
//! 与边界、身份证日期与校验位、银行卡 Luhn、邮箱结构。全部纯函数、线性
//! 时间、零正则依赖（红线 1；ADR-0023）。
//!
//! 分级口径（实现前按规格定级）：校验通过的命中报为线索（手机号 / 身份证 /
//! 银行卡警告，邮箱提示），校验不通过的降级为不报——校验位错一位、号段不对、
//! 结构不完整都算校验不通过。级别挂在 CNT.006-009 的规则元数据上，不在校验
//! 器里重复。

/// 候选类别（params.category 的取值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PiiCategory {
    Phone,
    IdCard,
    BankCard,
    Email,
}

impl PiiCategory {
    /// 对应的内容扫描规则编号（级别由规则元数据定）。
    pub fn rule_id(self) -> &'static str {
        match self {
            PiiCategory::Phone => "CNT.006",
            PiiCategory::IdCard => "CNT.007",
            PiiCategory::BankCard => "CNT.008",
            PiiCategory::Email => "CNT.009",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            PiiCategory::Phone => "phone",
            PiiCategory::IdCard => "id_card",
            PiiCategory::BankCard => "bank_card",
            PiiCategory::Email => "email",
        }
    }
}

/// 校验过的候选：类别 + 原文位置（字节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PiiCandidate {
    pub category: PiiCategory,
    pub start: usize,
    pub len: usize,
}

/// 扫描候选（线性时间）：先数字串（手机号 / 身份证 / 银行卡），再邮箱。
pub(crate) fn scan_candidates(sql: &str) -> Vec<PiiCandidate> {
    let bytes = sql.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                // 边界：候选数字串的前后不得还是数字（长串截断不算号）
                let left_ok = start == 0 || !bytes[start - 1].is_ascii_digit();
                let right_ok = i == bytes.len() || !bytes[i].is_ascii_digit();
                if left_ok && right_ok {
                    // 17 位数字后随校验位 X/x：GB 11643 余 2 的合法形态。
                    // X 是身份证专属记号（卡号不跟字母），该形态只按身份证
                    // 判——校验不过不落银行卡臂；X 之后不得还是字母数字
                    // （避免把更长的记号撕出候选）。
                    let id_x = i - start == 17
                        && i < bytes.len()
                        && bytes[i].eq_ignore_ascii_case(&b'X')
                        && (i + 1 == bytes.len() || !bytes[i + 1].is_ascii_alphanumeric());
                    if id_x {
                        if is_valid_id_card(&sql[start..=i]) {
                            out.push(PiiCandidate {
                                category: PiiCategory::IdCard,
                                start,
                                len: 18,
                            });
                        }
                    } else if let Some(c) = classify_digits(&sql[start..i], start) {
                        out.push(c);
                    }
                }
            }
            _ => {
                // 邮箱：找到 '@' 后向前向后取结构段
                if bytes[i] == b'@' {
                    if let Some(c) = email_candidate(sql, bytes, i) {
                        out.push(c);
                    }
                }
                i += 1;
            }
        }
    }
    out
}

/// 数字串分类：11 位走手机号（号段）；18 位先身份证（日期+校验位），不过
/// 则再按银行卡形态判（18 位银联卡存在）；13-19 位走银行卡。各类别以自己
/// 的校验为准，不过不按该类别报；17 位+校验位 X 的身份证形态由扫描器先行
/// 处理（X 是身份证专属记号，不进这里）。
fn classify_digits(digits: &str, start: usize) -> Option<PiiCandidate> {
    match digits.len() {
        11 if is_mainland_phone(digits) => Some(PiiCandidate {
            category: PiiCategory::Phone,
            start,
            len: 11,
        }),
        18 if is_valid_id_card(digits) => Some(PiiCandidate {
            category: PiiCategory::IdCard,
            start,
            len: 18,
        }),
        13..=19 if is_luhn_valid(digits) => Some(PiiCandidate {
            category: PiiCategory::BankCard,
            start,
            len: digits.len(),
        }),
        _ => None,
    }
}

/// 大陆手机号：首位 1，第二位 3-9（号段），恰好 11 位（边界由调用方保证）。
fn is_mainland_phone(digits: &str) -> bool {
    let bytes = digits.as_bytes();
    bytes[0] == b'1' && (b'3'..=b'9').contains(&bytes[1])
}

/// 身份证：17 位数字 + 校验位（数字或 X，大小写均可）；出生日期合法；校验位按
/// mod-11-2 加权算法（权重 7 9 10 5 8 4 2 1 6 3 7 9 10 5 8 4 2）。
fn is_valid_id_card(digits: &str) -> bool {
    let bytes = digits.as_bytes();
    if bytes[..17].iter().any(|c| !c.is_ascii_digit()) {
        return false;
    }
    if !matches!(bytes[17], b'0'..=b'9' | b'X' | b'x') {
        return false;
    }
    // 出生日期合法（日历语义：月 1-12、日在当月天数内；闰年含 2 月 29）
    let year: u32 = digits[6..10].parse().unwrap_or(0);
    let month: u32 = digits[10..12].parse().unwrap_or(0);
    let day: u32 = digits[12..14].parse().unwrap_or(0);
    if !(1900..=2100).contains(&year) || !(1..=12).contains(&month) {
        return false;
    }
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => 0,
    };
    if day == 0 || day > max_day {
        return false;
    }
    // 校验位（GB 11643 mod-11-2：余数查表得校验字符）
    let weights = [7u32, 9, 10, 5, 8, 4, 2, 1, 6, 3, 7, 9, 10, 5, 8, 4, 2];
    let sum: u32 = (0..17).map(|i| (bytes[i] - b'0') as u32 * weights[i]).sum();
    let expected = match sum % 11 {
        0 => b'1',
        1 => b'0',
        2 => b'X',
        r => b'0' + (12 - r) as u8,
    };
    bytes[17].to_ascii_uppercase() == expected
}

/// 银行卡：Luhn 校验位（从右起偶数位翻倍、按位求和、总和模 10 为零）。
fn is_luhn_valid(digits: &str) -> bool {
    let bytes = digits.as_bytes();
    let mut sum = 0u32;
    for (idx, c) in bytes.iter().rev().enumerate() {
        let mut d = (*c - b'0') as u32;
        if idx % 2 == 1 {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
    }
    sum.is_multiple_of(10)
}

/// 邮箱结构：local@domain.tld——local 是字母数字与 ._%+- 的组合（不得起止于
/// 点）；domain 是字母数字连字符的点段，末段 TLD 至少两个字母。全 ASCII，
/// 手写扫描（零正则）。
fn email_candidate(sql: &str, bytes: &[u8], at: usize) -> Option<PiiCandidate> {
    let is_local =
        |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'%' | b'+' | b'-');
    let is_domain = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c == b'.';
    // local：从 @ 向前收，遇非 local 字符停；不得空、不得起止于点
    let mut local_start = at;
    while local_start > 0 && is_local(bytes[local_start - 1]) {
        local_start -= 1;
    }
    if local_start == at
        || bytes[local_start] == b'.'
        || bytes[at - 1] == b'.'
        || !bytes[local_start..at]
            .iter()
            .any(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }
    // domain：从 @ 向后收，最后一段（TLD）至少两个字母
    let mut i = at + 1;
    let domain_start = i;
    while i < bytes.len() && is_domain(bytes[i]) {
        i += 1;
    }
    let domain = &sql[domain_start..i];
    let tld = domain.rsplit('.').next().unwrap_or("");
    if tld.len() < 2 || !tld.bytes().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    // 点段不得有空段：首标为空（.com）、连续点、以点结尾都算结构不完整
    if !domain.contains('.') || domain.split('.').any(|s| s.is_empty()) {
        return None;
    }
    Some(PiiCandidate {
        category: PiiCategory::Email,
        start: local_start,
        len: i - local_start,
    })
}

// 测试与规则同一个文件（语料先行：正反例含边界）
#[cfg(test)]
mod tests {
    use super::*;

    fn categories(sql: &str) -> Vec<PiiCategory> {
        scan_candidates(sql)
            .into_iter()
            .map(|c| c.category)
            .collect()
    }

    #[test]
    fn phone_prefix_and_boundary() {
        // 正例：号段 138 / 159 / 186
        assert_eq!(categories("'13812345678'"), vec![PiiCategory::Phone]);
        assert_eq!(categories("'15912345678'"), vec![PiiCategory::Phone]);
        assert_eq!(categories("'18612345678'"), vec![PiiCategory::Phone]);
        // 反例：号段不对（第二位 2）与 10 位、12 位边界
        assert_eq!(categories("12345678901"), Vec::<PiiCategory>::new());
        assert_eq!(categories("'1381234567'"), Vec::<PiiCategory>::new());
        assert_eq!(categories("'138123456789'"), Vec::<PiiCategory>::new());
        // 长数字串截断不算（边界：候选前后不得还是数字）
        assert_eq!(categories("113812345678"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn id_card_date_and_checksum() {
        // 正例：日期合法且校验位对
        assert_eq!(categories("110101199003077758"), vec![PiiCategory::IdCard]);
        // 反例：校验位错一位
        assert_eq!(categories("110101199003077759"), Vec::<PiiCategory>::new());
        // 反例：出生日期非法（13 月）
        assert_eq!(categories("11010119901307775X"), Vec::<PiiCategory>::new());
        // 反例：闰年 2 月 30 日
        assert_eq!(categories("11010120000230775X"), Vec::<PiiCategory>::new());
        // X 校验位（GB 11643 余 2 的合法形态）：按身份证报，小写 x 同收
        assert_eq!(categories("11010119900307002X"), vec![PiiCategory::IdCard]);
        assert_eq!(categories("11010119900307002x"), vec![PiiCategory::IdCard]);
        // X 形态校验不过（158%11=4→'8'≠'X'）：不报，也不落银行卡臂（X 是
        // 身份证专属记号）
        assert_eq!(categories("11010119900307003X"), Vec::<PiiCategory>::new());
        // X 之后还是字母数字：不是干净候选（边界）
        assert_eq!(categories("11010119900307002Xy"), Vec::<PiiCategory>::new());
        // 17 位 / 19 位边界
        assert_eq!(categories("11010119900307775"), Vec::<PiiCategory>::new());
        assert_eq!(categories("1101011990030777581"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn bank_card_luhn() {
        // 正例：Luhn 通过
        assert_eq!(categories("4111111111111111"), vec![PiiCategory::BankCard]);
        // 反例：校验位错一位（规格场景）
        assert_eq!(categories("4111111111111112"), Vec::<PiiCategory>::new());
        // 16 位以内长度边界（12 位：长度不足不报）
        assert_eq!(categories("411111111111"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn email_structure() {
        // 正例（规格场景）
        assert_eq!(categories("'a@example.com'"), vec![PiiCategory::Email]);
        assert_eq!(
            categories("'first.last+tag@sub.example.cn'"),
            vec![PiiCategory::Email]
        );
        // 反例：无 TLD 点、TLD 过短、local 起点为点
        assert_eq!(categories("'a@example'"), Vec::<PiiCategory>::new());
        assert_eq!(categories("'a@example.c'"), Vec::<PiiCategory>::new());
        assert_eq!(categories("'.a@example.com'"), Vec::<PiiCategory>::new());
        assert_eq!(categories("'@example.com'"), Vec::<PiiCategory>::new());
        // 反例：域名首标空段（.com / .example.com 都是假阳性形态）
        assert_eq!(categories("'u@.com'"), Vec::<PiiCategory>::new());
        assert_eq!(categories("'u@.example.com'"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn mixed_and_non_overlapping() {
        // 一条语句里多类并存
        let cats = categories(
            "SELECT * FROM users WHERE phone = '13812345678' AND email = 'a@example.com'",
        );
        assert_eq!(cats, vec![PiiCategory::Phone, PiiCategory::Email]);
        // 18 位身份证优先于银行卡形态（校验过的身份证不再判银行卡）
        assert_eq!(categories("110101199003077758"), vec![PiiCategory::IdCard]);
    }

    #[test]
    fn no_regex_dependency_in_content_module() {
        // content/ 模块零正则的静态检查门禁（029 任务 2.2）：实现段不得
        // 出现正则引用（测试段的断言文本不参与）
        let src = include_str!("mod.rs");
        let implementation = src
            .split("#[cfg(test)]")
            .next()
            .expect("implementation part");
        assert!(
            !implementation.to_lowercase().contains("regex"),
            "content 模块实现段不得引用正则"
        );
    }

    // ── 变异补漏（夜批 2026-12-20）：身份证日期边界簇 ──────────────────

    #[test]
    fn id_card_year_above_upper_bound_rejected() {
        // 杀 content/mod.rs:144:39（`||` → `&&`：只拒「年越界且月越界」双越界；
        // 月越界侧经 `_ => 0` 臂照样死，年越界+月合法是唯一可区分缝）。
        // 2190 > 2100、月 03 日 07；校验位 mod-11-2：和 240 → 余 9 → '3'。
        // 原版：年越界拒 → 空；变异：日期校验放行、校验位过 → 报 IdCard。
        assert_eq!(categories("110101219003077753"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn id_card_feb29_in_leap_century_year_accepted() {
        // 杀 content/mod.rs:147:69（`||` → `&&` 使 2000 年（400 规则）不闰，
        // 2 月 29 一律非法）。校验位：和 206 → 余 8 → '4'。
        // 原版：报 [IdCard]；变异：日期校验失败 → 落银行卡臂（此处 Luhn 和 41，
        // 非 0 mod 10）→ 报空。精确向量断言兼防兜底误报。
        assert_eq!(categories("110101200002297754"), vec![PiiCategory::IdCard]);
    }

    #[test]
    fn id_card_thirty_day_month_accepted() {
        // 杀 content/mod.rs:150:9（删 `4 | 6 | 9 | 11` 臂后 30 天月落 `_ => 0`，
        // 4/6/9/11 月全灭）。4 月 07 日；校验位：和 255 → 余 2 → 'X'。
        // 原版：报 [IdCard]；变异：day 7 > max_day 0 → 报空。
        assert_eq!(categories("11010119900407775X"), vec![PiiCategory::IdCard]);
    }

    #[test]
    fn id_card_day_beyond_month_max_rejected() {
        // 杀 content/mod.rs:160:24（`>` → `==`：只拦 day==max_day）。4 月 31 日；
        // 校验位同上 'X'（和 255）。原版：31 > 30 拒 → 空；变异：31 == 30 假
        // → 放行报 IdCard。
        assert_eq!(categories("11010119900431775X"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn id_card_last_day_of_month_accepted() {
        // 兼杀 content/mod.rs:160:24 的两个变体（`>` → `>=`，且 `==` 同杀）：
        // day==max_day 的合法边界被误拦。1 月 31 日；校验位：和 228 → 余 8 → '4'。
        // 原版：报 [IdCard]；两个变异都把 31 拦下 → 报空。
        assert_eq!(categories("110101199001317754"), vec![PiiCategory::IdCard]);
    }

    // ── 变异补漏：Luhn 翻倍溢出与邮箱结构簇 ────────────────────────────

    #[test]
    fn luhn_doubled_digit_overflow_subtracts_nine() {
        // 杀 content/mod.rs:184:19（`-=` → `/=`：d/9 整除）。现有正例
        // 4111111111111111 的翻倍位全为 1→2、从不溢出，两法同判故幸存；
        // 6111111111111116 首尾 6 翻倍成 12：原版 12-9=3 → 和 30 ≡ 0 报
        // [BankCard]；变异 12/9=1 → 和 28 → 拒。
        assert_eq!(categories("6111111111111116"), vec![PiiCategory::BankCard]);
    }

    #[test]
    fn email_candidate_scans_local_to_string_start() {
        // 兼杀 content/mod.rs:201:23 与 216:13（一条裸串双杀两边界）。
        // 裸串起头：local 向前收抵达 0、domain 向后扫到串尾，原版报 [Email]。
        // 201:23（`local_start > 0` → `>= 0`）：local_start=0 时 bytes[-1] 下溢
        // panic（debug）；216:13（`i < len` → `<=`）：domain 扫完 i=len 时
        // bytes[len] 越界 panic。现有用例全带引号护住、两处从未抵达，故幸存。
        assert_eq!(categories("a@example.com"), vec![PiiCategory::Email]);
    }

    #[test]
    fn email_local_trailing_dot_rejected() {
        // 兼杀 content/mod.rs:206:21 的两个变体（`at-1` → `at+1` / `at/1`：
        // 尾点检查挪位或恒假失效）与 207:9（`||` → `&&`：成 a||b||(c&&d)，
        // 单臂真即应拒的输入全漏）。local "ab." 止于点：原版臂 c 真 → 拒（空）；
        // at+1 处是 'e'、at 处是 '@'、c&&d = true&&false = false → 三个变异都
        // 放行报 Email。（分诊报告的第二形态 '+-.@example.com' 经核算 c、d 同真，
        // 变异同拒、不可区分，已弃用。）
        assert_eq!(categories("'ab.@example.com'"), Vec::<PiiCategory>::new());
    }

    #[test]
    fn email_candidate_reports_exact_span() {
        // 兼杀 content/mod.rs:231:16 的两个变体（len 的 `i - local_start` →
        // `i + local_start` / `i / local_start`）。start/len 是 CNT 定位与脱敏
        // 切分的依据，现测只看类别故幸存。'a@example.com'：domain 扫完 i=14、
        // local_start=1 → len 13；变异得 15 / 14，逐字段精确断言双杀。
        assert_eq!(
            scan_candidates("'a@example.com'"),
            vec![PiiCandidate {
                category: PiiCategory::Email,
                start: 1,
                len: 13,
            }]
        );
    }
}
