#!/bin/bash
# usage: runset.sh tag
set -x
tag=$1
cd /tmp/claude-0/s/958414697985/scratchpad/head
export CARGO_TARGET_DIR=/tmp/claude-0/s/958414697985/scratchpad/t-head
S=/tmp/claude-0/s/958414697985/scratchpad
mkdir -p $S/glog-$tag $S/glogslow-$tag
F='test(/^face_face_touch::/) | test(/^a_coaxial_kiss_along_a_circle::/) | test(/^a_touch_on_a_glued_tangent_line_reads_the_glues_decision::/) | test(/^union_fold_face_face_touch::/) | test(/wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op/)'
if [ "$2" != "slowonly" ]; then
GATE_LOG=$S/glog-$tag PROBE_LOG=$S/probe-$tag.log cargo nextest run --cargo-profile dev -p topo -p sweep -p editor-core --profile ci --no-fail-fast --success-output never --failure-output final --status-level fail --final-status-level fail > $S/run-$tag.log 2>&1
fi
for eps in default 1e-6 1e-12; do
  if [ $eps = default ]; then unset CAD_TOLERANCE_EPS; else export CAD_TOLERANCE_EPS=$eps; fi
  GATE_LOG=$S/glogslow-$tag PROBE_LOG=$S/probe-$tag-$eps.log cargo nextest run --cargo-profile dev -p sweep -p editor-core --profile ci --ignore-default-filter --no-fail-fast --success-output never --failure-output final --status-level fail --final-status-level fail -E "$F | test(/review_crescent_probe/)" > $S/slow-$tag-$eps.log 2>&1
done
echo DONE > $S/done-$tag
