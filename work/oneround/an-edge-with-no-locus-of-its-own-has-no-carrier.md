---
id: an-edge-with-no-locus-of-its-own-has-no-carrier
kind: unit
title: An edge with no locus of its own is the carrier-less entry: null joints and unwritten self-loops leave the placeholder circle, which is retired
status: closed
opened: 2026-12-05
priority: P1
cost: H
refs: [8277, 7272, 7140]
closed: 2026-12-18
pr: 9413
---


**Found by** `oneround/box-certify-ask` (PR 7272) in its last step, 2026-12-05: with certification asking the session box of every edge, a body wholly inside the box refuses to build when a joined vertex is within 2 m of the box's +x face or 1 m of a ±y face. The edge refused is a construction placeholder, `EdgeCurveSpec::self_loop_circle_at(p)` (`crates/geom-brep/src/certify.rs`): a unit circle through `p`, centre `p + x̂`, axis `ẑ`, certified like any edge. Witness: mesh's `split_rulings::a_split_beside_a_large_cones_rim_end_meshes` (a full revolve's cone, rim vertex at (1000, 0, 0)).

**The question is with Ev as PR 8277**, weighed by two designers who agree after a measurement and two rounds (`docs/DESIGN-FORK-LOG.md`, row 8277). One concept, an edge with no geometry of its own, has two representations (the carrier-less `topo::CurveGeom::NullScaffold`, and the certified placeholder circle), and the second states a region the edge does not occupy. The recommended final state:

- the circle and the readers that recognise it by shape go; every edge with no locus is the carrier-less entry; the box clause is unchanged;
- a **null joint** (`mef`/`mekr` null forms, as `mev_null`) sits on one `PointKey`, refused typed across two, and its kill moves nothing (what `kev`'s docs assume today becomes what the mint checked);
- two vertices on two `PointKey`s are joined by a **move**: the distance between the two stored points decided in the band (zero joins, apart refuses typed, in band escalates), one vertex rebound onto the other's key, and every edge ending at it certified again (`certify_rebased_run` over its fan), a refusal leaving the body untouched. `fuse` makes the move first, then the null joint. No read of "same bits" anywhere (retired: `scripts/gates/bit-identity-consumer.sh`; Ev on PR 3156);
- the full revolve shares the key where it copies the point; the blend states its real closed trim circle at the mint; the chord sugar at a one-vertex site, and `step-import`'s 437 self-loops through it, are carrier-less until described.

**Measured** (`analysis/oneround/null-joint/report.md` on `oneround/null-joint-probe` at `0eef3ca8c2`): `fuse`'s joined pairs differ in a bit 192 times of 53,232 (three fixtures up to 0.99999 of the tolerance apart); the revolve's never (13,192); the placeholder's endpoint pin is a band read; `kev_describing` re-certifies the merged fan only because the killed edge is `Certified` (`kev_merge_moves` is false for `NullScaffold`), so `fuse` on today's carrier-less entry with the kill unchanged would move 192 fans unasked; ten site-row walks certified chart images on the placeholder and about 1,077 failed on it and dropped rows.

**The ground is not this program's alone**: `topo`'s Euler doors and `fuse` (TOPO), `sweep`'s full revolve (LATHE) and blend surgery (BAND), the split's lone sites. It is filed here because PR 7272 waits on it; it is re-homed if a program on that ground takes it.

**What the unit converts** (production mints, confirmed by the measurement): `sweep/src/revolve/full.rs` (three null joints), `sweep/src/blend/surgery.rs` (two lone trims: `mef_trim`'s one-foot arm, `lone_host_trim`), `topo/src/fuse.rs`, `topo/src/euler.rs`'s `NewCurve::spec` (`Chord` at a one-vertex site), `topo/src/splitting/reassembly.rs`; and the readers that go: `chord_join::lone_site_placeholder`, the circle arm in `splitting/containment.rs`, `fate::along_spec`, `chord_join::closed_edge_spec`. The "bitwise coincident … never zips approximately" sentences in `zip.rs`, `fuse.rs` and `certify.rs` are replaced, not made true.

**Measured before the cut** (`analysis/oneround/null-joint/report-2.md` on `oneround/null-joint-probe` at `870903763`; the `ci` sets of topo and sweep at three ε, five more crates at 1e-9): nothing that builds today refuses or escalates under the state.

- **The distance read against today's pins:** the same-point door is `boolean/ops.rs`'s `vertices_meet` read (`k_stats::decide_magnitude_reported(Margin::norm3(a − b), Band::linear(tol))`), the one `record_classes` runs before `share_points`. All 52,951 `fuse` joints on two keys read Zero and certify today; no other cell at any ε. 281 joints are already on one key (`mev_null` copies). The 0.99999 row (`g_family_review_rows::a_far_near_tangent_row_builds_one_body_or_three`, 8 joints) reads Zero with 1.06e-5 ε of headroom on either reading.
- **Move-first:** on the 192 joints whose points differ, `certify_rebased_run` over the dying vertex's orbit at the kept point, before the `mef`/`mekr`, is Ok 192 times, as the kill's own re-certification is after. Verdicts compared, not margins.
- **`Body::share_point`:** 878 calls measured at f64 (9 at another scalar unmeasured); ten per ε-set move a vertex whose point differs in a bit (the largest 0.433 ε, `a_zero_corner_kiss_keeps_the_first_operands_point_over_a_lower_key`; the rest one ULP or a zero's sign). **Nothing re-certifies an edge ending at a rebound vertex** until `AtRestPolicy::finish`'s tier 3; at a dual scalar (tier 2 alone) nothing does. A seam-tied class (`point_classes`) is decided by nothing of its own, only by the placeholder's pins; a record-tied class (`record_classes`) by its own `vertices_meet` read. The unit puts both through the one move door.
- **The reads:** `arc_of_circle` certifies a whole turn whose start is its end at and near the box's face (ten cases; a real blend mint there, with surfaces and site rows, not measured). Between `step-import`'s phases A and C a chord-sugar self-loop's curve is read only by name scans and by `set_edge_curve` itself. No `share_point` or `move_vertices` call touches a vertex with a `NullScaffold` edge in its orbit.

**Still owed in the unit:** a blend's real trim circle minted at the face inside a real blend; that the rows reading a point on the circle (`split::tests::split_self_loop_edge`) state a real circle; the margins of the before and after fan runs where a verdict is close.

**Open for the spec:** the entry's name (it covers a self-loop whose final curve has positive length: "no carrier", not "zero length"); whether the revolve goes through `fuse` (`pub(crate)` today; it spells the joint by hand three times); the site rows the ~1,077 failed walks drop today will exist, so row and decision ledgers move.

**Off the question, for the slate that owns `topo/src/boolean`:** the pairs one ULP apart (17 tests) show a crossing point computed twice, against `zip.rs`'s "computed once and inserted into both bodies"; `a_flush_union_at_the_session_boxs_wall_holds` fails at 1e-12 (a row stands under `work/green/`).

**The witness moved (2026-12-15, PR 7272's last merge of main).** Main
retired `crates/mesh/tests/split_rulings.rs` (`15e7532cb0`, TESSLIE's
gate-refused fixtures), and the mesh row named above went with it. The
box's refusal of the placeholder is pinned at every ε by `sweep`'s
`session_box_reach::a_full_revolves_seam_placeholder_past_the_box_refuses_a_cone_inside_it`
(the cone `(0, 0)`, `(1000, 0)`, `(0, 1000)` revolved whole, refused 2 m
past the box); this unit turns that row into the cone's build.

## Closed

Merged as PR 9413 on 2026-12-18 at 21:37:14Z (merge `69ded2eee4`, head
`af65c92d02`). It had one FULL review on Fable 5.2 (APPROVE-WITH-FIXES, no
MAJOR) and one fix pass, and it carried PR 8277's approved text; GitHub records PR 8277 as merged with
it, since its head is in 9413's history. `gate ok` was red only on main's slow-set row
`every_withdrawn_tolerance_stays_withdrawn` (GREEN's open row), as noted on
the PR.
