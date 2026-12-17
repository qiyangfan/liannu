# Research

调研日期：2026-12-16。范围以用户提供的 9 张 DBX 连接选择截图为准；逐张枚举共 103 个卡片项。截图目录本身不是数据库产品清单：其中含自定义连接模板、通用 JDBC 入口、SQL 网关和 SaaS 连接器。官方文档用于核实具有代表性的请求、计划与运行证据语义；未逐厂商验证的系统只做模型归类和路线评估，不构成支持承诺。

## 结论

1. **连弩的长期定位应为“AI 应用数据访问分析内核”。** 能力边界是执行前静态分析和对调用方导入的计划、运行样本及聚合指标做离线分析。SQL 继续是主干；产品不扩张为通用数据库客户端、APM、监控/采集平台或数据代理。
2. **截图中 103 个连接卡片并不等于 103 个分析引擎。** 很多产品提供 SQL 或 SQL 兼容模式，应进入既有 SQL 方言的逐产品证据评估；JDBCX、自定义 MySQL/PostgreSQL 是连接入口；Kyuubi 是 SQL 网关；Salesforce 是 SaaS 数据源。它们不应各自变成新的核心 AST。
3. **P1 保留 MongoDB 与 Elasticsearch 两个独立分析引擎方向。** MongoDB 请求/聚合管道和 Elasticsearch Query DSL 分别有原生结构与计划/诊断来源，但语义不可互换。
4. **P2 纳入 Redis 命令/缓存风险方向，并保留向量检索为高价值候选路线。** Redis 的命令复杂度可静态分析，大键/热键/内存必须有观测；向量检索与 AI/RAG 高度相关，但过滤计划、ANN 参数和召回质量不能抽象成“是否走索引”。
5. **图、宽列、其他文档/搜索与专有时序模型留作候选；消息队列和注册/配置系统不属于连弩核心职责。** 优先级表达价值与边界，不表示版本、交付批次或实现状态。
6. **核心维持零 IO。** 计划、日志、Profiler、工作负载和键空间采集由宿主适配器负责，用户显式启用前默认不连接、不扫描。不得从静态请求声称测得实际慢查询。

## 现有 SQL 主干

代码中登记的 14 种 SQL 方言是：PostgreSQL、MySQL、Oracle、SQL Server、SQLite、ClickHouse、DuckDB、Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata。截图里直接出现的对应产品/SQL 接口为：

- 关系型：MySQL、PostgreSQL、SQL Server、Oracle。
- 数仓与分析：ClickHouse、Databricks SQL、Teradata、Redshift、Snowflake、BigQuery、Hive、Apache Spark。
- 轻量数据库：SQLite、DuckDB。

这只表示它们对应现有方言登记，不表示每个版本、云服务、连接器、计划格式或工作负载采集都已同等验证。新增产品仍须核对方言模式、产品版本、语法差异、计划格式和证据等级。`019` 仅定义 SQL 样本和聚合指标；本路线不把非 SQL 数据放入 `dialect` 字段。

## 分析模型评估

| 模型 | AI 应用相关性 | 静态分析与证据可行性 | 路线与限制 |
| --- | --- | --- | --- |
| SQL 查询/计划/工作负载 | 高，覆盖事务、仓内查询及现有集成 | 高；已有 14 种方言主干，计划与运行样本仍按方言和产品区分 | 基线主干；SQL 兼容产品逐项评估，不能只凭协议名称承诺支持 |
| MongoDB 文档查询与聚合管道 | 高，常见于应用数据和 Agent 状态 | 高；可分析 find/filter 与 pipeline 结构；导入 explain 可识别 `COLLSCAN`、examined/returned 等来源事实 | P1 独立引擎；无 schema/index 目录时不报“缺索引”，静态请求不声称实际扫描 |
| Elasticsearch 搜索与聚合请求 | 高，常用于全文检索与 RAG | 高；Query DSL 结构明确；Profile、慢日志和 Query logging 的计时范围不同 | P1 独立引擎；第一份契约聚焦 Query DSL，不套 SQL 全表扫描/索引未命中措辞 |
| Redis/Valkey 命令与缓存观测 | 中高，常用于会话、缓存、队列化状态 | 命令时间复杂度可静态分析；SLOWLOG 只记录服务端执行段；大键与热度需扫描/观测 | P2 独立命令风险域；兼容性按产品/版本；在线采集默认关闭 |
| 向量检索与混合检索 | 很高，是 AI/RAG 关键访问模型 | 各产品有独立请求与过滤模型；索引策略、top-k、ANN 搜索、召回和相关性彼此耦合 | P2 高价值候选；先选定具体产品和质量基准，再定义模型契约，不将 Qdrant/Milvus/Weaviate/Chroma 合成通用 AST |
| 其他文档/搜索 | 中高，取决于产品使用场景 | Mango、Solr parser、Meilisearch/Manticore API 各有不同请求语义 | P3 候选；逐产品决定，不能由 Elasticsearch 兼容性自动继承计划解析 |
| 图查询 | 中，知识图谱/Agent 场景有价值 | Cypher、nGQL 及其 plan/profile 独立；PROFILE 会执行请求并带来额外开销 | P3 候选；遍历基数、深度、DB hits 和真实耗时分开陈述 |
| 宽列/键值数据访问 | 中低，适用于特定高吞吐服务 | Cassandra CQL 受分区键和主键设计支配；HBase 直接 API 以 row key 为中心 | P3 候选；`ALLOW FILTERING` 等仅在原生模型内解释，不复用 SQL B-tree 规则 |
| 时序/指标查询 | 特定遥测与监控场景相关 | 产品语言、版本和模型差异大；QuestDB/TDengine/IoTDB 等有 SQL，InfluxDB 多代 API/语言，VictoriaMetrics 使用 MetricsQL | P3 候选；SQL 接口走 SQL 方言评估，专有语言另评；VictoriaMetrics 查询属于监控/指标邻接领域 |
| 消息队列 | 运行系统重要，但不是数据库查询分析 | 重点是生产/消费、吞吐、积压、分区和投递保证 | 范围外；不建立 Kafka/Pulsar/RocketMQ/RabbitMQ/MQTT 分析引擎 |
| 注册/配置/协调 | 运行系统重要，但不是数据查询分析 | 重点是服务发现、配置、租约、协调和集群状态 | 范围外；不建立 etcd/ZooKeeper/Nacos/Consul 分析引擎 |

### 证据边界

- **静态请求**：只能证明请求形态和已知复杂度；未提供 schema、mapping、索引或统计时，不判断“索引缺失”。
- **计划**：只报告来源计划明确给出的算子/阶段/扫描/索引事实和估算；不同产品的节点名称和估算含义不统一。
- **单次运行记录**：保留产品、版本、运行模式、计时边界、单位、时间点和是否采样；不将 shard 时间、server execution time 或 profiler 组件耗时冒充客户端端到端延迟。
- **聚合指标**：保留来源提供的窗口、数量、分位数/汇总定义、完整度、过滤阈值和丢样风险；缺失样本不能解释为“没有慢查询”。
- **大键/热键**：静态 Redis 命令无法证明某个 key 的 bytes、元素数或访问频率；这些结论必须来自导入观测，完整度和采集范围一并展示。
- **ANN 检索质量**：低延迟或索引命中不等于检索有效；性能评价必须与 recall/相关性和请求过滤范围一起解释。

### P1/P2 的官方依据与具体含义

**MongoDB。** 官方 explain 文档区分 query planner 与 `executionStats`，并说明 `COLLSCAN`、`IXSCAN`、`totalDocsExamined`、`totalKeysExamined` 等字段；执行统计对应获胜计划的执行数据，字段结构会随查询引擎和版本改变。Profiler 基于 `workingMillis` 判断慢操作，计时不等于端到端时延，启用会影响性能与磁盘使用。后续契约应采用显式 MongoDB/BSON 请求、pipeline、可选 schema/index 目录及版本化 explain/profiler 输入；不从 `$lookup` 单独断言“联表风暴”。

来源：[MongoDB 8.0 Explain Results](https://www.mongodb.com/docs/v8.0/reference/explain-results/)、[MongoDB 8.0 Database Profiler](https://www.mongodb.com/docs/v8.0/tutorial/manage-the-database-profiler/)。

**Elasticsearch。** 官方资料把 shard 级 search slow log 与请求级 Query logging 区分开；Query logging 的可用性受发行版本/部署方式影响，且可能丢样。Profile API 提供搜索组件诊断，但有额外开销且不包含网络和排队时间。后续契约以 Query DSL 为独立输入；索引相关结论须有 mapping 或来源计划事实，不能按 SQL 的 B-tree 假设报告“未命中索引”。

来源：[Profile search requests](https://www.elastic.co/docs/reference/elasticsearch/rest-apis/search-profile)、[Slow query and index logging](https://www.elastic.co/docs/deploy-manage/monitor/logging-configuration/slow-logs)、[Query logging](https://www.elastic.co/docs/deploy-manage/monitor/logging-configuration/query-logs)。

**Redis/Valkey。** Redis `SLOWLOG` 记录命令执行时间，不包含客户端通信与回复发送；`SCAN` 是增量遍历，但完整迭代仍覆盖 keyspace；`redis-cli --bigkeys` 属于键空间分析工具。Valkey 使用 RESP 命令协议，但兼容性不能视为永不分叉的 Redis 同义词。

来源：[Redis SLOWLOG GET](https://redis.io/docs/latest/commands/slowlog-get/)、[Redis SCAN](https://redis.io/docs/latest/commands/scan/)、[Redis CLI](https://redis.io/docs/latest/manual/cli/)、[Valkey RESP](https://valkey.io/topics/protocol/)。

**向量检索。** Qdrant 的 payload index 服务于过滤和查询策略选择；Milvus 区分 standard/iterative filtering；Weaviate 区分向量、BM25、hybrid 与 rerank；Chroma 请求包含向量查询、metadata/document filter 和 top-k。共同点只是“向量/过滤检索”，不意味着共享语法、执行计划或召回语义。

来源：[Qdrant indexing](https://qdrant.tech/documentation/indexing/)、[Milvus filtered search](https://milvus.io/docs/filtered-search.md)、[Weaviate search](https://docs.weaviate.io/weaviate/search)、[Chroma Collection API](https://docs.trychroma.com/reference/python/collection)。

## 截图全量盘点

下表按截图左侧九个类别列出全部卡片。状态针对连弩路线，不代表 DBX 或任何厂商的产品承诺。

| 截图类别 | 完整卡片清单 | 分析模型与连弩路线 |
| --- | --- | --- |
| 关系型数据库（16） | MySQL、PostgreSQL、SQL Server、Oracle、MariaDB、Firebird、CockroachDB、DB2、Informix、JDBCX、Cloud Spanner、IRIS、InterSystems Caché、Custom (MySQL)、Dolt、Custom (PostgreSQL) | MySQL/PostgreSQL/SQL Server/Oracle 属现有 SQL 方言；MariaDB、Firebird、CockroachDB、DB2、Informix、Cloud Spanner、IRIS、Caché、Dolt 走具体 SQL/产品模式评估。Spanner 明确有 GoogleSQL 与 PostgreSQL 两种模式；IRIS/Caché 的对象/Globals API 不由 SQL 自动覆盖。JDBCX 按通用连接入口处理；两个 Custom 卡片是连接模板，不是独立引擎。 |
| 数仓分析（25） | Apache Cloudberry、ClickHouse、Databend、Databricks SQL、SAP HANA、Teradata、Vertica、Exasol、Doris、SelectDB、StarRocks、Redshift、Snowflake、Trino、PrestoSQL、Hive、Apache Kyuubi、Apache Impala、Apache Spark、Dremio、BigQuery、Kylin、Apache Ignite、Salesforce、Apache Phoenix | ClickHouse/Databricks SQL/Teradata/Redshift/Snowflake/Hive/Spark/BigQuery 对应现有 SQL 方言；其余 SQL 引擎或 SQL API 逐产品评估。Kyuubi 是多租户 SQL 网关，按底层 SQL 引擎分析；Apache Phoenix 是 HBase 上的 SQL 层；SelectDB 基于 Apache Doris，云服务差异仍需产品轮廓；Ignite 的 SQL 与 key-value API 不合并。Salesforce 是 SaaS 连接器，非数据库分析引擎。 |
| 国产数据库（22） | OpenTenBase、TiDB、OceanBase、GoldenDB、TDSQL、PolarDB (MySQL)、GreatSQL、GBase、openGauss、GaussDB、KWDB、KingbaseES、HighGo、UXDB、YashanDB、Vastbase、Dameng、Inceptor、ArgoDB、SUNDB、OSCAR、XuguDB | 作为 SQL/SQL-like 产品与模式候选，不按“国产数据库”共用 AST 或规则。OceanBase、TDSQL、GBase 等须先确定子产品、兼容模式和版本；TiDB 虽兼容 MySQL 协议/常见语法，其 EXPLAIN 与 MySQL 有差异；KWDB 需按其时序/关系 API 再判定。截图类别不是兼容性证据。 |
| 轻量数据库（7） | SQLite、RQLite、Turso、Cloudflare D1、DuckDB、Microsoft Access、H2 | SQLite/DuckDB 对应现有 SQL 方言；RQLite、Turso/libSQL、Cloudflare D1 按 SQLite 兼容范围及产品限制评估；Access/Jet-ACE 与 H2 作为各自 SQL 产品候选。边缘/嵌入式部署特性不改变核心 SQL 契约，也不自动授权核心做文件 IO。 |
| 文档/缓存/检索（12） | Redis、Valkey、MongoDB、Amazon DynamoDB、Elasticsearch、Easysearch、Apache Solr、Apache CouchDB、Meilisearch、Apache HBase、Manticore Search、Cassandra | MongoDB=P1 文档/聚合引擎；Elasticsearch=P1 Query DSL；Redis/Valkey=P2 命令与缓存观测；其余按不同模型候选：DynamoDB API/PartiQL 子集、Easysearch 的 ES API 兼容轮廓、Solr 请求解析器、CouchDB Mango/views、Meilisearch 搜索 API、Manticore Search API/SQL 模式、HBase row-key API、Cassandra CQL。不得互相继承规则或计划。 |
| 图谱/向量（6） | Qdrant、Milvus、Weaviate、ChromaDB、Neo4j、NebulaGraph | Qdrant/Milvus/Weaviate/Chroma 属 P2 高价值向量检索候选，按产品分别定义 filter/ANN/hybrid/recall 语义；Neo4j/Cypher 与 NebulaGraph/nGQL 属 P3 图查询候选，各自计划/profile 单独解释。 |
| 时序数据库（6） | QuestDB、TDengine、CnosDB、Apache IoTDB、InfluxDB、VictoriaMetrics | QuestDB、TDengine、CnosDB、IoTDB 有 SQL/SQL-like 查询面，先走产品方言评估并补时间窗口、序列基数等模型证据；InfluxDB 按 v1/v2/v3 区分 InfluxQL、Flux、SQL 与 API；VictoriaMetrics 使用 MetricsQL，属于监控/指标语言候选，不进入 SQL 主干。非 SQL 时序能力列 P3。 |
| 消息队列（5） | Apache Pulsar、Apache Kafka、Apache RocketMQ、RabbitMQ、MQTT | 消息协议、生产/消费、拓扑、积压和投递语义；不纳入数据库访问分析引擎。可由外部系统作为上下文关联，不在核心做队列管理或监控。 |
| 注册与配置（4） | etcd、Apache ZooKeeper、Nacos、Consul | 服务发现、配置、协调和租约 API；不纳入连弩分析引擎。 |

### 清单中的特殊归类

- **现有 SQL 方言不等于全生态 SQL 支持。** 截图中未列入现有 14 种的 SQL 产品，须按方言/模式/版本和计划来源评估。TiDB 文档明确其 MySQL 兼容存在功能差异，且执行计划输出与 MySQL 不同；Spanner 文档明确区分 GoogleSQL 与 PostgreSQL。
- **兼容 API 不等于同一计划格式。** Easysearch 文档声明 Elasticsearch API 兼容范围，并列出版本及功能差异；不能直接复用 Elasticsearch 的内部计划事实。相同约束适用于其他 fork、云服务和兼容产品。
- **产品实现可能跨多种操作模型。** DynamoDB 提供 API 与受限 PartiQL；Cloud Spanner 有两种 SQL 方言并带图等产品能力；Apache Ignite 同时有 SQL 与 key-value；按请求 API 定界，不能按品牌名称给出一个万能“引擎支持”结论。
- **SQL 网关/SQL-on-NoSQL 不是新 SQL 语法家族。** Kyuubi 依据下游 SQL 执行引擎；Phoenix 是 HBase SQL 层但有自己产品/版本及 HBase 计划语义；SelectDB 基于 Doris，仍需区分云服务与内核版本。
- **连接模板不能生成支持声明。** JDBCX、Custom (MySQL)、Custom (PostgreSQL) 只确定连接方式或预选方言，底层产品和模式仍必须明确。

## 架构选项比较

| 方案 | 复杂度 | 性能/依赖 | 兼容与迁移 | 测试与维护 |
| --- | --- | --- | --- | --- |
| 保持 SQL-only | 最低 | 无新增核心开销 | 零迁移 | 无法表达文档、搜索、缓存和 AI 检索数据访问风险 |
| 将所有产品塞入 SQL `Dialect` | 初期表面较省，后续分支增长 | 可能出现翻译成本和语义误判 | 混淆 SQL 方言与非 SQL API | 每个产品的差异渗入共用规则，反例与维护成本上升 |
| 建立万能查询/计划 AST | 高 | 统一树有转换成本并丢失来源节点含义 | 新字段改变会影响所有模型契约 | 容易验证归一化而非产品事实，模型差异仍需例外 |
| 模型独立契约，共享严格同义的证据外壳 | 中 | 纯核心无数据库驱动与 IO | 保留 SQL API，新模型增量进入 | 模型独立语料，入口调用同一逻辑，边界可检查 |
| 立即为每个产品拆 crate | 高 | 依赖隔离好，但增加构建组合 | 绑定/入口需协调多包 | 多仓/包版本与门面数量增加，当前规划阶段收益不足 |

**选择：** 在纯核心中以数据访问模型隔离输入、规则和结果，先不按每个产品拆 crate。只有模型专属解析依赖违反 WASM、许可证、unsafe 或构建边界时，才为该模型拆纯库 crate。公共报告只承载可统一定义的来源、时间范围、完整度和单位；不统一 AST、计划算子和风险事实。

## 官方资料与依据

- SQL 产品模式： [TiDB MySQL compatibility](https://docs.pingcap.com/tidb/stable/mysql-compatibility/)、[Cloud Spanner SQL dialects](https://docs.cloud.google.com/spanner/docs/choose-googlesql-or-postgres)、[Apache Phoenix](https://phoenix.apache.org/docs/)、[Apache Kyuubi](https://kyuubi.apache.org/)、[SelectDB 与 Doris](https://docs.selectdb.com/cloud/26.x/getting-started/overview/)。
- 文档与搜索请求模型： [DynamoDB PartiQL](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/ql-reference.html)、[CouchDB Mango](https://docs.couchdb.org/en/stable/ddocs/mango.html)、[Solr query parsers](https://solr.apache.org/guide/solr/latest/query-guide/query-syntax-and-parsers.html)、[Easysearch overview](https://docs.infinilabs.com/easysearch/main/docs/overview/)、[Easysearch compatibility](https://docs.infinilabs.com/easysearch/v2.4.0/docs/deployment/config/configuration_file/)。
- 宽列与图： [Cassandra CQL](https://cassandra.apache.org/doc/latest/cassandra/developing/cql/dml.html)、[Neo4j execution plans](https://neo4j.com/docs/cypher-manual/current/planning-and-tuning/execution-plans/)、[NebulaGraph EXPLAIN/PROFILE](https://docs.nebula-graph.com.cn/3.8.0/pdf/NebulaGraph-CN.pdf)。
- 时序/指标： [QuestDB query and SQL](https://questdb.com/docs/query/overview/)、[TDengine SQL](https://docs.tdengine.com/cloud/programming/query/)、[IoTDB query performance](https://iotdb.apache.org/UserGuide/latest-Table/User-Manual/Query-Performance-Analysis_apache.html)、[InfluxDB version and language matrix](https://docs.influxdata.com/platform/)、[VictoriaMetrics MetricsQL](https://docs.victoriametrics.com/metricsql/)。

## 研究限制

- 截图来自连接选择 UI；卡片名称和 UI 类别只用于完整盘点，不证明协议、部署方式、产品版本或兼容范围。
- 本轮没有启动任何数据库、执行查询、导入真实计划或测量采集开销。
- 对国产数据库和连接目录中的每个产品未逐项验证厂商 SQL 兼容矩阵；这些项目在路线中明确保持“SQL 产品评估”，不作为已支持或兼容声明。
- 官方文档中 Profile/Explain/Slow log 的产品版本、默认开关、计时边界和输出稳定性不同；后续具体引擎变更须冻结目标版本并保存版本化样例。
