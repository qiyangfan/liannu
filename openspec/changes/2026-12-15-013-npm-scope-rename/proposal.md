# 013 npm scope 改名：@liannu/* → @qiuyefei/*

## Why

npm 的 scope 是包名的一部分，且一经发布不可迁移（迁移=弃号重发，下载与依赖关系清零）——命名空间必须按长期使用的伞品牌定名，不能钉死在单个项目名上。`liannu` 与 `longzhong` 两个组织名在 npm 上均已被占用，owner 定名 `qiuyefei`。

发布面同时定案为 staged publishing（npm 2026 新发布面）：`npm stage publish` 对非 bypass 令牌不触发 2FA，维护者在 npmjs.com 的 Staged Packages 页批量批准——bypass-2fa 令牌已被官方弃用（2026-07-08 公告），不再申请。

## What Changes

- 包名 `@liannu/core` → `@qiuyefei/liannu`（napi 入口包），平台可选依赖 `@liannu/core-<platform>` → `@qiuyefei/liannu-<platform>`（五平台）
- 包名 `@liannu/wasm` → `@qiuyefei/liannu-wasm`
- napi loader（index.js）与平台包目录按新名重新生成；三份 README 与演练场门面注释的引用同步
- node-binding 与 wasm-binding 两份主规格中的包名标识符随之修改（行为不变，仅标识符）

## Impact

- 受影响规格：`specs/node-binding/spec.md`（1 条 requirement）、`specs/wasm-binding/spec.md`（1 条 requirement）
- 不受影响：crates.io / PyPI 的无 scope 名（`liannu` 等）；Rust 侧 binaryName `liannu-core` 与 .node 文件名不变；契约声明与门禁不变
- 前置：owner 在 npmjs.com 创建组织 `qiuyefei`（免费档）
