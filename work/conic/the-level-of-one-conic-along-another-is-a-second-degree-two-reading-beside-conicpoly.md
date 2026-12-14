---
id: the-level-of-one-conic-along-another-is-a-second-degree-two-reading-beside-conicpoly
kind: issue
title: The level of one conic along another is a second degree-two reading beside ConicPoly
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by the review of PR 9141 (`conic/level-jet`), its S4 and S1.

## The site

`geom_brep::curve_pair::pose::Level` (`Level::jet_at`, `Level::fourth`,
built by `pose::level_on`) reads `b`'s level `F = X²/A² + Y²/B² − 1`
along `a`'s points, with its first three derivatives and a bound on the
fourth. That is a quadratic form composed with a conic's position: a
degree-two trigonometric polynomial in `a`'s parameter, which is the
domain of the polynomial along a conic. `ConicPoly` (PR 9150,
`conic/polynomial`) states the same kind of reading for a squared
distance from a point or an axis, its products and `jet_at`. So the
kernel holds two homes for a degree-two reading along a conic.

**S1.** `level_on` bounds `|x₀|` by reading `b`'s level at four
parameters of `a` it names itself (0, π/2, π, 3π/2: two antipodal
pairs). Those four reads are of where `a` is, and the centre census
(`scripts/gates/conic-centre-reads.sh`) cannot see them. The
polynomial's own amplitude, or its range over a turn, would give the
same bound without hand-chosen parameters.

## Owed

Once PR 9150 lands, `Level` moves onto `ConicPoly`. Its jet and its
fourth-derivative bound come from the polynomial of `b`'s quadratic form
along `a`'s position, and `level_on`'s four reads go. The readers are
`pose::window`'s `Window::read` and `coplanar_ellipses`'s subdivision
(the `jet` closure).

P2: no wrong verdict follows from it. The bound is sound, held by
`curve_pair::pose::level_rows` and
`the_level_fourth_bound_holds_with_the_centres_far_apart`. The two homes
are a duplication, and `level_on`'s reads are invisible to the census.

## Door three's remaining readers (2026-12-14, from PR 9157)

`two-conics-are-compared-through-three-doors` closed with doors one and
two built (PR 9157). Door three, one's level along the other's position,
is this row's once `Level` moves onto `ConicPoly`. The readers it leaves:

- `curve_pair/pose.rs` `level_on`: its `x₀`, read at four named
  parameters (S1 above);
- `curve_pair/pose.rs` `coplanar_circles`, which reads two circles'
  stored centres;
- `topo` `ring_path.rs` `coplanar_apart`.

Each reads one conic's distance or level along the other, and none
compares anything else by centre.

