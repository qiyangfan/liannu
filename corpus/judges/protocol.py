"""裁判适配器协议（judge-adapters 规格；ADR-0012）：换行分隔 JSON 进出。

输入每行 `{"id", "dialect", "sql"}`；输出每行 `{"id", "syntax": "valid"|"invalid"[, "detail"]}`。
无状态：同样输入产生同样输出；单条的内部错误折成 invalid 带明细，不影响其余行。
"""

import json
import sys


def serve(judge):
    """逐行应答。judge(sql) -> (syntax, detail)；detail 可为空串。"""
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        req = json.loads(line)
        try:
            syntax, detail = judge(req["sql"])
            if syntax not in ("valid", "invalid"):
                raise ValueError(f"judge returned {syntax!r}")
        except Exception as e:  # noqa: BLE001 — 裁判内部错误按协议折成 invalid，批处理不中断
            syntax, detail = "invalid", f"{type(e).__name__}: {e}"
        out = {"id": req["id"], "syntax": syntax}
        if detail:
            out["detail"] = str(detail).replace("\n", " ")[:160]
        sys.stdout.write(json.dumps(out, ensure_ascii=False) + "\n")
    sys.stdout.flush()
