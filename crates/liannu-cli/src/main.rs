//! 连弩命令行二进制：参数与标准输入 → 库函数 run → 退出码。

// 进程生命周期归入口 crate（零 IO 清单的豁免与 lib.rs 同理）。
#![allow(clippy::disallowed_methods)]

use std::io::{IsTerminal, Read};

use clap::Parser;

use liannu_cli::{run, Cli, CliInput};

fn main() {
    let cli = Cli::parse();
    // 只在需要时读标准输入（交互终端下不带管道时不能阻塞等待 EOF）：
    // SQL 输入类子命令在未给文件/位置参数时从标准输入读（评审发现 E-P1-4：
    // analyze/lineage/interpret/format/catalog 此前不在清单里，管道输入失效；
    // 018：explain 是计划输入子命令，不吃标准输入）。
    let needs_stdin = match &cli.command {
        liannu_cli::Command::Check { sql, .. } | liannu_cli::Command::Guard { sql, .. } => {
            sql.is_none() && !std::io::stdin().is_terminal()
        }
        liannu_cli::Command::Analyze { sql, .. }
        | liannu_cli::Command::Lineage { sql, .. }
        | liannu_cli::Command::Interpret { sql, .. } => {
            sql.is_none() && !std::io::stdin().is_terminal()
        }
        liannu_cli::Command::Format { sql_file, .. }
        | liannu_cli::Command::Catalog { sql_file, .. } => {
            sql_file.is_none() && !std::io::stdin().is_terminal()
        }
        // 工作负载输入（019）：JSON 信封从文件或标准输入读取。
        liannu_cli::Command::Workload { file, .. } => {
            file.is_none() && !std::io::stdin().is_terminal()
        }
        _ => false,
    };
    let mut stdin = String::new();
    if needs_stdin {
        // 读失败不静默吞掉（评审发现 E-P3-21）：报错并走用法错误退出码
        if let Err(e) = std::io::stdin().read_to_string(&mut stdin) {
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
