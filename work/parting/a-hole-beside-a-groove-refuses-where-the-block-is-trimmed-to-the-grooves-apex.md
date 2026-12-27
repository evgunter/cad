---
id: a-hole-beside-a-groove-refuses-where-the-block-is-trimmed-to-the-grooves-apex
kind: issue
title: A hole beside a groove refuses RingOutsideOuter where the block is trimmed to the groove's apex: the parting leaves the hole on the wrong piece
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11920
priority: P1
cost: M
---


**Found** by the review of PR 11693, in about 3 % of its drawn operations on grooved bars, and the same on main.

**The least shape.** A block with a V-groove from below and one square hole through it, trimmed to the height of the groove's apex. The block's profile in `(y, z)` is `(0,0) (1.5,0) (2,1) (2.5,0) (4,0) (4,1.5) (0,1.5)` (`parted_merge_rows::NO_STEP`), 2 long in x. The hole is x 0.5 to 1, y 3 to 3.5. The tool is a box from z = 1 up, wider than the block. By hand the new top is two halves that touch along the apex, one of them with the hole.

The cut refuses `ResultInvalid { NotFinished { RingOutsideOuter } }`, from every first corner of the profile. So does the bar with a step on both sides that the review gave.

- With the hole on the other side of the groove, y 0.5 to 1, it builds, from every first corner.
- With the trim first and the hole after it, it builds on both sides. That is the way round.

**Where, by reading.** `slit::part_riders` (`crates/topo/src/boolean/slit.rs`) divides a face along a line whose ends reach its outline by a joint across the one loop. The piece divided off is a new face, and the rings of the old one stay on the old one, whichever side of the line they are on. Nothing in `slit.rs` re-homes a ring after such a division. `fate` does it for a face that a fate cut divides.

**The ring stack does not cure it.** `boxfinish/ring-stack-fix-3` at 34926e519de (PRs 11167 and 11263), which places a ring by its middles where a fate cut or a join divides a face, refuses the bar with two steps as main does, from all eleven first corners. It does not touch `slit.rs`. Its placing of a ring is the reader that a cure here can ask.

**Done when** the block builds with the hole on either side of the groove, from every first corner of its profile, and with a hole on each side.

## Closed (2026-12-27)

After a parting divides a face, along a line or a closed edge, each ring of the face goes to
the piece that holds it (`fate::home_whole_rings`). The block builds with the hole on
either side and on both, in every turn of the join's list
(`crates/sweep/tests/a_closed_rider_lying_in_a_face.rs`,
`a_line_divides_a_face_with_holes_and_each_goes_to_its_piece`), and the review of PR 11920
drew it from all seven first corners.
