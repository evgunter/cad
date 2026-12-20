---
id: a-boxed-tangent-touch-against-a-torus-is-unmeasured-under-its-squared-identity
kind: issue
title: A boxed tangent seam against a torus is unmeasured: the touch's sum-of-squares identity doubles the torus residual's degree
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
