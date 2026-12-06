#!/bin/bash
set -x
S=/tmp/claude-0/s/958414697985/scratchpad
cd $S/head
export CARGO_TARGET_DIR=$S/t-head
git checkout -q -- . && git checkout -q c6bc5197a80307095bef4107c01181f21713685e
F='test(/^face_face_touch::/) | test(/^a_coaxial_kiss_along_a_circle::/) | test(/^a_touch_on_a_glued_tangent_line_reads_the_glues_decision::/) | test(/^union_fold_face_face_touch::/)'
# M1: no crescents
cp $S/muts/ops_nocrescent.rs crates/topo/src/boolean/ops.rs
cargo nextest run --cargo-profile dev -p sweep -p editor-core --profile ci --ignore-default-filter --no-fail-fast --success-output never --failure-output never --status-level fail --final-status-level fail -E "$F" > $S/mut-nocrescent.log 2>&1
git checkout -q -- .
# M3: census stops at first cusp finding
cp $S/muts/census_stop.rs crates/topo/src/census.rs
cargo nextest run --cargo-profile dev -p sweep -p editor-core -p topo --profile ci --ignore-default-filter --no-fail-fast --success-output never --failure-output never --status-level fail --final-status-level fail -E "$F | test(/same_solid|cusp|crescent|pinch/)" > $S/mut-censusstop.log 2>&1
git checkout -q -- .
# M2: withhold every face-face record, full default set
cp $S/muts/ops_withholdall.rs crates/topo/src/boolean/ops.rs
cargo nextest run --cargo-profile dev -p topo -p sweep -p editor-core --profile ci --no-fail-fast --success-output never --failure-output never --status-level fail --final-status-level fail > $S/mut-withholdall.log 2>&1
cargo nextest run --cargo-profile dev -p sweep -p editor-core --profile ci --ignore-default-filter --no-fail-fast --success-output never --failure-output never --status-level fail --final-status-level fail -E "$F" > $S/mut-withholdall-slow.log 2>&1
git checkout -q -- .
echo DONE > $S/done-mut
