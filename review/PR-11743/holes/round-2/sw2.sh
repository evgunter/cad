# sw2.sh BIN JOBS
cd ~/w; b=$1
for q in 1e-9:g9 1e-9:c9 1e-6:g6 1e-6:c6 1.37e-12:g12 1.37e-12:c12 1e-9:v9 1e-6:v6; do
 e=${q%%:*}; d=${q##*:}; mkdir -p x/$b-$d; for f in $d/[0-9]*.step; do ln -sf ~/w/$f x/$b-$d/; done
 ls x/$b-$d/*.step | CAD_TOLERANCE_EPS=$e xargs -P $2 -I{} timeout 300 ~/bin/$b read {} > $d.$b.tsv 2>/dev/null
 echo "$b $d $(cut -f1 $d.$b.tsv | sort | uniq -c | tr '\n' ' ')" >> sw2.out
done
