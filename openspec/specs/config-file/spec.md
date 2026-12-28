# config-file Specification

## Purpose

配置文件（`.liannu.yaml`）：把方言、策略路径、审核设置、排版选项放在仓库里，clone 下来就生效。合并规则一句话：近的覆盖远的，映射逐个键地覆盖。不认识的键报错。安全策略不会从配置文件里自动加载。

## Requirements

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

### Requirement: 合并规则

标量与列表 SHALL 以最近的配置为准；映射 SHALL 逐键合并（近的键覆盖远的同名键，远的其他键保留）。

#### Scenario: 映射逐键合并

- **GIVEN** 根配置的阈值是 PERF.005 为 100、PERF.010 为 5000，子目录配置的阈值只有 PERF.005 为 200
- **WHEN** 合并
- **THEN** 生效的阈值是 PERF.005 为 200、PERF.010 为 5000

#### Scenario: 列表整体替换

- **GIVEN** 根配置停用了 STY.017 与 STY.018，子目录配置的停用清单只有 STY.013
- **WHEN** 合并
- **THEN** 生效的停用清单只有 STY.013

### Requirement: 不认识的键报错

配置文件里出现结构定义中没有的键时，SHALL 返回用法错误，指明文件与键的路径。

#### Scenario: 拼错的键被拦下

- **GIVEN** 配置里有键 `lint.disable_rules`（正确的键是 `lint.disable`）
- **WHEN** 加载配置
- **THEN** 返回用法错误并指明该键，不静默忽略

### Requirement: 安全策略不从配置文件自动加载

配置里的 `policy_file` SHALL 只是一个路径；`liannu check` 与 `liannu guard` SHALL 仍要求显式给出策略文件，SHALL NOT 因为配置文件里有 `policy_file` 就改变判定结果。

#### Scenario: 配置里有策略路径也不影响判定

- **GIVEN** 配置里的 `policy_file` 指向一份禁止函数 `pg_sleep` 的策略
- **WHEN** 不带策略参数执行 `liannu check`，输入 `SELECT pg_sleep(1)`
- **THEN** 结果与不读配置时相同

### Requirement: 结构定义公开

`liannu schema config` SHALL 导出配置文件的结构定义（JSON Schema）；编辑器 SHALL 能用它做补全与校验。

#### Scenario: 导出配置的结构定义

- **WHEN** 执行 `liannu schema config`
- **THEN** 得到合法的 JSON Schema，`format` 一节下恰有 005 约定的八个排版选项

### Requirement: 方言按路径匹配

配置 SHALL 能按路径匹配规则给不同目录指定方言；首行声明 SHALL 优先于路径匹配。

#### Scenario: 按路径匹配方言

- **GIVEN** 配置里有「`db/mysql/**/*.sql` 用 mysql、默认 postgres」
- **WHEN** 对两个目录里的文件分别做审核
- **THEN** 前者按 MySQL，后者按 PostgreSQL

### Requirement: 配置读取不改变判定的确定性

同一文件、同一组配置下，重复执行的结果 SHALL 逐字节相同。

#### Scenario: 重复执行一致

- **WHEN** 带配置连续审核两次
- **THEN** 输出逐字节相同

### Requirement: 按路径匹配的方言规则

配置文件 SHALL 接受 `dialects` 键：映射键为路径前缀、值为方言名。语言服务器按文档
路径匹配规则取方言：前缀 SHALL 按全路径前缀或 `/` 分段后的路径前缀匹配，最长前缀
SHALL 胜出；方言名 SHALL 是登记过的方言（未知方言按配置错误处理）。

#### Scenario: 最长前缀胜出

- **GIVEN** 配置含 `dialects: { "a/": mysql, "a/b/": postgres }`
- **WHEN** 打开路径 `/w/a/b/x.sql` 与 `/w/a/x.sql` 的文档
- **THEN** 前者按 postgres 判定，后者按 mysql 判定

#### Scenario: 未知方言按配置错误处理

- **GIVEN** 配置含 `dialects: { "x/": db2 }`
- **WHEN** 打开路径匹配 `x/` 的文档
- **THEN** 只发布一条配置错误诊断（方言未登记），SHALL NOT 做任何判定
