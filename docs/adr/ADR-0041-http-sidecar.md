# ADR-0041 HTTP 边车

状态：已接受　日期：2026-12-13

## 决策

liannu-server：axum、/v1 路由（health/ready/check/analyze）、请求体上限、状态码（200/400/404/405/413/429/500）与英文错误体；无状态（无会话/Cookie/缓存）；日志不含请求体；默认只绑定本机；容器形态非 root、根文件系统只读。POST /v1/check 与 liannu check --json 输出逐字节相同（三入口一致性）。

## 理由

AI 代理与网关需要毫秒级 HTTP 调用；无执行接口是安全边界。

## 备选方案

- gRPC：生态窄；- SSE 长连接：无状态要求冲突。
