---
id: a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses
kind: issue
title: A union whose rims share an arc refuses at tier 3: the two coincident rims tie at the arc's ends with no parting (TiedVertexUnread HigherOrder), red on main since 8097
status: closed
opened: 2026-12-04
priority: P1
branch: embedcorner/arc-overlap-tie
closed: 2026-12-04
---

**Witness:** the slow row
`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs:1482`
`a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent` is red on main.
At θ = 0.5, ρ = 0.1, with the boss's vertex at 0, the union panics at
`:1580`:

```
A ∪ B: ResultInvalid { findings: NotFinished { findings: [
  TiedVertexUnread { vertex: VertexKey(7v1), edges: [EdgeKey(4v1), EdgeKey(27v1)], cause: HigherOrder },
  TiedVertexUnread { vertex: VertexKey(8v1), edges: [EdgeKey(3v1), EdgeKey(27v1)], cause: HigherOrder } ] } }
```

**Since when:** the row passes on main `bf5682378`, the commit before
8097's merge. It fails, with the message above, on `28c09a070` (the 8097
merge), on the tied-vertex head `34f45b58c`, and on `14edcbed9` and
`dca091225`. So 8097 (tied-vertex) turned it red.

**Why per-PR CI never saw it:** the row is in the slow set
(`.config/nextest.toml`). It runs per PR only when the diff edits its file
or spells its name. 8097's diff did neither, so only the nightly runs it.
Measured for PR 8142's delta review (NOTE-2).

**What refuses:** tier 3's tied-vertex check (`tied_vertex::settle`,
`crates/topo/src/tied_vertex.rs:303`). Its doc says the census has no
lane for two arcs that overlap, so two curved sides that curve alike
refuse `HigherOrder`. Here the hole's loop runs along the boss's rim from
azimuth −θ to θ, so at each end of the shared arc two rim edges leave the
vertex along one circle, with no parting. Two straight sides in the same
position pass (`Settled::StraightPair`), because the census reads them at
tier 3′ instead. The test's doc (`:1466-1480`) still expects tier 2 and
the certificate to pass and tier 3′ to fail `UnrecordedContact {
EdgeEdgeOverlap }` alone (the heldrecords row
`a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair`).
Today the union does not finish at all.

**The fork:**
1. Give the census an arc–arc overlap lane, so that two coincident curved
   sides settle as two straight ones do and the union reaches the tier 3′
   finding the row pins.
2. Re-pin the row to the refusal 8097 ruled, and give the
   `TiedVertexUnread` refusal a recourse.

Option 1 keeps the row's claim. Option 2 is honest about today. Until one
lands, the slow set is red on main.

**Priority P1:** a red row on main whose cause is this program's own
landed work.

## Closed (2026-12-04, `embedcorner/arc-overlap-tie`): option 1

`tied_vertex::settle` passes two sides whose parting reads Zero, past
two straight ones, only where the census's curved pass reads their
edges overlapping along one curve (`census::curved_overlap`, the
reading `pair_curved_edge_edge` acts on), and refuses `HigherOrder`
elsewhere. Pass 5′ was already that lane: it reads two curved edges
whose carriers are one curve, shared vertex included, and owes the pair
its edge-edge record. The witness passes again: its 18 unions build in
one shell and fail tier 3′ `UnrecordedContact { EdgeEdgeOverlap }`
alone. Pass 5′ reads no side of the pair, as pass 5 does for two lines
(`work/censusread/tier-3-prime-reads-no-side-between-coincident-curved-edges.md`,
which carries the evidence).
