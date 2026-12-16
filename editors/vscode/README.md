# vscode-liannu（015 最小宿主）

薄客户端：携带并启动 `liannu-lsp`，把设置传给服务器；扩展代码零判定逻辑
（vscode-extension 规格「扩展不藏逻辑」的机检在仓库架构测试里）。

## 本地安装（不进市场）

```sh
# 1. 编译语言服务器（release，随 vsix 打包）
cargo build --release -p liannu-lsp
mkdir -p bin && cp ../../target/release/liannu-lsp bin/   # 本地打包仅覆盖当前平台（Windows 产物为 liannu-lsp.exe）；分平台 vsix 是 015 的 Non-goal，跨平台走 liannu-lsp.server.path 指定

# 2. 打包 vsix 并安装
npm install
npm run package
code --install-extension vscode-liannu-0.1.0.vsix
```

`liannu-lsp.server.path` 可覆盖二进制路径（开发态直接指 target/debug/liannu-lsp）。
方言配置经 `.liannu.yaml`（或 `.liannu.json`）工作区文件；保存后服务器自动重诊。
