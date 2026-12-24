---
id: crates-cite-work-view-rows-that-moved-in-the-rescope
kind: issue
title: Nine code comments cite rows at work/view/, which left the tracker
status: closed
opened: 2026-09-19
priority: P4
cost: C
closed: 2026-12-24
---

`work/view/` no longer exists. Read on 2026-12-24, these comments still cite a row there.

The row is open elsewhere, so the path wants repointing:

- `crates/viewer/src/frame.rs` and `crates/viewer/src/pane/viewport.rs`: `projection-fault-has-no-sweeper` is in `work/vseam/`.
- `crates/viewer/src/pane/viewport.rs`: `viewer-suites-hold-hand-written-complete-variant-lists` is in `work/chrome/`. `scripts/gates/viewer-vocab-declared-once.sh` cites the same row at the same old path.

The row has left the tracker or is closed, so the citation should go, and the sentence say what it needs to itself:

- `crates/editor-core/tests/display_contract.rs`, `crates/editor-core/tests/m4_pr4_hit.rs` and `crates/test-utils/src/f6.rs`: `f6-display-predicate-is-spelled-three-times-with-no-home`.
- `crates/viewer/tests/frame_policy.rs`: `joined-notices-nest-their-own-separator`.
- `crates/viewer/tests/gesture_table.rs`: `free-move-in-flight-refusal-has-no-reachable-producer`.
- `crates/viewer/src/pickcache.rs`: `a-module-named-for-its-spine-type-is-unfalsifiable`, closed as not wanted.

A path wrapped across two comment lines is missed by a line-wise search. A gate that every `work/<program>/<id>` cited in code resolves would stop the class recurring, and is not this row.

## Closed (2026-12-24, tracker clean-up): fixed

Every comment listed here now cites the row where it lives, or says what it needs without a row. The one exception is `crates/editor-core/tests/display_contract.rs`, which another open change is editing: dropping its citation goes with that change. `scripts/gates/viewer-module-kinds.sh` also cited the old `work/view/plan.md`, and no longer does.
