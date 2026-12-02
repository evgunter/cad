# Review — PR 8024, reach-preamble (frozen head `bc0b84677f`, base `e8d3e2cd5f`)

**Verdict: APPROVE.** Every claim HOLDS. No MAJOR. A real test gap: nothing sees the corner readers' speed lever (claim 7). It is pre-existing and not this diff's to close, so it is filed as a MINOR with a schedule owed.

## What I executed

- `cargo test --release -p topo --lib injective` on the head: **256 passed, 0 failed**.
- The base-versus-head differential. I built `demos/tour` `embed_walk` (release, eps 1e-9) on the head, then again with the base's `injective.rs` swapped into the same tree. The stdout is **byte-identical** (`cmp`).
- Five mutants on the head (patches in `review/reach-preamble-mutants/`), each run against injective's rows. Two of them also went through the walk.

  | mutant (in `leaves_line`) | rows | walk |
  |---|---|---|
  | m1: Chart-map speed ×2 (the line corner) | 256/256 pass | identical |
  | m2: all three callers' speed ×2 | 256/256 pass | not run |
  | m3: all speeds ×1e3 | 256/256 pass | not run |
  | m4: Chart speed ×1e-3 (the unsound direction for `on_vertex`) | 256/256 pass | identical |
  | m5: Chart periodicity → `[false; 2]` | **1 red**: `a_rulings_corner_is_read_by_the_line_only_where_the_curve_leaves_into_the_face` ("the helix's turn before passes through the cell") | not run |
- `scripts/gates/bit-identity-consumer.sh` on both the base tree and the head tree.
- CI on the frozen head. Run 46849770086 (`pull_request`, head_sha `bc0b84677f…`): `test (kernel)` success, `test (app)` success, `lint` failure (one step, below). `demos` was *skipped*, so the gate never ran the walk.

## Claims

1. **No reading moves — HOLDS** (by inspection, confirmed by the differential).
   - `reading` (`injective.rs:6115`) sends `Reading::Line` only on `Surface::Cylinder` and `Surface::Torus`. `present_line_corner` has one caller (`:6065`).
   - `present_plane_corner` requires `Surface::Plane` (`:6743`).
   - `vertex_corner` admits only `Plane | Cylinder` (`:6842`).
   - So no corner reader reaches a spline chart, or a point past a knot domain.
   - The only place the point door replaced the rectangle door is `reach_holds_only` under `Map::Chart`. The base had no `Chart` caller there; its two callers were both affine. The new caller, the line corner, reuses its own base expression (`point_eval` centre, `rect_enclosure` patch) unchanged.
   - The affine centre was `image((m,m),(m,m))`, which is `chart(iv((m,m)), …)`. It is now `chart(at(m), …)`. Both are `Interval::from_bounds(m, m)` (`:941`, `:945`), so the expression is identical.
   - Every other `chart_ball` site (`poses_of`, `present_wall`, `graph_read`, two rows) is the hand-spelled expression, character for character, and can reach splines. It reads the same there.
   - Head-only behaviour on a spline: none reachable.
2. **The three speeds are one quantity — HOLDS, bit-equal.**
   - `Surface::jet`'s plane arm (`geom/src/surfaces.rs:1436-1442`) computes `du = frame.u_ref()` and `dv = normal.cross(u_ref)`. That is the same expression `present_plane_corner` built.
   - `jet_on`'s affine arm forms `j.du * a[0] + j.dv * a[1]`. The old code formed `u_ref * w[0] + v_ref * w[1]`: the same operations in the same order, with `w` = the reach's `a`/`b` (`Map::Affine { o: p, a, b: bv }`).
   - Nothing rounds differently, so `leaves_line`'s decision cannot move.
   - Line corner: `jet_on` under `Map::Chart`, off splines, is `rect_jet(surface, x, y)`, which was the old `speeds(surface, x, y)`.
3. **Periodicity follows the frame — HOLDS.**
   - Line corner: the base passed `periodic_axes(surface)` and the head's `Map::Chart` arm reads the same.
   - Plane and vertex corners: both passed `[false; 2]` and both are `Map::Affine`.
   - The copy scan sees the same copies. m5 shows the chart arm is guarded by one row.
4. **`vertex_alone` — HOLDS.**
   - `corner_of` was `edges.is_empty() && osv(vs) == Some(v)`; it is now `osv(vs).filter(|_| edges.is_empty()) == Some(v)`. Both are pure and equivalent.
   - `graph_of`'s old text is the helper's body verbatim.
5. **What was kept apart — HOLDS.**
   - `vertex_corner` (`:6838-6847`) passes a shared edge near that is not one of its walls. `vertex_alone` refuses it.
   - `planes_through` takes `.first()` of several shared vertices (`:9280`).
   - The lens picks an end; it does not ask whether the shared cell is a vertex.
   - `no_other_copy` (a hull scan) and the turn checks read different ends of one argument. Unifying either way changes what is accepted.
   - None of them is secretly the shared rule.
   - The separator vertex lists are left undecided. See MINOR-2.
6. **`Stuck` loci carried — HOLDS.**
   - `Stuck::Edge(c.read)` from `placed` (`:6653`) is untouched.
   - `leaves_line`'s reflex arm still returns `Stuck::at(corner)`, and `corner` is still `c.vertex` / `v` at all three callers.
   - `present_vertex_corner`'s lean is outside the diff.
7. **The measurement — HOLDS, with a test gap.**
   - The 256 rows and the byte-identical walk reproduce.
   - **No row and no walk body sees the unified speed**: m1–m4 survive, including ×1e3 and ×1e-3.
   - Only periodicity (m5) is seen.
   - So the "no reading moves" evidence rests on the argument for claim 2, not on the measurement. The measurement could not have caught a speed regression.
8. **CI — HOLDS.**
   - The lint job fails only at `bit-identity-consumer.sh`, flagging `geom-brep/src/extent.rs:2745,2746,2795` and `geom/src/cover/tests.rs:2715`.
   - Running the gate locally on the base tree prints the same four lines and the same ERROR. The diff touches neither file.
   - (The `slow-set entry matches no test: b: n::z` `##[error]` lines in that log are a selftest's fixtures, not failures.)

## Findings

- **MINOR-1 (test gap, pre-existing, owed a schedule).**
  - The corner readers' speed lever is unguarded. `on_vertex` (`:5836`) levers the chart gap into metres by `speed`, so a *smaller* speed accepts a farther start: that is the unsound direction.
  - m4 (Chart speed ×1e-3) passes every row and leaves the walk identical. So does the opposite direction (m3).
  - It is the same shape as style Q3: no row goes red when the guarantee degrades.
  - Demonstrated by execution. Not this diff's defect, but the PR offers the rows as evidence of something they cannot see.
- **MINOR-2 (deferral without a schedule).**
  - The unit's second finding, "which vertices a separator lists is decided per arm", is answered only in part. The PR names the graph arm at `:9475-9476` and says it is "reported to the orchestrator, not decided here".
  - If merging closes the unit, that half of the finding leaves the tracker. Per Q6 it owes an issue file or a named unit.
- **NOTE-1.** The PR body says "86 solids". The walk prints 85 body lines plus an `eps 1e-9` header: 82 Embedded + 3 Crosses = 85, and `WALK TOTAL 82 of 85 hold`.
- **NOTE-2.** CI skipped `demos (tour + wild)` on this head, so the walk differential exists only as the author's local run and mine.

## Style

Questions exercised:
- Q1: prose sweep and shape sweep over `whole_turn(`, `Ball::holding`, `periodic_axes(`, `.norm().hi()` and the plane frame.
- Q2: the reconcile-grep over `:1700-9600`, which found nothing beyond `:6214`, plus reading the new one-liners.
- Q3: mutants.
- Q4: the `jet_on`/`jet` callers.
- Q6: the deferred items.
- Q7.
- Q8 was **not** done end to end. The file is 26,773 lines. I read `:1620-1880` and `:5820-7240` in full and the touched arms elsewhere.
- Q5 was not exercised.

- **S1 — `leaves_line` shadows its new `reach` parameter.** At `injective.rs:7136` `reach` is a `&Presented`. At `:7163` it is rebound as a chart-box hull, `let reach = reach_of(..)`. The same name means two different things in one function, and this diff introduced the collision. The same local name is the hull in `no_other_copy` (`:6465`). **sure**
- **S2 — `Presented::ball` has two spellings of "the rectangle's image" in one method.** The `Chart` arm calls `chart_ball`, which recomputes `rect_enclosure(x, y)` and bypasses the cached `whole()`. The `Affine` arm reads `whole()`. The `m` closure at `:1795` is built for both arms and used by one. **likely**
- **S3 — "an affine frame carries no copies" is an invariant held by a doc.**
  - `leaves_line` sets periodic to `[false; 2]` for every `Map::Affine` (`:7145-7148`).
  - It is sound today only because `present_vertex_corner` scanned the curve's copies itself beforehand. The doc at `:7131-7133` says so.
  - A future affine caller on a cylinder silently gets no copy scan. Under the old signature the caller had to write `[false; 2]` explicitly.
  - Q2 "the caller must" shape. **likely**
- **S4 — the "footprint narrower than a turn" check is spelled at least five times**, with no shared home:
  - `face_extent` `:2184-2189`;
  - `present_wall` `:5710`;
  - `present_line_corner` `:6678-6683`;
  - `present_vertex_corner` `:7011-7016`;
  - `graph_read` `:7431`.

  This diff adds a cross-reference comment at one of them (`:7006`), which is evidence of a comment doing a home's work. Other `periodic(..) && whole_turn(..)` sites in `topo` are worth sweeping. **likely**
- **S5 — the plane chart frame is spelled three times**: `(origin, normal, u_ref)` with `v_ref = normal.cross(u_ref)`, at `straight` (`:6321-6323`), `present_plane_corner` (`:6746-6758`) and `geom/src/surfaces.rs:1437-1438`. Claim 2's bit-equality rests on these staying in step by hand. Nothing ties them together. **likely**
- **S6 — `jet_on`'s flat-spline arm re-enters its own `OnceCell`.**
  - `jet_on` under `Map::Chart` with a flat rectangle on `Surface::Nurbs` returns `self.jet()`. `jet()` is `get_or_init(|| self.jet_on(self.x, self.y))`.
  - So if a presentation's *own* rectangle is flat on a spline, that is a reentrant init, and it panics.
  - Pre-existing and not reached by the corner readers (no splines there). But this diff adds a new `Presented::jet` reader (`leaves_line` via `speeds()`) on `Map::Chart`.
  - I did not construct a reaching case. **unsure**
- **S7 — the "two or more shared vertices" choice is argued at two sites.**
  - `one_shared_vertex`'s doc (`:5879-5885`) says reading at the first "would be as sound … no row reads it".
  - `planes_through` does read the first (`:9278-9280`), with a new one-liner giving a different reason ("a zero at another is not held").
  - That is two comments reconciling one choice. **unsure**
- **S8 — `vertex_alone<E>` is generic only so it can call `is_empty`.** The two callers carry near edges in two representations: `&[usize]` in `corner_of` and `&[(usize, _)]` in `graph_of`. That suggests "the near edges" has two shapes in this module. **unsure**
- **S9 — `chart_ball` (a free fn) sits beside `Presented::ball`**, two homes for "a rectangle's reach ball". The PR schedules the cell-ball class under charttail's open row (`work/charttail/a-cells-ball-is-spelled-at-four-sites-…`), which is a scheduled follow-up, not an unscheduled one. I record it for the class, not as a defect. **likely**
- **S10 — the speed's role in `leaves_line` is untested in both directions** (MINOR-1 seen as style). Any "certified" lever in this file is worth sweeping for the same shape: `graph_read`'s `lever` (`:7410`) and `leaving`'s `speed` (`:6513`) are the sibling sites. I did not mutate them. **likely**
