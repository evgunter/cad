---
id: two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk
kind: issue
title: Two faces that share nothing and stand 52ε apart across a 5.2e-8 m arc are parted by no cell the walk reaches, so a valid filleted corner refuses on the depth budget
status: open
opened: 2026-12-06
priority: P1
cost: M
refs: [nested-tori-a-thin-gap-apart-spend-the-pair-budget-on-box-distance, a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided]
---



## Finding

From the corner measurement lane (2026-12-06; probe
`embed/corner-run-probe` @ `8544713ca0`, `probes/corner-run/README.md`;
gate `test` env, `f64`, ε = 1e-9 m).

**The body.** `crates/sweep/tests/band_turn_overrun_fillet_model.rs`,
`the_model_reads_the_box_corner_by_hand_and_every_witness`, "the box
corner leaning square", both fillet orders. With the probe's switches
that read the widths as signs (S1) and the straight-angle corner one
order up (CR_M), the two refusals upstream of this one are gone and
the body refuses here:
`Budget { stop: Depth { max_cell_depth: 40 }, a: 6v1, b: 9v1 }`.

**The pair.** `6v1` is the leaning end plane (vertices `1v1`, `13v1`,
`12v1`, `5v1`). `9v1` is the fillet's cylinder (vertices `14v1`,
`10v1`, `9v1`, `15v1`). They share no vertex and no edge. The circle
arc `20v1` runs from `13v1` to `14v1` and is 5.2e-8 m long.

**The gap is past the band.** The least distance between the two faces
as trimmed lies in [5.23598775e-8, 5.2359878e-8] m, about 52ε, so the
body is clear and not ambiguous (the band is ε to 10ε). Lower bound by
height: `9v1` has z = 0.9 + 0.1·cos u with u in [0, π/2], so z ≥ 0.9,
and the plane face `6v1` has z at most its highest vertex's,
0.8999999476. Upper bound |`14v1` − `13v1`|, attained.

**Why the walk does not part them.** The refusal is the distance
sweep's split budget (`clearance.rs`), not a reading of the
certificate: `certify_pair` is never called on a pair that shares
nothing. At depth 40 the deepest cell pair is still about 1 mm on a
side against a 5.2e-8 m gap, because the depth is spread over both
faces; the two boxes overlap on every axis (box separation
[0, 2.146e-3]). `clearance::min_separation(6v1, 9v1)` does not bracket
the gap either (lo 0, hi 1.43e-3, 13 refused). Parting them by boxes
needs cells of about 1e-8 m.

**What would read it.** The closest approach is boundary part to
boundary part: `9v1`'s `14v1` and line `21v1` (y = 0, z = 0.9) against
`6v1`'s `13v1` and `25v1` (z = 0.8999999476). `embed/near-run`'s part
reading (`part_distance::ask`) is asked only of faces that share
something, so it is never asked here.

## What is not known

- Whether this is one body or a class: any two faces that share
  nothing and are joined by a chain of edges shorter than about a
  cell at the depth floor. Not counted.
- Whether the remedy is a part-to-part distance for pairs that share
  nothing, or a closed-form carrier distance as
  `nested-tori-a-thin-gap-apart-spend-the-pair-budget-on-box-distance`
  (PR 7119) gave two tori. Not weighed.

## First step

Count, over the census and the tour, the pairs that end on
`Budget { Depth }` with an empty shared set, and for each the measured
gap against the band.
