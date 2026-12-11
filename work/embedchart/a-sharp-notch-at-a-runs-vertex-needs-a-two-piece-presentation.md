---
id: a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation
kind: issue
title: A torus run's sharp notch at its vertex (other edge advancing ~0.02 at V, undecided over its piece) is left at graph_run under any t: it needs the cell presented as two pieces split along the shared edge's continuation
status: closed
closed: 2026-12-07
pr: 8681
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

## 2026-12-07: the two-piece notch (`embedchart/sharp-notch-two-piece`)

**Re-measured on main with PR 8636.** The fat bar is 191 / 74, and the
same 12 asks end at the separator. All 12 are B5 `T ∖ P` and `T ∪ P`,
on the fat torus and the one-face torus with its vertex at 0 and at 1,
each as built and as read. `leaves_curve` decides `Reflex` at every one.
The torus face outside the bar's corner is a 324° notch at the bar's
vertex: 35.8° is cut out between the end square's oval and the side's
wall.

**Read.** `present_notch` and `notch_apart` take it in two pieces, on a
torus wedge of two wall images. The departure reaches them only where
it would otherwise split. The fat bar goes to 197 / 68:
- the 6 `T ∖ P` asks are embedded;
- the 6 `T ∪ P` asks go on to the vertex-alone two-wall corner
  (`a-torus-corner-of-two-wall-images-at-a-vertex-alone-reads-no-run`);
- no other ask's verdict moves.

**The two exits the direction named** are not refusals of this reading,
and its argument does not need them:
- *The continuation leaves `R`*: the first piece's graph runs across
  all of its rectangle's columns by `graph_read`'s step 1.
- *The continuation meets the other edge again*: that point would be
  on the other edge `O` and on the curve continued `Econt`, which only
  `V` is (`present_notch`'s docs).

What it does refuse: a second piece whose legs leave the quadrant
within the first piece's rectangle, or whose reach holds more than the
two walls (`present_quadrant`).

Its sweep filed
`a-reflex-corner-read-only-as-one-run-or-typed-unread-could-be-read-as-a-notch`.

## Closed (2026-12-07, PR 8681)

The torus notch at a reflex wall-image corner is presented in two pieces: G above E ∪ Econt, and the quadrant at V read over G. Each piece is parted by a new departure arm, `notch_apart`, read only where the departure would otherwise Split, after the cusp check, or on a presentation Err.
- No new concession.
- Fat-bar census 191/74 → 197/68. B5's six `T ∖ P` asks are Embedded; the other 253 asks are identical.
- The narrow-bar body is Embedded in 5 poses × 2 scalars.
- One wide-bar pose is re-pinned from refusing to Embedded.

Dual Opus review, both APPROVE-WITH-FIXES with all fixes applied.
- The fast row `a_notch_is_certified_where_its_one_run_is_not_read` guards the `continued` widening and the Err exit.
- The piece checks have no crossing witness: `a-notchs-second-piece-check-has-no-crossing-witness`, P3.
- The sweep is filed as `a-reflex-corner-read-only-as-one-run-or-typed-unread-could-be-read-as-a-notch`, P2.
