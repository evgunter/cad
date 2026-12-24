#!/bin/sh
# run.sh <release|noassert> <seconds> <mode...>: appends JSON lines.
# One run at a time (flock), so no two measurements share the cores.
prof=$1; lim=$2; shift 2
here=$(cd "$(dirname "$0")" && pwd)
bin=${BIN:-${TARGET:-/home/user/probe-target}/$prof/thread-scale}
out=$here/results/${OUT:-$prof}.jsonl
exec 9>/tmp/thread-scale.lock; flock 9
s=$(date +%s)
timeout "$lim" "$bin" "$@" 2>/tmp/thread-scale.err >/tmp/thread-scale.out
rc=$?
cat /tmp/thread-scale.out >> "$out"
[ $rc -ne 0 ] && printf '{"args":"%s","exit":%s,"after_s":%s,"stderr":"%s"}\n' "$*" $rc $(( $(date +%s)-s )) "$(head -c 1500 /tmp/thread-scale.err | tr '\n"\\' "  ''/")" | tee -a "$out"
cat /tmp/thread-scale.out
