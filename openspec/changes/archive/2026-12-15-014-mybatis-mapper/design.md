# Design

## Context

内核（`liannu`）是纯同步零 IO 的 SQL 引擎：`Engine::new(dialect, EngineOptions)` + `check(sql, &Policy) -> Report`，报告的 finding 自带 `Span/Position{line,column,offset}` 字节口径（`crates/liannu/src/report.rs:348`）。mapper 面不改内核，只做「XML → 语句 → 骨架 → 逐骨架过内核 → 汇总报告」的编排。语义依据全部经官方文档与 MyBatis 源码核实（`XMLScriptBuilder` / `XMLIncludeTransformer` / `TrimSqlNode` / `ForEachSqlNode` / `SqlSourceBuilder`），与直觉相悖的关键事实：

1. **`${}` 双阶段**：include 装载期先用 `PropertyParser` 消费片段文本与片段内元素属性值里能匹配的 `${}`（未提供 property 的 key 原样保留），**剩余的 `${}` 全部落入运行时 OGNL 求值拼接**（null 求值为空串）；`configuration` 全局 variables 只在装载期可见（本面没有 config.xml，全局变量一律不可用 → 相关 `${}` 归运行时）。
2. **foreach 的 open/separator/close 是字面属性文本**，不做运行时 `${}` 求值；body 里 `#{item}` 逐轮改写为占位符。
3. **`<where>/<set>/<trim>` 只剥首个命中**（AND/OR 及 `\n\r\t` 变体、大小写不敏感；set 剥尾逗号；overrides 按 `|` 切分、空白敏感），内容空白时整个关键字都不输出。
4. **choose 互斥**（首个命中 when 胜出），>1 个 otherwise 是构建期错误；MyBatis 对 include 环**无保护**（运行时栈溢出）。
5. `<selectKey>` 注册为独立语句（id + `"!selectKey"`）；语句 SQL 文本只来自元素内容，属性永不拼进 SQL，唯一例外 `lang` 属性切换语言驱动（本面不支持 → finding）。

## Goals / Non-Goals

**Goals:**
- mapper XML 的确定性静态抽取与骨架判定，位置全部回指原始字节
- 新 crate 承载全部 XML 逻辑；内核与既有绑定零改动
- 契约单一来源：`MapperReport` 由 Rust 类型派生 schema，`gen_contracts` 统一生成

**Non-Goals:**
- OGNL 求值（test= 与 `${}` 的运行时求值都不做）——静态审计的确定性边界
- Java 注解 SQL、MyBatis-Plus Java API 面——Java SAST 的活
- mapper 面进 wasm/node/python 绑定接口面——本 change 只交付库 + CLI

## Decisions

### D1 归属与布局

新 crate `crates/liannu-mapper`（依赖 `liannu` + `roxmltree`）；`liannu-cli` 增依赖并加 `mapper` 子命令。`MapperReport`/`MapperFinding`/`MapperCode` 等纯数据契约类型放核心库 `liannu`（与 012 的 `FormatReport`/`ExecutePlan` 同例——`gen_contracts` 是 liannu 的 example，反向依赖不成立），抽取与编排逻辑全部在 liannu-mapper。XML 解析依赖只进 liannu-mapper，内核零 IO 面与 wasm 编译证明不动。

### D2 XML 解析库

`roxmltree = "0.21.3"`，默认特性（含 `positions`），`parse_with_options + allow_dtd: true`。选型依据（调研实测）：候选中唯一提供属性值字节段的库；`#![forbid(unsafe_code)]` + `#![no_std]` + 仅 memchr 依赖（与本仓红线同构）；wasm32 实测编译通过；MIT OR Apache-2.0；2026-12-11 发版、维护活跃。fail-closed 语义同向：默认拒 DTD/未声明前缀/未定义实体，外部 DTD 永不取回（mapper 惯例 DOCTYPE 需显式 `allow_dtd: true`，零网络）。落地注意：`${}`/`#{}` 的精确位置以「元素 range 剥掉起止标签后的内部原始字节」重扫为准（绕开上游 issue #156 合并文本 range 只含首段的缺陷）；纯 CDATA 节点 range 含 9+3 字节定界符需修正；`text_pos_at` 是 O(offset) 扫描，行列表自建（每文件一次行首索引 + 二分），字节偏移为内部唯一真值。

### D3 语句模型

语句身份 = `(namespace, id, databaseId)`：同 id 的 databaseId 变体全部抽取、全部分析（静态面不知道运行时 databaseId，保守全析）。`<sql>` 片段同规则注册进片段表（`BTreeMap<(namespace, id), Vec<(databaseId, 节点)>>`，解析时同 databaseId 优先、无 databaseId 兜底、都无则 unresolved）。selectKey 独立成条（`id+"!selectKey"`），只允许出现在 insert/update。文本采集 = 元素内容字节段内重扫（D2），XML 注释节点直接跳过；空白文本节点原样保留（EmptySqlNode 行为）。空语句（无可析文本）出 finding。

### D4 include 展开与属性替换

展开算法：语句 → 按 refid 解析规则取片段（含 `.` = 全限定，否则拼当前 namespace）→ 片段深展开（嵌套 include 递归）→ 产物是一列「文本片 + 片段内元素属性值经属性替换后的片」。**环检测**：当前展开路径上的 `(namespace, id)` 集合，重复即 error finding 并停止该分支（不照搬 MyBatis 的栈溢出）。**属性替换**：include 的 `<property>` 构造变量表（同名声明两次按 MyBatis 报错处理为 finding）；片段文本与片段内元素属性值逐 `${}` 查表——命中则替换，替换文本的来源位置 = `<property value>` 的属性值字节段；未命中的 `${}` 原样保留并标记为运行时拼接点。refid 自身的 `${}` 先经同一变量表解析，解不出 → error finding。

### D5 骨架生成

骨架 = 片表（piece table）：每片 `{ skeleton_range, source: 文件序号 + 字节段 }`，合成片（关键字、`?` 占位符）标注来源元素。算法：

- **文本片**按文档序拼接；`<if>` 内容始终纳入；`<bind>` 不产文本，`name` 进语句内绑定域。
- **where/set/trim 模拟**：内容片 trim 后非空才输出 prefix（`WHERE`/`SET`/trim 的 prefix）；首个 override 命中剥除（AND/OR 换行变体、大小写不敏感；set 只剥尾逗号；trim overrides 按 `|` 切分、空白敏感）。合成关键字片的位置 = 标签元素 range。
- **foreach**：`open + body + separator + body + close`（两轮重复，保证 separator 属性文本进入骨架被内核分析；两轮 body 的重复 finding 按 `(code, 文件, 字节段)` 去重）。
- **choose**：有界变体集——主骨架取每个 choose 的首个分支；对每个 choose 的其余分支各产一条变体骨架（该 choose 换枝、其余 choose 保持主选择）。骨架总数 = 1 + Σ(分支数−1)，每段分支文本至少出现在一条骨架；互斥分支不拼接。
- **`#{}` 归一化**：token 扫描（`${`/`#{` 到首个配对 `}`，镜像 MyBatis `GenericTokenParser` 的无嵌套语义）；`#{…}` → 合成占位符片（位置 = 原 `#{}` 字节段），属性列表与嵌套导航原样接受；`#{(}` 圆括号形式 → finding；`#{…}` 内部的 `${…}` 先于外壳被标记为注入点（参数路径控制）。占位符形态统一 `$N`（按骨架内出现序编号）——探针实测 `?` 在 postgres/redshift 方言不解析、`$N` 全 14 方言可解析（见 docs/corpus-review.md mapper 节）。
- **`${}` 分类**：D4 属性替换已消费的不标；其余全部 → `DOLLAR` 注入点（block 级），参数里的 context 区分四类：`text`（普通文本）、`bind_ref`（引用 bind 变量名）、`wrapper`（`ew.customSqlSegment`/`ew.sqlSegment` 具名识别，说明含 WHERE 差异）、`param_path`（`#{}` 内部）。顶层 `${}` 在骨架中同样化为 `$N` 占位符（锚 = 原 `${}` 字节段）：保留原文会让每条带 `${}` 的语句都落 PARSE_ERROR、淹没真实信号；化为占位符后周边结构照常分析，注入点信号由 DOLLAR finding 承载（原文在 params.token）——规格场景「骨架保留原文**或其具名分类**」允许此形态。

**骨架可解析性**：骨架以可解析为目标（关键字模拟 + 占位符归一化），但解析失败不静默——内核 verdict=ERROR 原样进报告（spec「解析失败不静默」）。已知不可解析的形态（如语句骨架语义残缺）不是错误状态，是诚实的 ERROR。

### D6 位置映射

片表是唯一映射机构：内核 finding 的 `Span`（骨架坐标）→ 片表二分 → 源文件字节段 → 每文件行首索引换算 `Position{line,column,offset}`。合成片映射到产生它的元素 range（`WHERE` → `<where>` 标签，`?` → 原 `#{}` 字节段——后者其实有精确来源）。实体的解码文本与原始字节不同——片表存原始字节段，`${}` 扫描在原始字节上做（`&lt;` 等转义不产生假 token）。

### D7 MapperReport 契约

类型入核心库（D1）。字段（声明序即序列化序）：`contract_version`、`engine_version`、`dialect`、`dialect_tier`、`dialect_evidence`、`verdict`、`reason`、`file_count`、`statement_count`、`files: Vec<MapperFileReport>`、`statements: Vec<MapperStatement>`、`findings: Vec<MapperFinding>`。**不带路径**（红线）：文件以输入序号标识（库接口按传入切片序，CLI 按路径字典序排序后传入——两次调用同输入逐字节一致）。mapper 级 finding（码表 `MapperCode`，文案英文）：`DOLLAR`(block)、`INCLUDE_CYCLE`、`INCLUDE_UNRESOLVED`、`XML_UNPARSABLE`、`UNKNOWN_ELEMENT`、`EMPTY_STATEMENT`、`NAMESPACE_MISSING`、`LANG_UNSUPPORTED`、`PARAM_EXPR_INVALID`、`OTHERWISE_DUPLICATE`（后九者 error），字段 `(code, severity, message, file, statement?, location?, params, suggestion)`，排序键 `(file, statement, span.offset, code)`。**内核 finding 的嵌入**：不复制内核码表（漂移风险）——每语句携带 `skeletons: Vec<SkeletonResult>`，`SkeletonResult` 含 verdict/reason 与 `findings: Vec<SourceFinding>`；`SourceFinding` 直接复用内核 `Code` 枚举（单一来源），location 为映射回源文件坐标的 `Span`。verdict 派生与内核同构：存在 error 级 mapper finding 或任一骨架 ERROR → ERROR（ERROR 优先于 BLOCKED）；有 block → BLOCKED；否则 PASS。`${}` 注入点的依据留痕：MyBatis 官方文档对 `${}` 的 SQL 注入警告 + 调研收集的公开注入模式（order by/like/in/表名/bind+`${}`/foreach `${item}`/PageHelper orderBy）——非凭推测扩面。

### D8 CLI 与语料

`liannu mapper --dialect <d> [--format json] <path>...`：文件或目录（目录递归 `*.xml`、按路径字典序），方言必填（缺 → 退出码 2），stdin 不接入（文件面）。JSON 输出 = MapperReport 规范序列化逐字节；人读输出 verdict + 每条 finding 的码、位置、message。退出码三态沿用。语料 `corpus/mapper/`：`cases/*.xml`（fixture 文件，文件名即用例 id）+ `expected.jsonl`（期望 MapperReport 原文）；回放测试在 liannu-mapper `tests/mapper_replay.rs`；判定记录进 `docs/corpus-review.md` 增设 mapper 节，每码一触发例一干净例。覆盖矩阵：CDATA/实体、include 递归+property+残余 ${}、环、缺失片段、九标签全形态、choose 变体、foreach 两轮、`#{}` 全形态（含内嵌 ${}、圆括号）、`ew.*` 具名、bind 两引用、lang、空语句、空 namespace、畸形 XML、DOCTYPE 在场。

### D9 风险与权衡

- **骨架 ≠ 运行时 SQL**：保守骨架是超集近似（if 全纳入、choose 变体化），内核 finding 可能命中运行时不可达的组合——静态审计的已知代价，报告以语句/骨架结构透明呈现，不做可达性剪枝（OGNL 求值禁区）。
- **roxmltree issue #156**（合并文本 range 缺陷）已用「元素 range 剥标签重扫」绕开；上游修复后可简化，不阻塞。
- **两轮 foreach 的去重**是本面自定规则（MyBatis 无对应物），语料锁行为。
- **跨文件片段**：目录扫描下按文件全集解析；单文件调用遇到外部 refid → INCLUDE_UNRESOLVED（fail-closed，与 MyBatis 装载期报错同向）。
