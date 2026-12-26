---
id: the-pattern-tool-plans-its-press-on-every-frame
kind: issue
title: The pattern tool plans a takeover and builds a binder on every frame for one sentence, and four smaller things from the review of PR 10938
status: open
opened: 2026-12-25
priority: P4
cost: E
---

From the style list of the review of PR 10938.

- `DocSession::pattern_in_lists` plans a whole takeover each frame that the pattern tool is open: 155 ms at 200 listed members, in a debug build. To be kept per moment and pick, as `DocSession::steps` is.
- `KeyBinder::family` (`crates/viewer/src/combine.rs`) builds its edits each frame, and the pane reads one sentence of them.
- `combine::step_clear_of` meshes each member of a family, where a pattern's members are one body in several places.
- `width_along` has one caller.
- `makes == Makes::Cut || makes.by_member()` is written three times in `crates/viewer/src/lists.rs`.

**Closes when** each is done or is said to be right as it is.
