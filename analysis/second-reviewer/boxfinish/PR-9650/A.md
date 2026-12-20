REVIEW of PR 9650 (boxfinish/spline-sense-gate) at frozen head 76def5740f, merge base d86c590da1.

VERDICT: APPROVE-WITH-FIXES. The gate is sound as a gate: no honest body is refused anywhere I ran, every definite disagreement I saw was a deliberate flip, and the lune bound holds. The fixes are one false doc claim with a red witness, coverage the PR's rows do not give, and text.

## MAJOR
None.

## MINOR
1. DEMONSTRATED (sure). `spline_trim.rs` `chart_side` doc: "at `f64` the sign is the stored data's, rounding paid" is false. `area_terms` takes each node's `c / w` at f64 as a point (`structure_bracket` of a rounded quotient), and `Piece::halves` rounds too, so the enclosure is of rounded points. Witness: the triangle through the origin and homogeneous nodes [F45, F44, 83], [F44, F43, 91] has exact area +1/15106 (integers) and reads `Ok(Negative)`. Scale is 1e-18 of the chord terms, so it bites only faces whose chart area is at rounding level, but it is a certified wrong sign, not an Undecided. Pinned as an `#[ignore]`d row, red at the head. A probe over 55k such triangles: 28170 read, 1 wrong.
2. DEMONSTRATED (sure). The PR's rows see only the orientation and the unread posture. Mutants against the 20 edited/added rows (census 3, m5_s11 1, m5_s10 15, vrev 1):
   - flip the convention: 9 red (census all 3, m5_s11's row, vrev, 4 of m5_s10).
   - `Unread` read as disagree: 1 red (vrev).
   - drop the lune term; halve the lune bound; drop inner rings; double inner rings; skip `Approx`; no halving (cap = 1): ALL 20 GREEN.
   - `Unread` read as agree is the code as written.
   Every face those rows read has one loop, is `Nurbs`, and decides on its first pass. My rows below turn lune-dropped, no-halving and skip-Approx red. Two stay unseen and I argue they are equivalent on honest data: half-lune (a piece's lune is at most its hull, ≤ ½ box for n=2, ≤ box for n≤4, so ⌈n/2⌉·box has ≥2× slack), and ring drop/double (an honest ring is inside its outer loop, so the sum's sign is the outer loop's; I ran the two slow rows with real ringed lofted walls, loops=2 and 3, under double-rings: green).
3. BY-INSPECTION (sure). `crates/topo/README.md:892-896`: the re-worded sentence is ungrammatical ("on an embedded shell whose faces agree so every aimed ray reads one side, and a shell that crosses itself…" has no main clause) and line 895 is unwrapped. The original sentence came through an `[ev]` PR (#6592, commit d0fc180f2a). I read the edit as a re-wording that follows the code, not a new decision, but it adds a premise ("whose faces agree") to ratified text, so the orchestrator should say so in the body. "reads each face's sense bit" overstates: exempt faces exist.
4. BY-INSPECTION (sure). Closed row `a-shell-whose-rays-read-nothing…`: "only through a face whose side does not certify, which that row lists" is false; the carrying row lists no exemptions (they are only in `CurvedSenseInverted`'s rustdoc). The exemption residue has no file under `work/`. The practically large classes: a loop that winds a closed channel (any seamless closed wall), rows unstored (a dual scalar with fitted rows), Undecided. "Every face kind now has its sense read" also overstates (`work/restfront/check-6-planar-arm-skips-ellipse-and-nurbs-loops.md` is open).
5. BY-INSPECTION (sure). The claimed row still cites the dead test name `…_a_flip_is_invisible_below` (body line 19). Stale pointers to its old RESTFRONT home: `work/meta/m6-carried-items-register.md:25`, `work/verdict/m6-sense-gate-recorded-residuals.md:227`. IMPORTGATE's dated note says the row's arc-bounded-cap bullet "is as the row says"; that bullet (planar arm `all_lines`-gated) has been false since ATREST-4/13.

## NOTE
6. Claim 1, the side is the right side: EXECUTED. Whole sweep fast set at the head with a read log in the arm (2958 rows, all green): 1264 reads, 1223 agree, 17 disagree (every one a row that flips on purpose, mine included), 24 unread (every one a deliberately damaged body: Unlifted 18, NoClosedLift 4, Undecided 1 … none honest). `Approx`: 27 agree, 1 disagree (my flip), 8 unread in degraded-fit rows. Plus a slow slice (46 rows: holes, pockets, lofted walls with rings): 445 agree, 8 disagree (m5_s10's whole-body inversion). Plus topo's own suite slice (604 rows): only a lamina fixture disagrees (two faces back to back, refused already). Collapsed sides: by inspection, the pole's chart gap is closed along the collapsed side by `close_gap`, so the rectangle's area stands.
7. Claim 2, the enclosure: lune bound valid by inspection for rational pieces with positive weights (a line meets a degree-n rational piece ≤ n times; winding ≤ ⌊(n+1)/2⌋ = ⌈n/2⌉). Weights are checked at every node (`bbox`) for n ≥ 2 and at both ends for segments; zero or negative weight reads `NoBox` (row). At `Interval` every step is outward. At f64: finding 1.
8. Claim 3: every `Err` of `chart_side` reaches `if let Ok(..)` and is exempt; none refuses, none is read as agree-with-a-side. The variant doc omits one cause, `SplineTrimGap::Periods` (a channel decided closed stating no period or another one); `chart_side`'s own `# Errors` lists it. "at the finest cut" is loose: an all-segment chain holding zero is Undecided with no cut.
9. Claim 4: BY-INSPECTION. `LiftedRow.pcurve` is already moved by its deck (`pcurves/lift.rs:199`), so a row moved by a decided period is read through the move; `Moved` fires only where the chart is not decided closed or on the twin sheet; a winding loop is `NoClosedLift`. I built no periodic face whose polygon closes only after a shift.
10. The PR body's "No band and no ε enter, so tightening ε cannot flip a verdict" is not exact: `band` enters `TrimChart::of` through `ChartPeriods::of`, which decides whether a net is closed. ε cannot move a sign, but it can move a face between read and exempt, that is between refused and passed for a wrong-sense face on a nearly closed net with moved rows. Not exhibited.
11. Claim 5, `Approx`: `ApproxSurface` says "the fit is the geometry"; honest Approx walls agree (27 reads) and a flipped one is refused by name (my row). Holds.
12. Claim 6, cost: 1264 reads in the fast set; the largest single read 4.0 ms (an `Interval` loft), the largest per-test total 4.2 ms; typical read ~10 µs. No row moves toward 0.25 s because of the arm. No honest face hit the 4096 cap. The halving is uniform (every curved piece each round), so a face that starts with N curved pieces gets log2(4096/N) rounds.
13. Claim 7: REPRODUCED (my row): on the census cavity, wall 1's flip turns exactly four edges, each `Crease{Concave}` honest and `Crease{Convex}` flipped, and no other edge.
14. Claim 8, my sweep (a sub-reader's read, spot-checked by me): two skips the PR's list does not name. Check 9's off-plane arm `continue`s on `Plane | Nurbs | Approx` (`one_region.rs:82-84`) and its planar nesting arms are silent on a non-planar face (`validate.rs:9917`), so no gate checks that a ring on a spline face is nested or wound against its outer loop; the analytic siblings refuse `RingWoundWithFace` (`geom-brep/props/curved.rs:1927`). `chart_side` sums such a ring. The chart-singularity arm passes silently where `place_on_boundary` errs `Unread` (`validate.rs:9712`). Row direction is derived (`he_plus`), not stored, and check 8 re-certifies every stored row, so `chart_side`'s trust in rows is covered.
15. Claim 11: the PR says three times it reads "the form the spline flux lane integrates". The lane's own sign is a separate f64 shoelace with no enclosure (`geom-brep/props/quad/trimmed.rs:2487` `polygon_winding`, applied at 2837), and the lane refuses any ring on a spline face (`props.rs:6453` `RingOnCurvedFace`), so for ringed faces there is no lane form to share. The gate is now stricter than the flux it cites. `TrimChart::chain` is the trim chain's one home in `spline_trim`; the flux lane has its own chord chain (`quad_lane.rs::trimmed_face`).
16. Claim 12: CONFIRMED. Run 50612540888 is on 76def5740f, `completed/failure`; kernel tests, lint, corrupt-input, mesh meter green; the only red step is the slow set, on `side_reader::boxed_brick_rows::a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it` (22 of 23 pass). I ran that row on the merge base's tree: red, same panic site (`side_reader_boxed_brick_rows.rs:392`). `a_lofted_lens_blade…` fails here at the head with the same bits the author recorded; not run on the base (the author says so too). `kernel_sidecar_fields_match_live_kernel`: not run.
17. Dispatch and body corrections: the brief lists no fast census rows and the body describes three (`the_cavity_with_wall_1_alone_flipped_is_refused` …); they are in bd731eade1, after the frozen head. At the frozen head the three subsets main accepted are pinned only by the slow `every_subset…` row. The body's "Unread by `NoClosedLift`" for r1_lane0's Approx faces reads `Unlifted` in my log.

## Spec deviations
Reported: instrumentation not in the diff; lens-blade not run at base. Silent: `topo::test_support::spline_chart_side` (`lib.rs:405`) is added and nothing calls it.

## Rubric
- Idiom/structure 4: small, reuses the trim's chain reader; the sign is a raw interval test in chart units where the analytic siblings go through a named metric predicate.
- Test quality 2: six of eight mutants leave every row green; no unit row for the new arithmetic.
- Doc/comment honesty 3: careful on the whole, with "rounding paid", "which that row lists", the flux-lane form and a broken README sentence.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (I read `spline_trim.rs` lines 1-135 and 500-1576, not the cell code at 135-500).
- Q1 (sure) `trimmed.rs:2487` and `quad_lane.rs:1477` (`Turn`) are a second and third spelling of the loop's chart-area sign, uncertified; the new one is the only enclosed one and nothing ties them.
- Q2 (likely) `validate.rs:9093-9097`: the check-4 comment asserts check 6 refuses the flip; true only where check 6 reads the face. Nothing computes with it; my row now holds the measurement.
- Q3 (sure) finding 2. Also `every_subset…` says "and by no other face" but `sense_refused` filters `CurvedSenseInverted` only.
- Q4 (sure) prose still saying the curved arm is for analytic kinds: `validate.rs:1575`, `validate.rs:7138`, `injective.rs:706`; `work/tesslie/planar-mesher-posture-rests-on-a-refusal-check-6-does-not-make.md:64`. The variant doc's unchanged "no new margin: the derived side reuses the flux lanes' already-length-metered named decides" (`validate.rs:1627`) is not true of the spline arm.
- Q5 (sure) `spline_trim.rs:1-10` module doc says "Three doors read it"; `chart_side` is a fourth and the doc does not name it. `side_reader.rs:758`: "the premise's one gap" understates (planar exemptions are a second).
- Q6 (likely) the feasibility table and the 4096 cap rest on a measurement nothing re-takes; the exemption residue is disclosed and unscheduled (finding 4).
- Q7 (unsure) rings add nothing to the sign on an honest face and only shrink the margin; the outer loop alone would read the same. Uniform halving rather than the widest piece. `unreachable!` in `chart_side` for a non-spline surface where the caller already matched.
- Q8 (unsure) m5_s10's two rows now assert spline walls under names that say "planar cap".
- Fresh-instance check (sure): the PR closes "a gate skips splines" and its own sweep misses check 9's spline skip (note 14).

## Executed
Instrumented build at the head (env-switched mutants, read log), sweep fast set whole, a slow slice, a topo slice, eight mutants over the PR's rows and over mine, the merge-base row, clippy on topo's tests (clean). Not run: step-import/step-export, sweep-side clippy, base sweep.

## Rows pushed: `boxfinish/review-spline-sense-gate-A` (6853c3c22a, on the frozen head)
topo `spline_trim::area_rows` (new file `spline_trim_area_rows.rs`):
- `a_counterclockwise_loop_reads_positive_and_its_reverse_negative`
- `a_ring_takes_its_area_off_the_outer_loop_once`
- `a_lune_larger_than_the_chords_area_decides_the_side`: red with the lune dropped, and with no halving
- `a_loop_that_is_one_lune_reads_the_lunes_side`, `rational_arcs_read_their_discs_side`: red with no halving
- `a_chain_of_no_area_is_undecided`, `a_weight_not_shown_positive_is_unread`
- `a_domed_cubes_top_reads_its_charts_side_and_its_flip_is_refused`: red with the convention flipped
- `a_thin_rational_triangle_never_reads_the_side_its_nodes_do_not_have`: `#[ignore]`d, RED at the head (finding 1)
sweep:
- `offc_r1_probes::a_curved_approx_wall_with_its_bit_flipped_is_refused_by_name`: red with `Approx` skipped (0.28 s here on a loaded box; its sibling is in the slow list)
- `spline_subtract_intersect_census::one_walls_flipped_bit_turns_its_four_creases_and_no_other_edge` (0.23 s here)

Holding for a delta read.
