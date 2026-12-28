---
id: a-round-links-least-skips-a-root-that-only-a-box-leaves-unbounded
kind: issue
title: A link's least offset along a segment skips a root that only a box leaves unbounded, and says nothing of it
status: closed
opened: 2026-12-25
priority: P0
branch: boxfinish/a-lost-root-is-bounded
pr: 11849
cost: M
closed: 2026-12-27
---

**By reading, 2026-12-25** (poses and a document that reach it: last section). `Link::lowest_on`
(`crates/topo/src/link.rs`) reads the least offset along a segment as the least
over candidate roots, and skips (`continue`) a root that is poison or
unbounded. A quotient is poison only where its denominator is zero at every
member, which is a fact of each of them. Where the denominator only straddles
zero the quotient is unbounded, and the members that do not vanish it have the
root. Nothing on the record says that it was skipped. Each root is given in two
forms, so both have to be unbounded for one to be lost; if one is, and it is the
least at a member, the answer over the box is above the member's.
`Round::lowest_on` beside it does what is owed: where its least has no bounded
place it reads every point of the segment.

**Read and passed** (the sweep of PR 11155). Each of these tests finiteness only
to skip what is poison, or falls back on something that claims less:
`line_runs`, `splitting::classify::reach_not_across`, `census::depth_gap`'s
`greatest`, `nearest_offset` and `toward`, `lean`'s `least` and `claimed`,
`cover`'s two, `boolean::carrier_touch::parting`, `boolean::sectors`' crease
lever, `offset_derive`'s root (its sine is decided first),
`spline_trim::refined`, and `stands::across_edges`, where an unbounded meeting is
read and leaves the search open. `side_reader::loop_aim`, `shell_witness` and
`solid_contain` have no such test. **Not read one by one**: `injective`,
`clearance` and `chart_region`, whose tests are on `f64` ends of an enclosure.

**Done when** a row draws boxes about a lost root and reads every member, and
what a box alone leaves open is said.

## Read 2026-12-26 (nothing run)

**Who calls it.** Outside test rows, a search for `lowest_on` finds one caller of `Link::lowest_on`: the edge
cell of the measure in `crates/editor-core/src/eval/measure.rs` (`link.lowest_on((ends[0], ends[1]), band)`). The
callers in `topo` (`Distance::off` in `link.rs`) and the other one in `measure.rs` are of `Round::lowest_on`, by their
arguments (no band). So what a lost root can make too large is a measured distance along an edge, and no Boolean's
decision reaches it by this name.

**The skip stands as filed**, and is over every candidate alike: the segment's own nearest point to the apex, each
plane's and ray's nearest parameter, and each pair's tie. The planes' ones are quotients in one form alone
(`nearest_t`, and `(a0 - b0) / (a1 - b1)`): only the quadratics' roots are given twice. So for a plane, or a pair of
planes, whose run along the segment straddles zero over the box, one unbounded quotient is enough to lose it.

A source check in `link.rs`'s tests lists the line `if t.is_poison() || !t.is_bounded() {` in this
function's body, so a cure that rewrites that line has to look at that test too.

**Next step:** a row at the measure's edge cell, with a segment nearly parallel to a face of the link (likely the
cheapest pose, since it needs one quotient).

## Found by running 2026-12-27: P0

**A lost root gives a false enclosure, at an edge link too**, which is the link that the measure of two edges reads
(on main `86874631adc`, by a probe that is not in the tree). Smallest pose: the block `[-10, 0]³`, `Link::on_edge` at the
edge x = y = 0, read at (0, 0, -5). The segment runs from (-0.1, -0.1-h, -4) to (-0.1+[-h/2, 3h/2], -0.1, -3). The answer
over the box misses a member's by h/3, for h from 1e-2 to 1e-5. In an aimed search 56 of 38,190 boxes miss at the edge
link and 590 of 31,208 at a vertex link, by up to h/2. It took a segment that runs partly along the block's edge, away
from the point that the link is read at.

**A document whose assertion holds falsely** (same main). A block, `[-2, 0]²` by 10, and an extruded triangle turned
249/1000 about x and placed at (0, -0.1-h, 6), h = sin(2π/1000). One parameter s moves one sketch vertex, to
(-0.1 + s, 1), s in [-h/2, 3h/2]. The gap from the block's edge at the origin to the triangle's start-cap edge is
asserted to be at least -(0.1 + h/4) = -0.101570786. Over the box the gap reads -0.1, and `drive::assertion_at` answers
`Holds`. At the low end of s it is -0.102094381, and the answer there is `Violated`. No drive's certificate has been shown false:
a leaf would have to hold both the s at which the quotient's denominator vanishes and an s below zero, and the splits
part those.

**The cure**: what a lost root can be worth is bounded, and the answer is widened by it. No new point is read, and no
new question asked. Being built on `boxfinish/a-lost-root-is-bounded`.

**What hides the fault.** Where both ends move, the end `t = 1` is read as `x0 + (x1 - x0)`, which widens `x1` by `x0`'s
own width and covers the lost root. The point nearest the block's edge covers others.

## Closed (2026-12-27)

`past_lost_roots` (`crates/topo/src/link.rs`) takes the answer's low end down by what the roots without a place can
hide, and holds the proof. Nothing new is read, and nothing refuses. Rows:
`a_links_least_covers_a_root_its_box_gives_no_place` in `topo`, and
`an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it` in `editor-core`. The document's drive
certifies 19 leaves of 64, as before.
