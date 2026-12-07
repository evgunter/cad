---
id: a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation
kind: issue
title: A torus run's sharp notch at its vertex (other edge advancing ~0.02 at V, undecided over its piece) is left at graph_run under any t: it needs the cell presented as two pieces split along the shared edge's continuation
status: dispatched
branch: embedchart/sharp-notch-two-piece
opened: 2026-12-05
priority: P2
cost: M
---


## Finding

Found by the square-run design pair (embedchart/design-square-run-A and -B, 2026-12-05). On the fat corner bar (265 asks), with the curve clamp U and the graph direction `t` square to both faces' leaving directions, 191 asks embed. 12 of the 24 asks left at the separator still end at `graph_run`: the run's other edge advances only about 0.019 at `V` and is undecided over its piece. Separating rulings are thin there: 2.3% of rulings separate, with best departure sine about 0.15. No choice of `t` reaches them. The remaining 6 of the 24 move on to the filed vertex-alone two-wall corner (`a-torus-corner-of-two-wall-images-at-a-vertex-alone-reads-no-run`).

## Direction (both designers, unprobed)

Present the cell's torus part as two pieces, split along the shared edge `E` continued strictly inside the face:
- **Piece 1** is the part beyond `E`'s continuation. It is a past curve under today's graph over `E`'s tangent. `past_read`'s past-curve case already argues that a coincidence there lies on the shared cell.
- **Piece 2** is the convex wedge between the continuation and the other face. No point of it but `V` is on the shared cell, so it is read as cones at `V`. Its corner axes are taken over the rectangle with `corner_axes` / `parting_normal`, as `present_curves_corner` does, under a plane through `V` that parts the wedge's axes from the plane face's.

What needs an argument:
- The cell's part is exactly the union of the two pieces.
- It refuses where the continuation leaves the cell's `R` or meets the other face again.

It is a new presentation, a region between two curves leaving `V`, with its wiring into `pieces()`. It is a unit, not a probe. Because it avoids the kink, its sine should not fall with the turn angle.
