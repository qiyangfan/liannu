//! 生成 go/ 的契约结构体（019 任务 2.2）。
//! 运行：`cargo run -p liannu --example gen_go_types`（在仓库根目录执行）。

// 生成器写产物是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

#[path = "core.rs"]
mod gen_go_types_core;

fn main() {
    gen_go_types_core::write_all();
}
