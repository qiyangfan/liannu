# @qiuyefei/liannu-wasm

连弩（liannu）SQL 安全引擎的 WASM 绑定：纯计算、零 IO，接口面与
[@qiuyefei/liannu](https://www.npmjs.com/package/@qiuyefei/liannu) 相同，全部计算在 wasm 内存内完成。

## 安装

```sh
npm install @qiuyefei/liannu-wasm
```

## 用法

```js
import init, { Engine, Policy } from '@qiuyefei/liannu-wasm';

// 浏览器 / bundler：默认 init() 按 import.meta.url 相对定位同目录的 wasm 字节
await init();

const engine = new Engine('MySQL', null, null);   // 方言、最大深度上限、最大长度上限
const policy = new Policy(null, 'MySQL');          // 策略 JSON（null = 内置默认策略）
const report = JSON.parse(engine.check_text('SELECT * FROM t WHERE id = 1', policy));
```

```js
// Node：fetch 不解析 file://，需显式传入 wasm 字节
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import init, { Engine, Policy } from '@qiuyefei/liannu-wasm';

const require = createRequire(import.meta.url);
await init(readFileSync(require.resolve('@qiuyefei/liannu-wasm/dist/liannu_wasm_bg.wasm')));
```

`Engine` 操作面（snake_case，出参为报告 JSON 字符串）：`check_text` / `guard_text` /
`analyze_text` / `lint_text` / `explain_text` / `lineage_text` / `catalog_text`。
接口类型见包内 `dist/liannu_wasm.d.ts`；报告 JSON 的数据形状见根目录 `index.d.ts`
（由 Rust 类型经 JSON Schema 派生的契约声明，ADR-0044）。

## 导入表白名单

wasm 产物只允许 `__wbg_*` / `__wbindgen_*` 等绑定胶水导入，禁止时钟、随机数、文件等
环境导入（仓库内 `cargo test -p liannu-wasm --test import_guard` 机器门禁）——零 IO
红线在 wasm 面同样成立。
