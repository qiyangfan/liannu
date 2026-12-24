# Tasks

## 1. 证据锚与登记表

- [x] 1.1 冻结官方协议文档快照入库（protocol.txt @1.6.47 + memcached.1 @1.6.47 → `corpus/memcached/metadata/`），手写静态登记表 `src/memcached/commands_data.rs`（全量命令面：文本协议 + meta 六命令 + watch/lru_crawler/slabs 等运维面，每条含形态类别/参数形状/证据等级/章节出处）；验证：登记条目与快照逐条比对可复现，弃用二进制协议未登记。
- [x] 1.2 人工甄别生成物（flush_all 四变体、stats 子形态边界、meta 无 flush 语义、大小写敏感口径逐条过官方文档），冻结入库；验证：`flush_all`/`get`/`gat`/`md`/`mn`/`stats`/`watch` 关键条目抽查与 protocol.txt @1.6.47 一致。

## 2. 模块与规则（测试先行）

- [x] 2.1 先写失败测试：三拦截码各一拦截一放行（DESTRUCTIVE_COMMAND 含 flush_all 组合变体、ADMIN_COMMAND、KEYSPACE_SCAN 含 cachedump/metadump/mgdump 形态）、UNKNOWN_COMMAND fail-closed（含大写命令名、stats 未登记子形态）、inline/对象形态拒绝、key 限制与数值参数 ERROR、meta md 单 key 放行、多 key 读只报 key_count、声明版本不改变判定、报告无运行事实字段；验证：新增测试按预期失败。
- [x] 2.2 落地 `src/memcached/`（输入类型、登记表读取、三规则、`MemcachedFinding`、三态判定）与门面入口；验证：`cargo test --locked -p liannu` 全绿，2.1 转绿。
- [x] 2.3 外壳承载接线（model=memcached、证据类别=静态请求、负载整体挂载）；验证：外壳字段断言测试通过，031/042 外壳门禁不受影响。

## 3. 契约与语料

- [x] 3.1 `MemcachedInput`/模型负载登记 `gen_contracts.rs` + `contracts_sync.rs` 断言；验证：`cargo test --locked -p liannu --test contracts_sync` 通过。
- [x] 3.2 `corpus/memcached/` 语料（三码拦截+放行成对、UNKNOWN_COMMAND、三类 ERROR、meta 对照、声明版本对照）+ `gen_memcached_corpus.rs` + `tests/memcached_replay.rs`；`corpus/envelope` 补 memcached 外壳样例（042 留的时点）；验证：`cargo test --locked -p liannu --test memcached_replay` 与 envelope 回放全绿。
- [x] 3.3 WASM 与依赖门禁；验证：`cargo check --locked -p liannu --target wasm32-unknown-unknown`、`cargo machete`、`cargo deny check` 通过。

## 4. CLI 接线

- [x] 4.1 `liannu memcached` 子命令（文件/stdin、规范 JSON 输出、退出码 0/1/2）；验证：与核心库函数输出逐字节一致的集成断言，`liannu memcached --help` 文本齐全。
- [x] 4.2 AGENTS.md 门禁清单增 `memcached_replay` 行；blueprint 第 15 节基线行更新（裁决记录已在 15.4）；验证：文档与 `openspec list` 状态一致。

## 5. 记账与验收

- [x] 5.1 ADR-0087 篇末增补 Memcached 契约落地裁决（协议文档证据链、与 034 码集差异两条理由、大小写敏感口径）；验证：ADR 索引可定位，不新建 ADR 文件。
- [x] 5.2 全门禁：fmt/clippy/test/覆盖率/machete/deny/wasm32；验证：AGENTS.md 门禁逐条记录结果。
- [x] 5.3 `openspec validate --strict`；验证：delta 能力名 `memcached-analysis` 与 proposal 一致，无错误无警告。
