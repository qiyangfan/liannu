# Tasks

## 1. 固定文件汇总语义

- [x] 1.1 为无效 XML、发出语句但缺 namespace、有效空 mapper、缺 statement id、`selectKey`、不支持的 `lang` 和根级未知元素补测试；运行 `cargo test --locked -p liannu-mapper` 验证。
- [x] 1.2 固定重复 ID 与未知元素问题项不改变 `analyzed`、不完整语句会改变它的行为；运行 `cargo test --locked -p liannu-mapper` 验证。
- [x] 1.3 补测试证明 `finding_count` 统计去重后的 mapper 顶层问题项，并排除 skeleton 内嵌问题项；将计数与两个结果列表分别核对。

## 2. 收拢逐文件状态

- [x] 2.1 用一个逐文件状态记录替换 `roots`、`namespaces` 和 `parsed`，同时保留从缺 namespace 根节点提取语句的行为；验证文件状态与语句状态测试。
- [x] 2.2 在状态记录中累计已发出语句数和文件完整性；验证空文件的空集语义及不完整语句的传递。
- [x] 2.3 在 mapper 问题项全局去重后只遍历一次，累计每文件的问题项数；验证重复 include/variant 问题项只计一次。

## 3. 验证输出稳定

- [x] 3.1 运行 mapper 单测和回放套件，确认冻结的期望 JSON 未改变；运行 `cargo test --locked -p liannu-mapper` 和 `cargo test --locked -p liannu-mapper --test mapper_replay` 验证。
- [x] 3.2 运行仓库要求的工作区门禁，并确认输出顺序、文件索引和汇总计数稳定。`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、覆盖率门禁、`cargo deny check`、MSRV 和 WASM 检查均通过；mapper 单测与冻结回放通过。
