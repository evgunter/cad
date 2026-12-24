S=/tmp/claude-0/s/796588781816/scratchpad; export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=/home/user/tgt
for t in rev:07e2b8f295a3a603ddd9e241388128416942de01:probe_nrg rev2:54d6d501f9a:probe_m2; do
 IFS=: read d h o <<< "$t"; cd /home/user/$d && git checkout -q -f -B nrg-$d $h && git clean -fdq crates && cp $S/ex6.rs crates/sweep/examples/rest_ask_review_probe.rs && find crates -name '*.rs' -exec touch {} + && cargo build --release -p sweep --features test-support --example rest_ask_review_probe > $S/$o.log 2>&1 && cp /home/user/tgt/release/examples/rest_ask_review_probe $S/$o && echo "BUILT $o $(git rev-parse --short HEAD)"
 grep -A9 "^error" $S/$o.log | head -40
done
