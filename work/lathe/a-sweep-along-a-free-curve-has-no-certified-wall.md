---
id: a-sweep-along-a-free-curve-has-no-certified-wall
kind: issue
title: A sweep along a free curve is not built: its walls would be fits certified within eps
status: open
opened: 2026-12-27
priority: P2
cost: H
---


`[sweep.frame]` (`crates/sweep/README.md`) says what a sweep along a path is.
A leg that is a line or an arc has exact walls. One that is a free curve has
no exact surface, since the carried frame solves a differential equation, and
no wall that is a certified fit has been built. No document path holds such a
leg, and no part has asked for one.

A design, worked on paper only. With `C(v)` the path and `R(v)`, `B(v)` the
carried frame's axes, a section's point `(a, b)` sweeps `C + aR + bB`, so one
fit of three curves serves every wall:

- walls share their struts, and each slice is the section, moved;
- the bound is of one dimension, `|Ĉ−C| + ρ·√(|R̂−R|² + |B̂−B|²) ≤ ε`, with `ρ`
  the section's reach. The frame's part comes from its residual in the
  transport's equation, integrated, since transport is a rotation and carries
  an error without magnifying it;
- the fit takes the path's end tangents exactly. A fit within ε in place can
  still lean at its ends by enough that the joint with the next body does not
  read as smooth;
- the path's own knots, and the joints between its legs, are knots of the fit
  or cuts between walls, since its curvature may jump there;
- it refuses where the tangent vanishes, where the section reaches the path's
  centre of curvature, and past a cap on spans.

By the size of the error and not by a proof, the tour's twisted cubic wants 65
to 129 stations at degree 5. The walls are a third fitted kind of surface
(`work/finethread/a-third-fitted-kind-of-surface-adds-a-third-of-each.md`), and
what is known of a path's own roll in a box is in
`work/onehome/a-path-held-at-a-lane-scalar-owes-a-roll-that-follows-it.md`.

## Done when

A section sweeps along a spline path to a body whose walls are certified
within ε of the solid that `[sweep.frame]` defines, with no station count
asked of the caller, and joins a line leg smoothly.

Since 2027-01-02 two scenes of the tour loft through copies for want of it:
`twisted_duct` along a twisted cubic, and the left one of `springs` along a
helix (`demos/tour/src/springs.rs`). A profile of several regions sweeps along
such a curve as it does along `path_sweep`'s, a solid for each region.
