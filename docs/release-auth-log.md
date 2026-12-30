# 对外动作授权记录（011 任务 3.4：授权留痕）

规格依据：`openspec/specs/release-order-and-authorization/spec.md`（十八个对外动作逐个授权；
一次授权不覆盖另一个动作；每次对外动作记录动作、时间、授权人与结果）。

| # | 动作 | 时间（UTC+8） | 授权人 | 结果 | 备注 |
| --- | --- | --- | --- | --- | --- |
| 1 | 本地初始化仓库（git init） | 2026-12-12 | owner | 已完成 | 立项阶段 |
| 2 | 首次提交 | 2026-12-13 | owner | 已完成 | 立项材料入库 |
| 3 | 创建远端仓库并推送（github.com/qiyangfan/liannu） | 2026-12-13 | owner | 已完成 | 私有仓库 |
| 4 | 改为公开可见 | 2026-12-13 | owner | 已完成 | 公开前检查单：许可证 Apache-2.0 已定、密钥扫描无发现（仅测试夹具命中）、无内网地址、第三方许可声明在 deny.toml/NOTICE、README 与 SECURITY.md 就位；「文档站入门页」「公开运行器 CI 全绿」两项于本轮补齐（见下） |
| 5 | 主分支推送触发公开运行器 CI（含本轮 46 个提交） | 2026-12-13 | owner（授权「公开仓库」） | 已执行，结果见 CI 运行记录 | 公开前检查单第七项「持续集成在公开的运行器上全绿」的验证动作 |
| 6 | 创建公开测试仓库（007 任务 4.1：GitHub Action 组合动作验证） | 2026-12-13 | owner（授权「公开仓库」） | 见下文执行记录 | 仅用于 CI 集成验证，不含发布产物 |
| 7 | 微软 SQL Server 容器许可（MSSQL_PID=Express 环境变量即接受 EULA） | 2026-12-13 | owner（授权「微软授权没风险的话也授权」，经风险评估确认无风险） | 见下文风险评估 | 007 任务 5.7 SQL Server 侧验证的许可前提 |
| 8 | 主分支推送：012 JS 生态切片实现（wasm/napi 绑定、演练场、契约 .d.ts 生成器、CI js-bindings 三作业），触发公开运行器 CI | 2026-12-15 | owner（2026-12-13「公开仓库」授权沿用；2026-12-15 会话中 owner 确认授权已齐） | 已推送，结果见 CI 运行记录 | 新增 js-bindings 工作流；包发布（npm 上架）仍按 011 第 9 步在 CI 产物齐备后单独执行 |
| 9 | 主分支推送：js-bindings CI 修复（共五个提交：依赖前置 01a96ea、out-dir 基准 f3c65b7、wasm-pack test 参数 b9eb5f9、napi 矩阵与产物命名 68e87ef、node 24 显式路径 2be4442） | 2026-12-15 | owner（2026-12-13「公开仓库」授权沿用） | 已推送，结果见 CI 运行记录 | 修复均为 CI 环境差异（npx 离库解析、wasm-pack out-dir 相对 crate 解析、playwright 不支持 ubuntu 26.04、test 子命令不收 --out-dir），不涉及包发布 |
| 10 | GitHub Release 产物上传（liannu v2.0.0） | 2026-12-15 | owner（2026-12-15 解除「不授权包发布类」限制） | 已完成 | 进度登记 ceb252a |
| 11 | PyPI 上架（liannu 2.0.0） | 2026-12-15 | owner（同上） | 已完成 | 进度登记 ceb252a |
| 12 | crates.io 上架（liannu 及五个子 crate，2.0.0） | 2026-12-15 | owner（同上） | 已完成 | 进度登记 c99d7e5 |
| 13 | npm 上架（@qiuyefei/liannu 及五平台子包、@qiuyefei/liannu-wasm，2.0.0） | 2026-12-15 | owner（2026-12-15 会话明确授权并核验令牌；scope 名 `qiuyefei` 由 owner 定并创建同名组织） | **已完成公开**：owner 在 npmjs.com Staged Packages 批准后，registry 七包均 200、dist-tags.latest=2.0.0；临时目录真实 `npm install @qiuyefei/liannu` 消费者路径验证通过（平台包自动选择 + loader 解析 + 出报告） | 011 第 9 步；staged publishing 两段式（ADR-0077）；bypass-2fa 令牌按 2026-07 官方弃用公告不再申请 |
| 14 | Maven Central、Go 模块 | — | — | 代理拍板「随 JVM/Go 绑定不做而关闭」（2026-12-15）；如重启绑定须重新逐个授权 | 载体不存在，留痕备查 |
| 15 | Homebrew、容器镜像、持续模糊服务、公开对抗基准、VS Code 市场、Open VSX | — | — | 代理拍板「不做」（2026-12-15，翻转条件见拍板记录）；原「不发布」限制延续为无执行计划 | 执行其中任何一项仍须 owner 逐个授权 |
| 16 | MCP 注册表 | — | — | 随 007 MCP 骨架实现后再拍 | rmcp 3.14.0 已上架 crates.io（2026-12-14），骨架的 crate 可得性阻塞解除、转待办 |
| 17 | 演练场对外上线（GitHub Pages，部署 playground 构建产物） | 2026-12-15 | owner（2026-12-15 会话明确授权「演练场/文档站的对外上线授权」） | **已完成**：https://qiyangfan.github.io/liannu/ （HTTPS 强制；页面 title、内嵌 CSP meta、JS 资产均实curl 验证） | 011 第 7 步；独立文档站按拍板不做 |

## 微软许可风险评估（2026-12-13）

- **对象**：`mcr.microsoft.com/mssql/server` 容器镜像（SQL Server Express 免费版，
  以 `MSSQL_PID=Express` 环境变量表示接受 EULA）与 `Microsoft.SqlServer.TransactSql.ScriptDom`
  解析库（NuGet 官方分发，用于 002 的 SQL Server 裁判）。
- **用途**：本机容器内对语料做解析/目录级验证（只读元数据），不对外提供服务、不承载生产数据。
- **风险结论**：低风险（条件成立，owner 已授权）。Express 版免费许可覆盖开发与测试用途；解析库为微软官方 SQL 工具组件；
  数据不出本机；不发布任何微软代码（仅本地运行）。
- **owner 决定**：授权（条件「没风险」成立）。

## 公开测试仓库执行记录（007 任务 4.1）

- 仓库：`qiyangfan/liannu-ci-test`（公开）
- 内容：GitHub Action 组合动作（安装 liannu 二进制 → 对样例 SQL 执行 `liannu check` → 上传结果工件）
  与调用它的测试工作流
- 验证：工作流在公开运行器上执行且全绿；执行记录见该仓库 Actions 页

## 执行记录补充（2026-12-13）

- 主仓推送：`b3d2780..b161ac8 main -> main`，46 个提交上公开运行器；
  主仓 ci 工作流（公开运行器）**全绿**（run 49098360932, conclusion=success）——
  公开前检查单第七项「持续集成在公开的运行器上全绿」达成。
- 测试仓库：`qiyangfan/liannu-ci-test` 组合动作工作流**全绿**
  （run 49098415029, 1m50s；组合动作 = 安装 liannu 二进制 + 判定样例 SQL）。
  注：公开运行器提示 Node.js 20 deprecation（actions/checkout@v4），随 Dependabot 的
  checkout v4→v7 升级 PR 一并解决（该 PR 已开，CI 已绿）。
- Dependabot 开了 4 个 PR：checkout v4→v7（CI 绿）、rust-toolchain 1.96→1.120
  （CI **红**，因 min-rust 岗位钉 1.96——按 ADR 该 PR 不合并）。是否合并由 owner 决定。
- SQL Server Express 容器镜像（约 1.5 GB）拉取耗时较长，本轮未完成拉取；
  EULA 接受已按风险评估授权记录，实际容器验证随 007 任务 5.7 的 liannu-verify
  实现（持续项）执行时后台拉取，不再阻塞授权流程。
- owner 决定（2026-12-13）：升级最低支持版本（ADR-0071）。核实发现 Dependabot 提的
  1.120 并非真实发行版（上两行该 PR 的 CI 红因即此）；MSRV 升至真实最新稳定版 1.98.1，
  以 5 个 crate 的 rust-version、rust-toolchain.toml channel 与 CI min-rust 三处同步落地。
| #18 | 工具链与裁判拉取（owner 授权 2026-12-15） | 2026-12-15 | owner（会话授权） | 完成，全量就绪 | cargo-fuzz 0.13.2 / cargo-mutants 27.1.0 / Kani 0.68.0（含 CBMC 6.11.0 setup）本机安装；duckdb 2.0.1 / chdb 4.5.1（内嵌 ClickHouse）/ sqlglot 30.40.0 装入 .venv；mysql:8.4 经 AWS 公共 ECR 镜像拉取并本地打标（registry-1.docker.io 证书链异常，绕行）；mcr.microsoft.com/mssql/server:2022-latest 直接拉取；沙箱内凭据助手不可达与 DNS 投毒均按既有绕行处理 |
| #19 | 推送 014 mapper 面实现提交（main 常规提交流，owner 已授权本车道立项→实现） | 2026-12-15 | owner（会话授权） | 已推送，CI 全绿 | feat: mapper 面——MyBatis mapper XML 静态抽取与骨架判定（014），commit 742652b；main 常规提交流（单 init 约定已随 2.0.0 解除） |
| #20 | 推送 015 语言服务器实现提交（main 常规提交流，owner 已授权 LSP 车道立项→实现） | 2026-12-15 | owner（会话授权） | 已推送，CI 全绿 | feat: 语言服务器 liannu-lsp 与最小 VS Code 宿主（015），commit ab949bd；同上 |
| #21 | mcp-publisher 安装与 server.json 在线校验（owner 已授权注册表上架） | 2026-12-15 | owner（会话授权） | 完成；publish 待 crates.io 2.1.0 与 GitHub 设备流认证（owner 凭据） | brew install mcp-publisher 1.8.31；`mcp-publisher validate server.json` ✅（against registry.modelcontextprotocol.io）；publish 待 owner 凭据（crates.io 一次性令牌 + GitHub 设备流） |
| #22 | 推送 016 MCP 骨架提交（main 常规提交流，owner 已授权 MCP 车道立项→实现→上架） | 2026-12-15 | owner（会话授权） | 已推送，CI 全绿 | feat: MCP 服务——liannu mcp 子命令（016），commit 970ec15；同 #19 |
| #23 | 推送 2.1.0 发布准备提交（main 常规提交流；owner 已授权注册表上架=版本发布授权） | 2026-12-15 | owner（会话授权） | 已推送，CI 全绿 | chore: 版本 2.1.0 与语料重生成；min-rust 改全 workspace 口径（修 -p 锁裁剪），commit 006cad2；同 #19 |
| #24 | crates.io 发布 2.1.0（owner 提供 CARGO_REGISTRY_TOKEN 环境变量，本会话执行） | liannu → liannu-mapper（新）→ liannu-lsp（新）→ liannu-cli → liannu-python → liannu-c → liannu-server，逐依赖序发布并逐 crate 轮询 sparse index 确认传播；liannu-cli 包体含 README.md（可见 mcp-name 令牌，tarball 实测） | 2026-12-16 | owner（令牌 + 上架授权 2026-12-15 延续） | 七 crate 全部 Published v2.1.0 |
| #25 | MCP 官方注册表上架（owner GitHub 设备流登录） | `mcp-publisher publish server.json`（identifier liannu-cli、packageArguments mcp、version 2.1.0；首次尝试因注册表令牌短时效过期，重登后发布；注册表 API 实测条目 name/version/packages 三项就位） | 2026-12-16 | owner（设备流凭据） | ✓ Successfully published；io.github.qiyangfan/liannu@2.1.0 上架，所有权校验过（crates.io README 可见 mcp-name 令牌） |
| #26 | 推送保障批次收官提交（main 常规提交流，owner 指令「归档能归档的，重写 handoff，提交，push」） | 2026-12-17 | owner（会话授权） | 已提交 4701653；amend 后实际推送 345da0b，CI 四工作流全绿（pages 首败为重名工件，删工件重跑转绿） | 搁置项重启轮+017+018+保障批次（KP-05/CTE 修复、 proofs 收敛、变异基线）+022 归档+018 归档（explain 退役）+HANDOFF 重写；变更 2026-12-17-022-formal-verification-rescope 同批入库 |
| #27 | 推送清单执行批提交（main 常规提交流，owner 指令「先归档，重写 handoff，提交，push」） | 2026-12-17 | owner（会话授权） | 已推送 0bd80ea（1ad22bb fast-forward） | 021 autofix、019 JVM/Go 绑定与 019 工作负载分析（十入口逐字节）、020 路线图、折叠批 ASCII 统一（29 处）、评审修复三缺陷（COUNT 空白形态漏修/CI --locked/ADR 索引 17 断链）、021/020 skip-specs 归档、019×2 归档并合成主规格（specs 75 项 validate 过）、023 立项（标识符匹配语义，未实施）、HANDOFF 重写 |
| #28 | 推送收官批提交（main 常规提交流，owner 指令「归档，重写 handoff，提交，推送」） | 2026-12-18 | owner（会话授权） | 已推送 76c0917（3aa28c6 fast-forward） | 023 标识符匹配语义实现并归档（共享匹配函数/canonical 目录语义/语料 43 案/ADR-0088，三 delta 合成主规格，specs strict 75 项过）、025 mapper 文件状态记账实现并归档（skip_specs 零 delta）、列级权限两轮落地（判定码 12→15、guard_with_catalog/release_with_catalog 双通道、column_rules、脱敏形态 13 方言、joins 指标修复、场景测试全绿）、024 前七项（3.3 RSS 阻塞留专项）、HANDOFF 重写 |
| #29 | 推送 jvm-go-bindings 工作流首绿修复（main 常规提交流，#28 收官轮 CI 跟进——该工作流上线以来 4/4 cancelled 从未绿过） | 2026-12-18 | owner（会话授权，#28 同指令延续） | 已推送 90ca865（40e3f9e fast-forward），五工作流全绿：jvm-go-bindings/ci/js-bindings/supply-chain/pages | 三叠加根因修复：Go 作业补 `LD_LIBRARY_PATH=../target/release`（cgo 只带 -L，linux 运行时找不到 libliannu_c.so）；JVM 作业加 maven 缓存 + 429 失败重试一次；macos-14 换 macos-15（8/8 零步骤取消，runner 从未下发）；矩阵缩进规整为严格合法 YAML。教训：run 级 cancelled 优先级盖过 failure，查批须下钻 job 级 |
| #30 | 推送隔离件处置提交（main 常规提交流，owner 指令「第一个问题你来决定删还是留」授权代理拍板） | 2026-12-18 | owner（会话授权） | 已推送 1012152（7ffbb29 fast-forward） | 拍板=删：proposals-incoming 两隔离件整目录删除（隔离件 1 与 D3 裁决冲突且丢场景、隔离件 2「未实施」叙事与已归档现实相反，均被 023 在档实现覆盖否定；未跟踪不入 git 历史）；GoF 评审文档与 openspec/reviews/ 终版逐字节相同故保留入库；HANDOFF 待裁决清单同步（隔离件条目移除） |
| #31 | 推送 024-3.3 RSS 收口批 + dependabot 覆盖补全（main 常规提交流，owner 指令「针对这个事情进行充分调研」与「dependabot 开着、遗留 pr 关掉、升级优先不加 ignore、排查遗留 ignore」） | 2026-12-18 | owner（会话授权） | 已推送 0199118 + e4fe06f（0ca65f3 fast-forward） | RSS 回归根因勘误：0bd80ea/021 autofix 的 advisory 全文 tokenize 对解析门拒绝文档也分词（非 024；三树探针 345da0b 干净 / 3aa28c6 起回归 + heap/vmmap 判定零泄漏，涨幅=malloc Large 区碎片驻留，MADV_FREE 数秒后被内核回收）；修复=门拒绝文档跳过草稿扫描（内容扫描照常），bench 复测 RSS 1.43 PASS、延迟提速 4-6×，冻结语料逐字节不变；024 真勾归档、active 清零；dependabot 核验：配置在档、零 ignore、零开放 PR，补 npm×4/maven/go 生态、pip 死路径修正到仓根 |
| #32 | 推送裁决轮与增量评审闭环批（main 常规提交流，owner 指令「审查完毕后归档，重写 handoff，提交，push」——接替 2026-12-19「不提交，不发布」） | 2026-12-21 | owner（会话授权） | 已推送 cc2532a（4067fb0 rebase fast-forward，behind 3=dependabot #5 等合并） | 变异战役收官（3363 变体 98.6%+fuzz 五目标零崩溃）；owner 委托裁决六项+休眠承诺全部定案落地：行为发现 1-5 修复（window_functions 计数/write_targets 多目标/DDL 映射/门禁空白槽位/译文臂五处）、RI_FKey_* 与 content 重叠与 semver-checks 三细节维持不修；格式化器注释保真三重盲区修复（行为发现 6）+增量评审对抗加固（无空白紧跟/版本门控被吞/回溯劫持/多字节 panic 四缺陷实证闭环+第五缺陷 rfind→find+冗余防线删除）；COPY INTO 写目标两臂；formatter spec 删「改动区间」「模板占位符」两条零实现 SHALL+formatter-cli 悬空删除+LineSuffix 死变体删除；幸存登记勘误 3 假账+删码暴露 4 漏抓补钉（坑册 #102/#103）；认证终账 mod.rs 114 变体 94.8%（5 B 类登记）/doc.rs 100%/profile.rs 0 漏抓；026-029 归档入库、030（并行实例）随批入库；llvm-cov 87.45%、fuzz format_preserves 268,273 次零崩溃、openspec 76 strict、全仓 65 测试目标绿；HANDOFF 重写为增量评审轮快照 |
| #33 | 3.0.0 版本发布（owner 指令「好的，发布 3.0.0 吧」） | 2026-12-22 | owner（会话授权） | crates.io 七 crate 3.0.0 全部上架 ✓ / PyPI wheel+sdist ✓ / GitHub Release v3.0.0 四资产 ✓ / MCP 注册表 io.github.qiyangfan/liannu@3.0.0 ✓ / npm 七包 staged publishing：6 包经 owner 网页批准已上架，darwin-arm64 staged 待批准 | 发布准备提交 36ea775（CHANGELOG 定稿发布）+ tag v3.0.0（「连弩 3.0.0 正式发布」）；crates.io 按 #24 依赖序逐 crate 发布并逐个 API 验证（liannu-cli tarball 实测 README 内 mcp-name 令牌在档）；PyPI uv build+uv publish（CDN 轮询验证 wheel liannu-3.0.0-cp39-abi3-macosx_11_0_arm64.whl + sdist）；GitHub Release notes 沿用 2.0.0 风格（亮点六条：列级权限与执行限额/标识符匹配方言化/JVM-Go 绑定/格式化器注释保真/写集合画像补收/质量证据）+ SHA256SUMS；MCP 注册表经 owner GitHub 设备流授权后 publish；npm 按 ADR-0077 两段式（`npm stage publish` 免 OTP 入暂存→owner Staged Packages 页批准；过程记录：直接 npm publish 撞 EOTP 改正走 stage；macos-latest napi 作业两次零步骤取消（runner 分配失败），darwin-arm64 .node 改本机构建（napi build --platform --release，同 commit 36ea775 源码）+ 全量 replay 62/62 冒烟后 stage 待批准——教训归档坑册 104） |
| #34 | 3.0.1 补丁发布（owner 指令「归档，重写 handoff，提交，push，以及发布」） | 2026-12-22 | owner（会话授权） | crates.io 七 crate 3.0.1 ✓ / PyPI wheel+sdist ✓（wheel 内门面修复实核）/ GitHub Release v3.0.1 四资产 ✓ / MCP 注册表待 owner 设备流重登后发布（令牌短时效再过期） / npm 按权限外理由跳过并记档 | 缺陷=3.0.0 Python 门面 `Engine.guard` 成功路径误抛 `BlockedError`（018 迁移后计划序列化无 `status`，门面仍判 `status=="execute"`；孔明接入实测暴露，api 侧 `_validate_guard_result` 同病+Fake 注入门禁缺口由孔明自查定性）。修复提交 9836200（判据改 verdict 三态 + `python/tests/test_guard.py` 真引擎四用例）；发布准备 b9c62ce（workspace/pyproject/server.json 版本 3.0.1 + Cargo.lock + 语料重生成 2042 行纯 engine_version 差异甄别过）+ 7231bcf（pyproject wheel 版本源补齐，v3.0.1 tag 平移到正确提交并如实记录）。评审轮教训归档坑册 #105：`python/liannu/_liannu.abi3.so` 陈旧产物让门面测试静默测旧行为（12-17 .so 早于 018/advisory 定稿，两红假象；uv build 重拷后 2158 全绿）。npm 跳过理由=缺陷仅存 Python 门面、npm 绑定无 guard 路径改动，2.1.0 先例允许发布面漂移 |
| #35 | 3.0.2 补丁发布（孔明 push 前 CI 依赖问询，owner 授权「全量补丁发布 3.0.2」） | 2026-12-23 | owner（会话授权） | crates.io 七 crate ✓（逐依赖序发布 + sparse index 传播确认；首轮轮询误用 crates.io API 被限流误杀已发布成功的 crate，换 index.crates.io 后逐 crate 即传）/ PyPI wheel+sdist ✓（孔明双面 uv.lock 解析 3.0.2 实装，引擎三方法 hasattr 实核）/ tag v3.0.2 + GitHub Release ✓（wheel+sdist+SHA256SUMS 三资产；首次资产上传 408 超时，重建重传成功）/ MCP 注册表待 owner 设备流（3.0.1 轮遗留，两轮一并补）/ npm 跳过（改动仅 Python 门面与列脱敏 Rust 修复，npm 绑定无对应路径，#34 先例） | 内容=PyO3 暴露三入口（guard_with_catalog/release_with_catalog/advisory，catalog 归一与 detach 镜像 interpret 模式）+ 修复限定列引用（`t.col` 形态）选择列表脱敏漏改（投影改写此前只命中裸列，限定列不替换脱敏表达式；现按最后一段标识符命中，输出列名恒保持原列名）。源码 216f152+39df6f6、发布准备 0d3662b（workspace/pyproject/server.json 版本 3.0.2 + 语料重生成 2042 行纯 engine_version 差异甄别过 + CHANGELOG 定稿）；python 套件 2163 全绿（.so 按 #105 先重拷新建产物） |
| #36 | MCP 注册表补登 3.0.2 并核销双轮挂账（owner 指令「MCP 注册表补登，请操作」） | 2026-12-23 | owner（会话授权 + GitHub 设备流） | 注册表实测 io.github.qiyangfan/liannu 四版本在册：2.1.0 / 3.0.0 / 3.0.1 / 3.0.2——3.0.1 原已发布成功（#34 行只记了待发），3.0.2 本轮 `mcp-publisher publish server.json` 发布成功并经 /v0/servers?search= 实测确认；3.0.1 重发被注册表拒（duplicate version，符合预期即不重复登） | 坑一：mcp-publisher 1.8.41 登录必须带 method（`mcp-publisher login github`，裸 `login` 报 authentication method required）；坑二：注册表令牌短时效，login 后须立即 publish；本次设备流授权至发布完成一次通过 |
| #37 | 推送 4.0.0 全量实施批（main 常规提交流，owner 指令「归档，重写handoff，提交，push」） | 2026-12-24 | owner（会话授权） | 已推送 559e1e7（a5526ea fast-forward，工作树全量单提交） | 内容=自 3.0.2 起累积的全部实施线一次入库：多模型证据外壳与四模型（031–037）、formatter CTE 排版与换行 Auto（038/039）、HTTP 旧四路由（040）、semver-checks 门禁修正（041）、Memcached 全链（042–045：外壳扩变体/核心与契约/CLI+MCP 18 工具+HTTP/OpenAPI/Python-Node-WASM 绑定）、Python 分析面补齐（046：analyze/lineage/catalog/format 四方法）；另含 4.0.0 版本对齐、API 兼容终态（单一 Cli/Command、legacy facade 删除）、HTTP 契约文档单一来源化（schema 从解析类型派生）、429 并发限速（RATE_LIMITED，health 豁免）、CLI/Python stdin 有界读取、重复键 fail-closed 统一、三轮评审修复与五模型 too-large 守卫。OpenSpec 031–046 十六 change 全部归档（活跃清零；031/035 delta 与主规格全同走 --skip-specs）；验收：fmt/clippy/test 71 target/llvm-cov 87.07%/machete/deny/wasm32、Python 2177、Node 69、WASM 63+3、server 25、openspec 主规格 81 项 strict 全过；4.0.0 尚未发布（发布等 owner 指令）。CI 首红两根因修复 87801d5：js-bindings=TS2456 递归类型别名 Record<string,T> 自引用为立即求值位（gen_ts_types 改内联索引签名 + 语义钉子同步；本地 ts_types_sync 只钉文本一致不跑 tsc，TS2456 仅 CI 严格类型门才红），jvm-go=macos runner 零步骤 cancelled（#29 同款抖动，同矩阵新提交全绿实证非代码问题）；87801d5 五工作流全绿 |
| #38 | 推送收敛批提交（main 常规提交流，owner 指令「归档，重写 handoff，提交，push」） | 2026-12-25 | owner（会话授权） | 已推送（本轮收官提交） | 收敛批 +478/−509：envelope 校验收敛（validate_declaration/size_overflow 五模型复用）、redis 歧义键拒绝补对抗测试、CLI 五入口信封管线骨架 run_envelope_pipeline、server resolve(dialect) 五处两步合一（错误文案统一带方言名，测试只钉状态码与错误码故兼容）、engine.rs guard_dispatch（CLI/server 双调用点）、perf.rs complete_table_gate 五处目录门槛收敛、liannu-c policy_op_skeleton 四入口骨架；**复审实锤并修正**：IMPLEMENTED_RULES 白名单虚标 SEM 10 条无判定代码规则（004/006-012/014/015），改 53 条真实清单（SEM 5 条），测试期望与 docs/rules.md（63→53 条口径）同步；验收：fmt/clippy 零警告/liannu 39 target 全绿（668 单测）/五模型回放+perf_corpus+redis/mcp 门禁全过、语料零漂移、openspec strict 81 项过 |
| #39 | CI 三连红修复与收官推送（main 常规提交流，owner 指令「归档，重写 handoff，提交，push」及后续「换一个」「改用Corretto吧，听我的」） | 2026-12-25 | owner（会话授权） | 061f107 上五工作流全绿（ci/pages/supply-chain/js-bindings/jvm-go-bindings） | 80cfd77 收敛批推送后 CI 三连红，逐一定性：①js-bindings macos-15-intel 上传工件 CreateArtifact 五连超时（纯基础设施，重跑即绿）；②jvm-go=Adoptium API（temurin 版本解析入口）安全事件下线，Set up JDK 拿到对方 offline 页（f3aa8be 换 zulu 后 ubuntu 22/25 全绿=zulu 实证可用，但 macos 作业零步骤 cancelled 为 #29/#37 同款机器抖动）；③061f107 按 owner 指令换 corretto 后 jvm-go 四作业一次全绿，js-bindings macos 抖动重跑即绿。教训：macos 零步骤 cancelled 与工件上传超时先重跑再查代码；temurin 版本解析单点在 Adoptium API，corretto/zulu 均不依赖 |
| #40 | JDK 口径收敛：CI 去 22、文档定 17/21 不支持（main 常规提交流，owner 指令「22 不要了，又不是 lts」「可以支持 17,21，但绝不是 22」） | 2026-12-25 | owner（会话授权） | 1bc0b07 上五工作流全绿（各重跑 ≤3 轮，仍是 macos 零步骤 cancelled 老病） | CI 矩阵 java: [22,25]→[25]（6d61825）；ADR-0084/capabilities.md/HANDOFF 定口径：需 JDK 22+（FFM 平台硬下限 JEP 454 落在 22，改不掉）、官方支持只认 LTS 25、22 能跑不承诺、17/21 明确不支持（17 孵化器 API 不同源要第二套 JNI，21 需 --enable-preview 且 API 漂移，库不带预览分发；jar 未发布无历史消费者锁死）；maven.compiler.release 仍 22 保低版本可跑。FFM 证据：java/src/main/java/io/github/qiyangfan/liannu/Native.java 用 java.lang.foreign 正式 API |
| #41 | 推送全量评审修复批提交（main 常规提交流，owner 指令「归档，重写handoff，提交，push」及「depend bot能升级就升级，警惕大版本变更，尤其是不稳定的大版本（x.0.0）」） | 2026-12-26 | owner（会话授权） | 已推送 e90b9c8 + 9 个 Dependabot PR squash 合入（origin/main 至 4717c9d）；main 五工作流在 4717c9d 上验证中 | 评审修复批 48 文件 +1712/−975 入库（八项缺陷/风险修复 + advisory 白名单改结构事实 + 16 方言包两布尔事实 + redis 生成登记表 + workflow 注释勘误）；评审报告 openspec/reviews/2026-12-26-full-review-remediation.md 同批入库；HANDOFF 重写为评审修复轮快照；Dependabot 执行：合 #17/#7/#4/#9/#16/#15/#13/#11/#21（#11 JUnit 6.1.3 大版本——jvm-go 作业 PR 分支全绿实证 mvn test 过，coverage 红=profraw 损坏抖动重跑转绿；#21 rmcp 3.16+tokio 1.55 仅 lock，本地 cargo check 过，js-gates Bun wasm 回放红按抖动重跑）；受阻 #14/#12（令牌缺 workflow scope，改工作流的 PR 拒合，owner 补 scope 或网页合）；暂缓 #19/#18（TypeScript 5→7.1.2 跨两大版本+Go 重写引擎，命中 owner 不稳定大版本警戒线） |
| #42 | 推送全量评审修复二期与计划阈值共享入参提交（main 常规提交流，owner 指令「归档，重写 handoff，提交，push，盯 ci」） | 2026-12-28 | owner（会话授权；另单独授权 Go/Java 128 位公开类型与 GitHub Actions 工作流修改） | 已推送 892f729（本轮收官提交，rebase 至 ce94e8a 后 fast-forward），五工作流全绿（ci 含新 assurance：Kani/Miri/5 fuzz/mutation-diff 通过；js-bindings macos-latest 零步骤 cancelled 重跑转绿） | 96 文件 +2363/−404 一个提交：评审报告归档 openspec/reviews/2026-12-28-full-review-remediation.md；子查询独立作用域+歧义列拒绝、工作负载 i128 溢出至少 BLOCKED、Node/WASM 对象接口大整数拒绝、Go/Java 并发关闭互斥与 128 位 BigInteger、分享链接 2 MiB 解压上限、CLI root 配置边界、LSP 补全/shutdown 退出码/配置继承、mapper 完整性与线性扫描、C 空输出指针、Node types 入口、OpenAPI workload schema、contracts_sync 全覆盖、bench 回归缺基准非零退出；`PlanInput.plan003_ratio_min` 贯通所有入口并删除 expected-default 跳过逻辑，四条阈值语料全入口回放；CI 补发布复用绑定门禁、固定 SHA、新增 assurance 工作流（fuzz/Miri/Kani/变异评分）与脚本；文档/CHANGELOG/HANDOFF 重写 |
| #43 | 推送类型化模型入口修复与审查文档（`wt/model-analysis-request-typed`） | 2026-12-28 | owner（明确要求 push 并确认目标分支） | 本轮代码与文档已推送；核心 CI run `52287993571` 全绿 | 远端同名分支已创建；js-bindings/jvm-go-bindings/supply-chain 未由分支 push 触发 | |
| #44 | GitHub Release 4.0.0 | 2026-12-30 | owner（m00015：本轮已说明的标准发布渠道） | **已发布**：v4.0.0；6 个 wheel、sdist、SHA256SUMS 共 8 项资产 | https://github.com/qiyangfan/liannu/releases/tag/v4.0.0；tag 工作流的五种 Java native 库另作 Maven 发布输入 |
| #45 | crates.io 发布 4.0.0 | 2026-12-30 | owner（m00015：本轮已说明的标准发布渠道） | **已发布**：七 crate 全部成功，逐项确认传播 | `liannu`、`liannu-mapper`、`liannu-lsp`、`liannu-cli`、`liannu-python`、`liannu-c`、`liannu-server`，按依赖顺序发布 |
| #46 | PyPI 发布 4.0.0 | 2026-12-30 | owner（m00015：本轮已说明的标准发布渠道；现成 `UV_PUBLISH_TOKEN`） | **已发布**：7 个文件齐全（6 个 wheel + sdist），PyPI JSON API 返回全部 7 项 | GitHub Actions 的 OIDC 因 Trusted Publisher 不匹配失败；随后用已配置的 `UV_PUBLISH_TOKEN` 上传已核对的工件 |
| #47 | npm 七包 staged publishing 4.0.0 | 2026-12-30 | owner（m00015：本轮已说明的标准发布渠道） | **待 owner 批准**：七包均已 staged | 按 ADR-0077 使用 `npm stage publish`；不申请 bypass-2fa 令牌 |
| #48 | MCP 官方注册表发布 4.0.0 | 2026-12-30 | owner（m00015：本轮已说明的标准发布渠道） | **已发布**：`io.github.qiyangfan/liannu@4.0.0` | GitHub 设备流登录后执行 `mcp-publisher publish server.json`，注册器返回成功 |
| #49 | Maven Central 发布 Java 4.0.0 | 2026-12-30 | owner（m00109：明确要求 Java 发布） | **已上传并验证**：deployment `019fc3e6-0396-4dcb-8119-d7fb9c7ec66b`；尚待 owner 在 Central Portal 最终发布 | 六模块 BUILD SUCCESS，Temurin 25.0.4；五种平台包及签名已上传，`autoPublish=false` |
| #50 | Go module 发布 4.0.0 | 2026-12-30 | owner（m00109：明确要求 Go 发布） | **tag 已推送**：`go/v4.0.0` 指向 `v4.0.0` 的源码提交 | module path 为 `github.com/qiyangfan/liannu/go/v4` |
| #51 | 推送 4.0.0 发布准备提交 `3c798a4` 到 main | 2026-12-30 | owner（明确确认推送该提交） | 已推送至 `origin/main`；五工作流全绿，jvm-go macOS 作业重跑后通过 | 提交包含 Java/Go 发布准备；此行记录的是代码推送，不代表任何包已发布 |
| #52 | 推送 PyPI 发布工件筛选修复 `933d305` 到 main | 2026-12-30 | owner（4.0.0 发布流程内的已授权修复） | 已推送；发布工作流的门禁、工件生成和 7 文件版本核对通过；OIDC 不匹配后已用现成 token 完成 PyPI 上传 | 修复手工发布时只下载 `sdist` 与 `wheel-*`，避免把五个 Node native 工件计入 PyPI 文件数 |
