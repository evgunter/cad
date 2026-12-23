U9 of the re-posing census (`a-spans-projection-is-read-from-its-own-start-and-charges-nothing`), under Ev's ruling on PR 8299 that nothing at `f64` carries a rounding bound.

It is built on PR 9580's admission floor: `ADMISSION_FLOOR` is `32·u·D` here, and every fit below is read against it.

## What changes

- **`geom_core::one_line`**: main already read each projection from the first span's start, `(p − a0)·û`. What changes here is that the charge built on it goes: `OnOneLine` has no `noise`, and `apart()`/`extent()` are plain values. The four-argument `produced` form and the `overlap()`/`gap()` charged readers are gone. The only world-origin term was census's, in `span_reach`/`Stretch` (below), not one_line's.
- **Census (`topo/src/census.rs`)**: span order (`span_cmp`), the overlap (`projected_overlap`) and `collinear_overlap` read plain values, with one point key still read as one point. Removed: `span_charge`, `charged_cmp`, `one_point`, `Span::{produced, stored}`, the `SPAN_*` consts and `SPAN_PRECISION_RECOURSE`, and with them `pm_census_span_precision`, `pm_census_span_order_charged`, `pm_census_ee_overlap_charged` and `pm_census_span_rounding`. `Stretch` is gone as well, since its only caller was the span clearance, and `Stretch::closest`'s `less` went with it.
- **One stored point reads one coordinate along the line, in each of two families.** The census reads where a point lies along a line edge in two ways, and each site reads the far end in its own family:
  - **Projection family:** `t(p) = (p − a0)·û`. `Span` keeps `far = t(a1)`. The collinear overlap's ends, the gap, `a`'s side of an overlap bound (`bound_vertices`) and the midpoint clip read that coordinate, not `len = |a1 − a0|`.
  - **Carrier family:** a `CarrierSpan` on the line carrier `Curve3::line(p0, û)`. `on_edge_interior_reading`'s span, the boundary meetings' segment, the cell distance (`distance`, read through `Line::param_within`), `Span::extent` (the parallel screen's lever length), the two end-cut lists that `order_cuts` compares against the carrier's parameters, and `b`'s side of an overlap bound (read through `Line::param`) end at the edge's arc length, `len` (`Span::arc`), as on main. In the sentence the orchestrator ruled: "the end parameter of a line carrier evaluated at `p0 + û·s`: its arc length".
  - `edge_vertex_at` takes its far end from its caller's family, so neither caller is read against the other's end.
  - **Measured:** a probe of km edges in a turned face ending on another body's stored corner, at the least band, counting pairs out of 100 that escalate and read no cell (seeds 1 and 2). With `t(p1)` at the two carrier spans it read **55 / 52**; with the arc length, **7 / 2**. At `10⁻¹²` both forms read 0.
  - **The real fix:** one line carrier whose parameter is its projection coordinate, filed as `work/oneround/a-line-carriers-parameter-and-its-projection-coordinate-part-on-the-rounded-axis.md` (P3). The two families part by up to two ulps of the length on the rounded axis. The carrier's own foot parameter `t(p1)/|û|²` does worse than either form (29–30 of 100 at 1.0–1.7 km), so the issue records the measurements and leaves the exact mechanism open.
  - **Exception: `b`'s side of an overlap bound.** Where the bound is `b`'s stored end, `ee_bound_backed` (through `bound_vertices`) still reads that end through a point rebuilt on `a`'s axis, read as `b`'s carrier parameter against `b`'s arc length, exactly as main does. Per 20 000 at the least band, it escalates `pm_census_bound_end` 761 / 6896 / 12 017 times at 300–1000 m / 1–2 km / 2–3.4 km; at `10⁻¹²`, 0 and 40 at 1–2 km and 2–3.4 km (the reviewer's main-form column). It never reads a pair apart. The fix needs the bound to carry its stored point, and it touches `Meeting::Overlap` and its consumers, so it is filed as `work/oneround/an-overlaps-bound-carries-the-stored-point-it-was-read-from.md` (P2).
  - `len` is also kept where it is used as a length:
    - the wedge's arm;
    - pierce placement `t·len`, a fraction of the length, also in `pierce_fuzz`;
    - `ee_lines_closest`'s shared-key reaches, which are distances from the ends;
    - `segment_fuzz`'s fraction·len.
- **Pierce** (main's charged placement over a box gives way, see "On the floor and main" below): `pierce_span` reads the lever as the chord's own dot `ℓ = (p₀ − p₁)·n` through the magnitude door (`pm_census_ef_pierce_lever`), and reads the fraction `r₀/ℓ` only on its definite arm. `pierce_inside` reads the face once, at `p₀ + d̂·(t·len)`. Removed: `PierceSpan`, `residual_charge`, `span_clear_as`, `span_reach`, `Member`, `reported_rung`, and the rows `_span(_straddle)`, `_place`, `_straddle`, `_height(_straddle)` and `_curve_clear`. Why this is sound is stated in `pierce_span`'s doc. The placed point stands off the plane by no more than the residuals' rounding. Read `In`, the edge is within that rounding of the face. Read `Out` while the real crossing is `In`, the edge passes the boundary within it, which is the edge–edge pass's contact. At `Interval` the point is a box and `contain` answers for the whole box or refuses.
- **`validate`'s lines-meet** (`gaps_apart`, the overlap in `lines_meet`) decides `along.extent()` plainly. `SPAN_OVERLAP_SUBJECT` is removed.
- **Profile seg keeps main's reading and its accounting.** `profile` rejects nothing outside the session box (`crates/profile/src/lib.rs:123`), so the re-posing's premise, coordinates bounded by the box, does not hold there. The re-posing therefore reaches only the readings whose inputs the box bounds. `gaps_apart`, `touches_only_near_the_shared_end` and `collinear_overlap` read through a local `on_one_line_charged`: the three-argument reading plus main's charge, `rounding_charge(|a1−a0| + |b0−a0| + |b1−a0|)`, in main's term order, behind a `bare-rounding: re-pose` marker. They decide `apart − noise` and `extent ∓ noise` as main did, with `gate::straddle` restored. Main's ranges (to 2·10⁵ m) are back on their rows, along with the three witnesses (`a_collinear_pair_a_hair_inside_the_band_edge_escalates`, `a_shared_end_touch_is_read_only_past_the_overlaps_charge`, `a_straight_continuation_straddling_its_overlaps_charge_still_escalates`). `line_line`'s doc now says that check 9 decides its gap plainly over box-bounded points, and that profile reads past the charge.
- **`BooleanDecision::LineSpanPrecision`** and `CensusDecision::SpanOverlap` are gone, since nothing else reached them.
- **curve_pair router** (`geom-brep/src/curve_pair/pose.rs`): it keeps its charge locally. That narrowing was agreed with the orchestrator. The charge moved from geom-core into this file behind its existing `bare-rounding: re-pose` marker, and its sum is in main's order, `((P + n₁) + n₂) + n₃`, so its value is main's bit for bit. PR 9015 (U4, line-foot) landed first, at 01aaf811fc. Its diff to `pose.rs` touches none of `route`, `line_line`, `line_conic` or `OnOneLine`, so it doesn't retire the term, and this PR merged it in without conflict. Retiring the local term is U4's.

## A class found and removed: a touch read as an escalation (M3)

Two spans meeting at one stored coordinate with no shared key (`b0 = a1` as stored) escalated `pm_census_ee_overlap` instead of reading Touch. The cause was a binade effect. `a`'s far end was read as `len = |a1 − a0|`, but `b0` as `t0 = (b0 − a0)·û`. These are two roundings of one real number, and their difference is read as the overlap. Past 512 m an ulp is 1.14e-13, so two ulps exceed `ε_min`. Past 2048 m an ulp is 4.5e-13, so two ulps can exceed 1e-12. Measured escalations per 100 000 at `ε_min` before the change:

| reach | escalations |
| --- | --- |
| 300–450 m | 0 |
| 450–600 m | 1963 (shortest 506 m) |
| 600–750 m | 5531 |
| 750–900 m | 9998 |
| 900–1500 m | 7232 per 20 000 |
| 1500–2048 m | 59 373 |
| 2048–2600 m | 48 841 |
| 2600–3200 m | 54 780 |

At 1e-12 there were none up to 2048 m, 13 at 2048–2600 m (shortest 2137 m) and 69 at 2600–3200 m. There were none at 1e-6 or 1e-9. None read as an overlap or as disjoint. With `far = t(a1)`, both ends are the same coordinate, so there are 0 escalations in every bin. The row `census::edge_pairs_as_segments::spans_touching_at_one_coordinate_read_a_touch` pins this: 300 m to the 3464 m diagonal, bins 300–512, 512–1024, 1024–2048 and 2048–3400, at `ε_min` and 1e-12, asserting Touch (`Some(None)`, the order `Equal`) with no escalation.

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

- **`one_line` from `a0`, over the whole box.** The row `the_readings_fit_under_the_admission_floor_to_the_box_diagonal` draws ends anywhere in the ±1000 m box and bins draws by the farthest end's reach, from 0.75 of each bin to all of it: 375, 1500, 2000, 2500 and 3464.2 m, 20 000 per bin (slow set, 4.3 s). It reads each `f64` value two ways. Against the **exact** value of the same formula over the same `f64` inputs (`geom_core::exact::Dyadic`), the worst error by bin is 0.054 / 0.265 / 0.352 / 0.362 / **0.542** of main's floor. Against the **`Interval`** enclosure of the same formula, the worst distance to an end is 0.224 / 1.024 / 1.280 / 1.536 / **2.048** of main's floor. That figure is the enclosure's own outward rounding, not the reading's error, so the row checks the enclosure only for containment and holds the floor against the exact value. By the exact measure the chain fits main's old floor to the diagonal, and the floor this PR is built on, `32·u·D`, with room (0.078 of it). That exact value takes the rounded axis as given: `û` is a unit to about `2u`, which scales every coordinate along it by as much, `2u·D` at the diagonal, a sixteenth of the floor on top of that. A common scale moves no gap near zero. By the Interval measure, the family criterion the floor is stated against, the worst is 0.296 of `32·u·D`. The row asserts `ADMISSION_FLOOR`. The projection read from the origin of space also fits main's floor inside the box (0.240 of it in the 375 m bin, against 0.054), so this row cannot tell the two apart. `each_projection_is_read_from_the_first_spans_start` and census's new `the_overlap_is_read_from_the_first_spans_start` pin the anchor.
- Pierce residuals, lever and placed point, with the origin up to 1 km off: within main's floor (`the_pierces_readings_fit_under_the_admission_floor`, `the_worst_residual_drawn_fits_under_the_admission_floor`).
- `gap_from_ends`/`reach_from_end`: their error is about `u·|e|/s`, roughly 2e-5 m for a 1 m pair at 1e-12, so they fit no floor. Reading them at `Interval` from `f64` inputs needs a `T: CertifiedBounds` lift across every census instantiation, which is past this unit. They are filed, not padded.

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

## Measurement

Base is origin/main 958941424, head is this branch before the last merge. Each named census decision was counted per test, with a measurement-only tap in the funnel (identical in both trees, not committed), in release (`profile.release` keeps debug assertions). ε: the default, 1e-6, and 1.974e-13 (main's `EPS_MIN` ≈ 1.9737e-13, rounded up so the env value is admitted). Fuzz rows draw their own seeds per run, so their tallies carry seed noise.

Tallies `P/N/Z/E`, base → head, `topo` fast and slow sets at the default ε:

| decision | base | head |
| --- | --- | --- |
| `pm_census_ee_overlap` | 130498/8764/62306/1494 | 140019/8079/29306/3057 |
| `pm_census_ee_overlap_charged` | 5456/14/94/642 | gone |
| `pm_census_span_order` | 227239/389489/132187/202 | 249347/399180/78465/59 |
| `pm_census_span_order_charged` | 16192/8096/0/0 | gone |
| `pm_census_span_precision` | 210281/6792/0/0 | gone |
| `pm_census_ef_pierce_lever` | 133679/0/3/32 | 66834/0/5/10 |
| `pm_census_ef_pierce_span`/`_place`/`_height`/`_curve_clear` | 179/0/98172/197, 52/0/52/0, 5/0/762/3, 4/8/0/1 | gone |
| `pm_census_ee_parallel` | …/1704 E | …/978 E |
| `ring_outer_meet_gap` (validate lines-meet) | 162744/420852/11665/6815 | 163868/410457/17791/8691 |
| `ring_outer_meet_end` | 0/0/7330/674 | 0/0/8000/4 |

The head-side rises in `pm_census_ee_overlap` E (+1793) and in `ring_outer_meet_gap` all sit in rows this PR rewrote (`where_the_census_reads_no_comparison_misreads` and `validate::gap_rows::…across_the_box`). Across every other row, an escalation count went up only in seed-drawn fuzz rows: `segment_fuzz`, `boxed_brick_rows`' random rows and `presentation_rows::…at_random`. That gives 10 rows at the default ε, 5 at 1e-6 and 2 at the least ε. No deterministic Boolean row escalates more. `coincident_line_wedges`' pinwheel and `a_decided_overlap_decides_its_pair` escalate less (`span_order` E −64, −92). Z counts fall because ends on one point key no longer reach a decision.

**Verdicts that move: one row, in band.** `census::edge_pairs_as_segments::an_overlap_in_band_is_read_in_band`, now `an_overlap_in_band_reads_the_bands_zero`, at the same bits. This is the review's ~1.2 km pair at 1e-12, a real overlap of 1.1534e-12 m in `(ε, Kε]`. It used to escalate `pm_census_ee_overlap`, and with `far = t(a1)` it reads the band's Zero. A real overlap in `(ε, Kε]` lies in the band, where Zero is as sound as escalating. Main read this pair the same way. Nothing else moved locally on `topo`, `geom-core`, `profile` and `geom-brep` (`--profile ci`). At the default ε, 1e-6 and 1e-12 each run passes 10696 of 10697, apart from main's `enclosure_mints` red. The one exception is a seed-drawn `geom-brep` `curve_face::composite::window_rows::random_near_passes_…` red in the 1e-6 run. It replays identically at main 0f447bee6 and is filed as `work/sectarms/a-zero-band-sample-just-past-the-span-start-lies-in-no-composite-window.md`. A full-workspace build doesn't fit this box's disk, so the hosted run covers the rest.

The tallies above predate the M3 change. Otherwise, before M3:  `topo` results are identical except for the rows this PR added or removed, and `cone_fuzz` (a seed-drawn fixture defect, "the drawn cone bounds no one material", which also failed on base in debug). The same holds at 1e-6 (3 failing in each tree) and at the least ε (head 17, base 18: `section_cert::cone_search` passed on head, a seed-drawn row). The 8 deterministic `topo` reds (the keel slit and coincident wedges' `Budget` refusals, `a_thin_faces_middle…`, `review_cleave_nurbs_lane` ×2, `square_search`, `offer_rows`, plus `cone_fuzz`) fail on base by my own run. `the_fin_crown…::every_poked_crowns…` ran over 40 minutes in both trees and was stopped in both.

**Newly refusing classes: none found.**

- **Km spans at 1e-12** now read. Two collinear 1.5 km edges read their overlap with no escalation at 1e-12 and 1e-9, as does an overlap of 1.2e-11 m and a start 1.2e-11 m inside the other's (`kilometre_spans_read_their_ends_as_they_are`). On main these were charged and escalated past 1.3 km.
- **A grazing edge within Kε of a boundary** now places a crossing. With `probe_grid`, refused of 200 per cell at 1e-12 by origin 3/30/300/1000 m: base f64 refused 55/73/84/99 and head refuses 0/0/0/0. One f64 pose reads wrong on head; its placed crossing stands about 3e-15 off the plane, so it's admitted. Interval goes from 59/77/90/114 to 43/57/82/94. The seeds are unpaired. `probe_notch` reads the same in both.
- **editor-core, step-import, sweep**: not measured locally. Their release build runs out of memory on this 4-core, 15 GB box, and in debug editor-core's 9 206 tests run about 8 h per tree. For these, the hosted run against main's nightly is the differential.

## Rows filed or closed

- Filed: `work/oneround/a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm.md` (P2, M, `design: true`, parent `site-rounding-charges-owed-a-re-posing`). U5's unit row is corrected in passing: the census called these two rows "unsure", and they are not re-posed.
- CENSUSREAD's `the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary` is narrowed to its `Interval` half, with the probe numbers above. Its merged-in residual-sign half is closed under the PR 8299 ruling and the fit row.

## Fix pass 2 (delta read at 2b3ac4a87)

- **D1:** kept as main's behaviour, as ruled. The four lines moved into `bound_vertices` unchanged in what they read. Pinned by `a_bound_at_bs_stored_end_reads_its_vertex_or_escalates` at `ε_min` and `10⁻¹²`, 100 m to 3.4 km: a vertex or an escalation, never a silent "no vertex". The sentence above is narrowed to the projection family's side, with the reviewer's counts, and the provenance change is filed (P2).
- **D2:** `spans_touching_at_one_coordinate_read_a_touch` draws 10 000 more pairs at `10⁻¹²` in each of 2048–2600 m and 2600–3400 m. With `len` put back for `a`'s far end and the `ε_min` legs drawn at `10⁻¹²` instead, it reads red on 5 of 5 seeds. 0.1 s, so it stays in the default set.
- **D3:** the projection family's sites at `t(·)`, each pinned:
  - `a`'s side of a bound: `a_bound_at_as_far_end_reads_its_vertex`, red with `a`'s length there (3 of 3 seeds);
  - the overlap's clip: `a_spans_overlap_with_itself_is_its_own_span` (it was `the_midpoint_of_a_spans_overlap_with_itself_is_its_own` before main split the overlap into its span, ends and middle), red with `len` (3 of 3);
  - the span ends: the pin row (D2) and `an_overlap_in_band_reads_the_bands_zero`.

  The carrier family's sites are main's `len` again, as ruled. `a_line_carriers_span_ends_at_its_arc_length` (slow set, 4.0 s) reads 300 edges at the least band and allows at most 5 escalating pairs. `len` leaves 0 to 4 in 300 (mean 2 over five seeds); `t(p1)` at either carrier span reads red on 7 of 7 seeds. The two end-cut lists have no row of their own: a crossing at the edge's end reads as an end hit, a boundary vertex within `Kε` of the end escalates its own carrier gap first, and in every construction tried `t(p1)` there moved nothing.
- **D4:** one sentence in the floor row's doc and in "Each kept chain's fit": its exact value takes the rounded axis as given, `2u·D` at the diagonal, which fits under the floor beside the measured error.
- **D6:** the stale "rows restated in-box" sentence now excludes profile.
- **Style Q5:** `EdgeGeo::far`'s doc names the two families instead of claiming one coordinate everywhere.

## Fix pass 3 (second delta read at 7f1724af4)

- **E1:** `distance` (census.rs:1584) is a carrier reading (`Line::param_within`), so it now ends at `len`, as on main. `Span::extent` is moved likewise: it is the parallel screen's lever length, read over the line carrier. `Span::at()` is gone, since nothing reads it.
- **E2:** the ef lane's vertex read goes through `cut_vertex` (`edge_vertex_at(e, (s, e.len))`). The new row `a_cut_at_an_edges_end_reads_its_vertex` checks that the end cut, as the cut lists hold it, reads its vertex with nothing pushed, at `ε_min` and `10⁻¹²`, 600 m to 3.4 km. With `t(p1)` there it is red on 3 of 3 seeds.
- **Found while running the D1 row at raised effort.** Fix pass 2 had `b`'s side of the bound read against `t(b1)`, but its reading `Line::param(q)` is the carrier's parameter. At the least band past 2 km, that mixed form read 4 pairs in 200 000 as a definite interior point with nothing pushed. That is an unbacked bound, and so a false `UnrecordedContact`, and it is what the D1 row forbids. Main's form, `len`, read none. `b`'s side is back on main's `len`, which is both the D1 ruling and the carrier family. With it, the D1 row and `a_bound_at_as_far_end_reads_its_vertex` are clean on 12 seeds at 20 000 draws per bin. The D1 counts above are now main's.
- **N1:** "about one in 300" is corrected to 0 to 4 in 300 (mean 2), here and in the issue.
- **N2:** both issues are re-cited against this head.
- **Session ε:** the carrier row builds km prisms at the session's ε, whose planes do not certify below `10⁻¹⁰`, so it stands down there (`test_utils::vacuity::stood_down`).

## On the floor and main

This branch holds PR 9580's floor (`c11e6f26e8`) and main at `7f0c81b154`, merged in that order.

- **Census pierce.** Main reworked the edge–face pierce placement this PR removes the charge from. It now holds its enclosure as a `Rounded` (`PierceSpan::{ends, width}`), reads the clearance of a span a rounding long over a box (`span_clear_as` on `Stretch`/`Along`), and re-shaped `projected_overlap` to take `a`'s held length. All of these build on the charge, so they go here: the uncharged placement and `pierce_inside`'s one containment read stand. `span_clear_as`'s row `a_rounding_long_spans_clearance_over_a_box_is_decided` and its roster entry go with it. Main's two box fuzz rows stay (`pierce_fuzz::over_boxes`). The crossing row is unchanged. The overlap row now reads a `span_along` (a start, a given direction and a held length) where it read a `Stretch`, with its truth measured from the span's start. Both pass at `Interval` and `Sym<Interval>`.
- **The span's two families keep their place.** Main's `Span::along` held the length so that it is never read back out of the two ends. Here `Span::arc` is that held length (the carrier family), and `Span::far` is `t(p1)` read from the ends, as this PR's rule says. `Span::extent` takes main's form, read on the line through the origin, over `(0, arc)`.
- **The overlap's clip.** Main split the midpoint into `ee_overlap_span`, `span_ends` and `span_mid`. They keep that shape, and the clip takes `a`'s span in the projection coordinate, `[0, t(p1)]`, with `on_one_line`'s slack argument gone.
- **The floor, read again.** `ADMISSION_FLOOR` is `32·u·D` here, so the one_line fit row's doc and `the_worst_residual_drawn_fits_under_the_admission_floor`'s are re-stated against it. `span_charge`'s `disallowed_methods` scope goes with it, and so does census's pin in `scripts/gates/system-libm-scopes.counts`.
- **Floor against main** (conflicts this PR's change has no part in):
  - The session box's docs (`topo/src/session_box.rs`, the geom-core README) state both the floor's stored-extent ask and main's support.
  - `a_ball_cut_by_a_plane_is_in_the_box_though_its_ball_pokes_out` asks the tilted cut its stored extent at the least ε, as it asks the square one.
  - The shallow-arc grid pin goes as main's fix did. Its least-ε row is measured here at `(30, 18, 12, 0)`.
  - The windmill story takes main's fix.

## Verified locally on 5f30997abf (code as at 788b1dc155)

Lint: fmt, `work.py lint` and clippy `--all-targets --all-features -D warnings` (topo, geom-core, profile, geom-brep, sweep, viewer) are green. In `scripts/run-gates.sh` against origin/main, every gate passes except three that flag PR 9580's own files: `bracket-mid-by-hand` (`test-utils/src/admission.rs:54`), `cover-kind-match` (`geom/src/stored_extent.rs`) and `reader-door-catches` (`geom-brep/src/session_box.rs`). Rustdoc was not run.

Tests (`--profile ci`):

- **Default ε** (topo, geom-core, profile, geom-brep, sweep): 14592 of 14594 pass. The two reds were mine, and both are fixed:
  - `a_spans_overlap_with_itself_is_its_own_span` compared a `−0.0` start bit for bit;
  - the box overlap row measured its truth from the line's origin.

  Both are then green on 5 seeds each.
- **1e-6** (topo, geom-core, profile, geom-brep): passes but for the same two rows.
- **Least ε** (1.37e-12): 11543 of 11546 pass. The three reds are `profile` `a_thin_loop_is_read_by_its_gaps::{a_loop_whose_coordinates_state_no_area_refuses, arcs_leaving_a_crossing_refuse_whether_or_not_they_reach_the_next, two_arcs_over_one_chord_are_a_loop_by_their_gap}`. They are red the same way on origin/main run at 1.37e-12, so they are main's rows at the floor's least ε.
- **Slow tests of the touched files** (census, pierce, the session box, the shallow-arc grid, the roster):
  - At the default ε, 405 of 406 pass. The red is `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` ("an indirect site not listed: region.rs: one_side_along"). It was red alone on origin/main, and is fixed there by `6e0ab4e207`.
  - At the least ε, 41 of 45 pass. The reds are `session_box_reach::{a_lemon_is_in_the_box_where_its_points_are, a_free_move_of_a_body_reads_the_bodys_own_reach, a_wedge_pole_to_pole_is_in_the_box_though_its_carrier_pokes_out, a_spindle_faces_crest_decides_the_box_to_a_millimetre}`. Each reads `Extent` where main's row wants `Ok`: the floor's stored-extent ask meets main's new rows. This PR touches neither.
- **What main's pierce rework was for** (PR 9898, a round pin's census over a box), at the default ε on `788b1dc155`: `sweep` `a_pins_gate_decides_over_a_box::{a_pin_alone_over_a_box_on_its_radius, a_pin_through_a_cube_over_a_box_on_its_radius_and_height, a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided}` and `editor-core` `gap_reads_a_cell_against_a_round_face::the_analysis_lanes_read_a_round_gap_over_its_radius`, 4 of 4 green.
- **D3's mutant after the restatement:** `len` for `t(p1)` at the overlap's clip reds `a_spans_overlap_with_itself_is_its_own_span` on 3 of 3 seeds.
- Plain `cargo clippy -p <crate> --lib -- -D warnings` for topo, geom-core, profile and geom-brep: green.
- viewer was not run: its one change here is main's own fix.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs7FK5SuHgUKmyfsvTZ
