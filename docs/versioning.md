# 版本与弃用政策（011 任务 4.1）

## 各契约独立版本号

| 契约 | 当前 | 演进规则 |
| --- | --- | --- |
| 判定报告（report） | 2.0.0 | 新增可选字段/新增码 = 次版本递增；删除字段/改码含义 = 主版本递增 |
| 策略（policy） | 2.0.0 | 同上 |
| 执行计划（plan） | 1 | 见 006 ADR-0037 |
| 血缘（lineage） | 1 | 见 003 ADR-0016 |
| 画像（profile） | 1 | 见 003 ADR-0017 |
| 规则清单（rules） | 1 | 见 004 ADR-0020 |
| C 接口 | 1 | 见 008 ADR-0045 |
| 格式化（format） | 1 | 见 005 ADR-0028 |
| 解释（explain） | 1 | 见 003 ADR-0018 |
| 审核（advisory） | 1 | 见 004 ADR-0021 |

## 兼容规则

- 新增可选字段、新增判定码、新增规则、新增方言 = 向后兼容（次版本递增）。
- 删除字段、改变已有码的含义、收紧已发布方言的默认行为 = 破坏性变更（主版本递增）。
- 已发布版本的码表与规则编号不改义；废弃的码与规则保留并标注，至少保留两个次版本，
  移除只发生在主版本里。
- `dialect_tier` 字段按 002 的弃用政策保留两个次版本后废弃（当前一律 certified）。

## 门禁

- 契约结构定义（contracts/*.schema.json）的差异检查与发布门禁随 011 发布流水线。
- 编号不复用：停用的规则留在清单里（ADR-0020）。

## 第 1 代接口迁移

第 1 代（kongming packages/liannu 0.2.0）的 `(passed, reason)` 到 2.0 的三态对照表：
passed=true 且 reason 为空 → PASS；reason 以 BLOCKED/EMPTY 开头 → BLOCKED；
reason 以 PARSE_ERROR/DEPTH_EXCEEDED 开头 → ERROR。`dialect_tier` 字段保留。
