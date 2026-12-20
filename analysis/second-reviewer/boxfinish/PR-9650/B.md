REVIEW of PR 9650 (`boxfinish/spline-sense-gate`) at frozen head 76def5740f, base d86c590da1. Reviewer rows: `boxfinish/review-spline-sense-gate-B` @ 530f90fe68.

VERDICT: APPROVE-WITH-FIXES. No honest body is refused in anything I ran (3,800 honest reads, 0 disagree), the convention is right, the enclosure's bound is valid. The fixes are a garbled ratified sentence, an exemption list that is not the code's, code no PR row holds, and a band-free verdict the PR presents as a virtue without saying it departs from its two sibling arms.

## MAJOR
None.

## MINOR
M1. BY-INSPECTION (sure of the code, likely as a deviation), SILENT spec deviation. `spline_trim.rs` `signed_area_sign`: the side is decided by raw `total.lo() > 0.0` / `total.hi() < 0.0` on a chart-unit area, no named predicate, no margin, no band. Both sibling arms of check 6 decide the same question through a named predicate metered to a length (mean width 2A/P) against the band, with Zero exempt: planar arm `bool_ring_run_winding` (`loop_winding.rs`, validate.rs:9167-9172), cylinder/torus arm `mean_width_side("props_chart_area_side")` (`geom-brep/src/props/curved.rs:1975`). DESIGN `[verdicts]`: "forbids deciding a sign inside the band", "No raw `<` on control-flow paths"; `[one-way.places]` row "A topology-determining decision". A spline face thinner than ε gets a definite side here and `Zero` (exempt) on a plane or cylinder. The PR body's "No band and no ε enter, so tightening ε cannot flip a verdict" is true and is the criterion the brief names, but it is reported as a property, not as a departure. Not shown to refuse an honest body.
M2. DEMONSTRATED (mutants). No row of the PR reaches the lune term, the halving loop, `AREA_PIECES`, a ring, a rational piece or an `Approx` face. Every spline face read by the PR's seven rows is `4 pieces, 1 loop, degree 1` (288 logged reads). Mutants green on all PR rows: lune dropped, lune halved, rings dropped, rings doubled, `Approx` skipped. `area_terms`' curved branch and the `loop` past its first pass are unexecuted by the suite the PR ships. My unit rows now hold the lune and halving (below); halved-lune, rings-dropped and `Approx`-skipped are still seen by no row.
M3. BY-INSPECTION (sure). `crates/topo/README.md:893-895`, a ratified sentence ([ev] commit d0fc180f2a), now reads "on an embedded shell whose faces agree so every aimed ray reads one side": no main verb, and an over-long line. It also says the gate "reads each face's sense bit": it does not (the exemptions). I read the added clause as a re-wording that follows the code, not a new principle, but it must parse before it merges.
M4. BY-INSPECTION (sure). `CurvedSenseInverted`'s exemption list (validate.rs:1666-1674) is not the code's list. Missing: a pending face (`SplineTrimGap::Placeholder`), a chart decided closed that states no period or another (`Periods`, a different case from the listed `Moved`), an outer loop with no row (`NoClosedLift` by `lift.is_empty()`), and "a piece's box has no value" is reported as `Chain(NoBox)` for a non-positive weight. `chart_side`'s own `# Errors` has `Periods`; the variant does not.
M5. BY-INSPECTION (likely). `side_reader.rs:759-762` calls the unread spline faces "the premise's one gap (`CurvedSenseInverted`'s exemptions)", and the closed row says "Every face kind now has its sense read against its traversal". The planar arm has its own unread residue (validate.rs:9207-9212: a planar loop with an enclosure-only edge at a scalar that does not certify), which is `LoopRoleInverted`'s, not on that list. So neither sentence is true as written.
M6. BY-INSPECTION (sure). Tracker: the closed row says the remaining unread faces are ones "which that row lists"; the claimed row lists none (they are on the variant doc and IMPORTGATE's note). No `work/` file carries the residue (a wrong-sense spline wall whose loops wind a closed channel, e.g. a periodic tube bounded by two rims, still passes check 6, and check 10 only by which ray reads first). When the claimed row closes, that gap has no file.
M7. DEMONSTRATED (measured). PR body: the two `Approx` faces in `r1_lane0_e2e::the_interval_seam_refuses_at_every_public_door` are "unread by `NoClosedLift`". Logged cause at this head: `Unlifted`, both. A third unread `Approx` face the body does not list: `offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal`, `Unlifted`.

## NOTE
N1. BY-INSPECTION (sure of the code; a wrong sign not built, my search found none in 250 s). "at `f64` the sign is the stored data's, rounding paid" (`chart_side` doc, PR body) overclaims. Only the sums are outward. The nodes are rounded and unpaid: `c / w` in `area_terms::at` and `bbox`, the Bézier cut in `bezier_pieces`/`refined`, the de Casteljau midpoints in `halves`. The enclosure is of a rounded polygon. `[simple.conditioned]` says nothing charges rounding at `f64` at all, so the half that is paid is also against the house rule. At `Interval` the claim holds.
N2. BY-INSPECTION (sure). The lune bound is valid: weights shown positive or the face is exempt, so the piece lies in its control hull and a degree-n rational piece meets a line at most n times; winding at most ⌈n/2⌉. It is loose: for a quadratic the lune is at most half the box, which is why halving the bound stays sound and no row can see it.
N3. BY-INSPECTION (likely). Halving is not adaptive: every curved piece is halved each round, so a face that starts with N curved pieces gets log2(4096/N) rounds, and one with 4096 pieces gets none. The cap is not a refusal knob (it only exempts). No honest body needed it: no read in 3,803 had a piece of degree above 1 (the producer mints degree-1 images, `PXN_IMAGE_DEGREE = 1`).
N4. BY-INSPECTION (sure). The cause is typed and then dropped: `if let Ok(side) = chart_side(..)` (validate.rs:9352). "Exempt, with a cause" in the dispatch holds only through the test door.
N5. Dispatch corrections: `work/boxfinish/log.md` has no entry headed "2026-12-20 08:30" on the PR head, on `boxfinish/briefs` or on main (latest 05:30); I did not read the decision. The dispatch's "refuses, with a cause" is N4.
N6. BY-INSPECTION. `topo::test_support::spline_chart_side` on a non-spline face hits `unreachable!` (its doc promises "else why not, as text").

## Claims
1 side: holds. Executed: flip-convention mutant turns every honest loft red at its builder; 3,800 honest reads agree. Rings: 3 honest two-loop reads agree. Collapsed side, period moves: read only. A ring cannot change an honest face's sign, so summing rings adds only exemptions (N-level, likely).
2 enclosure: N1, N2. No wrong-side face built.
3 exemption only: holds in code (`Err` never pushes). List: M4. Re-take, my slices (607 sweep rows wavy/elbow/offset/approx/r1_lane0/hole/shell; 3 slow lofted-cylinder rows; `every_op_of_a_spline_operand…`; step-import 338 + step-export 61; lens blade): 3,811 reads, 3,800 agree, 8 disagree all from `m5_s10`'s deliberate inversion, 3 unread (M7). 141 of the agrees are `Approx`.
4 periods/sheets: read only. `LiftedRow::pcurve` is the moved image, so a decided-closed move is read through it; no corpus face exercised one.
5 `Approx`: eval, ders and rows all go through the fit (`surfaces.rs:1129,1297`); 141 agree. Holds, likely.
6 cost: mean 12-14 µs per face, max 199 µs (a 130-piece trim), over 3,811 reads. No row moves by a measurable amount.
7 check 4: reproduced. All 16 wall edges of the census cavity: `Concave` honest, `Convex` with that wall flipped, all definite.
8 sweep: the PR's pattern misses `one_region.rs:82` (`geom::Surface::Plane | geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => continue`, the `geom::` prefix defeats it): check 9's off-plane arm skips every spline face. It is tracked (`work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`), so no new gap, but the PR's list is not complete.
9 rows: flip, all-unread, bit-ignored → every PR row red. unread-as-disagree → only `vrev_reversed_chart_hazard` (line 112). The rest: M2.
10 text: M3, M4, M5. Stale and untouched: validate.rs:1575 and `injective.rs:706` still say "the analytic curved kinds"; `spline_trim.rs`'s module header still says "Three doors read it" and `README.md:58`'s home row omits the fourth.
11 duplication: Style S1.
12 reds: the hosted run is real, on this SHA, 23 slow rows, 22 pass including both new census rows (1.36 s, 1.41 s). `a_ray_beside_a_moving_silhouette_edge…` reproduces at the head with the same panic site (:392) and logs zero spline reads, so the arm is never entered; base tree not built. Lens blade: same bits as the PR quotes, its 6 spline reads all agree. `kernel_sidecar_fields_match_live_kernel`: red here on five fixtures, not only `cut_cylinder` (also `boss_union`, `loft_prism`, `nonuniform_loft`, `swept_elbow`, last-digit volumes and pads); its 24 spline reads all agree, so the arm adds no error. Not run on the base.
13 tracker: `git mv` with id kept (69% rename), lint passes, GREEN/QUAD renames right. M6.

## Rubric
Idiom/structure 3: small and readable, but a third home for one question (S1) and a raw comparison where the siblings use a predicate.
Test quality 2: seven rows, one face shape; five of nine mutants green.
Doc/comment honesty 3: careful in most places; M3, M4, M5, N1.

## Style (exercised Q1, Q2, Q3, Q4, Q5, Q7, Q8; Q6 only through M1)
S1 (Q1, sure they exist, likely a duplication). `chart_side` is a third spelling of "a loop's signed area as chords plus a bound on each curved piece, refined to a sign". `topo/src/loop_winding.rs` is the declared one home for the planar case ("One home is what keeps them from answering about different carrier sets, by different claims, or by different arithmetic"), with its own ladder `ENCLOSURE_PIECES [16,128,1024,8192]`. `geom-brep/src/props/quad/trimmed.rs` has `polygon_winding` (:2487) and `lune_area` (:563) on the same chart, whose doc (:520-527) says why the axis-aligned box is the weak bound: the one `area_terms` uses. Three ladders, three lune bounds, two of three with a band. Elsewhere to look: any other reader of a spline trim's orientation.
S2 (Q8, sure). `spline_trim.rs` whole: the module is about a point against a trim; the sense reader is a different question placed here for the chain reader. `TrimChart::chain` does have one home.
S3 (Q7, likely). `chart_side` takes `band` and uses it only to decide periods.
S4 (Q7, unsure). Summing the rings: no valid face's sign depends on them, and an unread ring exempts the whole face.
S5 (Q2, likely). The check-4 comment added at validate.rs:9093-9097 states a measured fact with no row; my wedge row now pins it.
S6 (Q5, sure). `m5_s10` rows keep names ending "…at_every_planar_cap_arcs_included" and "…is_refused_at_its_caps" while now asserting the walls too.
S7 (Q3, sure). `every_subset…` runs 30 gate calls on one shape; it cannot fail for any face that is not an iso rectangle.
S8 (Q4, likely). `validate.rs:10087` `orientation_refused` now carries spline faces into `region_errors`' skip list; harmless today only because that arm skips splines anyway.

## Executed
Instrumented build of the head (env-switched mutants, per-read log, timing; inert with the env unset), CI profile, test binaries run directly. Not executed: a base-tree build, the full topo fast set, mutants on the 9-minute row.

## Rows pushed (verified on the instrumented head; the pushed copies differ by rustfmt and one doc line, not recompiled; gates not run)
`topo spline_trim::chart_side_rows::`
- `a_counterclockwise_chain_reads_positive_and_its_reverse_negative`: red if a curved chain is answered without halving, or the area's sign is turned.
- `a_chain_whose_chords_wind_against_its_area_reads_its_area`: red under the dropped-lune mutant (executed).
- `a_ring_enters_the_area_once_with_its_own_winding`: red if a ring is summed twice.
- `a_chain_bounding_no_area_and_a_zero_weight_read_no_side`: red if an enclosure holding zero is answered, or a zero weight divided by.
`sweep a_lone_flipped_spline_face_is_refused_at_it::`
- `every_spline_face_reads_its_side_and_a_lone_flip_is_refused_at_it` (0.61 s, added to the slow filter): wavy loft, saddle, lofted cylinder, swept elbow; red under flip, all-unread, bit-ignored (executed).
- `a_lone_flipped_wall_turns_each_of_its_creases_to_the_other_convexity` (0.1 s): claim 7's pin.

Holding for a delta read.
