# Form B, the prototype

A sketch to attack, not to merge. Base: `inside/ruled-face-spline-bounds` at 47b1c9146.

The guard asks the regularity sweep first, over the wall where both faces can be.
A cell past an end of the partner's face is set aside. A cell at the end only to the
band's zero is set aside where no live (regular) cell meets it, directly or through
other such cells. Every set-aside or excluded cell that is not regular joins the
rectangle's edge through such cells, or the stage declines.

- `spline_implicit/sweep.rs`: `sweep_outside`, `Past`, `rim_beside_live`, `joined`.
- `spline_implicit.rs`: `loop_free_inside`, the stage over a cylinder's height range.
  `RULEC=1` swaps in the slope rule (b), for the side v = 0 and the upper end only.
- `topo/src/boolean/ops.rs`: `GRAZE=on` uses the stage in the guard, `GRAZE=look`
  only prints it, `GRAZE=nowindow` runs it with no face range. Every refusal the guard
  holds prints as `HELD`.
- `geom-brep/examples/small_loop.rs`, at `CAD_TOLERANCE_EPS`:
  no variable, round one's loops (`FILTER`, `TILT` narrow them); `R2=1`, the trap and
  the other rim poses; `CASES=<cases.all.txt> LINE=<n>`, `analysis/graze-loopfix`'s
  poses; `SPHERE=1`, the face holding a sphere's top; `SPRIME=1`, an edge near a wall.
- `demos/tour/examples/graze.rs`: `graze bool` runs klein's subtract and union.

Missing: the test that each side not set aside bounds the wall's face; the check that
coincident surfaces clear only with no live cell; ends other than a cylinder's height;
a cell budget. The first two mean a clear from this code is not a proof. The
repository's tests have not been run on it.
