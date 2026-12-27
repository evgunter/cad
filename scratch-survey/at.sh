# at.sh REV: build the probe at REV and run the five cases at 1e-6 and 1e-9
S=/tmp/claude-0/s/769622206662/scratchpad; r=$1; export CARGO_TARGET_DIR=/home/user/pipe-bends-target CARGO_BUILD_JOBS=4
cd $S/pr; if [ ! -s $S/s6/at-$r.bin ]; then git checkout -q -f --detach $r || exit 1
cp $S/probe.rs crates/step-import/tests/survey_round_trips.rs; grep -q survey_round_trips crates/step-import/tests/all.rs || printf '#[path = "survey_round_trips.rs"]\nmod survey_round_trips;\n' >> crates/step-import/tests/all.rs
find crates interval-transcendentals -name '*.rs' -exec touch {} +
cargo test --release -p step-import --test all --no-run > $S/s6/at.build 2>&1 || { echo "$r BUILD FAILED"; grep -A6 "^error" $S/s6/at.build | head -30; exit 1; }
cp $(sed -n 's/.*(\(.*\/all-[0-9a-f]*\)).*/\1/p' $S/s6/at.build) $S/s6/at-$r.bin; fi
cd crates/step-import
for e in ${EPS:-1e-6 1e-9}; do for c in ${CASES:-1:hole-blend:45 1:pair-sweep:49 1:pair-sweep:50 2:pair:4 2:pair-sweep:16}; do IFS=: read s f i <<< $c; n=60; [ $s = 2 ] && n=40
echo "$r $e $c $(CAD_TOLERANCE_EPS=$e SURVEY_N=$n SURVEY_SEED=$s SURVEY_FAMILY=$f SURVEY_ONLY=$i SURVEY_RAW=1 $S/s6/at-$r.bin survey_round_trips --ignored --nocapture 2>/dev/null | grep -P "^ROW\t$f\t" | awk -F'\t' '{print $4"="$5}' | tr '\n' ' ')"; done; done
