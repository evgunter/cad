---
id: the-corrections-point-rule-is-not-shown-better-than-a-centroid
kind: issue
title: the correction's point rule is not shown better than a centroid
status: open
opened: 2026-12-05
priority: P3
cost: M
---


## Finding

The correction puts a triangle read over δ a point at the middle of its free side whose chord sags most (`crates/mesh/src/correction.rs`, `point`). Nothing measured shows that rule better than a point at the triangle's centroid. The rule stays because nothing measured prefers another; no text in the tree may say it is the better rule.

## Evidence

The grid is PR 7615's delta review's, cited and not reproduced here. The tilted pair of balls of `trimmed::tests::a_first_guess_four_times_coarse_meshes_under_the_rule`, at δ 10⁻², 3·10⁻³ and 10⁻³, with the sphere arm's first guess 1.5, 2, 3, 4, 5, 6 and 8 times coarse (`correction::tests::forced`), each of three rules built: 21 cells.

| rule | cells that mesh, of 21 |
|---|---|
| the rule (the free side that sags most) | 11 |
| the triangle's centroid | 10 |
| the middle of the longest free side | 4 |

Only the rule meshes at 4 cells and only a centroid at 2. At δ 10⁻², three times coarse, the rule ends `FoldedTriangle` after six rounds where a centroid meshes in five. So the rule and a centroid are a wash on this grid, and the longest side is worse.

Every cell is a forced first guess: no natural face of the suites separates the rules by outcome. `crates/mesh/tests/rowless_cylinders.rs` holds counts that differ by rule (the two-hole row), which is arithmetic and not a preference.

## What the tree holds

`a_first_guess_four_times_coarse_meshes_under_the_rule` is one cell of this grid where only the rule meshes (δ 10⁻², four times coarse). It holds that a change of rule is seen, and its doc says it is a fit to that cell.

## What would close this

A measure that prefers one rule over natural faces (rounds, points added, or triangles, over the suites), or a bound on the rounds one rule needs; then the rule is chosen by it and the row's cell by the measure.
