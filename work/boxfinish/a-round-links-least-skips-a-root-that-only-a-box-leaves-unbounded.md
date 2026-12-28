---
id: a-round-links-least-skips-a-root-that-only-a-box-leaves-unbounded
kind: issue
title: A link's least offset along a segment skips a root that only a box leaves unbounded, and says nothing of it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**By reading, 2026-12-25; no pose reaches it yet.** `Link::lowest_on`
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
