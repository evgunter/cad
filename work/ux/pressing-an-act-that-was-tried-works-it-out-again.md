---
id: pressing-an-act-that-was-tried-works-it-out-again
kind: issue
title: Pressing an act that was tried works it out again
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11044
priority: P2
---


Found while measuring PR 10917's frames (2026-12-25), on its head. An act that
a control offers is tried on a scratch copy of the document before it is
pressed. The trial ran over the landed evaluation alone
(`run_as_committed`, `crates/viewer/src/session.rs`, called by
`Bench::leaves_clear`, `crates/viewer/src/session/product.rs`), and what it
made was dropped with it. The press then began a run of the document, which
worked the same operations out again.

On the measured scene (a plate with three slow cuts) the window, once it had
landed, tried two acts one after the other on one thread, about 17 s of
boolean each. The press would be 17 s more: that is read off the code, and was
not timed. The same holds the other way round: a trial started again what a run
of the document was still making.

It is no regression of PR 10917's. Before it, too, a trial's result was
dropped.

**What a repair has to keep.** A trial is no state of the document, so it may
move nothing of what the store of kept results never drops
(`crates/editor-core/src/eval/kept.rs`), and may take none of the two places
that a node's versions have at once.

## Closed (2026-12-25)

A trial is a run of a kind of its own over the document's kept results
(`RunOf::Trial`), so what it made serves the press. It stays as long as whoever
offers the act holds on to it (`KeptResults::trying`), and is no state of the
document. PR 11044.
