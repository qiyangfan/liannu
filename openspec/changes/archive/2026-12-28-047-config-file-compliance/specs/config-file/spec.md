# config-file Delta

## MODIFIED Requirements

### Requirement: 就近发现

工具 SHALL 从当前文件所在目录向上查找 `.liannu.yaml`，到工作区根为止；最近的一份最优先，其上的每一份依次作为父配置。工作区根 SHALL 按下面的办法确定：编辑器里是文件所在的工作区文件夹；命令行里是 `--root` 指定的目录，没指定时是文件所在 Git 仓库的根目录，不在 Git 仓库里时是用户的主目录。任何情况下 SHALL NOT 越过用户的主目录。`.liannu.json` 是 009 初版实现留存的等价形态，工具 SHALL 一并接受；同一目录下两种形态并存时 `.liannu.yaml`（规格主形态）优先。

#### Scenario: 子目录覆盖父目录

- **GIVEN** 工作区根的配置里方言是 `postgres`，子目录 `db/mysql` 的配置里方言是 `mysql`
- **WHEN** 对子目录里的文件做审核
- **THEN** 按 MySQL 方言

#### Scenario: 不越过工作区根

- **GIVEN** 工作区根之上的目录里还有一份 `.liannu.yaml`
- **WHEN** 对工作区里的文件做审核
- **THEN** 工作区根之上那份不参与合并

#### Scenario: 不在 Git 仓库里

- **GIVEN** 文件在一个既没有 `--root`、也不在 Git 仓库里的目录下
- **WHEN** 查找配置
- **THEN** 查到用户主目录为止，不读主目录之外的配置
