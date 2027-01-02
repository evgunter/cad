---
id: the-line-cone-depth-rung-is-levered-by-the-carriers-reach
kind: issue
title: The line × cone depth rung divides by the carrier's reach R, so near the apex a clean transversal pair refuses inside δ ≈ √(2εR)
status: closed
opened: 2026-10-06
closed: 2027-01-02
priority: P3
cost: M
refs: [4135]
---


Left by the last fix pass of PR 4135 (the cone root lane), from its
second review (r2 m-1).

## What

`line_quadric::line_cone_roots` decides `line_quadric_cone_depth` on
`disc/(|A|·R)` (`crates/topo/src/boolean/reduce.rs:3892-3895`), with
`R = max(|q(t0)|, |q(t1)|, |q(t*)|)` the line's reach from the apex
(`reduce.rs:3891`). The bound the rung rests on,
`|res(t*)| ≥ |Q(t*)|/|q(t*)|`, holds pointwise, so dividing by the
largest of three reaches only loosens it. Near the apex `Q(t*) ~ δ²`
(`δ` the line's distance from the apex), so a clean transversal pair
refuses inside `δ ≈ √(2εR)`.

Measured by r2 on a steep line, `α = π/4`, scale 1: the nearest
answered `δ` is 2.5e-4 m at ε 1e-9 and 7.9e-3 m at ε 1e-6. At ε 1e-6,
21 of 240 random end-to-end sweeps escalate `line_quadric_cone_depth`.

## The fix owed

Read the depth through `|q(t*)|` alone (the pointwise bound), or a
reach that is a floor at `t*`, and show the refusal zone shrink to the
apex rung's own band with no new wrong answer against an oracle (the
row `line_cone_rows::roots_beside_the_apex_are_placed_along_the_edge`
is the place-along-the-edge oracle to extend).

Moved from APEX to GERM on 2026-11-02, by `git mv`, when APEX merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

## 2026-11-20: the ray reads this rung too (`germ/line-cone-one-rule-set`)

`bool_ray_cone_disc` is retired: the ray reads `line_quadric_cone_depth`
over its line's run inside the ball holding the face. The rung now reads
the quadratic about the line's closest approach to the apex with `disc`
held to the shift's rounding (`Centred::charged`); `R` is still the
largest of the three reaches, so the near-apex refusal zone is unmoved.

## 2026-12-18: names PR 9015 changed

PR 9015 (`oneround/line-foot`) deletes `line_quadric::About`: every line
× wall, sphere and cone quadratic is read about the line's closest
approach (`Moved::nearest`), the edge door's wall and sphere included,
where they read the line's start. The wall's and the sphere's charges
(`Centred::charged`, `disc_bound`, the root slack, `over_root_slope`)
are deleted; the cone's is `line_quadric::ConeCharge` (`charged`,
`disc_bound`, `slack_at`), as on main. Read the citations above in those
terms.

## Closed (2027-01-02)

The depth is read through the factor at the vertex itself, `ρ cos α + |h| sin α`
(`line_quadric::factor_at`), so at a vertex on the run it is the distance of the
line from the cone there. Against an oracle at 70 digits, 19,584 near-touching
lines read as an edge and as a ray gave no wrong answer with the apex inside the
rounding reach, at 1e-6, 1e-9 and 1.37e-12.
