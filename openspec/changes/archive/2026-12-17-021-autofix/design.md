# Design

## Context

规格已冻结（七条 requirement），实现要回答的是四个工程问题：修正的**偏移从哪来**（sqlparser span 口径）、**谁标注安全级**（规则注册表）、**怎么应用**（分组/重叠/复检回滚）、**在哪个入口暴露**（内核纯函数 + CLI 文件面）。可用底座：advisory 注册表已有 STY.013/SEM.005 等规则与 `corpus/advisory/` 冻结回放；formatter 的 `statement_slices` 已解决「语句边界不可恢复」问题（原样透传不可格式化片段）——autofix 的语句定位可复用同一套机制。

## Goals / Non-Goals

**Goals:**

- 规格七条场景全部转绿，且各有对抗用例（多字节、`/*!` 可执行注释、重叠、复检失败回滚）。
- 修正表达与规则注册表同源：规则代码产出修法，不出现「报告说能修、注册表没有修法」的平行定义。
- 位置口径吃掉本仓已知的三个坑（span 排他性、`/*!` 重切、多字节边界），并用语料钉死。

**Non-Goals:**

- 不做编辑器内格式化式「边写边修」（LSP 另有车道）；不做 `--unsafe` 以外的灰区分级；不做跨文件重构；预设版本号。

## Decisions

### D1 修正的表示与契约位置

- `FixSuggestion { rule: String, safety: FixSafety, start_byte: u64, end_byte: u64, replacement: String }`，`FixSafety ∈ {Safe, Unsafe}`；挂在 advisory 报告条目的可选 `fixes` 字段下（`Vec<FixSuggestion>`，BTreeMap 语义不引入，字段顺序即声明序）。
- 契约演进按 `docs/versioning.md` 加式口径：新增可选字段不升 `advisory/1`；contracts 三件（schema/.d.ts/pyi）重生成入库，`contracts_sync`/`ts_types_sync` 守卫照常。
- 偏移一律**字节**（与仓内 span 口径一致），文档写明指向 UTF-8 原文；替换文本也按字节区间定义。

### D2 偏移来源与位置口径

- 规则实现侧在命中处直接给出修法区间：规则本身持有 AST 节点与 span，禁止「事后按字符串搜索修法位置」的旁路（那是对抗语料的漏斗）。
- 三个已知坑的对策：span 端点排他性按 027 号坑口径处理；`/*!` 可执行注释重切 span 落前缀字节按 037 号坑向前回溯；多字节内容先 `floor_boundary` 钳字符边界（032 号坑）——三者各进对抗语料。
- 复用 `format/mod.rs` 的语句边界机制做「按语句分组」：不可恢复边界时该语句自动放弃修法（fail-closed），报告说明原因。

### D3 安全分级与注册表

- `RuleEntry`（注册表）增 `fix: Option<FixMeta>`，`FixMeta { safety, build: fn(&Statement) -> Option<FixSuggestion> }`——修法构造是规则实现的纯函数，与判定同文件（仓规：测试与规则同文件）。
- 甄别口径：**Safe = 只改外观且可证明不改变执行结果**（COUNT(1)→COUNT(*)、关键词大小写类）；**Unsafe = 改变执行结果**（SEM.005 去排序项）。拿不准的一律不登记修法（fail-closed）；登记清单与理由进 ADR。

### D4 应用引擎（纯函数，零 IO）

```
apply_fixes(sql, dialect, policy, advice, SafetyFilter) -> FixOutcome
FixOutcome { text: String, applied: Vec<FixSuggestion>, rolled_back: Vec<Rollback{statement, reason}>, abandoned: Vec<Abandon{statement, rules}> }
```

- 流程：按语句分组 → 组内区间重叠检测（重叠=整组放弃并报规则编号）→ 安全过滤（默认只 Safe；Unsafe 需显式开启且只出现在报告里标注）→ 应用 → 整文重解析+重审核（复检：被修规则不再命中、无新增严重级、解析成功——任一不满足整语句回滚并报原因）→ 幂等性自检（对输出再跑一遍修法收集，必须为空，否则视为框架缺陷）。
- **判定不变**在引擎内断言：修正前后判定报告逐字节相同，不等即回滚——规格红线在数据结构上成立，不靠调用方自觉。

### D5 入口面

- 内核：`pub mod autofix` 纯函数（wasm32 零 IO 口径不变，绑定面暂不暴露——规格场景全是 CLI 形态；绑定暴露留待需求出现再立项）。
- CLI：新子命令 `liannu fix <files...> [--unsafe] [--fix-dry-run] [--policy ...]`；`--fix-dry-run` 输出 unified diff 风格差异；不带 `--fix` 等价 dry-run 语义（不写盘）；只写「内容实际变化」的文件。退出码沿用 CLI 三态约定（成功 0 / BLOCKED 类 1 / 用法错误 2）。

### D6 语料与门禁

- `corpus/autofix/cases.jsonl` + `expected.jsonl`：五类冻结用例——安全应用、不安全默认不动/显式应用、重叠整组放弃、复检回滚、幂等；外加多字节与 `/*!` 对抗各一。回放双入口（内核函数 + CLI）逐字节一致；`gen_autofix_corpus` example 沿 mapper/plans 语料的「生成后人工甄别再冻结」纪律。
- 全量门禁不回退：cov 下限只升不降、fmt 后重生成物同步、`--locked` 全绿。

## Risks / Trade-offs

- [span→字节偏移在注释/多字节下漂移] → 三个已知坑各钉一条对抗语料；修法只由规则实现侧给出，禁止字符串搜索旁路。
- [复检回滚与「修完不再命中」互相矛盾时（规则两态抖动）] → 回滚优先（fail-closed），抖动用例进语料。
- [Unsafe 修法被误当 Safe 登记] → 甄别清单进 ADR 逐条留理由；语料里为每条 Unsafe 修法配「默认不动」用例。
- [契约加式字段被旧消费方视为未知字段] → 各入口 JSON 解析本就按契约结构读取，可选字段向后兼容；versioning.md 登记。
