# SQL Server 官方解析器裁判（Microsoft.SqlServer.TransactSql.ScriptDom，微软官方的 T-SQL 解析器）。
# 只调用解析入口（Parse），不连接任何数据库、不执行任何语句。
param(
    [Parameter(Mandatory = $true)][string]$InputJson,
    [Parameter(Mandatory = $true)][string]$OutputJson,
    [string]$Dll = ""
)
$ErrorActionPreference = 'Stop'
# 解析库默认取本目录下的；本目录没有（二进制不入库）时取 $env:LIANNU_JUDGE_WORK/work-mssql/ 下的
if (-not $Dll) {
    $Dll = "$PSScriptRoot/Microsoft.SqlServer.TransactSql.ScriptDom.dll"
    if (-not (Test-Path $Dll) -and $env:LIANNU_JUDGE_WORK) {
        $Dll = Join-Path $env:LIANNU_JUDGE_WORK "work-mssql/Microsoft.SqlServer.TransactSql.ScriptDom.dll"
    }
}
Add-Type -Path $Dll
$asm = [Microsoft.SqlServer.TransactSql.ScriptDom.TSql160Parser].Assembly
$names = $asm.GetExportedTypes() | Where-Object { $_.Name -match '^TSql\d{3}Parser$' } | ForEach-Object { $_.Name }
$latest = $names | Sort-Object { [int]($_ -replace 'TSql(\d{3})Parser', '$1') } | Select-Object -Last 1
$type = $asm.GetType("Microsoft.SqlServer.TransactSql.ScriptDom.$latest")
# 静态的 Parse 写死用旧版解析器；要用最新语法必须实例化后调实例方法
$parser = [Activator]::CreateInstance($type, @($true))
$version = $asm.GetName().Version.ToString()
Write-Host "ScriptDom $version；可用的解析器：$($names -join ', ')；使用 $latest"
$probes = Get-Content -Raw -Encoding utf8 $InputJson | ConvertFrom-Json
$results = foreach ($p in $probes) {
    $errors = $null
    $msg = ''
    $exception = ''
    $official = '合法'
    try {
        $reader = [System.IO.StringReader]::new([string]$p.sql)
        $null = $parser.Parse($reader, [ref]$errors)
    }
    catch {
        $official = '其他'
        $exception = $_.Exception.GetType().Name
        $msg = $_.Exception.Message
    }
    if ($official -eq '合法' -and $null -ne $errors) {
        $count = ($errors | Measure-Object).Count
        if ($count -gt 0) {
            $official = '不合法'
            $first = $errors | Select-Object -First 1
            $msg = "{0}: {1} (line {2}, column {3})" -f $first.Number, $first.Message, $first.Line, $first.Column
        }
    }
    [ordered]@{ idx = $p.idx; tag = $p.tag; sql = [string]$p.sql; official = $official; official_msg = $msg; exception = $exception }
}
$results | ConvertTo-Json -Depth 4 -AsArray | Set-Content -Encoding utf8 $OutputJson
Write-Host "已写出 $OutputJson（$($results.Count) 条）"
