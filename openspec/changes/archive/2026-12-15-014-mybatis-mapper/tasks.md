# Tasks

## 1 契约与码表

- [x] 1.1 核心库新增 mapper 契约模块：`MapperReport`/`MapperFileReport`/`MapperStatement`/`MapperFinding`/`MapperCode`/参数上下文枚举（serde + schemars 派生，声明序字段，英文文案渲染按 code+params，映射用 BTreeMap，不带时间与路径）
- [x] 1.2 `gen_contracts` 扩面生成 `contracts/mapper.schema.json`；`contracts_sync` 守卫自动覆盖；`ts_types_sync` 面确认 mapper 不进 TS 类型（本面不进绑定）

## 2 liannu-mapper crate 骨架

- [x] 2.1 workspace 增 `crates/liannu-mapper` 成员（deps：liannu、roxmltree 0.21.3 默认特性；`#![forbid(unsafe_code)]`；clippy/machete/deny 过）
- [x] 2.2 解析入口：`parse_with_options + allow_dtd: true`，解析失败 → `XML_UNPARSABLE` finding（文件级，不静默跳过）

## 3 抽取与语句模型

- [x] 3.1 语句抽取：select/insert/update/delete 全收集 + selectKey 独立成条（`id+"!selectKey"`，仅 insert/update）；语句身份 `(namespace, id, databaseId)`；namespace 缺失/空 → `NAMESPACE_MISSING`
- [x] 3.2 文本采集：元素 range 剥起止标签后重扫原始字节（CDATA 定界符修正、实体不产生假 token）；XML 注释跳过；空白文本原样保留；空语句 → `EMPTY_STATEMENT`；`lang` 属性 → `LANG_UNSUPPORTED`
- [x] 3.3 片段注册表：`BTreeMap<(namespace, id), Vec<(databaseId, 节点)>>`，解析时同 databaseId 优先、无 databaseId 兜底

## 4 include 展开与属性替换

- [x] 4.1 refid 解析：先经 include 变量表做属性替换，含 `.` 全限定、否则拼当前 namespace；解不出 → `INCLUDE_UNRESOLVED`
- [x] 4.2 递归展开 + 环检测（展开路径 `(namespace, id)` 集合，重复 → `INCLUDE_CYCLE` 并停分支）；缺失片段 → `INCLUDE_UNRESOLVED` 且该语句不做放行依据
- [x] 4.3 属性替换：`<property>` 变量表（同名两次声明 → finding），片段文本与片段内元素属性值逐 `${}` 替换，替换文本位置 = property value 字节段；未命中 `${}` 原样保留并归运行时拼接点

## 5 骨架生成与分类

- [x] 5.1 片表骨架生成器：文本片/合成片（来源元素标注）；`<if>` 恒纳入；`<bind>` 进绑定域不产文本
- [x] 5.2 where/set/trim 精确模拟（首个 override 命中剥除、AND/OR 换行变体、大小写不敏感、set 剥尾逗号、overrides 按 `|` 切分空白敏感、内容空白不输出关键字）
- [x] 5.3 foreach 两轮展开（open/body/sep/body/close，separator 属性文本进骨架；重复 finding 按 `(code, 文件, 字节段)` 去重）
- [x] 5.4 choose 有界变体集（主骨架取首分支 + 每余分支一条变体；互斥不拼接；>1 otherwise → `OTHERWISE_DUPLICATE`）；未知元素 → `UNKNOWN_ELEMENT`
- [x] 5.5 `#{}` 归一化（属性列表与嵌套导航原样接受 → 合成 `?` 片；`#{(}` → `PARAM_EXPR_INVALID`；`#{}` 内嵌 `${}` → 注入点 param_path 类）与 `${}` 分类（text/bind_ref/wrapper 具名 `ew.*`/param_path；include 已消费不标）→ `DOLLAR`(block)

## 6 内核编排与位置映射

- [x] 6.1 每语句每骨架经 `Engine::check`（显式方言）；内核 finding 经片表映射回源 `Position{line,column,offset}`（每文件行首索引 + 二分）；骨架解析失败 verdict=ERROR 原样带入不静默
- [x] 6.2 MapperReport 构建：verdict 派生 block>error>pass、findings 排序键 `(file, statement, span.offset, code)`、statement_count 与 files 汇总；同输入确定性（BTreeMap、无时间无路径、整数数值）

## 7 CLI 子命令

- [x] 7.1 `liannu mapper --dialect <d> [--format json] <path>...`：文件/目录（递归 `*.xml`、路径字典序）、方言必填（缺 → 退出码 2）、stdin 不接入
- [x] 7.2 输出与退出码：JSON 与库接口逐字节一致；人读输出 verdict + 每条 finding 码/位置/message；退出码三态沿用（0 无 block/error、1 有、2 用法或输入错误）

## 8 语料与判定

- [x] 8.1 `corpus/mapper/cases/*.xml` + `expected.jsonl`：覆盖矩阵按 design D8（CDATA/实体、include 全形态、环、缺失、九标签、choose 变体、foreach 两轮、`#{}` 全形态、`ew.*`、bind 两引用、lang、空语句、空 namespace、畸形 XML、DOCTYPE 在场）
- [x] 8.2 回放测试 `tests/mapper_replay.rs`（逐字节一致）；判定记录进 `docs/corpus-review.md` mapper 节（每码一触发例一干净例）

## 9 单元与门禁

- [x] 9.1 规则与测试同文件：骨架模拟、include 展开、分类、位置映射的失败用例先行（含「漏了就放行」对抗位：未解析 include 不得放行、畸形 XML 不得跳过）
- [x] 9.2 全门禁绿：fmt / clippy(-D warnings) / test --locked / machete / llvm-cov（下限只升不降）/ deny / wasm32 check；AGENTS.md 增补 mapper 回放门禁命令

## 10 文档与收尾

- [x] 10.1 ADR-0074 追加 `docs/adr/ADR-0040-integrations.md`（归属与布局、roxmltree 选型、骨架化与 ${} 分类、位置映射、契约归属）
- [x] 10.2 README 能力清单增 mapper 面（对英语境口径核对）；`docs/release-auth-log.md` 留痕推送行
