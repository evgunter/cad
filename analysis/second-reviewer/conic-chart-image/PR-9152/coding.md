<!--
Provenance (added at commit; everything below the rule is the blind coder's final message, verbatim).
- A/B byte: 88, drawn with `od -An -N1 -tu1 /dev/urandom` at 2026-12-14T06:16:58Z. Rule: even -> A = R1, B = R2; odd -> A = R2, B = R1. Byte 88 is even: **A = R1, B = R2**.
- The stripped files were committed and pushed first (c431e553ff, 06:17:39Z), in a commit that does not state the mapping.
- Coder: a fresh cloud session created for this coding (session_013mPGJ5emHCohBnSG6UUr5u, 06:20:36Z, finished 06:23:08Z), given only: A.md, B.md and brief.md at c431e553ff (fetched by their raw URLs), PR-9147's coding.md as a form example, rules 6 and 7 of docs/DUAL-REVIEW-PROTOCOL.md quoted with rule 4 (which 6(e) cites), and the dispatch facts for 6(e). Not given: the mapping, the arm, any model, the log, the adjudication. Its transcript shows one fetch of exactly those four URLs and no other read.
- The assembler's unblinded pre-note (prenote.md) was written at about 06:18Z, before this result was read.
-->

---

# Blind coding: PR 9152 pair (A / B), frozen head d8d7dc3e4e

**Verdicts:** A gave NOT-MERGEABLE-AS-IS with two MAJORs (MAJOR-1, MAJOR-2). A says both have one cause. B gave APPROVE-WITH-FIXES with no MAJOR. B still calls the head "not mergeable as-is", because of its MINOR-1 (a panic) and its MINOR-2 (red hosted CI).

## 1. BILATERAL

| # | Finding | A | B | Execution |
|---|---|---|---|---|
| 1 | **The plane certify door panics.** `PcurveCache::certify` reaches `unreachable!` (`pcurve_cache.rs:310`) through the `_` arm of `run_harmonic_checks` (around `:7446`) when a plane image is not (Along, Along, conic carrier). Two images do it: (Along, Free) on an ellipse, and (Along, Along) on a line carrier at Interval. The panic message ("minted on a plane chart only") is false. Class: code / contract-API (the door promises a typed error). | MINOR-4, plus the Q7 taste note on `stated_coefficients` | MINOR-1, plus S5 (the premise is enforced only for periodic charts) | **A:** executed both cases. Probe `p4` panics at f64. Probe `p7` panics on the line carrier at Interval. **B:** executed the (Along, Free) case with probe `mixed_channels`, which panics on the head and certifies on the base. B's line-carrier case at Interval is by inspection only. B ran it at f64, where check 3 refuses first; A reports the same. |
| 2 | **`Channel::coefficients` derives a centre-held conic's constant at semi-axis rounding** (`:285-288`, `f.at(0) − p`). The base stored that constant exactly. Both name the same two deciding consumers: `closed_bound::read` (`:549`) and `injective::ChartCurve::harmonic` (`:9382`). Class: code. | MINOR-5 | MINOR-3, plus S6 (the door's doc says "held on its arc") | **Both measured the wrong value.** A, probe `p8`: 1.2e-10 at r = 1e6, up to 1.2e-7 at r = 1e9. B, probe `centre_held_constant`: −2.3e-11 at r = 1e6. **Neither measured a verdict effect.** **Framing divergence:** B says the error is within the PR's "rounding level on centre-held" sentence. A says the "no verdict moved" claim is unmeasured for centre-held conics. |
| 3 | **Test rows turn the image into `Free` before testing it.** They call `free_restated()` first, so the closed-door, fuzz and Interval/perturbation rows no longer reach `plane_along_envelope`, nor the `Along` arm of `closed_bound::read`. Class: test-gap. B also puts this as "the fix mints the defect" (tests read the gated door to avoid the new one). | Style Q1/Q3 (sure) | Style S3 (likely), plus NOTE-1's last bullet | Both by inspection, and both list call sites. The sites largely coincide: closed_image_rows, envelope_lemma_fuzz, harmonic_sup_rows, pcurve_cache tests. |
| 4 | **The PR's new rows do not pin the `plane_along_envelope` bound.** Only older rows guard it. Both found that `harmonic_sup_rows::plane_a_radius_offset_reads_once` kills the envelope→0 mutant. Class: test-gap. **Divergence:** A reports a mutant that survives, so the bound is not fully pinned. B concludes the envelope "is guarded, by older rows", and only the new row file is blind to it (S4). | Style Q3 (likely) | NOTE-3 and S4 (sure) | **Both executed mutants** (A: two; B: three). The outcomes are in tension: see C4. |
| 5 | **One image, two spellings (`Along` and `Free`).** Class: code / contract-API (doc). **The two report different instances.** A: on the same plane, an image written as `Free` takes the old arm and gets a different verdict (probe `p5`: at 1e9 `Along` certifies and `Free` gives `ResidualExceeded`), and `Pcurve::free_harmonic` is public. B: the cylinder's axial channel still holds a conic as `Free`, so the `Channel` doc (`:214-218`) is false there. | Style Q1 (sure), executed | Style S1 (sure), inspection | A executed (probe `p5`). B worked by inspection. |
| 6 | **The mesh memo keys `Along` by `jet_at(0)` values** (`mesh/src/memo.rs:1168/1171`), which are computed values rather than stored bytes. Class: code. **The two describe opposite failure directions.** A: two images 1e-8 m apart get the same key (a collision; nil reach today). B, S7: one function can get different keys depending on rounding. B's claim 4 also says "no collision". | NOTE-8 (collision sure, reach unsure) | Style S7 (unsure) | A executed (probe `p6`). B worked by inspection. |
| 7 | **`HeightAlong = ConicPoly` is about 630 B.** It inflates `Channel` and `Pcurve`, and the compact form has no `work/` row (A) or is the right seam for the swap (B). The brief says to judge the design, not the size. Class: code / design. | Style Q6 (likely) | Style S8 (sure), and it underlies MINOR-2 | A by inspection. B is tied to a red CI row (see Unilateral B, MINOR-2). |
| 8 | **The census frame-mint half is red** at `topo/src/region.rs` and `revolved_notch_bodies/rows.rs`, which the PR does not touch. Neither side traced it. Not a PR defect. | Claim 6 (exit 1; "did not trace whether my scoping or inherited") | NOTE-2 ("inherited") | Both ran the same scoped clippy and the census. |
| 9 | **Stale docs say a conic's coordinate is `Free` or derived about its centre.** The sites differ. A: `:591-600`, `ChannelKindMismatch` (`:2852`), `:7357`. B: `:214-218` and the S6 docs. Class: doc-or-claim-only. | Style Q4/Q5 | S1 and S6 | Both by inspection. I coded this as bilateral on theme; see uncertainties. |

**Agreed claim answers (not findings):**
- Claim 1 holds.
- Claim 2 holds for minted rows: 5ε escalates at about 4.999e-9 and 30ε is refused at every size.
- Claim 3's two tables reproduce.
- Claim 4: the only production door reads are `closed_bound.rs:549` and `injective.rs:9382`.
- Claim 5 holds: no `centred_at`, and `stored_point` reads through `data()`.
- No unfulfilled `#[expect]`.
- `map_scalar`, `scaled` and `shifted` look right, by inspection only.
- Neither report discloses a glimpse of the other.

## 2. UNILATERAL A

- **MAJOR-1. Centre-held conics' plane images are refused where the base certifies them** (`plane_along_envelope`, `:6872`; minted at `:12493`).
  - A reads the new envelope at 75–100× the base's, because it charges the jets' first-order rounding at semi-axis scale.
  - In general position, a circle escalates at 1e5 and gets `ResidualExceeded` at 1e6 (ε 1e-9). The base certifies it to 1e6.
  - An axis-aligned circle built exactly in z = 0.5 is refused from 1e7 (ε 1e-9) and from 1e6 (ε 1e-12). The base certifies it at every size.
  - Claim 3's last clause therefore falls. The PR body does not report this.
  - Class: code. **Executed:** probes `c3_centre_held_generic` and `p8_centre_held_envelope`, on head and base, at both ε.
- **MAJOR-2. `pcurve_cache::tests::conic_in_a_plane_chart_is_exact` (`:15862`) is red on the head and green on the base.** The envelope reads 1.04e-14, and the row asserts < 1e-15.
  - The PR says moved pins are re-baselined; this one is not.
  - A says it has the same cause as MAJOR-1.
  - Class: code / test. **Executed:** a red row (nextest: 42 passed, 1 failed).
- **MINOR-3. A degree-two `ConicPoly` in `Channel::Along` certifies at `Interval` with an image 1e-3 m off.** `at`, `rates` and `extent` read only degree one, while `jet_at` reads all degrees. The `HeightAlong` doc says "degree one" and nothing enforces it.
  - No production code mints such a row. A ranks it MINOR because of the planned swap to the compact form.
  - Class: code / contract-API. **Executed:** probe `p3` (`Ok`, envelope 3.3e-14). At f64 the schedule catches it.
  - Claim 2 falls for this hand-built row.
- **MINOR-6. Three re-pointed `#[expect]`s name a row file that does not list them** (`:12465`, `:14073`, `props/curved.rs:3673`), so they are orphaned when the unit closes. Class: doc-or-claim-only (tracker hygiene). By inspection (grep). This contradicts B's claim 6; see C3.
- **MINOR-7. The wiring check in `conic-centre-reads.sh` (`DOORS=`, `:70`) lists only the eight `geom::` doors.** Removing the new `geom_brep::` lines from `clippy.toml` reds nothing. The counts header says "a pin only falls", yet this PR raises three pins. Class: test-gap (gate). By inspection.
- **NOTE-9. The cone test (`a_far_sections…rs:97`) has no negative row.** Class: test-gap. **Executed:** probe `c2` shows the bound is sound (5ε escalates; 30ε and 300ε give `OffSurface`). A's point is that the suite row is missing.
- **NOTE-10.** `…oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` fails on both head and base (a pinned `Debug` string). Inherited, not a PR defect. Executed.
- **Style Q1. Two entries, two rules.** Only `run_harmonic_checks` (`:7370`) refuses `Along` on a non-plane chart. `closed_bound::harmonic_residual` (`:89`) reads it as `Free`, and `chord_join:3775` has a third refusal. Class: code. By inspection (likely). B's S2 shows partial overlap; see uncertainties.
- **Style Q7.** `Debug` of a stored row prints `Along(ConicPoly { .. })` and loses the image's content. Class: code. By inspection (likely).
- **Style Q7.** `anchored::stored_point` (`:14581`) reads the centre through `Curve3::data()`, a route the gate lists as unseen. A says it is harmless today. Class: code. By inspection (unsure). B mentions the same route under claim 5 without raising it.
- **Class note.** A asks the reader to look for other places that rebuild `c + a·cos + b·sin`: the memo and `free_restated`. Not a separate finding.

## 2. UNILATERAL B

- **MINOR-2. Hosted CI is red on d8d7dc3e4.** The python suite job fails on clippy `large_enum_variant` at `step-import/src/build.rs:79` (`Pcurve<f64>` is 1265 B). Class: code (lint). **Executed:** a red CI row, observed. A reports `test (kernel)`, `lint` and `slow set` as *cancelled* and does not mention the python job. That is a different observation, not a contradiction.
- **NOTE-1. Interval coverage.** At an enclosure scalar the arc-held fixture is refused on incidence at a ≥ 1e6, on head and base alike, so this is pre-existing. The PR's tables are f64-only, and no suite row runs `plane_along_envelope` at Interval. Class: test-gap, with a doc-or-claim part (the f64-only "at every size"). **Executed:** an Interval ladder with measured enclosure widths. A lists Interval for arc-held rows as not checked, beyond `p3` and `p7`.
- **Claim 2 aside.** The rounding of `cu·ju + cv·jv − g` (`:6888`) is not charged, the same as the old arm. Class: code. By inspection, unlabelled.
- **Claim 7 brief correction.** "The PR claims nothing about FocalSection" is false: the PR body and the narrowed pcert row assert measured refusal numbers. Class: doc-or-claim-only (a brief correction). By inspection. A also notes numbers written on that row, marks them UNTESTED and holds claim 7, but does not frame this as a brief error.
- **Style S2. Three parallel reader families,** with the Point2/Vec2 packing written out three times plus `chord_join:3773` by hand. Class: code (duplication). By inspection (likely).
- **Style S9.** The periodic row's "no production arc-held ellipse meets a cylinder…" is a measurement-shaped claim with no guard. Class: doc-or-claim-only. Unsure.
- **Style S10.** In `cone_conic_incidence` (`:15078`), `z_min = max(lo, −hi)` changes the magnitude relative to `|w_z| − amp` in the crossing case. Class: code. By inspection, not measured (unsure).

## 3. CONTRADICTIONS

- **C1. Claim 3, last clause ("no other verdict moves except at rounding level on centre-held").**
  - A: FALLS (MAJOR-1), with executed base-vs-head ladders on centre-held circles.
  - B: claim 3 HOLDS "for the named verdicts"; this clause is UNTESTED, and MINOR-3 is offered as the one place a move could come from.
  - Not strictly a contradiction, since B did not test centre-held envelopes. **A carries the only executed evidence.**
- **C2. Is `conic_in_a_plane_chart_is_exact` green on the head?**
  - A: red on head, green on base (executed, nextest 42/1).
  - B never reports the row's status on the head. B lists it as *killing* its single-term mutants M2 and M3, which implies B took it as green at baseline. B's envelope→0 run did not redden it, which fits A's argument: the assert is `< 1e-15`, so a smaller envelope can only help it pass.
  - B's report is therefore consistent with the row being red at head, with B scoring that baseline red as a kill. **A carries the executed baseline.** I could not check this.
- **C3. Claim 6, "every re-pointed `#[expect]` names the right row".**
  - A: FALLS for three, because the named row file does not contain them (grep).
  - B: HOLDS, because the re-pointed reasons name the right rows and every row file exists (checked).
  - Both worked by inspection. B's stated check (the file exists) is weaker than A's (the file lists the item).
- **C4. Mutant outcomes on `plane_along_envelope`.**
  - A dropped `d(2)*bend + d(1)*reach` together. 367 of 368 rows passed, including the harmonic_sup rows. The one failure was MAJOR-2's row, which is red anyway.
  - B dropped the `D′·sin` term alone (M2) and the `D″·(1−cos)` term alone (M3). Each was "killed" by `plane_a_radius_offset_reads_once`, plus the MAJOR-2 row.
  - If the mutants touch the same terms, a single-term drop that reddens a row while the double drop leaves it green is surprising. Both executed. The mutants may differ in form; I cannot check the source. Unresolved.
- **C5. Memo key.**
  - B's claim 4 says the memo's tag 2 has "no collision" (inspection).
  - A's NOTE-8 executed a collision (probe `p6`). Its reachability is nil today.
  - **A carries the executed evidence.**
- **Tension, not a contradiction: claim 2.** A: FALLS for a hand-built degree-two row (MINOR-3). B: "no wrong certificate anywhere". B's runs used minted or translated images only, so the input domains differ.
- **Tension: B MINOR-3 vs A MINOR-5.** B says the constant's error is within the PR's stated rounding-level movement. A treats the same movement as unmeasured and flags the injectivity row's "no verdict moved".
- **Tension: comparison base.** A names "base a3f6d07a0d". B ran its probes on "merge-base 1abf2e3". Their base-side numbers agree (claim 3's tables), so this probably does not matter. It does bear on MAJOR-2's "green on base".
- **Tension: file size.** A says `pcurve_cache.rs` is about 19k lines and cites a line at `:15862`. B says about 16k. Both read the same frozen head. Immaterial.
- **Tension: CI.** A saw cancelled jobs. B saw queued jobs plus a failed python job. The two observed at different times; not a contradiction.

## 4. TALLY (rule 6)

**A's MAJOR-1** (centre-held plane images falsely refused by the new envelope):
- **(a) Pass.** A raised it as MAJOR. B never raised this defect at any severity. B's MINOR-3 concerns a different site (`Channel::coefficients`, the derived constant) and a different consumer path, and A itself keeps the two apart (MAJOR-1 vs MINOR-5). B tested only arc-held fixtures for claim 3, and marks the centre-held clause UNTESTED.
- **(b) Pass.** Class: code. The envelope in `plane_along_envelope` over-charges, and verdicts regress.
- **(c) Counted once.** MAJOR-2 traces to it: A states "same cause", and A's mutant argument confirms the direction.
- **(d) Pass: measured wrong verdicts.** Base and head were run side by side. The decisive case is the axis-aligned circle built exactly in z = 0.5: it is on its plane by construction, so a definite `ResidualExceeded` from 1e6/1e7 is a measured false refusal.
- **(e) Pass.** See FAIR.

**A's MAJOR-2** (a red row on head):
- (a) Pass, since B never reports the row red (see C2). (b) Pass: code / test. (d) Pass: a red row.
- **(c) Folds into MAJOR-1:** one underlying defect.

**B raised no MAJOR.** All B findings fail (a).

**Result: +1 A / +0 B.**

Judgement calls that would change it:
- **Counting MAJOR-2 separately: +2 A / +0 B.** One could treat the un-re-baselined row as a separate process/test defect: the PR body's claim that moved pins were re-baselined. A's own "same cause" argues against this.
- **MAJOR-1 as permitted movement: +1 A / +0 B, still.** If Ev rules that MAJOR-1's movement is allowed under PR 7523 item 3 (centre-built verdicts may move, judged against an oracle), MAJOR-1 is not a defect. MAJOR-2 would then stand alone as a demonstrated red row.
- **If, on top of that, MAJOR-2 is only a missing re-baseline: +0 / +0.** That makes it a doc-or-claim-level chore.
- **Merging MAJOR-1 with A MINOR-5 / B MINOR-3: +1 A / +0 B.** On the view that both are "centre-held conics regress at semi-axis rounding", MAJOR-1 becomes bilateral (B at MINOR) and fails (a). MAJOR-2 would then be the unilateral MAJOR carrying the count.
- **Escalated vs refused.** If only definite refusals count as wrong answers, and escalations as loss of certifying power, MAJOR-1 still passes (d) on the definite `ResidualExceeded` rows.

## FAIR

**FAIR.**
- Identical briefs, one frozen head, dispatched 3 s apart.
- No mid-review messages, no interruption or truncation, no relaxation of method for either side.
- Both reports end with a full verdict, a findings list, claims, style and execution sections.
- Neither discloses a glimpse of the other lane.
- The CI-state difference (cancelled vs queued/failed) reflects when each looked, not a difference in what each was permitted to do.

## 5. Execution shortfalls (as each side reports them)

**A did not run:**
- the full suite (a partial `-p geom-brep` run stopped at 1072 of 3379);
- other crates' tests or their census pins;
- the zero-envelope mutant to completion (stopped at 416 of 692);
- fuzz or sweep rows under the term-drop mutant;
- an end-to-end verdict through the edge certificate's door or `topo::injective` for MINOR-5;
- Interval on arc-held rows beyond `p3` and `p7`;
- a trace of why the census exits 1 on files the PR does not touch.

Also:
- Style Q8 was not done; A gives the line ranges it did read.
- By inspection: `map_scalar`, `scaled` and `shifted`; claims 5 and 7; parts of claim 4 (`cover`, `chord_join`, `quad_lane`, memo).

**B did not run:**
- the full suites;
- a green hosted CI (its jobs were queued);
- a whole-workspace census;
- the 60-digit oracles; B relied on the PR's, with its f64 residuals agreeing at the 1e-14 level;
- the FocalSection numbers;
- `ellipse_pcurve_on_plane`, `require_cone_ellipse` and `run_iso_arc_checks` directly (re-derived algebraically; only the cone ladder was run);
- a measurement of MINOR-3's verdict effect;
- a check that no other verdict moves (claim 3's last clause): UNTESTED;
- the line-carrier (Along, Along) case at Interval (by inspection);
- any centre-held envelope probe.

Also:
- B reports no baseline run of the PR's touched tests on the head (relevant to C2).
- Style Q6 is missing from B's "exercised" list, though S9 is tagged Q6.
- Q8 was partial.
- By inspection: the `polynomial.rs` additions.

## 6. Coding uncertainties

- **MAJOR-1 vs B MINOR-3.** Both are "centre-held conics moved at semi-axis rounding". I coded them as distinct defects (the envelope vs the door's constant) on A's own separation and the different code sites. Merging them changes how the tally is reached, but not the +1 (see §4).
- **MAJOR-1 / MAJOR-2 dedup.** I relied on A's statement of a common cause. I could not check the code.
- **Bilateral 5 (two spellings).** The two report different instances (plane-restated `Free` vs the cylinder axial `Free`). I coded it as one item on the shared Q1 headline. It could instead be two unilaterals (one each way), both by inspection or MINOR-free, so this does not affect the tally.
- **Bilateral 6 (memo).** Same site, but opposite failure directions, and B separately asserts "no collision". I coded it as bilateral with divergence plus contradiction C5.
- **Bilateral 9 (stale docs).** Different doc sites, one theme. It could be split into unilaterals. Doc-only either way.
- **A's "two entries, two rules" vs B's S2 "three reader families".** Both touch `chord_join`'s hand-rolled handling of `Along`. I coded them as separate: inconsistent refusal rules (A) vs duplicated readers (B).
- **B's claim-7 brief correction.** A noticed the numbers on the pcert row but did not call the brief wrong. I coded it as unilateral B.
- **C4 (mutants).** I cannot tell whether A's and B's term-drop mutants are the same edits without the source.
- **Blinding.** Nothing in the four files revealed who A or B is. The only lane-specific details are probe names, a CI job id, and the comparison base SHAs (a3f6d07a0d vs merge-base 1abf2e3). I did not act on them.
