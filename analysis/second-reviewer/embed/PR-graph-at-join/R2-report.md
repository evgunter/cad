9679 REVIEW R2 — PR 9679 `embed/section-edge-graph-at-join` at frozen head 4de44b4752b (merge base c06d756d19a)

## Verdict: APPROVE-WITH-FIXES
One MAJOR, DEMONSTRATED: `CarrierLaps::parts` drops one side of the join on a range the code itself makes. Its magnitude is bounded by the join gap plus one ulp, and on the ring the gap is 1.9e-16, so the ring's `Embedded` stands. I checked that by an independent reading. Fix the lap count and width rounding before merge, and pin it with a row (my probe below is one).
Probe branch: `embed/graph-at-join-review-31cc02` @ 3a74c4b129. It has env-switched mutants (`CAD_MUT=<name>`), `injective::review_probes_graph_at_join`, and `sweep::all germ_sphere_torus_placements::review_probe_the_rings_join_and_section`.

## MAJOR
M1. Claim 1 FALSIFIED. A reading across the join can drop the lap-0 side. DEMONSTRATED. Class: code.
- `injective.rs:1877-1878`: `w = t1 - t0` is rounded to nearest, and the lap count `floor((x - t0)/w)` is a rounded float. Neither is rounded outward.
- On the rows' own SPAN (the ring's 10v1 span), measured:
  - `t0 + w == t1` is false: `t0 + w` = -0.5168784302420324 = `t1.next_down()`, the 9647 sliver;
  - `lap_of(t1.next_down())` = 1, so a parameter in lap 0 is read as lap 1.
- `edge_piece:22954` starts its first lap-1 piece at exactly `at_k(0) + width` = `t1.next_down()`. So `meets()` and the bisection ask `enclosure((t1.next_down(), b))`. That reading skips the lap-0 part [t1.next_down(), t1] and holds only the start side.
- Probe `probe_a_range_just_past_the_join_holds_the_start`: the test's cusped loop with its end moved g = 1e-9 off its start (a join closed to a vertex tolerance).
  - `enclosure((t1.next_down(), t1+1e-7)).x` = [0.99999999999984, 1.0] does not hold the end point's x, [1.000000001 ± 1e-15]. It is RED.
  - `deriv` over the same range likewise drops the end side's derivative, which is what `graph_slope` reads at a kink.
- Bound: the missed point lies within the join gap of a held one.
  - In `edge_piece` the adjacent lap-0 piece usually covers it.
  - On the ring the gap is 1.9e-16 (measured below).
  - It is still a reading that misses a true point, which the brief makes a MAJOR.
- Same class as PR 9647's own finding (a float lap offset reading a sliver): see Style S1.

## MINOR
m1. Claim 2 PARTLY FALSIFIED. The graph's `t` is still read off the bare carrier past its span. DEMONSTRATED. Class: code (liveness, not soundness).
- `graph_pieces:23221` reads `unit(vmid(carrier.deriv(middle)))`, and `middle` is now the unwrapped piece's middle.
- Probe `probe_bare_carrier_past_the_span`, at t1 + 0.01·w:
  - bare deriv (−0.32, **+8.64**, 0), lapped (−0.32, **−3.92**, 0): the y direction is reversed;
  - at +0.3·w, bare eval (−0.44, 5.28) against the true (−0.36, −0.80).
- `t` is a choice, so this cannot certify a wrong separator. It can, though, pick a `t` along which the true advance is negative, and then no graph is offered.
- The middle point, the roots, the junction and `d` do go through `CarrierLaps`. `square`'s `carrier.deriv(at(end.at))` (23212) is read at a span end, so it is fine.

m2. The join's gap is never read, and the graph's argument needs it to be zero. BY-INSPECTION. Class: contract, and doc or claim.
- `Psi::corner_value`'s proof (18642) and `under_graph`'s membership rest on "γ is one continuous function on the piece".
- Through a join closed only to the vertex tolerance, the projected edge has a step of up to that gap. It can also fold back along `t`, which breaks monotonicity across the join.
- `Junction` (18572-18573) handles exactly this, two carriers meeting a vertex within tolerance, with a hull of the two roots. The closed join is a self-junction and gets no such treatment.
- `CarrierLaps`' "What closed means here" (1840) argues only the enclosure.
- This does not bite on the ring (gap 1.9e-16 ≪ ε). Whether any door makes a closed spline whose gap is comparable to the band is unmeasured. Mutant "gap read as zero": there is no site to mutate, because the code nowhere uses the gap. That absence is the finding.

m3. The cut is not rounded outward at f64, contrary to the doc (1833). BY-INSPECTION. Class: doc or claim, and code.
- `iv(t) - at(w)*at(n)` shifts by n·fl(w), not by n·(t1−t0). A part can therefore miss up to n·½ulp(w) at its end.
- `Lap::width` encloses the same quantity outward, `at(t1) - at(t0)` (16920).
- `Params::lap` (10680) and `nearest`'s `at(w)*at(k)` (3238) have the same issue. In the unsound direction that is about 1 ulp, which is negligible but inconsistent with the stated contract.

## NOTE
n1. Claim 3 HELD, by inspection.
- `closed` is vertex identity (`closed()`, 12561), at both sites.
- An open edge whose two distinct vertices coincide is read as before. Mutant `closed_geom` (closed also from geometry, |C(t0)−C(t1)| < 1e-7, at graph_pieces' two sites) SURVIVES all 728: no row has such an edge (test gap, harmless).
- A closed conic gives `span: None` as before, and on the ring 5v3/9v3 are Circles.
- For a periodic NURBS, `EdgeCurve::carrier` is the clamped view over the interval (geom-brep certify.rs:4028), so w is its span. Consistent.
- A seam edge that is open is read as before. I did not find a closed-spline seam fixture.

n2. Claim 4 HELD for soundness.
- `nearest` with `Some(w)` places the zero where `CarrierLaps` reads C(t). A wrong lap could only mean the turn fallback, which is the mutant `turn`, and that goes red.
- `params_nolap` SURVIVES: 728/728, reproduced. The PR body's account (lap only widens completeness) is consistent with what I read.
- An unpinned construction site with no scheduled followup is a Q6 item (S6).
- Pre-existing (not this diff, unsure whether it is reachable): the same site sets `periodic: true` for every carrier, so a non-continued spline zero is shifted by ±2π. On a spline edge whose span exceeds 2π, that could put a zero under a piece it is not on.

n3. Claim 5 HELD for conics and open edges (`span: None`, and the early return in `parts`). The two lap vocabularies are near-copies, not shared: S1.

n4. ±2-lap refusal.
- All callers read it as whole line or whole space, which is conservative. In `graph_pieces`, `pmid(whole)` then feeds `heading`, so the refusal is read as a value, harmlessly.
- Mutant `nolimit` SURVIVES 728/728, which is a test gap.
- Unwrapped ranges never exceed about t0+2w today.

n5. A 0.1·w point read lapped returns `deriv` = whole space (probe, +0.1·w). That is a degenerate one-part read, refusal only. It may be the span_deriv-over-a-sliver family 9647 filed.

## Claim 6: mutants (all over `injective::`, 728 rows, gate profile)
How to run: `CAD_MUT=<m> cargo nextest run -p topo --lib injective::` on my branch. The baseline (`none`) is 728/728.
- seam_conic: RED `carrier_lap_rows::a_closed_splines_piece_at_its_join_is_the_cyclic_run`
- noshift: RED `…cusp_at_a_closed_splines_join_reads_no_graph_through_it` and `…points_a_lap_on_are_its_points_on_the_span`
- one_side (`deriv` takes only the first part, the lap holding the range's start; the same as my "start-lap only" mutant): RED `…cusp…`
- nospan: RED `…straight_angle_join_is_a_graph` and `…points_a_lap_on…`
- turn: RED `…zeros_parameters_on_a_closed_spline_repeat_by_its_span`
- params_nolap: survives (as the author says)
- inward (each part's ends computed in f64 and pulled in by 2 ulps): RED `…points_a_lap_on…`, through its width assert on a point read. A 1-ulp inward cut on a wide part would not be caught.
- nolimit: SURVIVES
- closed_geom: SURVIVES
- gap read as zero: no site (m2)
All five author mutants match the PR's table exactly.

## Claim 7: the ring
HELD by an independent reading, not the certificate. I did not run the 540 s row. Probe `review_probe_the_rings_join_and_section`, 48 s:
- Section edge 10v1: closed NURBS, span width 1, join gap |C(t1)−C(t0)| = 1.9e-16.
- The 20,001 samples lie on the sphere to 1.0e-11 and on the torus implicit to 5.3e-11. The two normals have least sine 0.234, so the section is transverse throughout.
- The least distance between samples at least 1% of the loop apart is 0.026, so the curve is simple.
- On a 1200×600 sphere grid, every one of the 976 cells where the torus implicit changes sign lies within 2.6e-3 (one cell) of a body section sample. The body's section accounts for all of sphere∩torus.
- So the ball face and the torus face meet only along 10v1, transversally, and `Embedded` is right.

## Claim 8: cost and filings
- The new topo rows alone, gate profile: 0.007 to 0.021 s each, all under 0.25 s.
- The edited junction row (`a_runs_junction_is_read_off_the_two_carriers_points_at_the_vertex`) takes 0.15 s.
- The ring row is in the default-filter's exclusions with its 540 s comment (`.config/nextest.toml`).
- The work row states what was measured (the solid, f64, ε, profile, 1,885 splits, 540 s) and no more. Held.
- My whole `injective::` run takes about 160 s on this 4-core box, against the author's 37.5 s: a machine difference.

## Style
I exercised Q1, Q2, Q3, Q4, Q5, Q6 and Q7. Q8: of `injective.rs`' 71.5k lines I read about 1,900: `CarrierLaps`, `arc_*`, `Params`/`Along` (3190-3440), `present_curved_as`' set-up and zero (10488-10700), `Pieces`/`Lap` (16860-17010), `Psi::corner_value` and `Junction`, `sign_on`'s graph arms, `edge_piece` through `graph_slope` (22880-23420) and every diff hunk. I did not read the file end to end.

S1. `injective.rs:1877, 3238, 10680, 22954` against `16920`/`16980` (`Lap::place`). This is Q1, and the fix minting the defect it follows.
- PR 9647 made a lap "one width, enclosed outward" (`at(t1) - at(t0)`, "every reading of a member a lap on derives from this one value").
- This PR adds a second lap vocabulary with float widths in three places: `CarrierLaps`' `w`, `Params::lap`, and `edge_piece`'s `+ width`, which is 9647's float offset itself.
- The doc's "not a chart `Lap::width`… a carrier has no deck shift" justifies keeping them apart, but the parameter arithmetic `t + n·(t1−t0)` is the same in both.
- Where else to look: every `t1 - t0` in the file (`rg 't1 - t0'`: 10265, 10342, 16278, 17017, 22930). sure

S2. `injective.rs:22916-22917`. The comment says `t0 + width` "rounds a step past" the span's end. On the ring's span it rounds a step short (measured: `t1.next_down()`). The cyclic run's `piece()` then uses exactly that sum. sure

S3. `injective.rs:1833`. "The lap count is an integer; only the cut is a float, and it is rounded outward." The count is computed by a rounded float `floor`, and `w` is rounded to nearest. M1 shows the count is wrong at the boundary. sure

S4. `injective.rs:1840-1849` against `18642`. The "closed" paragraph proves the enclosure holds points on both sides of the join. Nothing at the graph's site (`corner_value`'s mean-value argument, `under_graph`) is revised for a γ that steps at the join, while `Junction` carries that argument for a vertex between two edges. A reader cannot check the graph's soundness through a join from the text. likely

S5. `injective.rs:23221, 23212`. `graph_pieces` reads its carrier two ways in one function: `laps.*` for the premise and bare `carrier.deriv(...)` for the choice of `t`. The PR body says the graph pieces "read the carrier through `CarrierLaps`". This is half-swept (m1). sure

S6. `injective.rs:71514`. The row discloses that the construction site of `Params::lap` is unpinned, and `params_nolap` survives everything. That is a disclosed narrowing with no scheduled followup (Q6): no issue file, no named unit. sure

S7. `injective.rs:71478-71503`, Q3.
- `a_closed_splines_points_a_lap_on…` checks `meets` (overlap) for the enclosure. Overlap gets easier as the enclosure degrades. Only the point read has a width bound; the 1e-6 piece read has none.
- Every fixture's join is exact (gap 0), and no row reads a range starting at `t0 + width`, the start `edge_piece` itself produces. Both premises exclude M1's failing mode. sure

S8. `injective.rs:1898-1941`. `enclosure`, `deriv` and `eval` are three copies of parts→map→hull-reduce→whole fallback. `eval` alone special-cases `span: None`. This is not how I'd write it: one hull-over-parts helper. likely

S9. `injective.rs:3213, 3325` against `CarrierLaps::of` (1862). Three conic tests disagree:
- `Params`' doc says `periodic` means "a circle's or a curve's on a conic";
- `Along::over` sets it for `Circle` only;
- the curve zero (10678) sets it for every carrier;
- `CarrierLaps::of` treats Circle|Ellipse as conic.
These are parallel spellings that have drifted (Q1/Q4, pre-existing in part). likely

S10. `injective.rs:23145`. `graph_pieces` builds `CarrierLaps` after `edge_piece` has built its own from the same `(carrier, span, closed)`. That is two constructions of one reading per call. It is minor, but the `closed(e)` decision is read twice, and a future change to one site can miss the other. My mutant `closed_geom` had to edit both. unsure

S11. `injective.rs:23170-23172` (`pmid(laps.eval(middle))`). A refused lapped read (the whole line) is turned into a point by `pmid` and handed to `heading`. That is a refusal read as a value, harmless only because `heading` chooses `m` and decides no sign. unsure

S12. `crates/sweep/tests/germ_sphere_torus_placements.rs:330-336`. The row repeats the build of `a_ball_against_a_donut_carries_onto_the_torus_and_builds`' first union (ball0/ring placement) rather than sharing it. It is a small duplication in a test file. unsure

## Spec deviations
- Reported by the author:
  - the construction site of `Params::lap` is unpinned (params_nolap survives);
  - not run: the whole slow set and other crates locally.
- Not reported:
  - `edge_piece`'s float `+ width` and the float `w`/`floor` contradict 9647's outward-lap contract, and the PR does not say so (S1, M1);
  - the bare `carrier.deriv(middle)` remains (m1);
  - the join's gap is unaddressed in the graph's argument (m2).

## Rubric
- Idiom and structure: 3. A clean small type, but a second lap vocabulary beside `Lap`, three near-identical methods, and the float width (S1, S8).
- Test quality: 3. Every author mutant is red by name, but there is no gap-at-join fixture, no boundary-of-lap range, and `nolimit`, `closed_geom` and `params_nolap` all survive (S7).
- Doc and comment honesty: 3. The PR body's mutant table and measurements reproduce exactly. The rounding claim at 1833 and the "rounds a step past" comment at 22917 are false, and the graph argument does not cover the join (S2, S3, S4).

## Executed against read only
- Executed:
  - all 6 author mutants plus 3 of mine (inward, nolimit, closed_geom) over `injective::`, and the baseline;
  - 3 topo probes (1 red, M1) and 1 sweep ring probe;
  - timings of the new rows.
- Read only: DESIGN.md (no graph-separator text; `rg graph` finds none relevant), the PR 9647 body, the work row, and the PR body with its comments (none).
- Not run: the 540 s ring row, clippy, rustdoc, the whole fast set. Hosted CI is the orchestrator's to read; I did not verify the PR's cited run IDs.
- Wall clock: about 47 min (18:16 to 19:03 UTC).
