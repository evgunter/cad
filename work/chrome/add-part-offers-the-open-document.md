---
id: add-part-offers-the-open-document
kind: issue
title: Add part… lists the open document itself, and its add does nothing
status: closed
closed: 2026-12-24
opened: 2026-10-31
priority: P3
cost: E
---

## Finding

Found driving the viewer (2026-10-31; Ev: P3, "not show the document or visibly refuse it"). In an assembly saved beside a part, the **Add part…** chooser lists every document in the directory, the open document included (`assembly.pncad` beside `plate.pncad`). Adding the plate works. Clicking **add** beside the open document does nothing: no node, no message, and the chooser stays open (`part_listing`, `crates/viewer/src/pane/create.rs`). The chooser should leave the open document out, or say why it cannot be added.

## Closed

Already fixed, with no change here: `parts.rs`' `catalogue` leaves the
open document out by asking `Refusal::self_instance`.
