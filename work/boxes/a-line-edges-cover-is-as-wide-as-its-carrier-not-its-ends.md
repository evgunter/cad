---
id: a-line-edges-cover-is-as-wide-as-its-carrier-not-its-ends
kind: issue
title: A line edge's cover is as wide as its carrier read over its span, not as tight as the chord of its ends, so interval floors read the carrier's width
status: closed
opened: 2026-11-09
closed: 2026-12-24
pr: 10137
priority: P2
cost: M
---


`topo::cover::edge_cover_over` hulls the carrier's cover over the span (`geom::Curve3::cover_over`) with the edge's two ends. On a line the true edge is the segment between its ends, to the certification residual. At the `Interval` lane, though, the carrier's points `o + d·t` are as wide as `d`'s width times `|t|`, so the cover is wider than the chord of the ends that the boxes read before PR 6399. A consumer that reads the cover's centre, such as the pair extent `bool_plane_offset` reads its offsets at, inherits that width. `docm2_part_interval::a7_the_width_ladder_…`'s floor moved one rung (ε/32 → ε/64) because of it (closed `work/green/main-red-docm2-a7-ladder-escalates-at-eps-over-32.md`).

The design reads an edge through its cover, with no kind match in topo (`[one-way.places]`). A tighter line reading therefore belongs in the cover. One shape: intersect the carrier's span cover with the ends' hull widened by the edge's certification residual. Another: centre a ball on a thin point and carry the width in its radius. Either way, measure what it buys on the docm2 ladder first.

(BOXES nightly-reds triage, 2026-11-09)

## Closed by PR 10137 (2026-12-24)

A straight edge's cover is the segment between its two ends
(`geom_brep::session_box::edge_cover`), and its carrier's points are not in it.

**Nothing is widened by the certification residual.** The edge is the segment
between its vertices. The residual is how far the stored line stands off it, so
it is the line's and not the edge's.

**What it buys.** `kitchen_sink#v18` over a box, with the box-scalar leaf switch
deleted: it refuses at ±5e-5 to ±1e-3 m with the cover as it was, and certifies
in one leaf with this one.

**The ladder cannot say.** `a7_the_width_ladder_…` left `docm2_part_interval`
with PR 8496, which moved that suite to `Sym<Interval>`. The row that is left
widens the document's height by ±1 cm. Measured on `cf67829095`, it passes at
every half-width tried from 1 cm to 20 cm, with this cover and with the old one
alike. So there is no floor to pin again.
