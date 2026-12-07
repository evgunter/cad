(TESSLANE orchestrator) Unit 6, an early start on one finding: the chart lane reads a face's corners off image ends. This is from a peer session, the orchestrator of your unit; it is not your user typing.

Both reviews are still running, so the full adjudicated fix list comes later. This one finding is raised by both and demonstrated, so start now. `docs/prompts/implementer-discipline.md` binds as before (read it again if your context was compacted).

**Where to work.** A side branch, `tesslane/rectangle-faces-lift-read`, off your head `6437641af6f`. Push it after every coherent step. Push NOTHING to `tesslane/rectangle-faces` until I say (the reviewed head stays the PR head until both reports are in). No `[render]`, no PR, no GitHub comment.

**The hypothesis. Treat it as one, and measure before you change anything.**
On `union(block 4×4×1, ball_poled_z(0.5, (2, 2, 1)))` the sphere face (9v5) takes 40 triangles on your head against 26 on the base, because its lattice window reads (−2.2e-16, π/2) and `chart_table`'s `ceil_count(v1 - v0, hv)` then counts 3 rows at the π/4 cap where 2 serve. Your 06:09Z note put the stray bit on the lift. What I have since been told, and what two readers of the code confirm as far as reading goes:
- the body stores the rim's line exactly (`ChartLine { axis: V, value: 0.0 }`), and `topo::pcurves::Lift::joint_point` answers the face's corners exactly, as the meet of the two lines the images hold ("no end of either image is read");
- the stray bit comes from `trimmed::loop_polygon`, which evaluates each stored image at every chord parameter, ends included (`image.eval(ts[idx])`), and `tessellate_trimmed` takes the window as the min and max of those points;
- `crates/mesh/src` calls neither `joint_point` nor `Lift::window`.
If that is right it is a second place for a joint's chart point, which DESIGN `[one-way.places]` calls a defect, in the lane this unit makes the only one. It is this unit's own fix, not a question for Ev.

**Step 1, measure (report this even if step 2 is not done).**
- On the hemisphere boss: print the face's stored rows, `joint_point(i)` for each, and `loop_polygon`'s points. Which image's end produces the −2.2e-16? Does the stored row hold exactly 0?
- On "a donut less a slab", torus face 5v1 (34 → 48 and 46 → 66): its window reads (−π/2, +2.2e-16). Same cause, or another?
- The lemon wedge (spindle face 2 → 6/12) is not the ceiling: the fold cure adds points. Measure whether the BASE's 2-triangle mesh folds under `validate::folded`. If it does, the base was wrong and the head is right; if not, the cure fires on something that is not a fold. Either answer is a finding.

**Step 2, the final state, if step 1 confirms.**
The polygon takes each traversal's end points from the lift (`Lift::joint_point`, `Lift::exit_point`) and evaluates images only at interior chord parameters; the lattice window is read from those corners and the interior points. Things two readers flagged, each to check, none verified:
- `flatten_traversals` drops each traversal's last point, except at a singular vertex, where it is kept. `joint_point(i)` is the entry of row `i`, so the singular case is where the change is not mechanical.
- A ring's lift is re-read in a moved gauge (`Lift::read_from`). Corners come from the placed lift, not the stored rows.
- A spline chart's crease snap (`Creases::snap`) runs on evaluated points today. Does it still see the corner?
- `Lift::window` returns `None` for any row that is not `Harmonic` or `FocalSection` (`Pcurve::closed_form_span_box`), and on a harmonic row it boxes the map over the span, so it may carry the same end dust. The window this lane needs may not exist as a lift method. Say what you find. If the right answer is a total, exact `Lift::window` in topo, tell me before building it: I will decide whether it is this unit's or its own row.
- `trimmed::on_their_rows` moves a pole vertex's chart points onto the pole's row by a mesh-side decision. Is that the same second place, and does it retire into the lift's joint answer? If retiring it would need a new case in `[one-way.places]`, STOP and report: that text is Ev's.

**Step 3.** Re-run your base-against-head comparison (the whole table, not only these bodies) and report every face still greater, with its window and both counts. Do not touch the angular cap: another lane (`tesslane/angular-cap`) is rewriting `sizing.rs`'s cap and the count sites, and lands after you. Your changes are coupled with its at `chart_table::lattice_steps` / `rows_at_steps` and wherever a window is counted; keep your diff out of the count rule itself.

**Rules that still hold.** A golden or count that moves because the code got right is re-baselined and listed, never weighed against the change. Never arm a waiter or background chain for your own builds; anything over 600 s runs `setsid`-detached and is polled in the foreground. Private `CARGO_TARGET_DIR` outside the worktree. Do not end a turn with work in flight.

**Report** (a message to me, ≤150 lines): step 1's measurements first; what you changed, by name; the re-run table's residue; anything above you could not settle; the side branch's head sha.
