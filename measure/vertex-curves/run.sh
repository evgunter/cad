# usage: run.sh outdir test...
B=${BIN:-$(ls -t /home/user/vc-measure-target/debug/deps/all-* | grep -v "\.d$" | head -1)}
out=$1; shift; mkdir -p $out
cd /home/user/vc-measure/crates/sweep
for t in "$@"; do
  env $CFG TMP_GATE=1 timeout 900 $B --exact --nocapture --test-threads=1 $t > $out/$(echo $t | tr ':' '_').log 2>&1; rc=$?
  f=$out/$(echo $t | tr ':' '_').log
  printf "%s rc=%s E=%s R=%s\n" $t $rc "$(grep -c 'Embedded' $f)" "$(grep -c 'Refused' $f)"
done
