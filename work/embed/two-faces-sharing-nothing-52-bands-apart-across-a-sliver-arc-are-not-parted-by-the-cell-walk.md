---
id: two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk
kind: issue
title: Two faces that share nothing and stand 52ε apart across a 5.2e-8 m arc are parted by no cell the walk reaches, so a valid filleted corner refuses on the depth budget
status: closed
opened: 2026-12-06
priority: P1
cost: M
refs: [nested-tori-a-thin-gap-apart-spend-the-pair-budget-on-box-distance, a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided]
branch: embed/share-nothing-parts
closed: 2026-12-20
pr: 9629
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

## 2026-12-06: the count (second measurement)

`embed/corner-run-probe` @ `2e89e84530`, `probes/corner-run/README.md`
(commands, patches, the list of pairs). A hook in
`clearance::embedded` asks every pair of a scope's faces that share no
vertex alone, with the door's own verifier, so an earlier refusal
hides nothing. Gate `test` env.

- **The witness is the only pair of its class in what was run.** Over
  the sweep rows that ask the embedding door (297 tests in 16 files)
  and the tour walk, the only pair that shares nothing, is joined by a
  short chain of edges and ends on `Depth` is `6v1` × `9v1` here.
  - Sweep rows: 49 other share-nothing pairs end on `Depth { 40 }`,
    in 8 tests. Every one is between two connected components of a
    body its row builds to cross or to refuse.
  - Tour walk: no `Depth` at all.
  - **Not run: the census.** On main `finish` does not ask the door;
    the per-finish ask is `embed/gate`'s.
- **`embed/near-run`'s part reading clears the pair, at about 50 ms
  per order.** All 16 parts of each face read clear of the other face
  (`distance_to_face`, called directly). Two things stand between that
  and a verdict:
  - Its door `part_distance::ask` starts from what the pair shares,
    so it answers nothing for a pair that shares nothing.
  - Every part clear does not alone part two faces: a closed
    intersection curve could lie inside both. A door needs that step
    (here the heights show there is none).
- **`clearance::min_separation` does not bracket the gap**: 13 refused
  cell pairs at depth 40, cells about 1 mm, low end 0. Two of the
  zero-reading cells lie wholly off `9v1`'s trim (u past π/2), which
  the region reader left undecided.

**What this row waits on.** The part reading is
`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`'s
(PR 8408), not yet landed, so the row is parked on it. The remedy then
is a unit of its own: ask the part reading of a pair that shares
nothing when the cell walk ends on its depth budget, with the step
that excludes an intersection curve interior to both faces. Whether
that step can be had at the gate's cost is not measured.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

Two faces share nothing, and their nearest vertices stand 1e-8 to 3e-7 m apart (`bricks_a_hair_apart` 4e-9). No cell the walk reaches parts them.

- `sweep` `a_lune_on_a_cap_reads_at_its_width::a_lune_just_past_the_band_builds_and_one_just_short_refuses`: Depth Cylinder/Cylinder
- `sweep` `a_lune_on_a_cap_reads_at_its_width::a_lune_within_the_band_refuses_narrow_in_the_cells_that_keep_it`: Depth Cylinder/Cylinder
- `sweep` `an_inside_out_thin_tube_operand::an_inside_out_thin_tube_refuses_at_rest`: Pairs Cylinder/Cylinder
- `sweep` `band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole`: Pairs Cone/Cone
- `sweep` `band_one_cycle_members::a_cup_with_a_handle_and_a_u_tube_refuse_wholly_inside`: Depth Plane/Plane
- `sweep` `bool6r1_probes::the_two_section_slab_margin_is_the_step_itself`: Pairs Nurbs/Nurbs
- `topo` `a_doubled_line_does_not_revert::bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds`: Pairs Plane/Plane

## Unparked (2026-12-20, EMBED orchestrator)

The part reading landed with PR 8408 (`a2e32723fa`). The remedy above is now dispatchable as a unit: ask the part reading of a pair that shares nothing when the walk ends on its depth budget, with the step that excludes an intersection curve interior to both faces.

## 2026-12-20: the cause is 9v1's window, not the walk's depth

From `embed/share-nothing-parts` (main `faae27bf1b`, gate `test` env,
`f64`, ε = 1e-9).

- **Reproduced on main.** `Budget { Depth 40, 6v1, 9v1 }`, both fillet
  orders: the door takes 905 ms, the pair alone 372 ms.
- **The part reading clears the pair.** `part_distance::ask` takes an
  empty shared set on main. Asked of the pair, it reads every part of
  both faces clear in 22–78 ms.
- **Every refusing cell of `9v1` lies off the face.** The face spans
  `u ∈ [0, π/2]`; its walk window was the whole turn. The cells past
  `π/2` abut the ruling `21v1`, so the region reader's ball test keeps
  them undecided. They hold the carrier below `z = 0.9`, which meets
  `6v1`'s plane.
- **Dropping those cells alone parts the body.** With a probe deciding
  `9v1`'s cells at `u ≥ π/2` outside, main's own walk reads the whole
  8-face body Embedded in 587 ms. The 1 mm cells part by box `z`: `6v1`
  lies at `z ≤ 0.9 − 52ε` and `9v1` at `z ≥ 0.9`. Depth spread over
  both faces was not the cause.
- **Why the window was the whole turn.** `bounded_side_loops`
  (`crates/topo/src/cover.rs`) signs the loop's chart area only where
  every image is straight. `9v1` is bounded by the ellipse `8v3`, a
  harmonic image with a cosine term in `v`, so the cylinder fell back
  to its whole turn.
- **The fix.** `bounded_side_loops` encloses the loop's signed chart
  area over curved harmonic images too: each is cut into pieces whose
  ends join the polygon, and each piece adds a bound on the area
  between it and its chord (`curved_piece_slack`). The side is decided
  where that range keeps its sign against the face's sense, and a face
  undecided or on its complement keeps the whole turn. `9v1` reads as
  its loop's bounded side and takes its loop's span. The witness's pin
  now reads the whole body Embedded in both orders.
- **The class.** The 8 tests that held the 49 share-nothing `Depth`
  pairs of the second measurement were run again on main `faae27bf1b`,
  before the fix: 5413 share-nothing pairs asked alone. The instrument
  is a probe hook in `clearance::embedded`, not committed (the second
  measurement's count hook, ported: each pair of the scope's faces
  sharing no vertex asked alone through the door's sweep with the
  door's verifier, and `part_distance::ask` logged for each candidate).
  - 741 read Violated on that main, and the parts read Sliver for every
    one of them. The second measurement's hook at main `5891164cbd` read
    49 pairs of these tests `Depth { 40 }`; this run did not match its
    pairs to that list one by one.
  - 2 end on `Depth`, in the roof folded across a block's corner,
    which is built to cross.
  - 4 end on `Pairs`: the two hollows of
    `a_cone_cavitys_cap_holds_across_its_hyperbola`, valid bodies.
    Every part is clear in 9–26 ms, while the walk spends 88–92 s per
    pair alone. Their cone is bounded by spline hyperbolas:
    `work/embedwalk/the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds.md`.
  - The tour walk (48 of 85 bodies; it stalled building the teapot at
    dev opt 1): all Embedded, and no share-nothing pair fails.

**Closed by PR 9629.** The witness body reads Embedded in both fillet
orders. What remains of the class is EMBEDWALK's: the hollows
(`work/embedwalk/the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds.md`)
and the cone's whole-turn window
(`work/embedwalk/a-cone-faces-walk-window-is-its-whole-turn.md`).
