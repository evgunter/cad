---
id: a-round-links-least-skips-a-root-that-only-a-box-leaves-unbounded
kind: issue
title: A link's least offset along a segment skips a root that only a box leaves unbounded, and says nothing of it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**By reading, 2026-12-25; a pose reaches it (below, 2026-12-27).** `Link::lowest_on`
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

## A pose, 2026-12-27 (run on main 86874631adc)

The block `[-10, 0]³`, `Link::at_point` at its vertex `(0, 0, 0)`. The segment runs from `(-1, -1 - h, -5)`, exact, to
`(-1 + [-h/2, 3h/2], -1, -4)`: one coordinate of one end moves. At h = 0.01 the `Interval` answer is `[-1, -1]`, and the
member whose end is at `-1 - h/2` reads `-1.003333333` at `f64`. It is missed by h/3 at h = 1e-2, 1e-3, 1e-4 and 1e-6.
The low end is too high, so the gap is less than the least that the box answers.

The root lost is the tie of the planes x and y, `-(a0 - b0) / (a1 - b1)`, whose denominator straddles zero over the box
and which is the member's deepest point.

**What hides it.** Where both ends move, the end `t = 1` is read as `x0 + (x1 - x0)`, which widens `x1` by `x0`'s own
width and covers the lost root. The point nearest the block's edge covers others. 57,864 random boxes at a square block's
edge link missed nothing. Vertex links and other wedges were not searched at random. No document is known to reach the
pose: it needs a slanted edge with one end moving, measured against a vertex.

**Not a cure to take without measuring:** reading the whole segment where a root is lost, as `Round::lowest_on` does.
An edge parallel to a face of a turned body has a denominator of zero but for rounding, so it would be read that way too.
