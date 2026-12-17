"""裁判适配器启动命令解析（judge-adapters 协议；九种官方裁判 + 对照裁判）。

驱动脚本（corpus/tools/run_judges.py / regen_judgments.py /
referee_format_check.py）统一从这里取适配器的 argv，使新增裁判只改这一处。
"""

import os
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent

# 有内置官方裁判适配器的九种方言
OFFICIAL = ("postgres", "mysql", "sqlite", "duckdb", "clickhouse", "mssql",
            "hive", "spark", "bigquery")


def adapter_command(dialect):
    """返回启动适配器的 argv；postgres/sqlite 是 Rust 侧测试（differential_postgres.rs /
    referee_sqlite.rs），没有进程级适配器，这里如实报不支持。"""
    py = [sys.executable, "-I"]
    if dialect in ("duckdb", "clickhouse"):
        return py + [str(HERE / "judge_embedded.py"), dialect]
    if dialect == "mysql":
        return py + [str(HERE / "judge_mysql.py"), "mysql"]
    if dialect == "mssql":
        pwsh = shutil.which("pwsh")
        if not pwsh:
            pwsh = (Path(os.environ.get("LIANNU_JUDGE_WORK", "/tmp/liannu-judge-work"))
                    / "work-mssql/pwsh/pwsh")
        return [str(pwsh), "-NoProfile", "-File", str(HERE / "judge_mssql.ps1")]
    if dialect in ("hive", "spark", "bigquery"):
        return py + [str(HERE / "judge_java.py"), dialect]
    raise SystemExit(
        f"{dialect}: 没有进程级官方裁判适配器"
        + ("（postgres/sqlite 的裁判在 Rust 测试里，见 tests/differential_postgres.rs 与 "
           "tests/referee_sqlite.rs）" if dialect in ("postgres", "sqlite") else ""))
