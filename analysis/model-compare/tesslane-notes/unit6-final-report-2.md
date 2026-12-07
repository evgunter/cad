unit 6 FINAL REPORT, part 2/2.

4 STRAND SWEEP. Filed: work/tesslane/the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller.md (P3, M). Its hit list:
- props require_iso_rectangle, require_one_chart_branch and iso_rectangle_sides;
- Pcurve::is_non_iso_form;
- topo chart_iso::{traversal_kind, TravKind, iso_side_starts};
- loop_points::loop_pinches;
- tess-meter's grid_counts restatements.
Disposition: left in place. They are other crates' public API, read only by tests now, and NEARPOINT/SPIRICARM ground.
The second pass (4feb5ab852) found about 25 names the first pass missed: mesh src and test prose, the geom-brep README's C12 consumers and inventory item 6, the sym manifest's walk.rs site, and the in-crate witness_bodies mount that allow(dead_code) hid.
BLIND SPOT: the sweep is by name. Test prose that describes the retired mechanism without naming it ("the strip", "columns", "the walk" meaning the iso walk) is not exhaustively swept. review/ and the docs/*LOG* files are left as history.
Other rows filed: none beyond the strand issue (and its tess-meter bullet).

5 TIMES (local, release)
- Mesh suite, -j 4, both runs pre-merge: base 537.7 s wall (602 tests) → after 514.7 s (559 tests). The 544 common tests' summed time went 1803.7 → 1762.8 s (winding_rows frustum 18.2 → 0.6 s; turned ball/cylinder 189.9 → 169.5 s).
- Fast set: the new rows take ≤ 0.17 s alone; route_rows' K stream (0.39 s) is already in the slow set; CI's fast-set check found 0 over the bar.
- Tour tess-budget (Q2): 5aa54eaf2d, whose main base is merge-base 33f05eada4, took 9m10s and 9m21s (two runs). main@1ef08dbb58 took 18m55s. The final head took 19m29s, +3% over main. NOT bisected. The window is 33f05eada4..1ef08dbb58 on main; local, release, budget feature, no env.

6 S3 — where join::held's no-normal flags come from. held passes each piece's per-corner `singular` flags as validate::folded's `no_normal` (join.rs:492–498; folded skips a flagged corner, validate.rs:381). The flag rides each Corner from the emitting lane's Book::push note (join.rs:100–116, read back into Corner at join.rs:346–351):
- lattice/CDT arm (trimmed.rs:1672): a corner whose mesh id is in singular_vertices, decided at the run's band by AnalyticRow::is_singular or CollapsedSides::holds;
- ruled walk (trimmed.rs:3879): the apex corner;
- a split's cut point is always false (join.rs:418).

7 Q3 — germ evidence paragraph: not in; I have pushed nothing after the frozen head. Please add it at closing. The data: run 47746366704, job 146389589094 (test (kernel), head 57dafdda57), 2026-12-07, at ε 1e-12: `CAD_FUZZ_SEED=0x0796f6bb0d2976dc CAD_FUZZ_EFFORT=1`: depth -9.57200665501609e-3, g 3.7862612794338864, b 4.712463974375736: 2 certified, 4 true.

8 UNCERTAINTIES. The census key collision noted in part 1. The tess-meter probes now describe a retired lane (filed). The merge commit a79fd62d06 has git's default message, without the trailer. Local test runs predate the last two merges.

9 PR DESCRIPTION (ready to paste)
---
Every non-planar face now meshes on the chart lane from its stored lift. The route is plane or chart lane, and nothing else chooses a lane.

What changed
- A cylinder or cone face whose lift is two rows on coordinate lines is walked (`ruled_walk`). Every other face takes the lattice. The chart table states the steps, the pole guard and the one-row floor.
- The route reads each non-planar face's domain before the chord pass. `DomainUnread { OuterOpen | Gap }` is the one refusal of a loop the lift cannot place.
- Retired: the curved lane (`curved.rs`), `walk::loop_polygon` and what only it read, the props-door routing, and six `TessellateError` variants (pncad-py follows).
- A singular vertex's chart `v` takes its row's `v`, on the copy nearest it (`on_their_rows`).
- `[mesh.sizing]`'s rim-chord bullet is re-worded with the item's sentence; READMEs and module docs describe one lane.

Evidence
- A per-face census at δ, 2δ and δ/2 over `mesh`, `sweep`'s meshing modules and the tour (`measure/unit6`, deleted before merge).
- No face meshes with more triangles anywhere. The torus fillet bands take 2 rows, not 3. Every newly refused face is named with its validity at rest.
- Goldens and pinned rows are re-baselined, listed in the review report. The tess-budget sheet is unchanged byte for byte.
- Mesh suite 537.7 s → 514.7 s; the tour is +3% over main.

Filed: `work/tesslane/the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B3QmZnX3DsdHJoe1G5
---
