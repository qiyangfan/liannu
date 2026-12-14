# ci-integrations Specification

## Purpose

持续集成入口：GitHub Action、提交前钩子、GitLab 流水线模板。三者都是同一个命令行的薄封装——同一仓库下产出的 SARIF 逐字节相同，配置项与命令行参数一一对应。

## Requirements

### Requirement: 三个入口都是命令行的薄封装

持续集成入口 SHALL 只负责安装二进制、转交参数、上传产物；全部判定与审核逻辑 SHALL 在命令行里。

#### Scenario: 同一仓库三个入口结果一致

- **GIVEN** 一个含若干 SQL 文件的仓库与同一份策略
- **WHEN** 分别直接跑 `liannu lint --format sarif`、经 GitHub Action、经提交前钩子
- **THEN** 三者产出的 SARIF 逐字节相同

### Requirement: GitHub Action

GitHub Action SHALL 接受方言、策略、迁移文件范围、失败线四项输入，SHALL 运行审核并把 SARIF 上传到代码扫描；审核失败 SHALL 使作业失败。

#### Scenario: 审核失败让作业失败

- **GIVEN** 一个会命中警告级规则、且失败线为警告的仓库
- **WHEN** 运行 GitHub Action
- **THEN** 作业失败，代码扫描里出现对应的告警

#### Scenario: 没有问题项时作业通过

- **GIVEN** 一个没有达到失败线的问题项的仓库
- **WHEN** 运行 GitHub Action
- **THEN** 作业通过，SARIF 被上传

### Requirement: 提交前钩子

提交前钩子 SHALL 定义两个钩子：检查排版（`liannu format --check`）与规范审核（`liannu lint`）；两个钩子 SHALL NOT 修改被检查的文件。

#### Scenario: 钩子不改文件

- **GIVEN** 一个排版不规范、且有审核问题项的 SQL 文件
- **WHEN** 运行提交前钩子
- **THEN** 两个钩子都失败，文件内容不变

### Requirement: GitLab 流水线模板

GitLab 模板 SHALL 运行审核并把 SARIF 转换成 GitLab 的代码质量报告（JSON 数组，每项含描述、检查名、指纹、严重度、位置）；转换 SHALL 保留 SARIF 里的指纹与级别映射。

#### Scenario: 转换保留指纹与级别

- **GIVEN** 一份含 error、warning、note 三级结果的 SARIF
- **WHEN** 转换成代码质量报告
- **THEN** 得到合法的 JSON 数组，条数与 SARIF 的结果数相同，每项的指纹取自 SARIF 的 `partialFingerprints`，级别依次为 major、minor、info

### Requirement: 配置项与命令行参数一一对应

三个入口暴露的配置项 SHALL 与命令行参数同名同义；SHALL NOT 出现只有某个入口才有、会改变判定结果的配置。

#### Scenario: 配置对照

- **WHEN** 把三个入口的配置项与命令行参数逐项对照
- **THEN** 每个配置项都对应一个命令行参数，含义相同
