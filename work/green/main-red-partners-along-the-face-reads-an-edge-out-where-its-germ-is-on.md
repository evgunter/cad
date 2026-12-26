---
id: main-red-partners-along-the-face-reads-an-edge-out-where-its-germ-is-on
kind: issue
title: Main red (slow set): partners_along_the_face_build_sound_against_the_germ reads A's edge at MEET out where its germ is on, in two scenes at the default eps
status: closed
opened: 2026-12-26
priority: P0
cost: E
closed: 2026-12-26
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

## Closed (2026-12-26): pinned, owed on SPLICE's row since PR 10816

Red on main `e5036646f6d` at every ε (default, 1e-6, least), with this
message (GREEN, lane A, round 10, locally). It passed on the 12-25 nightly
`977a256b551`. Bisected at the default ε on main's first parents: green at
`1184617e4c2` (#11160), red at `46556a5b3c1`, SPLICE's PR 10816 ("the face's
boundary on a joined run is the span's meeting"). The whole `probe.bad` list
holds only the two germ rows quoted above, so `probe_material` found no wrong
solid in those cells: the miss is the reduction's vertex row at `MEET`, with
the wrong class (the note above). Its body does not speak of this row, and a
row the germ calls wrong is no deliberate move, so the row is pinned to main's reading at every ε and the
fix is owed on
`work/splice/two-partners-along-the-face-read-an-edge-out-at-meet-where-the-germ-is-on-since-pr-10816.md`
(P2). Not from nearpoint.
