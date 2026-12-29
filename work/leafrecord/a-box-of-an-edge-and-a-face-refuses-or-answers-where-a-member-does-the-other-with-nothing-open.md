---
id: a-box-of-an-edge-and-a-face-refuses-or-answers-where-a-member-does-the-other-with-nothing-open
kind: issue
title: A line's box refuses a touch with nothing open where a member answers it, and a conic's box answers a departure that a member's own walk refuses
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Two leftovers of the review of PR 11138, both on main before it (at
c0b974f2afc). By their records they are not one cause.

**1. A line that nearly touches a cylinder wall.** Over a box the pose refuses at
`PoseRung::Kappa`
(`crates/geom-brep/src/curve_face/pose.rs`), whose margin straddles zero, and
leaves nothing open on the record. A member answers `Tangent` with one meeting,
or is left open itself. So a leaf that holds such a box is refused with nothing
to split on. The review counted 276 members of the first kind in 771,000 boxes,
drawn about the band; main shows a like rate. Its draw is `probe_lines` in
`crates/geom-brep/tests/review_clear_probe.rs` on `review/clear-first`
(323e214e64, never merge).

**2. A conic that leaves a wall from an end of its span.**
`a_closed_box_reads_as_its_members::a_closed_boxs_departure_is_its_members` is
red at `CAD_FUZZ_SEED=0x53a620d8c0f34841`, eps 1e-9 (kind 1, draw
`0xcf904ae33107c9d1`), and green there at 1e-6. The box answers `Above`. A member
refuses by its own walk and leaves `ConicQuadricRead::SubClear` open. The row's
sibling for a crossing allows for such a member (`refused_by_its_own_walk`), and
this one does not. It is red at `CAD_FUZZ_SEED=0xf080b7692d96821a` too (kind 1, draw
`0xd9af92379e9d1e12`, main at `37e8b465ce3`), where the member leaves
`WallRead::WindowAtEnd` where the box reads `EndRunRead::At`. **Not decided:** whether the row should allow for it too, or
the departure should read past that window.

**Done** when a line's box that refuses at `Kappa` leaves its question open, and
the seeds above are green.
