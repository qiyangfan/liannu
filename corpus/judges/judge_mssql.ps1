# SQL Server 官方裁判（judge-adapters 协议适配器；002 任务 3.9）。
# 只调用 ScriptDom 的解析入口 Parse，不连数据库、不执行任何语句。
# DLL 不入库（二进制）：先找本目录，缺了取 $env:LIANNU_JUDGE_WORK/work-mssql/ 下
# （获取步骤见立项 probe-data/judges/mssql/NOTES.md：nuget 180.154.0 的
# lib/net8.0 那一份）。需要 PowerShell 7。
$ErrorActionPreference = 'Stop'
$Dll = Join-Path $PSScriptRoot 'Microsoft.SqlServer.TransactSql.ScriptDom.dll'
if (-not (Test-Path $Dll)) {
    $work = if ($env:LIANNU_JUDGE_WORK) { $env:LIANNU_JUDGE_WORK } else { '/tmp/liannu-judge-work' }
    $Dll = Join-Path $work 'work-mssql/Microsoft.SqlServer.TransactSql.ScriptDom.dll'
}
if (-not (Test-Path $Dll)) {
    Write-Error 'ScriptDom DLL not found; fetch per probe-data judges/mssql/NOTES.md'
    exit 2
}
Add-Type -Path $Dll
$asm = [Microsoft.SqlServer.TransactSql.ScriptDom.TSql160Parser].Assembly
$names = $asm.GetExportedTypes() | Where-Object { $_.Name -match '^TSql\d{3}Parser$' } | ForEach-Object { $_.Name }
$latest = $names | Sort-Object { [int]($_ -replace 'TSql(\d{3})Parser', '$1') } | Select-Object -Last 1
$type = $asm.GetType("Microsoft.SqlServer.TransactSql.ScriptDom.$latest")
# 静态 Parse 写死用旧版解析器；要用最新语法必须实例化后调实例方法（立项 Judge.ps1 同款）
$parser = [Activator]::CreateInstance($type, @($true))

foreach ($line in [Console]::In.ReadToEnd() -split "`n") {
    $t = $line.Trim()
    if (-not $t) { continue }
    $req = $t | ConvertFrom-Json
    $errors = $null
    $msg = ''
    $syntax = 'valid'
    try {
        $reader = [System.IO.StringReader]::new([string]$req.sql)
        $null = $parser.Parse($reader, [ref]$errors)
        if ($null -ne $errors -and ($errors | Measure-Object).Count -gt 0) {
            $syntax = 'invalid'
            $first = $errors | Select-Object -First 1
            $msg = '{0}: {1} (line {2}, column {3})' -f $first.Number, $first.Message, $first.Line, $first.Column
        }
    } catch {
        $syntax = 'invalid'
        $msg = $_.Exception.GetType().Name + ': ' + $_.Exception.Message
    }
    $msg = ($msg -replace "`r", ' ' -replace "`n", ' ')
    if ($msg.Length -gt 160) { $msg = $msg.Substring(0, 160) }
    if ($msg) {
        @{ id = $req.id; syntax = $syntax; detail = $msg } | ConvertTo-Json -Compress | Write-Output
    } else {
        @{ id = $req.id; syntax = $syntax } | ConvertTo-Json -Compress | Write-Output
    }
}
