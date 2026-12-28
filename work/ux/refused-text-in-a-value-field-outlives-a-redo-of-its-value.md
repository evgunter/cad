---
id: refused-text-in-a-value-field-outlives-a-redo-of-its-value
kind: issue
title: text refused in a feature's value field still stands over the value that a Redo put there
status: open
opened: 2026-12-24
priority: P3
cost: E
---


## Finding

From the second review of PR 10160 (finding 7). Type `zz` over an
extrude's distance and press Enter: the text is refused and stays, with its
reason. Undo and Redo of a change to that distance leave `zz` standing
over a value that is another one now, and nothing says so. The profile
editor's fields let go of such text and the status line says it.

`Drafts::accepted` (`crates/viewer/src/drafts.rs`) releases the text on an
Undo or a Redo only where it is held on a profile step's slot, and
`Drafts::fields_gone` lets go of a slot's text only when its node is gone.
`crates/viewer/README.md` ("Keys") says of all of them that such text goes
with what the field was of.

## What would close it

One rule for both: the text goes, and is said, when an Undo or a Redo
changes the value of the slot it is held on, and stays when it does not.
