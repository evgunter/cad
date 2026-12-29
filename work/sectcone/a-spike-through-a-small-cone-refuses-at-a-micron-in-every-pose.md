---
id: a-spike-through-a-small-cone-refuses-at-a-micron-in-every-pose
kind: issue
title: One millimetre-sized cone through another refuses at ε 1e-6 in every pose tried
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band]
---

The union of two cones that cross at right angles, clear of every tangency, is
refused at ε 1e-6. The refusal is the ruling sweep's: `RulingRead::Discriminant`
escalates (`crates/geom-brep/src/pair_section/ruling.rs`), and its margin is
always the band's upper edge to ten places (9.9999999994e-6 against 1e-5).

A frustum stands on z = 0: 15 mm wide there, and 8 mm at 40 mm up. A spike along
x from the frustum's axis, 30 mm long, goes out through its side. Its axis is at
12, 15, 18, 22 and 26 mm up, and 0, 0.7 and 2 mm to the side: 15 poses.

| The spike's radius, at its two ends | ε 1e-6 | ε 1e-7 | ε 1e-9 |
|---|---|---|---|
| 4 and 3 mm | 0 of 15 build | 15 | 15 |
| 5 and 2 mm | 0 | 15 | 15 |
| 3.5 and 3.4 mm | 0 | 0 | 15 |

The first pose ten times as large builds at 1e-6. So it is a matter of size over
ε, and the nearer the spike is to a cylinder, the smaller the ε it fails at. That
points at something far off on the two infinite cones, and not at the crossing
itself: a real rod in the spike's place builds. That is a guess.

Found by `every_pair_of_kinds_with_a_cone_or_a_ring_is_carved`
(`crates/sweep/tests/a_fillet_beside_a_cone_or_a_ring_is_carved.rs`), which takes
the pair ten times as large.

## Done when

The table's poses build at 1e-6, or refuse at a ruling that is on the bodies.
