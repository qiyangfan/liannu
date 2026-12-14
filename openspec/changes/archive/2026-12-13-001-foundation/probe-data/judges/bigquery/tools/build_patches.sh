#!/opt/homebrew/bin/bash
# 生成 BigQuery 裁判用的两个修补包，放在 ${LIANNU_JUDGE_WORK}/work-zeta/jars/：
#   zetasql-shaded-grpc-core-1.43.2.jar、zetasql-shaded-grpc-api-1.43.2.jar
#
# 做法（细节与原因见 ../NOTES.md「修补配方」）：
#   1. 把原版 gRPC 1.43.2 的 io.grpc 包整体改写到 com.google.zetasql.io.grpc 下
#      （zetasql-client 打包时就是这么改名的；用 ASM 重映射，不能按字节替换字符串）；
#   2. 再给改写后的 grpc-core 补上 Google 内部分支才有、公开版本没有的几个成员。
#
# 原料用 Maven 取（隔离配置 settings.xml + 独立本地仓库，不碰 ~/.m2），所以需要本机 JDK 与 Maven。
# 用法：tools/build_patches.sh
# 2026-12-13 实测：按这个顺序从原版包重建出来的两个 jar，与跑出 53 条裁定时所用的逐项相同。
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
: "${LIANNU_JUDGE_WORK:=/tmp/liannu-judge-work}"
WORK="$LIANNU_JUDGE_WORK/work-zeta"
SRC="$WORK/patch-src"     # 原料：原版 grpc-core、grpc-api 与 ASM
OUT="$WORK/jars"          # 产物
CLS="$WORK/patch-classes" # 两个工具编译出来的字节码
mkdir -p "$SRC" "$OUT" "$CLS"

if [ ! -f "$SRC/grpc-core-1.43.2.jar" ] || [ ! -f "$SRC/asm-commons-9.6.jar" ]; then
  echo "== 取原料：gRPC 1.43.2 与 ASM 9.6（Maven，隔离配置）" >&2
  mvn -s "$HERE/../settings.xml" -Dmaven.repo.local="$WORK/m2" -f "$HERE/pom.xml" -B -q \
      dependency:copy-dependencies -DoutputDirectory="$SRC" -DincludeGroupIds=io.grpc,org.ow2.asm
fi
ASM="$SRC/asm-9.6.jar:$SRC/asm-tree-9.6.jar:$SRC/asm-commons-9.6.jar"

if [ ! -f "$CLS/Relocate.class" ] || [ ! -f "$CLS/PatchGrpc.class" ] \
   || [ "$HERE/Relocate.java" -nt "$CLS/Relocate.class" ] || [ "$HERE/PatchGrpc.java" -nt "$CLS/PatchGrpc.class" ]; then
  echo "== 编译改包名与打补丁的两个工具" >&2
  javac -cp "$ASM" -d "$CLS" "$HERE/Relocate.java" "$HERE/PatchGrpc.java"
fi

# 顺序重要：先改包名，再补成员（补丁是按改写后的类名写的）；输出不能与输入是同一个文件
echo "== 改包名并打补丁" >&2
java -cp "$ASM:$CLS" Relocate "$SRC/grpc-core-1.43.2.jar" "$WORK/core-relocated.jar"
java -cp "$ASM:$CLS" PatchGrpc "$WORK/core-relocated.jar" "$OUT/zetasql-shaded-grpc-core-1.43.2.jar"
java -cp "$ASM:$CLS" Relocate "$SRC/grpc-api-1.43.2.jar" "$OUT/zetasql-shaded-grpc-api-1.43.2.jar"
echo "done: $OUT/zetasql-shaded-grpc-core-1.43.2.jar $OUT/zetasql-shaded-grpc-api-1.43.2.jar"
