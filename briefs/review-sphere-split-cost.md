# EMBEDCHART — review: sphere-split-cost (single review)

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8108, branch `embedchart/sphere-split-cost`.
- **Frozen head**: `b812c1c3622f48f30d52dfc716c9da1ddcf512df`.
- **Implementer brief**: `briefs/sphere-split-cost.md`.
- **Row**: `work/embedchart/an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image.md` (P0, main red).
- **Measure branch**: `origin/embedchart/sphere-split-cost-measure` (MEASUREMENT ONLY).
- **Probe branch**: `embedchart/sphere-split-cost-review`.

Since PR 8050 a sphere's stored chart reads an off-axis circle's projected
row (`Form::Row`) by enclosure, and that weak success shadowed the pose,
which `present` tried only where the stored chart failed. The fix tries the
poses wherever the stored chart presents a quadric side by enclosure alone,
and takes a pose's presentation where one reads the cell.

## Claims to falsify

1. **Choosing is sound.** Each presentation is the face's part of the cell
   by its own argument, and `departure` reads whichever it is handed. Check
   that a pose's presentation is taken only on `Some(Ok)`, never on a pose's
   error or a partial answer, and that `posed_cell`'s rectangle holds every
   point of the sphere in the cell's box (try a cell straddling a pose's
   seam or pole).
2. **`by_enclosure` is exactly the shadowing case.** A `Zero::Curve` whose
   form is `Form::Row`. Look for a side read by enclosure that the test
   misses (a corner zero, a run, a wall), and for a closed-form side it
   catches wrongly.
3. **The one-shared-vertex arm.** It passes `Poses::none` and keeps its
   stored reading. Check that is deliberate and that no cell reaches the
   pose through it.
4. **Mutants.** M1 and M3 go red; M2 and M4 are argued not to over-certify.
   Confirm the argument, and write one the PR did not run on the choice
   itself (e.g. prefer the pose's `Err` over the stored `Ok`).
5. **Nothing moved but cost.** The census reports identical verdicts over
   the file's 139 tests and an identical tour walk. Confirm on bodies the PR
   did not ask, including a sphere against a plane and a lune.
6. **The §5 sweep.** Its blind spot is a walk-level arm chosen on
   `departure`'s outcome. Look there.

## Siblings

PR 8049 (sphere-corner, about to merge) touches `poses_of`, `beside_curve`,
`reading` and `vertex_corner`; the PR says they compose. PR 8052 (node-corner,
fix pass) and 8073 (fold-back, in review) touch `injective.rs`. Note
conflicts; do not resolve them.

## Out of scope

- The two bodies where the stored row beat the pose (filed P2).
- Main's other reds (`ruled_region_rows` 30 against 29, and the rest
  filed under GREEN).
