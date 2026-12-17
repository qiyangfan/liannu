#!/usr/bin/env python3
"""MySQL 官方裁判（judge-adapters 协议适配器；002 任务 3.4）。

自行起一个用完即删的官方镜像容器（liannu-judge-mysql，本机 127.0.0.1:33061），对每条
输入只做 PREPARE（预编译，不执行）；只有错误码 1064 算语法错误——表不存在（1146）、
列不存在（1054）、不支持预编译（1295）等都说明语法成立。

用法：.venv 的 python3 -I judge_mysql.py mysql < 输入 > 输出
版本：mysql:8.4 镜像（立项裁定 8.4.13 同线）。需要 Docker 与 .venv 里的 pymysql。
"""

import json
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import protocol

CONTAINER = "liannu-judge-mysql"
PORT = 33061
IMAGE = "mysql:8.4"
CONNECT = dict(host="127.0.0.1", port=PORT, user="root", password="judge", database="judge")


def docker(*args):
    return subprocess.run(["docker", *args], check=True, capture_output=True, text=True)


def wait_ready():
    import pymysql

    last = None
    for _ in range(90):
        try:
            conn = pymysql.connect(**CONNECT, autocommit=True, connect_timeout=3)
            with conn.cursor() as c:
                c.execute("SELECT VERSION()")
                return conn, c.fetchone()[0]
        except Exception as e:  # noqa: BLE001 — 镜像初始化期的连接失败照常重试
            last = e
            time.sleep(2)
    raise SystemExit(f"MySQL 容器没在预期时间内就绪: {last}")


def main(argv):
    import pymysql

    if len(argv) != 2 or argv[1] != "mysql":
        print("usage: judge_mysql.py mysql", file=sys.stderr)
        return 2
    docker("rm", "-f", CONTAINER)
    docker("run", "-d", "--name", CONTAINER, "-p", f"127.0.0.1:{PORT}:3306",
           "-e", "MYSQL_ROOT_PASSWORD=judge", "-e", "MYSQL_DATABASE=judge", IMAGE)
    conn, version = wait_ready()
    try:
        def judge(sql):
            with conn.cursor() as c:
                try:
                    c.execute("PREPARE lj FROM %s", (sql,))
                    c.execute("DEALLOCATE PREPARE lj")
                    return "valid", ""
                except pymysql.err.MySQLError as e:
                    code = e.args[0]
                    # 预编译失败的语句没有句柄可释放；释放失败不算错误
                    try:
                        c.execute("DEALLOCATE PREPARE lj")
                    except pymysql.err.MySQLError:
                        pass
                    if code == 1064:
                        return "invalid", f"mysql error {code}"
                    return "valid", f"mysql error {code} (not a syntax error)"

        protocol.serve(judge)
    finally:
        conn.close()
        docker("rm", "-f", CONTAINER)
    print(f"mysql {version}: done", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
