# shards.sh <tag> <shapes> <of>: every shard, four at a time
L=/tmp/claude-0/s/830063305417/scratchpad/joined-probe
export B=$(grep -o '/root/[^)]*deps/all-[0-9a-f]*' $L/build.log) CAD_PROBE=1 CAD_SHAPES=$2 CAD_OF=$3 T=$L/$1
cd /root/.local/share/cad-work/dz-joined-3/crates/editor-core
seq ${4:-0} ${5:-$(($3-1))} | xargs -P4 -I{} sh -c 'CAD_SHARD={} $B --nocapture --test-threads=1 probe_r_shapes > $T.{}.log 2>&1'
grep -hc "1 passed" $T.*.log | sort | uniq -c; grep -h panicked -A2 $T.*.log | head
