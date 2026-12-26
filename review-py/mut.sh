#!/bin/bash
# name file old new ; one planted fault at a time, always restored
cd /home/user/cad; export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2
run(){ name=$1; f=$2; shift 2
 python3 - "$f" "$@" <<'P' || { echo "$name: NOT PLANTED"; return; }
import sys
f,o,n=sys.argv[1:4]; t=open(f).read()
i=int(sys.argv[4]) if len(sys.argv)>4 else 0
start=t.index(sys.argv[5]) if len(sys.argv)>5 else 0
assert o in t[start:]; k=start+t[start:].index(o); open(f,'w').write(t[:k]+n+t[k+len(o):])
P
 cargo test -p editor-core --no-run --test probe > /home/user/rv/logs/m-$name.build 2>&1
 if [ $? != 0 ]; then echo "$name: DID NOT BUILD"; else
 timeout 300 target/debug/deps/probe-5515e39f615c809d a_document_sweeps_along_a_screw --skip the_coincidence_walk > /home/user/rv/logs/m-$name.run 2>&1
 echo "$name: $(grep '^test result' /home/user/rv/logs/m-$name.run) $(grep 'FAILED$' /home/user/rv/logs/m-$name.run | sed 's/.*screw:://;s/ \.\.\..*//' | tr '\n' ' ')"; fi
 git checkout -q -- "$f"; }
S=crates/editor-core/src
run none $S/eval/mod.rs "// The form of the motion" "// The form of a motion"
run key_around_as_beside $S/eval/mod.rs "ScrewStance::Around { .. } => 2" "ScrewStance::Around { .. } => 1"
run key_across_as_beside $S/eval/mod.rs "ScrewStance::Across { .. } => 3" "ScrewStance::Across { .. } => 1"
run caps_swapped $S/names/emit_sweep.rs "[(CapEnd::End, built.top), (CapEnd::Start, built.bottom)]" "[(CapEnd::Start, built.top), (CapEnd::End, built.bottom)]" 0 "fn name_screw_sweep"
run across_xy $S/eval/wire.rs "slot_scalar(vals, SlotId::AcrossX)" "slot_scalar(vals, SlotId::AcrossY)"
run segments_dropped $S/eval/wire.rs "Some((at, pieces.edge(at.loop_index, at.segment)?))" "None::<(sweep::LoopSegment, crate::names::ProfileEdgeRef)>.filter(|_| pieces.edge(at.loop_index, at.segment).is_some())"
run outline_ellipse_leg $S/eval/anchor.rs "vertices: vec![legs.iter().map(ProfileEdgeRef::start).collect()]" "vertices: vec![legs.iter().rev().map(ProfileEdgeRef::start).collect()]"
run path_line_gone $S/eval/wire/pose.rs "Some(Node::Profile(p) | Node::Path(p)) =>" "Some(Node::Profile(p)) =>"
run path_line_reversed $S/eval/anchor.rs "(leg.from, leg.to - leg.from)" "(leg.to, leg.from - leg.to)"
run joint_vertex_foot $S/names/emit_sweep.rs "foot(joint, first, cap)" "foot(seam, first, cap)"
run edit_scope $S/edit.rs "if let Some(axis) = held.turned_line_mut()" "if let Some(axis) = held.turned_line_mut().filter(|_| false)"
echo done
