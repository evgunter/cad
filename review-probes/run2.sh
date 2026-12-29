D=/tmp/claude-0/s/229924427431/scratchpad/t3-review; . $D/env.sh
cargo nextest run --no-run --profile ci -p sweep --test all > $D/sweep_build.log 2>&1 || { grep -A8 "^error" $D/sweep_build.log; exit 1; }
BIN=$(ls -t /home/user/lm-t3-target/debug/deps/all-* | grep -v '\.d$' | head -1); echo "export BIN=$BIN" >> $D/env.sh
for t in zz_small_circles zz_rectangles_and_circles zz_three_sections zz_stars; do timeout 1500 $BIN --nocapture $t > $D/$t.1e-9.log 2>&1; done
