# Spec Delta

## ADDED Requirements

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
