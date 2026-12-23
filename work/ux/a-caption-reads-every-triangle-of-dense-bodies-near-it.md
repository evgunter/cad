---
id: a-caption-reads-every-triangle-of-dense-bodies-near-it
kind: issue
title: Where dense bodies stand around a space's caption, every triangle of them is read each frame to decide whether the caption is drawn
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [nothing-says-which-space-a-body-stands-in]
---

## Finding

A caption is drawn only where the lowest body over its width is one that it
is about. Boxes settle that almost always. Where the captioned body is dense
itself and a body of another space ends near its height, the drawn triangles
are read (`bottom_over`, `crates/viewer/src/pane/captions.rs`), every one of
them, on every frame, and then the caption is not drawn.

Timed by the reviewer of PR 9818, release build, median of 60 idle frames,
the dearest of 75 positions tried (a torus has 3,360 triangles):

| Copies in one place around one caption | Opening view | Low view |
|---|---|---|
| 1 | 0.29 ms | 0.19 ms |
| 10 | 2.7 ms | 1.5 ms |
| 100 | 25.1 ms | 15.7 ms |

It is about 0.08 µs a triangle. The bar this program set for the captions is
2 ms a frame, so ten dense bodies are just over it and a hundred would be
felt while orbiting. The usual scenes take 0.1 to 0.4 ms at 100 to 300
copies.

## What would close it

Two ideas from the review, neither tried:

- project each vertex once, and not three times for each triangle. A closed
  mesh has about half as many vertices as triangles, so up to six times
  fewer projections. Ten copies would pass, and a hundred would not;
- keep the answer while the camera and the picture stand, since it depends
  on nothing else. That does not help an orbit, which is where it is felt.

Stopping after a set number of triangles and leaving the caption out would
bound it, and would make a caption go missing for no reason that a person
can see.
