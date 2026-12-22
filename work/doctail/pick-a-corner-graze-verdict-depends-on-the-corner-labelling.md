---
id: pick-a-corner-graze-verdict-depends-on-the-corner-labelling
kind: issue
title: whether a corner graze on a near-coplanar candidate survives INFORM depends on which corner the tessellator labelled tri[0]
status: closed
opened: 2026-09-16
priority: P2
cost: H
closed: 2026-11-30
---


## The finding

`ray_triangle` (`crates/editor-core/src/resolve/pick.rs`) refuses a
barycentric whose rounding interval covers `[0, 1]`. The interval's
width comes from `triple_bound`, which sums MAGNITUDES of the
operands — `|s|`, `|d|`, the edges — and so does not shrink where the
barycentric's own value does. A graze through a corner has `u` and `v`
exactly `0` or `1`; its bound is whatever `|s|` and the edges make it,
and on a candidate at the certification's floor that is wider than the
range. The graze is refused.

**That much is a cost, and is stated at the door.** What is a defect
is that it is not symmetric. The bound for `u` is
`triple_bound(s, d, e2)` and for `v` is `triple_bound(d, s, e1)`, so
which terms vanish depends on which corner is `tri[0]` — the corner
`s = origin − tri[0]` is measured from. Relabel the same triangle and
the same ray gets a different verdict.

Pinned by `a_corner_graze_is_admitted_or_refused_by_its_label`
(`crates/editor-core/src/resolve/pick.rs`, adopted from review lane
pick2-r2). On the `near_tangent` fixture at `k = 32`, a ray through
corner `b`:

| labelling | `u`, `v` | `ray_triangle` |
| --- | --- | --- |
| `(a, b, c)` | `1`, `0` exactly | `Some(1.0)` |
| `(b, c, a)` | `0`, `0` exactly | `None` |

One geometry, one determinant to the bit, two answers. At `k = 8` no
labelling admits a corner graze at all.

The corpus instance is `cut_cylinder` at open, `+z` through
`(-0.4842915805643155, 0.12434494358242767, 0.0595152840731647)` at
all three of the wide aim's reaches: `main` answers the aimed vertex
at `t = reach` exactly, the tree answers `0.5356375566584823` further
(`crates/viewer/tests/review_pick2_r1.rs`, the `aim_lost` column).

## Why it is a defect and not a fact

The project's ruled position is that a pick answer depends on the ray
and the mesh, not on an incidental ordering: the tie-break is total
and documented precisely so that two candidates that are genuinely
indistinguishable are separated by a stated rule rather than by
whichever the loop met first. A verdict that turns on corner
labelling is the same class — an answer decided by a datum the caller
cannot see and the tessellator did not intend to carry — and the
tessellator is free to emit a triangle's corners in any rotation.

## Shapes

- **Symmetrise the bound**: take each barycentric's bound as the
  maximum over the three labellings, or over the two the barycentric
  is not measured from. Deterministic and labelling-free, at the cost
  of being the widest of three — which refuses more grazes, not fewer.
- **Measure `s` from the nearest corner** rather than `tri[0]`: makes
  the bound smallest where the graze is, but makes the door's `u` and
  `v` no longer Möller–Trumbore's, so `t`'s projection changes with
  it.
- **Answer it inside the `t` ruling**
  (`what-t-the-pick-door-answers-and-with-what-width`): if an
  admitted candidate carries a `t` interval and the tie-break decides
  overlap, a refused graze matters less, because the neighbour that
  answers is no longer silently preferred.

Not resolved by implementing one: it changes what the door refuses on
a class the corpus exercises.

## Measured under the clamp (EDIT-PICK3, 2026-09-16): it survives

The `t` ruling asked whether the asymmetry vanishes once the hit point
is clamped into the closed triangle. It does not, and it cannot: the
clamp changes what the door ANSWERS, not what it ADMITS, and the
verdict this row is about is a refusal at INFORM. The row's own pin,
`a_corner_graze_is_admitted_or_refused_by_its_label`
(`crates/editor-core/src/resolve/pick.rs`), is unchanged and green
under the clamp — `(a, b, c)` admits the graze at corner `b`,
`(b, c, a)` refuses the same geometry.

The third shape (“answer it inside the `t` ruling”) is also measured
and does not close it: the interval order makes the refused graze
matter less only where the neighbour that answers OVERLAPS it, and the
corpus instance (`cut_cylinder` at open, `+z` through
`(−0.4843, 0.1243, 0.0595)`) is not that case — it is the same shape as
the gallery ring's, a candidate certified to a piece of the ray shorter
than its distance from the aimed vertex. This row stays its own, with
the first two shapes untried.

## Re-banded P0 → P2 (2026-09-29, EDIT orchestrator)

A band says what the row is, not how urgent it feels. This is a
rounding residue of the certified pick determinant: which candidate a
near-coplanar graze keeps depends on a datum the certificate does not
carry. That is P2's subject, interval and error propagation. It is not
a normal verb broken on normal geometry. Its cost (H) and its fix
shape are unchanged.

## Closed by `vgeom/pick-band` (2026-11-30)

The INFORM acceptance and its `triple_bound` widths are gone. The
crossing is now decided as if exact: a graze at the band first, then
the ray's orientation about each EDGE (`dir · ((p − o) × (q − o))`),
which reads each edge alone, so every rotation or reflection of the
corners gets the same verdict, and two triangles sharing an edge compute
its orientation as exact negatives. Pinned by
`every_labelling_of_a_triangle_gets_one_verdict` and
`a_ray_onto_a_shared_edge_meets_one_of_its_triangles`
(`crates/editor-core/src/resolve/pick.rs`); the row's own pin,
`a_corner_graze_is_admitted_or_refused_by_its_label`, is deleted with
the acceptance it measured. The `near_tangent` fixture's ray is a graze
at the band under every labelling, so it is a miss under all six.

Correction (2026-12-01, PR 7928's review): there is no graze. A ray
meets a triangle at every slope, by the edge orientations alone (each
read from the ray's point beside that edge), and the `near_tangent`
fixture's ray is therefore met under all six labellings, at one `t` to
the bit (`every_labelling_of_a_triangle_gets_one_verdict` compares the
bits); the sentences above calling it "a graze at the band" and "a miss
under all six" are superseded.
