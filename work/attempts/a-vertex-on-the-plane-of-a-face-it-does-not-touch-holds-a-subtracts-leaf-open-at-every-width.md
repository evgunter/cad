---
id: a-vertex-on-the-plane-of-a-face-it-does-not-touch-holds-a-subtracts-leaf-open-at-every-width
kind: issue
title: A vertex that crosses the plane of a face it stands clear of holds a subtract's leaf undecided at every width
status: open
opened: 2026-12-24
priority: P2
---

The tilted cut with a pocket
(`crates/editor-core/tests/a_tilted_cut_with_a_pocket_parts_nowhere.rs`),
driven with the read door open and 64 leaves: 45 leaves certify, and two, each 2.4e-8 wide,
stop at the drive's depth on either side of lift −0.15. Both stop on
`topo::ReduceRead::VertexFaceSide`, at the second subtract; the row's own
document shows it at a half-width of 1e-7 and of 1e-3 about that lift.

There the slanted wall's end `(0, 0.3 + 2/3·lift)` crosses the plane of the
pocket's roof, `y = 0.2`. The roof runs from `x = 0.4` to `0.6`, and the wall
stands 0.14 over it. Nothing touches. The sign does turn, so no smaller leaf
decides it: **the drive can never certify a box that holds this lift**, though
the body is the same on both sides.

The edge and the roof are a candidate because the edge's box, with its low
corner at that end, reaches the roof's. The search takes the side of the
edge's ends first. An undecided one keeps its escalation, though the pair
would read clear (`geom_core::k_stats::read_candidate` drops no escalation).

**Cure to weigh**: ask whether the edge and the face are apart
(`crate::separating::apart`) before the sides of its ends, as the section
pairs do. It moves which decisions an `f64` build takes, and so its record;
whether it moves a body is to be shown.

With the door shut the same drive leaves 15 leaves to the budget. One was read
(lift −0.284 ± 0.003): it stops on `geom_brep::SpanRead::EndChord`, whose
enclosure starts at 0.0 there and which decides with the door open.

- 2026-12-24 — **The same where a solid's point is read** (`SolidPointRead::OnPlane`):
  two bodies side by side, never nearer than 0.35, slid until a corner of one
  crosses the plane of the other's wall. The leaves past that slide are refused
  as a turn, though the body is one (`two-bodies-on-one-plane-that-never-touch-…`,
  its second pose, 8 of 16 leaves).
