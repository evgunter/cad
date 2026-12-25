# cmp.sh fam from to : both trees, then a summary
cd /home/user; f=$1; t=$f.$2
timeout 50 t-main/debug/examples/review_join_order $f $2 $3 > out/$t.m 2>out/$t.me & 
wait $!; r1=$?
timeout 50 t-head/debug/examples/review_join_order $f $2 $3 > out/$t.h 2>out/$t.he; r2=$?
sort -s -t" " -k1,2 out/$t.m -o out/$t.m; sort -s -t" " -k1,2 out/$t.h -o out/$t.h
echo "== $f $2..$3 rc $r1 $r2 lines $(wc -l < out/$t.m) $(wc -l < out/$t.h) kinds: $(awk '{print $3}' out/$t.h | sort | uniq -c | tr '\n' ' ') DIFFS $(diff out/$t.m out/$t.h | grep -c '^>')"
