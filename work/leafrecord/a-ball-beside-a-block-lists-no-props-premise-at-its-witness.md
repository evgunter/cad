---
id: a-ball-beside-a-block-lists-no-props-premise-at-its-witness
kind: issue
title: A ball beside a block lists no props premise at its witness since PR 11279, so the point replay's parity row stops on the ball
status: open
opened: 2026-12-28
priority: P2
cost: E
---


`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`
(`crates/editor-core/tests/witness_premises_rows.rs:145`) asks that a ball
beside a block lists its `props_sphere_*` premises
(`geom_brep::SphereFaceRead::CircleFit`) on the `f64` witness's verdict
vector. Since BOXFINISH PR 11279 ("Check 6 reads a sphere's seam region where
a face holds a wrap tip", merge `6062b7c09d7`) the witness lists no `props_*`
premise at all, and the row stops: "the ball's premises are not on the
vector: {}". Bisected over main's first-parent merges between the nightlies of
2026-12-25 and 2026-12-26: PR 11199's merge `c90a78fffc4` passes this check,
PR 11279's fails it. The same on main `070f3ba4009` at 1e-9, 1e-6 and
1.37e-12.

That PR reads a seam region by its members' chart images. Whether the ball's
sphere premises are now taken on another road, and so the vector says less of
the sphere, or the row's check names a premise that the witness no longer
needs, was not looked into.

The row is pinned red on that stop at every ε (GREEN, lane C, round 13).
Past it, the cup's vectors still part
(`work/embed/the-cups-witness-and-point-replay-vectors-part-since-7974.md`),
which this stop hides.

## Done when

The ball's sphere premises are on both vectors again, or the row names the
premise that a ball's witness lists now, and its pin returns to the cup's
parting.
