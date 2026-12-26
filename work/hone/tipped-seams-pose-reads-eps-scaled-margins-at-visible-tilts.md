---
id: tipped-seams-pose-reads-eps-scaled-margins-at-visible-tilts
kind: issue
title: A rod tipped visibly off parallel escalates on margins that scale with the tolerance
status: open
opened: 2026-10-14
priority: P2
cost: M
---

Found by PR 5061's review (NOTE-5) and measured on its branch
(`cleave/join-face-surface-one-home`).

## What

`parallel_cylinder_join::seams_on_the_walls(x̂, θ)` (unit rods, B about
`(1, 1)` over `z ∈ [−0.5, 0.5]` tipped `θ` about the `x` line through
`(1, 1, 0)`, against A about the origin over `z ∈ [−1, 1]`) escalates
at tilts the user can see, on margins of a few ε:

| θ | ε | refusal | predicate | margin |
|---|---|---|---|---|
| 1e-4 | 1e-9 | `ArcCylinderRoots` | `conic_quadric_odd` | −8.28e-9 |
| 1e-3 | 1e-9, 1e-6, 1e-12 | `PierceCurvature` | | |
| 1e-2 | 1e-9 | `ArcCylinderRoots` | `conic_quadric_split_lead` | 2.487e-9 |
| 1e-2 | 1e-6 | `ArcCylinderRoots` | `conic_quadric_split_lead` | 4.093e-6 |
| 1e-2 | 1e-12 | `GermFrameUnsupported` | | |

The margins hold to 1e-17 under three rigid motions of the whole pose
(identity; 0.7 rad about `(0.3, 0.5, 0.8)` through `(0.3, −0.2, 0.1)`;
2.1 rad about `(−0.6, 0.2, 0.4)` through `(−1.1, 0.4, 2)`), so they are not
floating round-off of the placement. But the 1e-2 rad margin scales with
ε (2.5ε at 1e-9, 4.1ε at 1e-6), which a property of the input would not
do: it reads like a residual of a construction the kernel placed to
within the tolerance (a split point, a root), read back as the user's
margin. If so, PR 4335's rule applies: an amplified kernel error is
never offered as the user's lever. Not settled.

A real coincidence in the pose is a candidate too: B's seam rulings at
`(0, 1, z)` and `(2, 1, z)` meet the tilt line, so B's seam crosses A's
wall at `(0, 1, 0)` at a grazing angle `θ` for every θ, and A's seam at
`(1, 0, z)` crosses B's wall near `z = −θ/2`, also at angle `θ`.

## Direction

Read the raising sites (`conic_quadric`'s split lead and odd rows, the
pierce-curvature gate) for what their margin measures on this pose, and
whether it is the input's or a construction's residual. Settle it with
the same pose re-run at a tilt line that misses the seams.


## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P2: ε-scaled margins escalate at visible tilts: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEPOSE (`work/honepose/`) by `git mv`, id and body unchanged: the P2 track opened for in-band refusals at measured poses: a reading that lands in band where the pose is not near a decision. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPOSE to HONE on 2026-11-20, by `git mv`, when HONEPOSE merged into HONE: HONEPOSE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Read 2026-12-26 (nothing run)

The table's `conic_quadric_odd` and `conic_quadric_split_lead` rows cannot
come from this pose as the code stands. Both are the half-angle ladder's
quartic rows (`CONIC_QUADRIC_LADDER`, `geom-brep/src/rows.rs`), and the
ladder now runs only against a cone: `conic_quadric_method` sends a
cylinder's ladder form to `conic_distance::walk`, which is given only the
ladder's `verify` rows. This pose has cylinders alone.

That also bears on the open question. The ladder reads its margins in its
root variable, not in metres off the surface
(`half-angle-ladder-escalates-in-its-own-metric`), which is likely what
those two margins were; that does not explain by itself why one scaled
with ε. The `PierceCurvature` and `GermFrameUnsupported` rows were not
traced. The next step is to re-run the table at θ = 1e-4, 1e-3 and 1e-2:
`parallel_cylinder_join.rs` poses `seams_on_the_walls` only upright, at
tips under the band, and at 0.2.
