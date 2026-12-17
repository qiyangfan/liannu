#!/opt/homebrew/bin/bash

# 路径可配：LIANNU_JUDGE_HOME 是本目录（inputs/ 在这里），LIANNU_JUDGE_WORK 是放下载物与中间产物的目录
LIANNU_JUDGE_HOME="$(cd "$(dirname "$0")/.." && pwd)"
: "${LIANNU_JUDGE_WORK:=/tmp/liannu-judge-work}"
export LIANNU_JUDGE_HOME LIANNU_JUDGE_WORK
mkdir -p "$LIANNU_JUDGE_WORK/out"
# 一键运行：Spark 官方解析器裁判（liannu 审计，Spark 4.3.0）
# 用法: ./run.sh            # 拉依赖(若无) + 跑自检 + 跑 53 条探针
#       ./run.sh judge      # 跳过依赖检查，只重跑自检 + 探针
# 前置：Java 21+、Maven 3.9+（本机经 mise shim 调用）、python3、curl
set -euo pipefail

JDIR="$(cd "$(dirname "$0")" && pwd)"
BASE=${LIANNU_JUDGE_WORK}
WORK=$BASE/work-spark
JARS=$WORK/jars
M2=$WORK/m2
SCRATCH=$WORK/tmp

mkdir -p "$JARS" "$M2" "$SCRATCH"

# 1) 依赖 jar。两步：
#    (a) mvn dependency:tree 生成 runtime 依赖清单（Maven 全程用本目录隔离 settings.xml
#        = 阿里云镜像 + -Dmaven.repo.local 隔离本地仓库，绝不触碰用户默认 ~/.m2）；
#    (b) fetch_jars.py 并发（12 连接）从阿里云镜像抓 jar 到 $JARS。
#    说明：曾试过 mvn dependency:copy-dependencies 串行下载，单连接只有 ~50-100KB/s、
#    300MB 级依赖要 40+ 分钟，等不起；并发抓取同口径清单 8 分钟左右完成，两者坐标一致。
download_deps() {
  echo "== [1/3] build dependency list (mvn dependency:tree)"
  MAVEN_OPTS="-Djava.io.tmpdir=$SCRATCH -XX:-UsePerfData" \
  mvn -s "$JDIR/settings.xml" \
      -Dmaven.repo.local="$M2" \
      -f "$JDIR/pom.xml" \
      -B \
      -DincludeScope=runtime \
      dependency:tree > "$WORK/mvn-tree.log" 2>&1
  echo "== [1/3] fetch jars in parallel"
  PYTHONDONTWRITEBYTECODE=1 python3 -B "$JDIR/fetch_jars.py" 2>&1 | tee "$WORK/fetch.log"
}

if [ ! -f "$JARS/spark-sql_2.13-4.3.0.jar" ] || [ "${1:-all}" = "all" ]; then
  download_deps
fi

# custom 模式（judge_java.py 协议包装器专用）：数组输入 [{idx,tag,sql},...] 转 TSV
# 交裁判，输出同长度数组；依赖不在场时先补齐。晋升说明：立项 run.sh 无此模式，
# 其余步骤与立项实现逐字一致（判定本体 Judge.java 未改）。
if [ "${1:-}" = "custom" ]; then
  [ "$#" = "3" ] || { echo "custom 需要 <输入.json> <输出.json>" >&2; exit 2; }
  [ -f "$JARS/spark-sql_2.13-4.3.0.jar" ] || download_deps
  TSV="$SCRATCH/custom.tsv"
  PYTHONDONTWRITEBYTECODE=1 python3 -B "$JDIR/to_tsv.py" "$2" - "$TSV"
  cd "$SCRATCH"
  java -Xmx2g -Djava.io.tmpdir="$SCRATCH" -XX:-UsePerfData \
       -Dliannu.warehouse="$SCRATCH/warehouse" \
       -cp "$JARS/*" "$JDIR/Judge.java" "$TSV" "$3"
  echo "custom done: $3"
  exit 0
fi

# 2) 转换输入为 TSV（脚本与下载来的 jar 分离；中间产物全部落在允许写入的 work-spark）
echo "== [2/3] convert inputs to TSV"
export PYTHONDONTWRITEBYTECODE=1
python3 -B "$JDIR/to_tsv.py" "$LIANNU_JUDGE_HOME/inputs/sanity.json" spark "$SCRATCH/sanity.tsv"
python3 -B "$JDIR/to_tsv.py" "$LIANNU_JUDGE_HOME/inputs/probes_spark.json" - "$SCRATCH/probes.tsv"

# 3) 裁判运行（java 单文件源码启动；只解析不执行；工作目录落在允许写入的目录）
echo "== [3/3] run judge"
cd "$SCRATCH"
JFLAGS=(-Xmx2g -Djava.io.tmpdir="$SCRATCH" -XX:-UsePerfData -Dliannu.warehouse="$SCRATCH/warehouse")
java "${JFLAGS[@]}" -cp "$JARS/*" "$JDIR/Judge.java" "$SCRATCH/sanity.tsv" "$BASE/out/spark_sanity.json"
java "${JFLAGS[@]}" -cp "$JARS/*" "$JDIR/Judge.java" "$SCRATCH/probes.tsv" "$BASE/out/spark_official.json"

echo "done: $BASE/out/spark_sanity.json $BASE/out/spark_official.json"
