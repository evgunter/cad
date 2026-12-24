# run.sh <tag> <shapes>  [env...]: four shards of probe_r_shapes
L=/tmp/claude-0/s/830063305417/scratchpad/joined-probe
B=$(grep -o '/root/[^)]*deps/all-[0-9a-f]*' $L/build.log)
cd /root/.local/share/cad-work/dz-joined-3/crates/editor-core
for i in 0 1 2 3; do CAD_PROBE=1 CAD_SHAPES=$2 CAD_SHARD=$i CAD_OF=4 $B --nocapture --test-threads=1 probe_r_shapes > $L/$1.$i.log 2>&1 & done; wait
grep -h "test result\|panicked" $L/$1.?.log
