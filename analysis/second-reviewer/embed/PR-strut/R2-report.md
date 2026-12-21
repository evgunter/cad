STRUT REVIEW
PR 9703 `embed/strut-departure` at `e510a51dd3`. Probe branch `embed/strut-review-7c233b` (one commit, `8646a2f81a`; not for merge).

## Verdict: APPROVE-WITH-FIXES

The measure is sound where the segment lies in the rectangle, the strut's `Embedded` is right, and the author's mutant table reproduces. One MAJOR, a test gap: nothing committed goes red when the bound is read at a middle of its enclosure instead of its upper end.

## Claims

1. **The measure bounds the image distance from above — HELD** (in `R`).
   - Argument checked against the code: `fu*du + fv*dv` is an interval box holding `J(p)·d` for every `p` in `R`; the integral is a mean of points of that convex box; `Vec3::norm` is `powi(2)` sums then `sqrt`; `Sign::Zero` needs `hi <= band.zero()` (`geom-core/src/interval.rs:1504`). So the upper end is what is decided.
   - Probe row `strut_review_probe::the_gap_bounds_the_image_distance_on_every_chart`: 4000 random rectangles and point pairs per chart on plane, cylinder, cone (v down to 1e-9), sphere, torus, the skewed net and a rational biquadratic net with varying partials. 28,000 samples, 0 with image past the gap.
   - Affine frame: by inspection only (`Presented::jet_on` turns the partials into the frame's axes, and `leaves_line` / `lens_leaves` hand points in the frame's coordinates). Not exercised.
   - Segment in `R`: `graph_read` checks the vertex within `R` and widens to the other edge's end where the curve stops; `present_walls` widens to the read edge's point only. The other end outside `R` is the conceded case. It is stated, not bounded, and not new (the sentence and the reading are the old measure's too).
   - No pair read as one with its true image past ε was found inside `R`.
2. **Nothing reads the old measure where the new one is meant — HELD.** Remaining speed uses are single-axis levers: `leaving_edge` and `leaves_curve` (order-two depth, `speed[0].max(speed[1])`), `leaves_line` (`speed[held]`). All six callers pass a jet.
3. **The strut is right — HELD.** I ran the strut row (gate env, opt 1), with a trace that evaluates the surface at both chart points (no jet).
   - True image gap at the seam vertex: 0.962ε (tilt −0.4), 0.783ε (−π/4), 0.855ε (−0.9). The row's "0.78ε to 0.96ε" is right. All under ε.
   - 6/6 `Embedded` at default ε, and at `CAD_TOLERANCE_EPS` 1e-6 and 1e-12. 2.8 s alone.
4. **The rows pin the measure — HELD in part.**
   - Skewed-net row: both halves pinned. Root of squares reds it (the `(d, d)` half), the sum reds it (the `(d, −d)` half).
   - Cylinder row: red only under the sum. It pins the analytic arm of `rect_jet` and the strut's case at unit level. Rounding row: red only under plain-product squares.
   - Neither pins the upper end (MAJOR 1).
   - `departure_floor.rs`: `each_solid_refuses_departure` keeps every assertion. Its one remaining caller is `review_curved`'s row, which the new work item says fails on this branch (`B ∪ A` is `Embedded`; GREEN's main-red item). So the refusal shape has no green sweep pin. I did not run that row.
   - `span_rows.rs`: doc only, forced by the rename. `focal_rows`: forced by the signature, and both still go red under the near-slant mutant.
5. **The pins cannot pass empty — FALSIFIED for two mutants.** Table below.
6. **Cost and filings — HELD.**
   - Edited topo rows at the gate profile: 0.005 to 0.007 s each (5 rows).
   - Strut row is in the slow set, recorded at 3.8 s.
   - Eight other `injective::` rows are over 0.25 s (29.3, 9.1, 6.2, 3.6, 3.3, 1.8, 0.79, 0.41 s under parallel load). The diff does not touch them and all are already named in `.config/nextest.toml`.
   - The filing says what was measured and no more; "not traced" is stated. It is a completeness gap, so P2 reads right. The PR body's "its pin is unchanged" omits that the pin is red.

## Mutants (env switch `STRUT_MUTANT` on the probe branch; `injective::` 757 rows + strut row, gate env)

| # | mutant | committed rows red |
|---|---|---|
| 1 | per-axis levered, summed (old) | cylinder row; skewed-net row; strut row (pose 0 `Uncertified{2v1,5v3,Edge 7v1,Departure}`) |
| 2 | root of levered squares | skewed-net row. Strut row green |
| 3 | partials at their enclosures' middles | **none** (strut row green) |
| 7 | the norm's middle | **none** (strut row green) |
| 8 | the norm's lower end | `focal_rows::a_cones_corner_gap_is_metred_at_the_rectangles_far_slant`, `…a_cones_line_corner_at_a_gap_is_two_points_in_a_tall_rectangle` |
| 4 | `present_walls` hands the cell's jet unwidened | **none** (strut row green) |
| 5 | cone partials at the near slant only | the two cone rows above; `rates_on_rows::the_centred_rate_holds_the_rate_on_every_term` |
| 6 | squares by plain product (author's) | 137 rows, the rounding row among them (author: 1 + 136) |

Baseline, switch off: 757/757 plus my 3. The author's three mutants reproduce exactly. My probe row goes red under 2, 3, 5, 7 and 8.

## Findings

**MAJOR 1 — test gap — DEMONSTRATED (mutants 3 and 7 survive).** The PR's central claim is an upper bound, and no committed row goes red when the bound degrades to a middle value. The fixtures have partials with no width (the bilinear net, near-point gaps) or a gap orders from the band (the cone rows). A row over a chart whose partials vary across `R` closes it; the probe row does (2.4 s for 28,000 samples, so it needs trimming to the 0.25 s bar).

**MINOR 1 — doc or claim — DEMONSTRATED (measured).** `injective.rs:12678` says the bound is "exact on a constant-speed one (a plane's, a cylinder's)". On a cylinder it is exact only as `R` narrows in `u`. Strut trace: bound 1.020e-9 against image 8.548e-10 in one cell (19% over, read two points), and 9.38e-10 against 8.548e-10 in a cell that read one. At tilt −0.4 the pose passes at 0.985ε with the true gap 0.962ε. The work item (line 216) says "sharp on every chart".

**MINOR 2 — test gap — DEMONSTRATED (mutant 4 survives).** `present_walls`' widening of the cell to the vertex is unpinned. Not new in this diff.

**MINOR 3 — doc or claim, behaviour change not reported.** An exactly zero gap under an unread spline jet (the whole line) now reads one point; the old measure read two (probe `a_zero_gap_under_a_whole_jet`, run under mutants 0 and 1). It is sound (one chart point is one image), but `rect_jet`'s doc at `:2291` says the whole line "decides nothing".

**MINOR 4 — doc.** `docs/predicate-dimension-audit.md:832` gives this site's reading as `√((Δu·sup|S_u|)² + (Δv·sup|S_v|)²)`. That was wrong before the diff (the code summed) and is wrong after (no cross term). The diff leaves it.

**MINOR 5 — test gap.** `departure_floor.rs:52` `each_solid_is_embedded` passes on a union with no solids: `verdicts` asserts no record, not a non-empty list.

**NOTE 1 — the concession (contract).** Probe `a_gap_past_the_rectangles_side_on_a_kinked_net`: on a C0 net whose speed jumps 1 to 1000 at `R`'s side, a gap 1e-11 past the side reads 1e-11 m and one point; its image is 1e-8 m (10ε). Helper level only, not through a caller, and the same under the old measure. The strut row itself goes through the conceded case: the other edge's end was outside `R` in 24 of 160 gapped readings in `leaving_edge`, 11 of which read one (harmless on a cylinder).

**NOTE 2 — correction to the dispatch and the PR body.** The paragraph edited at `:10867` is `chart_regular`'s doc, not the module doc. The module doc's `# The ε concessions` (line 80; the vertex at `:202`) is unchanged and still true: it names no measure.

**NOTE 3.** Hosted runs 50694581141 and 50695949309 resolve to `success` on `e510a51dd3`. The head's other checks were in progress when I read them.

## Style

Exercised: Q1 (prose and site sweeps over the diff), Q2, Q3 (the mutants), Q4 (grep for citers of the old measure), Q5, Q6, Q7. Q8 not done: `injective.rs` is 73,201 lines and I read about 1,700 — every hunk and its function in full, `on_vertex`, each caller's surroundings, `rect_jet`, `speeds`, `Presented::jet` and `jet_on`, `chord_on`, and the module doc's concessions section.

- `injective.rs:12697`, `:15511`, `:38225` — the funnel `decide(SELF_INTERSECTION_CORNER_VERTEX, Margin::of(x), band) == Zero` is spelled three times: `on_vertex`, `chord_on`'s closure `one`, and the diff's new test helper `within_band`. `chord_on` decides a different quantity at the same site (the image distance of two stored vertex points), and the constant's rewritten doc describes only `on_vertex`'s. `sure` on the fact, `likely` that it is a class: look at any site that decides at another function's funnel constant.
- `injective.rs:12689` — the concession is about an image distance, and the rows' own premises measure it by evaluating the surface at the two chart points. `on_vertex` instead bounds it through the rectangle's partials, which is what needs the "segment in `R`" premise and the unbounded case in its last paragraph. It is not how I would have done it. `unsure`.
- `injective.rs:12686-12688` — "which no reading bounds" asserts a limit nothing enforces or pins. `sure`.
- `injective.rs:12653-12688` — thirty-five lines of doc for a one-line body. The cone sentence describes `rect_jet`, not this function. `likely`.
- `injective.rs:12697` — the gap enters by `Margin::of`, whose door doc (`geom-core/src/predicate.rs:1218-1231`) says a chart-parameter gap crosses by `metered` / `metered_sup` and a norm by `norm3`. Not new. `likely`.
- `injective.rs:14525`, `:18021` — the jet is `rect` in `leaves_curve` because `jet` there is a `Jet`; in `graph_read` `let jet = rect_jet(..)` shadows the curve's `Jet` of the same name in scope. Two names and one shadow for one thing. `sure`.
- `injective.rs:12692`, `:14737` — the jet is an unnamed triple of `Vec3<Interval>` in each signature, and `on_vertex` ignores its third member. `likely`.
- `injective.rs:14525`, `:18021` — `graph_read` reads `rect_jet(surface, x, y)` for `curve_onward` after `leaves_curve` read the same rectangle. `unsure` that it matters (the spline door caches).
- `geom-brep/src/curve_pair/span_rows.rs:1429-1431` — "the strut's union, `…_are_embedded_through_their_seam_vertex`, refused on that": a row doc telling history, citing an embedded row for a refusal. `likely`.
- `work/embed/a-curved-cell-…-shared-section-edge.md` — still `status: dispatched`, its title still says the strut's union refuses, and it cites `injective.rs` line numbers of an older commit. `likely`.
- `sweep/tests/common/departure_floor.rs:65` — `#[track_caller]` on `verdicts`, whose panics are in closures and an `assert!`. `unsure`.

## Spec deviations

- Reported by the author: the full slow set and geom-brep's tests not run.
- Not reported: MINOR 3's behaviour change; the audit doc left stale (MINOR 4); "module doc" for `chart_regular`'s doc (NOTE 2).

## Rubric

- Idiom and structure: 4. One measure in one function, no per-kind branch, callers already held the jet.
- Test quality: 3. The cross term and the sum are pinned at unit and strut level; the upper end and the `present_walls` widening are not.
- Doc and comment honesty: 3. The proof reads against the code, but "exact on a cylinder" and "sharp on every chart" are measured false and the audit doc is stale.

## Executed

- Ran: `injective::` at the gate env, switch off and under mutants 1 to 8; my three probe rows; the strut row with the trace, under mutants 1, 2, 3, 4, 7, and at ε 1e-6 and 1e-12; `work.py lint` (ok); resolved the two cited hosted runs.
- Read only: the affine-frame path, `lens_leaves`, `curve_onward`, the `review_curved` row, hosted CI beyond the two runs. Not run: clippy, rustdoc, the fast set.
- Wall clock: about 50 minutes.
