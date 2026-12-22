# Tasks

## 1. DOLLAR 风险文案与回放

- [x] 1.1 先为 `DOLLAR` 的 text、bind、wrapper、path 四类说明及纯 `#{}` 放行行为补充失败测试；验证：新增测试在文案修改前按预期失败。
- [x] 1.2 按设计修订 `DOLLAR` 英文文案，保留既有 code、severity 与报告结构；同步 `corpus/mapper/expected.jsonl` 并补充 Mapper 范围说明；验证：`cargo test --locked -p liannu` 与 `cargo test --locked -p liannu-mapper --test mapper_replay` 通过。
- [x] 1.3 更新 README 与 `liannu mapper --help` 描述，明确扫描输入是调用方提供的 Mapper XML，`PASS` 不代表应用级注入安全；验证：检查帮助文本并按文档命令运行一份现有 Mapper fixture。

## 2. 威胁模型与决策记录

- [x] 2.1 将 `docs/security/threat-model.md` 的威胁编号固定为 TH-01 至 TH-13，逐条补齐入口、前提、影响、缓解、验证和残余风险；新增 TH-13 并与 TH-05 行级谓词构造风险分开；验证：逐项核对 13 条和六字段，TH-13 验证命令指向 Mapper 语料回放。
- [x] 2.2 在 ADR-0074 与 ADR-0056 所属章节追加本次边界裁决及官方依据，明确 `DOLLAR` 是风险点信号、数据流未验证、注解/Provider/其他源码未覆盖；验证：两条 ADR 可从索引定位，文内来源链接有效，且没有新建独立 ADR 文件。

## 3. 变更验收

- [x] 3.1 运行 `openspec validate --change 2026-12-18-030-mybatis-injection-scope --strict`；验证：delta 与 proposal 的 `mybatis-mapper`、`threat-model` 能力名称和要求一致，校验无错误或警告。
- [x] 3.2 执行仓库规定的格式、静态检查、依赖、测试、覆盖率、WASM、语料及其他适用门禁；验证：按根目录 `AGENTS.md` 完成门禁并记录每条命令结果，Mapper 回放与工作区基线全绿。
