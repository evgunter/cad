STRUT REVIEW

PR 9703 `embed/strut-departure` at `e510a51dd3`. Probe branch: `embed/strut-review-1e65e5` (`09f5a1153e`, not for merge).

## Verdict: APPROVE-WITH-FIXES

The measure is sound and the rows pin it. One thing must change before merge and it is text only: the P2 item the diff files describes a refusal that does not exist at this head (M1). No code change is asked for, so I did not go lower on the ladder; if a false tracker item counts as blocking on its own, read this as NOT-MERGEABLE-AS-IS until M1 is fixed.

## MAJOR

**M1. The filed P2 item reports a refusal that is not there at the head it ships on.** DEMONSTRATED. Class: doc or claim only. (Claim 6: falsified.)
- `work/embed/review-curveds-union-refuses-departure-…-unmoved-by-the-vertex-gaps-length.md` quotes `lb=0.04: A ∪ B: Refused(Uncertified { 1v1, 6v1, Edge(1v1), Departure })` and `B ∪ A: Embedded`. Its own text says it was read at `04994aa23f` plus the change, before the merges.
- At `e510a51dd3` I printed all four verdicts with a non-asserting probe (`review_probe_review_curved_union_verdicts`): `lb=0.04` and `lb=0.4`, `A ∪ B` and `B ∪ A`, are all `Embedded`. They are also all `Embedded` with `on_vertex` switched back to the sum, and with the root of the levered squares.
- So "not moved by the gap's length" holds, but there is no departure refusal to file. The item also contradicts the GREEN item it cites, which has said since 12-14 that `A ∪ B` reads `Embedded`.
- The same stale sentence is in the P1 item's new closing section ("`review_curved`'s `A ∪ B` does not move. It is filed as …") and in the PR body ("Filed, P2").
- The pin `review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor` is red at this head (I ran it: panics at `A ∪ B … now reads Embedded`). That red predates the unit (GREEN's `main-red-review-curveds-…`, open, P2), and the PR's "its pin is unchanged" is true only in the sense that a red row was left red. `departure_floor.rs`'s new module doc also still says `review_curved`'s solids "then refuse at the departure arm".

## MINOR

**m1. Nothing pins that the upper end of the gap is read.** DEMONSTRATED (surviving mutant). Class: test gap. Mutant `mid` (the decision handed `mid(gap)` in place of the enclosure): `injective::` 758/758 green, and the strut row green at all 6 poses. The cone rows do not catch it because their gaps are orders past the band. In kind this gap predates the diff.

**m2. `present_walls`' widening of the cell to the vertex is pinned by no topo row.** DEMONSTRATED (surviving mutant `unwidened`: jet of `cell` alone, 758/758 green). Class: test gap, pre-existing; the diff re-touches the line.

**m3. "Exact on a constant-speed chart (a plane's, a cylinder's)" is not true of a cylinder over a rectangle.** DEMONSTRATED by the strut's own trace. Class: doc or claim. `on_vertex`'s doc, the PR body ("sharp on constant-speed charts") and the P1 item ("sharp on every chart"). The partials are a box over the cell, and the box of `(−sin u, cos u)` is not a unit vector: the strut's wall cells read `|Φ_u|` bounds of 1.147, 1.188 and 1.396 on the unit cylinder. 38 of the strut run's 272 traced readings were refused by that over-read alone (true length ≤ 0.9624ε, decided gap 1.007ε–1.020ε). It costs depth, never a wrong answer. The old doc said the same of the old measure.

**m4. `docs/predicate-dimension-audit.md:832` still gives the site's quantity as `√((Δu·sup|S_u|)² + (Δv·sup|S_v|)²)`**, "exact on a plane's or a cylinder's". That is the cross-term-dropped formula the new skewed row exists to turn red. It was already stale under the sum. Class: doc.

**m5. The PR body and the brief say the module doc's concessions paragraph was edited. It was not.** The first hunk is in `chart_regular`'s doc (`injective.rs` ≈10872), not in the module's "# The ε concessions" section (lines 80–222). That section's vertex bullet names no measure and is still true as written. Class: claim only.

## NOTE

- N1. The 0.9ε pose at tilt −0.4 has a true gap of 0.9624ε, 3.8% inside the band, and passes only once the cell is narrow enough in `u` for m3's over-read to fall under that. It does (depth as the author reports); the margin is thin by construction of the pose.
- N2. The concession that the other edge's end may lie past `R` by the gap is word for word the old doc's. It is not new and not bounded by any reading; on an analytic chart it is second order in the gap. On a spline net with a crease at `R`'s side it is unbounded in principle, under either measure. By inspection only.
- N3. On a skewed chart the new measure no longer bounds each axis's levered gap by the band (a gap `(d, −d)` at θ = 0.2 passes at `d` up to 5ε). I checked the argument: every face point the concession drops lies on a chart segment parallel to the gap from a point of the other edge, so it is within the decided measure of that edge wherever it is in `R`. The module doc's bullet stays true. By inspection.
- N4. `chord_on` (≈15552) decides the same site on the 3-D distance of two vertex points. With this change `on_vertex` agrees with it in kind.
- N5. My `diag` spelling (`|Φ_u|²d_u² + |Φ_v|²d_v²` on enclosures) reds 9 rows where the author's "G read diagonal only" reds 1. The other 8 are plane, lens and posed rows; I did not trace why.

## The claims

1. **Bounds from above, on every chart: held.**
   - The integral of `J·d` along the segment lies, component by component, in the box `Φ_u·d_u + Φ_v·d_v` evaluated on the enclosures; `Vec3::norm` encloses the norm of every point of the box; `Interval::sign_within` gives `Zero` only if `hi ≤ band.zero()`. So the upper end is what is decided.
   - Probe `review_probe_the_measure_bounds_the_image_distance`: 4,000 random pairs in random rectangles (widths from 1 down to 1e-9 of the domain) on each of cylinder, cone, sphere, torus, plane, and the skewed net at θ = 0.2 and 2.9. `‖Φ(a) − Φ(b)‖.lo ≤ bound.hi` every time; tightest ratio 0.9999999999999998. Affine frames I read (`jet_on` composes the partials with the frame) and did not probe.
   - Segment in the rectangle: `present_walls` widens the cell to the vertex; `graph_read` widens its cell to the vertex before `leaving_edge`, `leaves_curve` and `curve_onward`; `leaves_line` and `lens_leaves` hand `reach.jet()`. The past-`R` concession: N2.
   - Never larger than the old measure: by Minkowski, up to rounding. In the strut's trace no reading is `old = one, new = two`.
   - No pair taken as one past the threshold was found.
2. **No stale reader: held.** All six call sites take a jet. The remaining `speeds` uses lever a height along one axis (`bends_onto_face` in `leaving_edge`, `leaves_curve`, `leaves_line`), where a per-axis bound is the right thing.
3. **The strut is right: held.**
   - Independent closed form: the distance from the seam vertex to the plane-cylinder section is `offset / √(1 − (sin 2 · sin t)²)` = 0.9624ε, 0.7834ε, 0.8548ε at the three tilts. The trace of the row gives chart gaps of length 9.624e-10, 7.834e-10, 8.548e-10. They agree to four digits.
   - Every reading taken as one in the run has true length ≤ 0.9624ε against a threshold of 1e-9.
   - Away from the vertex the three surfaces meet transversally (wall to top 45°–69°, cap to top 23°–52°), so the true union is embedded and the model differs from it only within 0.96ε of the vertex.
   - I ran the strut row: 6 poses `Embedded`, 4.5 s here.
4. **The rows pin the measure: held, with m1.**
   - Skewed row: red under the sum (its `(d, −d)` half) and under the root of the squares (its `(d, d)` half). Its premises compare against the true image distance, not a formula.
   - Cylinder row: red under the sum only. Beyond the skewed row it pins the analytic arm of `rect_jet`. Rounding row: red only under the untight square.
   - `departure_floor.rs`: `each_solid_refuses_departure` keeps every assertion; the build, non-empty and no-record checks moved into `verdicts`, which both helpers call. The strut's refusal pin is gone by design. No other refusal row is unpinned by this diff (the red one is M1's).
   - `span_rows.rs`: a doc comment follows the rename; forced. `focal_rows`: both rows hand jets and still assert what they are named for.
5. **The pins cannot pass empty: held for the measure, not for m1 and m2.** `injective::` rows, gate profile, 758 = 757 + my probe:

| mutant | red |
|---|---|
| none | 0 |
| `sum` (the old measure) | the cylinder row, the skewed row; strut row red at pose 0 (`Uncertified { 2v1, 5v3, Edge(7v1), Departure }`) |
| `rootsq` (speeds levered, cross term dropped) | the skewed row |
| `diag` (N5) | the skewed row and 8 others |
| `noguard` (squares by `x·x`) | 137, the rounding row among them |
| `mid` | **0**; strut row green |
| `unwidened` (`present_walls`) | **0** |
| `oneslant` (cone partials at the near slant) | `a_cones_corner_gap_is_metred_at_the_rectangles_far_slant`, `a_cones_line_corner_at_a_gap_is_two_points_in_a_tall_rectangle`, `rates_on_rows::the_centred_rate_holds_the_rate_on_every_term`, my probe |

   The author's three mutants reproduce as the PR body states them (137 = the rounding row + 136).
6. **Cost and filings: cost held, filing falsified (M1).**
   - The five new or edited rows: 0.006–0.010 s each under nextest.
   - Two older rows in the same file sit at the bar when run alone: `mirrored_and_recharted_wedges_never_certify_a_meeting` 0.24 s, `a_presented_strip_middle_holds_the_faces_part_at_random` 0.21–0.22 s (0.36 and 0.27 under a parallel run). Neither is touched by the diff.
   - The strut row is in the slow-set filter under its new name, with `3.8 s` in the comment.
   - The PR's cited probe runs 50694581141 and 50695949309 both resolve to `success` on `e510a51dd3`. The PR gate's own jobs were still in progress when I looked.

## Style

Exercised: Q1 (prose sweep and a grep for other deciders of the site), Q2, Q3, Q4 (grep for citers of the old measure and old row names), Q5, Q6, Q7. Q8 not done: I read about 2,000 of `injective.rs`'s 73,201 lines (every hunk in full with its enclosing function, the module's concessions section, `rect_jet`, `Presented::jet_on`, `chord_on`), not the file end to end.

- `injective.rs` 12703 (`on_vertex`), 15552 (`chord_on`'s `one`), 38268 (`within_band` in the rows): three spellings of "decide `Zero` at `SELF_INTERSECTION_CORNER_VERTEX`". The row helper is new in this diff and the premises of two new rows run through it, so a change to the real decision's door would leave the premises testing a copy. This is the class the unit otherwise respects (one measure, one home holds for the measure itself). `sure`.
- `injective.rs` 12665–12700: the doc says the bound holds "at every point" and never says which end of the enclosure is decided; that is left to `sign_within`, three crates away. With m1 it means neither prose nor a row states the property the argument ends on. `likely`.
- `injective.rs` 12678 and the P1 item: "exact", "sharp" (m3). The P1 item's "sharp on every chart" is stronger than the PR body's own wording. `sure`.
- `injective.rs` 12703 and 14775: the jet travels as a bare `(Vec3<Interval>, Vec3<Interval>, Vec3<Interval>)`, and `on_vertex` discards its third member. In `leaves_curve` the triple is named `rect` because `jet` already names a curve's `Jet` there, and in `leaving_edge` it is `jet`. Two things share one word in one function family. `likely`.
- `injective.rs` 12724: `Margin::of` takes a norm of partials times a chart gap. That door's contract (`predicate.rs` ≈1217) excludes a value "whose metres-ness needs a lever". The old code levered before the same door, so this is not new. `unsure`.
- `on_vertex`'s doc, last paragraph: "The callers hand `R`'s jet" is loose for `present_walls`, which hands the cell widened to the vertex, a part of its `R`. `likely`.
- `docs/predicate-dimension-audit.md:832` (m4): a site's audit row is not swept when the site's quantity changes. It had already drifted once (root, then sum, with the row left at root). I would look at the other `self_intersection_corner_*` rows for the same drift. `likely` as a class.
- `a_split_through_a_wrap_edges_vertex.rs` 778–795 and the cylinder row's doc cite each other by name across crates, and the strut row's doc carries `0.78ε`–`0.96ε` and `1.02ε`–`1.12ε` as prose. The numbers are right today (claim 3). Nothing recomputes them. `sure` that they are unguarded, `unsure` that it matters.
- PR body: "at the default ε and at 1e-6 and 1e-12". The row runs at `Tol::witness()`. I did not find or run the ε sweep, and GREEN's item records the strut's old row reading `Budget` at 1e-6 on 12-15. `unsure`.
- The P1 item stays `dispatched` with a new closing section that points at the P2 item (M1). After this PR nothing it names still refuses, by my readings. `likely`.
- Does the fix mint the defect it closes? The defect was a measure wrong for one chart kind, patched per kind (the sum came in on 12-09 for the skewed net). The fix has no per-kind branch. I found no fresh instance. `likely`.

## Spec deviations

- Reported by the author: none.
- Not reported: M1 (the item is stale at head), m5 (the paragraph named as edited is another one), m4 (the audit row), and "not run: geom-brep's tests", which is disclosed and fair for a comment-only change.

## Rubric

- Idiom and structure: 4. One home for the measure, no per-kind branch, callers pass what they already held; a bare triple with a discarded member.
- Test quality: 4. Premises are asserted against the true image distance and three of five mutants die on named rows; the upper-end read and the widening have no row.
- Doc and comment honesty: 2. The argument at the site is checkable and right, but "exact on a cylinder" is false as written, the audit row is stale, and the filed item states a refusal that is not there.

## Executed, as against read

Executed, at `e510a51dd3` plus inert env switches (`STRUT_MUTANT`, `STRUT_TRACE`; default path is the head's code), gate env (dev and test at opt 1, LTO off, the opt-0 wrapper, 8 MiB stacks), one target dir:
- `injective::` whole, unmutated and under each of the 7 mutants (test binary run directly); the same module under `cargo nextest run --profile ci -p topo --lib injective::` for times (749 fast-set rows);
- the bound probe;
- the strut row plain, traced, under `sum` and under `mid`;
- `review_curved_unions_refuse_departure_…` once (red, as GREEN's item says), and my verdict probe under none, `sum`, `rootsq`;
- `work.py lint` (ok); the two cited run ids resolved.

Read only: the PR body (no comments on the PR), both work items, GREEN's item, the diff, the callers, `Margin::of`, `sign_within`, `Vec3::norm`. Not run: clippy, rustdoc, fmt, `run-gates.sh`, the ring row, the fast sets whole, any ε other than the default.

One slip to disclose: I stashed and restored my probe edits once while a build was running, to try a gate script on the pristine tree (the script needed a listing on stdin and told me nothing). The binaries I ran all carry the switches, checked by their behaviour.

Wall-clock: about 30 minutes by my timer, of which 19 were the two builds (10m52s topo, 8m11s sweep).
