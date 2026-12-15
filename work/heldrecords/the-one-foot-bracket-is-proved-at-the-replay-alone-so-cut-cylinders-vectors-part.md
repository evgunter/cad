---
id: the-one-foot-bracket-is-proved-at-the-replay-alone-so-cut-cylinders-vectors-part
kind: issue
title: Since #9203 the one foot's bracket is proved at the Interval replay alone, so cut_cylinder's witness and replay vectors part
status: closed
opened: 2026-12-14
closed: 2026-12-14
pr: 9322
priority: P1
cost: M
---

Filed by `heldrecords/cut-cylinder-parity` (2026-12-14). It regresses
the parity class that
`a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity`
closed (PR 8751).

## What

On main, `crates/editor-core/tests/witness_premises_rows.rs`
`a_point_replay_states_the_witnesss_vector_on_curved_documents` stops
on `vectors part on ["cut_cylinder", "cup"]`, where it is pinned to
`["cup"]`.

**The merge that moved it.** A first-parent bisect of main from
`cc5202b3e` (2026-12-08, green) to `3017eb39ab`, running that row
alone, names **#9203** (`scalar/one-foot-on-a-carrier`, "three feet
on a carrier are one foot and one admission", merge `7e6ff5b634`);
its first parent `78165e5065` is green.

**What parts the vectors.** On `cut_cylinder` at `7e6ff5b634`, the
`Interval` replay's vector holds what the `f64` witness's does not:
`curve_foot_bracket` 0 at the witness against 123 at the replay, and
`curve_foot_held_end` 2 against 6. Every other predicate count is
equal. Row 2's two vectors part first at entry 2525: `curve_foot_on`
at the witness, `curve_foot_bracket` at the replay.

`geom/src/curves/one_foot.rs` `proved`, "the bracket at a scalar whose
comparisons are proofs", proves a sign change across a bracket about
the `f64` search's iterate, widening it until a proof holds. Each
widening's verdict is superseded where it fails, and the one that
holds is spliced. The `f64` witness takes no such proof, so each foot
the replay settles logs bracket rows the witness cannot have. It is
the class of ledger rows F48 and F54: a lane-dependent route on the
log.

**Where it is reached.** The first bracket on `cut_cylinder` at
`Interval` is reached from tier 3's check 7: `validate::plus_v_errors`
→ `side_reader::side_at_infinity` → `cast_aims` → `aimed_ray` →
`solid_contain::ray_crossings` → `point_in_face` →
`splitting::containment::point_in_loop_projected` → `carrier_walk` →
`LoopEdge::contact` → `ConicArc::hit` → `curve_pair::Span::read` →
`Span::foot` → `Curve3::foot_within` → `foot_held` → `held` →
`settle` → `settle_foot` → `one_foot::search` → `proved`. It is not
the census's.

**The other two rows the orchestrator named.**
`members_of_the_plates_certified_leaf_build_as_the_witness_did` and
`a_flip_on_a_body_with_a_round_hole_is_refused_named` abort with a
stack overflow locally on main, and pass with `RUST_MIN_STACK=268435456`
(main `3017eb39ab`): the local stack, not a defect.

## Owed

Whether the bracket's proofs belong on the log at a scalar whose
comparisons are proofs, when the witness takes none. If not, its
record is read under a ledger row's unlogged scope, its escalations
argued as F54 argues the census's. That is SCALAR's ground
(`geom/src/curves/one_foot.rs`); this row holds it for the parity it
regresses. Then the pin holds again on `["cup"]`.

## Also red with this signature (PICKUP, PR 9309, 2026-12-15)

`editor-core` `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`
(listed `None`) is red on main with this row's first difference:
`("curve_foot_on:Zero:Check", "curve_foot_bracket:Positive:Check")`.
- Seen twice in PR 9309's slow set (hosted, default ε, about 1700–1960 s each). The PR spells the identifier `cut_cylinder` on an added line, so the slow set draws the row.
- Reproduced on main alone by `probe.yml` run 49427310585.
- It is not pinned. Its file holds about 37 slow lane rows, so pinning it there would draw all of them.
- PR 9309 merged over it as an inherited red. When this row's fix lands, that test should pass as listed.

## 2026-12-14 — the bracket off the log (`heldrecords/one-foot-parity`)

The one foot's search now reads its route off the verdict log (ledger
row F55, `geom/src/curves/one_foot.rs` `search`): the proved bracket at
`Interval` and the posed one at `f64` alike, the admission
(`curve_foot_on`) the one decision on it. On `cut_cylinder` every
predicate count is now equal in both lanes. The parity pin still stops
on `cut_cylinder`, on a mirrored block of four verdicts in one
curve-face cross that is not the one foot's: held by
`a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes`.
The pin stays pinned to `["cup"]` and is red until that row closes.
PICKUP's `the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`
(the section above) is expected to move with it: its first difference,
the bracket, leaves the log, and the mirrored block is the next. Not
run; the residue row holds it too.
