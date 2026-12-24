---
id: a-bad-label-in-a-file-refuses-with-the-regenerate-recourse
kind: issue
title: A save file's bad label text refuses as Unreadable, whose recourse (regenerate the file) is wrong for it
status: closed
opened: 2026-10-01
priority: P4
cost: M
closed: 2026-12-24
---

A label in a save file whose text breaks the label rule (blank, a line break, a control character, a bidi embedding, override or isolate) is refused at the parse by `Label`'s `Deserialize` (`crates/editor-core/src/label.rs`), through `serde::de::Error::custom`. That is serde's `Data` class with no typed refusal recorded, so `persist::parse_err` lands it on `PersistError::Unreadable`, whose recourse is `REGENERATE_RECOURSE` — "a file this build cannot read". The file is readable; its label is bad, and regenerating reproduces it. The fix is a typed arm: either a `persist::refusal::record` path for a `LabelFault` (the channel is `DimensionError`-only today), or reading the text unvalidated and refusing in `validate_document` as a `SnapshotError` naming the node and the fault. Found in PR 3713.

Moved from WIREREFUSE to DOCTAIL on 2026-11-20, by `git mv`, when WIREREFUSE merged into DOCTAIL: WIREREFUSE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one DOCTAIL carries.

## Closed (2026-12-24, tracker clean-up): merged into `the-load-doors-refusals-are-held-to-no-shape-guard`

One lane does both in one change, and `the-load-doors-refusals-are-held-to-no-shape-guard` now carries what is left of this row.
