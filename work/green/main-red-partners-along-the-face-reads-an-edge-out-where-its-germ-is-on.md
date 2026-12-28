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
