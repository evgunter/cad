---
id: an-ellipse-of-equal-semi-axes-is-round-at-f64-and-not-at-the-symbolic-scalar
kind: issue
title: An ellipse of equal semi-axes is compared as a circle at f64 and as an ellipse at the symbolic scalar, so over a box one locus reads undecided
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Left by `boxfinish/a-turned-pins-census-over-a-real-box`, which made a
circle round by its kind.

**What is there.** `Statement::gap` (`crates/geom/src/curves/conic/locus.rs`)
bounds how far one conic lies from another. Two round statements are
compared by `round_gap`, which reads radii and normals and cancels
exactly. `Statement::round` answers for an ellipse by comparing its two
semi-axes through `Real::same_value`:

| scalar | an ellipse `(r, r)` | read by |
|---|---|---|
| `f64` | round where the bits are one | `round_gap` |
| `Interval` | round where the enclosures are one | `round_gap` |
| `Sym`, `Probe` | never round | `frame_gap` |

So the lanes take two routes on one stored curve.

**What `frame_gap` does there.** It turns one frame onto the other by
`(cos, sin) = (x/h, y/h)`, `h = √(x² + y²)`. For two statements of one
such ellipse `h` is about `2r²`, so the division is sound at every
scalar. At `f64` it would cost a few roundings. Over a box each quotient
keeps a second-order remainder of its own, and they do not cancel.
Measured at `Sym<Interval>`, `r = 0.5`, two statements a half turn apart,
true gap 0:

| box on `r` | gap |
|---|---|
| ± 1e-4 | `[0, 3.3e-6]` |
| ± 1e-3 | `[0, 3.4e-4]` |
| ± 0.1 | `[0, 35]` |

Each is undecided, so a leaf that asks `curve_pair_pose_one_curve` of the
pair does not certify.

**Which door mints one (read).**

- STEP import: an `ELLIPSE` record's two semi-axes are read as written,
  and none is compared with the other (`step-import/src/entities.rs`).
- A plane cutting a cylinder: `plane_cylinder_classified`
  (`geom-brep/src/intersect.rs`) mints a rim only where the tilt is
  decided Zero, and otherwise the ellipse `(r/|c|, r)`. At a tilt just
  past the band `1 − |c|` is under an ulp and `r/|c|` rounds to `r` at
  `f64`.

No document that loses a certificate by it is known.

**What would close it.** A reading of roundness the scalar can decide,
or a bound that holds for any two conics and cancels where the two
semi-axes meet, so that no route is chosen.
