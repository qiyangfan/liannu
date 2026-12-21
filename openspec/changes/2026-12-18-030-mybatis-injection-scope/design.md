# Design

## Context

见 `proposal.md` 的 Why。现有 `liannu-mapper` 只接收调用方提供的 MyBatis XML，展开片段和模板分支后将骨架送入内核；运行时 `${}` 由 `DOLLAR` block finding 承载，`#{}` 被归一化为绑定占位符。现有威胁模型的“谓词注入”针对策略生成 SQL 时的列名和值，不涵盖 Mapper 模板的运行时插值。相关既有裁决见 ADR-0056 与 ADR-0074。

## Goals / Non-Goals

**Goals:**

- 让 finding 的语义与可观察证据一致：它标记原文替换点，不声称已追踪到攻击者可控输入。
- 保持受支持运行时替换的 fail-closed 行为，同时把参数路径上下文与 SQL 文本拼接风险分开说明。
- 让威胁模型的入口、前提、影响、缓解、验证与残余风险可逐项复核。
- 将 Mapper `PASS` 的含义限制在本次提交且实际完成分析的 XML。

**Non-Goals:**

- 不扩充扫描输入到 Java/Kotlin 注解、Provider、MyBatis 动态 SQL DSL、任意源码或通用 JDBC。
- 不分析运行时数据流，不从变量名、注释或合法 SQL 形状推定可信白名单。
- 不新建 SQL 注入特征码，不改变 `check`、`guard`、参数绑定机制或报告字段结构。

## Decisions

### D1：把 `DOLLAR` 定义为静态可见的风险点

对 text、bind、Wrapper 等上下文，说明运行时会把内容作为 SQL 文本替换，若来源不可信就可能改变 SQL 语法。对 path 上下文，说明它控制动态绑定路径。四种上下文继续使用既有 `DOLLAR` 码并保持 block；不依据外部代码可能存在的白名单豁免，因为 XML 扫描输入不能验证调用方数据流。

**替代方案：** 把每个命中描述为已确认漏洞，或允许通过注释/变量命名豁免。前者超过静态证据，后者不能证明数据来源安全，均不采用。

### D2：保持 XML 输入面，不把 PASS 扩大成应用级结论

Mapper 报告契约不增加新的字段；通过文档和 finding 文案定义结论范围，现有文件数、语句数、骨架状态与 finding 保持可见。命令行、库接口及语料回放继续使用同一报告。Java 注解 `<script>`、Provider 与 Java DSL 是不同的源码输入面；MyBatis 官方资料确认这些动态 SQL 形态存在，但本变更明确标记为未覆盖，不从 XML 扫描成功推断它们安全。

**替代方案：** 在本变更中加入 Java 解析及跨过程追踪。这会引入新的源码解析、框架语义和信任数据流模型，超出已存在的 XML 适配器边界；当前没有相应输入接口或消费契约，因此不采用。

### D3：用独立威胁条目区分两种“注入”

TH-05 保持描述策略谓词生成中的标识符和值绑定防护；新增 TH-13 描述 Mapper 运行时原文替换。TH-13 的缓解引用现有 `DOLLAR` 拦截，验证引用 `cargo test --locked -p liannu-mapper --test mapper_replay`，残余风险写明调用点污点和未支持源码仍需由应用自身控制。威胁模型其他条目须满足当前六项记录要求。

**替代方案：** 把 Mapper 风险并入 TH-05。它们的入口、证据与防线不同，合并会让策略构造安全被误当作应用输入拼接安全。

### D4：不增加 SQL 文本特征规则

SQL 文本可表达真实业务条件，单独出现 `OR 1=1`、`UNION` 等结构无法证明它来自不可信输入。保持语法树安全判定职责独立于来源风险检测；输入值用参数绑定，无法参数化的表名、列名与排序方向由调用方映射到固定白名单。

**研究依据：**

- [MyBatis 官方 Mapper XML 文档](https://mybatis.org/mybatis-3/sqlmap-xml.html)说明 `#{}` 生成 `PreparedStatement` 参数，`${}` 原样替换且不转义；文档同时指出将用户输入未经处理传入 `${}` 有 SQL 注入风险，也展示表名和列名等结构位置无法用值参数直接替代。
- [MyBatis 官方动态 SQL 文档](https://mybatis.org/mybatis-3/dynamic-sql.html)说明动态 SQL 还可通过注解 `<script>` 与 `<bind>` 生成；这些来源不是当前 XML 文件扫描器可见的输入。
- [OWASP SQL Injection Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html)建议将查询结构和值分离、为值使用参数化查询；对表名、列名和排序方向等不能参数化的结构选择使用应用自有的固定白名单，并反对手工转义。

据此，静态 Mapper 扫描可确定 `${}` 替换点存在，但不能单凭 XML 判断它是否接收了攻击者控制的数据；拦截是保守的预防措施，而不是漏洞可利用性证明。

## Risks / Trade-offs

- **可信常量或经过调用方白名单的 `${}` 也会被拦截** → 保持安全关卡一致；finding 指明来源未验证，应用改用固定 SQL 结构或静态映射，而不在扫描器里伪造污点证明。
- **消费者把 `PASS` 当成全应用安全证明** → 文档和契约说明明确列出已提交 XML 范围与 Java 源码残余风险。
- **`DOLLAR` 消息变化使冻结 JSON 语料发生差异** → 同一任务更新精确期望并运行 Mapper 语料回放；码、级别、字段顺序和报告结构不变。
- **威胁模型从十二项增至十三项，现有记录格式无法容纳六项** → 一并修正文档格式和稳定 TH 编号；每项验证引用真实测试或门禁。

## Migration Plan

无持久化状态、配置格式或报告字段迁移。更新 `DOLLAR` 英文说明、Mapper 文档、威胁模型与 ADR 后，重生成并人工核验 Mapper 冻结期望，再运行 Mapper 回放及 OpenSpec 校验。回滚可恢复旧文案与十二项威胁文档；扫描代码、码值及 verdict 逻辑无需迁移。
