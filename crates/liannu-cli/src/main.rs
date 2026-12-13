//! 连弩命令行二进制：参数与标准输入 → 库函数 run → 退出码。

// 进程生命周期归入口 crate（零 IO 清单的豁免与 lib.rs 同理）。
#![allow(clippy::disallowed_methods)]

use std::io::{IsTerminal, Read};

use clap::Parser;

use liannu_cli::{run, Cli, CliInput};

fn main() {
    let cli = Cli::parse();
    // 只在需要时读标准输入（交互终端下不带管道时不能阻塞等待 EOF）：
    // check / guard 未给 SQL 位置参数才从标准输入读。
    let needs_stdin = match &cli.command {
        liannu_cli::Command::Check { sql, .. } | liannu_cli::Command::Guard { sql, .. } => {
            sql.is_none() && !std::io::stdin().is_terminal()
        }
        _ => false,
    };
    let mut stdin = String::new();
    if needs_stdin {
        let _ = std::io::stdin().read_to_string(&mut stdin);
    }
    let input = CliInput {
        command: cli.command,
        stdin,
    };
    let code = run(&input, &mut std::io::stdout(), &mut std::io::stderr());
    std::process::exit(code);
}
