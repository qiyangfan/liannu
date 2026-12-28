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

## 配置文件的补全与校验（009「结构定义公开」）

`npm run package` 会把 `contracts/config.schema.json`（由 Rust 类型生成入库，
`liannu schema config` 导出同一份）拷进扩展目录，扩展对 `.liannu.json` 声明了
`jsonValidation`——VS Code 内置 JSON 语言服务直接生效，无需额外设置。

`.liannu.yaml` 是规格主形态：内置 JSON 校验不覆盖 YAML，需要用户侧装 YAML
扩展（redhat.vscode-yaml）并做一次工作区映射：

```json
{
  "yaml.schemas": {
    "./config.schema.json": [".liannu.yaml"]
  }
}
```

（映射相对路径指向扩展目录里的 `config.schema.json` 时按 VS Code 提示补全；
也可把仓库里的 `contracts/config.schema.json` 路径直接写进映射。）
