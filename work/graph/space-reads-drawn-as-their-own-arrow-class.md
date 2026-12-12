---
id: space-reads-drawn-as-their-own-arrow-class
kind: unit
title: Draw every space read as an arrow of its own class, which evaluation does not schedule by (Ev's C on PR 8567)
status: parked
opened: 2026-12-06
priority: P2
cost: M
refs: [8567]
blocked_on: [space-reads-escape-the-edit-doors-cycle-check]
---


Ev chose (C) on PR 8567 (comment, 2026-12-06): "i think C? that other
kind of arrow does sound useful. it can be a followup rather than
something to do now, though." PR 8567 merged with (B): every node but
the world is a box, no arrow leaves a space, membership is marked on
selection in both directions, and a space wears no status.

**This unit:**
- Every space read gets its own `ArrowClass`, with a line style
  distinct from the three that exist. That covers a read of a
  `new_space()` and of a construction's own space; the world has no
  box, so its reads draw nothing.
- Evaluation schedules by every other arrow. The cones follow
  evaluation arrows only, so "what an edit recomputes" stays true.
- The result DAG (GQ2) is the graph without the space reads.
- Keep the members-on-select mark: an arrow says which placement
  targets the space, and the mark says what is in it. A fillet of a
  placed copy is in the room but no arrow reaches it from there.
- Reword the G6 sentence PR 8567 added. Designer A's wording from the
  fork is a starting point: "The arrows are acyclic, space reads
  included, and the edit door holds them so … The cones follow the
  arrows evaluation schedules by."
- The layout's DAG precondition needs the kernel's cycle check to
  cover space reads first, hence the block.
