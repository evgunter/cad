---
id: a-split-leaves-an-on-vertex-of-one-run-touching-its-section-face-unrecorded
kind: issue
title: A split leaves an operand vertex ON the plane with one run on a side touching that side's section face, and records no vertex-on-face contact
status: closed
opened: 2026-12-07
priority: P1
cost: M
refs: [the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime]
closed: 2026-12-08
---

Found by `heldrecords/split-3prime-gate`'s measurement (the split's
finish running the whole census over each side, scratch
`heldrecords/split-3prime-gate-measure` 21401b2af, 2026-12-07).

## What

An operand vertex the split decides ON the plane, whose neighbourhood
leaves one run on a side, can lie inside that side's section face: the
pit's apex in a block, cut by a plane through the apex with material on
both sides. The section face is the split's own, so the touch is one the
split made. `splitting::reduce` (`crates/topo/src/splitting/mod.rs`,
the `on_vertices` loop, the `runs.len() >= 2` arm) mints no null edge
there and pushes no `SplitOn` row, and `finish::Sides::minted_contacts`
(`crates/topo/src/splitting/finish.rs`) records only coincident edge
pairs. The side holds the vertex on its section face with no record, and
a census at the split's door refuses it:

    UnrecordedContact { contact: VertexOnFace { vertex, face }, witness: "(0.0, 0.1339745962155613, 0.0)", .. }

## Measured

`crates/sweep/tests/review_5956_r2_probes.rs` `r2_pit_secants`, at
ε 1e-6: the 30° pit's landing rate falls from at least 93% to 25 of
63 normals. Every new refusal is the one finding above, at γ 0.05,
0.4, 0.9 and 2.2 for every ψ sampled. The union-pinch evidence in the
parent row (`split_through_a_union_pinch.rs`, the z ≤ 1 side) is the
same shape: a one-run ON vertex left on the section face.

The closed row `the-splits-own-pinch-and-cut-copies-take-two-point-keys-and-no-record`
covered the pinch and cut copies; this vertex is neither.

## Direction

Record the touch the split makes: a vertex-on-face record on the side,
citing the vertex's `SplitOn` row, which then has to be emitted for a
one-run ON vertex that lies inside a section face. Whether a one-run ON
verdict is a coincidence at all is `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md`'s
question (`design: true`); this row is the case where it plainly is one,
since the vertex is a touch on the result.


## 2026-12-08 — closed by `heldrecords/split-records` (PR 8743)

The plain case: a margin-decided ON vertex that does not take the two-run arm is kept (`ReducedRows::one_run`), and each side that holds it reads it against its section faces it does not bound (`finish::Sides::on_vertex_contacts`); placed `In`, the split emits its `SplitOn` row and records a vertex–face contact citing it. A one-run vertex that only places the cut still emits no row, so `borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs` is not answered. Pinned: `a_pits_apex_in_the_cut` (γ 0.05/0.4/0.9/2.2, every ε) and the union pinch's z ≤ 1 side.
