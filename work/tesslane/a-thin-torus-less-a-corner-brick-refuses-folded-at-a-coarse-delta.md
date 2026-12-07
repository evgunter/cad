---
id: a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta
kind: issue
title: a torus of tube 0.5 less a corner brick refuses FoldedTriangle at δ 30 and 3, cause open
status: open
opened: 2026-12-07
priority: P3
cost: M
---


Found by PR 8617's review (the fold read). A valid body refuses typed at a δ six times its tube radius and more; the cause is open. It is a refusal, not yet a misread (`memories/refusal-text-is-not-cause.md`).

## The body

The torus of radii 10 and 0.5, the two-arc circle `bulge_loop([((10, −0.5), 1), ((10, 0.5), 1)])` revolved a full turn about the sketch's `y` axis (`sweep::revolve`), less `sweep::test_support::brick` over `x ∈ (0.4·0.5, 50)`, `y ∈ (−0.23·0.5, 50)`, `z ∈ (0.13·0.5, 50)` (`topo::boolean::subtract`, both operands `finished`). Its construction is `crates/sweep/tests/a_thin_tube_cut_by_a_brick_meshes.rs`'s `torus`, with this brick.

## What it answers

Measured on `tesslane/fold-read` (the corner read, with the tie's rounding allowance), release:

- δ 30: `FoldedTriangle { face: FaceKey(3v1) }`, a torus face;
- δ 3: the same;
- δ 1: meshes, 198 triangles (91 on each torus face, 16 on the planes), closed.

With the flat-centroid read put back (main's read) the answers are the same at all three δ, and the rounding allowance changes none of them: no triangle of this body reads differently under strict zero.

## What is not known

Which triangle reads folded, whether it is folded in fact (facing away at a corner), a tie, or a sound triangle the corner read misreads; and why the fold cure does not end. First step: dump face 3v1's triangle at the refusal with its corner dots, and the cure's rounds.
