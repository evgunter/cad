---
id: each-face-of-a-pair-concedes-the-shared-cells-error-for-itself
kind: issue
title: Each face of a pair concedes the shared vertex's or edge's error for itself, where the text holds it once
status: open
opened: 2026-12-24
priority: P2
---


## Finding

`crates/topo/README.md` ("A side is read at the order of contact") holds "the error of the shared vertex or edge itself" within ε, separately from the depth. It is one error, held once for the pair. These readings in `crates/topo/src/injective.rs` count it for each face:

| Reading | The two distances | At one point? |
|---|---|---|
| A plane through a vertex (`sign_on`, at a corner) | Each face's corner, as presented, off the plane | Yes, at the vertex. The module doc also lists up to three residuals beside one corner (`work/embed/the-two-edge-frame-concedes-an-unstated-sliver-past-its-second-rim.md`) |
| A plane that holds a shared edge only to the band (`Banded`) | Each face's side on that edge, off the plane | Yes, and the module doc says so: "up to `2·zero` over the sum of the sines" |

What limits it is that the two faces' readings are mostly images of one stored point or edge, so they repeat one error and do not oppose each other. What lets the faces overlap is only the distance between the two images.

Read off the code, and not measured.

## Next

Measure first. With the two faces' residuals held as one spread within ε, the largest distance between their two images of the shared cell, count the cells and the bodies that change at three ε. If none does, it is a tightening and is made. If some do, it is a question for Ev, with the numbers.
