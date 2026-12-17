---
id: blend-reads-the-trihedron-at-a-turn-or-junction-three-ways
kind: issue
title: blend reads the trihedron at a turn, a host junction and a mixed corner in three shapes
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-11-30
pr: 7893
branch: strut/one-trihedron-reading
---


Found by the style review of PR 7878.

A trivalent vertex where two links meet is read three times, and each
reading has its own vocabulary:

- At a turn, `TurnMeet { shared, others }` plus `Turn::edge`
  (`crates/sweep/src/blend/band_end.rs`). These are minted by
  `battery::turn_reading` (`battery.rs` ~:2197).
- At a host junction, `junction::Shape { host, mates, mate_edge }`
  (`crates/sweep/src/blend/junction.rs`). This is minted by
  `junction::shape` (~:107).
- At a mixed corner, `MixedVertex::host` (`band_end.rs`).

These name one fact: the face the two links share, each link's other
support, and the edge between those two. `turn_reading` and
`junction::shape` each derive the shared face on their own, both by
searching the two links' face pairs.

They also differ in what they check. `junction::shape` refuses an
off-chain edge that does not lie between the two mates
(`JUNCTION_EDGE_ASTRAY`). `turn_reading`'s `others` are documented as
"a face of the third edge" (`TurnMeet::others`), but nothing checks
that: they are `Link::across(shared)`, and the third edge's faces are
never read. At a manifold trivalent vertex that holds by topology,
but it is asserted rather than checked. A body that broke it would
reach the feet reading unrefused, where the junction refuses.

Wanted: one reading of the trihedron, with its checks, that the turn,
the junction and the mixed corner all take. Each should keep only what
is its own.

## Closed

PR 7893. `blend/trihedron.rs` holds the one reading: `Trihedron
{ edges, shared, others, third }`, read seeded by two links
(`Trihedron::read`) or about a third edge and its faces
(`Trihedron::about`), over `shared_face` and the vertex's one other
edge (`off_edge`). A failed reading is a `Misread` (`NoShared`,
`BothShared`, `Valence`, `Astray`) that each reader words; an orbit or
an edge that does not read is refused in the module's own words.

- Turn: `TurnMeet::trihedron` replaces `requested`, `shared` and
  `others`, and `Turn::edge` is `trihedron.third`. An astray third edge
  refuses `BodyNotIntact`.
- Host junction: `junction::Shape` is gone; `HostJunction` keeps the
  trihedron (its `links` and `mate_of` read it).
- Mixed corner: `MixedVertex { vertex, pair }`; the plans read each pair
  link's face of the odd edge by key (`Trihedron::other_of`).
- `cap_incidence` is the trihedron about the crease.
- `split_mate` and `turn_split` read the third edge through `off_edge`.

The same-support-pair test is unchanged
(`blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another`).
`Misread::BothShared` is where a face-keyed answer would be read.
