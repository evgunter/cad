---
id: main-red-the-guides-selecting-doctests-lack-a-pieces-member
kind: issue
title: main red (closure): the guide's selecting doctests build ProfileEdgeRef::Piece without its new member field
status: closed
opened: 2026-12-06
priority: P1
cost: E
closed: 2026-12-07
---



## Finding

Reported by HELDRECORDS's crescent lane, from the "closure tests (outside
the gate)" job on PR 8517's head. The pncad doctests `guide::selecting`
(the guide's lines 247 and 295) fail with E0063: missing field `member`
in `ProfileEdgeRef::Piece`.

The doctests are `docs/guide/selecting.md:212` and `:265`, pulled in by
`crates/pncad/src/guide.rs:43`. Both build
`ProfileEdgeRef::Piece { step, role }`. PR 8505
(`repeat/a-profile-piece-name-carries-its-member`, commit `843825d3cff`)
added `member: MemberAt` to that arm
(`crates/editor-core/src/names/role.rs:726`). Serde has a default for
it; a struct literal does not. The gate does not run pncad's doctests,
so the PR merged green.

**Done when** both examples spell `member: vec![]` (or a constructor
that leaves it empty) and `cargo test -p pncad --doc` passes. That is
the lane that made the change: the debt is PR 8505's.

## Closed

2026-12-07: already fixed on main by commit f04d5faa96 ("guide: the two Piece literals in selecting.md name their member"). Both literals spell `member: Vec::new()`.
