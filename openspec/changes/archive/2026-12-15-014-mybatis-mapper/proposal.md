# 014 MyBatis mapper 面：mapper XML 静态抽取与骨架判定

## Why

MyBatis 是 Java 生态最主流的持久层模板：mapper XML 里的 SQL 是「占位符 + 动态标签 + 字符串拼接」的模板文本，不是纯 SQL——内核判定入口只认 SQL 文本，直接喂 XML 审不了。而 `${}` 字符串拼接恰恰是 MyBatis 生态的第一大注入来源（官方文档明确警告 `#{} / ${}` 之别；`order by ${column}`、`like ${q}`、`in (${})` 是公开漏洞与审计报告里的常客）。把 mapper XML 变成连弩的一个输入面：模板里每一段静态 SQL 都过同一内核、同一规则，`${}` 按语义分类出注入点 finding，并保留字节级位置映射——这同时是后续 LSP 对 XML 文件出诊断的数据接口。

## What Changes

- 新 crate `crates/liannu-mapper`（依赖 `liannu`）：mapper XML 抽取 → 语句清单 → 骨架化 → 逐骨架过内核 → 汇成 mapper 报告；XML 解析依赖只进这个 crate，内核零 IO 与 `#![forbid(unsafe_code)]` 面不变
- 抽取语义（拍板 scope 的展开）：
  - statement 元素 `select / insert / update / delete` 与 `<selectKey>`、`<sql id>` 片段全部纳入；CDATA 段按 SQL 文本、XML 注释跳过
  - `<include refid>` 递归展开（跨 namespace 全限定 refid 支持、展开环检测、缺失片段 fail-closed 报 finding）；`<include>` 的 `<property>` 子元素按 include 期属性替换语义处理
  - 动态标签保守骨架化：`<where>/<set>/<trim>` 按输出规则模拟关键字与覆写剥离，`<foreach>` 按 open/separator/close 形状展开（属性值一并扫 `${}`），`<if>/<choose>/<when>/<otherwise>` 不判 OGNL 条件、以全分支覆盖保证每段文本都被分析
  - `#{}`（含 `,jdbcType=…` 等参数属性与嵌套属性）归一化为占位符；`${}` 保留原文并出注入点 finding，`<sql>` 片段内的 `${}` 按 include 期属性替换语义单独分类
  - 片段字节位置映射：报告里每个 finding 与每个骨架片段都能回指 mapper 文件的原始字节位置（`Position{line,column,offset}` 同内核口径）——LSP 的数据接口
- 契约：`MapperReport` 类型入核心库（纯数据；序列化确定性口径不变），`contracts/mapper.schema.json` 由 `gen_contracts` 生成、`contracts_sync` 守卫覆盖
- CLI：`liannu mapper` 子命令（文件/目录入参，方言必填，`--format json` 与人读两态，退出码沿用三态）
- 语料：`corpus/mapper/`（XML fixtures + 期望输出，冻结判定），覆盖 CDATA、include/property、动态标签、`${}` 各分类、畸形 XML 的 fail-closed 路径
- ADR：ADR-0074（mapper 面归属与骨架化机制）追加到 `docs/adr/ADR-0040-integrations.md` 篇末；XML 库选型与 `${}` 分类依据一并留痕

## Capabilities

### New Capabilities

- `mybatis-mapper`：mapper XML 静态抽取、骨架判定、`${}` 分类、位置映射、CLI 子命令与 mapper 语料回放——一个能力域承载这套输入面

### Modified Capabilities

（无——`cli` 等既有规格不因新子命令改动要求；mapper 子命令的行为要求全部落在新能力域。）

## Impact

- 新 crate `crates/liannu-mapper` + CLI 子命令；XML 解析库（选型见 design）只出现在该 crate 的依赖里
- 核心库新增纯数据契约类型与对应 JSON Schema（`gen_contracts` 一并生成）；内核的解析器面、规则、方言包、既有契约不变
- wasm / node / python / c 各绑定与既有语料（1979 条）不受影响——mapper 面暂不进绑定接口面
- 新增判定类别（`${}` 注入点等）的依据：MyBatis 官方文档对 `${}` 的警告与公开注入模式清单（见 design.md 的证据一节），非凭推测扩规则面
- 新语料是独立冻结集（`corpus/mapper/`），不动 1979 条既有冻结语料的任何一条

## Non-goals

- **OGNL `test=` 表达式求值**：静态抽取不判条件真假。理由：求值需要参数与运行时语义，超出确定性静态审计的边界；保守骨架化用全分支覆盖达成「每段文本至少被分析一次」的安全性质，条件求值是不必要的精度
- **Java 注解 SQL（`@Select/@Insert/...`）**：那是 Java 源码解析问题，不属于 mapper XML 输入面
- **MyBatis-Plus 的 Java API 面（`LambdaQueryWrapper` 等）**：Java SAST 的活。MP 的 mapper XML 本就是标准 MyBatis XML，被本面直接覆盖；`${ew.sqlSegment}` 被 `${}` 注入点规则自然命中
- **运行时求值与连库验证**：零 IO 红线，mapper 面只做纯计算的静态抽取与判定
