# usage run.sh seed n [IV]
D=/tmp/selection-form-A; P=$PWD/$(ls -t target/debug/deps/zz_probe-*[0-9a-f] | grep -v "\." | head -1); cd crates/geom-brep
rm -f $D/w_?.txt; [ -n "$3" ] && export IV=1
for k in 0 1 2; do KIND=$k SEED=$1 N=$2 timeout ${T:-120} $P --exact probe --nocapture > $D/w_$k.txt 2>&1 & done; wait
grep -c POSE $D/w_?.txt; grep -h panicked -A2 $D/w_?.txt | head -5; timeout 280 python3 $D/ref.py $D/w_0.txt $D/w_1.txt $D/w_2.txt
