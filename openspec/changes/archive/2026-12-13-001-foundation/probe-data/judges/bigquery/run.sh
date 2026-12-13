#!/opt/homebrew/bin/bash

# 路径可配：LIANNU_JUDGE_HOME 是裁判目录的上一级（inputs/ 在这里），LIANNU_JUDGE_WORK 是放下载物与中间产物的目录
LIANNU_JUDGE_HOME="$(cd "$(dirname "$0")/.." && pwd)"
: "${LIANNU_JUDGE_WORK:=/tmp/liannu-judge-work}"
export LIANNU_JUDGE_HOME LIANNU_JUDGE_WORK
mkdir -p "$LIANNU_JUDGE_WORK/out"
export PYTHONDONTWRITEBYTECODE=1
# BigQuery 官方语法裁判（ZetaSQL 2025.12.1，只解析、不建目录、不做分析；原因与细节见 NOTES.md）
#
# 用法：
#   ./run.sh                        自检 12 条 + 探针 53 条 -> ${LIANNU_JUDGE_WORK}/out/bigquery_{sanity,official}.json
#   ./run.sh <输入.json> <输出.json>   自定义输入：数组，每项带 idx、tag、sql；输出是带裁定的同长度数组
#
# 这个裁判为什么麻烦：
#   - 这个版本的 zetasql-client 没有纯 Java 解析器，解析走 gRPC 到进程内的本地服务，本地库只有 x86_64 的；
#   - 官方 Maven 包按它自己声明的依赖起不来（gRPC 的内部类被裁掉、protobuf 版本写错），要先用
#     tools/build_patches.sh 做出两个修补包，并把 protobuf 换成 4.29.0（pom.xml 里已写死）。
#
# 脚本按缺什么补什么，产物全部放在 LIANNU_JUDGE_WORK 下，不写进本目录：
#   work-zeta/lib/          运行依赖（Maven，隔离配置 settings.xml，不碰 ~/.m2）
#   work-zeta/jars/         两个修补包；work-zeta/patch-src/ 是它们的原料
#   work-zeta/native/       本地库：通道包，加当前平台的那一份本地库
#   work-zeta/classes/      Judge.java 编译出来的字节码（本机 JDK 编译，字节码与架构无关）
#
# 运行时（JVM 必须是 x86_64，因为本地库只有 x86_64 的），按顺序挑：
#   1) 环境变量 X64JAVA 指向一个 x86_64 的 java；本机本身就是 x86_64 时直接用 PATH 上的 java；
#   2) ${LIANNU_JUDGE_WORK}/work-zeta/jdk-x64/<目录>/ 下解压好的 x86_64 JRE（macOS 包在 Contents/Home/bin/java，
#      Linux 包在 bin/java；Apple Silicon 上靠 Rosetta 运行）。
#   两条都没有时脚本会停下并提示。在 linux/amd64 的容器里跑也可以：把 LIANNU_JUDGE_WORK 挂进去，
#   容器里装 JDK 17 及以上后执行同一条 ./run.sh（这条做法收进证据目录后没有重跑过）。
# 前置：JDK 17 及以上（编译用）、Maven 3.9+、python3、curl。
#
# 2026-12-13 实测（Apple Silicon，走第 2 条）：从零开始跑通——依赖 32 个 jar、两个修补包（逐项相同）、
# 自检 12 条全过、53 条探针的结果与立项时逐字节相同。
set -euo pipefail

DIR="$(cd "$(dirname "$0")" && pwd)"
WORK="$LIANNU_JUDGE_WORK/work-zeta"
LIB="$WORK/lib"
JARS="$WORK/jars"
NATIVE="$WORK/native"
CLASSES="$WORK/classes"
TMP="$WORK/tmp"
MIRROR="https://maven.aliyun.com/repository/public"
ZV="2025.12.1"
mkdir -p "$LIB" "$JARS" "$NATIVE" "$CLASSES" "$TMP"

# 网络慢时用可续传的循环下载，以 curl 的退出码判断是否下完（0 才算完成；文件已完整时再续传会得到 416）
fetch() { # fetch <地址> <输出文件>
  local url="$1" out="$2" i rc code
  for i in $(seq 1 80); do
    code=$(curl -sS -L -C - -m 90 -o "$out" -w "%{http_code}" "$url" 2>/dev/null) && rc=0 || rc=$?
    if [ "$rc" = "0" ] || [ "$code" = "416" ]; then return 0; fi
    sleep 1
  done
  echo "没下完：$url" >&2
  return 1
}

# 1) 运行依赖：zetasql-client 及传递依赖，再把 protobuf 的两个包换成 4.29.0（原因见 pom.xml）
if ! ls "$LIB"/zetasql-client-*.jar >/dev/null 2>&1; then
  echo "== 取运行依赖（Maven，隔离配置）" >&2
  MVN=(mvn -s "$DIR/settings.xml" -Dmaven.repo.local="$WORK/m2" -f "$DIR/pom.xml" -B -q)
  "${MVN[@]}" dependency:copy-dependencies -DoutputDirectory="$LIB" -DincludeScope=runtime
  "${MVN[@]}" dependency:copy -Dartifact=com.google.protobuf:protobuf-java:4.29.0 -DoutputDirectory="$LIB"
  "${MVN[@]}" dependency:copy -Dartifact=com.google.protobuf:protobuf-java-util:4.29.0 -DoutputDirectory="$LIB"
  rm -f "$LIB/protobuf-java-3.19.3.jar" "$LIB/protobuf-java-util-3.19.3.jar"
fi

# 2) 两个修补包
if [ ! -f "$JARS/zetasql-shaded-grpc-core-1.43.2.jar" ] || [ ! -f "$JARS/zetasql-shaded-grpc-api-1.43.2.jar" ]; then
  "$DIR/tools/build_patches.sh"
fi

# 3) 本地库：通道包，加当前平台的那一份
fetch "$MIRROR/com/google/zetasql/zetasql-jni-channel/$ZV/zetasql-jni-channel-$ZV.jar" \
      "$NATIVE/zetasql-jni-channel-$ZV.jar"
if [ "$(uname -m)" = "x86_64" ]; then
  RUNJAVA="${X64JAVA:-$(command -v java || true)}"
else
  RUNJAVA="${X64JAVA:-}"
  if [ -z "$RUNJAVA" ]; then
    CAND=$(ls "$WORK"/jdk-x64/*/Contents/Home/bin/java "$WORK"/jdk-x64/*/bin/java 2>/dev/null | head -1 || true)
    [ -n "$CAND" ] && RUNJAVA="$CAND"
  fi
fi
if [ -z "$RUNJAVA" ]; then
  echo "找不到 x86_64 的 java：把一个 x86_64 的 JRE 解压到 $WORK/jdk-x64/ 下，或用 X64JAVA 指定（见文件头）" >&2
  exit 1
fi
if [ "$(uname -s)" = "Darwin" ]; then
  NATIVE_ARTIFACT="zetasql-jni-channel-darwin"
else
  NATIVE_ARTIFACT="zetasql-jni-channel-linux"
fi
fetch "$MIRROR/com/google/zetasql/$NATIVE_ARTIFACT/$ZV/$NATIVE_ARTIFACT-$ZV.jar" \
      "$NATIVE/$NATIVE_ARTIFACT-$ZV.jar"

# 4) 编译裁判。--release 17：运行用的可能是 JRE 17
if [ ! -f "$CLASSES/Judge.class" ] || [ "$DIR/Judge.java" -nt "$CLASSES/Judge.class" ]; then
  echo "== 编译 Judge.java" >&2
  javac --release 17 -proc:none -cp "$LIB/*" -d "$CLASSES" "$DIR/Judge.java"
fi

# 顺序重要：两个修补包必须排在 lib 之前，让补全的 gRPC 类覆盖 zetasql-client 里被裁剪的同名类
CP="$JARS/*:$NATIVE/*:$LIB/*:$CLASSES"

judge() { # judge <输入.json> <结果.json> [--sanity]
  local inp="$1" res="$2" sanity="${3:-}" base raw
  base="$TMP/$(basename "${inp%.json}")"
  raw="$base.raw.jsonl"
  python3 -B "$DIR/mkinput.py" "$inp" "$base.in"
  echo "runtime: $RUNJAVA" >&2
  "$RUNJAVA" -Djava.io.tmpdir="$TMP" -cp "$CP" Judge "$base.in" "$raw"
  python3 -B "$DIR/assemble.py" "$inp" "$raw" "$res" $sanity
}

if [ "$#" -gt 0 ]; then
  if [ "$#" != 2 ]; then echo "用法见文件头：./run.sh 或 ./run.sh <输入.json> <输出.json>" >&2; exit 2; fi
  judge "$1" "$2"
  exit 0
fi

judge "$LIANNU_JUDGE_HOME/inputs/sanity.json" "$LIANNU_JUDGE_WORK/out/bigquery_sanity.json" --sanity
judge "$LIANNU_JUDGE_HOME/inputs/probes_bigquery.json" "$LIANNU_JUDGE_WORK/out/bigquery_official.json"
echo "done: $LIANNU_JUDGE_WORK/out/bigquery_sanity.json $LIANNU_JUDGE_WORK/out/bigquery_official.json"
