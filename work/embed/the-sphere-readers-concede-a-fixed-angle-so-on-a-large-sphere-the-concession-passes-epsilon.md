---
id: the-sphere-readers-concede-a-fixed-angle-so-on-a-large-sphere-the-concession-passes-epsilon
kind: issue
title: The sphere readers concede a fixed angle (chart_slack, 1.1e-14 rad), so on a sphere of radius above about 45 at 1e-12 what they concede in space is wider than epsilon
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding

Filed by EMBEDGATE `pole-joints` (2026-12-23, PR 10055), at the
orchestrator's ask. It predates that PR, which concedes no more.

The one-chart reading of two faces of one sphere
(`injective::one_sphere_meets_on_shared`) concedes in the chart, by an
angle that knows neither the radius nor ε:

- `chart_slack` is `few_ulps(2π) = 8 · 2.2e-16 · 2π = 1.12e-14` rad;
- **the shared-pole sliver** (step 2) concedes a meeting within that angle
  of the pole, so within `2R · 1.12e-14` of the vertex the faces share;
- **the cluster** (steps 4 and 6) concedes one within `R · 1.12e-14` of a
  shared row.

The question may certify no pair that meets off what it shares by more
than ε. The bounds pass ε = 1e-12 from these radii:

| concession | from R of | at R = 1000 |
|---|---:|---:|
| the pole sliver, `2R · 1.12e-14` | 45 | 2.2e-11 |
| the cluster, `R · 1.12e-14` | 90 | 1.1e-11 |

At ε = 1e-9 the first is reached at R of about 45,000.

**A finished body of that size reaches the reading.** Measured on PR
10055: a ball of radius R cut into its two lunes
(`revolved_about_y_at`, `two_lunes`), finished by `topo::finish` and asked
by the injectivity question. At ε = 1e-12 it `Holds` with no split at
R = 1, 45, 100 and 1000, so its two whole windows, which hold both poles,
were read by these steps. With PR 10055's change switched off, the answer
is the same. R = 1e4 was not read: the fixture's own build panics there at
every ε tried, for a cause not looked at.

**What was not found is a wrong certificate.** On these bodies the band
ends within a few floats of the pole, about `1e-15 · R`, far inside the
bound. No body was built whose joints or rows stand near the whole slack
apart and whose faces meet there.

## Owed

- The slack's image in space held to the question's band: the reading
  declines, or takes the smaller of the two, where `R` times it is not
  clear below ε. A sphere's `R` is at hand in the caller
  (`clearance::one_sphere`).
- Or, for the pole, the angle read where the band really ends
  (`pole_band`'s `south`, `north` against the pole's latitude) in place
  of the slack that bounds it: on the bodies above that is a few floats,
  so they would still be read. The clusters' own widths are read
  likewise.
- The same question of the slack's other readers, `sheets` (a cell's
  overlap with a copy of its face) and `on_canonical_sheet`.
- A row at a radius where the bound passes ε.
