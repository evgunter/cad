---
id: a-named-selection-or-pose-that-two-seats-read-crosses-a-split-as-two
kind: issue
title: A named selection that two seats of one node read comes out of a split as two variables
status: open
opened: 2027-01-02
priority: P2
---

## Finding

A variable that two seats of one node read is re-authored at each seat when
the node crosses. `split` inserts the part's node with its reads written in
place, so each seat mints its own variable, and the name goes to one of
them. A clearance whose two seats read one named selection comes out of a
split with two selections, one of them unnamed: redefining the name in the
part moves one seat and leaves the other. Shown by running that document.

A pose, a source and a pick are written in place at each seat by the same
code, so they should go the same way. That is from reading, and no document
was run for them. A line of a profile cannot, since a node has one seat for
it. A point of a profile is carried as one variable, by the profile unit's
own rule in the same walk.

## The likely mechanism

After the insert, re-point every other seat of the inserted node that reads
the same variable at the first seat's image
(`DocEdit::SetParam` with `Operand::Var(image)`), as `reauthored` already
does for a selection whose readers are in different nodes
(`crates/editor-core/src/refactor.rs`, the remainder's readers of cut
material). One rule would then serve a selection, a pose, a source and a
pick.

## Done when

A clearance, and one node for each of the other three kinds, reads one named
variable at two seats, and split, inline and the round trip keep one
variable under its name.
