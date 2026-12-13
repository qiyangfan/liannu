# Spark 官方解析器裁判 — 运行笔记（liannu 审计）

## 是什么

用 Spark 4.3.0 自带的 SQL 解析器（catalyst + spark-sql 的 `SparkSqlParser`）作为 Spark 方言的
「官方裁判」，对 53 条探针 SQL 逐条判语法合法性。只调用解析器的 `parsePlan`（把文本解析成
未解析的逻辑计划），**绝不执行任何被裁定的语句**，不创建表、不读写数据、不连接任何外部服务。
探针里带副作用的写法（INSERT、CREATE TABLE、ADD JAR、导出到路径等）只作为字符串交给解析器，
解析不执行，parsePlan 返回的只是内存里的未解析计划对象，用完即弃。

## 版本与环境

- 依赖：`org.apache.spark:spark-sql_2.13:4.3.0`（Maven 中央仓库，经阿里云镜像拉取）
- Java：OpenJDK 21.0.13.1（Corretto LTS，经 mise shim）
- Maven：3.10.3（仅用于解析依赖清单；裁判本体用 java 单文件源码启动，不需要装 Scala）
- 系统：macOS（arm64）
- 依赖 jar：177 个运行时构件，合计 295.9 MB（文件字节合计；`du -h` 显示 317M 是按磁盘块算）
- 下载耗时：从 08:31 开始到 08:55 最后一个 jar（rocksdbjni）落地，总墙钟约 24 分钟。
  其中 Maven 串行阶段只拉到 pom 元数据 + 主 jar；真正 151 个 jar（约 240MB）用
  12 连接并发 curl 约 8 分钟完成。单连接速度实测只有 50~100 KB/s，Maven 默认单线程
  串行下载 300MB 级依赖要 40 分钟以上，等不起，故改为「mvn 出清单 + 并发抓取」，
  清单坐标与 Maven 解析结果完全一致（同一 dependency:tree 输出）。

## 运行命令

```bash
/opt/homebrew/bin/bash ${LIANNU_JUDGE_WORK}/out/spark-judge/run.sh          # 全流程
/opt/homebrew/bin/bash ${LIANNU_JUDGE_WORK}/out/spark-judge/run.sh judge   # 只重跑判定
```

单跑一条判定（示意）：

```bash
cd ${LIANNU_JUDGE_WORK}/work-spark/tmp
java -Xmx2g -Djava.io.tmpdir=$PWD -XX:-UsePerfData \
  -cp "${LIANNU_JUDGE_WORK}/work-spark/jars/*" \
  ${LIANNU_JUDGE_WORK}/out/spark-judge/Judge.java <input.tsv> <output.json>
```

隔离措施：Maven 每次调用都带 `-s settings.xml`（阿里云镜像 `<mirrorOf>*</mirrorOf>`）和
`-Dmaven.repo.local=${LIANNU_JUDGE_WORK}/work-spark/m2`，从不触碰用户默认 `~/.m2`；
JVM 临时目录 `-Djava.io.tmpdir` 指到 work-spark/tmp；裁判进程工作目录也在 work-spark/tmp。

## 分类规则（任务规定，未做任何改动）

- 正常返回 → 合法
- 抛 `org.apache.spark.sql.catalyst.parser.ParseException` → 不合法
- 抛其他任何异常 → 其他（`exception` 字段记异常类名；`SparkUpgradeException` 也归此类）

解析器构造：直接 `new SparkSqlParser()`（无参），conf 由 `SQLConf.get()` 的内建 fallback
提供（无会话时用默认配置）。全程未创建 SparkSession——比任务提示的 local[1] 回退方案更干净，
实测无 SparkSession 也能完整跑通（脚里保留了 SparkSession 回退分支以防万一，本次未触发）。

## 踩到的坑与解法

1. **Maven 单线程下载太慢**：`dependency:copy-dependencies` 串行下载，单连接 50~100KB/s，
   300MB 级依赖预计 40+ 分钟。解法：先用 `mvn dependency:tree -DincludeScope=runtime`
   生成完整坐标清单（pom 元数据小、下载快），再 `fetch_jars.py` 用 12 连接并发 curl 抓 jar，
   151 个 jar/约 240MB 约 8 分钟拉完。坐标口径与 Maven 完全一致。
2. **`dependency:list`/离线模式不可用**：这两个 goal 都要求构件 jar 已落地才能输出清单，
   离线模式直接报「artifact has not been downloaded」。用 `dependency:tree`（只读 pom 元数据）
   绕开。
3. **Spark 4.3 的类挪了位置**（与任务提示不同，已实测 javap 确认）：
   - `SparkSqlParser` 从 `org.apache.spark.sql.catalyst.parser` 挪到
     `org.apache.spark.sql.execution`（spark-sql jar），且构造函数不再收 `SQLConf`，
     改为无参构造；
   - `ParseException` 在 `org.apache.spark.sql.catalyst.parser`（包名没变，jar 挪到了
     spark-sql-api 模块）；
   - `SparkUpgradeException` 从 `catalyst.analysis` 挪到 `org.apache.spark`
     （spark-common-utils jar）。分类规则按「非 ParseException 的一切异常」归「其他」实现，
     与包名解耦，所以没有受影响；`exception` 字段里记的是实际类名
     `org.apache.spark.SparkUpgradeException`（本次 53 条探针没有触发这个异常，0 条「其他」）。
4. **fetch_jars.py 清单正则第一版漏匹配**（没处理 `[INFO] ` 前缀，只解析出 1 条），
   修正为 `^\[INFO\]\s*[|+\-\\\s]*...` 后解析出 177 条。
5. **jar 完整性校验**：没有逐个比对官方 sha1（省时间），用最小 zip 结构校验（EOCD 签名 +
   合理大小）+ 裁判实际跑通作为佐证。若要更严谨可对 177 个 jar 补一轮 sha1 对账。

## 自检（sanity）结果 — 有一条不符，请负责人知晓

sanity.json 的 spark 键共 12 条：legal 6 条全部被接受（6/6 过）；illegal 6 条中 4 条被拒绝，
**2 条被官方解析器接受，与自检文件预期不符**（未改分类规则、未改语句，如实上报）：

| 语句 | 官方裁判 | 解析出的计划（证据） |
|------|----------|----------------------|
| `SELECT FROM t` | 合法 | `'Project ['FROM AS t#0] +- OneRowRelation` |
| `SELECT a FROM t WHERE` | 合法 | `'Project ['a] +- 'SubqueryAlias WHERE +- 'UnresolvedRelation [t]` |

解释：这两条是 Spark 方言本身的语法怪癖，不是裁判漏判——
- 第 1 条：Spark 的 SELECT 列表里允许把非保留字当列名，`FROM` 被当成普通列标识符、`t`
  被当成它的别名（省略 AS），整句等价 `SELECT FROM AS t`，语法上成立；
- 第 2 条：表名后面的表别名允许省略 AS，且 `WHERE` 在该位置可作标识符，整句被解析成
  「表 t 别名叫 WHERE」，尾部并没有挂 WHERE 条件。

也就是说自检文件里这两条的「非法」预期对 Spark 方言不成立（对 Hive/MSSQL 等可能成立，
那是各自裁判的事）。其余 10/12 条自检全过，证明裁判本身工作正常。

## 这个裁判的局限

1. **只判语法，不判语义**：parsePlan 只构建未解析的逻辑计划，表存不存在、列名对不对、
   函数存不存在都不查（`SELECT reflect(...)`、`CALL catalog.proc(1)` 这类只要语法通就判合法）。
   所以「该拒绝的写法」大部分在语法层被接受（16/17），这反映的是 Spark 官方语法本身的态度，
   不是裁判失职。
2. **异常归「其他」需人工看**：`SparkUpgradeException` 等一切非 ParseException 异常都进
   「其他」。本次 53 条探针 0 条触发，但换别的语句集可能出现。
3. **默认配置口径**：conf 走 `SQLConf.get()` 的 fallback 默认值，即 Spark 默认方言
   （ANSI 关闭、legacy 行为等）。改 conf（如 ANSI 模式）会改变部分语句的判定，
   本裁判固定用默认口径。
4. **jar 未做 sha1 对账**：完整性靠 zip 结构校验 + 实际跑通佐证（见坑 5）。
5. **单条语句**：按任务输入每条探针独立判定；多语句脚本（分号分隔）不在本裁判范围。

## 文件清单

- `Judge.java` — 裁判本体（读 TSV、调 parsePlan、按规则分类、写 JSON）
- `pom.xml` / `settings.xml` — Maven 依赖与隔离配置（阿里云镜像、禁用用户默认 settings）
- `to_tsv.py` — 输入 JSON → 单行 TSV 转换（避免 Java 手写 JSON 解析）
- `fetch_jars.py` — 解析 dependency:tree 清单、12 连接并发抓 jar、zip 完整性校验
- `run.sh` — 一键运行（拉依赖 + 自检 + 探针）
- 输出：`${LIANNU_JUDGE_WORK}/out/spark_official.json`（53 条）、
  `${LIANNU_JUDGE_WORK}/out/spark_sanity.json`（12 条，带 expected）
- 取证工具：`${LIANNU_JUDGE_WORK}/work-spark/tmp/PlanProbe.java`（打印解析计划，
  自检报告里两条不符的证据出自它）
