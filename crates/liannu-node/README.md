# @qiuyefei/liannu

连弩（liannu）SQL 安全引擎的 Node 绑定：napi-rs 原生模块，同步与异步双面，接口面与
[@qiuyefei/liannu-wasm](https://www.npmjs.com/package/@qiuyefei/liannu-wasm) 相同。核心库纯计算、零 IO。

## 安装

```sh
npm install @qiuyefei/liannu
```

平台二进制以 optionalDependencies 分发（darwin-arm64 / darwin-x64 / linux-x64-gnu /
linux-arm64-gnu / win32-x64-msvc），安装时按当前平台自动选择。

## 用法

```js
import { Engine, Policy, engine_version } from '@qiuyefei/liannu';

const engine = new Engine('MySQL', null, null);   // 方言、最大深度上限、最大长度上限
const policy = new Policy(null, 'MySQL');          // 策略 JSON（null = 内置默认策略）
const report = JSON.parse(engine.check_text('SELECT * FROM t WHERE id = 1', policy));
```

`Engine` 上的操作面（全部 snake_case，入参 SQL 与策略、出参报告 JSON 字符串）：
`check_text` / `guard_text` / `analyze_text` / `lint_text` / `explain_text` /
`lineage_text` / `catalog_text`；同名 `_async` 后缀方法走 libuv 线程池（结果与同步面
逐字节一致，错误码以 `[code]` 前缀进 message——napi 3.17 Task 签名所限）。
自由函数：`format_text` / `default_policy` / `engine_version` / `contract_version`。

判定报告与 CLI `--json` 输出一致：函数签名见包内 `index.d.ts`，JSON 数据形状见
`contract.d.ts`（由 Rust 类型经 JSON Schema 派生，ADR-0044）。

## 语料回放

1979 条冻结语料在本绑定上与 CLI 逐字节一致（仓库 `node --test crates/liannu-node/test/replay.test.mjs`）。
