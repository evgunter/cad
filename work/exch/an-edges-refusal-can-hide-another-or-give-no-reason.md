---
id: an-edges-refusal-can-hide-another-or-give-no-reason
kind: issue
title: An edge's refusal at import can stand before a decided one, or offer no ε_in without saying why
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading, in the review of PR 10897, and not on a file. Three places
where the refusal of an edge whose printed curve does not lie on the curve
built for it says less than the import knows:

- **A decided refusal gives way to an unsettled one**
  (`crates/step-import/src/build.rs`, `Unread::or`). Where one description of
  an edge was left unsettled and a later one refuses, only a proved miss is
  told before the unsettled reading. Any other refusal that is definite and
  carries a lever of its own (a section in the band, whose ε_in or tolerance
  can be moved) is dropped, and the reader is told only that a distance was
  not settled.
- **A rim cut across a neck gets no reason** (`build::read_back`). The refusal
  says how far the file's statements miss each other and offers no ε_in. It
  does not say that it is the built edge that runs out behind the printed one,
  nor that this is why none is offered.
- **`AgreesAt::NotOffered` holds two reasons and prints neither**
  (`crates/step-import/src/interpret.rs`): no bound was found that holds the
  whole printed curve (`build::agrees_at`), and the bulb above.

Done when `NotOffered` is one variant a reason, each said in the refusal as
`AsLongAsTheEdge` is, and `Unread::or` either tells a definite refusal with a
lever or says that there is one.
