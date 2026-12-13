# ADR-0044 契约先行与一致性向量

状态：已接受　日期：2026-12-13

## 决策

Rust 类型生成 JSON Schema（schemars）；类型声明生成器从 Schema 到 Python .pyi、TypeScript .d.ts、Java 记录、Go 结构体（只用 Schema 的一个子集，见 008 design D1）；向量集 conformance/vectors.jsonl 由内核生成；规范序列化只在内核实现一次；契约里没有浮点数（小数用十进制文本）。

## 理由

各语言手抄平行定义违反契约单一来源（红线 5）。

## 影响

- 初版实现：C 接口（liannu-c）交付；四个类型声明生成器为持续项（原型先拿 report 类型走通）。
