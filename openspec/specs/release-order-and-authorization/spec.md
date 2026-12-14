# release-order-and-authorization Specification

## Purpose

发布的顺序与授权：十八个对外动作，每一个外部目的地算一个，按依赖排好顺序，每一个都要 owner 明确授权之后才能做；公开之前过检查单。这一份规格的用处是把「不可逆的事必须有授权」从口头约定变成流程与技术上的强制点。

## Requirements

### Requirement: 十八个对外动作逐个授权

下列十八个对外动作 SHALL 逐个取得 owner 的明确授权之后才能执行：本地初始化仓库、首次提交、创建远端仓库并推送、改为公开可见、第一个正式发布、crates.io、文档站上线、PyPI、npm、VS Code 扩展市场、Open VSX、MCP 注册表、Maven Central、Go 模块、Homebrew、容器镜像、持续模糊服务、公开对抗基准。每一个外部目的地算一个动作，合成一行的几个目的地 SHALL 拆开各自授权；一次授权 SHALL NOT 覆盖另一个动作。

#### Scenario: 没有授权不动手

- **GIVEN** owner 只授权了「本地初始化仓库」
- **WHEN** 流程走到「首次提交」
- **THEN** 停下来等授权，不提交

#### Scenario: 合在一行的目的地不能一次放行

- **GIVEN** owner 只授权了「VS Code 扩展市场」
- **WHEN** 发布流水线跑到上传 Open VSX 的作业
- **THEN** 停在批准点，Open VSX 上没有新版本

### Requirement: 上传作业需要人工批准

发布流水线里全部对外上传的作业 SHALL 放在需要人工批准的环境里；没有批准时流水线 SHALL 停在批准点，SHALL NOT 上传。

#### Scenario: 没批准就停

- **GIVEN** 一次由标签触发的发布
- **WHEN** 没有人批准上传作业
- **THEN** 流水线停在批准点，任何渠道上都没有新版本

### Requirement: 定时任务不能发布

不是由版本标签触发的流水线运行（例如每晚的调度）SHALL NOT 上传任何产物。

#### Scenario: 每晚任务不上传

- **WHEN** 检查每晚调度的一次运行
- **THEN** 没有任何上传作业被执行

### Requirement: 公开前检查单

改为公开可见之前，下列七项 SHALL 逐项确认：许可证已定；密钥扫描无发现；没有内网地址、内部主机名与内部仓库名；第三方许可声明齐全；README 与安全联系方式就位；文档站的入门页能走通；持续集成在公开的运行器上全绿。

#### Scenario: 检查单不过不公开

- **GIVEN** 检查单里「密钥扫描无发现」一项不成立
- **WHEN** 请求 owner 授权「改为公开可见」
- **THEN** 请求被流程拦下，先处理密钥扫描的发现

### Requirement: 授权留痕

每一次对外动作 SHALL 记录动作、时间、授权人与结果。

#### Scenario: 授权记录齐全

- **WHEN** 检查发布记录
- **THEN** 每个已执行的对外动作都有一条记录，含动作、时间、授权人与结果

### Requirement: 许可证在公开之前确定

许可证 SHALL 在改为公开可见之前由 owner 确认并写入仓库；未经确认时 SHALL NOT 公开。

#### Scenario: 没有许可证不公开

- **GIVEN** 仓库里没有许可证文件
- **WHEN** 请求授权公开
- **THEN** 请求被拦下，直到许可证文件就位
