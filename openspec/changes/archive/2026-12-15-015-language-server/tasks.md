# Tasks

## 1 crate 骨架与依赖

- [x] 1.1 `crates/liannu-lsp`：lib（纯协议核）+ bin（stdio 传输）双 target；deps = liannu、serde_json、gen-lsp-types 0.11（lib 侧）+ lsp-server 0.10（`cfg(not(target_arch = "wasm32"))` 作用域）；依赖图无数据库驱动与网络客户端（架构测试守护）
- [x] 1.2 CI 增纯性机器证明：`cargo check -p liannu-lsp --lib --target wasm32`（gates job）

## 2 协议核：状态与方言

- [x] 2.1 文档状态机：uri→(version, text)，didOpen 全量 / didChange 增量（range+text 逐条应用）/ didClose 清除；应用失败兜底 = 请求重新 didOpen
- [x] 2.2 方言确定顺序（规格原文）：首行 `-- liannu:dialect=` → `.liannu.yaml` 路径规则 → 语言标识对照表（方言数据登记）→ 配置默认；定不了只发「未配置方言」诊断
- [x] 2.3 配置：`.liannu.yaml` 读取与保存后重诊（全量重发已打开文档）；格式化选项、规则启停进管线

## 3 协议核：诊断管线与会话纪律

- [x] 3.1 防抖 200ms → 只算最新版本 → publishDiagnostics 恒带 version、全量替换、清空推空数组（过期禁绝）
- [x] 3.2 $/cancelRequest 接收不中断；每请求恰一条响应（取消路径 RequestCancelled 或正常结果）；未知方法回「方法不支持」；未初始化请求按 lsp-server 门禁拒绝
- [x] 3.3 panic 容忍：catch_unwind → 「内部错误」诊断 + 继续（测试构建内设触发开关）

## 4 七项能力

- [x] 4.1 诊断发布：severity 三级映射、data 含规则编号与语句指纹、来源 `liannu`、规则文档链接
- [x] 4.2 快速修正：安全类 → TextEdit 快速修正；不安全类 → 需确认命令（不改文档）
- [x] 4.3 格式化：全文与范围（005 排版器 + 配置选项）；拿不准语句零编辑、其余照常
- [x] 4.4 悬停：函数（类别/是否被当前策略禁止）与规则码说明
- [x] 4.5 大纲：语句为符号、CTE 子符号
- [x] 4.6 语义高亮：token 分类以方言包为单一来源（关键字/标识符/字符串/注释/数字/函数）；full 模式不声明 delta；多行 token 支持
- [x] 4.7 内嵌提示：每语句复杂度评分与档位；不声明 resolve、一次给全
- [x] 4.8 位置边界：字节↔行号↔UTF-16 列换算（行首索引 + UTF-16 前缀表惰性缓存；非 ASCII 双向单测）

## 5 stdio 传输（bin）

- [x] 5.1 Connection::stdio + 自写主循环：initialize 门禁、消息分发进协议核、输出回写；bin 内零判定逻辑
- [x] 5.2 生命周期：shutdown/exit 显式 drop Connection 并 join IO 线程（不留僵尸）；stdio 断裂显式退出不裸 panic；启动期零阻塞工作

## 6 回放语料与退出条件度量

- [x] 6.1 协议回放语料：消息序列 fixtures（打开/修改/格式化/悬停/取消/乱序/未知方法/未初始化/关闭），lib 回放与桌面二进制输出逐字节一致（测试 + 独立回放入口）
- [x] 6.2 退出条件度量脚本：100KB 文档 200ms 延迟、50ms×200 内存 ≤2× 基线（RSS 对拍）、过期禁绝断言、乱序容忍断言——命令与数字入 `docs/benchmarks.md` 新节

## 7 最小 VS Code 宿主

- [x] 7.1 `editors/vscode/` 工程：vscode-languageclient 12、manifest（contributes.languages sql + liannu-lsp 配置）、server.path 覆盖、configurationSection 热转发、initializationOptions 启动参数
- [x] 7.2 扩展零判定逻辑（扫描测试）；本地打包 `vsce package` + `code --install-extension` 文档化；不进市场
- [ ] 7.3 真实编辑器验收：四退出条件在 VS Code 内逐条人工过一遍并记录（**待验收**：需要 owner 在 VS Code 里安装 vsix 后人工过；机器可验证的 ①② 由 bench_session、③④ 由对抗测试先行覆盖）

## 8 门禁与收尾

- [x] 8.1 全门禁绿：fmt / clippy(-D warnings) / test --locked / machete / llvm-cov（下限只升不降）/ deny / wasm32 check（kernel + liannu-lsp lib）；AGENTS.md 增补回放与 wasm32 门禁命令
- [x] 8.2 ADR-0075 追加 `docs/adr/ADR-0051-dev-tools.md`（重新裁决：推翻 009 对 lsp-server 的否决并按 2026 现状取证采纳为传输层；传输/协议核分层、gen-lsp-types 0.11、线程模型、诊断版本化、宿主分发）
- [x] 8.3 README 能力清单增 LSP 与宿主；`docs/release-auth-log.md` 留痕推送行
