# Hive 官方解析器裁判（liannu-audit）

## 结论速览
- 自检（sanity.json 的 hive 键）：5 条合法全部被接受，6 条不合法全部被拒绝，0 条「其他」，全过。
- 51 条探针：49 合法 / 2 不合法 / 0 其他。
- 全程只调用 `ParseDriver.parse`（纯语法解析），不连 metastore / HDFS / 任何外部服务，不建表不执行。

## 版本与运行环境
| 项 | 值 |
|---|---|
| Hive 构件 | `org.apache.hive:hive-parser:4.2.1` + `org.apache.hive:hive-common:4.2.1`（Maven 中央仓库镜像） |
| Hive 版本 | 4.2.1（官方支持 Java 8/11/17） |
| Java | Corretto 21.0.13（宿主机 mise shim，未用容器） |
| Maven | 3.10.3，隔离 settings（阿里云镜像 `https://maven.aliyun.com/repository/public`，`mirrorOf=*`），独立仓库 `work-hive/m2` |
| 容器 | 未使用（Java 21 加 `--add-opens` 后即可运行） |

## 运行命令
```bash
# 1) 下载依赖（隔离配置，每次都必须带 -s）
mvn -s ${LIANNU_JUDGE_WORK}/out/hive-judge/settings.xml \
    -Dmaven.repo.local=${LIANNU_JUDGE_WORK}/work-hive/m2 \
    -f ${LIANNU_JUDGE_WORK}/out/hive-judge/pom.xml -B \
    org.apache.maven.plugins:maven-dependency-plugin:3.6.1:copy-dependencies \
    -DoutputDirectory=${LIANNU_JUDGE_WORK}/work-hive/jars

# 2) 跑自检 / 跑探针
./run.sh --sanity    # -> ${LIANNU_JUDGE_WORK}/out/hive_sanity.json
./run.sh             # -> ${LIANNU_JUDGE_WORK}/out/hive_official.json（默认 51 条探针）
```
实际执行的 java 命令（由 run.py 组装）：
```
java -XX:-UsePerfData -Duser.language=en -Duser.country=US \
  --add-opens=java.base/java.net=ALL-UNNAMED --add-opens=java.base/java.lang=ALL-UNNAMED \
  --add-opens=java.base/java.util=ALL-UNNAMED --add-opens=java.base/java.io=ALL-UNNAMED \
  -cp "${LIANNU_JUDGE_WORK}/work-hive/jars/*" Judge.java
```
单进程批量解析：SQL 以长度前缀协议走 stdin，结果走 stdout（避免 SQL/报错里的换行、特殊字符破坏协议）。

## 依赖 jar 总量（下载完成后统计）
- jar 数量：309 个；总大小：215 MB（含因排除参数未生效而多下的 jetty/yarn-server 一串，解析路径实际只用到其中约 20 个 jar）。
- 下载耗时：墙钟约 25 分钟（08:30 开始，08:54 全部就绪；慢速网络约 0.1-0.4 MB/s，且与其他并行任务共享带宽；中途曾按错误路线起拉过 86.7MB 的 hive-exec 主 jar，已放弃）。

## 构件路线说明（与任务提示的差异）
任务提示的 `org.apache.hive:hive-exec:4.2.1` + `ParseDriver.parse(String, HiveConf)` 是 Hive 3.x 时代的布局。
实测 4.2.1：
- `hive-exec-4.2.1.jar` 86.7MB，是 shaded 大杂烩（calcite/ORC/parquet 等）；`core` 分类器 15.2MB 里**根本没有解析器类**。
- Hive 4 把语法解析拆成了独立构件 **`hive-parser`**（1.7MB）：`ParseDriver` / `HiveLexer` / `HiveParser`（ANTLR 生成物）/ `ASTNode` / `ParseException` / `SemanticException` 全在里面。
- 4.2.1 的解析入口是 `public ParseResult parse(String, org.apache.hadoop.conf.Configuration)`（还有无参 `parse(String)`）；`HiveConf`（在 hive-common 里）继承 `org.apache.hadoop.conf.Configuration`，作为第二参数传入即等价于老用法。
- 真正的运行时依赖只有：hive-parser、hive-common、hadoop-common（含 woodstox XML 解析）、hadoop-mapreduce-client-core（JobConf）、antlr-runtime 3.5.2、slf4j、commons-lang3 等一小串。

## 分类规则（固定，未改动）
- 正常返回 `ParseResult` → 「合法」
- 抛 `org.apache.hadoop.hive.ql.parse.ParseException` → 「不合法」
- 抛 `org.apache.hadoop.hive.ql.parse.SemanticException` → 「其他」（实际未出现：parse 阶段只做语法解析，不会抛语义异常）
- 抛其他任何 Throwable → 「其他」（记录类名；实际未出现）

## 踩到的坑与解法
1. **解析器不在 hive-exec 里**：按提示先拉 hive-exec 主 jar（86.7MB），javap 发现 core 分类器也没有 ParseDriver，最终定位到 Hive 4 新增的 `hive-parser` 构件（1.7MB），整个下载量从 ~200MB 降到 ~40MB。
2. **`HiveConf` 初始化缺类**：缺 `com/ctc/wstx/...`（woodstox，hadoop-common 解析 core-default.xml 用，属传递依赖）和 `org/apache/hadoop/mapred/JobConf`（在 `hadoop-mapreduce-client-core`，hive-common 的 POM 把 hadoop 依赖放在 provided 范围，没传递下来）。解法：pom 显式声明 `hadoop-mapreduce-client-core:3.4.1`，woodstox 随 hadoop-common 传递到位。
3. **JDK 21 强封装**：Hive 的 `StringInternUtils` 初始化会反射访问 `java.net.URI` 的私有字段，Java 17+ 默认拒绝，报 `InaccessibleObjectException`。解法：java 命令加 `--add-opens=java.base/java.net/java.lang/java.util/java.io=ALL-UNNAMED`（Hadoop/Hive 官方在 JDK17 上的标准做法），未退回容器 Java 17。
4. **`mdep.copy.excludeArtifactIds` 排除参数未生效**：jetty/yarn-server 一串大依赖照下不误（排参写法不对）。对结果无影响（这些 jar 不参与解析路径），只是多花下载时间。
5. **单文件源码启动**：`java -cp "<目录>/*" Judge.java` 在 Java 21 上对 Java 8 语法源码、旧字节码 jar 均正常；我方源码里 `new String(char[],int,int,Charset)` 这种不存在的构造器在编译期直接暴露，修正即可。
6. **网络与带宽**：与其他并行 agent 任务共享约 0.1-0.4 MB/s 带宽；大文件一律放后台（curl -C - 断点续传 / mvn 后台任务）。

## 这个裁判的局限（重要）
- **只判定语法，不判定语义和权限。** `ParseDriver.parse` 是 Hive 编译流水线的第一步；表/列是否存在、函数是否存在、类型是否匹配、权限是否允许，都在后续语义分析（SemanticAnalyzer）和执行阶段才检查。所以任何语法成立的 DML/DDL（INSERT、DROP、CREATE、LOAD、MSCK、TRANSFORM、reflect() 调用等）都会被判「合法」——这与本审计目的一致（解析器本来就拦不住它们），但不能据此认为这些语句「无害」。
- **SET / ADD JAR 等 CLI 命令不在 SQL 语法内**：它们由 Hive 的 CLI/Beeline 客户端（CommandProcessor）处理，不走 HiveParser，因此被本裁判判为「不合法」。这是真实行为：这些语句在 Hive 里根本不算 SQL 语句。
- **语法宽容度与版本绑定**：结论只对 Hive 4.2.1 成立，不能外推到 3.x 或其他引擎。
- **未验证项**：未做跨版本（4.0.x/4.1.0）对照；未测多语句（`;` 分隔）与带换行/Unicode 的怪异输入；未在容器 Java 17 上复测。
