cd ~/.local/share/cad-work/r1
# each named test alone under each mutant; a red list per mutant
for m in none "$@"; do
 R1M=$m timeout 1500 xargs -a names2.txt -P 2 -n 12 timeout 600 bin2/gb --exact --test-threads 1 2>/dev/null | grep -E "\.\.\. FAILED|^test result" > out/mut-$m.txt
 echo "$m red: $(grep -c '\.\.\. FAILED' out/mut-$m.txt) chunks $(grep -c 'test result' out/mut-$m.txt)"; grep FAILED out/mut-$m.txt | grep '^test ssi\|^test pair\|^test pcurve'
done
