---
id: the-load-doors-refusals-are-held-to-no-shape-guard
kind: issue
title: persist: the load door's PersistError refusals are held to no shape guard, and Unreadable renders two stage prefixes and an unlabelled recourse
status: open
opened: 2026-10-02
priority: P3
cost: M
---

(RECIPE, found by `a-metadata-value-nested-deep-enough-kills-the-process`'s pin, PR 3909.)

## What

No suite holds `PersistError`'s `Display` (`crates/editor-core/src/persist/mod.rs`) to `test_utils::refusal::problems`: the editor-core and viewer `refusal_concision*` rosters render `EditError`, the feature tree, the refactor doors and the at-rest checks, and none renders a load refusal. Measured on a file holding a metadata value one past its bound (`crates/editor-core/tests/meta_nesting_bound.rs`, `a_file_nested_past_the_bound_refuses_on_the_smallest_stack`), `PersistError::Unreadable` renders:

> persist: this build cannot read the document (body line 760 column 13: the metadata value nests deeper than 128 levels of lists and maps at line 760 column 13) — regenerate the file from its source recipe with a current build (every saved document replays from source; this kernel is unreleased and writes no old-format files)

and `problems` reports three faults: the stage prefix `persist:`, the stage prefix `body line 760 column 13:`, and no recourse (the regenerate advice is unlabelled and is not one of `BARE_RECOURSES`). The place is said twice, too.

## What would close it

A load-door roster over every `PersistError` arm (and `SnapshotError` through `PersistError::Snapshot`), rendered as the edit roster renders `EditError`, with the arms rewritten to the standard or admitted by exact id under a filed row. The bad-label arm (merged in below) has a recourse that is wrong rather than missing; read it first.

## The metadata reader records no typed refusal

The expression reader records its depth refusal through
`persist::refusal::record`, so the door raises it typed as
`PersistError::Dimension` and states the place once. The metadata
reader (`meta::read_nested`) shares its depth guard
(`persist::nesting::descend`) but has no load-door arm to carry a
`MetaError`, so a metadata value past its bound reaches the door as
the `Unreadable` prose quoted above, place doubled. A typed arm for it
belongs with this roster.

## Re-homed at RECIPE's close (2026-10-11)

Moved to DOCTAIL with RECIPE's other live rows; nothing on it is held by the D10 build.

## Merged from `a-bad-label-in-a-file-refuses-with-the-regenerate-recourse` (2026-12-24, tracker clean-up)

A label in a file that breaks the label rule (blank, a line break, a control character, a bidi embedding, override or isolate) is refused in `Label`'s `Deserialize` (`crates/editor-core/src/label.rs`) through `serde::de::Error::custom`, so it lands on `PersistError::Unreadable` with the regenerate recourse. The file is readable, and regenerating it reproduces the bad label. It needs a typed arm: either a `persist::refusal::record` path for a `LabelFault`, or reading the text unvalidated and refusing in `validate_document` as a `SnapshotError` that names the node and the fault.
