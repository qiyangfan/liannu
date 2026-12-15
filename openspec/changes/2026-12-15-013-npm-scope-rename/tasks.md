# 013 任务

## 1. 改名与重新生成

- [x] 1.1 两份 package.json：`@qiuyefei/liannu`（含五平台 optionalDependencies 改名）、`@qiuyefei/liannu-wasm`
- [x] 1.2 三份 README（根、liannu-node、wasm）与演练场门面注释的引用同步
- [x] 1.3 重新生成 napi loader（index.js 中 57 处平台包 require 指向新 scope）与平台包目录（create-npm-dirs + artifacts 收集）
- [x] 1.4 验证：napi 回放 1979 条逐字节通过（24ms）；双包 `npm pack --dry-run` 名称与内容正确
- [ ] 1.5 `npm stage publish` 六连（五平台 → `@qiuyefei/liannu` → `@qiuyefei/liannu-wasm`）——待 owner 创建 npm 组织 `qiuyefei`
- [ ] 1.6 owner 在 npmjs.com Staged Packages 批量批准（一次 2FA 挑战）
