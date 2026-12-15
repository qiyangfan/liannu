# Spec Delta

## Purpose

语言服务器 liannu-lsp 的交付补充：在既有七项能力与响应性要求之上，把 009 四退出条件中尚未成文的「编辑会话资源界」写进规格，把协议核纯性落成可机器证明的目标编译检查，并补齐诊断版本化、取消容忍与服务器生命周期这三类会话纪律的可观察行为。既有 requirement 不做任何修改，全部按原文实现；桌面与网页宿主同一份实现的红线通过「纯协议核 + 传输薄层」的分层继续成立（ADR-0075 记录 lsp-server 采纳的重新裁决：按 2026 现状取证，推翻 009 时的否决）。

## ADDED Requirements

### Requirement: 编辑会话的资源界

以 50 毫秒间隔连续修改同一文档 200 次后，服务器进程的内存占用 SHALL 不超过打开该文档后基线的两倍，且 SHALL NOT 随修改次数线性增长；每次修改后的诊断计算 SHALL 只对最新版本执行，SHALL NOT 为中间版本保留计算产物。

#### Scenario: 连续修改内存有界

- **GIVEN** 打开一个典型文档并记录基线内存
- **WHEN** 以 50 毫秒间隔连续应用 200 次增量修改
- **THEN** 结束时进程内存不超过基线的两倍

#### Scenario: 中间版本不计算

- **GIVEN** 防抖窗口内连续到达多次修改
- **WHEN** 窗口到期
- **THEN** 只发布与最新版本文本对应的诊断

### Requirement: 协议核纯性与目标可编译

协议处理 SHALL 实现为纯函数核：输入消息序列，输出消息序列，SHALL NOT 依赖时钟、线程、随机数或文件系统；协议核 SHALL 能在 wasm32 目标上编译通过（CI 机器证明）；同一消息序列 SHALL 能不经修改分别在库接口回放与桌面二进制中执行，两者的输出消息序列 SHALL 逐字节相同。

#### Scenario: wasm32 编译检查

- **WHEN** 对协议核执行 wasm32 目标的编译检查
- **THEN** 编译通过

#### Scenario: 回放与桌面一致

- **GIVEN** 一段含打开、修改、格式化、悬停、关闭的协议消息序列
- **WHEN** 分别在库接口回放与桌面二进制中执行
- **THEN** 输出消息序列逐字节相同

### Requirement: 诊断版本化与取消容忍

每条 publishDiagnostics 通知 SHALL 携带对应的文档版本号；清空文档诊断 SHALL 显式发布空数组；$/cancelRequest SHALL 被接收且不使服务器出错，被取消的请求 SHALL 仍恰有一条响应（取消后的响应 SHALL 使用协议约定的 RequestCancelled 错误码或给出正常结果）。

#### Scenario: 诊断带版本

- **WHEN** 服务器发布诊断
- **THEN** 通知中的 version 与该文档当前版本一致

#### Scenario: 取消不悬挂

- **GIVEN** 一个已发出的请求
- **WHEN** 客户端发送 $/cancelRequest
- **THEN** 该请求仍收到恰一条响应，服务器继续正常处理后续消息

### Requirement: 服务器生命周期

shutdown 与 exit SHALL 使服务器干净退出（不留残余线程或子进程）；stdio 管道断裂（客户端消失）SHALL 使服务器进程退出而非挂死或 panic 泄漏到日志之外。

#### Scenario: shutdown 后进程退出

- **GIVEN** 完成初始化的会话
- **WHEN** 客户端发送 shutdown 与 exit
- **THEN** 服务器进程在有限时间内退出，退出码为 0

#### Scenario: 管道断裂退出

- **WHEN** 客户端在会话中途关闭标准输入
- **THEN** 服务器进程在有限时间内退出
