---
id: a-hyperbolas-arc-is-not-minted-at-an-enclosure-scalar
kind: issue
title: A plane x cone hyperbola's arc mints at Interval, and whether the Boolean and the offset door build on it there is not driven
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Filed by `shell/open-conic` (2026-12-24).

`ConicBranch::arc_over` (`crates/geom-brep/src/intersect/conic_arc.rs`)
mints a branch as a rational quadratic. A parabola's weights are all one,
so it mints at any scalar. A hyperbola's are read off its window's ends,
and at `Interval` they are enclosures with a width: `NurbsCurve3::new`
takes a weight only where it is one number (`Knots`' and the weights'
`f64` structure) and refuses `CarrierWeightNotAPoint`. The section value
lists the branch with that refusal, and the Boolean and the axial offset
door end typed ("the Boolean cannot yet write its arc there"). No branch
is lost: `f64` and `Interval` list the same.

**2026-12-26: the arc mints.** A curve holds a weight that is an interval (`work/lathe/a-spline-wall-holds-its-weights-as-enclosures.md`), and the row, now `plane_cone_arc::an_enclosure_mints_the_parabola_and_the_hyperbola`, asks that both branches build. What is left here is the door past it: whether the Boolean and the axial offset door build the section on such an arc at `Interval` has not been driven.

## If the arc's width refuses there

The arc need not end where the region does, only past it. A window whose
ends are chosen numbers (`e^η` a power of two on each side, outside the
region's own) has weights that are numbers too, and only its controls
carry a width. The knots are integers already. `arc`, whose ends are a
caller's corners, has no such freedom: its edge's parameters would carry
the width over a longer arc.
