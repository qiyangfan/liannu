#!/opt/homebrew/bin/bash
# 补测：PostgreSQL 与 MySQL 上把几条语义事实测干净（PREPARE 只预编译、不执行）。
# 只起自己新建的临时容器（本机没有对应镜像就跳过那一种），用完即删。标准输出就是证据，存为 server_clean.out。
# 探针与 embedded_clean.py 的 PROBES 是同一批，便于三种内嵌引擎与两种服务器引擎对照。
# 用法：./server_clean.sh
set -u
PGC=liannu-clean-pg-$$; MYC=liannu-clean-my-$$
cleanup() { docker rm -f "$PGC" "$MYC" >/dev/null 2>&1; echo "临时容器已删除"; }
trap cleanup EXIT
docker image inspect pgvector/pgvector:pg18 >/dev/null 2>&1 || { echo "本机没有 pgvector/pgvector:pg18 镜像，跳过 PostgreSQL"; PGC=""; }
docker image inspect mysql:8.4 >/dev/null 2>&1 || { echo "本机没有 mysql:8.4 镜像，跳过 MySQL"; MYC=""; }
[ -n "$PGC" ] && docker run -d --name "$PGC" -e POSTGRES_PASSWORD=x pgvector/pgvector:pg18 >/dev/null
[ -n "$MYC" ] && docker run -d --name "$MYC" -e MYSQL_ROOT_PASSWORD=x -e MYSQL_DATABASE=testdb mysql:8.4 >/dev/null

# MySQL 的就绪探测必须走 TCP：初始化阶段它会先起一个只听本地套接字的临时服务，走套接字会误判成已就绪
okp=0; okm=0
for i in $(seq 1 40); do
  okp=1; okm=1
  [ -n "$PGC" ] && { docker exec "$PGC" pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1 || okp=0; }
  [ -n "$MYC" ] && { docker exec "$MYC" mysql -h127.0.0.1 -uroot -px -e "SELECT 1" >/dev/null 2>&1 || okm=0; }
  [ "$okp" = "1" ] && [ "$okm" = "1" ] && break
  /bin/sleep 2
done
echo "就绪：PostgreSQL=$okp MySQL=$okm（第 $i 次探测）"
[ "$okp" = "1" ] && [ "$okm" = "1" ] || { echo "有数据库没就绪，停"; exit 1; }

if [ -n "$PGC" ]; then
  docker exec "$PGC" psql -U postgres -h 127.0.0.1 -At -c "CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY); INSERT INTO t VALUES (1, 1, 1), (1, 2, 2);" >/dev/null 2>&1
  echo "PostgreSQL $(docker exec "$PGC" psql -U postgres -h 127.0.0.1 -At -c 'SHOW server_version' 2>/dev/null | tr -d '\r')"
fi
STRICT=""; LOOSE=""
if [ -n "$MYC" ]; then
  docker exec "$MYC" mysql -h127.0.0.1 -uroot -px testdb -e "CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY); INSERT INTO t VALUES (1, 1, 1), (1, 2, 2);" >/dev/null 2>&1
  MYVER=$(docker exec "$MYC" mysql -h127.0.0.1 -uroot -px -N -e 'SELECT VERSION()' 2>/dev/null | tr -d '\r')
  STRICT=$(docker exec "$MYC" mysql -h127.0.0.1 -uroot -px -N -e 'SELECT @@sql_mode' 2>/dev/null | tr -d '\r' | tail -1)
  LOOSE=${STRICT/ONLY_FULL_GROUP_BY,/}
  echo "MySQL $MYVER；严格 sql_mode=$STRICT；宽松 sql_mode=$LOOSE"
fi

run_pg() {
  [ -n "$PGC" ] || return
  r=$(docker exec "$PGC" psql -U postgres -h 127.0.0.1 -At -c "PREPARE q AS $1" 2>&1 | grep -E "^(PREPARE|ERROR)" | head -1 | cut -c1-110)
  printf "   PostgreSQL | %s\n" "${r:-接受}"
}
run_my() {
  [ -n "$MYC" ] || return
  r=$(docker exec "$MYC" mysql -h127.0.0.1 -uroot -px -N testdb -e "SET SESSION sql_mode='$3'; PREPARE q FROM '$2'" 2>&1 \
      | grep -vE "Using a password" | head -1 | cut -c1-110)
  printf "   %-11s| %s\n" "$1" "${r:-接受}"
}
while IFS='|' read -r name sql; do
  [ -z "$name" ] && continue
  echo "$name"
  run_pg "$sql"
  run_my "MySQL 严格" "$sql" "$STRICT"
  run_my "MySQL 宽松" "$sql" "$LOOSE"
done <<'PROBES'
A 无分组、HAVING 里只有聚合、选择列表也只有聚合|SELECT count(*) FROM t HAVING count(*) > 1
B 有分组、HAVING 里只有聚合（对照）|SELECT x, count(*) FROM t GROUP BY x HAVING count(*) > 1
C ORDER BY 序号越界|SELECT x FROM t ORDER BY 3
D GROUP BY 序号越界|SELECT x FROM t GROUP BY 3
E GROUP BY 序号在范围内|SELECT x, y FROM t GROUP BY 1
F 无分组、HAVING 里是非聚合列|SELECT x FROM t HAVING x > 1
G DISTINCT 后按不在选择列表里的列排序|SELECT DISTINCT x FROM t ORDER BY y
H WHERE 里用输出别名|SELECT x + 1 AS z FROM t WHERE z > 1
I HAVING 里用输出别名|SELECT x, count(*) AS n FROM t GROUP BY x HAVING n > 1
J GROUP BY 里用输出别名|SELECT x + 1 AS z FROM t GROUP BY z
K 名字两义时分组按输入列|SELECT x AS y, y AS y FROM t GROUP BY y
K2 名字与唯一的输入列同名时分组按谁|SELECT x AS y FROM t GROUP BY y
L 选择列表有未分组的列|SELECT x, y FROM t GROUP BY x
M 主键函数依赖|SELECT pk, x FROM t GROUP BY pk
PROBES
