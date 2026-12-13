# ADR-0045 C 接口与未定义行为防护

状态：已接受　日期：2026-12-13

## 决策

libliannu 垫层：句柄、JSON 进出、七种错误码（Ok/InvalidArgument/ParseError/DepthExceeded/SqlTooLarge/PolicyError/EngineError）、catch_unwind 兜底（panic 不穿越 C 接口）；输入只读、输出由 liannu_string_free 释放；核心库禁 unsafe，垫层是唯一含 unsafe 的 crate，每处写明不变量；无全局可变状态，句柄不可变跨线程。

## 理由

未定义行为无法用测试排除，只能从结构上不让它出现（红线 10）。

## 影响

- 初版实现：liannu_engine_new/free、liannu_check、liannu_check_safe、liannu_string_free、liannu_version；cbindgen 头文件与 asan/Miri 用例为持续项。
