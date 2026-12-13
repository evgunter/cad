---
id: a-parted-leaf-says-what-parted
kind: issue
title: a parted leaf says what parted
status: open
opened: 2026-12-13
priority: P3
cost: E
---


`RefusalReason::Parted { node, step }` (`crates/editor-core/src/drive.rs`)
is the refusal of a leaf whose record differs from the witness's with
no decision answered with the other sign: a kernel defect whose known
cause is still open (`docs/ERROR-DESIGN.md` E6). Its `step` is one
integer with three meanings, by construction site (`difference`,
`Reading::Parted`): a position along the whole record where the two
part; the record's length, where the records agree in full and only
the standings differ; and 0, where one run holds no record of the node.

E6's signature line says `Parted { node, at }`: `at` names what
parted. Build that:

- `at` is one of: the choices' parting (the comparison's branch part:
  a mark with its query, another step, or one record ending); the
  checks' parting; the standings alone, carrying both; one run holding
  no record.
- It is read off the one comparison in `resolve/vdiff.rs` that the
  unit `two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`
  builds, not computed a second way.
- Whether the standing is a field of its own beside `at` is decided by
  that unit's enumeration of the standing pairs that reach a `Parted`:
  a field only if a parting among the choices or the checks can come
  with differing standings.
- The rendering (`parted <node> step=<n>`) and the row
  `a_parted_record_is_parted_at_its_node_and_step_and_never_a_flip`
  follow; pncad-py's refusal tag, if it carries the step, too.

From the design fork on what turned at a node (three designers, three
rounds, agreed): `probe/briefs/fork-turn/` on `boxfinish/briefs`.
