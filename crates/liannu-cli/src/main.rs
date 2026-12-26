//! 连弩命令行二进制：参数与标准输入 → 库函数 run → 退出码。

// 进程生命周期归入口 crate（零 IO 清单的豁免与 lib.rs 同理）。
#![allow(clippy::disallowed_methods)]

use std::io::{IsTerminal, Read};

use clap::Parser;
use liannu_cli::{read_bounded_bytes, run, Cli, CliInput};

fn main() {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };
    // 只在命令需要且 stdin 非交互时读取，避免无输入命令等待终端 EOF。
    let needs_stdin = cli.needs_stdin() && !std::io::stdin().is_terminal();
    let input_limit = cli.stdin_limit();
    let mut stdin = String::new();
    if needs_stdin {
        let mut source = std::io::stdin();
        let read_result = if let Some(limit) = input_limit {
            read_bounded_bytes(&mut source, limit).map(|text| stdin = text)
        } else {
            source.read_to_string(&mut stdin).map(|_| ())
        };
        // 读失败不静默吞掉（评审发现 E-P3-21）：报错并走用法错误退出码
        if let Err(e) = read_result {
            eprintln!("error: cannot read standard input: {e}");
            std::process::exit(2);
        }
    }
    let input = CliInput {
        command: cli.command,
        stdin,
    };
    let code = run(&input, &mut std::io::stdout(), &mut std::io::stderr());
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use liannu_cli::Cli;

    #[test]
    fn stdin_uses_declared_or_default_limits() {
        let default = Cli::try_parse_from([
            "liannu",
            "redis",
            "--product",
            "Redis",
            "--declared-version",
            "8.12",
        ])
        .expect("parse default model command");
        assert_eq!(
            default.stdin_limit(),
            Some(liannu::redis::DEFAULT_MAX_INPUT_BYTES)
        );

        let custom = Cli::try_parse_from([
            "liannu",
            "mongo",
            "--product",
            "MongoDB",
            "--declared-version",
            "9.0",
            "--max-input-bytes",
            "7",
        ])
        .expect("parse custom model command");
        assert_eq!(custom.stdin_limit(), Some(7));

        let memcached = Cli::try_parse_from([
            "liannu",
            "memcached",
            "--product",
            "Memcached",
            "--declared-version",
            "1.6.47",
        ])
        .expect("parse Memcached command");
        assert!(memcached.needs_stdin());
        assert_eq!(
            memcached.stdin_limit(),
            Some(liannu::memcached::DEFAULT_MAX_INPUT_BYTES)
        );

        // SQL 语句输入与引擎 max_length 门同源；catalog DDL 摄入不受限。
        let check = Cli::try_parse_from(["liannu", "check", "--dialect", "postgres"])
            .expect("parse check command");
        assert_eq!(
            check.stdin_limit(),
            Some(liannu::EngineOptions::DEFAULT_MAX_LENGTH)
        );
        let custom_check = Cli::try_parse_from([
            "liannu",
            "check",
            "--dialect",
            "postgres",
            "--max-length",
            "7",
        ])
        .expect("parse custom-length check command");
        assert_eq!(custom_check.stdin_limit(), Some(7));
        let lint =
            Cli::try_parse_from(["liannu", "lint", "--dialect", "postgres"]).expect("parse lint");
        assert_eq!(
            lint.stdin_limit(),
            Some(liannu::EngineOptions::DEFAULT_MAX_LENGTH)
        );
        let catalog = Cli::try_parse_from(["liannu", "catalog", "--dialect", "postgres"])
            .expect("parse catalog command");
        assert!(catalog.needs_stdin());
        assert_eq!(catalog.stdin_limit(), None);
    }
}
