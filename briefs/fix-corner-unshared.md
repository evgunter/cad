# EMBEDCORNER: fix pass for corner-unshared (PR 9076)

The review of `0897c2c449` is APPROVE-WITH-FIXES, with no MAJOR. Its report is `review/corner-unshared.md` on `origin/embedcorner/review-corner-unshared` (`d6938352ba`), with artifacts in `review/corner-unshared/`. Read it in full. Below is the orchestrator's adjudication.

`docs/prompts/implementer-discipline.md` still governs. Use foreground builds only, default identity, no trailers, and push after each step.

## TAKEN

1. **MINOR 1.** Pin M6, M7 and M11 with the reviewer's rows (`probe-rows.patch`), and correct the PR body's reason for M7: the PR's own fixture reaches `Point(XLo, YLo)` from a cell past the vertex.
2. **MINOR 2: the unit's step 1, as written.** Choose the edge to read from geometrically, as the one the other bends onto, so that a straight corner whose arc bends off the line's face side is read from the arc's side rather than by nothing.
   - If that needs a decision the fork did not make, or a reading that does not exist yet, stop and report it. Do not narrow the step silently.
   - If you build it, re-measure the four witnesses.
   - If you do not, file a row for the bend-away corner on `work/embedcorner/`. It should cite design report B ("read as one run through the vertex, as today") and the unit's step 1.
   - Either way, the bend-away leg of the row asserts the refusal's type (`Local`), not `is_err()` (style).
3. **MINOR 3: trace the refused line reads.** By the PR's counters, the unshared line reading refuses far more than it reads: 1,280 refused against 82 read with nothing shared on the inflection ruling; 586 against 128, and 3,656 against 452 at a vertex alone, on `join2_r1`.
   - Break the refusals down by cause: the cell is too large for order two, the bend-away corner of item 2, or something else. Give the table in the PR body.
   - File a row for any cause you cannot explain.
   - If the breakdown shows row 1's own geometry still refusing, reopen row 1. Otherwise its closure stands, with a line saying what the breakdown found.
4. **MINOR 4.** List the closure job's red (`pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`, clevis; also red on 9069, so the base's) among the PR body's base reds.
5. **MINOR 5.** Fix the prose that cited the old premise:
   - `present_corner`'s "this is the one reading" at a vertex alone;
   - its conclusion that `E` is the shared cell;
   - `Zero::Through`'s and `Zero::Point`'s producer lists.
6. **NOTE 4.** `Run` and `Both` share `Read`'s arm in the zero match. Make a `Both` or `Run` corner reaching `present_plane_corner` fail loud, or refuse typed, rather than be handed a side that names one of its walls.
7. **NOTE 2.** `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound` reads `Crosses` at d = 1.16e-13 on `9v1/10v1` (Plane/Cylinder) on a body its test builds SOUND, on base and head alike. Add it as evidence to `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md` if it is that mechanism: a touching pair split past depth 40 and read on the distance path. If it is not, file a row.
8. **Style: the shape the unit closes.** The corner reading is still chosen by `c.on` in four places: `curved_walls`' order, `present_corner`'s `run_from_line` fallback, `present_plane_corner`'s lens gate, and `reading_in`'s early return.
   - Fold together what can be folded. Give each remaining site a disposition line in the PR body: why the share must choose there.
   - Look at `present_line_corner` and `present_curved`'s corner path for the same shape, and say what you find.
9. **Style: one predicate per question.**
   - "The read edge is a line" is asked four ways (`corner_of`, `line_unshared`, `plane_line`, `present_plane_corner`). Give it one home.
   - `plane_line` and `vertex_corner_in` share their admission test (`h.harmonic().is_some() || h.is_enclosed_only()`). Share it, since `after_quadrant`'s order rests on the two admitting the same corners.
10. **Style, smaller:**
    - `line_unshared`'s name and doc: it is true for any corner at `Nothing`.
    - `after_quadrant`: keep a refusal's type where the quadrant is `Local` and the line's refusal is `Structural`, or show the case unreachable. Trim its doc to the invariant, without "as before".
    - Rename `a_planes_corner_at_a_vertex_alone_is_its_quadrant` to what it pins.
    - `OnShared::Nothing`'s doc should say what `corner_of` tests, not where it is reached.
11. **The EMBEDCHART row's loose "so"** (claim 7). Fix that sentence in the row you filed.

## NOTED, no change

- **NOTE 1** (the probe branch is not the frozen head): no action.
- **NOTE 3 and NOTE 5:** this PR and 9069 both stay stacked on `embed/corner-order-up` and retarget to main once EMBED's unit lands. The second to merge brings in the first, owes the seam row (`seam-probe.patch`), and carries the base-red rows if 9069 has not landed them. Do not reconcile with 9069 now.
- **The `quadrant()` taste note:** your call.

## Then

Push, wait for `gate ok` (expect only the base's reds), and report the new head with a line per item.
