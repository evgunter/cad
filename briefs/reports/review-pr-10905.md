# Review: PR 10905 at 4ea3e5382004, against base 7d0e6e64f13

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 5 NOTE, plus style. No value moved at any scalar I ran. The pair's tangents are right in all four cases. One stored tangent did move at `Dual<Interval>`, and the PR does not say so. Rows are on `scalar/review-search-found` (f31dfc245, from the frozen head).

## Findings

**1. MINOR, sure, DEMONSTRATED. The parameter the trim side stores is now wide or unbounded at `Dual<Interval>` on a shallow crossing, where it was finite.**
- Path: `Span::beside` (`curve_pair/span.rs`), then `stored_beside` (`curve_face/store.rs:310`), which is what `face_reading::on_the_trim` (`face_reading.rs:602`) does for an unread member.
- Cause: the pair's `u` used to arrive with tangent 0. It now carries the crossing's tangent, whose divisor holds `w·b''` and so straddles zero once sine² falls to about gap × curvature. `stored_beside` reads the member at that moving `u`.
- Pose: a line crossing a unit circle, the circle sliding at rate 1, its centre known to ±half across. Stored tangent:

| half | sine | base | head |
|---|---|---|---|
| 0 | 1e-6 | 5.8e-36 | [5.8e-36, 4.4e-4] |
| 0 | 1e-7 | 5.9e-18 (box 1e-11) | [5.1e-18, 4.6e-2] |
| 1e-11 | 1e-5 | 5.9e-54 | [-0.136, 0.136] |
| 1e-11 | 3e-6 | 1.5e-44 | [-inf, inf] |
| 1e-10 | 1e-5 | 5.9e-54 | [-inf, inf] |

  (The base figure in the second line is from the 1e-11 box; I did not print base's zero-box line at 1e-7.)
- `store.rs`'s doc says "How the member's own parameter moves does not enter". That is false for a tangent that is not real: handed NaN at a right-angle crossing, the door stores NaN, where 0 and 7 both store the right 1.0.
- In fairness, the base's tight answer rested on a false zero, so its width is no proof that it was a better enclosure. The fix may be to hold `u` still at the door, or to state the change.
- I called the two functions directly. I did not find a Boolean that reaches it.
- Reproduce: `a_shallow_searched_crossing_at_the_storing_door` and `a_searched_pairs_tangent_at_the_storing_door`, with `--nocapture`.

**2. MINOR, sure, DEMONSTRATED. Two of `closest_pair`'s four cases are unpinned.** With the second side held read as free, and with both sides held read as the first side alone, all 19 rows of `curve_pair::tangent` and the witness row stay green. The PR's row holds only the first side. My row `a_closest_pairs_tangents_are_the_differences_of_its_values` goes red on both (1,378 and 700 wrong tangents in its long form) and can be adopted as it is (84 pairs).

**3. MINOR, sure, DEMONSTRATED. The witness row does not show that a stored site moves, and its component is not one the code could have.** (`pair_section.rs`, `a_witness_at_its_runs_end_moves_as_the_sites_foot`)
- It asserts on the private `witness`. In the row's own pose the public door `reads` answers 0.5001 at rate -1 with the fix in and with it out, because `polished` finds the foot again. I read `reads` at five further sites on a covered component: also identical both ways.
- Its one run (0, 1/2) does not cover the span (0, 1), though `run_window`'s doc rests on "the runs cover the component". With a second run added, the witness is interior and the clamp is gone.
- `moving_as_foot` can matter only where `polished` keeps the witness: no foot found, or one moved past the window. No row reaches that.

**4. MINOR, sure, DEMONSTRATED. `StoresFoot::found` is an unlisted way to claim a zero tangent.** `T::found([x.without_tangent()], |x| x)` compiles in code generic over `T`. I planted still-steps at several callers, and `from-computed-sites.sh` still said OK. `carried` took a `T`, so a value-channel number first had to pass a listed door. `found` is public, and `value_view.rs`'s guard on ways back reads three files, not this one. The doc admits that nothing can tell; what is missing is a roster or gate row for its callers. It matters because the parent row's end state is that `from_computed` leaves the dual by type.

**5. NOTE, sure, DEMONSTRATED. `closest_pair` can put a definite tangent on a pair that solves nothing.** Its doc says "the tangents of what it solves", but the search takes four steps and need not converge. Of 2,800 drawn pairs, 2 end on an orbit of the clamped search, with residuals near 2e-4 and 8e-4, and get finite tangents unrelated to the values' slopes. The values are as on the base. The doc should say so, as the module doc does for a meeting.

**6. NOTE, sure, DEMONSTRATED. Degenerate runs are read wrongly by `end_of`.** For a run whose two ends are one value (rates 2 and 5), held at the upper, it returns the lower end's rate, 2. Where two ends' brackets overlap, neither matches and the pair is read as free. I found no caller that builds such a run.

**7. NOTE, sure, BY-INSPECTION. A clamped witness is not a root of the foot's equation.** `moving_as_foot` reads its step at a place off the foot by up to the pad, which `found`'s contract excludes. The error is of the order of pad × curvature, and zero on the row's straight line.

**8. NOTE, sure, BY-INSPECTION. No reader needs the tangents `closest_pair` makes.** The walk's and the pose's pairs have theirs replaced in `meeting`. `at_an_angle` strips `polished`'s and recomputes the same crossing step. `beside`'s goes to `stored_beside`, where it can only do harm (finding 1). This is the caller claim 4 asks about.

**9. NOTE, sure, DEMONSTRATED. The row that `polish.rs` names as holding the pair's symbols is red on the base too.** `two_copies_on_one_axis_glue_their_walls_on_one_axis` fails on both trees with the same left side: all eight `Meet VertexFusion` rows read `Budget`. It is tracked in `work/green/main-red-two-coaxial-coincidence-door-rows-read-four-vertex-fusions-as-asserted.md`. It is not this PR's, but it cannot guard this PR.

## Claims

1. **Held for what I ran.** `meet` and `beside` over the same drawn pairs give equal digests on both trees: `f64` (1,600 pairs), `Interval` (800), `Sym<f64>` (120, node ids included), `Sym<Interval>` (96), and the values of `Dual<f64>` (800) and `Dual<Interval>` (400). By reading, the pose's enum called the same `ders1`/`jet_at` on the same carriers. `coincidence_door`: 57 of 58 pass, the one red being finding 9.
2. **Held**, with findings 2, 5 and 6. Against central differences at two steps, on lines, circles, ellipses and rational cubics, about 700 pairs a case, worst relative error: free 6.9e-6, first held 4.6e-8, second held 9.4e-10, both 1.9e-12; the same at both duals. A still end on a free root reads the end's rate, 0. Wide ends read as held. Parallel carriers give NaN.
3. **Verdicts held; a stored tangent moves** (finding 1). A dual decides on its value alone.
4. **Partly.** The steps match their equations except at finding 7's witness. One strip-and-remake is left (finding 8).
5. **I read the page the same way**: the search returns `T::Value`, and the `T` comes from a trait with a body on each side. The trait's name and doc no longer fit (style 2).
6. **Not a component the code could have** (finding 3). With no runs, the recorded foot is kept as it is. An unclamped foot gets the tangent it already had. Where the divisor is zero the tangent is not real.
7. **No cost seen.** The view borrows at `f64`; at a dual a spline's projection is held with the curve. Spline pair, head / base: `beside` at `f64` 0.64 / 0.62 ms; `meet` at `Dual<f64>` 1.69 / 1.71 ms; `meet` at `Dual<Interval>` 19.6 / 19.1 ms.
8. **Half held.** The gate passes. `recentred` is closed to a dual by `Value = T`. `run_window` is `T: Real`, so a dual reaches it by type and its ends enter with zero tangents. `row_cut`, `witness_place`, `window_half` and `at_sample` carry the tighter bound; `at_a_point` and `stood` do not.
9. **Partly.** Each new row goes red with its fix out. Still-steps at the contact, crossing, unread, point and end-foot callers, and the witness read where it stands, each turn a row red. Putting the old `carried` lines back cannot turn a row red, since the step is the same; only the type holds that. Two mutants stay green (finding 2).

## Style

Questions exercised: Q1 to Q8.

1. **(matters most) sure, Q1.** `moving_as_foot` (`pair_section.rs`) writes out `foot_step` (`curve_pair/tangent.rs`) again, in the PR that factored `foot_step` out. `store_foot`'s dual body in `one_foot.rs` is a third form of that equation.
2. **(matters most) likely, Q5.** `StoresFoot` is "the scalars a foot is stored at", and its module doc is about one foot. It now also serves pairs, contacts and points.
3. **likely, Q7.** `[s, t].map(Real::without_tangent)` is repeated at most `found` callers. The strip is by hand at each.
4. **sure, Q2.** Reflow: `tangent.rs` line 5 is 114 columns, and `found`'s doc breaks at "A search / so hands its root out".
5. **unsure, Q4.** `polish.rs` still says a step is "taken at `T`", where `T` is now always the value scalar.

## Executed

- Head: `geom-brep` `curve_pair` and `pair_section`, 788 of 788. `topo` `stored_meeting_rows`, `face_reading`, `carrier_cross`, 61 of 61. `editor-core` `coincidence_door`, 57 of 58. `from-computed-sites.sh` and `work.py lint` pass.
- Base: the digests, the timings, the shallow probe, and the one red `coincidence_door` row.
- 13 mutants behind an environment switch, run on `curve_pair::tangent` and the witness row only. They are not on the branch.
- On the branch, `digest_rows.rs` prints and asserts nothing: it is evidence, not a row to adopt.

## Not done

- No Boolean built to reach finding 1, and no check that the `topo` rows I ran reach `Span::beside` at a dual.
- The rest of `topo`, `sweep`, `geom`'s own suite, clippy, the doc gate, the demos, other ε.
- Mutants were not run against `topo`'s rows.
- Verdict logs were not compared between the trees, only answers and refusals.

## Deviations

- Disclosed: `found` replaces `carried`. Better than the brief, but it owes finding 4.
- Not disclosed: the change in finding 1. The body says a polished pair's tangents change, not that a stored one can lose its bound.
