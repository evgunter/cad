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

## Read 2026-12-26 (nothing run)

Still so. `Drafts::accepted` names only `SlotId::Profile` slots on an Undo or
a Redo, and a test beside it in `drafts.rs` pins the other half: a text held
on `SlotId::Distance` is kept after `SessionOp::Undo`.

Where the rule can go: `accepted` is handed the op and no document, so it
cannot tell whether the value changed. `Drafts::fields_gone` can: it gets the
document after, and `Drafts::typed_for` is asked of the one before
(`app.rs`, both around the op). `TypedFor`'s refused entries carry the slot,
its words, the text and the step, and no value, so they would have to carry
the slot's value too. `TextWent::Changed` is already the word for a text
that goes while its node stays.
