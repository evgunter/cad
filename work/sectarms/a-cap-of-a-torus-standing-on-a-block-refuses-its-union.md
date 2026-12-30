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

On a block on the cap's own side holding all of it (`c ≤ z ≤ 5`) the union with
the cap first, the common part with the block first and the block less the cap
refuse the same way. A block whose top's edge crosses the rim (`y ≤ 0.3`) builds:
its crossings are sites of their own on the rim.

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

## Traced: that gate is all that stops it

With `copies_closed_edge` letting a spline through, on that same tree, every
operation of the cap with each of those blocks builds at the right volume, in
both orders, at c = 1.2, 1.7 and 2.2 and at the three ε.

The gate also stands in front of a closed spline edge that both solids have.
Its germs ride no carried section, and `one_site_segments` reads that its two
germs turn opposite ways off a conic or a carried component. So it has neither
to read, and has to stay refused as now
(`join_ends_rows::a_closed_spline_edge_is_a_one_site_loop`). The cap's rim is an
edge of one solid alone, whose germs ride the pair's carried section.

Two poses beside it are other limits:

- a slab thinner than the cap on its own side (`c ≤ z ≤ c + 0.25`), whose far
  face cuts the dome in a loop that crosses no edge: `interior-loop-cut-in`;
- a block whose bottom is at `z = -1`:
  `a-block-with-a-face-in-a-torus-node-plane-refuses-a-cap-that-is-nowhere-near-it`.

**Done when** the union builds in both orders at the sum of the two volumes, at
the three cuts and the three ε, and the block on the cap's own side answers in
both orders.
