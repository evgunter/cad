cd ~/.local/share/cad-work/r1/h2/crates/sweep
for m in none e1_never e1_noaccount e1_tubes e2_unproved e2_never e3_first e4_window e4_short; do
 echo "== $m: $(grep few_spans ../../../sall.txt | R1M=$m xargs -P 4 -n 1 timeout 280 ../../../bin2/sw --exact 2>/dev/null | grep -E '^test .*FAILED' | sed 's/.*:://' | tr '\n' ' ')"
done
