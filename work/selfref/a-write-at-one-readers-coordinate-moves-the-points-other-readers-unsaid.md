---
id: a-write-at-one-readers-coordinate-moves-the-points-other-readers-unsaid
kind: issue
title: Writing one reader's coordinate moves the point's other readers, and nothing says so
status: open
opened: 2027-01-02
priority: P2
---

## Finding

A coordinate of a point that several steps read is a slot of each of them
(`SlotId::Profile` with `StepArg::Coordinate`), and there is one number
behind all of those slots. `SetParam` at one reader's slot therefore moves
the point for every reader (`crates/editor-core/src/edit.rs`, `set_slot`),
which is what sharing a point means. Nothing in the answer says that it did:
the edit's maintenance report is empty and the viewer shows nothing, so a
person who edits one circle's centre sees another circle move.

`SetVarValue` on a name does not surprise in this way, since the person
wrote the name. A line's slide or spin that two revolves read has the same
gap, as has any other shared definition written at a reader's slot.

## Done when

A write at a slot whose number another reader shares says so, naming the
other readers, in the edit's report and where the viewer writes it.
