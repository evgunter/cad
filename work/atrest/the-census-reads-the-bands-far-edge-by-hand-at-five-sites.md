---
id: the-census-reads-the-bands-far-edge-by-hand-at-five-sites
kind: issue
title: The census asks by hand, at five sites, whether an undecided reading reaches the band's far edge
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the fix pass of PR 10567 (pose-router lane, 2026-12-24), read and
not changed there.

`topo/src/census.rs` reads `Indeterminate::edge_reach` at five sites:

- `one_carrier` and `confirm_face_pair`, each at its
  `CarrierEqError::Undecided` arm: `!diag.edge_reach().inside()`, whether a
  carrier pair's reading reaches either edge;
- `undecided_carriers`' `of` and `opposed_sink`'s curved arm: the same, for
  the words of a finding;
- `opposed_sink`'s attempt: `edge_reach().above`, whether the deepest corner
  may be past the band.

The last is the question `geom-brep`'s `curve_pair::BandEdge::Far` reads and
`k_stats::decide_past` (branch `attempts/band-reading`) decides: past the band
at every member, at none, or open. Its `Sink::{Past, Shallow, Spread}` are
those three. Once `decide_past` lands, `opposed_sink` can ask it, and
`BandEdge::Far` may fold into it where what the two record allows. The other
four choose a refusal's words and decide nothing.
