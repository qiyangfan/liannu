//! 生成 packages/wasm 的契约 .d.ts 与 crates/liannu-node 的 contract.d.ts（012 任务 3.2）。
//! 运行：`cargo run -p liannu --example gen_ts_types`（在仓库根目录执行）。

#[path = "core.rs"]
mod gen_ts_types_core;

fn main() {
    gen_ts_types_core::write_all();
}
