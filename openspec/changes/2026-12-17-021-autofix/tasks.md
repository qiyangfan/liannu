# Tasks

## 1. 修正的表示与注册表

- [ ] 1.1 `crates/liannu/src/autofix/`（或 advisory 内模块）：`FixSuggestion`/`FixSafety` 类型 + advisory 条目可选 `fixes` 字段；contracts 三件（schema/.d.ts/pyi）重生成，同步守卫绿
- [ ] 1.2 注册表 `RuleEntry` 增 `fix: Option<FixMeta>`（safety + 修法构造纯函数，与规则实现同文件）
- [ ] 1.3 `STY.013` 安全修法（`COUNT(1)`→`COUNT(*)`）与 `SEM.005` 不安全修法（去 `ORDER BY` 排序项）接线；其余规则逐条甄别，「不登记」清单留痕进 ADR

## 2. 应用引擎（纯函数，零 IO）

- [ ] 2.1 按语句分组（复用 formatter 语句边界机制；边界不可恢复 → 该语句放弃修法并报告）+ 组内重叠检测（重叠=整组放弃并报规则编号）
- [ ] 2.2 安全过滤（默认只 Safe；Unsafe 只出现在报告并标注需显式开启）+ 应用
- [ ] 2.3 复检回滚：重解析+重审核，被修规则不再命中、无新增严重级、解析成功——任一不满足整语句回滚并报原因；判定前后逐字节一致在引擎内断言
- [ ] 2.4 幂等自检（对输出再收集修法必须为空）；单元测试覆盖五类行为 + 多字节/`/*!` 对抗各一

## 3. CLI `liannu fix`

- [ ] 3.1 子命令与旗标：`--unsafe`、`--fix-dry-run`（差异输出）、不带 `--fix` 不写盘、`--fix` 只改内容变化的文件；退出码沿三态约定
- [ ] 3.2 CLI 集成测试：`--fix-dry-run` 文件不变、`--fix` 安全应用、`--unsafe` 显式应用、复检回滚路径；与内核函数输出一致

## 4. 语料与门禁

- [ ] 4.1 `gen_autofix_corpus` example → `corpus/autofix/{cases,expected}.jsonl`（五类 + 对抗用例），人工甄别后冻结
- [ ] 4.2 内核 + CLI 双入口回放逐字节一致测试；全量既有门禁不回退（fmt/clippy/test --locked/machete/cov 只升不降/deny/wasm32 双 check/1.98.1）

## 5. 文档与收尾

- [ ] 5.1 ADR 追记（formatter/advisory 域篇）：修法登记清单与安全级理由、位置口径三坑对策、回滚语义
- [ ] 5.2 README/CHANGELOG 未发布段记入（不写版本号）；`openspec validate 2026-12-17-021-autofix --strict --no-interactive` 通过；工作树只含允许文件
