# The spiric: a torus cut by a plane parallel to its axis

Ratified on PR 1858. The code is `Curve3::Spiric`
(`crates/geom/src/curves.rs`), `Pcurve::Spiric`, and
`crates/geom-brep/src/props/spiric.rs`.

**The section is a quartic with no rational form, so it is a curve kind
of its own.** A NURBS curve could only come near it, and it has a closed
form, as an ellipse has. That is what the closed list of kinds is for
(DESIGN `[surfaces]`): a kind for each configuration that has an exact
form. A pair with none, as a cylinder and a torus in general position,
takes the fitted curve with its certificate (CURVED-DESIGN C1, rung 3).

## The curve

Take a ring torus with centre `c`, unit axis `a` and radii `R > r > 0`,
and the plane at distance `d` from the axis with unit normal `n ⊥ a`.
Let `m = a × n`, and `ρ(v) = R + r cos v`, where `v` is the torus's own
minor angle. Then

```text
P±(v) = c + n·d ± m·√(ρ(v)² − d²) + a·r sin v
```

**The parameter is `v`**, as a circle's is its angle, and the speed is
never below `r`. The image on the torus's chart is then `(atan2(±√(ρ² −
d²), d), v)`, its azimuth measured from `n`, and on the plane it is the
root and `r sin v`. Both are exact, so `Pcurve::Spiric` holds no fitted
curve: only the torus's radii, `d`, and where the chart's frame stands.

| `d` | The section |
|---|---|
| `d = 0` | two meridian circles, held as `Circle` |
| `0 < \|d\| < R − r` | two separate smooth ovals, `P+` and `P−`. **This is the kind** |
| `\|d\| = R − r` | the two meet in a crossing point, where the plane is tangent to the inner equator. Refused |
| `R − r < \|d\| < R + r` | one oval, on which `v` runs forward and back, so it is no parameter. Refused |

## Where it comes from

A Boolean makes one where a plane cuts a torus parallel to its axis, and
so does a shell. The shell of a solid tube moves its wall inward by `t`,
so its minor radius is `r − t`, and moves the end cap of a partial
revolve by `t` along its normal. **The cap's rim is then always one of
two separate ovals**, since `t < R − (r − t)` for every ring torus. The
circle that was the rim becomes a spiric, and which oval it is follows
from the side that the old rim's midpoint is on.

## What it costs elsewhere

- **Area and flux are elliptic integrals**, with no elementary form.
  They are enclosed by certified quadrature in `v`.
- **STEP has no such curve.** It is written as a spline certified to lie
  within a quarter of the file's stated uncertainty, and refuses where
  that is not met. The spline is for the file and never at rest. *Not
  yet:* the bound is a loose one, so at a fine uncertainty the export
  refuses (`work/export/spiric-step-spline-bound-is-second-order.md`).
- **A crossing point asks for no new kind.** Two cylinders of one radius
  whose axes meet cross in two ellipses, which are kinds already. What
  such a point needs is its topology.
