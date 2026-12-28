# 决策记录（ADR，按域成篇）

2026-12-14 起，决策记录按域成篇：一篇覆盖一个 change 批次（或工程批次）的全部决策，
原 73 篇分篇按编号并入各篇的 `## ADR-XXXX` 小节（原编号、标题、正文原样保留，
全仓源码与文档里的 `ADR-XXXX` 引用可直接 grep 到位）。原始分篇的文件级历史见 git。
新增决策按所属域追加到对应篇的末尾，不再逐微决策单独开档。

| 篇 | 并入范围 | 域 | 日期 |
| --- | --- | --- | --- |
| [ADR-0001](ADR-0001-foundation.md) | 原 ADR-0001~0009 | 001 基础判定：契约、门禁与适配 | 2026-12-12~2026-12-13 |
| [ADR-0010](ADR-0010-evidence-registry.md) | 原 ADR-0010~0012 | 002 证据等级、函数登记与差分裁判 | 2026-12-13 |
| [ADR-0013](ADR-0013-name-resolution.md) | 原 ADR-0013~0018 | 003 名字解析、目录、血缘与解释 | 2026-12-13 |
| [ADR-0019](ADR-0019-rule-framework.md) | 原 ADR-0019~0027 | 004 规则框架、内容扫描与统一分析 | 2026-12-13 |
| [ADR-0028](ADR-0028-formatter.md) | 原 ADR-0028~0033 | 005 格式化器 | 2026-12-13 |
| [ADR-0034](ADR-0034-row-filter.md) | 原 ADR-0034~0039 | 006 行级过滤、执行限额与策略分层 | 2026-12-13 |
| [ADR-0040](ADR-0040-integrations.md) | 原 ADR-0040~0043 | 007 集成面：MCP、HTTP 边车与数据库确认 | 2026-12-13 |
| [ADR-0044](ADR-0044-language-bindings.md) | 原 ADR-0044~0050 | 008 多语言接口与 C ABI | 2026-12-13 |
| [ADR-0051](ADR-0051-dev-tools.md) | 原 ADR-0051~0055 | 009 开发者工具与配置 | 2026-12-13 |
| [ADR-0056](ADR-0056-assurance.md) | 原 ADR-0056~0064 | 010 质量保障：属性、覆盖、威胁与供应链 | 2026-12-13 |
| [ADR-0065](ADR-0065-release.md) | 原 ADR-0065~0069 | 011 发布工程、版本政策与作品集 | 2026-12-13 |
| [ADR-0070](ADR-0070-engineering-baseline.md) | 原 ADR-0070~0073 | 工程基线：门禁对齐、MSRV 与全量评审批次 | 2026-12-13 |
| [ADR-0074](ADR-0040-integrations.md) | 0074 | 014 mapper 面：MyBatis XML 静态抽取（DOLLAR 单拦截码） | 2026-12-15 |
| [ADR-0075](ADR-0051-dev-tools.md) | 0075 | 015 语言服务器框架重裁决：lsp-server 采纳（推翻 009 否决） | 2026-12-15 |
| [ADR-0076](ADR-0040-integrations.md) | 0076 | 016 MCP 服务：rmcp 3.14、注册表上架 | 2026-12-15 |
| [ADR-0077](ADR-0044-language-bindings.md) | 0077 | npm scope 定名 @qiuyefei 与 staged publishing | 2026-12-15 |
| [ADR-0078](ADR-0040-integrations.md) | 0078 | 018 mapper 面：重复 id 拒绝与 choose 变体预算 64 | 2026-12-16 |
| [ADR-0080](ADR-0019-rule-framework.md) | 0080 | 018 查询计划分析：独立证据通道与 PLAN 编号 | 2026-12-16 |
| [ADR-0081](ADR-0044-language-bindings.md) | 0081 | 018 explain → interpret 迁移与 C ABI 2 | 2026-12-16 |
| [ADR-0082](ADR-0019-rule-framework.md) | 0082 | 021 autofix：修法表示、安全分级与复检回滚 | 2026-12-17 |
| [ADR-0083](ADR-0044-language-bindings.md) | 0083 | 019 C 面加式扩展与 c-abi 规格对账 | 2026-12-17 |
| [ADR-0084](ADR-0044-language-bindings.md) | 0084 | 019 liannu-java：FFM、最低 JDK 22 | 2026-12-17 |
| [ADR-0085](ADR-0044-language-bindings.md) | 0085 | 019 liannu-go：cgo、契约生成结构体、AddCleanup 兜底 | 2026-12-17 |
| [ADR-0086](ADR-0019-rule-framework.md) | 0086 | 019 工作负载分析：零 IO 内核、宿主采集开关与 observed_input 口径 | 2026-12-17 |
| [ADR-0087](ADR-0001-foundation.md) | 0087 | 020 多模型数据访问路线：模型独立契约，不做万能 AST；043 Memcached 契约落地 | 2026-12-17 |
| [ADR-0088](ADR-0001-foundation.md) | 0088 | 023 标识符匹配语义：方言事实 + 单一共享匹配函数，find_table 签名破坏 | 2026-12-17 |
| [ADR-0089](ADR-0070-engineering-baseline.md) | 0089 | 归档长尾清单全量处置：194 条逐项裁决 | 2026-12-18 |
| [ADR-0090](ADR-0001-foundation.md) | 0090 | 031 多模型证据外壳：字段白名单即宪法，负载单一挂载点 | 2026-12-23 |
| [ADR-0091](ADR-0001-foundation.md) | 0091 | 032 MongoDB 契约落地：Extended JSON v2 词表封闭与运算符零上报 | 2026-12-23 |
| [ADR-0092](ADR-0001-foundation.md) | 0092 | 033 Elasticsearch 契约落地：封闭字段面与 hedging 措辞纪律 | 2026-12-23 |
| [ADR-0093](ADR-0001-foundation.md) | 0093 | 034 Redis 契约落地：官方元数据登记表与容器子命令归一 | 2026-12-23 |
| [ADR-0094](ADR-0001-foundation.md) | 0094 | 035 Milvus 契约落地与向量首产品选定 | 2026-12-23 |
| [ADR-0095](ADR-0001-foundation.md) | 0095 | 剩余 SQL 与非 SQL 产品路线候选收口：全部裁决不做 | 2026-12-23 |
| [ADR-0096](ADR-0040-integrations.md) | 0096 | HTTP 边车旧路由漂移按既有契约补齐 | 2026-12-23 |
| [ADR-0097](ADR-0051-dev-tools.md) | 0097 | 015-7.3 不设独立 VS Code 人工验收门禁 | 2026-12-23 |
| [ADR-0098](ADR-0070-engineering-baseline.md) | 0098 | semver-checks 保持 0.52.0 并修正发布门禁判据与触发器 | 2026-12-23 |
| [ADR-0099](ADR-0070-engineering-baseline.md) | 0099 | CTE 可见性单源化与比较语义统一（identifier_matches 单源） | 2026-12-27 |
| [ADR-0100](ADR-0070-engineering-baseline.md) | 0100 | lineage 登记为第六个树消费边界模块 | 2026-12-27 |
| [ADR-0101](ADR-0070-engineering-baseline.md) | 0101 | PyPI 发布工作流落地与门禁清单单源化（gates.yml 可复用） | 2026-12-28 |

原编号 → 篇的映射：0001~0009→0001；0010~0012→0010；0013~0018→0013；0019~0027→0019；
0028~0033→0028；0034~0039→0034；0040~0043→0040；0044~0050→0044；0051~0055→0051；
0056~0064→0056；0065~0069→0065；0070~0073→0070。
