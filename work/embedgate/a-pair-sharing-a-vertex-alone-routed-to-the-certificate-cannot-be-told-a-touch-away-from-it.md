---
id: a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it
kind: issue
title: A pair of faces sharing a vertex alone, routed to the certificate since main's PR 9557, is never told a touch away from it: the gate's untied span and slit rows refuse on the pair budget, and main's slotted pyramid runs 2.75 h at 1e-12
status: open
opened: 2026-12-21
priority: P1
cost: M
design: true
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

## The question

At a vertex two faces share alone, where the faces also touch away from it:
- **(A) main's 9557:** the certificate's. No coincidence by distance, so a
  shallow parting is never a false crossing; a true touch away from the
  vertex is split, shown to cross, or refused, and here it is refused on a
  budget after a long walk. The untied span and slit rows read a budget
  refusal (no unsoundness), and the pyramid at 1e-12 runs for hours, which
  puts every gate kernel job past GitHub's 6 h cap.
- **(B) the gate's before:** distance clears and tells coincidences for a
  vertex-only pair. The `record_ties` rows pass; the pyramid at 1e-12 is
  told a false crossing.
- **(C)** keep (A) and bound the certificate's walk beside a vertex shared
  alone (a budget of its own for that route, or a reading of the touch
  along a tie's segment that `shown_to_cross` does not make today).

It blocks the gate's landing. The probes are kept with the lane, not
committed.
