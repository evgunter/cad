---
id: the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon
kind: issue
title: The sheet's overlap, the touch, the cover and the reach concede a few ulps of the chart, never taken to metres: on a curved face of radius above about 90 at 1e-12 that is wider than epsilon
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding

Filed by EMBEDGATE `sphere-concession` (2026-12-23), which holds the
one-chart reading of a sphere to the band and looked at the slack's other
readers. Read off the code; no body was measured, and no wrong
certificate is claimed.

`injective.rs` concedes a few ulps of the chart in these places (its
module docs, "The ε concessions"), and none takes them to metres by the
chart's speed. They are one class: a slack in chart units that knows
neither the metres nor ε.

| concession | slack | which charts |
|---|---|---|
| `sheets`' overlap: a cell overlapping a copy of its face by no more misses it | `chart_slack`, 1.12e-14 rad | each periodic axis: sphere, cylinder, cone, torus, spindle |
| `on_canonical_sheet`: an extent whose rows pass a pole by no more is read as on the sheet | `chart_slack` | a sphere's and a spindle sheet's latitude, by `face_extent` |
| the touch, the cover, the reach (`within_touch`, `covered`, `meets`) | `few_ulps` of the cell's own value, `1.8e-15` or more | each axis of every chart, `v` in metres on a cylinder and a cone |

An angle `a` is `R·a` in metres on a sphere or a cylinder, `ρ·a` at a
cone's radius `ρ`, and up to `(R + r)·a` on a torus. So:

- `chart_slack` passes ε = 1e-12 from a radius of about 90, and is
  1.1e-11 at 1000, the session box's extent;
- `few_ulps` of a length passes it from about 560. **A reviewer of PR
  10076 found this one on a cylinder**: `present`'s clip and its touch
  read a cell 1 to 16 ulps from an edge as holding none of the face,
  which at `v = 1e3` drops up to 1.7e-12 m. It is on main for cells in
  the middle of an edge. (At `v = 1e6` it is 1.75e-9 m, past ε = 1e-9
  too; whether a face in the box can have so large a `v`, by a carrier
  whose origin lies far outside it, was not looked at);
- at the default ε = 1e-9 neither passes inside the session box. A face
  on a carrier wider than the box (a shallow dome) was not looked at.

`on_canonical_sheet`'s other reader, `pole_band`, is not in this: the
one-chart reading decides what it concedes there, and the pole slivers
name the strip and drop nothing.

## Owed

- Whether each drops a face point that no other cell of the walk reads.
  The overlap of a whole-turn window with its own next copy is the
  window's start read again, so that one drops nothing.
- Where one does, the overlap or gap that is really there, taken to
  metres and decided on the band, as
  `one_sphere_meets_on_shared` does. Taking the slack itself to metres
  would leave a whole-turn cell on a large face meeting two copies at
  every depth.
- Rows at a radius on each side of the bound.

`the-reach-and-the-cover-grant-few-ulps-at-the-cells-scale-on-a-periodic-axis-where-the-sheet-reads-a-turns`
and `the-touch-rounds-its-own-slack-and-admits-a-cell-past-chart-slack`
are on the same slacks' sizes in the chart, not in metres.
