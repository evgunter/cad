# Fix list: an admitted fit is a pcurve arm of its own (PR 9245, both reviews of `356f46240`)

Both reviews are below, verbatim. R1 and R2 are dispatch-order labels and nothing else. Both say NOT-MERGEABLE-AS-IS, and both hold that the arm itself is sound. Every finding is TAKEN unless an item says otherwise.
- Where an item says "fix", fix it.
- Where it says "fix or file", fix it if it stays inside this unit's readers. Otherwise file a row under `work/scalar/` and write the reason at the site.

Your post-freeze commits `caf2c13d740` and `2f31aef9f62`, and the main merges up to `1d90fc72002`, stand. They are part of this pass's delta, which both reviewers re-read. Build on `1d90fc72002`.

## MAJOR

1. **Rows the unit turned red** (R1 1, R2 1; both demonstrated). Your `2f31aef9f62` retargets the four slow rows CI ran, the step-import pair and the lofted cylinder. Still owed:
   - **`geom-brep::all spline_pair_any_carrier::a_promoted_line_certifies_where_its_spline_did_on_the_same_image`** (`:888`, R1 1) is red at the head and not in your commit. Fix it the same way, with a one-line reason as in your report.
   - **Repeat R1's sweep for the class, not the instance.** Grep every crate's tests (`crates/*/tests`, `#[cfg(test)]` modules, `editor-core`, `demos/`, the python suite's fixtures) for `Pcurve::General` and `General(` read as the lane's row. Run each hit at the head with `--ignore-default-filter` (the slow set by name). Retarget each one the lane now derives. List them in the body.
   - **The lofted cylinder:** narrow `net().is_some()` to `Pcurve::Fitted(_)` and fix its stale doc line, as you offered.
   - **`pcurve_general`'s bending row:** take the relabel's fit at the default band, as you offered, so every (scalar, band) reaches the relabel assertion. Drop the stand-down. If the default band's fit cannot carry the row at `Interval`/1e-12, keep the stand-down and say why in the row.
   - **The PR body's CI section** says "see below" with nothing below
     it. Write what verified the head you push (a hosted run, or a local
     run that covers the gate), and the main reds on it, each with its
     GREEN row.
2. **A definite gap at a fit is hidden as the lane's frontier** (R2 2 MAJOR, demonstrated; R1 5 MINOR, demonstrated by the unit's own row). `decide_joint_by` (`decision.rs:1964-1970`) turns every definite spline gap into `PinMiss::FitGap` whenever either image is a fit, and reads no envelope. So a disconnected loop at a fit validates as "not yet". FitGap's text ("another fit its certificate admits could meet it") is false for a gap of 0.3 or 1.22 against envelopes of 1e-15.
   - **Fix, as the census row said:** the gap is decided against the two rows' envelopes carried to the chart (the chart's sup stretch, or in metres, whichever the reader already decides in).
     - A gap past the envelopes and the band stays `PinMiss::Discontinuity`, a defect.
     - Only a gap within them is `FitGap`, the lane's frontier.
     - Where the envelope cannot be carried, refuse typed with that reason, not as `FitGap`.
   - **Rows:**
     - port R2's `probe_fit_gap_far_past_every_admitted_fit` (gap 1.22) as a row that reads `Discontinuity`;
     - add a row whose gap lies within the envelope and reads `FitGap`;
     - `a_joint_gap_at_a_fit_is_the_lanes_frontier` pins a 0.3 gap as the frontier (R1 style): move it to the within-envelope case.
     - The `fit-gap-as-defect` mutant must red the within-envelope row, and a new mutant ("every gap at a fit is FitGap") must red the far-gap row.
   - Make FitGap's text true of the case that produces it.

## MINOR: correctness

3. **A stored fit is still labelled `Stated`, and the label, not the arm, picks its refusal** (R1 4, R2 3; R2 demonstrated). `derived_pcurve_of` returns a stored fit as `ChartImage::Stated` (`mint.rs:481-487`), and `certify_walked` relabels only `ChartImage::Image` (`decision.rs:834-839`). So the census row's "relabelled as the lane's gap" is not what the code does.
   - **Fix:** the arm decides. Either the label a stored row gets is read off its arm, or `certify_walked` keys on the arm. A stored `Fitted` re-checked at a band its envelope exceeds then ends as the lane's gap, and a stated `General` keeps its own term.
   - `ChartImage::Stated`'s doc must be true of what it holds.
   - Port R2's `probe_a_stored_fits_refusal_keeps_its_term_by_the_label` as a row that pins the arm's answer for both labels.
   - **One spelling of "this is a fit"** (R1 style "three spellings", R2 style "two spellings"; both sure): the arm, the `ChartImage` label, and the hand-set `fitted: bool`s on `SeamFace::Spline` (`mint.rs:594`) and `Trim` (`spline_trim.rs:1004`). After this pass every one of them is derived from the arm at one site, or replaced by reading the arm. A bool set by hand at one constructor and defaulted `false` at the others is how item 5 happened.
   - `Body::stated_pair_image` (`euler.rs:3854`, R1 claim 2; R2 style, `copy_out.rs:272`) hands a stored fit out as a `StatedImage` and drops it silently in one reader. Make it say at the reader what a fit does there, or return the arm.
4. **The seam's padding makes `Smooth` easier at a fit, not harder** (R1 2, demonstrated). `Band::padded` moves the zero threshold out as well as the escalation (`dihedral.rs:949-964`). A fit then reads `Smooth` where the stated read escalates, and two admissible fit points 0.9 zero-thresholds apart read two answers. That contradicts the field's own doc (`dihedral.rs:894-900`, "what every fit the check admits would").
   - **Fix:** at a fit, a verdict is one every admitted fit within the envelope would give. `Smooth` needs the margin to clear the zero threshold less the envelope, `Transverse` needs it past the escalation plus the envelope, and anything between refuses.
   - Port both of R1's seam probes as rows. Add a mutant that reverts to the symmetric pad, and it must red them.
   - The pad helper is written twice (`dihedral.rs:957`, `spline_trim.rs:1106`; R2 style). Give it one home, and check the trim side's use against the same rule. R1 claim 6 holds the trim side sound for `In` and `Out`; say why in one line at the helper.
5. **Ring placement reads a fit's boundary at the unpadded band** (R2 5, by inspection). `Trim::of` → `with_rings` → `ring_shift` → `place_in_cover` runs before `fitted` is set (`spline_trim.rs:1013-1018`). `ring_decks` builds its trim `fitted: false` (`:962`). Of the three trim doors only `place` charges.
   - **Fix:** every trim door charges a fit. Once item 3 derives the fit from the arm, this follows. Pin ring placement at a fit with a row.
6. **`MapScalar for Pcurve`'s `unreachable!` is reachable through the public API** (R2 6, demonstrated: `EdgeDescriptionSpec::chart_image(key, stored_fit)`, crossed to `Interval`, panics at `rate.rs:704`).
   - **Fix:** the description door refuses a fit typed (`CertifyError::FitStated`), or the map refuses typed. No `unreachable!` on a reachable path.
   - Port R2's `probe_a_described_fit_crossed_panics` as a row that reads the typed refusal.
   - Do the same check for each new `unreachable!` R1 lists (`rate.rs:702`, `chord_join.rs:4052`, `decision.rs:2275`). Each is either unreachable by a type, or a typed refusal, with the reason at the site.
   - `CertifyError::FitStated` is raised by no row (R1 3): this row raises it.
7. **`mint::computed_foot`'s marker is not discharged** (R1 6, R2 7; `mint.rs:1415`, `owed(an-admitted-fit-is-a-pcurve-arm-of-its-own)`). As ruled before the build: if this unit does not discharge it, move the marker to the parent `from-computed-claims-a-zero-tangent-at-a-dual` in this pass, so the gate's CLASS check stays green when the row closes. Say which in the body.

## MINOR: pins (R1 3, R2 4; both demonstrated by mutants that stay green)

8. **Every new fit path is reached by a row that goes red under its mutant.** Both reviewers' mutants stay green:
   - R1's seven are in its patch, `review-probes/admitted-fit-r1-mutants.diff` on `scalar/review-admitted-fit-r1`.
   - R2's (a) and (b) are in its report.

   For each path below, build a row through the production door that reaches it. Where no built body reaches it, build a row at the reader and say at the site which body would reach it:
   - **`LiftedImage::Beside`** (`joint.rs:206`, `JointElement::lifted`): no row anywhere, and no slow row reaches its one maker. It needs a fit off its own sheet. If no body reaches it, a row at `Deck::lifted` that pins the sum is not stored as a stated net (R1's and R2's mutant (a)).
   - **`Trim::of` setting `fitted`** through production, not `fitted_for_tests` (R1).
   - **`mint::seam_face` passing the arm** (R1). The PR's row builds the `SeamFace` by hand.
   - **The quad lane's envelope charge** (`quad_lane.rs:1933-1934`; R1, and R2's mutant (b)).
   - **`arrived_fit`** in the walk and tier 3 (`decision.rs:658`, `tier3.rs:492`; R1). Also R2's unsure note that it is hard-coded `false` at `site.rs:230, 1237`: derive it, or say at the site why `false` is right there.
   - **`RowImage::earned`'s fit-again arm** (R1; R2). The copy-out row asserts the `None`. Assert that the target fits its own.
   - **mesh `trimmed.rs`'s `Fitted` arm** (R2).
   - **The fit's arm of clearance's `row_of` and `row_at_interval`** (R1 style, Q3). The fixture rows renamed "stated" cover `General` only.
   - **Split of a fit in a body:** `split_edge_fitted_rows` is the only row, and it is slow (R2). Keep it. If one fast row can reach the split, add it.

   List each path with its row and its mutant in the body.

## NOTE-level, taken as stated

9. **"General holds only stated nets" holds by the gate's census, not by type** (R1 7 and 8, R2 8; both demonstrated). `admit_net` is public. `Pcurve::General(Arc::clone(fit.net()?))` compiles. The two compile-fail doctests on `Pcurve` fail for a reason that survives the guarantee being lost.
   - **Fix the text, not the type:** the `Pcurve` doc and the census row's closing line say the guarantee is held in production by `scripts/gates/from-computed-sites.sh`'s census and by `certify_general` being the one maker, not by the type. Point at geom-core's `admit_net` doctests at a dual as the real pins.
   - Either give the two doctests a failure that the guarantee's loss would change, or say what each pins in one line.
   - **Clearance's laundering** (`clearance.rs:5257-5275`, R1 9, R2 8): a `Pcurve<Interval>::General` made from a fit's moved net, for the pass only. Read the fit through `LiftedImage` (or the net directly, as a reading) rather than minting a `General`, or say at the site why a `General` here is a reading and never stored.
10. **The `Beside` sum's rounding is not charged at `f64`** (R1 11, R2 9; R2 measured 1.38e-14 at 40 periods).
    - **Fix:** one home for "a fit read beside its deck element" (R2 style: about seven copies; R1 style: `spline_trim.rs:902` recomputes `k·period` and ignores `by`). `LiftedImage`'s methods carry the translation and charge its rounding (tracked, as `Piece::shifted` does). Every reader goes through them, `spline_trim` reads `by`, and a missing period is not read as zero.
    - Clearance's allowance (`measured_allowance`, `clearance.rs:4128`) then includes the rounding, as the census says ("band as allowance plus rounding").
11. **`LiftedImage::form()`** returns the stored row under a name that reads as "the image" (R1, R2 style; both likely). Rename it to say it is the stored row (`stored_form`, say), or keep it out of readers' reach once item 10 gives them the methods.
12. **The pad is the reader's band, not the stored value's** (R1 10). DL5.3 says the stored value's band. Fix or file: pad by the band the row was certified at if the row carries it. Otherwise say at the pad's one home (item 4) that every stored row is certified at the run's band, and why.
13. **`certify_general` makes `Fitted`; `certify_stated_image` takes a `Fitted`** (R1 Q5, R2 Q7; both sure).
    - Rename `certify_general` to say it makes the lane's fit. Re-doc `certify_stated_image`.
    - Sweep the old word where it now says the wrong thing: `RowStretch::NotCarried`, `LaneImage::Fitted` behind `minted_general_refusal`, and `IMAGE_LEVER`'s "general image".
    - If a rename touches more than about 60 call sites, keep the name, fix its doc, and say so in the body.

## Docs and style

14. **Stale prose** (R1 style Q4, sure):
    - `mesh/src/trimmed.rs:3050`;
    - `crates/geom-brep/README.md:2037` ("a fitted image refusing typed"). The code moved what it describes, so re-word it with this change. That needs no separate sign-off;
    - delete `mesh/tests/fitted_refusals.rs` if it is now only a header over an empty file;
    - `geom-brep/tests/pcurve_general.rs:4`;
    - `docs/predicate-dimension-audit.md:455` (`certify_fitted`).
15. **Refusal texts that can be untrue:** `FitGap` (item 2); `transform.rs:643` ("a fitted image is on an analytic chart", said for any `ChartMapRefusal::Admitted`). Make each true of every producer.
16. **`JointElement::lifted` returns `None` for a twin met by a fit**, which `lift.rs` reports as `PinMiss::Discontinuity`/`LiftGap` (R2, unsure). Give that case its own cause ("a sphere chart holds no fit"), or say at the site why the existing one is true.
17. **`cover.rs:1791` drops a `Beside` row's step**, which "abandons the window" (R2, unsure). Carry the step, or say at the site why nothing is lost. If nothing reaches it, it goes on item 8's list.
18. **The `split-child-unchecked` mutant's doc** says it keeps the parent's certificate. Its body reads the fit over its net's whole domain (`stated.rs:143`; R2 10). Make the doc say what it does.
19. **The census row** (`work/scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own.md`): after items 2, 3 and 9, every disposition in it is what the code does. Add the readers R2 claim 9 lists as missed: the slow-row asserts, `ChartImage::Stated`, `ring_shift`/`ring_decks`, `MapScalar`'s `unreachable!`, and `Body::stated_pair_image`. R1 style calls the census a list nothing reads. Keep it as the unit's record, and make the body say the gate and the rows hold the guarantee, not the list.
20. **Your duplicate GREEN row** `work/green/main-red-a-thin-lemons-lune-refuses-its-rung-3-limb-at-1e-12.md`: delete it. The row on main is `main-red-a-thin-lemons-lune-refuses-limb-2-at-1e-12-on-60b1bd35595`, and it already carries your clean-main reproduction.

## Report

- Each item above: done, or why not, with the sha that does it.
- Item 1's sweep list: each test, its file, and what changed.
- Item 8's table: path → row → mutant, each red.
- Local results:
  - the fast sets of geom-core, geom-brep, topo, mesh and sweep;
  - the slow set by name for every row item 1's sweep touches;
  - ε 1e-6 and 1e-12 on the unit's rows.
- CI on the pushed head, with each red attributed to its GREEN row or to the unit.

Push when done and green locally. Then report and hold: both reviewers re-read the delta.

---

## R1's report (verbatim)

# Review r1 — PR 9245 at frozen head 356f46240953 (an admitted fit is a pcurve arm of its own)

## Verdict: NOT-MERGEABLE-AS-IS

The arm itself is sound and the five PR mutants red as claimed. But nine rows that pass at main are red at this head, hosted CI concluded `failure` on five of them, and the two representations the unit chose (the `Beside` lift, the `fitted` flags) are unpinned.

## Findings

**1. MAJOR, DEMONSTRATED. Nine rows regress: each asserts the fitted lane's row is `General`, and it is now `Fitted`.** All nine pass at main `60b1bd355` (run there) and fail at the head (run there, clean build).
- In hosted CI run 49262186614 (slow-set job, files the diff edits):
  - `sweep::all m8_4_intersection_iso::an_interior_column_intersection_mints_a_general_image` (`m8_4_intersection_iso.rs:524`) and `::a_degree_two_widening_measures_against_the_oracle` (`:877`);
  - `sweep::all r1_p2_probes::r1_general_image_is_the_measured_column_among_many` (`r1_p2_probes.rs:288`) and `::r1_general_image_is_operand_order_blind` (`:388`).
- In CI's kernel job, ε 1e-12 row: `geom-brep::all pcurve_general::a_refused_bending_image_ends_as_the_lanes_gap_at_interval`. The unit's new fixture (`pcurve_general.rs:325-327`, `general_image(..).expect(..)`) escalates in band at `Interval` (enclosure hi 1.43e-12 against zero 1e-12). It passes at default ε and 1e-6.
- Not run by CI (slow set, files the diff does not touch):
  - `step-import::all an_off_iso_line_on_a_spline_wall_imports_its_general_row::the_tetrahedron_imports_and_its_diagonal_takes_a_general_row` (`:213`) and `::a_jogged_diagonal_keeps_its_general_row` (`:320`);
  - `geom-brep::all spline_pair_any_carrier::a_promoted_line_certifies_where_its_spline_did_on_the_same_image` (`:888`);
  - `sweep::all a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form` (`:44`, `:72`; 6 minutes).
- Reproduce: `cargo nextest run --profile ci --ignore-default-filter -p geom-brep -p sweep -p step-import -E 'test(m8_4_intersection_iso) | test(r1_p2_probes) | test(a_promoted_line_certifies) | test(a_lofted_cylinder_less_a_ball) | test(an_off_iso_line_on_a_spline_wall)'`, and `CAD_TOLERANCE_EPS=1e-12 … -E 'test(a_refused_bending_image_ends_as_the_lanes_gap)'`.
- Class, not instance: I found the four un-run ones by grepping `crates/*/tests` for `Pcurve::General`. The slow sets of editor-core, the demos and the python suite were not run by me or by CI (CI's change filter skipped python, step-export fixtures and viewer).
- The PR body says "Hosted CI is the verification of record: see below" and nothing follows.

**2. MINOR, DEMONSTRATED. The seam's padding makes `Smooth` easier at a fit, not harder** (`dihedral.rs:949-964`). `Band::padded` moves the zero threshold out as well as the escalation.
- Probe `r1_probe_a_fit_reads_smooth_where_the_stated_read_refuses`: a wedge whose levered margin is 1.5 zero thresholds (K = 10) escalates at a stated point and reads `Ok(Smooth)` with `fitted: true`. Holds at default ε, 1e-6 and 1e-12.
- Probe `r1_probe_two_admissible_fit_points_read_two_answers`: a quarter cylinder of radius 1e-2, 1e-3, 1e-4 against the floor, two chart points 0.9 zero thresholds apart in model space, both `fitted: true`: one reads `Smooth`, the other escalates at the arm. So the read is not "what every fit the check admits would" (the field's doc, `dihedral.rs:894-900`). I found no case of `Smooth` against `Transverse`; by inspection the lower arm bounds that.
- The PR's row and mutant test the transverse side only.

**3. MINOR, DEMONSTRATED. The `Beside` lift has no row anywhere, and the readers' fit flags are set by no row.** Seven mutants in eight files, built together, stay green over the default suite of geom-core, geom-brep, topo, mesh and sweep (13000 passed; baseline 13002 with my two probes):
- `Trim::of` never sets `fitted` (`spline_trim.rs:1004`); the PR's row sets it through `fitted_for_tests`.
- `mint::seam_face` passes `fitted: false` (`mint.rs:594`); the PR's row builds the `SeamFace` by hand.
- `Deck::lifted` stores the sum as a stated net, `Placed(General(net moved))`, in place of `Beside` (`joint.rs:206`): the brief's "store a `Beside` sum".
- The quad lane charges a fit's envelope as zero (`quad_lane.rs:1933`).
- The walk and tier 3 drop `arrived_fit` (`decision.rs:658`, `tier3.rs:492`).
- `RowImage::earned` refuses in place of fitting again (`pcurve_cache.rs`, the `(None, Some(lane))` arm).
- A description may state a fit (`certify.rs:5335` removed; `CertifyError::FitStated` is raised by no row).
- Caveats: default filter only, and combined (the sites are disjoint readers). Patch on my branch.
- A trace on `LiftedImage::Beside`'s one maker printed nothing over 42 slow rows, the seam-crossing loft-less-ball boolean among them. So I could not measure a fit off its own sheet on a real body.

**4. MINOR, BY-INSPECTION. A stored fit still comes back as `ChartImage::Stated`, and the label, not the arm, picks its refusal** (`mint.rs:483`, `decision.rs:838`). The census row for `fitted_door` / `certify_walked` says "refusal relabelled as the lane's gap (`minted_refusal` keys on `Fitted`)". `minted_refusal` does key on `Fitted`, but this site never calls it for a `Stated` image. The defect in the row's Evidence section is as it was.

**5. MINOR, DEMONSTRATED by the unit's own row. Every definite gap at a fit is `FitGap`, whatever its size** (`decision.rs:1969`). `a_joint_gap_at_a_fit_is_the_lanes_frontier` pins a gap of 0.3 on a unit chart (`fitted_arm_rows.rs:122`) as "another fit its certificate admits could meet it", ending "not yet". No fit within a band-sized envelope closes 0.3 m, so the text is untrue of that cause, and a real discontinuity at a fit is no longer reported as one. The census said this reader "carries the two rows' envelopes through the chart's sup stretch, or refuses"; it refuses always.

**6. MINOR, BY-INSPECTION. `mint::computed_foot`'s marker is not discharged** (`mint.rs:1415`, still `owed(an-admitted-fit-is-a-pcurve-arm-of-its-own)`). The diff does not touch it and the body does not mention it.

**7. NOTE, DEMONSTRATED. A second maker of `Fitted` compiles from another crate.** `geom_core::solved::admit_net` (`solved.rs:430`) is public and generic, and its certificate roster is "no seal" by its own doc. Probe `r1_second_door` (geom-brep `tests/`): a fit's net moved by `map_points`, entered through `admit_net` with a local `Listed` type, held as `Pcurve::Fitted`; and a `Fitted` row made through `certify_stated_image` without `certify_general`. What closes this is `scripts/gates/from-computed-sites.sh`'s census over production `src`, not the type. Under `test-support`, `TestCertificate::bounding` does the same with no local type.

**8. NOTE, BY-INSPECTION. The two compile-fail doctests on `Pcurve` cannot go red if the guarantee is lost** (`pcurve_cache.rs:566`, `:579`). Both fail E0308 because a bare `Arc` is not an `Admits`. They would fail the same way if a dual's `Admits` gained values or a public map of a fit were added. geom-core's doctests on `admit_net` at a dual are the real pins.

**9. NOTE, BY-INSPECTION. Clearance makes a `Pcurve<Interval>::General` from a fit's net moved by `map_points`** (`clearance.rs:5257-5275`). It lives for the pass only and the body discloses it, but inside `injective` a `General` is then not a stated net.

**10. NOTE, BY-INSPECTION. The pad is the reader's band, not the stored value's** (`spline_trim.rs:1107`, `dihedral.rs:958`). DL5.3 says the stored value's band. They agree while every row is certified at the run's band; `derived_pcurve_of`'s doc (`mint.rs:434`) says a stored row's band may not be the caller's. I found no production band that differs.

**11. NOTE, BY-INSPECTION. At `f64` the translation sum's rounding is charged by spline_trim alone** (`Piece::shifted`'s tracked arithmetic). `LiftedImage::eval` and `chart_box` (`lifted.rs:66-86`, documented "conservative") and `decide_joint_by` (`decision.rs:1946-1951`) add round-to-nearest with no term. By arithmetic, about 4e-15 at three periods of 2π: under 1% of the zero threshold at ε 1e-12. `Interval` readers enclose it.

## Claims
1. **One maker, no values at a dual: held in production, not by type.** Findings 7 and 8. No `From`/`Clone` across scalars found. Persistence: pcurve rows are never serialized (`editor-core/tests/m5_pr6_pcurve_persistence.rs`; CI's app job is green). STEP import yields `Fitted` through the mint (finding 1's step-import rows show it).
2. **`General` holds only stated nets: falsified in two places.** Finding 9, and finding 4 (the `Stated` label on a stored fit is not gone). `Body::stated_pair_image` (`euler.rs:3854`) also hands a stored fit out as a `StatedImage`; its one reader takes it only for a circle carrier, so nothing rests on it.
3. **Nothing maps a fit: held by inspection.** `translate`, `shift_branch(_v)`, `map_affine`, `mirror_v`, `map_scalar` all refuse (the PR's row passes). A dropped fit reaches the finish through `Owed::Faces`; the step-import jog row would show it but is red on its first assertion (finding 1).
4. **The lift: held by inspection, unpinned.** Every reader of the old `LiftedRow.pcurve` reads `image`; quad_lane, spline_trim, clearance and mesh apply the translation. Finding 3 (no row), finding 11 (rounding).
5. **Re-sorted readers: held by inspection.** Before this unit every production fit was a `General`, so each re-sorted reader gives a fit the arm it already had. `speed_bound` is read by the chord pass alone, which sizes steps along the net and certifies the corner at `δ + ε`. The envelope in `quad_lane` is unpinned (finding 3).
6. **Readers of an admitted fit: partly falsified.** Trim side: sound for `In`/`Out` by inspection (envelope decided ≤ zero by `envelope_verdict`, `pcurve_cache.rs:9179`). Seam: finding 2. Joint gap: finding 5.
7. **Mutants:** the PR's five each red their named rows (built and run one at a time). Mine: finding 3.
8. **What moved: falsified.** Finding 1. Coverage that went: a stated `Fitted` at a dual (now untypable, nothing owed) and `map_points` on a fit (nothing maps one). Attribution at main, run by me:
   - main's own: `shell_general_door` ×2; `lift_agreement_rows`' census (CI only, not run by me); the sweep rows at ε 1e-12, which are four test files in CI, not three (`a_cylinder_split_just_off_its_rim_vertex`, `a_rigid_turn_keeps_a_slivers_volume`, `section_end_poses`, `the_football_revolves`);
   - also main's, and on no list in the brief: `geom-brep curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500_places_its_roots_within_the_zero_band` (CI kernel job, default ε; fails at main with `CAD_FUZZ_SEED=0x7d6cccf9e7067c18`), and `sweep::all review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor` (slow set, "re-pin it").
9. **Census and sweep: one gap.** My sweep for `if let`, `matches!`, `let … else` and `net()` readers over `crates/*/src` found no production reader the census misses beyond `Body::stated_pair_image` (claim 2). The census's "relabelled" row is not what the code does (finding 4).
10. **`computed_foot`: falsified.** Finding 6.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done: `pcurve_cache.rs` and `injective.rs` are tens of thousands of lines; I read `lifted.rs`, `stated.rs`, both `fitted_arm_rows.rs` and the `Pcurve` type's section whole.
- **Three spellings of "this is a fit"** (Q1, sure): the arm, `ChartImage::Stated`/`Certified` (`decision.rs:838`), and two hand-set `fitted: bool`s (`SeamFace::Spline`, `Trim`). The bools are derived from the arm by one line each that nothing pins (finding 3). The label now says "stated" of a stored `Fitted`, which `CertifyError::FitStated` says cannot be.
- **Two spellings of the lift's translation** (Q1, likely): `LiftedImage::Beside.by` (`Period::times`, at `T`) and spline_trim's own `f64::from(k) * p` from `row.lift` and its own periods (`spline_trim.rs:902`), which ignores `by` and treats a missing period as zero where `Deck::lifted` returns `None`.
- **`LiftedImage::form()`** (Q7, likely) hands back the stored row for a `Beside` image, so `form().eval(t)` is silently on the wrong sheet. No caller does it today. The fix mints the reader discipline it was meant to remove.
- **`certify_general` makes `Fitted`; `certify_stated_image` takes a `Fitted`** (Q5, sure). Neither name says what it does now. `RowStretch::NotCarried`, `LaneImage::Fitted` behind `minted_general_refusal`, and `IMAGE_LEVER`'s "general image" carry the old word too.
- **`RowImage { pcurve: None }` and `stated_pair_image … map_scalar(..)?`** (Q1, likely): "a fit crosses as nothing" twice, once as an `Option` field and once as a dropped `StatedImage`. The copy-out row asserts the `None` and not that the target fits its own.
- **Stale prose** (Q4, sure; the docs rotted, the code is right): `mesh/src/trimmed.rs:3050` ("`Fitted` refuses typed on every chart"); `crates/geom-brep/README.md:2037` ("a fitted image refusing typed", a ratified page the unit edited 1100 lines above); `mesh/tests/fitted_refusals.rs:1-13` (a header for two refusal arms that no longer exist, over an empty file); `geom-brep/tests/pcurve_general.rs:4` and `docs/predicate-dimension-audit.md:455` (`certify_fitted`).
- **Refusal texts that can be untrue** (Q5, likely): `FitGap` (finding 5); `transform.rs:643` says "a fitted image is on an analytic chart" for any `ChartMapRefusal::Admitted`.
- **New `unreachable!`s resting on prose** (Q2, unsure): `rate.rs:702` ("a described image is no fit"), `chord_join.rs:4052`, `decision.rs:2275`. Each is true today by a check elsewhere.
- **The census is a hand-written list in a work row** (Q1, sure, the stance's trap): it closes an unguarded-reader gap with a list nothing reads, and one of its rows is already not the code (finding 4).
- **Fixture rows renamed to "stated"** (Q3, unsure): `clearance`'s `a_stated_net_rows_extent_holds_its_net` and `rate_rows` now cover `General` only; the fit's arm of `row_of` and `row_at_interval` has no row.
- **Disclosed deviations** (Q6): closing the trim-side issue is better than the brief. Refusing every joint gap (finding 5) is narrower than the census and has no follow-up row. "Filed: none" stands beside findings 4 and 6.

## Executed
- Read: the brief, both standing briefs, the unit row, the implementer brief, PR 9245's body, `[ev]` 9208 and 9223, DL5.2 and DL5.3, the diff's source hunks, CI run 49262186614's jobs and failing logs.
- Built the head; default-filter suite of geom-core, geom-brep, topo, mesh, sweep: 13002 passed.
- The PR's 13 new rows; again with my probes at ε 1e-6 and 1e-12.
- The PR's five mutants, one build each.
- My seven mutants, one combined build, full default suite.
- Slow-set rows at head and at main, ε 1e-12 rows at main, CI's fuzz seed at main.
- One correction to my own method: my three worktrees shared a target directory and cargo reused one's artifacts for another, which spoiled one probe pass. I re-ran everything after it with every crate source touched, and checked each log's compile lines name the right worktree. Results from before it (baseline, PR mutants, the step-import pair) had clean compile lines.

## Not executed
- The whole slow set (only the slices named above); editor-core, demos, tour, python.
- My mutants under the slow set, or one at a time.
- A fit off its own sheet on a real body: I found no fixture that reaches `Beside`.
- Q8's whole-file read.

## Isolation
I read no `analysis/` branch, no other label's branch, nothing on `scalar/orchestrator`, and no PR comment. Rows: `scalar/review-admitted-fit-r1` (two commits, no trailers): the two seam probes, `r1_second_door.rs`, and `review-probes/admitted-fit-r1-mutants.diff`. Its second commit message says "eight mutants"; it is seven mutants in eight files.

---

## R2's report (verbatim)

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
