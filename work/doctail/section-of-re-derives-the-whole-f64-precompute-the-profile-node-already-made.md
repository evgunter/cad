---
id: section-of-re-derives-the-whole-f64-precompute-the-profile-node-already-made
kind: issue
title: profile_edges_of has no production caller, because ProfileValue does not carry the structure record: carry it, or retire the door
status: open
opened: 2026-09-12
refs: [2435]
priority: P3
cost: M
design: true
---

## Finding

`ProfileProgram::profile_edges_of` (DM8, `crates/editor-core/src/program.rs`)
answers which profile edges one authored step became. It takes a
`profile::ProfileStructure` and an `eval::ProfileNaming`. `ProfileValue`
carries the naming; the structure is only on `eval`'s `pub(crate)`
`ProfilePre`. So no caller outside the crate can use the door, and its only
callers are its own tests (`crates/editor-core/tests/edit_step_segments.rs`),
which rebuild the structure through the public replay doors.

The cost this row was filed for is gone: `wire::section_of`, which re-derived
the whole f64 precompute per section, was deleted by PR 4741.

## The question

Carry the structure record on `ProfileValue`, or retire the door?

- **Carry.** It reaches PP1/PP2's structure record
  (`crates/editor-core/README.md`), so it changes what the witness is and
  where it lives. PR 2435 settled the method for the frame placement: carry
  on the value, read at the consumer, prove bit identity by construction, and
  check content keys directly.
- **Retire.** The door was built for the viewer's per-step focus, which landed
  without it: a drawn wall's name spells each profile piece by the minted id of
  the step that drew it (`ProfileEdgeRef::Piece { step, role }`), and
  `RoleSeg::pieces` reads those ids off the names (PR 7766).

The one consumer left is
`work/pydoor/python-has-no-step-to-profile-edge-door.md`. If Python wants the
walls a step swept, the name-side route serves it and the door can go. If it
wants canonical segment indices, it needs the carry.

`eval/anchor.rs` and `tests/edit_step_segments.rs` cite this row by path.

## Merged from `does-profile-edges-of-keep-a-consumer` (2026-12-24, tracker clean-up)

Its question (does the door keep a consumer?) is the "Retire" branch above.

Re-banded P3 (2026-12-24, tracker clean-up): the re-derivation cost is gone, and the one waiting consumer is P3 and may not need the carry.
