---
id: a-one-face-ball-on-a-spline-wrap-edge-meets-the-trimmed-lane-unmeasured
kind: issue
title: A one-face ball whose wrap edge is not an iso carrier routes to the trimmed lane, which has not been measured on an all-spur loop
status: open
opened: 2026-11-11
priority: P3
cost: E
---


PR 6823 taught the iso-rectangle walk the one-face ball: a sphere face
whose loop walks one wrap edge from pole to pole and back
(`mesh::walk::wrap_strip`, `crates/mesh/src/walk.rs`). That walk sees the
face only when the dispatch sends it to the curved lane. The dispatch
(`crates/mesh/src/tessellate.rs`, near line 259) sends a face to the
trimmed lane first where `trimmed::has_trim_carrier` holds (a conic or
B-spline trim carrier, `crates/mesh/src/trimmed.rs` near line 372), or
where a sphere face carries a tilted circle (`trimmed::has_tilted_circle`,
near line 281, through `takes_sphere_arm`).

So a one-face ball whose wrap edge is a spline from pole to pole, or any
carrier other than a meridian circle, never reaches the strip. It meets
the trimmed lane, which places each loop by its lift
(`topo::Body::loop_lift`, read at `crates/mesh/src/memo.rs` near line
755) and the sphere arm's pole placement (`trimmed::choose_pole_azimuths`,
near line 2099). Nobody has measured that lane on a loop that is all
spurs. Its chart image is empty, so the polygon the lift draws has zero
width unless the lane reads the tip's reset the way the walk now does.

**Reach.** No door mints a wrap edge that is not a meridian today. The
seam clause puts a wrap edge "round the axis" at a conventional place,
and revolve, import and the Euler doors all mint a circle meridian.
A STEP file stating a spline seam pole to pole is the plausible route
once import mints the wrap tip
(`work/importgate/import-mints-the-wrap-tip-at-a-chart-singularity.md`).

**What it needs:**
1. Build the body (the one-face ball with its wrap edge restated on a
   spline that interpolates the meridian).
2. Record what `tessellate` answers.
3. If the answer is a hole or a census panic, have the trimmed lane read
   the empty chart image as the strip does, or refuse it typed.

Moved from TESSWALK to TESSLIE on 2026-11-20, by `git mv`, when TESSWALK merged into TESSLIE: TESSWALK held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

## Re-read against the tree (2026-12-10)

PR 8613 retired `walk::wrap_strip` and the curved lane, so the lane split this row describes is gone. Every curved face, the one-face ball included, meshes on the chart lane over its lift:
- `tessellate::route_of` and `trimmed::face_domain` read the lift.
- `trimmed::loop_polygon` takes each traversal's ends from `Lift::joint_point` and `Lift::exit_point`.
- On a meridian wrap edge, the lane meets an all-spur loop and reads the tip reset correctly, through the lift (`mesh/tests/the_one_face_ball.rs`, every row).

What the row asks is still unmeasured: a one-face ball whose wrap edge is NOT a meridian circle (a spline pole to pole). The lift's tip reading and `loop_polygon`'s image-form match then meet a non-harmonic image on an analytic chart:
- `Projected`, `Spiric` and `FocalSection` images are read.
- `General`, `Fitted`, `IsoLine` and `IsoArc` refuse `UnsupportedCurve`.

Which of these such an edge mints, and so whether it meshes, refuses typed, or reaches the census, has not been built. The site is now `trimmed::loop_polygon` over `trimmed::face_domain`.

**Reach may have grown.** `import-mints-the-wrap-tip-at-a-chart-singularity` closed with PR 7774. Import's singularity pass (`step-import/src/normalize/singularity.rs`) adopts a wrap edge "the file states" ending at a pole as stated. So a STEP file whose seam is a spline from pole to pole may now reach this case, where the row's "Reach" said no door minted one. I have not built such a file.

2026-12-24 (tracker clean-up): the premise of the first half is gone. PR 8613 retired the walk and the dispatch, so every one-face ball, a meridian-wrapped one included, meshes on the chart lane (`crates/mesh/tests/the_one_face_ball.rs`). What is unmeasured is only a wrap edge that is a spline from pole to pole.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
