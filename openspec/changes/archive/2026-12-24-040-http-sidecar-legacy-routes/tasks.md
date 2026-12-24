# Tasks

## 1. CLI lint operation

- [x] 1.1 增加 `Command::Lint` 与参数归一，覆盖标准输入、单个/多个文件、显式方言与首行方言声明；验证：CLI 集成测试覆盖输入来源、路径排序、读文件失败仍继续处理及最终退出码。
- [x] 1.2 实现 lint 评估与输出，按 `fail-on`、migration profile 和解析错误规则给退出码；提供与 HTTP 同源的 JSON 报告模式；验证：测试覆盖 0/1/2 退出码、失败线、迁移规则、JSON 稳定性与只读文件。

## 2. CLI 输入与格式能力对齐

- [x] 2.1 先补主体属性解析失败用例，再实现 `--principal` 与 `--principal-file`，禁止两种方式同时给出并按既有 JSON 值规则解析；验证：CLI 测试覆盖整数、布尔、字符串、类型不符、缺失主体和互斥用法。
- [x] 2.2 给 `liannu lineage` 增加可选目录输入并传入同一分析调用；验证：CLI 测试覆盖有目录解析、无目录未知来源及 JSON 输出稳定性。
- [x] 2.3 在核心 formatter 增加字节范围格式化入口：只重写与范围重叠的整条语句及其归属空白，范围外逐字节保留；验证：formatter 测试覆盖相邻语句、多字节边界、非法范围与范围外文本不变。
- [x] 2.4 给 `liannu format` 接入范围参数并保留既有逐语句 JSON 契约；验证：CLI 测试覆盖 `--json` 与 `formatter-cli` 规格的逐语句字段及偏移一致、范围行为与核心 formatter 一致、解析失败原样保留输入。HTTP `/v1/format` 与该 CLI JSON 输出逐字节一致。

## 3. HTTP route handlers

- [x] 3.1 为 guard、lint、format、lineage 增加请求解析与 handler，并注册四条 POST 路由；策略、目录和主体属性只从内联 JSON 解析，验证：服务测试覆盖合法输入、缺字段、错误类型、未知方言和 1 MiB 请求体上限。
- [x] 3.2 为四条路由添加与等价 CLI 输入的完整 JSON 字节比较；验证：测试覆盖 PASS、BLOCKED/ERROR、guard 主体与目录、CLI lint 失败线与 HTTP lint profile、format 范围和 lineage 目录，并断言重复请求结果稳定。

## 4. 文档与集成验收

- [x] 4.1 更新 `docs/capabilities.md`，列明四条 HTTP 路由及 lint CLI；验证：文档中的命令和路由与实现注册表逐项对应。
- [x] 4.2 运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked -p liannu-cli -p liannu-server` 与 `openspec validate --changes --strict`；验证：四条命令全部通过并记录结果。
