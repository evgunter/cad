# PR 9159 — blind coding

- **Coding byte:** 200, drawn 2026-12-14T11:03:58Z with `od -An -N1 -tu1 /dev/urandom`. Rule: even → A = R1, B = R2; odd → A = R2, B = R1. 200 is even, so **A = R1, B = R2**.
- **Coder:** a fresh local subagent of the orchestrator (general-purpose, on the orchestrator's model, Opus 5.5), given only `A.md`, `B.md`, `brief.md` (as committed in fccf9a8501), rules 4, 6 and 7 of `docs/DUAL-REVIEW-PROTOCOL.md`, and PR-9152's `coding.md` as a form example, with four neutral facts for 6(e). It read nothing else and ran no code. Dispatched about 11:11Z; returned about 11:20Z, before this file's commit at 11:20:34Z (517 s; 151,259 tokens as the harness reports them).
- **The pre-note** (`prenote.md`, 7902697435) was committed before the coder ran.

---

# Blind coding: PR 9159 pair (A / B), frozen head 4f1cd433ea

**Verdicts:** Both reviews gave NOT-MERGEABLE-AS-IS, with two MAJORs each.
- A: M1 (the resolution grows with the part's distance from the origin) and M2 (the two `BUILDS` rows are decided on the last bits). Also four MINORs and six NOTEs.
- B: MAJOR-1 (the resolution regresses against the base on real cylinder sections, both off the origin and on the mirror branch) and MAJOR-2 (`squared_distance` jets under-cover at general phases). Also four MINORs and three NOTEs.
- The headline MAJOR is shared: A M1 = B MAJOR-1. A's other MAJOR is B's MINOR-3. A never raised B's other MAJOR, and A's claim-5 answer contradicts it (C1).

## 1. BILATERAL

| # | Finding | A | B | Execution |
|---|---|---|---|---|
| 1 | **The read-back term grows with \|P\|, the distance from the world origin**, so the resolution is not "at its arc's scale". The location is `readback_length` (`conic.rs:1674` in A, "≈1624" in B) and `carrier_resolution.rs:52,66` (A) / `:52,67-81` (B). Past about 8 radii from the origin, the head charges more than the base, and verdicts that resolved on the base come out unresolved on the head. `section_end_rows::far_held` (`:60`) passes only because its anchor is the origin. The module doc's "the same wherever the part sits" (`carrier_resolution.rs:16`) is false. Class: code (verdicts regress), plus test-gap (the fixture sits at the origin), plus doc. | M1, **MAJOR** (sure) | MAJOR-1, **MAJOR** (sure), plus S4 (first bullet), S5, and brief correction 2 | **Both DEMONSTRATED, base against head.** A, probe `held_resolution_moves_with_the_part`: at x = 1e4 and 100 m, 8.9e-10, unresolved on the head and resolved on the base. B, `resol.rs` on a real `plane_cylinder_section`: at x0 = 10 and tilt 1e-4 the base resolves and the head gives 1.06e-10 / 2.4e-10, unresolved. Both derive the 8-radii crossover. **A only:** the row `the_resolution_reads_the_window_not_the_origin` (`:533`) draws only a circle. **B only:** `far_held` is not "the same arc" as `far_centre`, and no row puts a tilted section off the origin under the gate. |
| 2 | **The anchor's mirror branch, `t = −2θ₀`.** The first term of `offsets` cancels there, so "nothing cancels beside the anchor at any phase" is false, and the mirror branch's resolution gains nothing. Class: doc-or-claim for the wording. Class: code for the resolution consequence. | m1, **MINOR** (sure on the numbers, likely on reach) | MINOR-1, **MINOR** (sure), for the wording. MAJOR-1's second bullet, **MAJOR**, for the resolution: "the `2τ` reach also doubles the charge on the second in-box branch". S4's third bullet (the anchor row's \|t\| ≤ 3.3e-10 excludes the mirror). | **Both DEMONSTRATED against an oracle.** A: 117 `u·(\|p\|+\|p−A\|)` at b/a = 1e-3, θ₀ = 0.45, t = −0.9. B: 372 at b/a = 1e-3 and 1.89 at 0.37. **Both agree the evaluator stays sound:** B gives ≤ 0.4 u·a absolute, inside `2τ`, and A gives "the parameter's own limit". **They diverge on the resolution consequence.** A computes ≈ 59 u·a, "the centre form's 64", which is no gain. B measures a regression on real sections: at x0 = 0 and tilt 1e-4, the base resolves at 7.2e-11 and the head's mirror is unresolved at 1.5e-10. **Severity diverges:** MINOR in A, MAJOR in B (as part of MAJOR-1). See C3. |
| 3 | **The two rows moved to `BUILDS` are decided on the last bits** (`section_end_poses.rs:76-83,179-185`). The "wherever the part sits" row (`:616-653`) cannot catch it. Class: code / test-gap. | M2, **MAJOR** (sure that it is bit-dependent; likely that the honest pin is "either") | MINOR-3, **MINOR** (sure), plus S4's second bullet | **Both DEMONSTRATED by perturbation.** A changes t by 1e-6 relative, which flips the verdicts non-monotonically, and moving z0 flips them to another refusal. B: `d+ulp` and `d·(1+1e-12)` refuse with `Reduce(SliverSection)`, and z0 = 7 gives `SliverVertex`. **The mirror `−d` at ε 1e-12 agrees.** A: `OnPlane` at x0 ≤ 30, and `SectionUnresolved` at 123 and 900. B: `OnPlane` at {0, 1, 30}, and `SectionUnresolved` at 900 and −500. Both say the invariance row reads one x0 (900) at ε 1e-9. **A only (claim-only):** the PR's oracle `ε(1 − t²/2)` is the vertex's distance from the plane, not the quantity the gate decides. **B only:** the mirror's `SectionUnresolved` is "MAJOR-1 reaching a verdict". **Severity diverges:** MAJOR in A, MINOR in B. |
| 4 | **`READBACK_ROUNDINGS = 8` is a fitted charge that a re-posing would remove** (carry the parameter rather than re-read it). This is against the README's "no site charges, pads or estimates rounding". The constant has no guard and no exit, and its tsv disposition (`far-centre`) does not fit. Class: contract-API. | Inside M1's block, as the paragraph "On 7(b)" with its own confidence "likely". Also Q6 (no guard at the site) and claim 7(c). | MINOR-4, **MINOR** (likely), plus S7 (unsure) and claim 7(b)(c) | **The contract point is BY-INSPECTION on both sides.** Both give supporting measurements. A measured round trips up to 16 of the unit, twice the fitted 8, "covered only because the anchor's own term dominates". B: misses reach 0.31 of ρ with the term and 1123× ρ without it, so the term is load-bearing. |
| 5 | **On vertex-anchored ellipses (θ₀ = 0) the `ConicPoly` bounds move, and the PR does not say so.** It names only the running point and the resolution. Class: doc-or-claim-only (the bounds grow, and neither side shows a verdict effect). | m2, **MINOR** (sure) | NOTE-1, **NOTE** (sure) | **Both DEMONSTRATED by a base-vs-head differential.** A: 2.78 M readings on 1 152 conics. B: 121 536 lines. Both find the values bit-identical, signed zeros included. Their growth magnitudes differ (C6). |
| 6 | **Mutants survive on the general-phase code.** Two survivors are shared: `Position::turned` replaced by the identity survives every geom row, and `readback_length → 0` survives the section rows. Both name the same rerun (ε 1e-12, `section_end_poses`). The identity `turned` is untested downstream on both sides. Class: test-gap. | m3, **MINOR** (sure for what ran; 22 of 34 survive in geom) | The Mutants section and claim 5's "Coverage" line, **unlabelled** (no severity given) | **Both DEMONSTRATED (survivors).** A ran more mutants (34 in geom and 7 downstream; 21 more are named as unrun in the addendum). B ran 7, and its kills agree with A's where they overlap: reseam killed by 4, step, hold. |
| 7 | **At `Interval` the anchor is wide where the hold engages.** The step `r·(ŵ·n)·excess/c` carries ξ's width over `c`, and the filed Interval issue does not name it. Class: code (precision) / doc (the issue). | n2, **NOTE** (likely) | MINOR-2, **MINOR** (sure) | **Both measured widths, but neither found a wrong value.** B: "the enclosures are sound … not a regression". A: phase 6e-7 wide held at tilt 1e-5, against 2e-9 unheld. B: 4.7e-10 at c = 1e-5, 4.5e-8 at c = 1e-7, and 1 cm / 3.3 cm with the pivot past the section. A's widths are phase and B's are length, so the numbers cannot be compared. |
| 8 | **Two reaches give two statements of one locus.** Comparisons may then read one section as two. Class: code (latent). | n5, **NOTE** (unsure) | NOTE-2, **NOTE** (unsure, UNTESTED) | **A partly executed.** It shows the two are not `same_content` in 1 628 of 2 028 poses and names the consumers (`edge_join.rs:1471`, `region.rs:711`, `attach.rs:443`, `injective.rs:11288`), but says "No wrong reading shown". **B is BY-INSPECTION.** It says `one_stated_conic` / `one_conic` (`injective.rs:11219,11281`) "then read them as two conics", which is stronger than its evidence (C8). |
| 9 | **The transitional doors have no exit** (`principal_anomaly`, `running_principal_anomaly`, `harmonic_in_parameter`). No `work/` row names them, `clippy.toml` does not list them, and `plane_basis + semi_axes + principal_anomaly(0)` states the centre form uncounted by the census. Class: test-gap (gate) / design. | Style Q6 (sure), plus n6 (a brief correction, NOTE) | Style S3 (sure), plus claim 9 | Both BY-INSPECTION. **A adds:** all seven callers today sit beside a counted `frame()`. |
| 10 | **The θ₀ turn is spelled out several times, and `Position` re-derives what `semi_diameters` states.** Class: code (duplication). | Style Q1, seven spellings (sure) | Style S1, five spellings (sure) | **Both BY-INSPECTION.** A ties the spellings' signs to m3's executed survivors (unpinned where written). **B only:** `pose.rs frame_gap`'s `principal` closure re-spells `semi_axis_vectors`. |

**Agreed claim answers (not findings):**
- **Claim 1 holds** bit for bit on circles and centre-held ellipses, sizes 1e-2 to 1e9. For the resolution, A works by inspection; B reports it identical.
- **Claim 2, values:** bit-identical on vertex-anchored ellipses, with no signed-zero difference. A states that no signed zero reaches a decision.
- **Claim 4:** a re-seam is the identity (A: four mutants killed; B: KILLED by 4). The half turn keeps P(t) bit for bit; A excepts the zeros at t = 0. The quarter turn keeps it to rounding.
- **Claim 6 holds at `f64`** across tilts and radii.
- **Claim 7(a):** the sum is sound. A's worst is ≤ 0.25 and B's is 0.31.
- **Claim 8:**
  - The "either refusal" loosening is honest. A adds that `AXIAL` and `AXIAL_PAST` are "two lists nothing tells apart"; B calls it "weaker".
  - The mesh hash is UNTESTED by both.
- **Claim 9 holds.** A relies on compilation and the hosted lint job. B re-ran the census over six crates (167 reads in 52 files, 47 frame-mints), and every gate passed.
- **geom's fast set:** 716 passed on both sides.
- Neither report discloses a glimpse of the other lane.

## 2. UNILATERAL A

- **MINOR m4. Rows that re-seam an arc-held fixture kept compiling and lost what they varied.**
  - Sites: `carrier_resolution.rs:221`, `cover/tests/held_arc_rows.rs:77,81`, `curve_pair/far_graze_rows.rs:73` (its comment is now false), `conic/door_rows.rs:128,177`, `anchored_resolution.rs:136`, and `conic.rs:2932`.
  - The last two have "seamed near" columns that are identical to "as minted" by construction.
  - Class: test-gap. BY-INSPECTION, sure. B's claim 4 contradicts it (C2).
- **NOTE n1 (a base defect, newly reached).** `ConicPoly::split_second`'s `rest` about an anchor (`polynomial.rs:766`) under-bounds the remainder near t = π.
  - The oracle reads it at 1.6 of `rest` plus the first degree's bound, at θ₀ = 0 too.
  - The zero lane charges it at `curve_face/pose.rs:2036,2120`.
  - Class: code (base). **DEMONSTRATED** (a measured under-bound), sure.
  - On the label: the brief sends base defects to NOTE, so the label follows the brief, although a measured under-bound otherwise fits the brief's MAJOR definition.
  - It may be linked to B's MAJOR-2 (tally call 3).
- **NOTE n3.** With the pivot far past the section (ξ = 50), the anchor is off both surfaces by 50 to 60 `u` of its own size. It inherits `f`'s rounding, as the doc says. Measured; not a defect.
- **NOTE n4.** `half_angle_about`'s error reaches 0.96 of `noise()` at a general phase, against 0.40 at θ₀ = 0. Measured; it is inside the bound, with less room.
- **Style Q7. `ConicPoly`'s general-phase arms are dead.** `held` is now `Centre` or `Arc{(1, 0)}` (`polynomial.rs:90`). Class: code. BY-INSPECTION, sure.
- **Style Q5 and Q4 (doc part). Stale docs:**
  - `polynomial.rs:1-9`;
  - `Position`'s field doc ("unit seam");
  - `chord_join.rs:2109` and `:1519`, plus the doc of `seamed_near`'s caller (claim 4);
  - `step-export/src/writer.rs:359-368`;
  - `step-import/src/on_built.rs:383`;
  - `clippy.toml:29` (it tells a reader of `Conic::frame` to read `u_ref, v_ref`).

  Class: doc-or-claim-only. BY-INSPECTION.
- **Style Q4 (code part).** `topo/boolean/join.rs:7252` pairs the principal anomaly with `eval`, which is right only while that section is centre-held. Class: code (latent). BY-INSPECTION, likely.
- **Style Q3.** `a_point_beside_the_anchor…` reads `derivative_at(0)` only, where the angle sum is exact. Class: test-gap. BY-INSPECTION, sure.
- **Style Q2.** `Conic::readback_length`'s doc reconciles the uncharged centre case in prose. It is filed, so A only records it. Class: doc. BY-INSPECTION.
- **Taste. `MajorFrame::phase` now means two things, depending on placement** (a quarter-turn flag, or a general angle). It has one reader, and `major_first` already replaced its other use. Class: code / design. Unsure. See the uncertainty about B's S2.
- **Claim 8 aside.** `AXIAL` and `AXIAL_PAST` are "two lists nothing tells apart". Class: test-gap. Unlabelled, by inspection.
- **A-only details inside bilateral rows** (not separate defects):
  - row 1: the circle-only row at `:533`;
  - row 3: the PR's oracle is not the quantity the gate decides (claim-only).
- **Claim answers that are not findings:**
  - Claim 8's area bar: A executed it, and removing the hold reds the row, so the widening follows the anchor's enclosure ("a cost, filed"). B left the cause UNTESTED.
  - A reports hosted CI run 49100220523: green on kernel, app and lint; the slow set is red on two rows that are also red on the base. B did not check hosted CI.

## 3. UNILATERAL B

- **MAJOR-2. `Position::squared_distance`'s jets under-cover at general phases, F itself included** (`polynomial.rs:179-236`, the turn; `jet_at`, `:459`).
  - **DEMONSTRATED** against a 50-digit oracle of the stored numbers: 463 of 322 560 jet entries miss their bound, all at b/a = 1e-3, by up to 1.54×.
  - F misses by up to 1.23× at θ₀ ≈ ±π/2, t ≈ ±3.17 (the far minor vertex). F′ and F‴ miss by up to 1.53×.
  - B attributes the part at θ₀ = 0 (F″, 1.5×) to the base, and says the value-level misses at ±π/2 are new.
  - Confidence: likely; "cause not isolated".
  - Class: code / contract (the brief's claim 5 and "Float rounding").
  - A's claim 5 contradicts it (C1). **This is the tally candidate.**
- **NOTE-3.** `pcurve_cache`'s FocalImage (`t0: frame.phase` and the turned `va`/`vb`, `:12756-12766`) is exercised only at θ₀ = 0. Class: test-gap. BY-INSPECTION, unsure.
  - A judged the same reader "right" under claim 4.
  - A lists `MajorFrame::phase`'s sign among its geom survivors (m3), with `major_phase_sign` unrun downstream.
  - This is a partial overlap; see the uncertainties.
- **S6 and brief correction 1.** "No division by the tilt" is true of ξ, not of the step: `tilted_section_anchor`'s doc says it, and then the code divides by `c`.
  - Class: doc-or-claim-only. BY-INSPECTION, likely, supported by MINOR-2's measured widths.
  - A describes the step's `/c` (n2) but never calls the doc or the brief wrong.
- **Style S2.** `semi_v − semi_u` is written twice (`major_frame`, `major_first`). Class: code (duplication). BY-INSPECTION, likely.
- **B-only details inside bilateral rows:**
  - row 1: `far_held` ≠ `far_centre`'s arc, and there is no off-origin tilted row;
  - row 2: the anchor row's \|t\| ≤ 3.3e-10 excludes the mirror;
  - row 10: `pose.rs frame_gap`.
- **Observation, not a finding.** At ε 1e-12 the split band-edge row fails on `t 1e-12 d 1e-9`, which the PR lists as a base red.

## 4. CONTRADICTIONS

- **C1. Claim 5: do the jet bounds hold at general phases?** This is decisive for the tally.
  - A: "**HOLDS.** 1 408 ellipses × 21 polynomials: every jet ≤ 0.35 of its bound (0.27 at θ₀ = 0), no `range_over` or `range_over_turn` escape".
  - B: "463 of 322,560 jet entries miss their bound, all at b/a = 1e-3, by up to 1.54×", "At θ₀ = 0 only F″ misses (1.5×)", and "FALLS for `squared_distance` (MAJOR-2)".
  - A second, related gap: B's "Height jets hold (worst 0.92)" against A's ≤ 0.35 for every jet.
  - Both executed high-precision oracles of the stored numbers (A at 60 digits, B at 50).
  - Sampling could explain part of it. B's misses are sparse (0.14 %) and sit at t ≈ ±3.17 with b/a = 1e-3. A sampled 33 parameters per ellipse, and I cannot tell whether its grid reaches that spot.
  - The θ₀ = 0 part is in base-identical values, so either tree can settle it.
  - **Unresolved; I could not check it.**
- **C2. Claim 4: are the test-fixture re-seams still right now that a re-seam is the identity?**
  - A: "Rows that re-seam an arc-held fixture kept compiling and lost what they varied" (m4, seven sites).
  - B: "HOLDS. Re-seams are identity by code … Readers checked: `chord_join`, `pcurve_cache`, `end_face`, fixtures."
  - B gives no per-fixture detail. The conflict is soft if B's "right" means "still passes" and A's means "still tests what it was written to vary". Both worked by inspection.
- **C3. Tension: the mirror branch's resolution.**
  - A: "The resolution there is `32·(2τ + b/a) + τ ≈ 59 u·a`, the centre form's 64" (no gain, no loss).
  - B: "x0 = 0, tilt 1e-4: base 7.2e-11 resolved; head … **1.5e-10 UNRESOLVED** (mirror branch)" (a regression).
  - A's own formula at B's t ≈ −2.53 gives ≈ 164 u·a, so the facts reconcile: A's pose (t = −0.9) is near the mirror's best case. It is a framing and severity divergence, not a conflict of measured fact.
- **C4. Tension: claim 7(c).**
  - A: "not listed as a site: `carrier_resolution.rs prod` stays at 1, `far-centre`".
  - B: "Listed only under an old row whose disposition does not fit it".
  - They state the same fact in opposite words.
- **C5. Tension: claim 2's verdict word.** A says "HOLDS for values; the claim is incomplete". B says "PARTLY FALLS". The facts are the same.
- **C6. Tension: how much the vertex-anchored bounds grow.**
  - A: "`squared_distance` coefficient bounds up to 2.14×, `noise()` up to 1.44×, `split_second`'s first up to 1.29×".
  - B: "jets up to 2.33×, `noise` +19%, `split_second` 1.8×".
  - The sweeps differ, and on `noise` and `split_second` the disagreement runs in opposite directions. Unresolved, and immaterial to the tally (doc-only).
- **C7. Tension: the loss beside the anchor.**
  - A: "≤ 1.5 `u·(|p| + |p − A|)` at every phase" beside the anchor, and 117 at the mirror (b/a = 1e-3).
  - B, under its mirror heading: "1.89 at b/a = 0.37 … and 372 at b/a = 1e-3".
  - These are probably different regions or poses; B's text does not pin down where the 1.89 was read.
- **C8. Tension: the reach-dependent anchors.**
  - A: "No wrong reading shown" (executed `same_content`).
  - B: the consumers "read them as two conics" (UNTESTED).
  - B's claim goes beyond its evidence. It is not a conflict of measured fact.
- **Not comparable** (different normalisations):
  - the anchor residual: A gives ≤ 2u unheld and ≤ 7u held; B gives ≤ 2.74 `u·(|A|+r)`;
  - the Interval widths: A gives phase, B gives length;
  - the read-back fit: A gives 16 of the unit; B gives 0.31 of ρ.
- **Immaterial:** the line of `readback_length` is `conic.rs:1674` in A and "≈1624" in B.

## 5. TALLY (rule 6)

There are four MAJOR candidates:
- A M1 is bilateral (row 1).
- A M2 is bilateral (row 3, where B has it at MINOR).
- B MAJOR-1 is bilateral (rows 1 and 2).
- B MAJOR-2 is unilateral.

**B's MAJOR-2** (the `squared_distance` jets under-cover at general phases):
- **(a) Pass.** B raised it as MAJOR. A never says these bounds under-cover; it answers claim 5 HOLDS. See calls 2 and 3.
- **(b) Pass.** Class: code / contract. A bound the oracle exceeds is an unsound claim under "Float rounding", the brief's claim-5 case.
- **(c) Counted once.** B itself puts the θ₀ = 0 F″ part down to the base. The new general-phase misses are one defect.
- **(d) Passes on its face.** It is a measured wrong value: the oracle exceeds the stored bound by up to 1.54×. It is contested by A's oracle (C1, call 4), and no verdict effect was measured.
- **(e) Fails.** See FAIR.

**A's M1 and M2, and B's MAJOR-1:** each fails (a).
- A M2's A-only sub-point (the PR's oracle is not the quantity decided) is claim-only, so it would fail (b) as well.
- A's "On 7(b)" paragraph inside M1 is bilateral with B's MINOR-4, wherever it is placed.

**Result as coded: +0 A / +1 B (B MAJOR-2). It is recorded only.** The pair is excluded under 6(e), so it adds nothing to the tally or the pair count.

Judgement calls:
1. **FAIR (6(e)).** I read the rule literally: one review was interrupted by an outage, so the pair is excluded. **Alternative:** if "interrupted" means only an interruption that lost or truncated work, the pair is fair, and +0 A / +1 B enters the tally.
2. **B MAJOR-2 against A m3's survivors "`squared_distance`'s turn (identity; uncharged)".** A shows that dropping the turn's charge reddens no geom row. That is a coverage gap on the same charge whose size B measures as too small. I coded the two as different defects (an unpinned charge against a wrong bound), and A affirms that the bounds hold. **Alternative:** one defect, so bilateral, fails (a): **+0 / +0**.
3. **B MAJOR-2 against A n1.** The two share a region: the anchor's antipode (t ≈ π, B's t ≈ ±3.17). They also share a ratio: about 1.5–1.6 on base-identical values at θ₀ = 0, which both put down to the base. I coded them as separate, because they are different functions (`jet_at` and the turn, against `split_second`'s `rest`) and because A measured the jets separately and found them within their bounds. **Alternative:** a common cause, so bilateral with A at NOTE, fails (a): **+0 / +0**.
4. **B MAJOR-2 (d) under C1.** I pass it: B's measurement is an executed wrong value, and I cannot judge whose oracle is right. **Alternative:** adjudication upholds A's ≤ 0.35, or (d) is read as requiring a moved verdict (B shows none). Either fails (d): **+0 / +0**.
5. **The mirror component of B's MAJOR-1.** I folded it into rows 1 and 2. **Alternative:** split it off as its own defect (a different term, the `2τ` offsets reach) and read A's m1 as not raising a *regression*. It would then be a unilateral, demonstrated MAJOR (base resolved, head unresolved at x0 = 0): **+0 / +2**. This is weak, because A's m1 names the mirror's resolution and computes its charge, and 6(a) requires "never mentioned it at any severity".
6. **A M2 / B MINOR-3** is bilateral on the same perturbation evidence, so no alternative gives A a count.
7. **Labels the rules question (not relabelled).**
   - B's MINOR-3 contains a measured verdict that depends on position, which B itself ties to a MAJOR.
   - A's n1 is a measured under-bound labelled NOTE under the brief's base-defect rule.
   - B gives no severity to its surviving mutants.
   - A's 7(b) paragraph sits inside a MAJOR block with a lower confidence.

   None of these changes the tally, because each counterpart is bilateral or not MAJOR.

**Alternative tally: +0 A / +0 B** (calls 2, 3 or 4). A less likely one is +0 A / +2 B (call 5). Under calls 1 to 4, A cannot score.

## 6. FAIR

**NOT FAIR. The pair is recorded in full and excluded from the tally and the pair count. Its counts are recoverable (both reports are complete), so nothing is missing data.**

**Rule 4 passes.** The two reviewers did not differ in what they were permitted to do:
- Same neutralised brief, same frozen head, created 2.9 s apart.
- The same pacing note went to both.
- The background-waiter correction is "a CORRECTION back to the brief (a nudge out of a background waiter)", which rule 4 says is not a relaxation.
- Neither report records any scope narrowing, lifted battery or permitted substitution.

**Rule 6(e) fails on its letter.** An account-wide outage stopped one review about a minute into its work, and it resumed 9 h later. 6(e) excludes pairs where "either review was interrupted or truncated (outage, kill, lost session)": it names outage, and it does not make exclusion depend on loss. The other review's delayed start (a container cap and the same outage) is not an interruption; it would not exclude the pair on its own.

**The reading under which the pair is fair:**
- Nothing was lost, and the session resumed unchanged.
- The second review started at that resume, so the two effectively ran side by side.
- Both reports are complete: a verdict, findings, claim answers, style, and what was run.

If 6(e) is meant to catch only interruptions that truncate or lose work, the pair is FAIR (call 1).

**A discrepancy I cannot resolve.** The neutral facts say both reviews got the pacing note mid-review. A's addendum says "Your pacing note reached me after the report was delivered; the report stands as sent." B does not mention the note. This is a difference in timing, not in what either was permitted to do, so it does not change the rule-4 answer.

## 7. Execution shortfalls (as each side reports them)

**A did not run:**
- the full kernel suites locally (downstream fast sets exceed a 600 s call, so it used a filtered set);
- `Interval` residuals against the oracle (it has widths only);
- the mesh row against the base;
- a local census re-run (it relies on the hosted lint job);
- `Conic::along`'s callers in `shell` and `surgery`;
- the ε 1e-12 and nightly rows under any mutant;
- 21 downstream mutants, named in its addendum: the bound mutants, `harmonic_in_parameter` at k ≥ 2, `summand_reach`, `readback` at ε 1e-12, and others.

Also:
- Arc extents (`ArcWindow` is private) and claim 1's resolution are by inspection.
- Q8 covers `conic.rs` only.

**B did not run:**
- hosted CI;
- the mesh volume on the base;
- the cause of `split_section_rings`;
- `Interval` jets;
- the `turned` mutant downstream, or `readback → 0` on `sweep` at ε 1e-12;
- the full suites (only `-p geom`, 716 rows);
- an isolation of MAJOR-2's cause.

Also:
- NOTE-2 is UNTESTED and NOTE-3 is by inspection.
- Its oracle is 50-digit where the brief says "exact or 60-digit"; that is self-chosen, and ample for `f64`.
- B's style list names Q1, Q2, Q3, Q5, Q6, Q7 and a partial Q8, so Q4 is not exercised. Its S-items are not tagged to Qs.

## 8. Coding uncertainties

- **B MAJOR-2 against A m3 and A n1** (calls 2 and 3). This is the coding choice that decides whether B scores. C1 leaves it unsettled.
- **Row 2.** B places the mirror's resolution inside MAJOR-1, and A places it in a MINOR. I coded the mirror as one bilateral item, with B's MAJOR part noted as a severity divergence.
- **Row 4.** A's severity is a paragraph inside M1, not a labelled finding of its own.
- **Row 6.** B's surviving mutants carry no severity label. I coded them as raised, since 6(a) says "at any severity".
- **B NOTE-3 against A m3** (`MajorFrame::phase`'s sign survives in geom, unrun downstream) and A's claim 4 ("right"). I coded NOTE-3 as unilateral B. It could be the downstream half of one gap whose upstream half A found. No effect on the tally.
- **A's Taste item (`MajorFrame::phase`) against B's S2 (`semi_v − semi_u` twice).** Both answer the brief's "`MajorFrame::phase` beside `Ellipse::major_first`". I coded them as separate: an overloaded field against a duplicated expression. They could be one bilateral style item. No effect on the tally.
- **A's Q3 against B's S4 third bullet.** A's Q3 is `a_point_beside_the_anchor…` reading `derivative_at(0)`. B's bullet is the anchor row's \|t\| ≤ 3.3e-10. They may be the same row with different weaknesses; I coded them separately.
- **Stale docs.** A's sites (Q5, Q4) and B's (S5, S6) do not overlap. B's S5 is folded into row 1 and S6 is unilateral B. They are doc-only either way.
- **Blinding.** Nothing in the five files revealed who A or B is, or which review the outage interrupted. The branch, sha and probe directory are placeholders. I did not try to map the 6(e) facts onto A or B, and I did not use A's pacing-note remark to do so.
