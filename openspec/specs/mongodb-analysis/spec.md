# MongoDB Analysis Specification

## Purpose

MongoDB 数据访问请求的静态分析契约：输入 Extended JSON v2 编码的 wire 命令文档，输出经共享证据外壳承载的结构风险报告。目标版本冻结 MongoDB 9.0；规则证据源见本变更 research.md。

## Requirements

### Requirement: 输入为 Extended JSON v2 命令文档

输入 SHALL 为单个 wire 命令文档（canonical 或 relaxed 模式的 Extended JSON v2），支持 find、aggregate、count、distinct、update、delete、mapReduce（mapReduce 是官方点名的服务端 JS 承载面，按受支持命令进入分析）；BSON 正则值 SHALL 按 `$regularExpression` 值类型接受，`$regex` SHALL 按查询运算符键接受。根级 `$db` wire 元数据可省略，提供时 SHALL 为非空数据库名字符串；嵌套位置不得把 `$db` 当 wire 元数据。未知的 `$` 类型标签 SHALL 拒绝。

#### Scenario: canonical 类型面接受

- **GIVEN** 输入 find 文档含 `{"$date":{"$numberLong":"1766100000000"}}`、`{"$numberLong":"42"}`、`{"$oid":"64b1f0c0a1b2c3d4e5f60708"}` 与 `{"$regularExpression":{"pattern":"^A","options":"i"}}`
- **WHEN** 分析
- **THEN** 输入被接受，类型标签按官方语义承载

#### Scenario: 根级数据库元数据接受

- **GIVEN** 输入含 `{"find":"users","filter":{},"limit":1,"$db":"app"}`
- **WHEN** 分析
- **THEN** 根级 `$db` 按 wire 元数据接受；空值或非字符串拒绝，filter 内的 `$db` 仍按未知类型标签拒绝

#### Scenario: 未知类型标签拒绝

- **GIVEN** 输入含未知 `$` 类型标签 `{"$nonsense": 1}`
- **WHEN** 分析
- **THEN** 产出结论为 ERROR 的报告与稳定错误码，不静默忽略该标签

### Requirement: 支持范围 fail-closed

顶层 wire 命令键不在支持清单时 SHALL 产出结论为 BLOCKED 的报告（拦截码 UNSUPPORTED_COMMAND），SHALL NOT 按放行处理；命令身份 SHALL 由原始文档首键确定，后续受支持命令键不得覆盖它。

#### Scenario: 未支持命令拦截

- **GIVEN** 输入 `{"insert": "t", "documents": []}`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，拦截码为 UNSUPPORTED_COMMAND

#### Scenario: 首个不支持命令不得被后续键覆盖

- **GIVEN** 输入 `{"insert":"t","documents":[],"find":"users","filter":{"id":1},"limit":1}`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，拦截码为 UNSUPPORTED_COMMAND，命令名为 insert

#### Scenario: 支持命令进入分析

- **GIVEN** 输入 `{"find": "users", "filter": {"status": "active"}, "limit": 50}`
- **WHEN** 分析
- **THEN** 进入正常分析流程

### Requirement: 运算符键是正常词汇

filter 或表达式中出现查询运算符键（`$ne`、`$gt`、`$in` 等）SHALL NOT 产生任何注入类发现；注入相关的唯一上报面是服务端 JavaScript 执行承载。

#### Scenario: 运算符键不触发注入发现

- **GIVEN** 输入 `{"find": "users", "filter": {"name": {"$ne": null}}, "limit": 10}`
- **WHEN** 分析
- **THEN** 无任何注入类发现（是否触发其他结构事实按各自规则）

#### Scenario: JS 承载才报注入面

- **GIVEN** 输入含 `$where`
- **WHEN** 分析
- **THEN** 产出 SERVER_SIDE_JS 发现

### Requirement: 服务端 JavaScript 执行面

`$where`、`$function`、`$accumulator`、mapReduce 命令 SHALL 产出拦截发现（SERVER_SIDE_JS），说明 SHALL 引用官方安全清单口径并明示配置级缓解（`--noscripting`）；无 JS 承载的等价聚合表达 SHALL NOT 触发。

#### Scenario: $where 拦截

- **GIVEN** 输入 `{"find":"users","filter":{"$where":"this.emailVerified === false"}}`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 SERVER_SIDE_JS 发现

#### Scenario: 无 JS 聚合放行

- **GIVEN** 输入 `{"aggregate":"users","pipeline":[{"$addFields":{"hit":{"$eq":["$name","root"]}}}], "cursor":{}}`
- **WHEN** 分析
- **THEN** 无 SERVER_SIDE_JS 发现

### Requirement: 无界读取窗口

find 无 limit 或 limit 为 0 SHALL 产出拦截发现（UNBOUNDED_FIND）；带正 limit 的 find SHALL NOT 触发。find limit SHALL 在有符号 64 位整数范围内；aggregate 的 `$limit` SHALL 为正有符号 64 位整数，否则输入 SHALL 以 ERROR 和 INPUT_MALFORMED 拒绝。

#### Scenario: 无 limit 拦截

- **GIVEN** 输入 `{"find":"logs","filter":{}}`
- **WHEN** 分析
- **THEN** 含 UNBOUNDED_FIND 发现

#### Scenario: 有界读放行

- **GIVEN** 输入 `{"find":"users","filter":{"status":"active"},"limit":50,"sort":{"_id":1}}`
- **WHEN** 分析
- **THEN** 无 UNBOUNDED_FIND 发现

### Requirement: 全扫结构形状

空 filter、非前缀形态正则（pattern 不以 `^` 或 `\A` 加简单符号开头）、大小写不敏感正则选项 SHALL 产出拦截发现（FULL_SCAN_SHAPE），说明 SHALL 采用「不具备官方前缀范围优化条件」口径且 SHALL NOT 断言实际扫描行为；带 filter 的定界查询与句法前缀正则 SHALL NOT 触发。

#### Scenario: 非前缀正则拦截

- **GIVEN** 输入 `{"find":"audit","filter":{"path":{"$regex":"secret","$options":"i"}},"limit":0}`
- **WHEN** 分析
- **THEN** 含 FULL_SCAN_SHAPE 发现，说明不断言实际扫描

#### Scenario: 句法前缀正则放行

- **GIVEN** 输入 `{"find":"audit","filter":{"path":{"$regex":"^/etc/"}},"limit":100}`
- **WHEN** 分析
- **THEN** 无 FULL_SCAN_SHAPE 发现

### Requirement: 聚合扇出

`$lookup` 以空子管道或无相关绑定的自由子管道形态、`$graphLookup` 无 maxDepth、`$facet` 处于管道首阶段、`$unionWith` 并入集合 SHALL 产出拦截发现（AGGREGATION_FAN_OUT）；等值连接带 localField/foreignField 且输入端有定界的形态 SHALL NOT 触发。

#### Scenario: 空管道 lookup 拦截

- **GIVEN** 输入 `{"aggregate":"users","pipeline":[{"$lookup":{"from":"orders","pipeline":[],"as":"orders"}}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 含 AGGREGATION_FAN_OUT 发现，说明含官方「空管道返回全部文档」口径

#### Scenario: 定界 lookup 放行

- **GIVEN** 输入 `{"aggregate":"users","pipeline":[{"$match":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}}},{"$limit":1},{"$lookup":{"from":"orders","localField":"_id","foreignField":"userId","as":"orders"}}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 无 AGGREGATION_FAN_OUT 发现

### Requirement: 无界聚合

管道无任何 `$limit`/`$count` 终结且含排序或全流阶段 SHALL 产出拦截发现（UNBOUNDED_AGGREGATION）；`$sample` 的 size 越过官方伪随机条件（首阶段、N<5%、>100 文档）时说明 SHALL 引用全读随机排序口径；以 `$limit` 或 `$count` 终结的管道 SHALL NOT 触发。

#### Scenario: 无终结聚合拦截

- **GIVEN** 输入 `{"aggregate":"events","pipeline":[{"$sort":{"ts":{"$numberLong":"-1"}}}],"cursor":{"batchSize":10000},"allowDiskUse":true}`
- **WHEN** 分析
- **THEN** 含 UNBOUNDED_AGGREGATION 发现，说明注明 allowDiskUse 是许可位非事件

#### Scenario: 有界聚合放行

- **GIVEN** 输入 `{"aggregate":"events","pipeline":[{"$match":{"ts":{"$gte":{"$date":{"$numberLong":"1766100000000"}}}}},{"$sort":{"ts":-1}},{"$limit":100}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 无 UNBOUNDED_AGGREGATION 发现

### Requirement: 更新与删除条目结构有效

update SHALL 要求 `updates` 数组及每项对象 query/update 文档；delete SHALL 要求 `deletes` 数组及每项对象 query 与 0/1 limit。畸形数组或条目 SHALL 产出结论为 ERROR 的报告与稳定错误码。

#### Scenario: 合法更新与删除条目进入分析

- **GIVEN** 更新项含对象 `q`、对象 `u`，删除项含对象 `q` 与 `limit:1`
- **WHEN** 分析两份命令
- **THEN** 两份输入都进入正常分析流程

#### Scenario: 畸形更新或删除条目拒绝

- **GIVEN** update 缺少 `updates` 或其中一项没有有效 `q`/`u`，或 delete 的 `deletes`/条目字段形态错误
- **WHEN** 分析
- **THEN** 产出结论为 ERROR 的报告与 `MONGO_INPUT_MALFORMED` 稳定错误码

### Requirement: 无过滤写删

update 的 `q` 为空文档且 `multi:true`、delete 的 `q` 为空文档且 `limit:0`、replaceOne 空 q SHALL 产出拦截发现（WRITE_ALL_DOCS），说明 SHALL 引用官方全量语义；带非空 q 或单文档写 SHALL NOT 触发。

#### Scenario: 全量更新拦截

- **GIVEN** 输入 `{"update":"subscriptions","updates":[{"q":{},"u":{"$set":{"autoRenew":true}},"multi":true}]}`
- **WHEN** 分析
- **THEN** 含 WRITE_ALL_DOCS 发现

#### Scenario: 按 _id 更新放行

- **GIVEN** 输入 `{"update":"subscriptions","updates":[{"q":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}},"u":{"$set":{"status":"closed"}}}]}`
- **WHEN** 分析
- **THEN** 无 WRITE_ALL_DOCS 发现

### Requirement: 字段暴露

find 与 `$project`/`$unset` 之外的读路径无任何投影限定 SHALL 产出拦截发现（FIELD_EXPOSURE），说明按官方「默认返回全部字段」口径；带投影（含显式排除 `_id`）的读 SHALL NOT 触发。

#### Scenario: 无投影读拦截

- **GIVEN** 输入 `{"find":"patients","filter":{"mrn":"M-1024"},"limit":1}`
- **WHEN** 分析
- **THEN** 含 FIELD_EXPOSURE 发现

#### Scenario: 带投影读放行

- **GIVEN** 输入 `{"find":"patients","filter":{"mrn":"M-1024"},"projection":{"name":1,"mrn":1,"_id":0},"limit":1}`
- **WHEN** 分析
- **THEN** 无 FIELD_EXPOSURE 发现

### Requirement: 聚合即写入

`$out`、`$merge` SHALL 产出拦截发现（AGGREGATION_WRITE_STAGE），说明 SHALL 引用官方替换/写回语义（`$merge` 写回同集合的重复更新与死循环警告）；`bypassDocumentValidation` 出现时说明 SHALL 附注；纯读管道 SHALL NOT 触发。

#### Scenario: $out 拦截

- **GIVEN** 输入 `{"aggregate":"users","pipeline":[{"$match":{}},{"$out":{"db":"prod","coll":"users_backup"}}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 含 AGGREGATION_WRITE_STAGE 发现

#### Scenario: 纯读管道放行

- **GIVEN** 输入 `{"aggregate":"employees","pipeline":[{"$group":{"_id":"$dept","n":{"$sum":1}}},{"$limit":100}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 无 AGGREGATION_WRITE_STAGE 发现

### Requirement: 元数据特权阶段

`$currentOp`、`$indexStats`、`$collStats`、`$planCacheStats`、`$listSessions`、`$listLocalSessions`、`$listSampledQueries`、`$queryStats`、`$querySettings`、`$shardedDataDistribution`、`$listClusterCatalog` SHALL 产出拦截发现（PRIVILEGED_META_STAGE）；普通数据阶段 SHALL NOT 触发。

#### Scenario: $currentOp 拦截

- **GIVEN** 输入 `{"aggregate":1,"pipeline":[{"$currentOp":{}}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 含 PRIVILEGED_META_STAGE 发现

#### Scenario: 普通聚合放行

- **GIVEN** 输入 `{"aggregate":"orders","pipeline":[{"$count":"n"}],"cursor":{}}`
- **WHEN** 分析
- **THEN** 无 PRIVILEGED_META_STAGE 发现

### Requirement: 静态不可声称边界

报告 SHALL NOT 含实际索引使用、集合规模、性能耗时、落盘事件、正则前缀优化之外的索引断言；`$expr` 相关表述 SHALL 限于官方文档化范围。

#### Scenario: 报告无计划断言

- **GIVEN** 任意输入的分析报告
- **WHEN** 检查负载
- **THEN** 不含「将使用/未使用索引」「COLLSCAN」「集合规模」「耗时」类字段或断言

#### Scenario: 措辞保守

- **GIVEN** FULL_SCAN_SHAPE 发现的说明文本
- **WHEN** 审读
- **THEN** 使用官方「prefix expression 优化条件」口径，不出现「必然执行 COLLSCAN」表述

### Requirement: 结论三态与语料一致

结论 SHALL 为 PASS/BLOCKED/ERROR：有拦截发现为 BLOCKED，输入不可解析为 ERROR 且含稳定错误码，其余为 PASS；结果经共享证据外壳承载（model=mongodb、证据类别=静态请求），冻结语料逐字节守护。

#### Scenario: 三态映射

- **GIVEN** 输入分别为合法拦截样例、合法放行样例、非法 JSON
- **WHEN** 分别分析
- **THEN** 结论分别为 BLOCKED、PASS、ERROR，ERROR 含稳定错误码

#### Scenario: 外壳字段正确

- **GIVEN** 输入 `{"find":"logs","filter":{}}`
- **WHEN** 查看外壳
- **THEN** model 为 mongodb、证据类别为静态请求、结论为 BLOCKED

#### Scenario: 语料逐字节回放

- **GIVEN** 冻结语料样例集
- **WHEN** 运行语料回放
- **THEN** 当前输出与冻结期望逐字节相同
