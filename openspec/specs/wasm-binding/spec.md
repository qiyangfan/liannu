# wasm-binding Specification

## Purpose

WASM 包（`@qiuyefei/liannu-wasm`）与 WASI 组件接口：同一套接口在浏览器、Node、Deno、Bun 里都能用；内核零 IO，在沙箱里不需要任何宿主能力。另给一份 WIT 描述的组件接口，给插件宿主与边缘运行时用。

## Requirements

### Requirement: 接口面与 Node 包相同

`@qiuyefei/liannu-wasm` 的方法名、参数与返回结构 SHALL 与 `@qiuyefei/liannu` 相同，包含八个操作；旧语义解释通过 `interpret` 返回 `interpretation/1`，计划分析通过 `explain` 接收计划输入并返回 `query-plan-analysis/1`。调用方 SHALL 能在不改业务代码的情况下互换两者，结果逐字节相同。

#### Scenario: 互换不改代码

- **GIVEN** 一段只调用 `@qiuyefei/liannu` 同步方法的代码
- **WHEN** 把导入换成 `@qiuyefei/liannu-wasm`
- **THEN** 不改其余代码即可运行，输出逐字节相同

#### Scenario: WASI 操作清单同步

- **GIVEN** WASI 组件的 WIT 接口和生成的绑定
- **WHEN** 对照 Rust API 操作清单
- **THEN** `interpret` 与 `explain` 都在组件接口中，且参数和结果契约分别匹配 `interpretation/1` 与 `query-plan-analysis/1`

### Requirement: 四个运行时可用

包 SHALL 能在浏览器、Node、Deno、Bun 里加载并调用；输出 SHALL 逐字节一致。

#### Scenario: 四个运行时一致

- **WHEN** 在四个运行时里回放一致性向量
- **THEN** 都能运行，输出逐字节相同

### Requirement: 不需要宿主能力

WASM 模块 SHALL NOT 导入任何文件、网络、时钟、随机数或环境变量相关的宿主函数，SHALL NOT 依赖 WASI。导入表里允许出现的只有绑定生成器的胶水函数（抛异常、创建字符串、共享内存这几样）。

#### Scenario: 导入表只有胶水函数

- **WHEN** 用 wasm 分析工具打印模块的导入段
- **THEN** 每一项都来自绑定生成器的胶水模块，没有 `wasi_snapshot_preview1`，也没有别的模块

#### Scenario: 没有文件与网络入口

- **WHEN** 在模块的导入段里查找文件读写、网络套接字、时钟、随机数、环境变量相关的名字
- **THEN** 一个都没有

### Requirement: 基线指令集可用

包 SHALL 在不含 SIMD 等扩展指令的基线 WebAssembly 上运行；SHALL NOT 依赖特定浏览器的特性。

#### Scenario: 基线环境

- **WHEN** 在只支持基线 WebAssembly 的环境里回放向量
- **THEN** 全部通过

### Requirement: WASI 组件接口

内核 SHALL 能编译成 WASI 组件，接口以 WIT 描述并入库；组件的操作 SHALL 与库函数一一对应，参数与结果 SHALL 是 JSON 文本。

#### Scenario: WIT 与操作一一对应

- **WHEN** 把入库的 `liannu.wit` 里的函数与库函数清单对照
- **THEN** 一一对应，没有多也没有少

#### Scenario: 在 WASI 宿主里调用

- **WHEN** 在一个 WASI 宿主里加载组件并调用判定
- **THEN** 输出与向量期望逐字节相同

### Requirement: 体积与冷启动有预算

WASM 模块的体积与冷启动耗时 SHALL 在立项时量一次并写进基准；之后的改动 SHALL NOT 让两项变差超过 10%。

#### Scenario: 预算门禁

- **GIVEN** 基准里的体积与冷启动基线
- **WHEN** 运行发布前门禁
- **THEN** 超出预算 10% 使门禁失败

### Requirement: 输出与向量一致

WASM 入口跑向量集的输出 SHALL 与期望逐字节相同。

#### Scenario: 向量回放

- **WHEN** 在 WASM 入口回放向量集
- **THEN** 全部逐字节一致
