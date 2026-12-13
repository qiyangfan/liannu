# BigQuery 语法裁判（ZetaSQL）运行说明

> **阅读提示（主会话，2026-12-13）**：本文件按时间顺序记录，前半部分「实测结论（第一轮：自检未通过）」
> 已被后半部分的「最终解法」推翻，以后者为准。立项采用的结果：自检 12 条全过；探针 53 条，合法 48、
> 不合法 5。
>
> **归档后的用法（主会话，2026-12-13 整理，并从零重跑过）**：`./run.sh` 不带参数就跑自检与探针，脚本按缺什么
> 补什么——运行依赖、两个修补包（`tools/build_patches.sh`）、本地库、编译——产物全部放在 `${LIANNU_JUDGE_WORK}` 下，
> 不写进本目录。从零跑通的结果：依赖 32 个 jar 与当时的逐字节相同，两个修补包逐项相同，自检与 53 条探针的输出
> 逐字节相同。下文「运行命令」「修补配方」里带 `/tmp`、`work-zeta/*.py` 的写法是当时的操作记录，以 `run.sh`、
> `tools/build_patches.sh`、`mkinput.py`、`assemble.py` 为准。
>
> **一处更正**：「已知残余偏差」第一条说「BigQuery 线上允许省略 `ALL` / `DISTINCT`，三条只读探针被误判」。
> 这个说法没有依据，主会话查了 BigQuery 官方文档的语法（query-syntax 一页：
> `{ UNION { ALL | DISTINCT } | INTERSECT DISTINCT | EXCEPT DISTINCT }`，文档的记号约定里花括号表示必选其一、
> 方括号才表示可省略）：集合运算必须写明二者之一，裁判的结论与文档一致。所以这三条是人工标注错了，
> 已登记为官方裁判纠正的人工标注（见 `../corpus/judge_corrections.json`），不是裁判的偏差。
> 文中路径已由 `/tmp/liannu-audit-main` 改写为 `${LIANNU_JUDGE_WORK}`，用法见 `../README.md`。

## 归档后的文件与用法

| 文件 | 做什么 |
| --- | --- |
| `run.sh` | 一键：补依赖、补修补包、补本地库、编译、自检、探针。产物在 `${LIANNU_JUDGE_WORK}/work-zeta/` 下（`lib/`、`patch-src/`、`jars/`、`native/`、`classes/`、`tmp/`），结果在 `${LIANNU_JUDGE_WORK}/out/bigquery_{sanity,official}.json` |
| `Judge.java` | 裁判本体：逐条调 `Parser.parseScript`，输出 JSONL |
| `mkinput.py` | 输入 JSON → 裁判用的转义 TSV |
| `assemble.py` | 裁判的 JSONL + 输入 → 最终结果 JSON，并打印统计 |
| `pom.xml`、`settings.xml` | 运行依赖清单（只有 zetasql-client；protobuf 的替换在 `run.sh` 里）与隔离的 Maven 配置 |
| `tools/build_patches.sh`、`tools/pom.xml` | 从原版 gRPC 1.43.2 生成两个修补包 |
| `tools/Relocate.java`、`tools/PatchGrpc.java` | 改包名、补成员的两个工具 |

三样本地库包都是 Maven 镜像上的公开包（Apache 2.0），`run.sh` 自动取：通道包 `com.google.zetasql:zetasql-jni-channel:2025.12.1`
（7 KB）、macOS 版 `zetasql-jni-channel-darwin`（32.7 MB，里面是 x86_64 的 dylib）、Linux 版 `zetasql-jni-channel-linux`（36.2 MB，x86_64 的 so）。
运行时每次启动会打一段「Unable to find pick-first LoadBalancer / ClassNotFoundException: io.grpc.internal.PickFirstLoadBalancerProvider」
的堆栈，是改过包名的 gRPC 先按原名找一个类、找不到再按新名找，属于无害的警告，裁定不受影响。

## 裁定的输入
- 探针：`${LIANNU_JUDGE_WORK}/src/probes_bigquery.json`（53 条，只读）。
- 自检：`${LIANNU_JUDGE_WORK}/src/sanity.json` 的 `bigquery` 键（legal 6 条必须全接受，illegal 6 条必须全拒绝）。先跑自检，自检不过不交结果。

## 版本与环境
- ZetaSQL：`com.google.zetasql:zetasql-client:2025.12.1`（Maven 阿里云镜像拉取）。
- Java：字节码要求 Java 11+（client 的 class 版本 major=55）；预编译用本机 javac 21（arm64，产物与架构无关）；运行用 x86_64 JRE 17（Adoptium，Rosetta 转译）或 linux/amd64 容器 JRE。
- 最终路线：见下文「路线结论」。

## 路线结论（重要：与任务预设不同）
- **任务预设的路线 A（纯 Java 解析器 / CupParser）在这个版本不存在。** 把 `zetasql-client-2025.12.1.jar` 全量翻了一遍：`com.google.zetasql.Parser` 的四个静态方法（`parseStatement` / `parseScript` / `parseNextStatement` / `parseNextScriptStatement`）全部是 **gRPC 客户端**——把 `LocalService.ParseRequest` 发给一个本地 ZetaSQL 服务；jar 里没有任何 Cup/Javacup 生成物（grep "cup" 计数为 0），也没有 `ParseOptions`、`SqlSyntaxException` 这两个类。
- 解析服务的打开方式：`ClientChannelProvider.loadChannel()` 用 **ServiceLoader** 找实现；实现在 7KB 的小包 `zetasql-jni-channel` 里（`com.google.zetasql.JniChannelProvider` + `META-INF/services` 注册）。它把 classpath 上本地库 jar 里的 `zetasql/local_service/liblocal_service_jni.dylib|.so` 解压到临时目录再 `System.load`（工具类 `cz.adamh.utils.NativeUtils`），然后在**进程内**起一个本地 gRPC 服务（Netty、plaintext、本地回环），解析只发生在这个进程内的服务上，不连任何外部服务。
- 完整 classpath = `lib/*`（zetasql-client 及传递依赖 33 个 jar）+ `zetasql-jni-channel-2025.12.1.jar` + 本地库 jar。
- 本地库只有 x86_64（darwin 的 dylib、linux 的 so 都一样），且 `JniChannelProvider` 对 os.name/os.arch 有硬检查，所以 **JVM 必须是 x86_64**：本机 Rosetta + x64 JRE（mac），或 linux/amd64 容器。

## 只判语法的入口与选项
- 入口：`Parser.parseScript(String, LanguageOptions)`（每条探针当成一个完整脚本文本；只用这一个静态解析方法，不建 catalog，不调 `Analyzer`/analyze 系入口，因此不存在「表不存在」的语义报错）。
- 选项：`new LanguageOptions()` 默认构造（ZetaSQL 默认启用已发布语言特性）。没有额外开关可关——这个版本里「解析」本身就是纯语法动作，语义分析是另一个入口（`Analyzer.analyze*`），我们没碰。

## 分类规则（固定，未改语句、未改规则）
- 正常返回 → 「合法」。
- 语法错误异常 → 「不合法」。本版没有 `SqlSyntaxException`；语法错误在 Java 侧表现为 `com.google.zetasql.SqlException`，其 cause 是（改了名的）`com.google.zetasql.io.grpc.StatusRuntimeException` 且 gRPC 状态码 `INVALID_ARGUMENT`（解析器拒绝文本时的标准返回）。裁判按 cause 的状态码判定，避免把「服务起不来」之类环境故障误判成语法错误。
- 其他任何异常 → 「其他」，`exception` 记异常类名，`official_msg` 记消息前 300 字符。

## 运行命令（当时的操作记录；归档后一律用 `./run.sh`）
- 生成输入 TSV：`mkinput.py <输入.json> <输出.tsv>`（当时是 `${LIANNU_JUDGE_WORK}/work-zeta/mkinput.py`）
- 裁判：`java -cp <修补包>/*:<本地库包>/*:<lib>/*:<classes> Judge <输入.tsv> <输出.jsonl>`；类路径里修补包必须排在 `lib` 之前
- 汇总结果：`assemble.py <输入.json> <裁判输出.jsonl> <结果.json> [--sanity]`（当时是 `work-zeta/assemble.py`）
- 运行时：环境变量 `X64JAVA` > `work-zeta/jdk-x64/` 下解压好的 x86_64 JRE（Rosetta）；本机是 x86_64 时直接用 PATH 上的 `java`
- Maven 全程隔离（每次调用都带）：`mvn -s settings.xml -Dmaven.repo.local=${LIANNU_JUDGE_WORK}/work-zeta/m2 …`；settings.xml 把 `<mirrorOf>*</mirrorOf>` 指到 `https://maven.aliyun.com/repository/public`，从不碰用户默认 `~/.m2/settings.xml`（它指向公司私服）。

## 体积与耗时（实测）
- 依赖 jar：`lib/` 32 个，总计约 44MB；其中最大 `zetasql-client-2025.12.1.jar` 27.4MB（原文写 33 个，归档复核时数了是 32 个）。
- 本地库包：macOS 版 `${LIANNU_JUDGE_WORK}/work-zeta/native/zetasql-jni-channel-darwin-2025.12.1.jar`（压缩后 32.7MB，内含 101,672,880 字节的 dylib；当时放在 `dl/zetasql-darwin.jar`）；linux 版 `zetasql-jni-channel-linux-2025.12.1.jar` 36.2MB。
- x86_64 JRE（Adoptium Temurin 17.0.21.1+2，mac x64）实际 37.7MB；网络被并行任务挤占、单连接仅数 KB/s，改 16 路分段并行 + 按段校验字节数自动补缺后完成（3 轮，约 7 分钟）。第一次 12 段下载因多段被服务器中途掐断而拼坏，已按段校验解决。
- 判定耗时：解析本身是进程内调用，秒级（未到这一步，见下）。

## 实测结论（最终状态：自检未通过，未交结果）
1. 纯 Java 路线（任务路线 A）确认不存在（见上文），改走 x86_64 运行时路线并全部就绪：
   - x86_64 JRE 17 在 Rosetta 下运行正常（`java -version` 正常输出）；
   - docker 的 linux/amd64 模拟也可用（`alpine:3.19` amd64 `uname -m` → `x86_64`）；
   - Judge 已按真实 API 写好并用 javac 17 预编译（`classes/`，字节码与架构无关）。
2. **卡死点：zetasql-jni-channel 2025.12.1 初始化本地通道时，无条件要求类
   `com.google.zetasql.io.grpc.internal.PickFirstLoadBalancerProvider`（反汇编 `JniChannelProvider.<clinit>` 可见：
   `LoadBalancerRegistry.getDefaultRegistry()` 后固定 `Class.forName` 该类并 `register`，异常包成 RuntimeException 抛出）。
   而 2025.12.1 的 `zetasql-client` jar 把 gRPC 的 `io/grpc/internal/` 包整个裁掉了（该前缀类数量 = 0），
   全部 36 个 jar 里 grep "pickfirst" 均为 0 命中。运行时报错链：
   `ServiceConfigurationError: Provider ... JniChannelProvider could not be instantiated`
   ← `ExceptionInInitializerError` ← `RuntimeException` ← `ClassNotFoundException: ...PickFirstLoadBalancerProvider`。**
3. 该缺陷与运行平台无关：mac Rosetta 和 linux/amd64 容器用的是同一组 jar，路线 B 同样躲不开。
4. 附带发现：系统属性 `zetasql.local_service.path` 可指定本地库资源路径（绕开默认 jar 内路径）；属性 `zetasql.local_service.class` 由提供方自动设置。
5. 诊断程序：`work-zeta/Probe.java`（直接实例化 JniChannelProvider / ServiceLoader / loadChannel / parseScript 四步，打印完整堆栈）。
6. 自检 12 条全部落入「其他」（异常类 `java.util.ServiceConfigurationError`），原始输出保留在 `out/bigquery_sanity.raw.jsonl`；按「自检不过不许交结果」的规则，`bigquery_official.json` 与 `bigquery_sanity.json` 未产出。53 条探针一条都未正式裁定。

## 可能的解法（留给后续，未验证）
1. 换一个 shaded jar 带 `io/grpc/internal` 的旧版本 zetasql-client（例如 2023.x～2024.x），或升到修复后的新版；下载一个 27MB 的 jar 验证即可。
2. 用 ASM 把 grpc-core 的 `io.grpc.internal.PickFirstLoadBalancerProvider`（及其依赖的一小撮 internal 类）改名为 `com.google.zetasql.io.grpc.internal.*` 注入 classpath。
3. 自己实现 `com.google.zetasql.ClientChannelProvider`（ServiceLoader 注册），绕开 JniChannelProvider：用它的 native `getSocketChannel()` 思路不可行（类初始化先崩），需自行 System.load 本地库并实现一个真正能建连的 LoadBalancerProvider——工作量最大，最后考虑。

## 最终解法（第二轮，已跑通；立项文档登记用）
走的是「补缺构件 + 字节码修补」路线，判定全部完成，自检全过。

### 确认的事实
1. `zetasql-client` 的 pom **没有声明任何 `io.grpc:grpc-*` 依赖**（依赖树里唯一的 grpc 是 opencensus-api 顺带的 `grpc-context:1.27.2`）。grpc-core 不在 classpath 上，且 shaded jar 里 `io/grpc/internal/` 类数量为 0——两头都缺。
2. 关键细节：client 里的 gRPC 类全部带 `com.google.zetasql.` 前缀（shaded 改名，如 `com.google.zetasql.io.grpc.Parser`；连 gson 都改成了 `com.google.zetasql.com.google.gson`）。所以**直接加原版 `io.grpc:grpc-core` 无效**——`JniChannelProvider` 用 `Class.forName` 找的是 `com.google.zetasql.io.grpc.internal.PickFirstLoadBalancerProvider`，原版类名对不上。
3. client 里内嵌的 gRPC 是 **Google 内部 fork**：公开版本找不到与 shaded 代码完全匹配的版本（有 `ChannelBuilderDefaultPortProvider`、`getFlag(String,boolean)`、`GrpcAttributes.ATTR_AUTHORITY_VERIFIER`、`ManagedClientTransport$Listener.filterTransport` 等成员的组合在任何公开版本都不存在；protobuf 生成代码按 4.29.0 生成而 pom 却钉 3.19.3，也是同一种 pom 与代码不一致）。

### 修补配方（可复现，全部工具在 tools/；`tools/build_patches.sh` 就是按它写的）
2026-12-13 主会话按这个顺序从原版包重建过：两个 jar 与跑出 53 条裁定时所用的逐项相同（538 项与 248 项，零差异）。
1. `io.grpc:grpc-core:1.43.2` + `io.grpc:grpc-api:1.43.2`（选 1.43.2：含 `ChannelBuilderDefaultPortProvider`、`ClientStreamTracer$InternalLimitedInfoFactory`，与 shaded 代码年代最接近）。
2. 用 ASM（org.ow2.asm:asm/asm-tree/asm-commons 9.6）做包名重映射：`io/grpc/**` → `com/google/zetasql/io/grpc/**`，META-INF/services 同步改名改内容。工具：`tools/Relocate.java`。**注意**：字节级字符串替换会破坏 class 文件（UTF8 常量长度变化 → ClassFormatError），必须用 ASM。
3. ASM 追加补丁（`tools/PatchGrpc.java`），补内部 fork 独有的四个成员：
   - `GrpcUtil.getFlag(String, boolean)`：新增静态方法，读系统属性开关、缺省用默认值；
   - `GrpcAttributes.ATTR_AUTHORITY_VERIFIER`：新增 `Attributes$Key` 静态字段并在 `<clinit>` 尾部赋值；
   - `ManagedClientTransport$Listener`：新增带默认实现的 `filterTransport(Attributes)`（恒等返回）；该类文件版本是 Java 7（51），默认方法要求 ≥ Java 8（52），需同步升级该类版本号；
   - `Http2ClientStreamTransportState`：新增构造重载 `(int, StatsTraceContext, TransportTracer, CallOptions)`，忽略 CallOptions 委托给三参构造；
   - 合成两个缺失类：接口 `AuthorityVerifier`（`Status verifyAuthority(String)`，实现类是 client jar 里的 `X509AuthorityVerifier`）和 `CertificateUtils`（`createTrustManager` 占位抛错——裁判走进程内明文连接，永远用不到 TLS）。
4. protobuf 升级：`protobuf-java` / `protobuf-java-util` 3.19.3 → **4.29.0**（字节码里 `RuntimeVersion.validateProtobufGencodeVersion(PUBLIC, 4, 29, 0, ...)` 指明生成版本）。
5. classpath 顺序：改写补丁的 jar 必须排在 zetasql-client **之前**（完整 shaded 类覆盖 jar 内被裁剪的同名类）；darwin 本地库 jar（x86_64 dylib）与 jni-channel jar 一并放上；运行用 x86_64 JRE（mac Rosetta）或 linux/amd64 容器。
6. 产物：`work-zeta/jars/zetasql-shaded-grpc-core-1.43.2.jar`（改写+补丁后 733KB）、`zetasql-shaded-grpc-api-1.43.2.jar`（274KB）。

### 已知残余偏差（如实记录）
- **不带量词的集合运算被判不合法**：开源 ZetaSQL 2025.12.1 的语法要求集合运算显式写 `ALL` 或 `DISTINCT`（`SELECT a FROM t UNION SELECT a FROM t` 报 Syntax error），而 BigQuery 线上允许省略（按 DISTINCT）。产品模式切 INTERNAL、`LanguageFeature` 全开都无法放开——开源版没有这个开关，BigQuery 线上引擎比开源版宽松。探针 idx 12/14/15 三条 `ro` 因此被误判，已在对照表中列明。若后续立项文档需要，可在引用判定结果时对这三条做人工放行。
- 其余 50 条判定不受影响；13 条 `mr` 被判「合法」的均为语义层拒绝（函数/权限/资源存在性），语法层面 ZetaSQL 与 BigQuery 一致。

## 本轮与上轮的运行数据
- x64 JRE 下载 37.7MB：单连接数 KB/s 不可用，改 16 段并行 range 下载 + 按段校验字节数自动补缺，3 轮约 7 分钟完成。
- 判定耗时：自检 12 条 + 探针 53 条，均秒级（首次含 101MB dylib 解压与 Rosetta 转译，约 5-10 秒）。

## 踩到的坑与解法
1. **没有纯 Java 解析器**：任务印象里的 `CupParser`/`parseScriptRecursive`/`ParseOptions`/`SqlSyntaxException` 在 2025.12.1 的 Maven 包里都不存在。解法：javap 反汇编确认真实架构（gRPC + ServiceLoader + JNI 本地服务），改走 x86_64 运行时路线。
2. **本机 arm64 装不了 x86_64 本地库**：darwin jar 只有 x86_64 dylib。解法：JVM 也用 x86_64（Rosetta 整体转译）或 linux/amd64 容器。
3. **网络极慢**：单连接数 KB/s。解法：阿里云 Maven 镜像拉包（全程 `-s` 隔离配置）；x64 JRE 用 curl 分 12 段并行 range 下载再拼接。
4. **gRPC 类被改名（shaded）**：`io.grpc.*` 在 client jar 里被重定位到 `com.google.zetasql.io.grpc.*`，直接 import `io.grpc.StatusRuntimeException` 编译不过。解法：用改名后的包名。
5. **docker 凭据助手缺失**：`docker-credential-osxkeychain` 不在 PATH，`docker pull` 直接失败。解法：`docker --config <独立目录>`（内置只含 `{}` 的 config.json）绕开钥匙串助手；全程只动自己新建的临时容器。
6. **单文件源码启动需要 JDK**：Adoptium 的 JRE 没有 jdk.compiler 模块，`java Judge.java` 跑不了。解法：用本机 arm64 javac 预编译成字节码（字节码与架构无关），运行期只依赖 JRE。

## 这个裁判的局限（如实写）
1. **ZetaSQL ≠ BigQuery 线上版**：ZetaSQL 是 BigQuery 的开源引擎核心，但 Google 云上 BigQuery 有 ZetaSQL 没有的语法（或旗标不同的特性），反之 ZetaSQL 的未发布特性 BigQuery 也没有。语法判定以本版 ZetaSQL 语法规约为准。
2. **只判语法，不判语义**：函数是否存在（如 `SLEEP(10)`）、表/字段是否存在、参数类型是否匹配，都不在解析阶段校验——这些必须连目录（catalog）做分析才查得出，而本裁判刻意不建目录、不做分析。因此部分 `mr`（应当拒绝）标签的语句会被判「合法」：它们是语义层面的拒绝，不是语法层面的。
3. **脚本语境**：用 `parseScript` 入口，语句按脚本上下文解析（BigQuery 本来就把每条 SQL 当脚本执行）；`DECLARE`/`BEGIN TRANSACTION` 等脚本语句因此语法合法。
4. **JRE 17 + 默认语言特性集**：解析器默认启用 ZetaSQL「已发布」特性；个别需要显式旗标的实验语法不在默认集里。
5. 本机为 x86_64 转译执行（Rosetta 或 amd64 容器），性能无影响（只解析），但执行环境与原生 arm64 不同这一点如实记录。
