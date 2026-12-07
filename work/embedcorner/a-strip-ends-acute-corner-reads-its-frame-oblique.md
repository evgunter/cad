---
id: a-strip-ends-acute-corner-reads-its-frame-oblique
kind: issue
title: A strip's end at an acute corner reads its cell in the oblique frame of its two edges: coordinates divided by the corner's sine, and a zero side left along the other edge
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

Filed by EMBEDCORNER's lane `embedcorner/acute-corner-quadrant`
(2026-12-06), from its sweep. Stated from the code; not measured on a body.

`present_plane`'s strip's end (`corner`, with its cap `capped`, in
`crates/topo/src/injective.rs`) reads a cell in the frame of its two
edges' vectors, `(to1, to2)`, at the corner's interior angle `θ`. Two of
the three cancellations the acute two-line corner had
(`an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector`)
have the same shape here:

1. **Coordinates.** `x` and `y` are solved in the oblique frame, whose
   determinant is `|to1|·|to2|·sin θ`. At an acute corner a cell wider
   than the strip reads `x` wide, and `(1 − x)·|to1|`, the far-end check,
   is never positive: `Local` at every depth the cell stays wider than
   the face.
2. **The sine.** The zero side `y = 0` on `e1` is left along `to2`
   (`Presented::leaving`), `θ` off the edge, so a separator's rate across
   it is `sin θ` times the face's sine.

The spike test does not cancel there: `lean(n1, to2)` is a cross product.

**Not measured**: whether a body reaches this arm at an acute corner.
The sliver triangles the needle census found are read by the three-edge
arm only where the cell holds the short side's two ends
(`a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`),
and a reading of that row may land in this arm.
