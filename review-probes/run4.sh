D=/tmp/claude-0/s/229924427431/scratchpad/t3-review; . $D/env.sh
cargo nextest run --no-run --profile ci -p geom-brep --lib > $D/walk_build.log 2>&1
G=$(ls -t /home/user/lm-t3-target/debug/deps/geom_brep-* | grep -v '\.' | head -1)
$G --nocapture tests::zz_ > $D/walks2_1e-9.log 2>&1
CAD_TOLERANCE_EPS=1e-6 $G --nocapture tests::zz_ > $D/walks2_1e-6.log 2>&1
CAD_TOLERANCE_EPS=1.37e-12 $G --nocapture tests::zz_ > $D/walks2_1.37e-12.log 2>&1
for m in "" novtxguard; do T3_MUT=$m $G a_creases_faces a_sign_that_jumps >> $D/geom_new_rows.log 2>&1; done
cargo nextest run --no-run --profile ci -p topo > $D/topo_build.log 2>&1
