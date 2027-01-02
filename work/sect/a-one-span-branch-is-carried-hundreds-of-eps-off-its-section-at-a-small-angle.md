---
id: a-one-span-branch-is-carried-hundreds-of-eps-off-its-section-at-a-small-angle
kind: issue
title: At a small angle a branch's one-span Hermite cubic certifies hundreds of ε off the section, since the certificate reads it off each surface
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Found by a reviewer of PR 11224 (`review-11224-r1/fifth/`, branch
`sect/review-11224-r1` at 2c36e8904). Main does it too, so it is not that
PR's.

## What

A branch between two crossings of the boundary is first tried as one Hermite
cubic from the one to the other, before any march
(`crates/geom-brep/src/ssi/ends.rs`, module docs). Its certificate reads how
far it stands from each of the two surfaces. Where they cross at a small angle,
a curve within ε of both can stand far from where they meet, so the cubic
certifies and is kept. An edge cut on it ends off a vertex that is on the
section.

The plane `z = 0` against the wall `z = a·(y + f(x))` over `|x|, |y| ≤ 1`, a
one-span net of degrees 7 and 1, by `ssi::plane_nurbs_ssi` at ε 1e-6:

- `a = 0.001199201442339529`, and `f` odd with
  `x: 0.00022632675157507176`, `x³: -0.0003948108785946076`,
  `x⁵: -0.00039573396605656596`, `x⁷: -0.00029251900809887897`.
- The branch has one span, and stands **298.2331 ε** off the section at
  `(0.4680, -0.0004)`. Main (b11d9e6b81) and PR 11224 (fd5d0e90ce) read the
  same figure.
- Of 40 such walls (`f` of size 1e-3, `a` 1e-3 to 1), PR 11224 leaves 9 past ε,
  each of one span. Main leaves 34, 11 of one span. The rest are marched, and
  PR 11224 halves the gaps that they came from (`sampled_between`,
  `ssi/refine.rs`).

## Cure proposed

By the reviewer: measure the Hermite at settled points between its ends, as the
march's gaps are, and march where it misses.

## Done when

The pose above answers a branch within ε of the section, with a row beside
`a_branch_at_a_small_angle_stands_within_eps_of_the_section`
(`crates/geom-brep/tests/implicit_chart_section.rs`), which holds the marched
one.
