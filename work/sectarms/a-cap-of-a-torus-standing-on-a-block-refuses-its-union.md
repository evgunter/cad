---
id: a-cap-of-a-torus-standing-on-a-block-refuses-its-union
kind: issue
title: A cap cut from a torus refuses to unite with the block it stands on: its rim is one fitted edge with one vertex, which no join copies whole
status: open
opened: 2026-12-30
priority: P0
cost: M
---


A torus (R 2, r 1 about `y`) is cut by the plane `z = c`, past its hole, and
the cap at `z > c` stands on its flat face: a dome. A block whose top is that
plane, wider than the cap on every side, is united with it. At c = 1.2, 1.7
and 2.2, in both orders, it refuses:

    Join(BooleanJoin(SingleSiteSectionLoop { count: 1 }))

This is with PR 12196 at `492d36b8011` and main at `5a55901dc9d`, ε 1e-9, 1e-6
and 1.37e-12. Main alone refuses earlier, at `EdgeCarrierUnsupported` with
`GermFrame`.

On that same tree these refuse too:

- the cap and a block on its own side, `c ≤ z ≤ 5`, holding all of it: the
  common part builds with the cap first and the union with the block first;
  each in the other order refuses (`SingleSiteSectionLoop`), as the block less
  the cap does;
- with the block under the cap, both differences and the common part:
  `FallbackExtentUnsupported`, on carriers "tangent or near-tangent";
- a block whose top's edge crosses the rim (`y ≤ 0.3`): the union refuses
  `CurvedPairUnsupported` at `InteriorLoopGuard`.

**What one vertex and one fitted edge do that two do not.** The cap's rim is
one closed edge (the cap has one edge in all). Its one vertex is the only site
on it, so both germs of the section are on one record, and the join asks
`closes_at_its_site` (`crates/topo/src/boolean/join.rs`) where a rim of two
edges is matched end to end and asks nothing. That table takes a closed edge
only where the joiner can copy it whole, and `copies_closed_edge`
(`crates/topo/src/chord_join.rs`) names a circle and an ellipse. The rim is a
fitted spline, so its cell is `SiteCell::Closed(None)`, no arm takes it, and the
record is left for the refusal. Read from the code; the run gives the refusal
alone. The half torus's ovals never meet this: each is two edges.

`work/sectarms/a-closed-spline-edge-of-both-solids-is-copied-by-no-joiner.md`
is the same missing copy for an edge that both solids have.

**Done when** the union builds in both orders at the sum of the two volumes, at
the three cuts and the three ε, and the block on the cap's own side answers in
both orders.
