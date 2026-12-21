---
id: a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it
kind: issue
title: Beside a vertex two faces share alone, the certificate's walk does not end: the gate's untied span and slit rows refuse on the pair budget, and main's slotted pyramid runs past 2.75 h at 1e-12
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
certificate splitting beside the apex. With the gate's condition it ends in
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
dev) the row passes in 0.08 s; main's nightly ran it at the default ε in
0.02 s. On the merge, main's routing and the gate's at-rest finish
together make the hours.

The pyramid row is in the slow set (`.config/nextest.toml`) until this is
fixed, so the kernel job finishes inside its cap. The slow-set job runs
it at the default ε only, where it refuses in about 6 s; the nightly's
1e-12 shards, which take the slow set, still meet it. It blocks the gate's landing. The probes are kept with the lane, not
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

The route has a named cap now, `CellBudget::VertexAloneSplits`
(`clearance::MAX_VERTEX_ALONE_SPLITS`, 1,024). It is charged on each
split of a cell pair routed beside a vertex its faces share alone, read
before the pair splits, and refuses `Budget { VertexAloneSplits }`. It is
a cap beside the question's bound on work (`max_decisions`), not that
bound. A workspace fast-set probe at the default ε sized it: the most any
built body's walk spends on the route is under 512 (the three-lune ball
turned inside out), and the constant is twice that. The walks that spend
more, up to the pair budget, are of bodies the gate refuses, or of rows
that read any refusal as not embedded.

With it (local, CI's build settings):

- the pyramid at 1e-12 refuses `Budget { VertexAloneSplits 1024 }` on
  `4v1 × 8v1` in 1.1 s;
- the default ε and 1e-9 refuse as before in about 1 s, and 1e-6 passes;
- the four untied `record_ties` rows fail in 0.1–0.2 s each, held red by
  this issue pending Ev.

The pyramid stays in the slow set, about 1 s against the fast set's bar.

Why the whole-body ask cannot certify a slotted pyramid at the default ε
is the next unit. The fixture stays as it is: it is main's valid body, and
the gate refusing it is a landing blocker.
