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

The correction puts a triangle read over δ a point at the middle of its free side whose chord sags most (`crates/mesh/src/correction.rs`, `point`). What is shown for that rule is narrower than this row's title: on forced first guesses it meshes every cell a centroid or the longest free side's middle meshes, and more. What is not shown is anything on a natural face: no face of the `mesh` or `sweep` suites reads the difference by outcome, so nothing says the rule is the better one on a body a user builds.

## Evidence

Taken on PR 7615's head (the tree at `8851f0af83`), through the seam the row below names: `correction::tests::forced`, which coarsens the target the first guess is sized at (δ times the scale's square). The tilted pair of balls of `trimmed::tests::a_first_guess_four_times_coarse_meshes_under_the_rule`, at δ 10⁻², 3·10⁻³ and 10⁻³, with the first guess 1.5, 2, 3, 4, 5, 6 and 8 times coarse, each of three rules built: 21 cells. An entry is the most correction rounds a face ran where the body meshes, and `—` where it refuses `CertificateExceeded` at the budget of 6.

| δ | rule | 1.5 | 2 | 3 | 4 | 5 | 6 | 8 |
|---|---|---|---|---|---|---|---|---|
| 10⁻² | the free side that sags most | 2 | 4 | 4 | 4 | 4 | 4 | 4 |
| 10⁻² | the centroid | 2 | 4 | 5 | — | — | — | — |
| 10⁻² | the longest free side's middle | 3 | 3 | 4 | — | — | — | — |
| 3·10⁻³ | the free side that sags most | 2 | 3 | 6 | 6 | — | — | — |
| 3·10⁻³ | the centroid | 2 | 4 | 6 | 6 | — | — | — |
| 3·10⁻³ | the longest free side's middle | 3 | 3 | 5 | 6 | — | — | — |
| 10⁻³ | the free side that sags most | 2 | 3 | 6 | — | — | — | — |
| 10⁻³ | the centroid | 3 | 4 | — | — | — | — | — |
| 10⁻³ | the longest free side's middle | 3 | 3 | 6 | — | — | — | — |

The rule meshes 14 cells, the centroid 9, the longest side 10, and the rule meshes every cell either other meshes. PR 7615's addendum review took the same 21 cells on the same head and read the same three counts.

What limits it:

- **Every cell is a forced first guess.** No natural face of the suites separates the rules by outcome. `crates/mesh/tests/rowless_cylinders.rs` holds point counts that differ by rule (the two-hole row), which is arithmetic and not a preference.
- **The cells are not 21 independent ones.** At δ 10⁻² the guesses 4, 5, 6 and 8 times coarse take the same 4 rounds under the rule: the review reads them as one lattice, the first guess capped (the angular cap, `sizing::turn_step`), so four cells are one.
- **One body.** The grid is the tilted pair alone.
- **Rounds, not cost.** Where all three mesh, the longest side takes fewer rounds at some cells (δ 10⁻², twice coarse: 3 against 4); the points added and the triangles are not compared.

An earlier grid on these cells (11, 10 and 4 of 21, with a cell where the rule ended `FoldedTriangle`) was taken while the seam scaled the steps instead of the target; that seam is retired and its numbers describe no tree.

## What the tree holds

`a_first_guess_four_times_coarse_meshes_under_the_rule` is one cell of this grid where only the rule meshes (δ 10⁻², four times coarse). It holds that a change of rule is seen.

## What would close this

A measure over natural faces that prefers one rule (rounds, points added, or triangles, over the suites), or a bound on the rounds one rule needs; then the rule is chosen by it and the row's cell by the measure.
