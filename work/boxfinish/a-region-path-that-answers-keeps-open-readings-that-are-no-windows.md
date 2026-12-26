---
id: a-region-path-that-answers-keeps-open-readings-that-are-no-windows
kind: issue
title: A region path that answers past an unread touch, an unread side or a window's own section keeps those readings open
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**Found by the review of PR 11148**, which lets what stands open in a crossing reading's
windows go with the answer of a path that has passed over them (`settled`,
`crates/topo/src/region.rs`). By reading, three more kinds of open reading stay on the
record though a closer crossing answers past them the same way:

- an unread touch: the crossing reading answers, over a pair it could not tell from a
  touch, and `meetings` offers it as an unread meeting;
- the side of the leg's section that a found meeting lies on, where the reading left no
  window (`MeetSide::Unread`);
- the section that a window's own middle lies on, read by `meetings` after the crossing
  reading (`on_leg`).

**Measured** by the review's hunt (`crates/topo/src/region/hunt.rs` on `review/rays-walk`):
random faces on a sphere, a torus, a cylinder and a cone, each point asked over a box and
by each path alone. Of 86,551 paths that answered, 62,330 left nothing open. The other 28%
left something, and which kind was not counted.

**Not known:** whether a document certifies over fewer leaves for it.

**Done when** the hunt's open readings are counted by kind, and each kind either goes with
the answer, on the argument at `settled`, or is shown to be what the answer rests on.
