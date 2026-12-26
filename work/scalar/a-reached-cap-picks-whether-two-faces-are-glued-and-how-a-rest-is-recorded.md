---
id: a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded
kind: issue
title: A reached cap picks whether two faces on one carrier are glued
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`docs/DESIGN.md` `[failure]`: a cap decides whether there is an answer, never
which. A reader in `topo` takes an answer where a cap left it none. It was found
by reading, and no input is known for it at the caps' own values.

**The rest is a row of its own**: a cap that decides how a rest is recorded builds
a wrong body, `a-rest-whose-area-is-not-read-finishes-with-no-finding` (P0). This
row is the glue.

- **The glue.** `boolean/glue.rs` (`Stand::Meet | Stand::Unread`) treats two faces
  on one carrier that nothing shows apart as two that meet. What can leave the
  pair unread: `CELL_DEPTH` and `CELL_VISITS` (`spline_region.rs`, a vertex placed
  in a spline face), and `MAX_DEPTH` (`pieced_arc.rs`, a vertex against a spline
  edge). The same is done of a pair left unread in band, on purpose
  (`census/one_carrier.rs`, `stopped_on_a_limit`).

The three constants refuse everywhere else, and are marked `unsettled` on this row.
**Settled where** the glue tells a cap from a reading in band and refuses it, or
where it is shown that what it takes is the same either way. They are then caps.

**What a wrong pick costs, by reading.** A face that the other operand
never touches ends on the other's surface record, and any face that shares its
record moves with it. The pair is already decided one carrier over both faces, so
the move is under ε. That is what
`work/oneround/a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet.md`
measured on two planes, before the glue asked whether the faces meet: both unions
built, on different records. By its reading the pair can also change which side's
record a pair that does meet keeps. So it is a shared record, and no wrong body
was found. The review of PR 10977 read the same, and ran no glue.

**P2** because no input is known at the caps' own values, and the cost is a
record.
