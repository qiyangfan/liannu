# mybatis-mapper Specification

## Purpose

MyBatis mapper XML 输入面：把「占位符 + 动态标签 + 字符串拼接」的模板文本变成可审计的输入——静态抽取语句与片段、按 MyBatis 真实语义做保守骨架化、逐骨架过同一内核、`${}` 按真实语义分类出注入点 finding、全部结果回指 mapper 文件的原始字节位置（为 LSP 对 XML 文件出诊断铺数据接口）。判定确定性、fail-closed、契约单一来源三条红线在本面原样生效：同一输入经库接口与 CLI 产出逐字节相同的 mapper 报告，解析不了的地方报 error 级 finding 而不是静默放行；XML 解析依赖只出现在抽取 crate，内核零 IO 与 `#![forbid(unsafe_code)]` 面不变。

## Requirements

### Requirement: 语句抽取面

mapper XML 中的 `select` / `insert` / `update` / `delete` 语句 SHALL 全部纳入抽取；`insert` 与 `update` 内的 `<selectKey>` SHALL 作为独立语句抽取（语句标识为父语句 id 加 `!selectKey` 后缀），`delete` 内的 `<selectKey>` 不存在（DTD 内容模型）。语句的 SQL 文本 SHALL 只来自元素内容（TEXT 节点与 CDATA 节点同构处理），SHALL NOT 从任何元素属性取 SQL 文本；XML 注释（`<!-- -->`）SHALL 跳过，不产生 SQL 文本也不产生 finding；`namespace` 属性缺失或为空 SHALL 出 error 级 finding 且该文件内语句 SHALL NOT 产出判定（MyBatis 装载期同样拒绝）。

#### Scenario: 四类语句与 selectKey 全抽取

- **GIVEN** 一个含 select、insert（内嵌 `<selectKey>`）、update（内嵌 `<selectKey>`）、delete 各一条的 mapper 文件
- **WHEN** 抽取语句清单
- **THEN** 清单含六条语句，两个 `<selectKey>` 以 `!selectKey` 后缀独立成条

#### Scenario: XML 注释不产生文本

- **GIVEN** 语句文本里混排 `<!-- order by id -->` 注释与 CDATA 段
- **WHEN** 抽取该语句的骨架
- **THEN** 注释内容不出现在骨架里，CDATA 内容出现在骨架里

#### Scenario: namespace 缺失不放行

- **WHEN** 对根元素无 `namespace` 属性的 mapper 文件做抽取
- **THEN** 输出一条 error 级 finding，且文件内不产出任何语句判定

### Requirement: include 展开与 refid 解析

`<include refid>` SHALL 递归展开为被引用 `<sql>` 片段的文本；refid SHALL 按 MyBatis 规则解析：含 `.` 视为跨 namespace 的全限定名，否则拼当前 namespace 前缀；跨文件的片段引用 SHALL 按调用方提供的文件全集解析。展开 SHALL 自建环检测：自包含或循环 include SHALL 出 error 级 finding 并停止展开该分支（MyBatis 运行时无环保护，直接栈溢出——抽取器不得照搬该行为）。refid 自身允许含 `${}`（经 include 属性上下文解析）；解析不出的 refid SHALL 出 error 级 finding。

#### Scenario: 递归 include 展开

- **GIVEN** `<sql id="cols">a, b</sql>` 与 `<sql id="rows">SELECT <include refid="cols"/> FROM t</sql>`、语句引用 `rows`
- **WHEN** 展开语句
- **THEN** 语句骨架含 `SELECT a, b FROM t`，且展开后的片段能回指原文件字节位置

#### Scenario: include 环报告而非挂死

- **GIVEN** 片段 A 引用 B、B 引用 A（或 A 自引用）
- **WHEN** 展开
- **THEN** 输出 error 级 finding，抽取在有限步内终止，不产生无限骨架

#### Scenario: 缺失片段 fail-closed

- **GIVEN** `<include refid="com.x.Absent"/>` 且文件全集里没有该片段
- **WHEN** 展开语句
- **THEN** 输出 error 级 finding，该语句的骨架不作为判定通过的依据（不得静默丢弃 include 剩余文本继续放行）

### Requirement: include 期属性替换

`<include>` 的 `<property>` 子元素 SHALL 按 MyBatis 装载期属性替换语义处理：被 include 片段的文本节点、CDATA 节点与元素属性值都经属性替换；能匹配的 `${}` 被 property 值消费且 SHALL NOT 出注入点 finding；**未匹配的 `${}` 原样保留**并归入运行时拼接点分类（MyBatis 的真实行为是留原文落入运行时 OGNL 求值，不是报错）。

#### Scenario: include 属性替换与残余 ${}

- **GIVEN** `<sql id="p">${alias}.id</sql>`，一处 include 给 `alias=t1`，另一处不给
- **WHEN** 展开两处
- **THEN** 第一处骨架为 `t1.id`；第二处骨架保留 `${alias}` 原文并出一条运行时拼接（注入点）finding

### Requirement: 关键字类标签模拟

`<where>` / `<set>` / `<trim>` SHALL 按 MyBatis 真实输出规则模拟：`<where>` 在内容非空时输出 `WHERE` 并剥除首个前缀命中（AND/OR 及其换行变体，大小写不敏感）；`<set>` 在内容非空时输出 `SET` 并剥除首个尾逗号命中；`<trim>` 按 prefix/suffix/prefixOverrides/suffixOverrides 模拟（overrides 按 `|` 切分、空白敏感、只剥首个命中）。骨架 SHALL 覆盖语句内全部 SQL 文本——每段文本至少被一条骨架包含。

#### Scenario: where 关键字与首前缀剥除

- **GIVEN** `<where> a = #{a} <if>x != null</if> AND b = #{b}</where>`（if 内容以 AND 开头）
- **WHEN** 生成骨架
- **THEN** 骨架含 `WHERE a = ? AND b = ?` 形态：只剥除第一个 AND/OR 命中，后续 AND 保留

#### Scenario: set 剥尾逗号

- **GIVEN** `<set> x = #{x}, y = #{y}, </set>`
- **WHEN** 生成骨架
- **THEN** 骨架含 `SET x = ?, y = ?`，尾部逗号被剥除

### Requirement: 分支与循环骨架化

`<if>` 内容 SHALL 始终纳入骨架（不判 OGNL 条件）；`<choose>` 分支 SHALL 互斥处理——骨架 SHALL 以有界变体集合覆盖每个分支（每个分支至少出现在一条骨架中），SHALL NOT 把互斥分支拼接成单骨架；多于一个 `<otherwise>` SHALL 出 error 级 finding。变体总数 SHALL 有硬预算（64）：超出预算的语句 SHALL 只分析前 64 个变体、出 error 级 finding 并记 `analyzed=false`（未完成判定不得记通过）。`<foreach>` SHALL 按 open/separator/close 属性形状展开；open/separator/close 是字面属性文本，不做运行时 `${}` 求值；body 内 `#{item}` 归一化为占位符、`${item}` 出注入点 finding。`<bind>` SHALL NOT 产出 SQL 文本，其 `name` 变量记入绑定域。语句内未知元素 SHALL 出 error 级 finding（MyBatis 装载期对未知元素报错）。

#### Scenario: choose 分支有界覆盖

- **GIVEN** `<choose>` 含两个 `<when>` 与一个 `<otherwise>`
- **WHEN** 生成骨架集合
- **THEN** 三个分支文本各出现在至少一条骨架里，骨架总数有界（不超过分支总数加常数），且不含任何一条把两个分支拼接起来的骨架

#### Scenario: foreach 形状与 body 分类

- **GIVEN** `<foreach collection="ids" item="id" open="(" separator="," close=")">#{id}</foreach>` 与另一条 body 为 `${id}`
- **WHEN** 生成骨架与 finding
- **THEN** 前者骨架含 `(?)` 形态；后者出注入点 finding 且骨架保留 `${id}` 原文或其具名分类

#### Scenario: 未知元素报告

- **GIVEN** 语句文本内出现 `<foo>bar</foo>`（不在九个动态标签之列）
- **WHEN** 抽取
- **THEN** 出 error 级 finding，消息含该元素名

#### Scenario: 变体超预算记未完成

- **GIVEN** 一条语句的 `<choose>` 分支组合使变体数超过 64
- **WHEN** 抽取
- **THEN** 出 error 级 finding（VARIANT_BUDGET_EXCEEDED），只产出前 64 条骨架，语句 `analyzed` 为 false，报告 verdict 为 ERROR

### Requirement: #{} 参数归一化

`#{}` SHALL 归一化为内核可解析的参数占位符；其属性列表（javaType/jdbcType/mode/numericScale/resultMap/typeHandler/jdbcTypeName）与嵌套导航（点、方括号）SHALL 原样接受；`#{}` 内嵌 `${}`（如 `#{map[${key}]}`）SHALL 把该 `${}` 分类为注入点 finding（它控制参数路径，不是字面量），外壳仍归一化为占位符；圆括号形式 `#{(expr)}` SHALL 出 error 级 finding（MyBatis 明确不支持）。

#### Scenario: 带属性与导航的 #{} 归一化

- **GIVEN** 文本含 `#{user.name,jdbcType=VARCHAR}` 与 `#{ids[0]}`
- **WHEN** 归一化
- **THEN** 两者都化为占位符且无 finding

#### Scenario: #{} 内嵌 ${}

- **GIVEN** `#{map[${key}]}` 出现在语句文本
- **WHEN** 分类
- **THEN** 输出注入点 finding（控制参数路径），且 `#{…}` 的外壳仍归一化为占位符

### Requirement: ${} 注入点分类

文本与 CDATA 中的 `${}` SHALL 出注入点 finding（block 级）；`<bind>` 变量的 `${name}` 引用 SHALL 同样出注入点 finding，`#{name}` 引用 SHALL 归一化为占位符（安全形态）；`<sql>` 片段内已被 include 属性消费的 `${}` SHALL NOT 出注入点 finding；MyBatis-Plus 的 `${ew.customSqlSegment}`（自带 WHERE）与 `${ew.sqlSegment}`（不带 WHERE）SHALL 识别为具名 Wrapper 注入点（finding 说明含两者语义差异）；语句的 `lang` 属性（切换语言驱动）SHALL 出 error 级「不支持输入」finding；元素属性值（除 include 片段内属性替换外）SHALL NOT 参与注入点扫描。

#### Scenario: 文本 ${} 出注入点

- **GIVEN** `ORDER BY ${column}` 出现在 select 文本里
- **WHEN** 抽取与分类
- **THEN** 输出一条 block 级注入点 finding，位置指向 `${column}` 的原始字节

#### Scenario: ew 占位符具名识别

- **GIVEN** `<select>` 文本含 `SELECT * FROM t ${ew.customSqlSegment}`
- **WHEN** 分类
- **THEN** 输出注入点 finding，说明指明该占位符来自 MyBatis-Plus Wrapper 且自带 WHERE 关键字

#### Scenario: bind 变量两种引用

- **GIVEN** `<bind name="pattern" value="'%' + q + '%'"/>`，语句里出现 `LIKE '${pattern}'` 与 `LIKE #{pattern}`
- **WHEN** 分类
- **THEN** `${pattern}` 出注入点 finding，`#{pattern}` 归一化为占位符且无 finding

### Requirement: 逐骨架过内核

每条语句的每个骨架 SHALL 以调用方显式给定的方言经内核引擎判定（`Engine::check` 同一路径）；内核 finding SHALL 带入 mapper 报告并按片段位置映射回源文件；骨架在内核解析失败时 SHALL 原样带入内核的 verdict=ERROR 结果（附原因），SHALL NOT 静默丢弃该骨架；mapper 报告 SHALL 携带与内核同词表的 verdict（PASS/BLOCKED/ERROR），派生与内核同构（存在 error 级问题项或骨架 ERROR 时为 ERROR，ERROR 优先于 BLOCKED）；同输入同方言的 mapper 报告 SHALL 确定性（序列化口径与内核一致：声明序字段、有序容器、无时间无路径）。

#### Scenario: 骨架判定与直连内核一致

- **GIVEN** 任一骨架文本与方言
- **WHEN** 把该骨架直接 `liannu check` 与经 mapper 面判定
- **THEN** 内核 finding 集合一致（位置经映射回源后语义等价）

#### Scenario: 解析失败不静默

- **GIVEN** 骨架化产物不是该方言可解析的 SQL
- **WHEN** 判定
- **THEN** 该语句携带 verdict=ERROR 的内核结果与原因，mapper 报告不将其记为已通过

### Requirement: 片段位置映射

mapper 报告中每个 finding（mapper 级与内核级）SHALL 回指 mapper 文件的原始字节位置（`Position{line, column, offset}` 与内核同口径）；位置映射 SHALL 覆盖实体转义（`&lt;` 等）与 CDATA 定界符不计入 SQL 字节的口径；include 展开片段的 finding SHALL 回指**被 include 片段所在文件**的字节位置；骨架中来自标签模拟的合成文本（如 `WHERE` 关键字、`?` 占位符）SHALL 映射到产生它的元素（无法唯一时映射到所在语句元素）。

#### Scenario: ${} finding 指向原文字节

- **GIVEN** 语句文本第 120 字节处出现 `${q}`（其前有实体转义与 CDATA）
- **WHEN** 输出 finding
- **THEN** finding 位置含 offset=120 附近的原始字节口径（行、列与 offset 一致）

#### Scenario: include 片段 finding 回指定义处

- **GIVEN** 片段文件 F1 定义 `<sql id="c">ORDER BY ${o}</sql>`，文件 F2 include 它
- **WHEN** 对 F2 判定
- **THEN** `${o}` 的注入点 finding 指向 F1 中该 `${}` 的字节位置

### Requirement: fail-closed 与退化形态

mapper 文件 XML 解析失败 SHALL 出 error 级 finding 并把该文件记为未分析（不得跳过该文件继续算通过）；空语句（无 SQL 文本）、纯空白语句、片段引用形成环、未知元素、`lang` 切换、圆括号参数等退化形态 SHALL 各有 error 级 finding；任何「没看到、解析不了」的情形 SHALL NOT 落入放行。DOCTYPE 声明（含外部 DTD 引用）SHALL 被忽略且 SHALL NOT 触发任何网络访问（纯计算红线）。

#### Scenario: 畸形 XML 不静默跳过

- **GIVEN** 标签未闭合的 mapper 文件
- **WHEN** 扫描目录
- **THEN** 该文件出 error 级 finding，报告不含「该文件已通过」

#### Scenario: 不取外部 DTD

- **GIVEN** 文件带 `<!DOCTYPE mapper PUBLIC ... "http://mybatis.org/dtd/mybatis-3-mapper.dtd">` 且本机无网络
- **WHEN** 抽取
- **THEN** 正常完成，结果与无 DOCTYPE 时一致（解析器不尝试取回 DTD）

### Requirement: mapper 子命令

`liannu mapper` SHALL 接受文件与目录入参（目录递归收集 `*.xml`，文件按排序确定性处理），方言 SHALL 必填（未给按用法错误退出码 2）；`--format json` 的输出 SHALL 与库接口的 mapper 报告规范序列化逐字节相同；退出码 SHALL 沿用三态（0 无 block/error finding、1 有 block 或 error、2 用法或输入错误）；人读输出 SHALL 含 verdict 与每条 finding 的码、位置与 message。

#### Scenario: 目录扫描确定性

- **GIVEN** 含多个 mapper 文件的目录
- **WHEN** 两次执行 `liannu mapper --dialect mysql <dir>`
- **THEN** 两次 JSON 输出逐字节相同

#### Scenario: JSON 与库一致

- **GIVEN** 同一文件与方言
- **WHEN** 执行 `liannu mapper --format json` 并与库接口序列化结果比对
- **THEN** 逐字节相同

#### Scenario: 未给方言退出码 2

- **GIVEN** 未给方言参数
- **WHEN** 执行 `liannu mapper <file>`
- **THEN** 退出码为 2，标准错误含英文说明

### Requirement: mapper 语料回放

仓库 SHALL 内置 mapper 语料（冻结集）：mapper XML fixtures 与期望输出（mapper 报告原文），覆盖 CDATA、include/property、九个动态标签、`${}` 各分类（含 `ew.*` 与 bind 变量）、`#{}` 各形态、退化与畸形输入的 fail-closed 路径；库接口回放 SHALL 与期望逐字节一致；判定记录 SHALL 入判定文档，每条新 finding 码至少一条拦截场景与一条放行场景。

#### Scenario: 回放逐字节一致

- **WHEN** 在库接口回放 mapper 语料全集
- **THEN** 全部与期望输出逐字节一致

### Requirement: 重复 id 拒绝

同一 `(namespace, id, databaseId)` 组合的语句或 `<sql>` 片段出现多于一次 SHALL 出 error 级 finding（MyBatis 装载期对重复 id 整仓拒载）；`databaseId` 不同的同名变体 SHALL 共存不报；finding 的位置 SHALL 指向第二次出现的元素；报告 verdict SHALL 为 ERROR。

#### Scenario: 重复语句 id

- **GIVEN** 同一 namespace 下两条 `<select id="s">`
- **WHEN** 抽取
- **THEN** 出一条 error 级 finding（DUPLICATE_ID），消息含 namespace 与 id

#### Scenario: 重复片段 id

- **GIVEN** 同一 namespace 下两个 `<sql id="cols">`
- **WHEN** 抽取
- **THEN** 出一条 error 级 finding，位置指向第二个片段

#### Scenario: 同 id 不同 databaseId 共存

- **GIVEN** 同 id 的两条语句分别带 `databaseId="postgres"` 与不带
- **WHEN** 抽取
- **THEN** 无 DUPLICATE_ID finding，两条语句各按自身 databaseId 分析

### Requirement: DOLLAR 表示保守的运行时替换风险

运行时 `${}` finding SHALL 表示输入模板中存在未经参数绑定的替换点，不得表示扫描器已证明调用方数据可被攻击者控制；在无法检查调用来源时，SHALL 对受支持的运行时替换一律拦截。参数路径上下文 SHALL 明确描述动态绑定路径选择，不得表述为已证实的 SQL 语法注入。

#### Scenario: 无调用方数据流信息时仍拦截

- **GIVEN** 提供的 mapper XML 含 `ORDER BY ${column}`，扫描输入不含 Java 调用点或该参数的来源信息
- **WHEN** 扫描 mapper
- **THEN** 输出 block 级 `DOLLAR` finding，并将其说明为未验证来源的运行时 SQL 替换风险，而非已确认可利用的漏洞

#### Scenario: XML 外的白名单不能被静态推定

- **GIVEN** mapper XML 含 `${column}`，应用调用方可能将 `column` 限制为固定列名，但该白名单实现不在扫描输入内
- **WHEN** 扫描 mapper
- **THEN** 仍输出 block 级 `DOLLAR` finding，且不得依据变量名、注释或 SQL 形状豁免

#### Scenario: 参数路径风险不冒称语法注入

- **GIVEN** mapper SQL 含 `#{map[${key}]}`，`${key}` 只决定绑定参数路径
- **WHEN** 扫描 mapper
- **THEN** 输出 block 级 `DOLLAR` finding，消息说明动态绑定路径选择风险，不声称该 token 已改变 SQL 语法

#### Scenario: 值绑定不触发 DOLLAR

- **GIVEN** mapper SQL 只含 `WHERE id = #{id}`，不含运行时 `${}` 替换
- **WHEN** 扫描 mapper
- **THEN** 不输出 `DOLLAR` finding

### Requirement: Mapper PASS 受输入范围约束

Mapper 报告的 `PASS` SHALL 仅表示调用方提供的 mapper XML 及已支持、已分析的模板变体未产生 block 或 error finding；文档与对外说明 SHALL NOT 将其描述为调用代码或整个应用不存在 SQL 注入风险。

#### Scenario: 通过结论限定在已扫描 XML

- **GIVEN** 调用方提交的 XML 文件均已完整分析且没有 block 或 error finding
- **WHEN** mapper 报告 verdict 为 `PASS`
- **THEN** 结论仅适用于本次提交并成功分析的 XML 内容，不保证 Java 调用点、注解 Mapper、Provider、其他模板或应用级数据流安全

#### Scenario: 未支持的应用源码不计入 Mapper 通过范围

- **GIVEN** 应用还使用 MyBatis 注解、Provider 或其他 Java 动态 SQL 来源
- **WHEN** 调用方只扫描 mapper XML 并获得 `PASS`
- **THEN** 文档 SHALL 明确这些未提交的源码输入不在该报告覆盖范围内
