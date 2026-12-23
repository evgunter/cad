# Review: PR 9957 at `c7e0391442d` — a foot reads its spline's rounding scale off the net

**Verdict: APPROVE-WITH-FIXES.** The cost fix is real and reproduced, nothing unsafe was found, and no bracket is posed steep that was not. The fixes owed are to rows and to one unstated behaviour change (finding 1). Review rows are pushed on `scalar/review-foot-scale` (`23b072b78`, one file: `crates/geom/src/curves/one_foot/rows.rs`).

## Findings

1. **MINOR, DEMONSTRATED. The net's scale charges a light, far control point that the rounding does not scale with, and it turns steep feet shallow.** On the PR's own "sharp bend" fixture (control point 1000 m off, weight 1e-4), the residual's measured rounding about a foot is 0.6–2.9 units of `u·L/s` with `L` the *cover's* 11 m, i.e. about 0.01 of the new `L`. The same fixture is exactly where `steep` flips at `R = SESSION_BOX_EXTENT`: a foot at t=2.3 is `Steep`, reach 1.3e-15 m under the cover's scale, and `Shallow`, reach 8.9e-8 m under the net's. Sweeping the distance d (weight 1/d): no change through d=990, shallow at some feet from d=1000, at all four probed feet from d=2000; never a refusal up to 1e6. So "the old scale could stand under a control point" is true of the coordinate and not of the rounding, and "no answer moved" holds on the suites only. The session box admits by cover, not by net (`crates/topo/src/session_box.rs:1-5`), so such a carrier is inside the box. Kernel-made carriers: `Curve3` has only `Nurbs` and `Periodic` splines, circles are analytic, and the author's count gives a largest ratio of 2, so a kernel carrier gets there only with net coordinates past about 1000 m; an imported rational curve (a wide conic arc as one quadratic) gets there easily. Safe direction, but the PR body and `Reads::far`'s doc should say it, and a row should hold it. Rows: `probe_a_far_light_control_point_unposes_the_steep_bracket`, `probe_residual_rounding_against_the_lever`, and the asserting `a_light_far_control_point_poses_its_curves_feet_shallow`. `sure` on the measurements, `likely` on the kernel-carrier reading.

2. **MINOR, DEMONSTRATED. "Read once per curve" is pinned by nothing.** Mutant M1 (`one_foot.rs:260`: `n.largest_coordinate()` replaced by an unheld `net::largest_coordinate(n.control())`, a pass per foot) leaves all rows green: the counting row counts restrictions, and a net pass takes none. The `OnceLock` (`nurbs.rs:375`, `2187`) can be deleted with no row going red. `sure`.

3. **MINOR, DEMONSTRATED. The bounding row stays green under four wrong scales.** `a_splines_rounding_scale_bounds_every_coordinate_its_evaluation_reads` is green with: the first control point skipped (M2), the `z` channel dropped (M3), `hi.abs()` alone (M8), and a non-number read as 0 rather than infinite (M12, `net.rs:155`; no fixture has one). It reds on the last point skipped (M10) and on the cover coming back (M4, both rows red: "768 against 96", "11 under 1000"). My row `the_scale_reads_the_nets_first_point_its_last_and_every_channel` reds on M2, M3 and M10. M8 and M12 remain unpinned; M12 may be unreachable at `f64` if `new` refuses a non-finite net. `sure`.

4. **NOTE, DEMONSTRATED, older than this PR. `steep`'s lever does not cover `C′`'s rounding, under either scale.** Where the gap is large against the curve's feature size, or the weights are very uneven, the root's place moves far more than "a few units in the last place of `L ÷ s`": a 1 mm wiggle 900 m out with `q` 1 m off reads 1279–1675 units (weights 1) and 2420–2487 units (weights 1, 40, 0.02), 1.9e-11 m at one foot posed steep (`L/s` ≈ 69 m); uneven weights at ordinary size read 20. Plain curves read 0.7–4. `C′` rounds at the net's size over the knot span, not per unit of `|C′|`. Owes a filed row; not this PR's to fix. `likely` (the measure is the scatter of `g` over 400 adjacent floats about a line).

5. **NOTE, BY-INSPECTION. A conic's or a line's scale is now covered per `far` call** (`one_foot.rs:263-275`), up to three times an `f64` search with a held end, where it was once per `with_reads`; and never at `Interval`, where it was once. Cheap carriers; no row counts it. `sure`.

6. **NOTE, BY-INSPECTION. `walk.rs`'s `lever_length` is not the same cost defect, and is the reading this PR's row calls red.** It covers the span once per walk (`composite/walk.rs:269`, `996-1024`), beside `pieces`, which restricts that span anyway. But it reads "the largest magnitude the chain carries" off a span's cover, which by this PR's argument stands under a control point. Given finding 1 I think the cover is the better reading in both places; either way the two now disagree and the PR left it "not examined". `likely`.

## Claims

1. **Held as a bound; the derivative is not covered, before or after.** The net's largest coordinate bounds every coordinate read and answered (inspection; rows at `f64` and `Interval`; periodic reads `two_turns`). `C′`: finding 4.
2. **Held.** The cover's scale exceeded the net's in 0 of 400 random splines (weights 1e-2..1e2, offsets to 900), 0 of 600 planar ones, 0 of 4 periodic. By construction: `spline_pieces` is *met with* the whole net (`cover/readings.rs:407-409`). Largest new/old seen 1.42.
3. **Falsified as "no case".** Finding 1: reach changes from d=1000 m at the session box; no refusal seen.
4. **Held.** Two construction sites, both empty (`nurbs.rs:548`, `751`); `with_span_memo` clones the same net (`2219`); fields private, no `&mut self`; `Curve3::Nurbs` holds an `Arc`, so clones share the lock. `Sym::structure_bracket` reads the value's own number (`sym.rs:5894`), no session.
5. **Held.** `far` is read only in `posed`'s `lever` (`one_foot.rs:563`), reached only at `Witness::Inexact`; `proved` never reads it. `Enclosed::lever` has no reader outside rows. A cover logs nothing (`cover/readings.rs` has no `k_stats` call). `settle_foot` searches on the value view, so a dual runs its base's route.
6. **Held.** Same operands in the same order; `lever` and the slopes are now read once, not twice, at a steep bracket. Under `unposed-sign` the lever and slopes are now evaluated where they were short-circuited; they are pure.
7. **Half falsified.** Reds on the cover coming back; does not red on a pass per foot (finding 2). Wrong scales that stay green: finding 3.
8. **Held.** `restrictions.rs`, the `mod.rs` line and the `blossom.rs` call are byte-identical to PR 9880's head `4f5a9c1df`. `Interval` is counted once (its override calls the counted `blossom::restrict_window`), every other scalar once in the default. Merged with 9880 in a scratch tree: all four of its counting rows pass (`an_edge_that_keeps_its_cover…`, `a_held_rows_pieces…restricted_once`, `a_second_cell_beside_an_edge…`, `a_cube_with_a_spline_edge…`) with this PR's two. The calls are under `cfg(any(test, feature = "test-support"))`.
9. **Held.** Cone bite at ε 1e-12, opt-level 1 (test crate at 1 too), alternating on an idle 4-core box: head 49.6 s and 56.4 s, base `6fbcbd9ec` 85.7 s and 85.2 s. Stack samples: base 24 of 64 in the foot search, 21 of them in its cover; head 1 of 41 in the foot search (in `speed_hi`), none in the scale. On head `probe_tube_analytic`/`one_arc` is 21 of 41, `image_with` 11: the author's account. Nothing of the foot search is left worth taking out on this row. The drum pair and the cone-and-ball row were not run.
10. **Held for cost, with finding 6.** `lever_length` is one span cover per walk. I did not re-run the author's sweep of the other `cover_over` sites.
11. **Accurate.** The embed row: reproduced red on this head (`a_foots_seed_is_read_only_where…`; the read is `topo/src/clearance/part_distance.rs:3788`). The one-arc row: consistent with my profile; its 12-14 figures not re-measured. The dual row: yes, PR 9203 caused it too — before it (`78165e506`) `on_carrier.rs` had no `value_view()` call, and `settle_foot`'s (`on_carrier.rs:875`) is the only one now. P2 is sensible: no slow row runs at a dual. It is rightly a row of its own.

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q6, Q8; Q2 and Q7 lightly.

- **Q1, `sure` — start here.** `geom_brep::box_reach` (`geom-brep/src/extent.rs:1044-1051`) calls itself "the one spelling" of the largest coordinate of a box; `net::largest_coordinate(&[lo, hi])` (`one_foot.rs:273`) is now a second, in a crate below it. With `lever_length`'s own fold (`walk.rs:1006-1012`) that is three. The brief's item 4 asked for one home.
- **Q4, `likely`.** The PR sets a rule (the scale is at least every coordinate an evaluation reads) by fixing one reader, and leaves the sibling `lever_length` on the old reading (finding 6).
- **Q5, `sure`.** `steep`'s doc still writes `L = ‖C‖∞ + |q − C|`, "the carrier's largest coordinate magnitude" (`one_foot.rs:305-306`); for a spline it is the net's now, which is the whole point of the change.
- **Q5, `likely`.** `Reads::far` is documented "between two places … an evaluation there reads" (`one_foot.rs:235-238`); for a spline the places are ignored and the whole net is read.
- **Q5, `sure`.** `restrictions.rs:1-4` says a restriction is `blossom::restrict_window`; with this PR's extra call it also counts the default `SpanLocate::restrict_window`. Kept verbatim for the merge, so the fix belongs to whichever lands second.
- **Q3, `sure`.** Findings 2 and 3. Also the bounding row's premise leans on the one fixture where the old scale differed, which is the fixture finding 1 shows did not need the larger scale.
- **Q2, `unsure`.** The field doc "a number that mints no node, so a symbolic session keeps it too" (`nurbs.rs:372-374`) explains a difference from its neighbours that nothing tests.
- **Q7, `unsure`.** A cached pass over a net is a small thing to add a field, two destructure edits and a doc for; I would have measured the uncached pass first. The author gives a reason (it grows with the net).
- **Q6, `sure`.** The measured claims in the PR body (largest ratio 2, zero smaller of 65,586) have no guard and no stated reason they need none; the throwaway comparing build is gone.

## Executed

- Built the head (dev) and ran `geom`'s `one_foot::rows`; eight mutants one at a time (M1, M2, M3, M4, M8, M10, M11, M12), results above. M11 (periodic reads half of `two_turns`) is green and probably equivalent.
- Five probes and two rows of my own, on the review branch.
- Merged tree with PR 9880: six counting rows across `geom`, `geom-brep`, `topo`.
- `sweep`'s `all` at opt-level 1 on head and base; four timed runs; gdb stack samples of both.
- The filed red slow-set row, on head.
- Not run: the fast sets (per the brief), the drum pair, cone-and-ball, the `ONE_FOOT_MUTANT` builds, clippy on my rows, anything at a dual.

## Deviations

- **Dual not fixed (disclosed, filed):** owes the follow-up it has.
- **`OnceLock` beside the speed memos, not PR 9880's table (disclosed):** better than the brief; it is the curve's existing shape. Unpinned (finding 2).
- **Counter plus one call (disclosed):** fine, checked against 9880's rows.
- **Target missed on main (disclosed, filed):** the account holds on the cone bite.
- **`gap-along-zero` not run (disclosed):** older than this PR; unscheduled.
- **Silent:** the steep-to-shallow change of finding 1, and the per-call cover of finding 5.
