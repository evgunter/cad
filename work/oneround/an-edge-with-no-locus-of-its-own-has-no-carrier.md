---
id: an-edge-with-no-locus-of-its-own-has-no-carrier
kind: unit
title: An edge with no locus of its own is the carrier-less entry: null joints and unwritten self-loops leave the placeholder circle, which is retired
status: parked
opened: 2026-12-05
priority: P1
cost: H
blocked_on: [8277]
refs: [7272, 7140]
design: true
---


**Found by** `oneround/box-certify-ask` (PR 7272) in its last step, 2026-12-05: with certification asking the session box of every edge, a body wholly inside the box refuses to build when a joined vertex is within 2 m of the box's +x face or 1 m of a ±y face. The edge refused is a construction placeholder, `EdgeCurveSpec::self_loop_circle_at(p)` (`crates/geom-brep/src/certify.rs`): a unit circle through `p`, centre `p + x̂`, axis `ẑ`, certified like any edge. Witness: mesh's `split_rulings::a_split_beside_a_large_cones_rim_end_meshes` (a full revolve's cone, rim vertex at (1000, 0, 0)).

**The question is with Ev as PR 8277**, weighed by two designers who agree at the first report (`docs/DESIGN-FORK-LOG.md`, row 8277): one concept, an edge with no geometry of its own, has two representations (the carrier-less `topo::CurveGeom::NullScaffold`, and the certified placeholder circle), and the second states a region the edge does not occupy. The recommended final state: every such edge is the carrier-less entry; a joint between two vertices at one point asks that they hold the same point exactly; the circle and the readers that recognise it by shape go; the box clause is unchanged.

**The ground is not this program's alone**: `topo`'s Euler doors and `fuse` (TOPO), `sweep`'s full revolve (LATHE) and blend surgery (BAND), the split's lone sites. It is filed here because PR 7272 waits on it; it is re-homed if a program on that ground takes it.

**What the unit converts** (production mints, by the designers' reading; the measurement lane `oneround/null-joint-probe` is confirming each): `sweep/src/revolve/full.rs` (three null joints), `sweep/src/blend/surgery.rs` (two lone trims), `topo/src/fuse.rs`, `topo/src/euler.rs`'s `NewCurve::spec` (`Chord` at a one-vertex site), `topo/src/splitting/reassembly.rs`; and the readers that go: `chord_join::lone_site_placeholder`, the circle arm in `splitting/containment.rs`, `fate::along_spec`, `chord_join::closed_edge_spec`.

**Open inside the final state, for the spec:** the blend's lone trim (its real trim circle at the mint, or carrier-less until described); the chord sugar at a one-vertex site (a null self-loop, or a refusal as for two coincident vertices); the entry's name (it would cover a self-loop whose final curve has positive length); one door for the joint (`fuse` is `pub(crate)` and the revolve spells it by hand three times).

**Defects found off the question, by reading only:** the docs of `zip.rs`, `fuse.rs` and the constructor say the placeholder's endpoint pin requires the joined vertices to be bitwise coincident, where the pin is a band read and the circle's start is `(p + x̂) − x̂`; the chord sugar at a one-vertex site lays a unit circle along the world x axis, so its result is not carried by an isometry of its input.
