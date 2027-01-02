---
id: a-links-least-is-asked-of-an-edge-alone
kind: issue
title: A link's least along a segment is asked of an edge's link alone, and is built for a vertex's too
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2027-01-02
branch: pointlink/an-edges-least
pr: 12523
---


`Link::lowest_on` (`crates/topo/src/link.rs`) has one caller outside test rows, a gap of two edges (`link_reads`,
`crates/editor-core/src/eval/measure.rs`), which asks it of `Link::on_edge`. A vertex against an edge is read by the
edge, and two vertices by `Link::offset`. Checked by a run, 2026-12-27: with a panic where a vertex's link is asked,
all 3,894 of `editor-core`'s fast tests pass (run 52102027568; its slow rows were not run).

An edge's link has two planes and one line. Every other ray is a seam: it parts the wedges of one face, and is nowhere
nearer than the face's plane. So the ties of rays, the seams, a line's other half, the apex, and what
`past_lost_roots` says of them serve no gap. They make most of a function of some 500 lines, and hold two faults:

- **A hole in the count of lost roots.** `counted` leaves out a ray that is a seam, and a ray that is a line's second
  half. Where the first half is a seam and the second an edge, neither is counted. By reading: `corner_fan` lists a
  seam opposite the last bound of a 270° corner. The review of PR 11849 aimed a search at it and found no miss.
- **Two ties read as one over a boxed link.** `point` asks whether the segment's six numbers are points and not the
  link's, so an exact segment at a boxed link is joined in band, and `twin` reads the middle of two roots that stand
  far apart. The block below z = s without the quarter x, y > 0, its vertex at (0, 0, s), s in [0, 5.778e-3], and the
  segment (-0.295, -0.129, -0.297) to (-0.144, -0.011, -0.518): the answer is [-0.302778, -0.297], and the member at
  s = 5.778e-3 reads -0.313214. Eight of 20,000 segments drawn there miss (the review of PR 11849).
  Asking `point` of the link's numbers too cures it, and costs an edge's link: over 432 readings, all at a box of no
  width, 9 stand farther under the least, 8 of them at an edge, at the most 5.6e-7 where it was 5e-14, and 9
  derivatives lose their bound.
  `work/censusread/links-joins-ties-an-in-band-reading-at-a-point-scalar-and-not-over-a-box.md` is about the same line.

What an edge's link pays for the vertex's part, and what the vertex's still lacks (the review of PR 11942):

- **`meets` serves an edge's link nothing and keeps boxes open.** It prunes the ties of rays, and an edge's link has one
  line. Its own readings in band are what leaves the box open: of 360 `Interval` boxes drawn at two seeds, 80 and 78
  stay open, and 39 and 40 with `meets` answering `None` always. No member was missed so (6,528 under settled boxes).
  Nine documents of one gap, driven, kept their counts of leaves.
- **A settled box of a vertex's link can hold a member that is left open**: 29 of 2,082, by `OffsetTie`, the six looked
  at on segments a few ε long. Every value was in the box. At an edge's link none of about 27,000 was. So "nothing is
  left open at any member" holds of an edge's link alone.
- **`Round::lowest_on` answers a lost root in its own way**, and reads the segment's end as `x0 + (x1 − x0)`, where
  `Link` reads `x1`. It reads both ends by themselves beside it, so nothing is lost by it.

**The cure, if no reader will ask a vertex's link**: the least becomes a door that only an edge's link has, and all
that serves rays and seams goes. PR 11868 left the seams out of the ties, which made a gap of
two edges much nearer; what it added goes too.

**The first step**: look for such a reader. Looked at on 2026-12-27, open rows and pull requests by name: none asks for
one. `atrest/gap-reads-no-curved-cell-below-a-face` wants curved edges and cells beside curved faces, and
`atrest/an-f64-dual-tangent-carries-left-and-right-slopes` states shapes at a block's corner, which are test rows.
Branches with no pull request were not looked at. If there is a reader, the cure is instead one value for each line,
with its halves and whether it is a seam, and the gathering of lost places in a home of its own: both are built, on
`boxfinish/a-lost-root-probe-fix` (d97b56020c49), with the first fault cured.

## Who asks, and what is wrong today (2026-12-28, by run; no code)

- **One place reads the least**: `link_reads` (`crates/editor-core/src/eval/measure.rs:1513`), for a cell that is an
  edge. A vertex against an edge is asked the other way round. All other callers are test rows.
- **At a vertex's link it is wrong.** A block below z = s without its quarter x, y > 0, s in [0, 5.778e-3] at
  `Sym<Interval>`, its inner corner's link: of 1,500 drawn segments, 2 miss a member and none refuses. From
  (-0.4907, -0.3165, -0.2132) to (-0.1944, -0.2351, -0.3025) the box says [-0.305105, -0.302481], and a member reads
  -0.305300. No document shows it, since none asks a vertex's link. At an edge's link none is wrong in 285,700 members at
  `Interval` and 9,300 at `Sym`.
- **At an edge it costs reach**: of 360 boxes drawn at an edge, 80 and 78 stay open for the readings that serve rays. None
  of nine documents changed its leaves by it.

**Proposed**: the least is a door that only an edge's link has. `Link::on_edge` gives a type of its own that has
`lowest_on`, and `Link` loses it. The ties of rays, seams, half lines and the apex go, with `meets`, the joining of near
roots and `past_lost_roots`' terms for them. Two planes, one line and their nearest points stay. The risk is the
derivative at an end where the segment starts on the edge, which the same candidates feed: hold it by a draw of old against
new at an edge, by values, records and slopes.

## Closed (2027-01-02)

`Link::on_edge` gives an `EdgeLink` (`crates/topo/src/link/edge.rs`), which alone has `lowest_on`; a vertex's link has no
such door, so both faults above have no place left. The candidates are the ends, each plane's crossing, the line's nearest
point and the two roots of each pair of planes. `past_lost_roots` answers for the planes and the line.

Old against new, by a draw at edges (turns from 0.05 to 6.0 and beside a quarter and a half turn, segments at, beside and
across the faces, the edge and the bisectors), 12,000 segments at two seeds: the PR's body has the table.

- **Values**: at `f64` within 2.5e-16. Over boxes no member is missed, and none that was settled stands open.
- **Records**: 274 of 12,000 `f64` readings, 838 of 6,000 boxes at a boxed edge and 621 of 6,000 at an exact one that
  stood open are settled.
- **Slopes**: at `Dual<f64>` 45 of 12,000 differ, at a kink or on the boundary within the band.
- **What is worse**: 14 boxes of 12,000 stand farther under the least, and 2 refuse where they answered
  (`an-edges-least-reads-a-root-wider-than-its-segment`). Over `Dual<Interval>` a slope at a segment's end within the band
  of a face is left out in more boxes than before, 82 where 58 were, by a fault that stood
  (`a-links-offset-on-its-boundary-is-no-enclosure-of-the-signed-offset`): the readings that went had widened it to cover.
