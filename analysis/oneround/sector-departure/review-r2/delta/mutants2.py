#!/usr/bin/env python3
"""Review r2 delta mutants on 200d80338f: apply one by name in the worktree given."""
import sys
root, name = sys.argv[1], sys.argv[2]
def sub(path, old, new):
    p = f"{root}/{path}"; s = open(p).read()
    assert s.count(old) == 1, (name, path, old[:70], s.count(old))
    open(p, "w").write(s.replace(old, new))
EXT="crates/geom-brep/src/extent.rs"; SS="crates/geom-brep/src/sector_shape.rs"
COR="crates/topo/src/star/corner.rs"; VAL="crates/topo/src/validate.rs"
COV="crates/topo/src/cover.rs"; PF="crates/topo/src/splitting/parallel_face.rs"
RU="crates/topo/src/splitting/rules.rs"
if name == "gap_wedge":      # the census's placed side carries no gap
    sub(VAL, "            gap: reach.gap(),\n        }\n    }\n\n    /// The side's length as bounds", "            gap: { let _ = reach.gap(); None },\n        }\n    }\n\n    /// The side's length as bounds")
elif name == "gap_half":     # the gap on one side only
    sub(EXT, "decide_reported(names.0, Margin::of(m - g), band)?,", "decide_reported(names.0, Margin::of(m), band)?,")
elif name == "halves_swap":  # each half given the other's reach
    sub(COV, "        piece_reach(carrier, (t, t1), (p, at_t1), p),\n        piece_reach(carrier, (t, t0), (p, at_t0), p),", "        piece_reach(carrier, (t, t0), (p, at_t0), p),\n        piece_reach(carrier, (t, t1), (p, at_t1), p),")
elif name == "middle_lever": # the census middle at one side's reach, not the harmonic mean
    sub(VAL, "Margin::levered(x * chord * b / (a + b), la)", "{ let _ = (a, b); Margin::levered(x * chord, la) }")
elif name == "wedge_eager":  # the wedge reads both sides before the turn
    sub(VAL, "    match read(names.turn(), a, b)? {\n        // Under a half turn: inside both bounds.", "    let (after_a, before_b) = (Ok::<bool, Indeterminate>(after_a?), Ok::<bool, Indeterminate>(before_b?));\n    match read(names.turn(), a, b)? {\n        // Under a half turn: inside both bounds.")
elif name == "no_placed_at":
    sub(COR, "AimReach::Edge(r) => AimReach::Edge(r.placed_at(at)),", "AimReach::Edge(r) => AimReach::Edge({ let _ = at; r }),")
elif name == "of_one_nogap":
    sub(SS, "            underflowed: reach.underflowed(),\n            gap: reach.gap(),", "            underflowed: reach.underflowed(),\n            gap: { let _ = reach.gap(); None },")
elif name == "sib_swap":     # the sibling's face door: the two reaches swapped
    sub(PF, "let upper = match at(reach.above)? {", "let upper = match at(reach.below)? {")
    sub(PF, "    match at(reach.below)? {\n        NormalAlignment::Oblique(sine)", "    match at(reach.above)? {\n        NormalAlignment::Oblique(sine)")
elif name == "sib_apex_lever":  # the sibling's apex reading at the session box
    sub(RU, "            bound.support().lever(),", "            { let _ = bound.support(); geom_core::Lever::session_box() },")
elif name == "corner_arm_seam": # the sector's arm built of the seam's levers' source: own's reach alone
    sub(SS, "            bounds: a.min(b),", "            bounds: { let _ = b; a },")
else:
    raise SystemExit(f"unknown mutant {name}")
