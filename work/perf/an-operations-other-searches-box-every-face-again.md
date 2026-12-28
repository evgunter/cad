---
id: an-operations-other-searches-box-every-face-again
kind: issue
title: an operation's other searches box every face again
status: dispatched
opened: 2026-12-24
priority: P0
cost: M
branch: perf/searches-start-at-the-boxes
---

A finished operand holds its face boxes (`HeldBoxes`,
`crates/topo/src/face_boxes.rs`), and the boolean's crossing sweep and its
point-in-solid questions read them. These searches of the same operation
still read every face's cover, or every face:

- the glue door's two scans, `overlapping_pairs` for `decided_glue` and
  for `section_door`, and the point touches' (`boolean/glue.rs`,
  `boolean/mod.rs`). `section_door` alone is 28M instructions of the
  99-hole cut (callgrind, main `57c4f8391`);
- the section certificate's `face_rows` (`boolean/ops.rs`);
- the finish of the result: check 7's side at infinity
  (`side_reader::side_at_infinity`) sizes its aimed ray off every face,
  39M of the same cut. If the finish made the result's boxes, that ray
  could start at them, and the next operation would find them made;
- `SolidSeparation::of` and the census's pre-filter, which box a body's
  faces for themselves;
- point questions of one solid or one shell of a body (`SolidFaces::of`,
  `of_shell`), which hold no boxes: the tree is over the whole body.

Part of `[operations.local]` in `docs/DESIGN.md`.
