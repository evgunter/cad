---
id: a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it
kind: issue
title: Two faces that share a vertex alone: the certificate's walk on their pair now ends at a depth cap, and the gate's untied span and slit rows and main's slotted pyramid stay refused
status: open
opened: 2026-12-21
priority: P1
cost: M
---


## Finding

Found on EMBEDGATE's merge of main into the gate (PR 9689), local probes
that were measurement only, dev profile.

**The rule.** In `clearance`'s walk, a cell pair whose cells hold nothing
the two faces share, and which distance does not clear, is routed to the
certificate and never told a coincidence by distance
(`crates/topo/src/clearance.rs`, "Distance only clears between faces that
share a cell"). On the gate before the merge that held only for faces that
share an edge (`&& sh.shares_edge()`). Main's PR 9557 (`d244898697`,
2026-12-17, "route a pair of faces that share a vertex alone to the
certificate beside it") extends it to faces that share a vertex alone, and
`Shared::as_near` names those vertices. The merge takes main's side; it
merged cleanly.

**What it does to the gate's rows.** `topo record_ties`'s four untied
cases (`a_line_edge_tied_along_a_faces_interior_is_a_slit_of_it_and_nothing_else`,
`a_recorded_slit_is_shared_and_only_there`,
`a_recorded_span_is_shared_and_only_there`,
`two_edges_tied_along_part_of_one_line_are_one_edge_over_the_span_only`)
pin `BoundaryMeetsItself` and read `Budget { Pairs 65536 }` on the merge
(CI kernel job 156425260579, every ε). In the span row with its
edge–edge record dropped, the end ties cut the two axis edges, so the
pieces share only the tie points `4v1` and `8v1`; the walk routes 64,922
cell pairs, all `Departure` splits on `5v1`/`3v1` against `8v1`/`10v1`,
and refuses after 98 s. On the gate tip `c4175e1de3` no pair is routed and
distance finds the coincidence in under a second. With the gate's
condition put back on the merge, all 28 `record_ties` rows pass.

**What the gate's condition does to main's row.**
`topo clearance::vertex_alone_rows::a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier`
(main's, absent on the gate) at 1e-12 runs past 9,960 s on the merge (the
kernel job's 1e-12 leg was stopped at the 6 h cap with it running), the
certificate splitting beside the apex (now bounded: see "The bound"
below). With the gate's condition it ends in
6 s told `BoundaryMeetsItself` at `4v1 × 8v1`: a crossing told of a valid
slotted pyramid, which is what PR 9557 exists to prevent. At the default
ε it is refused either way (`Uncertified { 3v1, 6v1, Vertex(9v1),
Departure }`, its fixture not finished).

## The ruling (EMBEDGATE's orchestrator, 2026-12-21)

(A), main's PR 9557, stands. It implements DESIGN's ratified injectivity
text, that distance only clears beside what two faces share; the gate's
`shares_edge` condition was the gap that text closes, and the gate's
reading tells a valid body a false crossing. The merge keeps it.

So the defect is the certificate's walk beside a vertex two faces share
alone, which does not end where the two faces also touch away from it:
64,922 routed cell pairs in the span row, all `Departure` splits on
`5v1`/`3v1` against `8v1`/`10v1`.

## Fix

Bound that route. It wants a reading that ends, either
- a budget of its own for the routed pair beside a vertex shared alone,
  refusing typed where it is spent; or
- `shown_to_cross` reading the touch along the tie's segment, which it
  does not make today, so the untied rows read `BoundaryMeetsItself` again.

**The pyramid's time is the gate's.** On main `1f6c5958fc` at 1e-12 (local,
dev profile) the row passes in 0.08 s; main's nightly ran it at the default
ε in 0.02 s. Main's finish asks no embedding question (traced below), so
that is the row's own pair asks alone; on the merge the gate's at-rest
finish asks the whole body, and main's routing made that ask take hours.

The pyramid row is in the slow set (`.config/nextest.toml`), red: its
fixture's finish is refused at every ε but 1e-6 (traced below). It blocks the gate's landing. The probes are kept with the lane, not
committed.

## The span prototype, parked (2026-12-21)

The fix's second branch was tried and is parked on
`embedgate/vertex-alone-span-prototype` (`4c524db1e7`), pending Ev's
reading of DESIGN. The prototype is `clearance::spans_shared_vertices`:
where both faces are planes, and one face's rim runs straight between two
vertices the pair shares (read from the carrier), and the rim's middle
places inside the other face's trim, the pair is not routed and is left to
the verifier. With it all 28 `record_ties` rows pass.

What the two reviews found:

- **Must: it never checks "vertices alone".** A shared straight edge is a
  rim with both ends shared, and its middle places `OnEdge`, so every pair
  of plane faces sharing a straight edge is un-routed. That reopens the
  edge routing 9557 kept; the shallow sector sliver
  (`crates/sweep/tests/contact9_side_codes.rs:532`) is a likely red. The
  check wants `sh.as_near()`'s edges empty, and `In` only, not `OnEdge`.
- **The pin is weak.** It should assert that the refinish is `Ok`, reach
  the predicate through the call site rather than a helper's copy of its
  closure, and add a shared-edge row.
- **It is a reading of ratified text.** DESIGN's cell-pair outcomes
  (`docs/DESIGN.md`:1083–1103: certified, shown to cross, split, or
  refused by the walk's budgets; "a touch from one side away from both
  faces' boundaries never resolves") list no verifier-confirmed
  coincidence for faces that share vertices alone. The segment here lies
  on one face's boundary, where the text is arguably silent, so whether it
  may be told is Ev's to say. The orchestrator asks it in an `[ev]` PR.

Until then, the four untied `record_ties` rows stay red, held by this
issue.

## The pyramid, traced (2026-12-21)

- **Main never asks.** Main's finish asks no embedding question:
  `solid_embedding_finding`, `embedded_at_rest` and `EmbeddingUncertified`
  are not on main. Main's 0.02 s is the row's own pair asks alone. On the
  gate the row is red before it reaches them: the fixture's finish
  (`posed_pyramid_at`, `crates/topo/src/test_support_meeting.rs:798`) is
  refused by the whole-body ask.
- **At the default ε and 1e-9** the refusal is immediate and named,
  `Uncertified { 3v1, 6v1, Vertex(9v1), Departure }`: `first_order`'s
  "stuck together, no lens" arm (`crates/topo/src/injective.rs`, the
  `lens(..)` refusal). It takes 5–6 s (dev). At 1e-6 the row passes, in
  0.9 s.
- **At 1e-12, two causes, stacked.**
  1. `injective::where_it_meets`, which `shown_to_cross` asks on each
     routed Split, halved to the parameter's last bit. The signed
     distance's enclosure keeps a width of 1.147e-11 against a band of
     1e-11 however short the piece, so neither stop could hold: over 21M
     calls on one path. Fixed on `embedgate/vertex-alone-walk`
     (`6e4ed3e5a1`): a half that keeps more than ¾ of its parent's width
     is kept whole. After it the row ends refused `Budget { Depth 40 }` on
     `2v1 × 6v1`, in 146 s (dev).
  2. Of the 53,273 cell-pair reads left, 52,525 are Splits of one routed
     vertex-alone pair, `4v1 × 8v1` (the two faces over `x = 3`, which
     share the apex alone). Its frontier doubles about every four
     pair-depths, 306 pairs at depth 40 and 9,834 at 60, and nothing
     bounds it short of the cell-depth floor.

## The bound (2026-12-21, `embedgate/vertex-alone-walk`)

A cell pair of two faces that share a vertex alone, routed to the
certificate, has a depth cap now: `Budgets::max_vertex_alone_depth`
(`clearance::DEFAULT_MAX_VERTEX_ALONE_DEPTH`, 56), read against the pair's
own split count as `CUSP_DEPTH` is, inside `Walk::split` after the depth
floor and before the pair budget. Past it the pair refuses
`Budget { VertexAloneDepth }`. It caps how fine the walk reads such a
pair, not its work: the question's one bound on work stays
`max_decisions` (DESIGN's per-question constant, PR 9475). A per-walk
split count was tried first and dropped: it was a second bound on work,
and it would refuse a faceted body whose many vertex-alone pairs are
each benign.

**The probe that sized it.** The walk records the deepest such pair it
split or refused (`CellReceipt::vertex_alone_deepest`). Over the
workspace's fast set, at CI's build settings (opt 1, test crates at
opt 0), with the cap out of reach, the deepest such pair any walk ending
unrefused reached:

| ε | unrefused walks | refused walks |
|---|---|---|
| default | 25 (`crossing_equal_rods::the_bisector_lever_is_the_other_planes_factor_at_forty_sixty_and_a_hundred_and_twenty_degrees`) | 78 |
| 1e-12 | 25 (the same row) | 78 |
| 1e-6 | 45 (`join_pierce_runs_sweep::a_near_tangent_two_run_pierce_builds_with_edges_in_band_only_at_its_copies`) | 80 |

56 stands eleven past the deepest. The slow set was not probed. With the
cap out of reach, the fast set's failures at the default ε were the same
64 as before the change.

With it (local, CI's build settings, the rows asked alone):

- the pyramid at 1e-12 refuses `Budget { VertexAloneDepth 56 }` on the
  walls `3v1 × 6v1` in 13 s; with the cap out of reach it refuses at the
  depth floor in 34 s, its deepest vertex-alone pair at 60;
- the pyramid at the default ε and 1e-9 refuses as before
  (`Uncertified { 3v1, 6v1, Vertex(9v1), Departure }`) in about 1.4 s, and
  passes at 1e-6;
- the four untied `record_ties` rows refuse `Budget { Pairs 65536 }` in
  9–24 s, a walk that wide reaching the pair budget before any one pair
  reaches the cap.

**Open: the cap breaks a slow-set row at 1e-6.**
`record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_refused_typed_at_the_shared_vertex`
(in the slow set, so not in the probe) passes at 1e-6 with the cap out of
reach (1.9 s), and at 56 is refused `Budget { VertexAloneDepth 56 }` on
`3v1 × 5v1` before its typed refusal: its walk reaches a vertex-alone pair
76 splits deep first. A pair's split count is held near twice the cell
depth floor (`Budgets::max_cell_depth`, 40) by that floor, so a cap that
spares this row (77 or more) stops about where the floor already does.


Why the whole-body ask cannot certify a slotted pyramid at the default ε
is the next unit. The fixture stays as it is: it is main's valid body, and
the gate refusing it is a landing blocker.
