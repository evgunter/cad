---
id: a-reference-whose-version-the-folder-no-longer-holds-reads-no-standing
kind: issue
title: A reference whose version the folder no longer holds reads no standing
status: open
opened: 2026-12-04
priority: P2
cost: E
---


`viewer::parts::Standing` (`crates/viewer/src/parts.rs`, the enum and
`StoreRead::standing`) has `Current`, `Behind`, `Gone`, `GoneOrDamaged`
and `Damaged`, read off the head: it never asks whether the folder still holds the version a
reference pins. So once the folder stops holding a drawn instance's
version (its store was dropped, or a clone left out the store, and the
part's file has moved on), the instance reads `Ok`, because the memo
serves the pinned content (IDENTITY DI2). Its standing reads `None` or
`Behind`. Nothing tells the person that the folder no longer holds the
version until a save writes it back from the evaluation
(`DocSession::save`, `HeldParts`) or a fresh open refuses `NotHeld`.

Found in review of PR 8217 (the unit that made the memo ungated and Save
write back from the evaluation). It belongs to the store read's standing
(unit 1's ground, `StoreRead::taken` and `StoreRead::standing`), not that
PR. A not-held arm would need the read to record, for each referenced pin,
whether the versions area holds it. The read already resolves heads, so
this costs one `marked`/`kept` probe per referenced pin.

The rows that show the gap: `save_and_fork_doors::a_save_writes_back_a_version_only_the_evaluation_holds`
draws the post `Ok` after its version left the folder;
`review_gui4_r1::r1_the_memo_bounds_scan_at_resolution…` does the same
for a removed part file.
