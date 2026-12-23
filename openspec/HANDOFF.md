# HANDOFF——会话交接（2026-12-22 · 3.0.0 发布轮收官）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 完整记录见 docs/release-auth-log.md（#33）、docs/mutation-baseline.md 与
> CHANGELOG.md（3.0.0 四小节）。

## 本轮结论（3.0.0 发布全链收口）

owner 指令「好的，发布 3.0.0 吧」=全发布面授权。发布前先核验下游零适配：modou
唯一真下游（`check --format json` 契约版本 2.0.0 与 crate 3.0.0 独立、必需字段全在
位、mysql certified/A 未变）；kongming 的 `packages/liannu` 是同名独立引擎零接入。

1. **发布面终态（全部验证）**：crates.io 七 crate 3.0.0（#24 依赖序逐个上架 + API
   验证，liannu-cli tarball 实测 README 内 mcp-name 令牌在档）；PyPI wheel+sdist
   （uv build/publish，CDN 轮询验证）；GitHub Release v3.0.0 四资产（CLI tarball /
   wheel / sdist / SHA256SUMS，notes 沿用 2.0.0 风格六亮点）；MCP 注册表
   io.github.qiyangfan/liannu@3.0.0（owner 设备流授权后 publish）；npm 七包 3.0.0
   全上架（ADR-0077 staged publishing：`npm stage publish` 免 OTP→网页批准两批，
   darwin-arm64 首次漏批=时序差由 owner 补批；消费者路径验证=临时目录真实
   `npm install @qiuyefei/liannu`、native 加载、pg_sleep BLOCKED、SELECT 1 PASS）。
2. **产物构建**：tag v3.0.0（annotated「连弩 3.0.0 正式发布」）；发布准备提交
   36ea775（CHANGELOG 定稿）；auth-log #33 = 371ec85；darwin-arm64 .node 因
   macos-latest runner 两连零步骤取消改本机构建（同 commit 源码 + 全量 replay
   62/62 冒烟）。
3. **CI 终态全绿**：发布 commit 线五工作流 success（js-bindings 第三次 macos-latest
   跑成）。
4. **本轮新修（收尾轮）——semver-checks 发布门禁两个真缺陷**：①触发器矛盾：`on.push`
   只收 main、job 却挂在 tag/dispatch 条件上，自 027 上线从未可达（v3.0.0 tag 推送
   零触发实测）；②假绿：上游 0.52.0（2026-12-02）不解析 rustdoc JSON format 60/61
   （nightly 实测），279 项检查全 skip、RC=0。修=`on` 接 `workflow_dispatch` +
   实效守卫（实际执行 0 项检查即 `::error` 红；`set -o pipefail` 顺带防 tee 管道
   掩蔽退出码）；守卫红已本地实证。**tag 触发与 pin 升级等上游发版后同批接**
   （ci.yml 触发器与 job 内注释已写明动作）。
5. **收口待办**：format/{mod,doc}/profile 三文件复验实质已由 cc2532a 定稿后的干净批
   认证覆盖（mod.rs 114 变体 94.8% / doc.rs 100% / profile.rs 186 变体 0 漏抓，
   此后零代码改动），全量基线数字随下一例行夜批自然滚动，非独立待办。
6. **030 mapper 注入范围澄清实施并归档（2026-12-22）**：`DOLLAR` 四类上下文文案改为
   「来源未验证的潜在注入面」（path 类只称动态绑定路径风险，不称已证实语法注入；
   先失败测试后改文案，mapper 语料 4 行同步甄别，码值/级别/结构不变）；威胁模型
   固定 TH-01~TH-13 六字段（新增 TH-13 与 TH-05 分立，验证指向 mapper_replay）；
   `PASS` 范围写入 README 与 `mapper --help` 并实跑 fixture。门禁全家绿（llvm-cov
   87.11%、openspec 75 项 strict）。**活跃 change 清零。**
7. **3.0.1 补丁发布（2026-12-22）**：孔明接入实测暴露 3.0.0 发布缺陷——Python 门面
   `Engine.guard` 成功路径误抛 `BlockedError`（018 后计划序列化无 `status`，门面仍判
   `status=="execute"`）。修复 9836200（判据改 verdict 三态 + `test_guard.py` 真引擎
   四用例）经独立评审零缺陷后入库；版本对齐 b9c62ce+7231bcf（workspace/pyproject/
   server.json 三处 3.0.1，语料重生成 2042 行纯 engine_version 差异甄别过，v3.0.1
   tag 因 pyproject 补齐平移到正确提交）；发布面：crates.io 七 crate ✓ / PyPI ✓
   （wheel 内修复实核）/ GitHub Release v3.0.1 ✓ / MCP 待 owner 设备流重登（令牌
   短时效）/ npm 跳过（缺陷仅 Python 门面，2.1.0 先例允许面漂移，auth-log #34 记档）。
   评审教训入坑册 #105（repo `.so` 陈旧产物让 python/tests 静默测旧行为——跑门前
   先重建）。
8. **3.0.2 补丁发布（2026-12-23）**：孔明列级承接与理解面承接需要 Python 入口——
   门面三入口 `guard_with_catalog`/`release_with_catalog`/`advisory`（catalog 归一与
   detach 镜像 interpret 模式，绑定回归五用例）+ 修复限定列引用（`t.col` 形态）
   选择列表脱敏漏改（投影改写此前只命中裸列引用，限定列不替换脱敏表达式；现按
   最后一段标识符命中，脱敏产物输出列名恒保持原列名）。源码 216f152+39df6f6、
   发布准备 0d3662b（三处版本 3.0.2 + 语料 2042 行纯 engine_version 差异甄别过）；
   发布面：crates.io 七 crate ✓（sparse index 逐 crate 确认；crates.io API 轮询
   会被限流误杀，传播确认一律走 index.crates.io）/ PyPI ✓（孔明双面 uv.lock 解析
   3.0.2 实装）/ tag v3.0.2 + GitHub Release ✓ / MCP 待 owner 设备流（3.0.1 轮
   遗留两轮一并补）/ npm 跳过（改动面无 npm 对应路径，#34 先例）。auth-log #35。

## 已裁决终态（历史轮，详录见 baseline.md 与 CHANGELOG 3.0.0 四小节）

- 2026-12-21 裁决轮六项 + 休眠承诺删除（spec 两 SHALL + LineSuffix 死变体）；
  增量评审四缺陷 + 第五缺陷修复 + 冗余防线删除，二次复审缺陷 0 / 风险 0。
- 2026-12-20/21 变异战役 3363 变体收官 + 增量评审轮认证终账（mod.rs 94.8%、
  doc.rs 100%、profile.rs 0 漏抓、fuzz 268,273 次零崩溃）。

## 待 owner 决定

- 无挂起项。015-7.3 手动验收（LSP 真实编辑器人工验收）owner 明示不急暂缓。

## 待办（非阻塞）

- **cargo-semver-checks 上游支持**：0.52.0 仍不解析 rustdoc JSON format 60/61。
  上游发版后在**同一提交**里升 ci.yml 的 `--version` pin + 把 `on.push` 的
  `tags: ['v*']` 接上（门禁即从手动演练转为发布硬闸）。
- **已知限制立项候选**：CTE 体折行与 Leading 逗号观感；CRLF 换行归一。
- **下一例行夜批**：全量基线滚动（三文件认证已先行覆盖，见本轮结论第 5 条）。

## 交接须知（最容易重踩的四件事）

1. **认证数字必须干净批**：争抢态 caught 假阳性、flaky 重试会把真杀降级 MISSED——
   missed.txt 必须对照基础日志 `test result:` 行复核（坑册 #102/#103）。
2. **批运行中禁止编辑树/并发重负载**：变体拷贝取测试时刻树快照；llvm-cov 等重门禁
   等认证批收口后再跑。
3. **单文件认证参数**：`cargo mutants -p liannu -f <file> -o <dir> --jobs 4
   --timeout 120`（8 路会顶死 24GB 内存——owner 实证）。
4. **npm 发布一律 staged publishing**（ADR-0077 / 坑册 #104）：`npm stage publish`
   免 OTP→npmjs.com Staged Packages 页批准；直接 `npm publish` 撞 EOTP；
   stage id 批准后 404=已转正式；平台子包版本是 git-ignored 组装目录，每次发布
   手工 bump（主包 optionalDependencies 钉精确版）。
