# ADR-0046 Python 接口

状态：已接受　日期：2026-12-13

## 决策

001 交付 check/guard 两个调用；008 扩展为七个调用（check、analyze、guard、catalog、rules、policy、explain），返回带类型标注的不可变对象；异常五类与错误码对应；纯计算期间释放 GIL（py.detach）；maturin 产出 abi3 轮子。

## 理由

kongming 的接入只需要 check/guard；其余语言能力按 008 的接口面覆盖。

## 影响

- 初版实现：check/guard 已交付；七调用扩展随接口面（持续项）。
