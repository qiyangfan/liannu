# 连弩 liannu

**liannu** — a SQL security engine that judges every statement before it reaches the database.
连弩：一把弩，一次搭箭，连发十矢——一个内核，十四种方言，多个对外面。

## 这是什么

连弩是一个 SQL 安全引擎：把任意来源的 SQL 语句判成「放行 / 拦截 / 需人工复核」三种结论，
并附带查询理解、优化建议与格式化能力。目标是把「这条 SQL 到底干了什么、能不能放它过去」
变成一个有据可查、可离线复现的判定，而不是靠正则和运气。

- **14 种方言**：PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、
  Spark、BigQuery、Oracle、Snowflake、Redshift、Databricks、Teradata 全部登记且默认可用，
  按证据等级给出支持承诺（A 级有官方裁判做差分，B 级靠对照解析器与官方文档），
  报告里注明每条结论的证据来源。
- **只读判定**：默认只放行真正的只读语句；藏在 CTE、派生表、子查询深处的数据修改一律拦截，
  判定方向永远倒向安全的一侧（fail-closed）。
- **查询理解**：名字解析、语义事实、数据血缘、语句画像与解释——判定之外还告诉你「为什么」。
- **一个内核，多个面**：Rust 内核库 + 命令行 + MCP 服务 + HTTP 边车 + CI 接入 + 多语言绑定。

## 当前状态

**当前发布版本为 4.0.0（2026-12-30）。** 安装包见 [GitHub Releases](https://github.com/qiyangfan/liannu/releases)；
PyPI 可直接 `uv pip install liannu`，crates.io 可直接 `cargo install liannu-cli`。

```text
crates/liannu/         核心库（纯计算，零 IO）
crates/liannu-cli/     命令行（check / guard / mapper 等）
crates/liannu-lsp/     语言服务器（纯协议核 + stdio 传输；编辑器里写 SQL 时看到红线）
editors/vscode/        VS Code 最小宿主（薄客户端，本地 vsix）
crates/liannu-mapper/  MyBatis mapper XML 静态抽取（语句 → 骨架 → 判定，位置回指源文件）
crates/liannu-python/  Python 绑定（pyo3）
python/liannu/         Python 薄门面
corpus/                一致性语料（全入口回放；mapper 语料在 corpus/mapper/）
contracts/             JSON Schema（由 Rust 类型生成）
openspec/              宪法、蓝图与各变更的立项材料与实测证据
```

## 安装与快速上手

需要 Rust 工具链（1.98.1+）：

```sh
cargo install liannu-cli                 # 已上架 crates.io
cargo install --path crates/liannu-cli   # 或从源码构建
```

MCP 注册表条目：`io.github.qiyangfan/liannu`（`liannu mcp` 子命令，stdio）。
- MCP Registry name: `mcp-name: io.github.qiyangfan/liannu`

判定一条 SQL（放行 / 拦截 / 错误，退出码 0 / 1 / 2）：

```sh
$ liannu check --dialect postgres "SELECT pg_sleep(10)"
{"contract_version":"3.0.0",...,"verdict":"BLOCKED","code":"FORBIDDEN_FUNC",...}

$ liannu check --dialect mysql "SELECT * FROM t"
{"contract_version":"3.0.0",...,"verdict":"PASS",...}

$ liannu dialects
```

带行级过滤放行（谓词注入不了就拒绝，绝不静默放行）：

```sh
$ liannu guard --dialect postgres --filter 'tenant_id:eq' "SELECT * FROM orders"
```

工作负载分析（导入的执行样本/聚合观测；无默认阈值，策略显式定义；退出码
0=PASS / 1=BLOCKED 需复核 / 2=输入错误；不连接任何数据库）：

```sh
$ echo '{"dialect":"postgres","observations":[{"kind":"execution_sample",
  "identity":{"namespace":"pg","scope":{},"native_id":"q1"},
  "metrics":[{"metric_id":"duration.execution","value":{"coefficient":1200,"scale":0},
  "unit":"ms","statistic":"sample","temporality":"single","source_field":"elapsed"}]}],
  "policy":{"thresholds":[{"metric_id":"duration.execution","statistic":"sample",
  "temporality":"single","unit":"ms","op":">","value":{"coefficient":1000,"scale":0}}]}}' \
  | liannu workload
{"contract_version":"workload-analysis/1","status":"BLOCKED",...}
```

MyBatis mapper XML 静态抽取（014）。扫描输入是**调用方提交的 Mapper XML**：运行时
`${}` 替换按 `DOLLAR` 保守拦截（消息说明来源未验证，是潜在注入面而非已证实漏洞），
`#{}` 值绑定是参数化形态、放行。**`PASS` 仅表示本次提交且完成分析的 XML 无
block/error finding**——Java 调用点、注解 Mapper、Provider 与其他源码拼接不在扫描
范围内，`PASS` 不代表应用级注入安全：

```sh
$ liannu mapper --dialect mysql corpus/mapper/cases/dollar_forms.xml
{"contract_version":"3.0.0","engine_version":"4.0.0","dialect":"mysql",
 "dialect_evidence":"A","verdict":"BLOCKED","reason":"`${ew.customSqlSegment}` is substituted
 verbatim from a MyBatis-Plus Wrapper segment ...",...}
```

`--format json` 输出规范序列化（与 Rust 库、Python 包逐字节一致）；不带时输出人读格式。

## Python 包

需要 Python 3.9+（abi3 wheel 兼容多个版本）：

```sh
uv pip install liannu   # 已上架 PyPI
```

Node 与浏览器（npm 七包已上架，`@qiuyefei` scope）：

Java（JDK 22+，FFM 直连 C 接口）：

```xml
<dependency>
  <groupId>io.github.qiyangfan</groupId>
  <artifactId>liannu-java</artifactId>
  <version>4.0.0</version>
</dependency>
<dependency>
  <groupId>io.github.qiyangfan</groupId>
  <artifactId>liannu-java-native-macos-aarch64</artifactId>
  <version>4.0.0</version>
</dependency>
```

第二个依赖按当前系统选择：`macos-aarch64`、`macos-x86_64`、`linux-aarch64`、
`linux-x86_64` 或 `windows-x86_64`。开发时也可设置 `LIANNU_NATIVE_LIB` 指向本机动态库。

```java
try (var engine = new io.github.qiyangfan.liannu.Engine("postgres");
     var policy = new io.github.qiyangfan.liannu.Policy("postgres", "{}")) {
    String report = engine.check("SELECT COUNT(1) FROM t", policy); // 原样规范 JSON
}
```

Go（1.24+，cgo；v4 模块 `github.com/qiyangfan/liannu/go/v4`，需 CGO_ENABLED=1 与
liannu_c 动态库）：

```go
result, _ := liannu.NewEngine("postgres").Check("SELECT COUNT(1) FROM t", policy)
fmt.Println(result.Raw()) // 内核原样规范 JSON；逐字节比较用它
```

```sh
npm install @qiuyefei/liannu   # Node 原生绑定（分平台可选依赖，按当前平台取包）
npm install @qiuyefei/liannu-wasm   # WASM 绑定（浏览器 / Node / Deno / Bun 通用）
```

```js
import { Engine, Policy } from '@qiuyefei/liannu';

const engine = new Engine('postgres', null, null);
const policy = new Policy(null, 'postgres');

// 判定：返回与 liannu check --json 逐字节一致的规范 JSON 文本
const verdict = engine.check_text('DELETE FROM users', policy);

// 判定：契约生成的类型对象；异步方法跑在 libuv 线程池，不阻塞事件循环
const report = await engine.check_async('DELETE FROM users', policy);
```

```python
import liannu

engine = liannu.Engine("postgres")
policy = liannu.Policy({"forbidden_functions": ["acme_*"]})

report = engine.check("SELECT pg_sleep(1) FROM sys_user", policy)
print(report["verdict"], report["code"])   # BLOCKED FORBIDDEN_FUNC

try:
    product = liannu.guard("SELECT * FROM orders", "tenant_id:eq")
except liannu.BlockedError as e:
    print("拒绝：", e.report["code"])
else:
    print(product["sql"], product["params"])
```

`liannu.check(sql, dialect=...)` 与 `liannu.guard(sql, filter, dialect=...)` 提供一步调用；
`liannu.main([...])` 是与 Rust 二进制同一份代码的命令入口（`python -m liannu` 同效）。

## 支持承诺与已知边界

- **14 种方言全部默认可用，无开关门槛**：认证档/实验档两档制已被证据等级取代，
  报告用 `dialect_evidence` 标明支持证据；已弃用的 `dialect_tier` 随报告契约 3.0.0 移除
  （见 [docs/versioning.md](docs/versioning.md)）。承诺强度按证据分级：
  A 级九种（PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、
  BigQuery）有官方裁判做差分；B 级五种（Oracle、Snowflake、Redshift、Databricks、
  Teradata）靠对照解析器与官方文档。
- **行为受契约版本约束**（[docs/contract.md](docs/contract.md)）。默认清单逐条对照
  官方文档核实：PostgreSQL、MySQL 的逐组记录见
  [docs/dialect-defaults-review.md](docs/dialect-defaults-review.md)；其余十二种按
  002 核实稿入包，逐条来源与核实日期的登记是持续项。
- **已知解析缺口**登记在 [docs/corpus-review.md](docs/corpus-review.md)。
- **解析器宽松不是放行**：引擎在语法树上做白名单判定，数据库侧权限是最后一道防线；
  差分守卫与对抗语料长期看护（ADR-0003，
  [docs/adr/ADR-0001-foundation.md](docs/adr/ADR-0001-foundation.md)）。
- 项目来自一个内部工具家族（本引擎是其独立化与第二代实现），仓库文档一律使用泛称。

## 立项时的实测数字

- **九种方言按官方裁判逐条裁定**：PostgreSQL pglast、MySQL `PREPARE`、SQLite、DuckDB、
  ClickHouse、SQL Server ScriptDom、Hive、Spark、BigQuery ZetaSQL，合计 1,217 条语句；
- 961 条跨方言只读语句语料，936 条在源方言合法，892 条（95.3%）可被解析；
- 人工标注被官方裁判纠正 17 处，语料与纠偏记录都在 `probe-data/`；
- 格式化双轨走法的对齐率 97.0%；
- Kani 有界模型检查的规模曲线实测：输入的树每深一层，耗时涨 6 到 29 倍——每个形式化证明
  的界与预算据此划定。

以上全部可复现，脚本与命令见
[`openspec/changes/archive/2026-12-13-001-foundation/probe-data/README.md`](openspec/changes/archive/2026-12-13-001-foundation/probe-data/README.md)。

## 许可证

[Apache-2.0](LICENSE)。
