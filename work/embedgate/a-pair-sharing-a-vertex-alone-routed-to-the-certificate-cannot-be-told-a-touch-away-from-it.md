---
id: a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it
kind: issue
title: Two faces that share a vertex alone: the certificate's walk beside their vertex ends, and the gate's untied span and slit rows are refused on the pair budget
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
pinned `BoundaryMeetsItself` on the merge and read `Budget { Pairs 65536 }`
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
certificate splitting beside the apex (the walk ends since: see "The walk
ends" below). With the gate's condition it ends in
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

Make the walk on that route end. It ends now (`injective::where_it_meets`'s
floor stop, "The walk ends" below), refusing at the depth floor or the pair
budget. What the untied rows should read is DESIGN's, not this route's
(PR 9737, "The four untied rows' final state" below).

**The pyramid's time is the gate's.** On main `1f6c5958fc` at 1e-12 (local,
dev profile) the row passes in 0.08 s; main's nightly ran it at the default
ε in 0.02 s. Main's finish asks no embedding question (traced below), so
that is the row's own pair asks alone; on the merge the gate's at-rest
finish asks the whole body, and main's routing made that ask take hours.

The gate certifies the pyramid at every ε but 1e-12 since its needle's
corner is read off its edge's end
(`work/embedgate/the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps.md`);
at 1e-12 the row pins it refused and never told it crosses. It sits in the
slow set (`.config/nextest.toml`).
The probes are not committed; their readings are in this row.

## The span prototype, parked (2026-12-21)

A distance-based tell was tried and is parked on
`embedgate/vertex-alone-span-prototype` (`75bd2af3ad` with the reviews'
fixes), and is not revived. The prototype is `clearance::spans_shared_vertices`:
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
- **DESIGN already decides these rows.** Its second distance says an
  edge with no rest refuses (`[topology.tiers]`, PR 9619): each untied
  edge here is all head and no rest, so the gate refuses it, and no
  distance-based tell is wanted. The prototype stays parked and is not
  revived.

## The four untied rows' final state (PR 9737, 2026-12-21)

Ev approved and merged PR 9737: after "An edge with no rest refuses",
DESIGN `[topology.tiers]` reads "…unless the coincidence census reads it
lying in that face or along an edge of it from its two ends
(`[topology.records]`). It is then a contact the faces do not share; with
no record of its own, the gate tells it unrecorded, naming the edge and
the face." The rows reach that in two steps:

1. The rest ask is wired in
   (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`),
   which is blocked on main on three rows. The four rows then refuse typed,
   naming the edge.
2. The census tells `UnrecordedContact`. This also needs CENSUSREAD's
   `an-edge-on-face-overlap-is-certified-from-its-bounds-without-its-record`
   fixed, or the untied slit would be confirmed rather than told.

Until then the four rows are pinned refused and never told they cross: at
the question a refusal, neither embedded nor crossing; at the refinish
every finding an undecided embedding, none a meeting. What ends their
walks today is the pair budget. They sit in the slow set.

## The pyramid, traced (2026-12-21)

- **Main never asks.** Main's finish asks no embedding question:
  `solid_embedding_finding`, `embedded_at_rest` and `EmbeddingUncertified`
  are not on main. Main's 0.02 s is the row's own pair asks alone. On the
  gate the row is red before it reaches them: the fixture's finish
  (`posed_pyramid_at`, `crates/topo/src/test_support_meeting.rs:798`) is
  refused by the whole-body ask.
- **At the default ε and 1e-9** the refusal is immediate and named,
  `Uncertified { 3v1, 6v1, Vertex(9v1), Departure }`: the front lateral
  face against the slot's end face, the needle, whose corner at the apex
  `sign_on` never reads zero, so the walk reaches the depth floor
  (`the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps`,
  Cause). It takes 5–6 s (dev). At 1e-6 the row passes, in 0.9 s.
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

## The walk ends (2026-12-21, `embedgate/vertex-alone-walk`)

The fix is `injective::where_it_meets`'s floor stop: a piece whose value
spans fewer than four bands (`FLOOR_BANDS`) and keeps more than three
quarters of its parent's width (`NARROWED`) is kept whole. Once that
halving no longer runs on, the walk beside a vertex shared alone ends on
the bounds it already has: the depth floor (`Budgets::max_cell_depth`)
and the pair budget, both named in the refusal.

**No cap of the route's own.** Two were tried and dropped:

- a per-walk split count (`VertexAloneSplits`, 1,024): a second bound on
  work beside `max_decisions` (DESIGN's per-question constant, PR 9475),
  and it would refuse a faceted body whose many vertex-alone pairs are
  each benign;
- a per-pair depth (`VertexAloneDepth`, 56), a cap on fineness: at 56 it
  changed a slow-set result,
  `record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_embedded`
  (a typed refusal then, and named for it)
  at 1e-6, refused on the cap before its typed refusal (its walk reaches
  a vertex-alone pair 76 splits deep first). A pair's split count is held
  near twice the cell depth floor (80) by that floor, so a cap sparing
  that row stops about where the floor already does.

**The probe.** The walk records the deepest such pair it came to split
(`CellReceipt::vertex_alone_deepest`), so this can be measured again.
Over the workspace's fast set, at CI's build settings (opt 1, test crates
at opt 0), the deepest such pair a walk reached:

| ε | walks ending unrefused | walks refused |
|---|---|---|
| default | 25 (`crossing_equal_rods::the_bisector_lever_is_the_other_planes_factor_at_forty_sixty_and_a_hundred_and_twenty_degrees`) | 78 |
| 1e-12 | 25 (the same row) | 78 |
| 1e-6 | 45 (`join_pierce_runs_sweep::a_near_tangent_two_run_pierce_builds_with_edges_in_band_only_at_its_copies`) | 80 |

The slow set was not probed. With the floor stop gated, the fast set's
failures at the default ε are the same 64 as before it.

Readings (local, CI's build settings, each row alone, at the default ε,
1e-12, 1e-9 and 1e-6):

| row | default | 1e-12 | 1e-9 | 1e-6 |
|---|---|---|---|---|
| the slotted pyramid (certified but at 1e-12, PR 9747; read in the topo crate's parallel pass) | 2.8 s | 50.1 s | 2.4 s | 0.4 s |
| the slotted pyramid, certified at every ε once `newell_plane` reads the needle tight (read the same way) | 1.2 s | 1.1 s | 1.8 s | 0.2 s |
| `a_recorded_slit_is_shared_and_only_there` | 11.1 s | 13.7 s | 13.6 s | 11.6 s |
| `a_recorded_span_is_shared_and_only_there` | 25.6 s | 26.5 s | 30.8 s | 29.1 s |
| `a_line_edge_tied_along_a_faces_interior_is_a_slit_of_it_and_nothing_else` | 24.4 s | 29.5 s | 30.5 s | 56.3 s |
| `two_edges_tied_along_part_of_one_line_are_one_edge_over_the_span_only` | 23.9 s | 30.2 s | 31.5 s | 27.4 s |

The pyramid is certified at every ε. Its 1e-12 leg reached the depth
floor until `newell_plane` read the needle's normal tight
(`work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md`); the four
rows are refused on the pair budget, pinned refused and never told they
cross. All five sit in the slow set.
The drums row keeps its typed refusal at every leg.

Why the whole-body ask could not certify a slotted pyramid at the default
ε is its own row,
`work/embedgate/the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps.md`,
and its 1e-12 leg is
`work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md`. The fixture
stays as it is: it is main's valid body.

## An edge that ends close to its touch (2026-12-23)

The same walk on a valid body, read by a probe on `embedgate/tangent-tie`
at ε = 1e-9: the drum and the wedge of `record_ties::tangent_part`, the
wedge's edge ending `h` from the touch on one side. The tie is granted where
the rim is past the band off the line at that end (`h²/2`). At
`h²/2 = 4e-8` (`h` = 0.28 mm) the question refuses `Uncertified`,
`Departure`, at the touch, after 27 to 31 s of a debug build; at 1e-6
(1.4 mm) it is `Embedded` in 0.6 s.
