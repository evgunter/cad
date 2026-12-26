---
id: main-red-the-inside-touch-rows-read-a-faces-surface-through-the-public-door
kind: issue
title: main red: the inside-touch rows read a face's surface through the public door
status: closed
opened: 2026-12-24
closed: 2026-12-24
---


`topo`'s `live::tests::the_public_surface_door_is_read_only_outside_the_crate`
fails on main: it lists `crates/topo/src/boolean/inside_touch_rows.rs`, whose
rows call `Body::face_surface` twice (`crossing` and `inside`).
Inside the crate a face is read through a resolved `FaceView`
(`Body::face(f).surface()`), so the rows want that spelling. The test's list of
readers holds the door itself alone.

Seen on a merge of main `acb3f60b5c`, 2026-12-24, in PR 10267, which touches
neither file. The test reads source text only, and both files are main's, so
main fails it too (read, not run on main).

2026-12-24: closed. The test passes with main `c48ad44fc1` merged in.
