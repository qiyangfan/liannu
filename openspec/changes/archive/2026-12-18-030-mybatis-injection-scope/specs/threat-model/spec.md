# Spec Delta

## REMOVED Requirements

### Requirement: 威胁模型覆盖十二条威胁

**Reason**: 威胁模型需把模板运行时原文替换作为独立风险登记，原有十二项不能表达该输入面。
**Migration**: 采用新增的「威胁模型覆盖十三条威胁」要求，扩展为 TH-01 到 TH-13。

## MODIFIED Requirements

### Requirement: 每条缓解都有验证

每条威胁的缓解 SHALL 至少对应一个已存在的测试、门禁或证明；没有验证方式的缓解 SHALL 标为「未验证」并在发布前复核。

#### Scenario: 缓解不是空话

- **WHEN** 逐条检查十三条威胁的验证方式
- **THEN** 每条都指向一个真实存在且通过的测试、门禁或证明

## ADDED Requirements

### Requirement: 威胁模型覆盖十三条威胁

`docs/security/threat-model.md` SHALL 覆盖十三条稳定威胁（TH-01 到 TH-13）；每条 SHALL 含入口、前提、影响、缓解、验证方式与剩余风险六项。

#### Scenario: 十三条齐全且逐条可复核

- **WHEN** 检查威胁模型文档
- **THEN** TH-01 到 TH-13 均存在，且每条的六项信息均非空

#### Scenario: Mapper 插值威胁独立于策略谓词注入

- **GIVEN** 威胁模型同时登记行级策略列名校验与模板运行时 SQL 替换
- **WHEN** 阅读两条威胁及其缓解措施
- **THEN** 前者说明策略构造中标识符校验和参数绑定，后者说明模板插值拦截、数据来源不可见及未覆盖的输入面，二者不得合并为同一威胁

### Requirement: TH-13 描述模板插值的风险与残余边界

TH-13 SHALL 将运行时 SQL 原文替换描述为潜在注入点，而非已确认的攻击者可控数据流；SHALL 记录 Mapper 扫描对受支持插值的保守拦截、语料验证方式，以及调用点数据来源和未扫描源码输入带来的残余风险。

#### Scenario: 登记 MyBatis XML 插值威胁

- **GIVEN** 威胁模型描述 MyBatis XML 的运行时 `${}` 替换
- **WHEN** 复核 TH-13
- **THEN** 入口为调用方提交的 Mapper XML，前提说明只有当替换值受不可信输入影响时才构成可利用注入，影响说明 SQL 语法可能被改变，缓解说明 `DOLLAR` 保守拦截且 `#{}` 用于值绑定，验证指向 Mapper 语料回放，剩余风险说明不分析调用点污点且不覆盖注解、Provider 与其他源码拼接
