---
id: a-shells-reference-moves-when-the-body-is-reverted
kind: issue
title: A shell's reference point moves when the body is reverted
status: open
opened: 2026-12-18
---


A shell is measured about one point, its reference: the start vertex of
the first half-edge of its first face's outer loop (`face_start`,
`crates/topo/src/props.rs:5283`, read by `reference_of`,
`crates/topo/src/props.rs:5388`). `revert` reverses each loop, so that
half-edge's ends swap and the reference moves to its other end. On
`m5_boss(3, 0.0, 1.0)` it moves from (1.025, 1.3969, 1) to (1.55, 1.7, 1),
the two ends of one 120° arc of the top cap.

Every face's term then reads about a different point. In ℝ the shell's
sum does not depend on the point once its loops close through their
vertices (`[geom-brep.face-anchored.closed]`), but in `f64` the two sums
round apart: on PR 9529 the reverted boss's volume is
`-0.3848451000647493` against `0.38484510006474926`, one ulp off
negation, though each face's own term negates bit for bit about its own
datum. `crates/sweep/tests/m5_s12_curved_ops.rs`'s
`revert_uses_the_plane_normal_for_planes_and_the_sense_bit_for_charts`
asserted the volume bit-negated; on main it held because the two sums
happened to round alike, and PR 9529 holds it to rounding.

A reference that revert leaves in place (a function of the vertex set,
such as the first half-edge's two ends read symmetrically, or the
corner of the face's vertex box) would make the reverted volume
negate bit for bit again. It moves every shell's reference, so every
pinned volume moves with it.
