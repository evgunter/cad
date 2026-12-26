---
id: a-slot-labels-separator-has-no-home-the-viewer-can-read
kind: issue
title: editor-core: a profile slot label's ' · ' separator is a literal the viewer cannot read
status: open
opened: 2026-12-03
priority: P4
cost: C
---

Found in review of chrome/driven-shape (PR #8174).

`SlotId::label` (`crates/editor-core/src/node.rs`, the `Self::Profile`
arm) writes a profile argument's label as
`format!("loop {loop_} step {step} · {}", arg.label())`, so the ` · `
separator is a literal inside the format string. The viewer's profile
editor draws a step's `edit <var>` doors on one line, separated by the
same mark (`EDIT_DOOR_SEPARATOR` in
`crates/viewer/src/pane/properties.rs`). Because the label's separator
has no name it can import, the viewer keeps its own copy, and nothing
keeps the two the same.

The fix: give the separator a named `pub const` in editor-core, used by
`SlotId::label`'s profile arm and read by the viewer's
`EDIT_DOOR_SEPARATOR`. It was not done in chrome/driven-shape because
`node.rs` is this program's territory.
