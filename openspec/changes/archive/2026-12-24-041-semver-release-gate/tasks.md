# Tasks

## 1. CI 触发与 semver 判据

- [x] 1.1 在 `.github/workflows/ci.yml` 的 `push` 事件增加 `tags: ['v*']`，保留 `workflow_dispatch` 和 tag/手动触发条件，并修正过时注释；验证：workflow linter 通过，事件配置同时覆盖版本 tag 与手动演练。
- [x] 1.2 删除 `PASS_SUM == 0` 失败分支，保留 `set -o pipefail`；验证：使用 major-version baseline 运行 semver-checks 时零 pass 不再误报，且 checker 非零退出经 `tee` 仍令 job 失败。

## 2. 集成验收

- [x] 2.1 按 CI 中的实际参数执行 `cargo semver-checks`，确认 v2 → v3 major bump 的合法跳过场景成功且真实 API 检查失败仍失败；验证：记录完整命令、工具版本及退出码。
- [x] 2.2 运行 `git diff --check` 并核对 tag push 与 `workflow_dispatch` 都能满足 job 条件；验证：无空白错误，触发条件与发布门禁说明一致。
