#!/opt/homebrew/bin/bash
# 可续传的下载：每轮最多跑 90 秒，没下完就续传，最多 80 轮；以 curl 的退出码判断是否完整（0 才算完成）。
# 用法：fetch.sh <地址> <输出文件>
set -u
url="$1"; out="$2"
for i in $(seq 1 80); do
  code=$(curl -L -sS -C - -m 90 -o "$out" -w "%{http_code}" "$url" 2>/dev/null); rc=$?
  size=$(stat -f%z "$out" 2>/dev/null || echo 0)
  echo "第 $i 轮 curl退出码=$rc http=$code 已有 $size 字节 $(date +%H:%M:%S)"
  if [ "$rc" = "0" ] || [ "$code" = "416" ]; then echo "完成 $out $size"; exit 0; fi
  [ "$rc" = "33" ] && { echo "服务器不支持续传（HTTP range 不可用）"; exit 2; }
  /bin/sleep 1
done
echo "没下完"; exit 1
