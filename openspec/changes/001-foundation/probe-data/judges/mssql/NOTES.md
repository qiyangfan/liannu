# SQL Server 官方解析器裁判（Microsoft.SqlServer.TransactSql.ScriptDom 180.154.0）

只调用解析入口（`Parse`），不连接任何数据库、不执行任何语句。2026-12-13 主会话搭的。

不需要 SQL Server 的容器镜像，也就不涉及微软对数据库服务器的许可协议；ScriptDom 本身是微软开源的解析器库（MIT 许可、零依赖）。

## 要什么

- PowerShell 7（实测 7.5.4）。它自带 .NET 运行时，不用另装 .NET SDK——立项时试过装 SDK（233 MB，本机网络下 40 分钟只走到约 9 KB/s），放弃。
- `Microsoft.SqlServer.TransactSql.ScriptDom.dll`：取 nuget 包里 `lib/net8.0/` 的那一份（6,964,024 字节）。

两样都是二进制，不入库，放在 `${LIANNU_JUDGE_WORK}/work-mssql/` 下（`LIANNU_JUDGE_WORK` 默认是 `/tmp/liannu-judge-work`）。

## 怎么拿

```bash
W="${LIANNU_JUDGE_WORK:-/tmp/liannu-judge-work}/work-mssql"
mkdir -p "$W/pwsh"

# 包 21,122,448 字节；www.nuget.org 会 302 到 nuget.azure.cn，所以要带 -L
curl -L -o "$W/scriptdom.nupkg" \
  https://www.nuget.org/api/v2/package/Microsoft.SqlServer.TransactSql.ScriptDom/180.154.0
unzip -j "$W/scriptdom.nupkg" 'lib/net8.0/Microsoft.SqlServer.TransactSql.ScriptDom.dll' -d "$W"

# PowerShell：GitHub 的 PowerShell/PowerShell 发布页，71,003,475 字节，解压后直接运行。
# 下面是 Apple Silicon 的那一份；别的机器到发布页选对应平台的包
curl -L -o "$W/pwsh.tar.gz" \
  https://github.com/PowerShell/PowerShell/releases/download/v7.5.4/PowerShell-7.5.4-osx-arm64.tar.gz
tar -xzf "$W/pwsh.tar.gz" -C "$W/pwsh" && chmod +x "$W/pwsh/pwsh"
```

网络慢的时候用可续传的循环下载（`curl -C -`），并且以 curl 的退出码判断是否下完——只看 HTTP 状态码会把截断的文件当成下完了。

## 怎么跑

在 `judges/` 目录下（`Judge.ps1` 会先找自己旁边的解析库，没有就到 `$LIANNU_JUDGE_WORK/work-mssql/` 下找）：

```bash
export LIANNU_JUDGE_WORK="${LIANNU_JUDGE_WORK:-/tmp/liannu-judge-work}"
W="$LIANNU_JUDGE_WORK/work-mssql"
"$W/pwsh/pwsh" mssql/Judge.ps1 -InputJson inputs/probes_mssql.json -OutputJson "$LIANNU_JUDGE_WORK/out/mssql_official.json"
"$W/pwsh/pwsh" mssql/Judge.ps1 -InputJson inputs/sanity_mssql.json -OutputJson "$LIANNU_JUDGE_WORK/out/mssql_sanity.json"
```

输入是一个数组，每项带 `idx`、`tag`、`sql`；输出是同长度的数组，每项带 `official`（`合法` / `不合法` / `其他`）、`official_msg`、`exception`。
跑完用 `python merge_results.py mssql "$LIANNU_JUDGE_WORK/out/mssql_official.json"` 并入 `../results/mssql_official.json`。

2026-12-13 用归档后的脚本重跑过：88 条探针与 13 条自检，与立项时逐条一致。

## 踩过的坑

- 静态的 `Parse` 写死用旧版解析器（而且类型是抽象基类，PowerShell 里报「没有这个方法」）。要用最新语法（`TSql180Parser`）必须 `[Activator]::CreateInstance` 实例化之后调实例方法。脚本会自己挑包里编号最大的解析器。
- `SELCT 1` 在 T-SQL 里语法成立（`SELCT` 被当成列别名）。自检 13 条里 12 条符合预期，不符合的就是它。
- 纠正了一条人工标注：`SELECT * FROM t WHERE a = @p AND b = ?` 不合法——T-SQL 只认 `@名字` 做参数，不认问号。
