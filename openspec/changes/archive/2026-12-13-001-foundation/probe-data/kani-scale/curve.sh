#!/opt/homebrew/bin/bash
# 单次测量：curve.sh HARNESS UNWIND
# 输出追加到 /tmp/liannu-audit-main/work-kani/results.csv
export KANI_HOME=/tmp/liannu-audit-main/work-kani/kani-home
export RUSTUP_HOME=/tmp/liannu-audit-main/work-kani/rustup-home2
export PATH=/tmp/liannu-audit-main/work-kani/kani-root/bin:/Users/solvela/.cargo/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin
mkdir -p /tmp/liannu-audit-main/work-kani/logs
h="$1"; u="$2"
log="/tmp/liannu-audit-main/work-kani/logs/$h.u$u.log"
tlog="/tmp/liannu-audit-main/work-kani/logs/$h.u$u.time.log"
cd /tmp/liannu-audit-main/work-kani/toy || exit 9
t0=$(date +%s)
/usr/bin/time -l cargo kani --harness "$h" --unwind "$u" > "$log" 2> "$tlog"
rc=$?
t1=$(date +%s)
rss=$(( $(awk '/maximum resident set size/{v=$1} END{print v+0}' "$tlog") / 1024 ))
status=$(grep -oE "VERIFICATION:- [A-Z]+" "$log" | tail -1)
score=$(grep -oE "[0-9]+ of [0-9]+ failed" "$log" | tail -1)
vars=$(grep -oE "Variables: [0-9]+" "$log" | tail -1 | awk '{print $2+0}')
printf '%s,%s,%s,%s,%s,%s,%s,%s\n' "$h" "$u" "$rc" "$((t1-t0))" "$rss" "${status:-NO-STATUS}" "${score:-none}" "${vars:-0}" >> /tmp/liannu-audit-main/work-kani/results.csv
echo "DONE $h u=$u rc=$rc wall=$((t1-t0))s rss=${rss}KB $status $score"
