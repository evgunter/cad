# rows.sh <dir> [use]: each emit_union_borders row alone, four at a time
L=/tmp/claude-0/s/830063305417/scratchpad/joined-probe; export D=$L/$1 CAD_PROBE=1; mkdir -p $D
[ -n "$2" ] && export CAD_PROBE_USE=$2
export B=$(grep -o '/root/[^)]*deps/all-[0-9a-f]*' $L/build.log)
cd /root/.local/share/cad-work/dz-joined-3/crates/editor-core
$B --list 2>/dev/null | grep '^emit_union_borders::.*: test$' | sed 's/: test$//' | grep -v probe_r | xargs -P4 -I{} sh -c '$B --exact --nocapture --test-threads=1 {} > $D/$(echo {} | sed "s/.*:://").log 2>&1'
grep -l "test result: ok. 1 passed" $D/*.log | wc -l; grep -L "test result: ok. 1 passed" $D/*.log
