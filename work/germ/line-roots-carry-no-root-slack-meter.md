---
id: line-roots-carry-no-root-slack-meter
kind: issue
title: Line x sphere and line x wall roots carry no root-position meter, where the circle doors refuse an unplaceable root
status: closed
opened: 2026-10-02
closed: 2026-12-24
priority: P3
cost: M
refs: [3847]
---


## What

`line_sphere_roots` (`crates/topo/src/solid_contain.rs`)
decides the discriminant (`line_quadric_sphere_disc`, the squared
half-chord over `2r`) and returns `quadratic_roots` with no meter on
where the roots are. The circle doors refuse a root whose position
the rounding moves by more than the band (`bool_circle_*_root_slack`,
`circle_roots::first_harmonic_roots` and `half_angle_roots`).

Near a tangency the line's roots are as ill-conditioned as the
circle's: with half-chord `h` the root moves by about
`δc / (2h·|d|)` under an error `δc ~ u·|w|²` in the constant term, and
the smallest definite `h` is `√(2r·Kε)`. At ε 1e-12 and unit scale
that is `h ≈ 4.5e-6` and a root error of `~2e-11` m — twenty times the
band — answered as two certified roots. (Estimated from the formula,
not executed.)

## What has to be decided

Whether the line doors owe the circle doors' meter (refuse an
unplaceable root), or the circle doors' meter is stricter than the
consumers need — a pierce vertex at the computed root is within ε of
both carriers either way (the residual there is the rounding, not the
slack), so what the slack protects is the span and trim decisions
made on the root's parameter. Either way the two lanes should agree,
and the posture is a design question (`design: true`).

Same posture to check on `line_wall_roots` (line × cylinder) and the
line × torus quartic in the same file. Found by the sweep in the
circle × sphere root-slack unit; HONE's ground (`boolean/*`, latent
unsoundness).

The split lane's conic × plane crossing
(`crates/topo/src/splitting/classify.rs`, `conic_crossing_roots`) is a
third instance of the shape: roots `φ ± acos(−D/R)` with no position
meter, and `acos` near `±1` (a graze just past the band) amplifies the
ratio's rounding by `1/√(1 − (D/R)²)`. There `split_edge`'s child
certification re-verifies every insertion against ε, so a misplaced
root is refused downstream rather than built; the question is whether
it should be refused at the root, as the circle doors do, or placed
better (the circle doors now measure the half-chord from the extreme
nearer zero, `circle_roots::first_harmonic_roots`).

Moved from HONEROOT to GERM on 2026-11-20, by `git mv`, when HONEROOT merged into GERM: HONEROOT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GERM carries.

## 2026-12-11: wall and sphere settled (`oneround/line-foot`)

A line's roots against a wall and a sphere are read plain on the
discriminant's definite arm, under Ev's rule on PR 8299 that nothing at
`f64` charges rounding, from the line's datum, where the formation is
well conditioned. The cone keeps its meter (`line_quadric_cone_root_slack`)
because its quadratic is formed at the apex's distance
(`line_quadric::ConeCharge`). What this row still asks is whether the
circle doors' root meters (`bool_circle_*_root_slack`, `circle_roots`) go
the wall's way, which is those doors' re-posing, not this one's.

## Closed (2026-12-24, tracker clean-up): moot

The question is answered. DESIGN `[simple.conditioned]` (Ev's rule on PR 8299) has nothing at `f64` charge its rounding: an ill-conditioned formula is re-posed instead, and PR 9015 settled the wall and the sphere on it. The conic walks against a wall, a sphere and a torus dropped their root meters too (PR 9591, `conic_distance::walk`). What is left is the re-posing of the first-harmonic and cone doors, held by `work/oneround/site-rounding-charges-owed-a-re-posing.md` and `work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md`. `conic_crossing_roots`, the third instance named, no longer exists.
