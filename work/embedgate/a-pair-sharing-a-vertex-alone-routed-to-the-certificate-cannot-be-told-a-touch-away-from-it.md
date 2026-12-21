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
