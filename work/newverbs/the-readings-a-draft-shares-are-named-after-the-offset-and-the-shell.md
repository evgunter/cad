---
id: the-readings-a-draft-shares-are-named-after-the-offset-and-the-shell
kind: issue
title: The readings that a draft shares are named after the offset and the shell
status: open
opened: 2026-12-24
priority: P4
cost: E
---

`topo::draft_faces` (`crates/topo/src/draft.rs`) reads its corners, its
charts and its walls with code that two other verbs wrote, and that code
still has their names:

- `OffsetTogetherRead::Corner` and `::Concurrence`, decided in
  `solve_planar_corner` (`crates/topo/src/offset_together.rs`);
- `replace_face::offset_rechart`, which puts faces on a new chart;
- the `ShellRead` family that `walls_cross` and `MovedWall` decide
  (`crates/topo/src/shell.rs`), and `moved_walls` itself;
- `ReplaceFaceError`, which a draft's failed point or curve write is
  carried in (`DraftError::Op`).

So a ledger of a draft says that an offset and a shell decided things.
Renaming them touches the audit's rows, the ledgers that tests pin and
the shell's own docs, which is why the draft did not do it on its way.
Done when each is named for what it reads, in a module that belongs to no
one verb.
