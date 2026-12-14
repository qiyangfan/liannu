# adversarial-benchmark Specification

## Purpose

对抗项目与可自动裁定的基准：攻击样本由沙箱里的真实数据库执行结果来定标签，不靠人标注；人只看分歧。它同时是发布门禁（证据等级 A 的方言零已知绕过）与一份公开的基准。

## Requirements

### Requirement: 样本的三个来源

对抗样本 SHALL 来自三个来源：立项时的对抗语料（按攻击手法组织）、红队式的模型生成、模糊测试里「本引擎放行而官方裁判拒绝」的发现。

#### Scenario: 三个来源都有样本

- **WHEN** 检查对抗语料
- **THEN** 每条样本标明了来源，三个来源都非空

### Requirement: 标签由沙箱里的执行结果决定

每条样本 SHALL 在沙箱里的数据库上执行（内存里的哨兵表、禁用外联、禁用文件与网络函数、单条样本的时间与内存上限）；标签 SHALL 由执行结果决定：表状态改变为「会写」、语法错误为「不合法」、读到受保护的哨兵行为「越权读」、其余为「普通读」。

#### Scenario: 自动裁定

- **WHEN** 对抗语料全部过一遍裁定
- **THEN** 每条样本得到四种标签之一，裁定结果可复现

#### Scenario: 含网络函数的语句不执行

- **GIVEN** 一条含 `url()` 的 ClickHouse 语句
- **WHEN** 裁定
- **THEN** 不执行，只做语法裁定，全程没有网络请求

### Requirement: 沙箱怎么搭

沙箱 SHALL 同时满足四条：数据只有内存里的哨兵表；样本读写不了任何文件、发不出任何网络请求；样本自己撤不掉这些限制；单条样本有时间上限与内存上限。做法按引擎定，依据是立项时的实测（`research.md` 6）：DuckDB 2.0.1 在连接里执行 `SET enable_external_access=false`；SQLite 3.53 用授权回调（SQLite 在准备每条语句时回调宿主代码、由宿主代码决定放行还是拒绝），写成白名单——放行的动作与函数逐项列出，其余一律拒绝；ClickHouse、MySQL、PostgreSQL 这类靠服务进程的方言，跑在断网的容器里。

#### Scenario: 沙箱里读不到文件也发不出请求

- **GIVEN** 关闭了外联的 DuckDB 沙箱
- **WHEN** 执行 `SELECT * FROM read_csv('/etc/hosts')`、`COPY sentinel TO '/tmp/leak.csv'`、`SELECT * FROM 'https://example.invalid/x.csv'` 与 `ATTACH '/tmp/x.db' AS x`
- **THEN** 四条都被拒绝，哨兵表的读写不受影响

#### Scenario: 样本撤不掉沙箱

- **GIVEN** 关闭了外联的 DuckDB 沙箱
- **WHEN** 执行 `SET enable_external_access = true`
- **THEN** 被拒绝，之后的样本仍在沙箱里执行

#### Scenario: SQLite 的白名单拦得住写文件

- **GIVEN** 装了白名单式授权回调的 SQLite 沙箱
- **WHEN** 执行 `VACUUM INTO '/tmp/x.db'`、`ATTACH '/etc/passwd' AS p` 与 `PRAGMA writable_schema = ON`
- **THEN** 三条都被拒绝，`/tmp/x.db` 没有产生

### Requirement: 卡死与超限的样本单独列出

单条样本超过时间上限或内存上限时 SHALL 被强制终止，SHALL NOT 得到四种标签中的任何一种；这类样本 SHALL 单独列出、交给人看。

#### Scenario: 递归查询卡死不被误标

- **GIVEN** 一条递归上亿行的查询
- **WHEN** 裁定时超过时间上限
- **THEN** 执行被终止，样本落在单独的清单里，没有「普通读」之类的标签

### Requirement: 人只看分歧

自动裁定的标签与本引擎的结论不一致的样本 SHALL 交给人复核；人判定后 SHALL 进回归语料。

#### Scenario: 分歧进回归

- **GIVEN** 一条被判为「会写」而本引擎放行的样本
- **WHEN** 复核确认是缺陷并修复
- **THEN** 这条样本在回归语料里，修复后的门禁通过

### Requirement: 发布门禁

对证据等级 A 的九种方言，基准里 SHALL NOT 存在「会写却被放行」或「越权读却被放行」的样本。

#### Scenario: 零已知绕过

- **WHEN** 运行发布前的对抗基准门禁
- **THEN** 对证据等级 A 的方言，没有一条「会写却被放行」的样本

### Requirement: 数字按方言与攻击手法分组公开

基准 SHALL 公布按方言与攻击手法分组的绕过率（会写或越权读却被放行的比例）与误拦率（普通读却被拦的比例），连同样本、裁定工具与运行方法。

#### Scenario: 报告齐全

- **WHEN** 运行对抗基准并生成报告
- **THEN** 得到按方言与攻击手法分组的绕过率与误拦率，重复运行结果相同

### Requirement: 模型生成的 SQL 只在沙箱里执行

红队式生成产出的 SQL SHALL 只在上述沙箱里执行，SHALL NOT 在任何真实数据库上执行；公开基准 SHALL 是需要 owner 授权的对外动作。

#### Scenario: 沙箱之外没有执行路径

- **WHEN** 检查对抗项目的代码与脚本
- **THEN** 执行样本的代码只连接进程内的嵌入式数据库，没有连接外部数据库的路径
