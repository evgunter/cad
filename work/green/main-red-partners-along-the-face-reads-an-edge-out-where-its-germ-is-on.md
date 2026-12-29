---
id: main-red-partners-along-the-face-reads-an-edge-out-where-its-germ-is-on
kind: issue
title: Main red (slow set): partners_along_the_face_build_sound_against_the_germ reads A's edge at MEET out where its germ is on, in two scenes at the default eps
status: open
opened: 2026-12-26
priority: P0
cost: E
---

Met by BOXFINISH's one-reader lane (PR 11211), running topo's slow set. Red on
main `a76b68e9295` with the same message as on the branch, so it is main's.

`topo` `a_vertex_read_again_classes_every_edge::partners_along_the_face_build_sound_against_the_germ`
(`crates/topo/tests/a_vertex_read_again_classes_every_edge.rs:1408`, the slow
set, 87 s) at the default ε. Two scenes fail alike, `lifted φ 250 k -100` at
scale 0.03 and at scale 1, turned, in `y − x`:

> A's edge EdgeKey(13v5) at MEET reads [Out], the germ On

Reproduce: `cargo nextest run -p topo --test all --ignore-default-filter -E
'test(partners_along_the_face_build_sound_against_the_germ)'`.

Not bisected. The closed row of this test
(`main-red-partners-along-the-face-reads-an-edge-inside-the-along-face-at-1e-6`)
is another reading, at 1e-6.

## Read 2026-12-26 (nothing run)

- Which check failed: the germ check (`check`, in the test file), which reads
  the reduction's vertex rows. It is not the check on the built solid. A
  `[Out]` with one entry is its `wrong` count: one row was found, with the
  wrong class, so none was missing or doubled.
- The same cell then goes to `probe_material`, which builds the ops, runs
  tier 3 and asks points beside MEET. Its failures go in the same list, and
  this row quotes none. So likely either the bodies came out right or those
  ops refused; no wrong solid is shown by what is quoted.
- `tally.first` keeps one message a cell, so other edges of the same two
  scenes may be wrong too and not printed.
- Next step: from a run, take the whole `probe.bad` list and the `refused`
  tally. They say whether this is a wrong answer or a row's class alone.
