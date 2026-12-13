# ADR-0048 WASM 与演练场

状态：已接受（骨架决策）　日期：2026-12-13

## 决策

@liannu/wasm（wasm-bindgen）接口面与 Node 包相同；不需要宿主能力（核心库零 IO 的自然结果）；WASI 组件与 liannu.wit；体积与冷启动基线；演练场（vite）四个面板、可分享链接、内容安全策略禁止外联。

## 影响

- 实现为持续项（wasm-pack 工具链）。
