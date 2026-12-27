# $1 binary, $2 out dir
S=/tmp/claude-0/s/407646033564/scratchpad; cd $2; rm -f one-*.txt
c(){ timeout 100 $1 one "$3" $4 $5 ${@:6} > one-$2.txt 2>&1; [ $? = 124 ] && echo "TIMEOUT 100 s" >> one-$2.txt; }
export -f c; export RAYON_NUM_THREADS=1
{
i=0
for d in 0.3 0.1 0.05 0.03 0.01 0.003 0.001; do lo=$(python3 -c "print(3-$d)"); i=$((i+1)); echo "m6step-$d 3:0,3:0.5,$lo:0.5,$lo:1,3:1 1 1.2 1e-3 3e-4 1e-4 1e-5"; done
for d in 1 0.3 0.1 0.03; do lo=$(python3 -c "print(50-$d)"); echo "d100step-$d 50:0,50:0.5,$lo:0.5,$lo:1,50:1 2 1.2 1e-3 3e-4 1e-4"; done
for x in 0.1 0.01 0.001; do echo "m6crest-$x 3:0,3:$x,2.4:0.5,3:1 1 1.2 1e-3 1e-4"; done
for d in 0.3 0.1 0.03; do lo=$(python3 -c "print(3-$d)"); echo "m6vee-$d 3:0,$lo:0.5,3:1 1 1.2 1e-3 3e-4 1e-4"; lo5=$(python3 -c "print(50-$d)"); echo "d100vee-$d 50:0,$lo5:0.5,50:1 2 1.2 1e-3 3e-4 1e-4"; done
} | xargs -P 3 -L 1 bash -c 'c '$1' $0 "$@"'
for f in one-*.txt; do echo "== $f"; grep -v '^==' $f | cut -d'|' -f2-5,7- | cut -c1-210; done
