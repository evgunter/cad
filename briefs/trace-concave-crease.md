# EMBEDCHART trace + fix: a concave crease between a cylinder and a plane beside a seam's vertex (P0)

Row: `work/embedchart/a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure.md`. Read it whole, including the 2026-12-15 landing-census section. It is P0: it blocks the EMBEDGATE gate (`embedgate/gate`) from landing.

Read `docs/prompts/implementer.md` (it binds you), `CLAUDE.md` and `work/embedchart/program.md`.

## Witnesses
Each is green on main and refused `Uncertified { Departure }` on `embedgate/gate`. Use the gate tip current when you start, and measure on main merged with it.
1. `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`: Cyl 1v9 / Plane 2v5 across rim circle 6v1.
2. `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`: Cyl 4v1 / Plane 10v3 across 13v3, and Plane 1v1 / Cyl 10v7 across 32v1.
3. The original 30 readings from editor-core `intent_s6_d_tangency.rs` / `intent_s6_e_traced_on_a_face.rs`, through a temporary `clearance::embedded` probe. These are lower priority than 1 and 2.

## Step 1: trace (report before you fix if the fix is not ours)
For witnesses 1 and 2, name the refusing cell, its presentation, and which arm fails to separate. The row's lead: the cylinder's cell beside the seam's vertex is the reflex-corner cell of `a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`. Check that row's status, and read whether the carrier arm (`creased`) offers a sign on the corner piece.

Decide the owner:
- EMBEDCHART (presentation, zero naming) or EMBED (the carrier arm);
- EMBEDSMOOTH (separators, `seam_parted`), EMBEDCORNER (`present_plane`) or EMBEDGATE (the Departure arm).
If it is not ours, report to @parent with the trace and stop. If it is a design fork, report the fork and stop.

Note: PR 9356 (band extent, merging soon) and `embedchart/straight-rounding` (S3 in `first_order`) are in flight in the same file, `crates/topo/src/injective.rs`. Merge main often, and say if your fix overlaps theirs.

## Step 2: fix (if ours and local)
Fix it on `embedchart/concave-crease`, from main:
- rows that pin the presentation;
- a crossing negative;
- mutants, each red;
- the witnesses measured on the gate merge.
Run the census door and the tour before and after.

Update the row, with `pr:` set, and add log lines to work/embedchart/log.md only. Don't write work/embedgate/. Send EMBEDGATE (session_01BJC3B5VnVPNBUnubXXnFfw) the witness results directly. Open a PR, wait for `gate ok`, and report to @parent. Don't merge.
