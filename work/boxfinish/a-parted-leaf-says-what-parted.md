---
id: a-parted-leaf-says-what-parted
kind: issue
title: a parted leaf says what parted
status: review
opened: 2026-12-13
priority: P3
cost: E
branch: boxfinish/parted-at
pr: 9198
---


`RefusalReason::Parted { node, step }` (`crates/editor-core/src/drive.rs`)
is the refusal of a leaf whose record differs from the witness's with
no decision answered with the other sign: a kernel defect whose known
cause is still open (`docs/ERROR-DESIGN.md` E6). Its `step` is one
integer with three meanings, by construction site (`difference`,
`Reading::Parted`): a position along the whole record where the two
part; the record's length, where the records agree in full and only
the standings differ; and 0, where one run holds no record of the node.

E6's signature line says `Parted { node, at }`: `at` names where the
two records part. Build that:

- `at` says which walk parted, the choices or the checks, and how: at
  a mark (with its query), at another step, or where one record ends.
  It is the comparison's own parting value (`resolve/vdiff.rs`, built
  by `two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`,
  PR 9101), tagged with its walk, not computed a second way.
- The step is counted along that walk, so the drive's `Parted` and the
  resolver's `Diagnosis::Parted` give one number for one node (today
  one node can read 1711 in the drive and 0 in the resolver).
- No arm for "only the standings differ" and none for "one run holds
  no record", and no standing field. A leaf reaches `Parted` only past
  `classify_replay`'s failure arm: a failed node has returned, been
  sent to bisection or been named as a turn; a poisoned node has a
  failed ancestor; the leaf replay returns `Stopped` for a run that
  stopped short before the leaf is classified; the witness has no
  unusable node (`does_not_build`). So both runs built the node at
  every construction (PR 9101's lane measured 34 of 34 over
  editor-core, slow set included). `turn_at`'s two fallbacks (no
  records: step 0; the same record with another standing: the record's
  length) become the loud stop that states this invariant (DESIGN
  `[failure.taxonomy]`). `classify_replay` is also called by unit rows
  on hand-built evaluations: none may build the state.
- The rendering (`parted <node> step=<n>`) names the walk, the kind
  and the query; the goldens holding a step move, since the step is
  counted on its walk. The row
  `a_parted_record_is_parted_at_its_node_and_step_and_never_a_flip`
  and pncad-py's refusal tag follow. Re-read `range.rs`'s sentence for
  a `Parted` floor once `at` names the walk.

From the design fork on what turned at a node (three designers, four
rounds, agreed): `probe/briefs/fork-turn/` on `boxfinish/briefs`.
