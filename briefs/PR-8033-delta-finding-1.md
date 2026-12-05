# PR 8033: a finding from the delta review, to measure now (it rides your merge pass)

Demonstrated at the bound by one reviewer; no body was built. I take it: item 6 is not cured as the row and the PR body say.

## The finding

**The quarter parallel answers tightly at one orientation only.** The same one-span rational quarter (weights 1, cos 45°, 1) of a parallel of the unit sphere (equator; latitude 45°) and of a unit cylinder's rim, its start at azimuth τ in place of 0, minted by `chart_pcurve` at ε 1e-9; `speed_bound(0, 1)` against the sampled azimuth speed 1.6569:

| turn τ | pieces | bound | bound / true |
|---|---|---|---|
| 0 | 2 | 2.3433 | 1.414 (the committed row's pose) |
| 0.3 | 1 | 5.6070 | 3.38 |
| 0.1 | 1 | 16.598 | 10.0 |
| 1e-2 | 1 | 165.70 | 100 |
| 1e-3 | 1 | 1656.99 | 1000 |
| 1e-4 | 1 | 16569.9 | 1.0e4 |
| 1e-6 | 1 | 1656993 | 1.0e6 |
| 1e-9, 1e-12 | 2 | 2.3433 | 1.414 |
| −1e-3 | 1 | 1656.99 | 1000 |

The arithmetic: the controls are (cos τ, sin τ), √2·(cos(45°+τ), sin(45°+τ)), (−sin τ, cos τ). Their x range straddles 0 and their y range starts at sin τ, so the mint's sector condition holds with no cut, and the axis-aligned box of the whole quarter reads a lever of sin τ where the curve stands 1 from the axis. Only where the box touches the axis within the band does the mint halve the piece, and that is the pose the row pins. The window box of the reviewed head read the same three controls: this is not new looseness, it is item 6 found at one pose and closed at that pose.

The same family at random, as reported: 3,000 kernel-minted conic arcs (small circles of a sphere in drawn planes; plane sections of a cylinder; 1 to 4 rational spans of 11° to 176°), 29,708 asks: none refused, none under the true speed, the loosest azimuth bound 2,601 times the image's.

What the mesh is said to do with it (read, not run: `chords.rs:431–452`, `sizing.rs:390`): on a sphere face a turn of 1e-6 asks past `MAX_SPHERE_EDGE_CHORDS` and refuses `SphereTrimShape { ChordBudget }`, "passes so near a chart pole", for an arc of the equator, which is item 6's false type under another cause; on a cylinder, cone or torus arm there is no per-edge budget, and at a turn of 1e-3 a quarter rim meshes at about 1,000 times the chords it needs.

The bound is on the safe side throughout, and the fitted sections this unit is for are not touched by it (their parts are short). What is false is `work/tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound.md` being `closed`, the PR body's quarter bullet read as a cure, and the quarter row, which draws one pose and cannot fail on this.

## What I ask, in this order

1. **Confirm the table** on your merged tree (three turns are enough), and say if the reading of `chords.rs` is right by running one sphere face and one cylinder face bounded by a turned quarter, if such a body is cheap to build (the reviewer did not build one).
2. **Measure a cure before building it, and tell me the numbers first**, as with item 6. The requirement: how loose a part's lever reads must not depend on how the frame is turned. Two ways that come to mind, and you may have a better one: (a) halve a part while its box's radial extent exceeds its lever (then the true distance is within twice the lever on every sub-part), to a bounded depth, the bound the largest over the sub-parts, each sub-part read by the same restriction; (b) the distance from the axis to the convex hull of the part's restricted controls in the plane across the axis, which is frame-free by construction but has no like form for a torus's core circle. For the candidate: the table above; the random family (loosest bound over true); the search row's soundness and answered share; the fitted corpus (bounds and all 60 triangle cells against the head); cost per ask.
3. **If it holds and is small, it lands in this PR** with the turned poses in the quarter row (drawn turns, a stated factor) and a mutant that reds it, and the row stays closed truthfully. **If it does not hold or is not small**, the row reopens with this table and the false `ChordBudget` cause named, the PR body says the quarter answers tightly only where the mint cuts it, and the turned pose is pinned as measured.

This does not stop the merge of main or the rest of `briefs/PR-8033-after-fix-pass.md`. Whatever lands goes to both reviewers with the merge as one addendum.
