# R2's report: PR 9245 at `356f46240953efb27e6388c458946caacd639b32`

Received 2026-12-14T11:13:21Z from `session_013mPGJ3LUtWQTmuohPpcMgd`, copied verbatim below.

---

# Review r2: PR 9245 at 356f46240 (an admitted fit is a pcurve arm of its own)

**Verdict: NOT-MERGEABLE-AS-IS.** The PR causes five red rows on hosted CI (1). A definite joint gap at a fit now reads "not yet" (2). Two census dispositions are not what the code does (3, 5).

Rows branch: `scalar/review-admitted-fit-r2` @ 25d8a0e85, `crates/topo/src/pcurves/r2_probes.rs`. Three of its probes are red at this head (they are findings) and two are measurements.

## Findings

1. **MAJOR, DEMONSTRATED. Five rows the PR turns red, none of them on main.** Hosted run 49262186614 (both jobs failed), and the same result in my local slow-set run:
   - sweep `m8_4_intersection_iso::an_interior_column_intersection_mints_a_general_image` and `::a_degree_two_widening_measures_against_the_oracle`.
   - sweep `r1_p2_probes::r1_general_image_is_the_measured_column_among_many` and `::r1_general_image_is_operand_order_blind`.
   - Why those four: each still asserts `Pcurve::General`, and the lane now stores `Fitted` (m8_4:524, m8_4:877, r1_p2:288, r1_p2:388). The files are in the diff, and these rows are in the slow set.
   - geom-brep `pcurve_general::a_refused_bending_image_ends_as_the_lanes_gap_at_interval`, red at ε 1e-12 (kernel job). The moved fixture now takes its fit from `general_image(..).expect(..)` (pcurve_general.rs:327). That call escalates at 1e-12 (`Escalated{GeneralLane, pcurve_map_residual}`). No GREEN row covers it.
   - Attributed to main:
     - `shell_general_door` ×2 and `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch` (known GREEN rows).
     - The four sweep rows at 1e-12. Three are `main-red-three-sweep-sliver…`; the lemon's lune is `main-red-a-thin-lemons-lune…` on 60b1bd355.
     - `conic_quadric…radius_1500` is a varying-seed fuzzer draw; its issue is in work/germ.
   - The PR body's "see below" for CI has nothing below it.

2. **MAJOR, DEMONSTRATED. A definite gap at a fit is hidden as the lane's frontier.**
   - `decide_joint_by` (decision.rs:1964–1970) maps every definite spline gap to `PinMiss::FitGap` whenever either image is a fit. It reads no envelope.
   - validate classifies the result as `Refusal::Limit` / "not yet" (validate.rs:4436).
   - Probe `probe_fit_gap_far_past_every_admitted_fit`: a gap of 1.22 on the identity chart, a fit envelope of 3.45e-15 and band zero 1e-9 give `Err(FitGap)`. The PR's own row `a_joint_gap_at_a_fit_is_the_lanes_frontier` pins the same fixture, at prev (0.3, 0) and entry (1, 1).
   - FitGap's text says "another fit its certificate admits could meet it". That is false here: no fit within the band can.
   - The census row said the gap "carries the two rows' envelopes through the chart's sup stretch, or refuses". Only the refusal was built, so a disconnected loop at a fit now validates as not-yet instead of as a defect.

3. **MINOR, DEMONSTRATED. A stored fit's refusal is still relabelled by the label, not by the arm.**
   - `certify_walked` relabels only `ChartImage::Image` (decision.rs:834–839).
   - `derived_pcurve_of` still returns a stored fit as `ChartImage::Stated` (mint.rs:481–487).
   - Probe `probe_a_stored_fits_refusal_keeps_its_term_by_the_label`: one fit, re-checked at a band its envelope exceeds:
     - labelled `Stated`, the refusal is `FittedLimb{HullSupChart}`;
     - labelled `Image`, it is `NoGeneralLane{gap: Image}`.
   - The census row says "refusal relabelled as the lane's gap (`minted_refusal` keys on `Fitted`)". Only a freshly admitted fit is ever `Fitted`, so `minted_refusal`'s `Fitted` arm is reached only by synthetic rows.
   - `pcurve_general:315–327` pairs a stated net's refusal with a different, admitted fit. `fitted_arm_rows::a_fits_refusal_is_the_lanes_gap…` calls `minted_refusal` directly.

4. **MINOR, DEMONSTRATED. Most new fit paths are reached by no body, so their mutants stay green.**
   - Method: I put append-only trip markers on each new fit arm and ran geom-brep, topo, mesh and sweep: 11,606 tests in the `ci` profile, plus 216 slow-set tests from the diff's files.
   - Never reached:
     - `JointElement::lifted`'s `Beside` (no test builds a `Beside`);
     - mesh `trimmed.rs`'s `Fitted` arm;
     - `RowImage::earned`'s fit-again arm (copy-out).
   - Reached only by the unit's synthetic rows:
     - `Trim::place` padding (via `fitted_for_tests`);
     - `classify_seam` (a hand-set `fitted: true`);
     - FitGap.
   - The quad lane's `Fitted` arm is reached once, by a slow row that refuses before it integrates.
   - Split of a fit in a body: reached only by `split_edge_fitted_rows`, which is in the slow set.
   - My mutants, built and run (topo lib and topo::all, mesh and sweep matching quad|props|volume|mass|lift, plus `split_edge_fitted_rows`):
     - **(a)** store the Beside sum as a `General` net (joint.rs:211);
     - **(b)** drop the envelope for fits in `quad_lane` `trimmed_face` (quad_lane.rs:1934).
     - Result: 4191 of 4194 pass, and the three failures are my own probes. Both mutants stay green.

5. **MINOR, BY-INSPECTION. Ring placement reads a fit's boundary at the unpadded band.**
   - `Trim::of` calls `with_rings` → `ring_shift` → `place_in_cover` before it sets `fitted` (spline_trim.rs:1013–1018).
   - `place_in_cover` never pads (spline_trim.rs:1118).
   - `ring_decks` builds its trim with `from_pieces` (`fitted: false`, spline_trim.rs:962).
   - So the deck a ring gets (the ring door, `Body::face_lift`) is decided against the drawn fit alone. Of the three trim doors, only `place` charges.

6. **MINOR, DEMONSTRATED. `MapScalar for Pcurve`'s `unreachable!` can be reached through the public API.**
   - Build `EdgeDescriptionSpec::chart_image(key, stored_fit.clone())`, which its doc invites as "a restriction of an already-certified image".
   - Crossed to `Interval`, it panics at rate.rs:704 (`probe_a_described_fit_crossed_panics`).
   - The door would have refused it typed (`FitStated`).

7. **MINOR, BY-INSPECTION. `mint::computed_foot`'s marker is not discharged.**
   - The marker is still `owed(an-admitted-fit-is-a-pcurve-arm-of-its-own)` (mint.rs:1415).
   - The PR body does not mention it.
   - The gate's CLASS check reds once the row closes.

8. **NOTE, DEMONSTRATED. "General holds only stated nets" and "nothing maps a fit" hold by convention, not by type.**
   - `Pcurve::General(Arc::clone(fit.net()?))` compiles, certifies through `certify_stated_image` as a `General` row, and then takes `translate` and `map_scalar` (probe `…laundered…`).
   - In production, clearance's `row_at_interval` (clearance.rs:5260–5274) turns a fit into a translated `General` as a reading, which DL5.3 allows. The PR's own rows launder the same way (`let stated = General(Arc::clone(fit.net()..))`).
   - `certify_general` is `pub` and takes any caller's net, and nothing censuses its callers. A second door through `admit_net` does red the gate: I added a caller and a `Listed` impl in copy_out.rs, and `from-computed-sites.sh` gave ENTRY ×2.
   - The second compile-fail doctest (pcurve_cache.rs, E0308) pins only that a bare `Arc` is not an `Admits`. It stays compiling-fails if a fit is mapped through `General`.

9. **NOTE, DEMONSTRATED. A Beside sum's rounding is not charged at f64.**
   - `LiftedImage::eval` and `chart_box` (lifted.rs:65, 78) add `by` in f64, as do decision.rs:1949 and clearance's `point` closure (eval at T, then a point lift).
   - Measured over 1..40 periods of 2π: eval-sum rounding up to 1.38e-14, and a box edge up to 6.2e-15 inside the exact translated box.
   - Clearance's allowance is the face's widest envelope (`measured_allowance`, clearance.rs:4128), 3.45e-15 here. The census says "band as allowance plus rounding".
   - Small against any band. At Interval the sums are outward-rounded (row_of, quad `ring`), so those reads are sound.

10. **NOTE.** The `split-child-unchecked` doc (mutants.rs) says the mutant "keeps its parent's certificate". Its body actually reads the fit over its net's whole domain (stated.rs:143).

## Claims
1. **Held, with caveats (8).**
   - `certify_general` is the only maker, and the `admit` key is crate-private (E0603 holds).
   - No persistence path: STEP import makes only iso rows and export writes no pcurve. editor-core replays.
   - `map_scalar` gives `None`.
   - The doctests fail for the reasons they name. The second one would still fail if a fit were mapped through `General`.
2. **Falsified in part (3).** The `Stated` label survives on stored fits and still decides the relabel. `General`'s statedness is by convention (8).
3. **Held in production for stored rows**:
   - rigid motion clones; split calls the stated door per child;
   - a stretch drops a fit (`RowStretch::NotCarried`) and restates a stated net;
   - copy-out gives `None` and fits again;
   - translate, mirror, shift and map_scalar give `None`.
   - Clearance builds a moved `General` as a reading, never stored. A dropped fit is re-fitted only where completion re-derives it (`Owed::Faces`), and I did not exercise that end to end.
4. **Partly falsified.** The sum is taken at each read and never kept. Rounding is uncharged at f64 (9). Every `LiftedRow.pcurve` reader moved. `chart_region:2791` reads `form()` (the stored row), but that is a refusal either way. `spline_trim` recomputes `k·period` instead of reading `by`.
5. **Held by inspection, unpinned (4).** `speed_bound` is read only by the mesher's chord sizing, which decides about the net. The no-lane refusal order runs 1–3 before 4.
6. **Trim and seam:** the pad (band zero) is ≥ the envelope, since check 4 decides envelope < zero in metres (`envelope_verdict`), and the trim decides in metres. But it pads only `place` (5). **Joint gap: falsified (2).**
7. **PR mutants:** fit-held-as-stated reds 4 rows; seam-fit-unpadded and split-child-unchecked red their rows. I did not run fit-gap-as-defect or spline-trim-fit-unpadded. Of mine, (a) and (b) stay green and a second `admit_net` door reds the gate. I did not build skip-a-split-check, because the split path is reached only by the slow `split_edge_fitted_rows`.
8. **Falsified (1).**
   - The moved fixtures left four slow rows asserting `General`, and one 1e-12 row now depends on the lane admitting at 1e-12.
   - The `pcurve_mirror_v` weakening is covered by `nothing_maps_a_fit…`.
   - Python suite: skipped by the CI filter, and pncad-py names none of the touched APIs. Not run.
   - The tour demos are green on CI.
9. **Census incomplete.** Missed:
   - the four slow-row asserts;
   - `ChartImage::Stated` as a reader of the arm;
   - `ring_shift` and `ring_decks` (trim readers);
   - `MapScalar for Pcurve`'s `unreachable!` as reachable;
   - the `if let`/`matches!` and `.net()` sweep: clean except clearance's laundering reading (8).
10. **Falsified (7).**

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. For Q8 I read lifted.rs and fitted_arm_rows (both) whole, not pcurve_cache.rs (20k lines).
- **sure:** Two spellings of "this is a fit". The arm (`Fitted`/`General`) and the label (`ChartImage::Stated`/`Image`) disagree on stored fits, and the label wins at `certify_walked` (decision.rs:834). `Stated`'s doc ("its own term") is now false for a fit. (Q1, Q4)
- **sure:** "A fit read beside its deck element" is written about seven times:
  - lifted.rs eval and chart_box;
  - decision.rs:1949 (re-derives `by` from periods);
  - clearance row_of and row_at_interval;
  - quad_lane:1824;
  - spline_trim:901, which re-derives `k·period` from `row.lift` and ignores the `by` the `LiftedImage` holds.

  A new copy minted by a fix that claims one representation. (Q1)
- **sure:** `certify_general` makes `Fitted` and never `General`, so its name now says the opposite of what it makes. (Q7)
- **likely:** `RowImage { pcurve: Option<_> }` and `stated_pair_image`'s `?` inside `and_then` (copy_out.rs:272) are two spellings of "a fit crosses as nothing". The second silently drops the whole `StatedImage`, with no comment at the reader. (Q1)
- **likely:** `fitted: bool` on `SeamFace::Spline` and `Trim` re-encodes the arm as a flag set by hand at one site (mint.rs:594, spline_trim:1004). Every other `Trim` constructor defaults it to false, which is how ring placement went unpadded. (Q7, Q4)
- **likely:** The pad `band.padded(band.zero())` and its `unreachable!` are written twice (dihedral.rs:957, spline_trim.rs:1106). The third fit reader (the joint gap) takes a different rule, so three readers of one ruling are handled three ways. (Q1)
- **likely:** `LiftedImage::form()` returns the stored row for a `Beside` under a name that reads as "the image". `chart_region`, `spline_trim` and `quad_lane` call it and must remember to add `by`. (Q7)
- **likely:** The census's closing line says nothing-maps holds "by type rather than by a reading type every reader has to learn". `LiftedImage` is that reading type, and the laundering in (8) compiles. (Q5)
- **likely:** `fitted_arm_rows::a_joint_gap_at_a_fit_is_the_lanes_frontier` cannot fail in the direction that matters. Its gap is huge, so it pins the hiding and never asks whether a gap beyond the envelope stays a defect. (Q3)
- **likely:** `pcurve_general`'s bending row pairs one image's refusal with another image's arm (Q3). The same applies to `a_fits_refusal…`, which calls `minted_refusal` with a fabricated `ResidualExceeded`.
- **unsure:** `cover.rs:1791` drops a `Beside` row's step, which "abandons the window". That is a quiet loss of the window for any fit off its sheet, and nothing reaches it. (Q6)
- **unsure:** `JointElement::lifted` returns `None` for a twin met by a fit, which `lift.rs` reports as `PinMiss::Discontinuity`/`LiftGap`. The cause there is "a sphere chart holds no fit", not a discontinuity. (Q2)
- **unsure:** In `decide_plain_joint`, `split_cache` and `turn_element`, `arrived_fit` is hard-coded `false` (site.rs:230, 1237). It is safe only because `image` is checked too. (Q4)

## Executed
- Built the frozen head in /home/user/r2-target.
- The PR's 42 new and moved rows: green.
- `ci`-profile geom-brep, topo, mesh and sweep with trip markers: 11,606 run, 1 red (my probe).
- 216 slow-set tests from the diff's files: 6 red (the 4 in finding 1 and 2 known on main). I stopped two 540-second `a_bending_carrier` rows that had not finished.
- Five probes: three red, two measured.
- PR mutants: fit-held-as-stated, seam-fit-unpadded, split-child-unchecked (all red).
- My mutants (a) and (b), green. The `admit_net` second-door gate mutant, red.
- `from-computed-sites.sh`, clean and mutated.
- Read the CI jobs' logs.

**Not executed:** run-gates.sh, clippy, the demos, the python suite, the eps ladder locally, the full slow set, and the two topo PR mutants. I fetched only the PR body and no PR comments. I glimpsed nothing off-limits.

## Deviations
- The lift's representation is disclosed: it chose `Beside`. That is acceptable, but nothing reaches it (4).
- Undisclosed:
  - the stored-fit relabel (3), contrary to the census;
  - FitGap chosen without the envelope carry (2);
  - the clearance allowance is the envelope, not the band (9);
  - the marker (7).
- None of these is scheduled.
