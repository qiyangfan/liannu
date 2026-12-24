# Tasks

## 1. 布局行为测试（测试先行）

- [x] 1.1 在 `crates/liannu/tests/formatter.rs` 增加短 CTE、超宽 CTE、多个 CTE 与 Leading/Trailing 分隔场景；验证：`cargo test --locked -p liannu --test formatter` 在旧实现上按预期失败。
- [x] 1.2 为长 CTE 与多 CTE 用例增加括号/AST round-trip、顺序及幂等断言；验证：这些断言能分别识别语义变化与非幂等输出。

## 2. CTE 文档构造

- [x] 2.1 为 CTE 查询使用可断的子句边界与分组/缩进，并移除生成后压平 CTE 文档的路径；验证：1.1/1.2 的 CTE 体场景转绿且短体仍保持紧凑。
- [x] 2.2 将 WITH 列表构造成参与宽度决策的分组，并让 CTE 项分隔遵守 `comma_position`；验证：Leading 与 Trailing 场景分别断在逗号前后，原顺序不变。

## 3. 保真回归

- [x] 3.1 运行 `cargo test --locked -p liannu --test formatter` 与 `cargo test --locked -p liannu`；验证：既有 CTE 括号、词流、注释、AST 与幂等测试全部通过。
- [x] 3.2 运行 `cargo fmt --check` 与 `cargo clippy --all-targets -- -D warnings`；验证：格式检查通过且无新增 lint。
