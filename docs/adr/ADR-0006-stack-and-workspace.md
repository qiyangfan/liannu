# ADR-0006 技术栈与工作区分层

状态：已接受　日期：2026-12-12

## 决策

- **Rust stable，Cargo workspace**，三个成员：
  - `crates/liannu`：核心库（解析适配 / 方言包 / 判定规则 / 行级过滤 / 报告与策略类型），
    纯库、零 IO，`#![forbid(unsafe_code)]`，可编译到 WASM；
  - `crates/liannu-cli`：命令行，库函数化（参数与标准输入 → 退出码），供其他入口复用；
  - `crates/liannu-python`：Python 扩展（pyo3 只出现在这一个 crate）。
- Python 侧另有薄门面 `python/liannu/`（类型桩、异常、`__main__` 与命令入口）。
- 核心库内部按依赖方向分四层：方言包 → 解析适配 → 判定规则与行级过滤 → 报告与策略类型；
  规则层不得引用解析器的类型，认识解析器类型的只有解析适配层。
- 绑定相关依赖（pyo3）与异步运行时只允许出现在各自的入口 crate，由 `cargo tree` 门禁守护。
- 核心库 `rust-version = "1.96"`（立项时稳定版 1.98 往前两个小版本）；持续集成固定用最低版本
  对核心库跑 `cargo check --locked`。
- 许可证 Apache-2.0（owner 2026-12-13 确认，在 Apache-2.0 与 MIT 之间授权自裁，取 Apache-2.0，
  理由是带专利授权条款；以来源仓库 LICENSE 为准，不取第 1 代 crate 元数据里的 MIT）。

## 理由

核心库成为普通 Rust 库，任何 Rust 程序可直接引用；单 crate 用 feature 开关控制绑定会让核心库
被动携带绑定依赖、feature 组合难以穷举测试。分层让「规则里没有方言分支」与「解析器升级只影响
适配层」可由编译器与门禁脚本机械检查，不靠纪律。

## 备选方案

- **单 crate + feature 开关**：拒绝，理由见上。
- **分层不做、一个 core 目录平铺**：规则会直接读到解析器类型，第 1 代的漏检形态复发，拒绝。

## 影响

- wheel 的目标平台按消费方定：macOS arm64、Linux x86_64、Linux arm64。
- kongming 接入先以 git 标签依赖；之后可改为 wheel 直链。
