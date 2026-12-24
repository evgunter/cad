---
id: a-large-right-cone-does-not-revolve-at-fine-eps-and-its-volume-is-unread-at-the-default
kind: issue
title: The cone (0,0),(1000,0),(0,1000) does not revolve at eps 1e-12, a 4000 one at no eps, and the 1000 one's mass properties are not read at the default eps
status: open
opened: 2026-11-17
priority: P3
cost: M
---

Found by PR 7054's review and reproduced by its implementer (`a-run-of-ruling-points-the-development-merges-is-re-split-after-the-triangulation`); neither looked into the cause.

## Finding

Bodies built with `crates/mesh/tests/split_rulings.rs`' `turned` (a profile revolved about `y`):

- The right cone `(0, 0), (1000, 0), (0, 1000)`, a full turn, does not revolve at ε 10⁻¹² (`revolve` answers an error; payload not read). At the default ε and 10⁻⁶ it builds.
- The same cone at height 4000 does not revolve at any of the three ε.
- On the 1000 cone at the default ε, `reach_probes::geometry_enclosing` panics at `pinned_volume` (`crates/mesh/tests/reach_probes.rs`, near :232) on every cell that tessellates, at every δ from 1000 to 1. The cones of height 1 and 100 (half-angles 2°, 10°, 45°) and of height 1000 at 2° do not. It is the unsplit body's mass properties that `pinned_volume` reads, so the split and the mesh are not involved; the panic's payload was not read.
- Related: at ε 10⁻⁶ a wedge of 0.05 of the wall `(1, 0), (2 + tan 0.01°, 0), (2, 1), (1, 1)` does not revolve (`ChartSingularityUndecided { point: Apex }` on its cone face).

## What it costs today

`split_rulings::a_split_beside_a_large_cones_rim_end_meshes` and `a_one_chord_face_through_the_apex_with_both_sides_split_meshes` read `check_mesh`, `check_winding` and the count relation and not the volume where the 1000 cone meshes (`holds_the_relation`, which counts those cells), and use cones of height 1 at ε 10⁻¹².

Owed: the cause of each (which decision escalates or refuses, at what margin), and whether a part of size 1000 failing to revolve or to be measured is a band scaling with the part's size.

**The default-ε witness now stops at the session box (ONEROUND, PR 7272,
2026-12-11).** With certification asking the session box of every
edge, the full revolve of the 1000 cone (rim vertex at (1000, 0, 0))
refuses at its seam's placeholder circle, 2 m past the box, so `mesh`'s
`split_rulings::a_split_beside_a_large_cones_rim_end_meshes` is pinned at
that refusal at the default ε and reads nothing of the cone there; its
1e-6 and 1e-12 arms (height 1) run as before. The placeholder is retired
by `work/oneround/an-edge-with-no-locus-of-its-own-has-no-carrier.md`,
which changes that row back. (2026-12-15: main retired `split_rulings.rs`
in `15e7532cb0`; the box's refusal of the 1000 cone's full revolve was
then pinned by `sweep`'s `session_box_reach`. That unit retired the
placeholder, and the row is now
`session_box_reach::a_full_revolved_cone_with_its_rim_on_the_boxs_face_builds`:
the cone builds at the default ε and 1e-6, and stands down at 1e-12.)

**A second witness at 1e-12 (ONEROUND, `oneround/no-carrier-edge`,
2026-12-15).** A washer `(999, 0), (1000, 0), (1000, 0.5), (999, 0.5)`
revolved whole about `y` does not revolve at ε 1e-12: the door refuses
`DescriptionUncertified { error: AnalyticRung3(KernelLimit { operand:
Cylinder, bound: 4.31e-12, margin: 4.31e-12, stop: Stall, width: 4.89e-12,
extent: 2825.6 }) }` (CI run 49575779083, `test (kernel)`, eps 1e-12). At
the default ε and 1e-6 it revolves and its outer rim chamfers
(`sweep` `band_chamfer_frustum::a_one_edge_rim_on_the_session_boxs_face_chamfers`,
which stands down at 1e-12 on this). The same question: whether a part of
size 1000 stopping at fine ε is a band scaling with the part's size.
