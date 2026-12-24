cd /home/user/ra10699/crates/topo
B=/home/user/ra10699/target/r10699-bin1
for m in allend nofootfoot gap0 nolune unpieced endswap endturn bothon leaveswap noreverse replace; do
 R10699=$m timeout 900 $B across_rows a_brought_tie --skip r10699_conceded --skip r10699_fuzz --test-threads 2 > ../../r10699-m-$m.log 2>&1
 echo "$m: $(grep -E 'FAILED$|^test .* FAILED' ../../r10699-m-$m.log | sed 's/.*across_rows:://; s/ \.\.\..*//' | sort -u | tr '\n' ' ')" >> ../../r10699-mut.log
done
echo finished >> ../../r10699-mut.log
