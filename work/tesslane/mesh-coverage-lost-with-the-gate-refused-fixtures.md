---
id: mesh-coverage-lost-with-the-gate-refused-fixtures
kind: issue
title: mesh coverage lost with the fixtures the gate refuses, to rebuild on finished bodies
status: open
opened: 2026-12-12
priority: P2
cost: H
refs: [tessellate-takes-the-finished-body]
---


Filed by `tesslie/finished-body` (2026-12-12). With `tessellate` taking `&AtRestBody<f64>`, the mesh fixtures below no longer reach the mesher: the gate refuses them. Each measured geometry the mesher meets on a finished body too, so the coverage is owed back on a finished body that a public verb, or the finishing path, builds. The gate's verdict is in brackets.

**A ruling or seam carried by more than one edge.** The fixtures split an edge with `split_edge` and left its stations joinable [JoinableVertexAtRest]. A finished body holds such a ruling where a third edge meets it from the faces on its other side, so the walk's handling is live and what is missing is the fixture.
- `split_rulings.rs` (17): rulings split within the development's resolution, a hair from an end, within 2⁻²⁷ of the slant, beside a draft cone's corner, beside a large cone's rim end, beside a needle cone's apex (refused undecided); runs of one, two and three on a cut cone face and on its seam; frustum and draft-cone seam splits; a cone band shorter than the resolution; a one-chord face to the apex split at both rim ends; a shell thinner than δ split or unsplit; a thin D-prism split on every line edge; the join splitting the same at every ε. And the slow set: a split side adds one triangle per point; no walked triangle has an edge a neighbour makes (a band, a D-prism, half cylinder, half cone, wedges and an apex cone, every line edge split, at three ε) [JoinableVertexAtRest, and DescriptionNotAdjacent on the band's surgery]; a walked face whose neighbour holds both rims shares no edge; every close split of a draft cone's rulings meshes; a notched wall with a split ruling answers as the unsplit wall; a one-chord face through the apex with both sides split meshes [VolumeUncomputable]; a run anchored by the apex on a needle refuses unresolved [TiedVertexUnread].
- `swept_faces_split_and_placed.rs` (4): every edge split and then placed, meshing watertight around its volume; a split band wider than a half turn, placed or not; a split and placed swept face that is not refused.
- Donuts with a split seam or rim that mesh and measure as the unsplit donut, and differ only on the seam column (`iso_rectangle_door.rs`, `mesh7r1_probes.rs`, `mesh10r1_probes.rs`, `mesh10r2_probes.rs` ×3, `r2_mesh7_probes.rs`). Split children partition their parent's parametrisation. A reparametrised split child refuses at the fold. A split lineage survives a graft.
- `route_rows.rs`: a split-side body records the walk's decisions.
- `rowless_cylinders.rs`: each rowless wall with every line edge split at its middle and placed obliquely, every cylinder face still its boundary points alone at δ 10⁻².
- `the_one_face_ball.rs`: the wrap edge split into two or three edges is one strip, whichever half the walk opens on.

**A lone void** [NegativeVolume]: the one-face ball's and the one-face spindle's reversals, each meshing watertight around the void's volume (`the_one_face_ball.rs`). A cavity in a finished body can carry them. The band-sense row (`m5_s10_face_sense.rs`) was rebuilt that way: brick ∖ ball.

**Memo keys on mutated bodies** (`patch_memo.rs`). Each mutation made a body the gate refuses:
- the trimmed lane hits when only the face across an edge changes [ScaffoldAtRest];
- the trimmed NURBS lane misses when its surface changes [DescriptionNotAdjacent];
- the planar lane reads neither the stored plane nor the sense [LoopRoleInverted];
- the trimmed lane misses when only the sense flips [CurvedSenseInverted].
Each key property needs two finished bodies that differ in that one input.

**A `General`-imaged wall against its oracle** (`sweep/tests/m8_4_intersection_iso.rs`, `a_degree_two_widening_tessellates_against_the_oracle`, slow set): a degree-2 widened chart with an intersection seam carrying a `General` image, meshed at 1e-5 of the model, patch for patch against the oracle prism's walls [DescriptionNotAdjacent, TransverseNotIntrinsic on the recharted seam]. It is a schedule and watertightness row for the General image's speed bound.

**The short-loop floor, and a join split between two spline faces** (`faces_that_bound_no_region.rs`, `a_lens_of_two_short_arcs_meshes_at_a_coarse_delta`) [ScaffoldAtRest]: a lens of two distinct arcs on one flat NURBS patch, each arc one chord at δ 0.1 by its sagitta. It was the one witness that `chords::short_loop_floors` gives such a loop four points, red without the floor, and the one witness of `mesh::join` splitting a diagonal laid by both of two spline faces on one sheet. An extruded lens of the same arcs is not a rebuild: its cylinder walls already chord each arc more than once, so it meshes with the floor disabled (measured).

**Refusal order under parallelism**: two faces refusing differently report the first in arena order at every thread count (`errors.rs`). The fixture poisoned two of the washer's faces [DescriptionNotAdjacent]. A finished body whose two faces refuse differently would restore it.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
