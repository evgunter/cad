# usage: run.sh tests.txt outdir
cd /home/user/cad-measure
export CARGO_TARGET_DIR=/home/user/bs-measure-target
mkdir -p $2
SW=$(ls -t $CARGO_TARGET_DIR/debug/deps/all-* | grep -v '\.d$' | head -1)
TP=$(ls -t $CARGO_TARGET_DIR/debug/deps/topo-* 2>/dev/null | grep -v '\.d$' | head -1)
while read crate t; do
  [ -z "$t" ] && continue
  if [ $crate = sweep ]; then bin=$SW; dir=crates/sweep; else bin=$TP; dir=crates/topo; fi
  out=$2/$(echo $t | tr ':' '_').log
  s=$(date +%s)
  (cd $dir && TMP_GATE=1 RUST_BACKTRACE=1 timeout ${TMO:-900} $bin --exact --nocapture --test-threads=1 $t > $out 2>&1); rc=$?
  e=$(date +%s)
  printf "%s\t%s\trc=%s\t%ss\n" $crate $t $rc $((e-s)) >> $2/times.tsv
done < $1
echo done > $2/ALLDONE
