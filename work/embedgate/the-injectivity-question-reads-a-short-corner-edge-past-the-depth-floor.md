---
id: the-injectivity-question-reads-a-short-corner-edge-past-the-depth-floor
kind: unit
title: The injectivity question splits a cell still wider than 16 ε past the depth floor, a counted number of times, so a corner beside a short edge of a large face is read
status: open
opened: 2026-12-23
priority: P1
cost: M
pr: 10274
branch: embedgate/depth-floor
---

## The unit

The embedding question stops at a cell of `2^-40` of its face's area
(`DEFAULT_MAX_CELL_DEPTH`). On a face a metre across that is about a
micrometre, however small ε is. A corner that two faces share is read by its
angle, and only in a cell that holds the corner and little else, so a
corner beside an edge shorter than that cell is split to the floor and
refuses, on valid bodies.

`clearance.rs` reads on past the floor in the injectivity question: a
cell still wider than `FINE_CELL` = 16 ε may be split, and one question may
take `FINE_SPLITS` = 2,048 such splits. A question that spends them refuses
as it does at the floor, naming the pair it met there first. A caller that
dials a shallower floor is answered at it; at the shipped one or a deeper one
the splits past it are granted.

## What was measured

Over every body the fast sets of `topo` and `sweep` and `topo`'s slow set ask
about that stopped at the floor, at ε of `1e-6`, `1e-9` and `1e-12`, on the
gate's branch, with the floor alone and with the splits past it:

- A question that never reaches the floor answers the same, split for split.
- A question that is still refused gives the refusal it gave at the floor.
- A freed question took 2 to 720 splits past the floor. The 720 is
  `the_contact_recourse_is_followable_at_each_site_kind`'s die at `1e-12`: a
  flat a metre wide against an octant of a ball `3Kε` in radius, sharing a
  vertex. It is cause 13 of
  `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex` (branch
  `embedgate/tangent-at-a-vertex`), which this unit closes. The next is 586, a
  plate's reflex corner beside a short edge at `1e-12`, and 533 is the two bosses
  beside a hole's long edge, whose corner edge is 300 ε.
- 4 ε in place of 16 frees the same tests; 64 ε loses both reflex corners at
  `1e-12`.
- With the faces in reverse order every question gives the same answer in the
  same number of splits.
- The freed bodies were checked by exact geometry (40 digits): their faces meet
  only on what they share, to under a thousandth of ε, but for two at `1e-12`.
  One has an edge leaving a face at 5·10⁻¹¹ rad, whose stored planes meet
  10⁻¹⁷ m off the vertex. The other is two separate solids that touch, which
  the question does not ask about.

## Bodies it freed on the gate

Two fillets of a turned cube at a radius of 1e-6, requests 18 and 27 of
`review_d2_adv_probes::d2_reached_variants` (`cube_rotated`,
`CAD_FUZZ_SEED=0xb0e49ac15f56d590`, ε = 1e-9). A ball's patch 1 µm across
against a face 1 m wide needs cells of 0.5 µm, and the floor is at 0.95 µm, so
both were refused `Uncertified { Departure }` there. Both build at the gate's
merge 5 (139efb1dead), which brought this unit.

## What it gives up

- A corner beside an edge shorter than about 16 ε on a large face still
  refuses, as does one that needs more than the allowance.
- Which cells are split past the floor is the walk's order, so near the
  allowance the order of the faces may decide whether there is an answer. None
  measured did.
- A question that no finer cell can answer costs more before it refuses. The
  2,048 bounds how finely it reads and not its work: a split past the floor may
  leave cells above it, whose splits are not counted. Two bodies that spent the
  allowance went from 1,261 splits to 3,794. The pair budget bounds the work, as
  before.

## Read 2026-12-26 (nothing run)

Is the unit's code on main? Yes. `FINE_CELL` = 16.0 and `FINE_SPLITS` = 2048 stand in
`crates/topo/src/clearance.rs`, the walk takes a split past the budget where `cut(budget)` answers
`Uncut::Depth` and `fine.left > 0`, and `crates/topo/src/near_run_bodies/rows.rs` holds rows that cite both.
The row is still `open`. What is left looks like the row's own closing, not code; whether PR 10274
left anything out was not checked.
