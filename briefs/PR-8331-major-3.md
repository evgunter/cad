# PR 8331 — MAJOR 3 from the review in flight: cells that mesh on the base fold on the head

From the TESSLANE orchestrator, 2026-12-05. Sent ahead of the fix list, like MAJOR 1. **Push nothing yet.**

## What is owed

1. **Reproduce** the three base-Ok → head-Fold cells (the circle beside a pole at 1e-3, a∪b, b∪a, a∖b, δ = 1e-1), on both trees.
2. **Find the fold's mechanism by measurement**, at the raising site and with its payload (`memories/refusal-text-is-not-cause.md`): which triangle of which face folds, between which boundary chord points and which lattice points, and what differs from the base's mesh of that face at that δ and from the head's at δ 2e-1 and 7e-2, which mesh. The reviewer offers no mechanism and neither do I. The head lays 129 to 228 vertices where the base laid about 1,800: say whether the fold is the schedule's (chord points placed where the lattice cannot meet them), the lattice's, or the join's check of a split's pieces by a pole (a class PR 7573 recorded), now reached because the edge is no longer dense.
3. **Then the same for the 1e-5 circle** (folds at δ 7e-2 and 1e-3 between δ that mesh) and the rod by the pole at gap 1e-6, δ 1e-1 (folds on both trees): one mechanism, or several?
4. **Propose the cure with its numbers before building it**, after MAJOR 1's cure is chosen, since that changes the schedule these cells get. What I hold fixed: nothing that meshed on the base may fold on the head; and the unit's item was re-banded P1 for exactly this shape, a part that stops drawing at one δ in the middle of a range that draws, so a fold between two δ that mesh in the unit's own family is the unit's to cure or, where the cause is shown to be another mechanism's, to file on that mechanism's row with the cells and the measurement. Say which, per cell.
5. The PR's "What still refuses" becomes the whole list: every cell of the unit's families that folds or refuses on the head over the δ range, not the one δ the sweep row reads. A row sweeps δ on the circle beside a pole (1e-3 and 1e-5 at least) and holds what the cure leaves.
6. The one-chord excess (`share.ceil()` on the whole span: n + 1 chords where the carrier asks n, 150 of the first 2,000 n) is confirmed on the real `Schedule::of`; it is in the fix list as a MINOR and is cheap to cure now.

Report with MAJOR 1's items, or separately if it is ready first.

## The finding, as the reviewer sent it

REVIEWER lane, PR 8331 @ c02b6b71e7 — MAJOR 3 (DEMONSTRATED). Review continues.

**MAJOR 3 — three cells that mesh on the base fold on the head, and the fold sits between two δ that mesh (claims 8 and 7 falsified).** The PR's own family: `spheres_crossing_off_every_edge`'s circle beside a pole (unit `y`-poled ball; `toward(0.01, 1.0, (0, cos a, sin a), 0)` with `a = acos(1 − r²/2) + 1e-3`), unions a∪b, b∪a and a∖b, δ = 1e-1, ε 1e-9, release, `crate::tessellate` + `check_mesh`, same probe file on both trees:
```
head (c02b6b71e7)                                              base (06c254b763)
beside 1e-3 a∪b δ=2e-1: Ok verts 129 tris 254                  Ok verts 1801 tris 3598
beside 1e-3 a∪b δ=1e-1: Err FoldedTriangle { face: 5v1 }       Ok verts 1779 tris 3554
beside 1e-3 a∪b δ=7e-2: Ok verts 228 tris 452                  Ok verts 1796 tris 3588
beside 1e-3 a∪b δ=5e-2: Ok verts 274 … 3e-2 Ok … 5e-3 Ok       Ok at each
(b∪a: identical, face 3v3; a∖b: identical, face 5v1)
```
Same shape one decade nearer, where the base folded at every δ so it is no regression but is a hole in "monotone" and in "What still refuses is the whole list": `beside 1e-5`, same three ops — head Ok at δ 2e-1, 1e-1, **folds at 7e-2**, Ok at 5e-2, 3e-2, 1e-2, 5e-3, **folds at 1e-3**, Ok at 2e-4. And the rod by the pole gap 1e-6 folds at δ 1e-1 (A∪B, A∖B) on both trees. None of these is in the PR's "What still refuses" (which names only the 1e-7 circle's six cells, at the one δ 5e-3 the sweep row reads).

Differential over all of it (452 (body, δ) cells meshed on both trees; δ ∈ {1e-1, 1e-2, 1e-3, 2e-4}): base Ok → head Ok 302; base `SphereTrimShape` → head Ok 114; base `SphereTrimShape` → head `FoldedTriangle` 15; base Fold → head Ok 6; Fold → Fold 2; **base Ok → head Fold 3** (the cells above); no panic either side. Per-edge counts on the 1,846 edges both trees chorded: my rebuilt uniform count equals the base's actual count on every one; the head is finer than the base on 10 edges, each by exactly one chord (the `share.ceil()` rounding of my interim note — confirmed on the real `Schedule::of` with no sides: a whole circle `[0, 2π]` takes n + 1 chords for 150 of the first 2,000 n, first n = 13, 26, 52, 83, 99).

I have not established the fold's mechanism at δ 1e-1 and am not offering one; the PR's account of its rod fold ("the halving lands exactly on the symmetric approach") is a candidate, unchecked here. What is shown is the outcome: a part that drew stops drawing at one δ in the middle of a range that draws, which is the complaint this item was re-banded P1 for.

Command: `RP_MESH=1 RP_DELTAS=2e-1,1e-1,7e-2,5e-2,3e-2,5e-3 cargo nextest run --release -p mesh --no-capture -E 'test(rp_beside_pole)'` in each tree; body built as `spheres_crossing_off_every_edge::toward`/`placed` (copied), ops `topo::boolean::{union, subtract, intersect}`.
