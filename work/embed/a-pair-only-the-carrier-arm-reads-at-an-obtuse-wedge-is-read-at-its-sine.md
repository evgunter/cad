---
id: a-pair-only-the-carrier-arm-reads-at-an-obtuse-wedge-is-read-at-its-sine
kind: issue
title: A pair only the carrier arm reads, at an obtuse wedge between 1 and 1/sin θ bands wide, refuses: the carrier reads the wedge's sine where a plane between the faces reads one
status: closed
closed: 2026-12-14
opened: 2026-11-30
priority: P3
cost: E
---

**Closed: superseded** (2026-12-14): `[topology.tiers]` no longer reads an angle between the faces beside what they share; the question asks each part off the shared cell its distance to the other face (`topo::clearance::part_distance::distance_to_face`), whatever the wedge, so there is no carrier-arm sine to read.

Found by `embed/near-run` (the unit
`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`).

`[topology.tiers]` reads the angle between two faces as one from a
right angle on. `injective::Opening::sine` (`crates/topo/src/injective.rs`)
does so where the two faces leave a separator to opposite sides
(`Opening::Between`: a plane through the shared edge, the edge's graph).
Under the carrier arm (`Opening::Off`, one face's carrier as the
separator, `departure`'s first separator) it reads the wedge's sine at
every angle: the carrier holds one face's ray, and a wedge `θ` and
`π − θ` leave it at one sine.

So a pair that only the carrier arm reads (the other face's cell is
presented with no zero side, so no plane through the edge signs it), at
a wedge `θ` past a right angle, whose narrower face runs between 1 and
`1/sin θ` bands out, is not certified where the text would certify it.
Pinned as it reads:
`injective::margin_reach_rows::a_wide_wedge_reads_one_under_the_plane_arm_and_its_sine_under_the_carriers`
(a strip 1.5 bands wide at 2.6 rad: certified with a plane, not with the
carrier alone).

Ruled on the unit's design note (EMBED orchestrator, 2026-11-30): the
under-read stays. Which side of a right angle a wedge is on is not a
fact the verdict hands the question, and the question decides none, so
it is not to be read from the outward normals and the sense bit. A fix
would be tier 3 keeping that fact with the edge's class.

No body is known to refuse by it: none in the suite file, the
`injective::` units or the tour's 85 stops.
