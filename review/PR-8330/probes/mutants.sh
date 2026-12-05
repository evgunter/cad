#!/bin/bash
cd /home/user/cad
export CARGO_TARGET_DIR=/home/user/review-target
FILTER='test(/one_record|glued_pair|merge_faces|a_verdict_moves|face_face_touch|hundred_deep|wedge_flush|carrier_pair|glue|review_census|holdings|merge_coplanar|a_set_|slab|two_footed/)'
mut() { # name file old new
  python3 - "$2" "$3" "$4" <<'PY'
import sys
p,o,n=sys.argv[1:]
s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
}
run() {
  name=$1
  cargo nextest run -p topo --profile ci --no-fail-fast --no-capture -E "$FILTER" > /home/user/review-scratch/mut/$name.log 2>&1
  echo "$name exit $?" >> /home/user/review-scratch/mut/summary.txt
  git checkout -- crates/topo/src
}
mut Mk1 crates/topo/src/boolean/glue.rs "let closure = crate::one_record::moved_closure(body, &moving);" "let closure: BTreeSet<FaceKey> = moving.iter().copied().collect();"
run Mk1
mut Mk2 crates/topo/src/boolean/ops.rs "let charts_agree = !(subtracts && crate::revert::turns_chart(description));" "let charts_agree = { let _ = (subtracts, description); true };"
run Mk2
mut Mk3 crates/topo/src/one_record.rs "let held = first_held(candidates, |&(kept, witness)| {" "let held = first_held(candidates.into_iter().rev(), |&(kept, witness)| {"
run Mk3
mut Mk6 crates/topo/src/record_reading.rs "let region = face_ball(m, fm, band).ok_or(RuledOut::Undecided)?;" "let region = face_ball(k, fk, band).ok_or(RuledOut::Undecided)?;"
run Mk6
# baseline of the same filter, unmutated
cargo nextest run -p topo --profile ci --no-fail-fast --no-capture -E "$FILTER" > /home/user/review-scratch/mut/base.log 2>&1
echo "unmutated exit $?" >> /home/user/review-scratch/mut/summary.txt
echo DONE >> /home/user/review-scratch/mut/summary.txt
