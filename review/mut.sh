cd /root/.local/share/cad-work/ovoid/rev-n6
for m in 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 20 21; do
 N6_MUT=$m timeout 900 ../rev-n6-tmp/head_t curve_pair:: --skip review_n6 --test-threads 2 > ../rev-n6-tmp/m$m.out 2>&1
 echo "mutant $m: $(grep 'test result' ../rev-n6-tmp/m$m.out | cut -c1-70)"; grep "FAILED" ../rev-n6-tmp/m$m.out | grep "^test curve" | sed 's/test curve_pair:://' | head -14
done
