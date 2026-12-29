---
id: two-shells-that-touch-along-an-edge-of-one-carrier-refuse-as-spheres-that-meet
kind: issue
title: "The union of a ball and a rod, less their common part, refuses SpheresMeet: two shells on one sphere that share only an edge"
status: open
opened: 2026-12-29
priority: P1
cost: E
---

Found by the trace of
`work/sectarms/a-ball-cut-by-a-rod-combines-with-neither-again.md`: one of its
36 refusals, and the only one of its kind.

## What

A is a ball of radius 1 at the origin, and B is a rod of radius 0.4 along `z`,
its axis at `x = 0.3`, from `z = -2` to `2`. `(A ∪ B) ∖ (A ∩ B)` refuses
`SpheresMeet { verdict: Zero }` with a margin of 0, on `SphereSphereNested`, at
1e-6, 1e-9 and 1.37e-12 (main `2401f8df304`). The other four operations on that
pair answer.

It should be the ball outside the rod and the rod outside the ball, of volume
`|A| + |B| - 2 |A ∩ B|`, touching along the two section edges. A union is
allowed to be so pinched (`crates/topo/README.md`, tier 3), and so is this.

## Why

`A ∪ B` keeps the sphere outside the rod, and `A ∩ B` the two caps inside it.
They are on one carrier, and share the section edges and no area.

- The pair is settled one carrier, so its refusal is held for the shells'
  verdicts (`OnDeferred::hold`, `crates/topo/src/boolean/ops.rs`).
- `OnDeferred::answered` answers it where at most one of the two shells is
  kept. Its reason is that Eq. 15.3 keeps one copy of the patch at most. Here
  both shells are kept, rightly, because there is no patch.
- So all twelve held pairs keep their refusals, and the first is raised. Four
  of the twelve are sphere pairs, and eight are pairs of the rod's wall.

## Cure

A settled pair that is known to share no area has no patch to keep twice, and
is answered. The glue door reads whether two faces share area
(`crates/topo/src/boolean/glue.rs`), and `SettledPair` does not say it. Not
prototyped.

PR 11582 changes `ops.rs` and `glue.rs`, so this waits for it.

## Other walls (2026-12-29)

With a cylinder, a cone's frustum or a torus for the ball, `(A ∪ B) ∖ (A ∩ B)`
refuses `FallbackExtentUnsupported`: "tangent or near-tangent carriers and no
crossing layer saw an event". The volume is the same sum. The poses are those
of `crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs`. Not traced.
