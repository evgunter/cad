---
id: a-saddle-cut-by-its-tangent-plane-builds-at-its-closed-form
kind: issue
title: A saddle cut by its tangent plane refuses at the spline × plane pair, where its closed form is a straight section of two crossing lines
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P3
cost: H
refs: [a-spline-wall-cannot-say-whether-it-holds-a-pierce-point]
---

Filed by SPLITDOOR on `splitdoor/section-line-components`, from the
saddle witness of
`splitdoor/a-straight-section-of-two-crossing-lines-off-a-cone-pairs-germs-across-the-crossing`.

## What

The block `x, z ∈ [−1, 1]`, `−2 ≤ y ≤ x·z`, lofted along `z`
(`sweep::loft_body`, degree 1), has the hyperbolic paraboloid
`y = x·z` for its top wall. The half-space `y ≥ 0` (a brick with its
bottom face on `y = 0`) is tangent to that wall at the origin and cuts
it along `x = 0` and `z = 0`: a straight section of two lines crossing
at a point. Closed forms: the block holds `8`, its part above the plane
`1/2`, so `∩ = 0.5`, `s ∖ h = 7.5`, `h ∖ s = 255.5`, `∪ = 263.5`.

Every op refuses at the spline × plane pair:

- `∩` and `∖`, either way round: `CurvedPairUnsupported { site:
  RevertRoster, kind: Nurbs, other_kind: Plane }` (the spline × plane
  arm is on the union's roster only, `boolean/reduce.rs`
  `boolean_arm_exists`).
- `∪`, either way round: in the join, `GermFrameUnsupported` for the
  saddle wall against the face `y = 0` (SECTARMS'
  `a-nurbs-wall-against-a-plane-has-no-germ-frame`). Before the
  `splice/held-pierce` change (2026-11-03) it refused at the held pierce
  (`HeldPierceUnbuilt`), where the wall's trim could not be lifted past
  the sweep's null edges. That trim now reads the block's corner
  pierces at `(±1, 0, ±1)` off its carrier.

`crates/sweep/tests/a_saddle_cut_by_its_tangent_plane.rs`
`a_saddle_cut_by_its_tangent_plane_refuses_at_the_spline_plane_pair`
pins those refusals.

Past them the pair is a tangency between distinct carriers at a point:
two smooth carriers meet in two crossing lines only where they are
tangent, so the section has a singular point there, a C7 construction
the section does not mint. Where it builds, the join pairs its germs
by the line each rides (`boolean::join::germ_branch`,
`Branch::Line`), which today only the plane × cone apex line pair
mints: a spline × plane section of crossing lines would mint its line
ids the same way.

## Done when

The saddle builds every op at its closed form, membership held at the
lattice, at ε 1e-6, 1e-9 and 1e-12, or refuses typed at the tangency
by name; the pinned row turns into that.

Moved from SPLICEFACE to SPLICE on 2026-11-02, by `git mv`, when SPLICEFACE merged into SPLICE (the track budget now counts P0 and P1 rows only).

## The stop has moved (2026-12-24, tracker clean-up)

The refusals listed above are history. Every op now refuses `Join(UnpairedLooseEnds { count: 4 })`: the wall's node with the plane is minted by no pass (`a_saddle_cut_by_its_tangent_plane_refuses_at_its_node_under_every_op`). `work/sectarms/a-saddle-cut-by-its-tangent-plane-leaves-its-nodes-four-chord-ends-unpaired` holds the cause, and closing it is what is left of this row.

## Closed (2026-12-24, tracker clean-up): merged into `a-saddle-cut-by-its-tangent-plane-leaves-its-nodes-four-chord-ends-unpaired`

The same run and the same end state. That row holds the present stop and its cause, and the closed forms are carried there.
