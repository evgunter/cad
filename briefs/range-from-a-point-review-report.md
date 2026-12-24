RANGE FROM A POINT REVIEW

**Verdict: APPROVE-WITH-FIXES.** The bound holds and I found no caller's algebra wrong. One topo row goes red, and the branch's newer commits do not mend it.

## MAJOR

**M1. A topo row is red on the head and green on the base.** DEMONSTRATED, on clean checkouts. Class: test gap (a pinned refusal), with a visible change of reason.
- Row: `narrow_faces_rows::a_face_narrower_than_the_band_is_refused_by_tier_3_or_a_distance`, crates/topo/src/narrow_faces_rows.rs:296. f64, `Pose::Turned`, a dip 3ε over its base. It pins `BracketBudget`; the head answers `BandGap`, separation (2.99999997e-9, 1.7677688e-3).
- Cause: `window_of`'s `offset`, crates/topo/src/clearance.rs:6301. Putting that one reading back to the old form turns the row green; putting `off_flat` back does not.
- Both answers refuse, so nothing is wrongly admitted. The choice hangs on last digits, and the base is itself uneven:

| ε | base | head |
|---|---|---|
| 1e-6 | green | red |
| 1e-7 | red | red |
| 1e-8 | green | red |
| 1e-9 (default) | green | red |
| 1e-10 | red | red |
| 1e-12 | green | red |

- The branch has since moved to 45b13a7046. Its diff re-pins `revolved_notch_bodies` and a step-import fixture for this same cause, and its row says "Two rows moved". This is a third, and that diff does not touch it. I read that diff and did not run it.
- The row is named in the `default-filter` of .config/nextest.toml, so the fast set probably skips it (inferred). The hosted run on 3b4de863304 skipped every test job. Unmended, it would probably show first as a red on main.
- The row's doc, "turned ... `BracketBudget`, at every ε the rows run at", is false on this head.

## MINOR

**m1. Claim 6 falsified: three hand-written subtractions are left, none named in the PR body.** BY-INSPECTION. Class: code.
- crates/topo/src/solid_contain.rs:1349 and :1372, `FaceReach::past`: `dir . (q.x, q.y, q.z)` set against `separating::support_along`, read from the world's origin. At :1372 `dir` is `q - anchor`, so this is how far a region runs from `q`, with a direction made from points. It is the nearest of the three to the case the PR mends.
- crates/topo/src/shell.rs:5248, `cover_box_in`: `box_in` in the frame's rows, less the frame origin's dot.
- crates/geom-brep/src/locus.rs:665 and :693, `Section::at`, set against the extents from crates/topo/src/boolean/mod.rs:9605.
- All three go through `box_in` or `support_along`, which a search for `range_along` cannot match. So the body's "a caller cannot make the mistake by leaving something out" is too strong: `box_in`, `support` and `support_along` still allow it. I measured no wrong verdict from any of them.

**m2. `Pieced`'s `Met` arm is not pinned from a point.** DEMONSTRATED. Class: test gap.
Reading that arm from the origin leaves geom's `cover::` and `curves::` rows green (309 passed). The new row takes `&boxes[..2]`, the two ellipses, and leaves the spline out. `Met` serves splines and spirics. My probe `pieced_holds` goes red on it.

**m3. `support_from`'s doc claims more than the code does.** DEMONSTRATED. Class: doc.
crates/geom/src/cover.rs, on `support_from`: rounding is "`dir`'s width times the region's own size and distance from `p`, wherever the two stand". That fails for any kind whose stored point stands off its region. A unit slab 1 high whose origin is 1e4 down its axis, `dir` 1e-6 wide, reads each end 2e-2 loose, against 2.5e-6 with the origin at the window. A frustum with its apex 1e4 down does the same. The PR body and the row name only the arc.

**m4. Stale text.** Class: doc.
- crates/topo/src/cover.rs:862, `boundary_support_below`: "a lower bound on `x·e`". It now takes `from` and bounds `(x − from)·e`.
- work/charttail/chart-region-reads-two-planes-over-two-faces-beside-the-face-pair-doors-reader.md:32 cites `cover_range_from`, which this PR deletes.

## The claims

1. **Still a bound: held.** 16 cover shapes; frames orthonormal, skewed and scaled; radii of both signs; at the origin, 1e3 and 1e6 out; `p` in the region, beside it, 1e4 off and as an enclosure; `dir` unit, 37, 1e-9, 1e-300, zero, and 1e-6 and 0.9 wide. No sample fell outside. For the wide directions I sampled the middle member only. `Pieced`: 151,200 samples over all three arms, none outside.
2. **Never looser than the old by more than rounding: held.** At worst about 2 ulps of the sizes involved, with `p` 1e4 from the region included. Taking `p` off first can only narrow an interval product, so a far `p` costs nothing but that rounding.
3. **Every caller's algebra: held.** I rewrote each changed caller by hand from its old form, the seven you named included. `plane_gap` was also run old against new over 12,000 draws: at most 4e-15 apart.
4. **Two regions compared are read from one point: held**, by reading.
5. **`Chord::curved`: held on the pieces, and held loosely on gaps.**
   - 2,282 pieces (splines of 1 to 400 spans, ellipse, circle), no sampled point left its bulge. No spiric in this probe.
   - Gaps: no difference at 1e-5. At 1.1e-8 and 1e4 out, the worst shortfall at equal cuts is 9e-11 m, and some pairs take one cut more. The PR's own row takes the same cuts as before in all 22 cases.
   - The two bounds taken out still help there: with them kept beside the new range, the low end is up to 2% of the gap higher.
   - Conic pieces lose nothing on a forward span. On a reversed span they are run on much further. I found no shipped caller that reverses one, but did not trace them all.
6. **Falsified**: m1.
7. **No verdict gets worse: falsified in kind** (M1). Nothing I ran went from refused to admitted, or the other way.
8. **The rows can go red: held for every kind.** Points, arc, slab, frustum, patch, tube and held arc each go red read from the origin, and with `p` left out; six of the seven were also turned in sign, all red. Meet, hull, convex, wall and cone go red too. The exception is m2.
   - Callers, by mutant. Caught: `gap` (step-import's integration rows), `support_slab`, `supports_scope`, `witness_span`, `window_of`, `reach_gaps`.
   - Not caught by the rows I ran: `ray_passes_beside` read from the origin; `edge_clears` read from the origin; `RimPieces::crossings` read from the origin; `FaceRun::of_support` read from the origin (`shared_run` rows only). Other suites may hold these.
   - The near-run row is red with the range read from the origin and with a piece run back by its own length, as its doc says.
9. **Docs, row, body**: M1, m1, m3, m4. The cut counts 22, 31, 16 and 26 are right.
10. **Would I have built it so? Yes.** Taking the point is the right mend. `support_from` earns its place (`Pieced`, `face_support_along`). `Cover::support` says it is a coordinate. `span_by`, `Hull::support` and `supports_scope` pass `Point3::origin()` with no word of why.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The two that matter most are marked *.

- * **Q1, sure.** m1 is a class: "a coordinate from the origin, less a point's own" has at least three more spellings. The closed row's "some twenty readers" counts one of them. I would look next at the other readers of `box_in` with `BoxAxes::Rows` or `aimed`, and of `support_along`.
- * **Q4, sure.** M1 is a premise that moved. A last-digit change in a window's end moves which refusal a caller is told, and that is pinned in at least two files.
- **Q7, likely.** `support_range`, `rows_box` and `Core::through` now take a closure of `(point, dir)`. `rows_box` always passes the origin. A closure of `dir` alone, with the point captured, would have left `support_range` and `rows_box` as they were.
- **Q7, likely.** The point is passed four ways: `(p, dir)`, a `(from, e)` tuple in `face_support_along`, `from, e` apart in `boundary_support_below`, and an `(at, aim)` tuple in `face_reach_toward`.
- **Q2, unsure.** `near_run`'s "Red where" paragraph is longer than the code it guards, and it tells the history of a form that is gone.
- **Q3, likely.** The new row's tightness check compares each kind with itself at the origin, with the datum moved whole. It cannot see m3, where the stored point stands off the region.
- **Q5, unsure.** `Cover::range_along`'s "Exact on a segment and a conic arc" sits beside a paragraph on rounding. Exact in real arithmetic is meant.
- **Q6, sure.** "What it does not reach" links a row for the arc. The slab, wall, frustum and patch case has no row.
- **Q8, sure.** Unwrapped doc lines: cover.rs (`Tube::support`), near_run.rs:149 and in the `Red where` paragraph, on_built.rs (`segment_reach`), topo/src/cover.rs (`face_support_along`).

## Spec deviations

- The PR's, not reported: m1's three readers, and m3's kinds.
- Mine: I went past "probes and mutants only" to answer claim 7. I ran topo's whole lib binary, slow rows included, and a fast set over four crates. I cut both off, so neither is a pass.

## Rubric

- Idiom and structure: 4. One door takes the point and the old one is gone; the point is passed four ways.
- Test quality: 4. The new row catches every kind and both mistakes; it misses `Met` and a stored point off the region.
- Doc and comment honesty: 3. m3, m4 and the body's "cannot make the mistake" claim more than holds.

## Executed, against only read

- **Executed:** the geom brute-force, pieced and stored-origin probes; 29 geom mutants; the near-run probes, five readings each; the PR's parting row under four readings; `plane_gap` old against new; 14 caller mutants over chosen topo and step-import rows; M1 on clean base and head, at six ε, and with `window_of` and `off_flat` each put back.
- **Cut off:** topo's lib binary on my probe tree, stopped at 900 s with no summary, four rows red by then. The fast set over geom, geom-brep, step-import and topo reached 2,783 of 8,638 rows, all passing.
- **Those four reds:** M1. Two that are red on the base too: `every_withdrawn_tolerance_stays_withdrawn` and `the_public_surface_door_is_read_only_outside_the_crate`. And `the_general_pose_cone_rows_agree_with_the_traced_section`, a fuzz row GERM already holds rows on; its seed was lost, and it passed alone and on base and head at two fixed seeds.
- Also seen red once, at a lost seed: `a_segment_clears_a_far_centred_conic_only_where_it_is_clear`, which GREEN holds as main's.
- **Only read:** claim 4, m1, the sweep callers, `require_cone_cap`, `lies_in_plane`, and the commits after 3b4de863304.
- **Not run:** sweep, demos, hosted CI.
- **Wall-clock:** about 85 minutes.
