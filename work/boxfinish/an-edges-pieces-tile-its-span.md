---
id: an-edges-pieces-tile-its-span
kind: issue
title: A cylinder edge's flux enters a rounded span, width and middle as exact, so its enclosure can miss
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P0
cost: E
branch: boxfinish/an-edges-pieces-tile-its-span
---

`harmonic_edge_integral`, `harmonic_rule` and `rim_terms` (`crates/geom-brep/src/props/quad/rotational.rs`) took
`b - a`, a piece's width `span/n`, its place `a + span*i/n`, its middle and the middle's offset from `a` at `f64`,
and lifted each as if it were exact. A rim (`-V*du`) and a helix's image (an integrand that is a line, so no
remainder) have nothing else in them to cover those roundings.

Measured against exact rationals, 800,000 drawn edges on main:

- **a rim**, whatever the round: at the level 0.5 the enclosure is one number, and is not the integral in about one
  draw of five where the edge starts under 1; at a drawn level, in about one of two hundred;
- **a helix's image** at one piece and at three: 53 of 80,000. At the counts a round really uses (16, doubling;
  `round_pieces`): none of 440,000.

The misses are ulps of the edge's term, and a face adds the pad of its edges' envelopes over them, so no body is
known to have been measured wrong. Closed by the edge's pieces tiling its span at `f64` places
(`taylor::pieces_between`), and each difference of two of them being enclosed.
