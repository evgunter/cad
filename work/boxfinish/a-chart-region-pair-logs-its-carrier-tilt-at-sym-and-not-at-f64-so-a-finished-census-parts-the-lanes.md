---
id: a-chart-region-pair-logs-its-carrier-tilt-at-sym-and-not-at-f64-so-a-finished-census-parts-the-lanes
kind: issue
title: A chart-region pair logs chart_region_carrier_tilt at Sym<Interval> where f64 logs none, so a ⊔ whose census runs at its node parts a drive's verdict vectors
status: closed
opened: 2026-12-06
priority: P1
branch: boxfinish/chart-region-tilt-lanes
pr: 9751
closed: 2026-12-22
---

Found by the gather-carries lane (BOXFINISH, PR 7723), measured on main
`f56fb4e1ea` with that branch merged in (commit `12746e1947`). In that
commit the `⊔` (`wire_assemble`) ended in its finished gate
(`topo::finish_assembled`) where every arrival came finished, so its census
ran and logged at the `⊔`'s own node at every lane. The current head keeps
main's placement, so this row is not live on main today. It goes live
wherever a `⊔`'s census runs at both lanes of a drive. On main that is the
taker's gate (`topo::take` at the box scalars, the held record relogged at
`f64`), so a document whose `⊔` is taken meets it there too.

**The row that showed it.** `editor-core`
`msolve14_run_scalar::a_part_instancing_document_is_admitted_to_the_range_search`
(`crates/editor-core/tests/msolve14_run_scalar.rs:2360`, the bolted
document). Its range search refused every interval as `FlipUnfounded`: a
flip with empty evidence at the interval holding the current value. The
exact verdict-vector comparison (`drive::certifying_vector`) failed.
`diff_verdicts` named nothing, because it reads no check.

**The node and what each lane logged.** One row of the vectors differed:
node ordinal 78 (`RecipeNodeId(MintId { ordinal: 78, .. })`), the document's
`⊔`. Its census pairs faces of two copies through
`chart_region::glued_pair_overlap`'s planar world-carrier arm (`chart_region.rs:1098`). At the first difference
both lanes had logged the same prefix: four `session_box_reach` checks,
then, for each pair read before it, `plane_eq_parallel`, `plane_eq_orient`,
`plane_eq_offset`, `carrier_plane_reach`, `chart_region_carrier_tilt`, the
`pcurve_line_chart_incident` run, `chart_region_orientation` ×2 and
`chart_region_area`. At one later pair:
- `f64` (the witness): `plane_eq_parallel` Zero, `plane_eq_orient`
  Positive, `plane_eq_offset` Zero, `carrier_plane_reach` Zero, then
  `pcurve_line_chart_incident` ×8, with **no `chart_region_carrier_tilt`**;
- `Sym<Interval>` (the leaf): the same four, then
  **`chart_region_carrier_tilt` Zero**, then `pcurve_line_chart_incident` ×8.

The leaf's row was the longer: 1,376,964 against 1,274,212 characters of
`Debug`. The lanes part at this pair and are not compared after it.

**Not traced: which branch of the pair's read skips the tilt at `f64`.**
`carrier_agreement` (`chart_region.rs:1461`) decides
`chart_region_carrier_tilt` unconditionally once it is reached, so at `f64`
this pair's read left the planar arm between `world_carrier` and
`carrier_agreement`, or reached the tilt by another path that logs nothing.
Candidates to check first:
- `pair_cover` refusing one face at `f64` (`FaceUncovered`), or
  `plane_frame` refusing;
- `declared_chart`'s bit-equality gate (`chart_region.rs:2603`), which
  reads two copies' planes as one chart at a point scalar and never over a
  non-point enclosure (`exact_pair`). That is a lane split of the same
  class, but it would skip `world_carrier`'s `plane_eq_*` too, and this
  trace logs those at both lanes.

**What done is.** Every chart-region pair logs the same decision sequence
at `f64` and at the box scalars wherever both lanes answer. Alternatively,
a lane-only shortcut decides nothing a box lane decides, as the drive's
verdict-vector equality requires. A row pinning it is the bolted document's
`⊔` census run at its node at both lanes, its verdict logs compared.
(gather-carries lane)

**2026-12-22: it blocks the switch's deletion, so P1** (a blocker takes
the band of what waits on it). With the box scalars' leaf finished, every
`⊔`'s census runs at its own door in both lanes. On
`boxfinish/delete-sweep-leaf-switch` the bolted document's lanes log one
vector at the nominal (13,492 decisions each at the `⊔`), and over
`± 1e-9` on the spacing they part there: at entry 416, after
`plane_eq_orient`, `plane_eq_offset` and `carrier_plane_reach` alike, `f64`
logs `pcurve_line_chart_incident` where the box lane logs
`chart_region_carrier_tilt`. The `msolve14` row above is red there and
green on main `325afd1c27`. (BOXFINISH switch-deletion lane)

## 2026-12-22: traced on main `1ac0456d8b` (BOXFINISH chart-region-tilt lane)

The bolted document's `⊔`, taken finished at `f64` and at `Sym<Interval>`
through `Held::finished`. The lanes log 13,488 decisions each and alike at
the nominal; over `± 1e-9` on the spacing the box lane logs 14,728, and
the first difference is entry 412. No lane escalates.

**The tilt is skipped by `declared_chart`'s bit-equality gate**
(`surface_bits_equal`, `exact_pair`), the candidate this row set aside.
The `plane_eq_*` and `carrier_plane_reach` entries before the difference
are Door 1's (`carrier_eq::pair_door_reading_over`), logged before
`glued_pair_overlap` is entered, so they say nothing of its branches. The
bolt and its pattern's first copy stand in one place. Of the 40 face pairs
asked, 24 (the two copies' faces) hold bit-equal planes at `f64` and read
in one chart with no tilt; over the box none does, since a coordinate of
each origin is an enclosure with width, and all 40 read the world carrier
and its tilt.

**It is the first of four differences on this document.** Each was aligned
in a scratch build, and with all four the lanes log alike (14,080 each)
over the box:

1. `chart_region::declared_chart`: above.
2. `chart_region::overlap_of_regions`'s `bit_equal_cyclic`: 24 pairs' trims
   are one polygon by bits at `f64` and go straight to the area. Over the
   box 8 are and 16 are not: those walk, touch along a collinear boundary
   and are answered by the interior witness. The answer is the same
   (`PositiveArea`), the decisions are not.
3. `curve_pair::span::Span::read`: a vertex at an edge's end. At `f64` the
   carrier's gap reads Zero; over the box it escalates and
   `curve_carrier_clear` reads Zero after it. The span's end answers at both
   lanes and rests on neither, and the carrier's record is spliced beside
   it (96 entries). `Foot::on_carrier` is named on
   `the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`.
4. `extent::EdgeReach::placed_at`: a reach placed at a point that reads
   equal to its own keeps its exact lever and is decided once; one that does
   not is decided at both bounds. The census's overlap corners read once at
   `f64` and twice over the box (576 entries).

## Closed

PR 9751 at cafe9f6f49. All four differences are gone at their cause: two
planes or cylinders under two keys take the authority every scalar asks;
the trims are matched, walked or witnessed as readings of one question
behind the reader door; a span's end is read before its carrier; and a
placed reach is decided at both bounds. The bolted `⊔` logs alike at `f64`
and over the box. Read by two reviewers over three passes; the switch's
deletion passes `msolve14`'s 20 rows on a merge with the head at
4070a702fd.

Left open, each with its row: the sphere, cone and torus pairs' authority,
the zero-trig channel, the exact-zero weight, the gap between two rays, and
the census caller whose second reading an escalated match hides.
