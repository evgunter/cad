---
id: the-box-test-reads-two-cells-carrier-boxes-where-their-faces-parts-are-asked
kind: issue
title: The box test reads two cells' carrier boxes where their faces' parts are asked
status: closed
opened: 2026-12-10
closed: 2026-12-24
priority: P3
---


## Finding

E7's self-intersection scope (2) asks that non-touching cells **of M**
have images at positive distance, and a cell of M is a face's part of
a chart rectangle. The distance walk's first reading of a pair is
`separation` of the two cells' carrier enclosures
(`crates/topo/src/clearance.rs:2632`, in the walk's pair step, before
`parted_on_faces` at `crates/topo/src/clearance.rs:5313`). Those
enclosures are the carriers over the whole cells, so a cell holding a
corner of its face is boxed with the carrier past the corner.

The support test after it reads each face's part (a plane part's
corners, a curved part's chart rectangles: `LocalMemo::part`,
`crates/topo/src/clearance.rs:3024`), so a pair the box leaves open is
read again on the parts. No measured refusal has needed the box to
read parts: this is latent. Split off from
`the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`
when its curved half closed.

## Closed (2026-12-24, tracker clean-up): merged into `the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`

It was split off while the survivor stood closed. The survivor is open again and names the box
test as its first bullet, so the two are one question.
