---
id: a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta
kind: issue
title: a torus of tube 0.5 less a corner brick refuses FoldedTriangle at δ 30 and 3, cause open
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P3
cost: M
---


Found by PR 8617's review (the fold read). A valid body refuses typed at a δ six times its tube radius and more; the cause is open. It is a refusal, not yet a misread.

## The body

The torus of radii 10 and 0.5, the two-arc circle `bulge_loop([((10, −0.5), 1), ((10, 0.5), 1)])` revolved a full turn about the sketch's `y` axis (`sweep::revolve`), less `sweep::test_support::brick` over `x ∈ (0.4·0.5, 50)`, `y ∈ (−0.23·0.5, 50)`, `z ∈ (0.13·0.5, 50)` (`topo::boolean::subtract`, both operands `finished`). Its construction is `crates/sweep/tests/a_thin_tube_cut_by_a_brick_meshes.rs`'s `torus`, with this brick.

## What it answers

Measured on `tesslane/fold-read` (the corner read, with the tie's rounding allowance), release:

- δ 30: `FoldedTriangle { face: FaceKey(3v1) }`, a torus face;
- δ 3: the same;
- δ 1: meshes, 198 triangles (91 on each torus face, 16 on the planes), closed.

With the flat-centroid read put back (main's read) the answers are the same at all three δ, and the rounding allowance changes none of them: no triangle of this body reads differently under strict zero.

## The review's trace

On `16f3ab8d65b`, by the review of PR 8617 and not re-taken here: 56 fold reads precede each refusal, and the flagged triangles face away from the face at all three corners, by −0.70 to −0.98 normalized (for instance −0.74, −0.74, −0.97 and −0.80, −0.98, −0.77), some at two corners with the third near +0.006. They are inverted in fact: not ties, and not a corner misread.

## What is not known

Why the lattice lays inverted triangles on this face at a δ six times the tube radius and over. First step: dump face 3v1's lattice and the triangles it inverts at δ 3.

## Not reproduced on main (2026-12-08, the pieces-a-turn traces)

This body, built with this row's construction (`crates/sweep/tests/a_thin_tube_cut_by_a_brick_meshes.rs`'s `torus(10, 0.5)` less the brick above, both `finished`), meshes on main `c8db2d2be` at δ 30, 3 and 1. It was traced with every `FoldedTriangle` site instrumented, and neither torus face takes a fold round. Whether a merge since `tesslane/fold-read` cured it, or the measurement there differed, is not read. `a-thin-torus-less-a-box-folds-past-its-rim-chord` is a thin-torus refusal that does reproduce on main; whether this row was that class cannot be read while its refusal does not reproduce.

## Closed (2026-12-24, tracker clean-up): fixed

Built by this row's own construction on main on 2026-12-08, the body meshes at δ 30, 3 and 1 with no fold round (the section above). The thin-torus refusal that does reproduce is `a-thin-torus-less-a-box-folds-past-its-rim-chord`.
