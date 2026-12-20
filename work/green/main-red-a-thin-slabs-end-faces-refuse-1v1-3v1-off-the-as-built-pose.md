---
id: main-red-a-thin-slabs-end-faces-refuse-1v1-3v1-off-the-as-built-pose
kind: issue
title: main red (slow set, this container): a_thin_slabs_end_faces_are_read_whole_in_every_pose reads nine posed f64 slabs Refused 1v1/3v1 at the merge base 3fff436b67
status: open
opened: 2026-12-20
---


Found by BOXFINISH's line-edge lane (PR 9641, item 11 of its fix list),
from a red in the reviewer's container that no row named.

## Finding

`sweep::all a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose`
(slow set) is red at `3fff436b67`, the main that PR 9641 merged. The
run was a clean checkout, `cargo nextest run -p sweep -E
'test(/a_thin_slabs_end_faces_are_read_whole_in_every_pose/)'`, at the
default `ε`, plain features, in a cloud container. It is red identically
on PR 9641's head and, per the reviewer, with that PR's change reverted,
so it is not that PR's. The assertion is at
`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs:296`
("verdicts the slab may not read"), with nine verdicts listed, every one
`Refused 1v1/3v1` at `f64` in a posed copy:

- `(1.002, 1.0)` turned about a generic axis, a hundred units out, and
  mirrored across a generic plane;
- `(1.1, 1.0)` turned about a generic axis and a hundred units out;
- four more of the same shape (the log lists nine).

The as-built rows passed their own assertion (`Embedded`), so the red
is in the posed copies.

Not known: whether the hosted nightly reads it red too. It is in the
slow set (`.config/nextest.toml`, the `sweep::all` slow entry), so no
PR gate runs it. The two `a_cone_apex_meets_a_vertex` rows red beside
it in the same container are already filed
(`main-red-an-hourglass-touching-at-its-apex-refuses-class-unheld-on-its-cone`,
`main-red-two-sweep-slow-rows-refuse-at-departure-held-by-no-row`,
`work/embed/main-red-the-two-tipped-cones-cost-guard-row-reads-embedded.md`).

## Next

Read the nightly's `sweep` slow rows for this test. If it is red there
too, it belongs beside EMBEDCORNER's
`a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`,
whose factor-2 guard this row holds from below. If it is green there,
the difference is the container's, and the row says which.
