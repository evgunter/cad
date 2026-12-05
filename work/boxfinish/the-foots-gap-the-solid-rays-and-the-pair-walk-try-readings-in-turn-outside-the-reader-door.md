---
id: the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door
kind: issue
title: Foot::on_carrier, the point-in-solid rays and the Boolean's pair walk each try readings in turn outside the reader door, so their routes are on a leaf's record
status: parked
opened: 2026-12-05
priority: P1
cost: M
blocked_on: [an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log]
---


Decided on PR 7700 (Ev, 2026-12-05; `docs/ERROR-DESIGN.md` E6): a
reader that tries sufficient readings in turn owns its attempts,
records its answer once, and hands its caller nothing but that
answer; one door in `geom_core::k_stats` is where code may catch an
undecided reading and try another. The door and the side reader's
move through it are
`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`.
This row is the readers of the same kind that the designers named and
that unit leaves outside the door:

- `Foot::on_carrier`: a gap's escalation is left on the node where the
  clearance read after it answers the question.
- The point-in-solid rays (`solid_contain`), beside the side reader's.
- The Boolean's pair walk: pairs it examined and found apart are
  logged, so a box scalar's extra pruning candidates lengthen the
  record with no decision turned.

For each: what the question is, what the reader hands back (all of it
recorded, nothing else escaping), and a row that drives a document
over a box where the attempts differ from the witness's and the leaf
certifies. The census of catches outside the door stays at zero with
these inside it. A reader whose "answer" is more than a sign (a set
of pairs, a foot) records the whole of what it returns: that is the
condition E6's text is sound on.

One of the gates of `a-parted-leaf-panics-once-its-known-causes-are-closed`.
(BOXFINISH orchestrator)
