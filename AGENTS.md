# 连弩仓库工作约定

面向在本仓工作的代码代理与人。项目宪法（12 条红线）在 `openspec/project.md`，本文只写
日常工作用得到的目录、命令与代码规范。

## 目录

```text
crates/liannu/         核心库：解析适配 / 方言包 / 判定规则 / 行级过滤 / 报告与策略类型（纯库，零 IO）
crates/liannu-cli/     命令行入口：check / guard / policy / dialects / mapper / mcp（库函数化）
crates/liannu-lsp/     语言服务器（015）：纯协议核（lib，wasm32 可编译）+ stdio 传输（bin）
crates/liannu-mapper/  MyBatis mapper XML 静态抽取（014）：语句 → 骨架 → 逐骨架过内核
crates/liannu-python/  Python 扩展（pyo3 只在这里）
python/liannu/         Python 薄门面：类型桩、异常、__main__ 与命令入口
corpus/                一致性语料（可执行规格，全入口回放）
contracts/             由 Rust 类型生成的 JSON Schema（生成物入库，不手改）
docs/adr/              决策记录（按域成篇，索引见 README.md；新决策追加到所属域的篇末，不单独开档）
openspec/              立项材料与变更流程（宪法在 project.md）
```

## 门禁命令

全绿才算完成（`project.md` 红线 12）：

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo machete
# 覆盖率回归下限：实测 71.31%（2026-12-13）向下取整定 71；只升不降（ADR-0070）
cargo llvm-cov --workspace --summary-only --fail-under-lines 71
cargo deny check
# 语料回放与一致性（语料就位后）
cargo test --locked -p liannu --test corpus_replay
# 零 IO 红线的机器证明：核心库必须能在 WASM 目标上编译
rustup target add wasm32-unknown-unknown
cargo check --locked -p liannu --target wasm32-unknown-unknown
# JS 生态切片（012）：契约 .d.ts 同步守卫与 wasm 导入表白名单
cargo test --locked -p liannu --test contracts_sync --test ts_types_sync
cargo test --locked -p liannu-wasm --test import_guard   # 前提：cd crates/liannu-wasm && wasm-pack build --target web --out-dir pkg（out-dir 以 crate 目录为基准）
# wasm 绑定回放：Node、Bun、Deno 与浏览器；Node 24 的 --test 不收裸目录参数
node --test packages/wasm/test/replay.test.mjs
bun test packages/wasm/test/replay.test.mjs
deno test --allow-read --no-check packages/wasm/test/replay.test.mjs
node --test packages/wasm/test/browser.test.mjs   # 前提：wasm-pack build、npm ci、npx playwright install chromium
# Node 原生绑定回放
node --test crates/liannu-node/test/replay.test.mjs   # 前提：cd crates/liannu-node && npx napi build --platform --dts binding.d.ts
# 语料回放的 Python 入口（037）：四模型 + SQL 语料经 pyo3 门面逐字节一致
# （前提：uv build 后从 wheel 手动拷 .so 进仓，保证 python/tests 测的是仓内行为）
pytest -q python/tests
# mapper 语料回放（014）：库接口输出与冻结期望逐字节一致
cargo test --locked -p liannu-mapper --test mapper_replay
# 多模型证据外壳语料回放（031）：外壳序列化与三类拒绝逐字节一致
cargo test --locked -p liannu --test envelope_replay
# MongoDB 语料回放（032）：内核输出与冻结期望逐字节一致
cargo test --locked -p liannu --test mongo_replay
# Elasticsearch 语料回放（033）：内核输出与冻结期望逐字节一致
cargo test --locked -p liannu --test es_replay
# Redis 语料回放（034）：内核输出与冻结期望逐字节一致
cargo test --locked -p liannu --test redis_replay
# Milvus 语料回放（035）：内核输出与冻结期望逐字节一致
cargo test --locked -p liannu --test milvus_replay
# Memcached 语料回放（043）：内核输出与冻结期望逐字节一致
cargo test --locked -p liannu --test memcached_replay
# import_guard 的 wasm-pack 构建前提（out-dir 以 crate 目录为基准，先 cd）
# node 24 的 --test 不收裸目录：一律显式文件路径
cargo check --locked -p liannu-lsp --lib --target wasm32-unknown-unknown
cargo test --locked -p liannu-lsp --test replay
# LSP 会话纪律基准（009 四退出条件 ①②度量；命令与口径见 docs/benchmarks.md）
cargo run -p liannu-lsp --release --example bench_session
# MCP 依赖树门禁（016）：核心库依赖树不得含 tokio / 数据库驱动；stdio 集成测试
cargo test --locked -p liannu-cli --test mcp_gates --test mcp_http --test mcp_stdio
# mapper 语料期望重生成（产出后须人工甄别再冻结）
cargo run -p liannu-mapper --example gen_mapper_corpus
# autofix 语料回放（021）：内核 apply_fixes 输出与冻结期望逐字节一致
cargo test --locked -p liannu --test autofix_replay
# 工作负载语料回放（019）：内核 workload 输出与冻结期望逐字节一致
cargo test --locked -p liannu --test workload_replay
# JVM 绑定回放（019）：前提 cargo build -p liannu-c --release（产物经 LIANNU_NATIVE_LIB 注入）
mvn -q -f java/pom.xml test
# Go 绑定回放（019）：cgo + 同一 cdylib（模块在 go/）
cd go && go test ./...
```

构建一律带 `--locked`。最低 Rust 版本检查（核心库 1.98.1，ADR-0071）：

```sh
rustup toolchain install 1.98.1
# 全 workspace 口径：-p 选择会触发跨成员 target-gated 依赖的锁裁剪，--locked 拒绝
cargo +1.98.1 check --locked --workspace
```

## 代码规范

- 核心库 `#![forbid(unsafe_code)]`；`unsafe` 只允许出现在 C 接口 crate（008），每处写明不变量。
- 核心库内部模块一律 `pub(crate)`，对外类型只在 `lib.rs` 门面出现一次。
- **认识解析器类型的只有 `adapt.rs` 与 `parse/`**：规则、策略、报告、scope、方言目录的
  **实现代码**里出现 `sqlparser` 即违规——机器门禁是 `crates/liannu/tests/architecture.rs`
  （扫描实现段；`#[cfg(test)]` 测试块作为驱动用例豁免）。树消费边界的六个模块
  （engine / format / catalog / profile / resolve / lineage）允许引用解析器类型
  （ADR-0072 口径；lineage 为 0099 批次增补，e90b9c8 把 lineage_stage 挪出 engine
  时三份清单没跟上，2026-12-27 裁决补登记）。
- 方言差异只进方言包：规则代码里出现方言分支即违规。规则层不认识方言，只认识结构模型。
- 凡「漏了就放行」的位置：穷尽匹配交给编译器，或通配分支拒绝，或配一条对抗用例。
- 每条安全规则先写失败用例再实现；每个拦截码同时有一条拦截场景与一条放行场景。
- 测试与规则同一个文件（Rust 惯例），语料回放与差分裁判放在 `tests/`。
- 注释写代码看不出来的原因、边界与限制，不复述语法；方法默认带一句简短说明。
- 对外文本（判定 message、命令行与服务的错误文本）用英文；注释、文档、提交信息用中文。
- 序列化确定性：字段顺序取结构体声明顺序，映射一律用有序容器（`BTreeMap`），不带时间与路径；
  数值只用整数，没有浮点数。
- 提交信息：中文单行 `type: 摘要`；不写正文。
