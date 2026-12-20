---
id: a-boxed-tangent-touch-against-a-torus-is-unmeasured-under-its-squared-identity
kind: issue
title: A boxed tangent seam against a torus stays undecided over a boxed major radius, its torus residual alone as well (the minor radius decides)
status: open
opened: 2026-12-20
priority: P3
cost: M
refs: [a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door]
---

Found by BOXFINISH's fillet-seam lane (`boxfinish/fillet-seam-touch-hull`),
which gave the C7 touch a symbolic identity at an enclosure scalar.

**What changed.** `geom-brep` `edge_nurbs::tangent_touch_limb` now
carries, at `Sym`, the carrier's residual against both operands with its
parameter free, joined as a sum of squares (`free_residual`). Limb 2
reads one operand's residual unsquared for a closed-form carrier. The
touch squares each one, so the degree of the form the tier normalizes
doubles.

**Not measured.** No boxed body reaches a tangent seam against a torus.
The lane's sweep of boxed fixtures found tangent seams only on fillet
cylinders against plane walls (the closing test, and the sweep doors'
filleted prism, boxed in depth only). The torus's implicit residual
(`implicit::implicit_residual`, the `Torus`/`Spindle` arm) holds
`ρ = ‖w‖`, a root, and its square of a square. So the touch's identity
may freeze under the session's term or degree budget (`SymBudget`) on a
torus seam where limb 2's own identity discharges. The same holds for a
cone, through `cone_elevation`. A frozen identity is no wrong answer:
the number decides, as before the change. But a boxed torus seam that
limb 2 certifies would still refuse `TangentHull`.

**The test that says it is closed.** A boxed body with a tangent seam
against a torus (a fillet between a torus and a plane, or a revolve
whose profile has a tangent line and arc), whose seam's limb 2 decides
`Zero` by identity at `Sym<Interval>`: its touch decides `Zero` as well,
or the row records the budget at which it freezes and why that is
acceptable.

## 2026-12-20: the premise corrected (PR 9656's review)

The reviewer measured the torus pair directly: a plane resting on a
torus about `z`, the seam its top circle. The row is
`geom-brep` `a_boxed_touch_against_a_torus_decides_zero_over_its_minor_radius`,
merged into PR 9656 and in the slow filter.

- **A boxed minor radius**: the touch decides `Zero` by its identity.
  The squared identity does not freeze there.
- **A boxed major radius, or both radii boxed**: the touch stays
  undecided. It is equally undecided with the torus's residual alone
  and unsquared in place of the touch's identity, so the squaring is
  not what stops it.

So the premise above ("where limb 2's own identity discharges") does
not hold for the major radius. The torus's own residual does not reduce
to the zero form there (`ρ = ‖w‖` against a boxed `R`), with or without
the second operand. What remains open is why the torus residual does
not discharge over a boxed major radius, which is limb 2's question as
much as the touch's. The closing test becomes: a boxed major radius
decides `Zero` by the torus residual alone, and then by the touch.
