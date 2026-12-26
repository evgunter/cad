U9 of the re-posing census (`a-spans-projection-is-read-from-its-own-start-and-charges-nothing`), under Ev's ruling on PR 8299 that nothing at `f64` carries a rounding bound.

It stands on PR 9580's admission floor, now on main: `ADMISSION_FLOOR` is `32·u·D` here, and every fit below is read against it. The least admitted ε is 1.37e-12. Decisions are named here by main's enum variants (`CensusRead`, `AtRestRead`).

## What changes

- **`geom_core::one_line`**: main already read each projection from the first span's start, `(p − a0)·û`. What changes here is that the charge built on it goes: `OnOneLine` has no `noise`, and `apart()`/`extent()` are plain values. The four-argument `produced` form and the `overlap()`/`gap()` charged readers are gone. The only world-origin term was census's, in `span_reach`/`Stretch` (below), not one_line's.
- **Census (`topo/src/census.rs`)**: span order (`span_cmp`), the overlap (`projected_overlap`) and `collinear_overlap` read plain values, with one point key still read as one point. Removed: `span_charge`, `charged_cmp`, `one_point`, `Span::{produced, stored}`, the `SPAN_*` consts and `SPAN_PRECISION_RECOURSE`, and with them the variants `CensusRead::{SpanPrecision, SpanOrderCharged, EdgeEdgeOverlapCharged, SpanRounding}`. `Stretch` is gone as well, since its only caller was the span clearance, and `Stretch::closest`'s `less` went with it.
- **One stored point reads one coordinate along the line, in each of two families.** The census reads where a point lies along a line edge in two ways, and each site reads the far end in its own family:
  - **Projection family:** `t(p) = (p − a0)·û`. `Span` keeps `far = t(a1)`. The collinear overlap's ends, the gap, `a`'s side of an overlap bound (`bound_vertices`) and the midpoint clip read that coordinate, not `len = |a1 − a0|`.
  - **Carrier family:** a `CarrierSpan` on the line carrier `Curve3::line(p0, û)`. `on_edge_interior_reading`'s span, the boundary meetings' segment, the cell distance (`distance`, read through `Line::param_within`), `Span::extent` (the parallel screen's lever length), the two end-cut lists that `order_cuts` compares against the carrier's parameters, and `b`'s side of an overlap bound (read through `Line::param`) end at the edge's arc length, `len` (`Span::arc`), as on main. In the sentence the orchestrator ruled: "the end parameter of a line carrier evaluated at `p0 + û·s`: its arc length".
  - `edge_vertex_at` takes its far end from its caller's family, so neither caller is read against the other's end.
  - **On this floor the two families part by less than ε.** Over 1.6 million edges drawn in the session box, 100 m to 3.4 km long, `|len − t(p1)|` reached 1.364e-12 m at most (three ulps past 2048 m), just under the least ε. So no verdict tells which family a site reads. The rule is about reading one point as one number, and the rows that see it compare bits (below).
  - **The real fix:** one line carrier whose parameter is its projection coordinate, filed as `work/oneround/a-line-carriers-parameter-and-its-projection-coordinate-part-on-the-rounded-axis.md` (P3), which holds the measurements.
  - **Exception: `b`'s side of an overlap bound.** Where the bound is `b`'s stored end, `ee_bound_backed` (through `bound_vertices`) still reads that end through a point rebuilt on `a`'s axis, as `b`'s carrier parameter against `b`'s arc length, exactly as main does. The two readings part by up to 2.27e-12 m past 2 km (400 000 pairs) and by at most 1.364e-12 below it, so at the least ε a pair past 2 km can escalate `CensusRead::BoundEnd`. It never reads apart. The fix needs the bound to carry its stored point, and is filed as `work/oneround/an-overlaps-bound-carries-the-stored-point-it-was-read-from.md` (P2).
  - `len` is also kept where it is used as a length:
    - the wedge's arm;
    - pierce placement `t·len`, a fraction of the length, also in `pierce_fuzz`;
    - `ee_lines_closest`'s shared-key reaches, which are distances from the ends;
    - `segment_fuzz`'s fraction·len.
- **Pierce** (main's charged placement over a box gives way, see "On the floor and main" below): `pierce_span` reads the lever as the chord's own dot `ℓ = (p₀ − p₁)·n` through the magnitude door (`CensusRead::PierceLever`), and reads the fraction `r₀/ℓ` only on its definite arm. `pierce_inside` reads the face once, at `p₀ + d̂·(t·len)`. Removed: `PierceSpan`, `residual_charge`, `span_clear_as`, `span_reach`, `Member`, `reported_rung`, and the variants `CensusRead::{PierceLeverStraddle, PierceSpan, PierceSpanStraddle, PiercePlace, PierceStraddle, PierceHeight, PierceHeightStraddle, PierceCurveClear}`. Why this is sound is stated in `pierce_span`'s doc. The placed point stands off the plane by no more than the residuals' rounding. Read `In`, the edge is within that rounding of the face. Read `Out` while the real crossing is `In`, the edge passes the boundary within it, which is the edge–edge pass's contact. At `Interval` the point is a box and `contain` answers for the whole box or refuses.
- **`validate`'s lines-meet** (`gaps_apart`, the overlap in `lines_meet`) decides `along.extent()` plainly. `SPAN_OVERLAP_SUBJECT` is removed.
- **Profile seg keeps main's reading and its accounting.** `profile` rejects nothing outside the session box (`crates/profile/src/lib.rs:123`), so the re-posing's premise, coordinates bounded by the box, does not hold there. The re-posing therefore reaches only the readings whose inputs the box bounds. `gaps_apart`, `touches_only_near_the_shared_end` and `collinear_overlap` read through a local `on_one_line_charged`: the three-argument reading plus main's charge, `rounding_charge(|a1−a0| + |b0−a0| + |b1−a0|)`, in main's term order, behind a `bare-rounding: re-pose` marker. They decide `apart − noise` and `extent ∓ noise` as main did, with `gate::straddle` restored. Main's ranges (to 2·10⁵ m) are back on their rows, along with the three witnesses (`a_collinear_pair_a_hair_inside_the_band_edge_escalates`, `a_shared_end_touch_is_read_only_past_the_overlaps_charge`, `a_straight_continuation_straddling_its_overlaps_charge_still_escalates`). `line_line`'s doc now says that check 9 decides its gap plainly over box-bounded points, and that profile reads past the charge.
- **`BooleanDecision::LineSpanPrecision`** and `CensusDecision::SpanOverlap` are gone, since nothing else reached them.
- **curve_pair router** (`geom-brep/src/curve_pair/pose.rs`): it keeps its charge locally. That narrowing was agreed with the orchestrator. The charge moved from geom-core into this file behind its existing `bare-rounding: re-pose` marker, and its sum is in main's order, `((P + n₁) + n₂) + n₃`, so its value is main's bit for bit. PR 9015 (U4, line-foot) landed first, at 01aaf811fc. Its diff to `pose.rs` touches none of `route`, `line_line`, `line_conic` or `OnOneLine`, so it doesn't retire the term, and this PR merged it in without conflict. Retiring the local term is U4's.

## One stored point, one coordinate (M3)

Two spans meeting at one stored coordinate with no shared key (`b0 = a1` as stored) read that point as two numbers on main: `a`'s far end as `len = |a1 − a0|`, and `b0` as `t0 = (b0 − a0)·û`. Their difference is read as the overlap. On main's floor before PR 9580 the two passed ε past 512 m, and the pair escalated where it should read a touch. On this floor they stay under ε, so the class no longer reaches a verdict. With `far = t(a1)` the two are one number, to the bit: `census::edge_pairs_as_segments::spans_touching_at_one_coordinate_read_a_touch` draws 300 m to 3.4 km at the least band, and checks the touch, the order `Equal` and the equal bits.

## Sites as found, and what was done (sweep)

Pattern: `rounding_charge|span_charge|charged_cmp|residual_charge|span_reach|produced|on_one_line|OnOneLine|noise` over `crates/{geom-core,topo,profile,geom-brep}/src`, then every reader of `OnOneLine`. A grep can't see a charge spelled without these names, such as a hand ulp count, so I also read every `one_line` caller by hand.

| site | disposition |
| --- | --- |
| `one_line` `on_one_line!` noise, `overlap`, `gap` | gone |
| census `span_charge`, `charged_cmp`, `one_point`, `Span::produced/stored` | gone |
| census `projected_overlap`, `span_cmp`, `collinear_overlap` | plain |
| census `Stretch::closest` `less` | gone with `Stretch` |
| census `pierce_span` / `residual_charge` / `span_reach` / `span_clear_as` | re-posed / gone |
| census `gap_from_ends`, `reach_from_end` | **kept charged as on main** (the orchestrator's ruling, option (a)): they fit no floor. Filed `work/oneround/a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm.md` (P2, design), which states the bound, why reading past the pose as exact is unsound here, the pole clause's reach, and options (a), (b) and (c). U5's item, which handed these two to this unit, is corrected to say they are not re-posed. |
| validate `gaps_apart`, `lines_meet` overlap | plain |
| profile `gaps_apart`, `touches_only_near_the_shared_end`, `collinear_overlap` | **kept charged as on main** (profile bounds no coordinate by the box), through the local `on_one_line_charged` |
| curve_pair `route` / `line_line` / `line_conic` | charge kept locally (U4) |

`rounding_charge`/`bare-rounding` lines, base → head: `one_line.rs` 4 → 0, `census.rs` 21 → 5 (the two sine quotients), `pose.rs` 15 → 17 (the moved charge), `validate.rs` 0 → 0, `profile/seg.rs` 9 → 10 (its far-centre conic sites, outside this unit, plus the charge moved from one_line).

## Each kept chain's fit

- **`one_line` from `a0`, over the whole box.** The row `the_readings_fit_under_the_admission_floor_to_the_box_diagonal` draws ends anywhere in the ±1000 m box and bins draws by the farthest end's reach, from 0.75 of each bin to all of it: 375, 1500, 2000, 2500 and 3464.2 m, 20 000 per bin (slow set, 4.3 s). It reads each `f64` value two ways. Against the **exact** value of the same formula over the same `f64` inputs (`geom_core::exact::Dyadic`), the worst error by bin is 0.008 / 0.038 / 0.051 / 0.052 / **0.078** of the floor. Against the **`Interval`** enclosure of the same formula, the worst distance to an end is 0.032 / 0.148 / 0.185 / 0.222 / **0.296** of it. That figure is the enclosure's own outward rounding, not the reading's error, so the row checks the enclosure only for containment and holds the floor against the exact value. That exact value takes the rounded axis as given: `û` is a unit to about `2u`, which scales every coordinate along it by as much, `2u·D` at the diagonal, a sixteenth of the floor on top of that. A common scale moves no gap near zero. The Interval measure is the family criterion the floor is stated against. The row asserts `ADMISSION_FLOOR`. The projection read from the origin of space also fits the floor inside the box (0.035 of it in the 375 m bin, against 0.008), so this row cannot tell the two apart. `each_projection_is_read_from_the_first_spans_start` and census's new `the_overlap_is_read_from_the_first_spans_start` pin the anchor.
- Pierce residuals, lever and placed point, with the origin up to 1 km off: within the floor (`the_pierces_readings_fit_under_the_admission_floor`, `the_worst_residual_drawn_fits_under_the_admission_floor`).
- `gap_from_ends`/`reach_from_end`: their error is about `u·|e|/s`, roughly 1.5e-5 m for a 1 m pair at the least ε, so they fit no floor. Reading them at `Interval` from `f64` inputs needs a `T: CertifiedBounds` lift across every census instantiation, which is past this unit. They are filed, not padded.

## Tests and named mutants (each shown red locally)

| mutant | red row |
| --- | --- |
| `span_reach`'s world-origin term restored | moot, because `span_reach` is deleted. Its substitute, one_line read from the origin of space (`p·û − a0·û`), reds `one_line::each_projection_is_read_from_the_first_spans_start` |
| pierce fraction read on the indefinite arm (Zero arm; Err arm) | `pierce_fuzz::the_crossing_is_placed_only_on_the_levers_definite_arm` (both arms, separately) |
| `on_one_line!`'s noise restored (a charge off the gap) | `spans_meeting_end_to_end_read_no_overlap_and_no_gap_wherever_they_lie`, `a_point_inside_the_other_span_reads_how_deep_it_lies` |
| `span_charge` restored at `projected_overlap` | `kilometre_spans_read_their_ends_as_they_are`, `ends_that_are_one_point_read_as_one_point` |
| the same charge at `span_cmp` | `kilometre_spans_read_their_ends_as_they_are` (its 1.2e-11 start case) |
| census projections read from `a`'s far end, `len + (b − a1)·û` (the review's mutant 10) | `edge_pairs_as_segments::the_overlap_is_read_from_the_first_spans_start` |
| pierce lever decided by its signed value, `Margin::of(lever)` (mutant 7) | `pierce_fuzz::the_crossing_is_placed_only_on_the_levers_definite_arm`, its negative-lever arm (the magnitude door panics on the negative margin) |
| pierce fraction over the lever's magnitude, `r₀/|ℓ|` (mutant 8) | the same row's negative-lever arm (`t` reads −0.25 for 0.25) |

In census and validate, rows that pinned the charge or the span machinery are deleted or restated in-box; profile's are main's again (above). The grazing-arc and hole rows now read `Interval` strictly. At `f64` they accept a verdict that is right, or one whose placed crossing's exact height is within the floor.

**Ranges.** Rows whose claim reaches the box diagonal draw to it, and a row whose subject lies past the box keeps main's range in a row stating what is true there now. Check 9 and the census read only bodies the finished-body gate has already admitted to the box: a body past it is refused alone, first (`session_box::tests::a_body_past_the_session_box_is_refused_at_the_finished_body_gate`).
- `census::where_the_census_reads_no_comparison_misreads`: every point in the box, half with `a` 1.5–3.1 km long (the pair placed where it fits) and half from 0.1 m to 1 km. Its companion `past_the_box_to_ten_kilometres_no_comparison_misreads` keeps main's range (a0 to 10⁴ m out). About a fifth of the pairs it reads lie past the box, and none is misread: 151 992 read in a 200 000-draw measurement, 0 misread.
- `validate::gap_rows::a_gap_read_apart_is_a_real_gap_across_the_box`: `a` from 1 cm to the diagonal, placed where it fits, every point in the box. Its companion `past_the_box_a_gap_read_apart_may_be_no_real_gap` keeps main's range (10⁶ m out, 3·10⁶ m long): misreads occur there, and each has a point past the box.
- `validate::tests::an_end_touching_the_middle_of_a_square_segment_is_never_read_apart_by_the_gap`: each exact T-junction scaled by a power of two to fit the box, up to the face diagonal. Its companion `past_the_box_a_touching_pair_can_read_apart` keeps main's range (to 2⁴⁰ m): touching pairs read apart there, each with a point past the box.
- profile's rows are back at main's ranges (above).
- The past-the-box misreads (gap rows, T-junction) are pinned as true and are not defects. topo validates only bodies that are inside the box, and a body past it is refused at the gate first. profile, which bounds nothing, keeps main's charge instead.

## Verdicts that move

Measured before the floor came in, against the main of the day, with each named census decision counted per test (a tap in the funnel, not committed): `topo` fast and slow sets at the default ε and 1e-6. The counts were that floor's and are not repeated here.

- **One row, in band:** `census::edge_pairs_as_segments::an_overlap_in_band_is_read_in_band`, now `an_overlap_in_band_reads_the_bands_zero`, at the same bits. A ~1.2 km pair, read in a band of 1e-12, really overlaps by 1.1534e-12 m, which lies in `(ε, Kε]`. It escalated `CensusRead::EdgesOverlap`, and with `far = t(a1)` it reads the band's Zero. In the band, Zero is as sound as escalating.
- No deterministic Boolean row escalates more. An escalation count rose only in rows this PR rewrote and in seed-drawn fuzz rows.
- A seed-drawn `geom-brep` red met on the way (`curve_face::composite::window_rows::random_near_passes_…`, at 1e-6) replays identically on main and is filed as `work/sectarms/a-zero-band-sample-just-past-the-span-start-lies-in-no-composite-window.md`.

- **One pose builds that escalated:** at the least ε, `A ∪ B` of the steep ellipse's band-apart partners (`crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`, `k = 60`) stopped on `CensusRead::PierceCurveClear`, which this PR removes with the span it was asked about. Every op at both `k` now reads sound there and at 1e-9, so the least-ε pin is off. The 1e-6 pin, on the volume's pad, stays.

**Newly refusing classes: none found.**

- **Kilometre spans** now read uncharged. Two collinear 1.5 km edges read their overlap with no escalation in bands of 1e-12 (under the least ε) and 1e-9, as does an overlap of 1.2e-11 m and a start 1.2e-11 m inside the other's (`kilometre_spans_read_their_ends_as_they_are`). On main these were charged.
- **A grazing edge within Kε of a boundary** now places a crossing, where main refuses many such poses at `f64`; at `Interval` it refuses fewer than main. One `f64` pose read wrong, with its placed crossing about 3e-15 off the plane, so it is within the floor.

## Rows filed or closed

- Filed: `work/oneround/a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm.md` (P2, M, `design: true`, parent `site-rounding-charges-owed-a-re-posing`). U5's unit row is corrected in passing: the census called these two rows "unsure", and they are not re-posed.
- CENSUSREAD's `the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary` is narrowed to its `Interval` half, with the probe numbers above. Its merged-in residual-sign half is closed under the PR 8299 ruling and the fit row.

## The rows on the two families, and what each guards

| row | guards |
| --- | --- |
| `spans_touching_at_one_coordinate_read_a_touch` | the span's far end is `t(p1)`: red with `len` there, by its bits |
| `a_spans_overlap_with_itself_is_its_own_span` | the overlap's clip is `[0, t(p1)]`: red with `len`, by its bits |
| `an_overlap_in_band_reads_the_bands_zero` | the same end, in a band of 1e-12: red with `len` |
| `a_bound_at_bs_stored_end_reads_its_vertex_or_escalates` | a bound at `b`'s end is a vertex or an escalation, never silently none |
| `a_bound_at_as_far_end_reads_its_vertex`, `a_cut_at_an_edges_end_reads_its_vertex` | the verdict at the least band only. With the other family's end they stay green on this floor and were red before the floor rose, at bands no session can now ask for. A slow row that drew 300 kilometre pairs for the carrier family's end is deleted for the same reason: it read all 300 with either end |

## On the floor and main

PR 9580's floor is on main (`224ed798a4`), and this branch is merged with main past it. What the merges had to settle:

- **The line router's screens.** Main reworked `curve_pair/pose.rs`'s router into `screened`, `screen_pad`, `beside` and `held_off`, which read the charge off `OnOneLine::noise`. That field goes here, so the four take the router's local `noise` beside the overlap: the pad is `noise + 2e`, the gap `apart − noise`, and the overlap's length `extent − noise`, which is what `overlap().lower_end()` computed. The values are main's.
- **The shared run is one question.** Main made `collinear_overlap` a question of the reader door (`CensusRead::EdgesShareRun`), answered with whose ends bound the run. That stands, over this PR's plain readings: `projected_overlap` hands back the run's two bounds and whose they are, and no charge picks how the ends are compared. Main's `readers_in_turn_review_rows::a_long_bars_census_records_alike_over_a_box_that_reads_it_charged` goes, since what it held (one body read charged over a box and uncharged at a member) can no longer happen; the rest of that file stays.
- **Census pierce.** Main reworked the edge–face pierce placement this PR removes the charge from. It now holds its enclosure as a `Rounded` (`PierceSpan::{ends, width}`), reads the clearance of a span a rounding long over a box (`span_clear_as` on `Stretch`/`Along`), and re-shaped `projected_overlap` to take `a`'s held length. All of these build on the charge, so they go here: the uncharged placement and `pierce_inside`'s one containment read stand. `span_clear_as`'s row `a_rounding_long_spans_clearance_over_a_box_is_decided` and its roster entry go with it. Main's two box fuzz rows stay (`pierce_fuzz::over_boxes`). The crossing row is unchanged. The overlap row now reads a `span_along` (a start, a given direction and a held length) where it read a `Stretch`, with its truth measured from the span's start. Both pass at `Interval` and `Sym<Interval>`.
- **The span's two families keep their place.** Main's `Span::along` held the length so that it is never read back out of the two ends. Here `Span::arc` is that held length (the carrier family), and `Span::far` is `t(p1)` read from the ends, as this PR's rule says. `Span::extent` takes main's form, read on the line through the origin, over `(0, arc)`.
- **The overlap's clip.** Main split the midpoint into `ee_overlap_span`, `span_ends` and `span_mid`. They keep that shape, and the clip takes `a`'s span in the projection coordinate, `[0, t(p1)]`, with `on_one_line`'s slack argument gone.
- **The floor, read again.** `ADMISSION_FLOOR` is `32·u·D` here, so the one_line fit row's doc and `the_worst_residual_drawn_fits_under_the_admission_floor`'s are re-stated against it. `span_charge`'s `disallowed_methods` scope goes with it, and so does census's pin in `scripts/gates/system-libm-scopes.counts`.
- **Decision names are enum variants on main.** The variants of the rows this PR removes go from `CensusRead`, with their subjects in `boolean/mod.rs` and their mentions in two tests' lists.

## Verified locally

**On the merges with main.** Main moved while this landed, so the checks sit on several heads:

- `cb222e915e`: this PR's own rows and the files the merges conflicted in, slow ones included and all of `curve_pair` with them (1,149): 1,148 pass at 1e-9, 1,147 at 1e-6 and 1,148 at the least ε. The two reds are main's: `offer_rows::every_withdrawn_tolerance_stays_withdrawn` at every ε (`work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`), and the box-crossing fuzz at 1e-6 (below).
- `f43d6262b8`, a later merge: the workspace compiles, clippy with `-D warnings` passes on the libraries of the four crates edited, and at 1e-9 all of `curve_pair` and `one_line`, and the census's pierce, edge-pair, carrier-record and gap rows pass (519 of 519). The heads after it are further merges of main; on the last one the workspace compiles with every target, and the rows of the files that conflicted ran at 1e-9.
- The gates pass but for two, `breakpoints-by-hand` and `knots-f64-interim`, both red on `crates/topo/src/clearance/part_distance.rs`, which this PR does not touch (`work/green/main-red-the-breakpoints-gate-finds-part-distances-knots-collected-by-hand.md`). The whole set was run on `6296c8e3a4`. `system-libm-calls` was red there too, on main's `region.rs`, and passes on `f43d6262b8`.

**Before it, on the merge with the floor's branch.** The full sets ran here and not again on main's merge.

On `c129499557`, over `topo`, `geom-core`, `profile`, `geom-brep` and `sweep`. The least ε is 1.37e-12. The slow runs take the slow and fast rows of the test files that read what changed here (968 rows).

| ε | fast set | slow run |
| --- | --- | --- |
| 1e-9 | 15,053 of 15,053 | 966 of 968 |
| 1e-6 | 15,053 of 15,053 | 960 of 968 |
| least | 15,051 of 15,053 | 965 of 968 |

`cargo fmt --check`, `work.py lint`, the gates against the floor's branch, and clippy with `-D warnings` on the five crates pass.

**None of the reds comes from this PR.** Those marked *floor alone* were run on the floor's head `44813f8f4d` without this PR and are red there with the same readings. The others are main's by their tracker rows.

| red | at | whose |
| --- | --- | --- |
| `raw_door_census::no_production_source_writes_a_vertex_table` | every ε | main's: `work/green/main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support.md` |
| `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` | every ε | main's: `work/green/main-red-the-flagged-census-reads-a-call-in-profiles-shape-rs-as-a-door.md` |
| `pierce_fuzz::over_boxes::a_boxs_crossing_answer_is_every_members` | 1e-6 | main's: `work/green/a-boxs-crossing-fuzz-builds-prisms-thinner-than-the-runs-band.md` |
| `three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order` | 1e-6 | main's: `work/green/main-red-a-prism-moved-off-the-line-builds-no-vertex-at-meet-at-1e-6.md` |
| `spline_subtract_intersect_census::a_slab_through_the_lofted_cylinders_wall`, four rows | 1e-6 | *floor alone*, and main's: `work/quad/main-red-the-lofted-cylinder-slab-rows-are-wider-than-their-band-at-1e-6.md` (on main, not in this merge yet) |
| `contact::tests::a_cover_records_the_piece_closest_to_the_band` | least | *floor alone*; main has since fixed it (PR 10421) |
| `contact::tests::the_cause_quotes_the_reading_left_open_at_either_sign` | least | *floor alone*: it expects the advice to tighten the tolerance |
| `shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row` | least | *floor alone*: 30 cells certify where 29 are pinned |

On `0cb6ea89e9`, which merges the floor's `cf271f6077` (test and text only): `near_circular_sections`, the test file that merge touched, passes 11 of 11 at the three ε; `editor-core`'s `gap_reads_a_cell_against_a_round_face` passes 4 of 4 at 1e-9; and fmt, `work.py lint`, the gates and `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` pass. The sets above were not run again on it. They include `a_line_carriers_span_ends_at_its_arc_length`, deleted since.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs7FK5SuHgUKmyfsvTZ
