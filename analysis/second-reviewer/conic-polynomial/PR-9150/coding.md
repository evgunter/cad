# Blind coding: PR 9150 pair (A / B), frozen head c05cdcbfb4

**Verdicts:** Both sides gave **APPROVE-WITH-FIXES**, but they attach different conditions:
- **A** says "not conditional-on-green". A reads the gate as not green on this head, and puts the two reds down as main's.
- **B** makes its verdict "conditional on a hosted green that does not exist yet". B reads the CI run as cancelled.

Each side raised exactly one MAJOR: A's **M1** and B's **MAJOR-1**. Both MAJORs rest on the same surviving mutant. Neither side found a wrong value.

Inputs: I read only the four objects named in the assignment, each with its one `git show` command. No command was refused.

## 1. BILATERAL

| # | Finding | A | B | Execution |
|---|---|---|---|---|
| 1 | The anchor-formed half-angle constant (decision 4) is pinned by no row. The mutant that re-bases `k0, s0` as `cos a − k_c, sin a − k_s` survives `polynomial_rows`, because `the_half_angle_coefficients_are_the_value_about_the_anchor` / `polynomial_rows.rs:142` tolerates `1e-12·poly.sup()`, i.e. metres² at large `a`. Class: test-gap. | MAJOR (M1, mutant `half-constant-rebased`) | MAJOR (MAJOR-1) | Both demonstrated with a surviving mutant. A also shows it surviving the whole fast suite of `geom` + `geom-brep`. B: "did not check whether some geom-brep row kills this mutant". |
| 2 | The rows check values, not bounds. Mutants that shrink or drop a bound survive, so the rows "cannot go red when the bounds … degrade". The brief's claim 9 ("polynomial_rows kill mutants…") falls. Class: test-gap. **Severity divergence:** A puts every survivor inside its MAJOR M1. B splits them off as MINOR. | MAJOR (M1, the 14 survivors other than `half-constant-rebased`; 38 mutants, 23 killed by `polynomial_rows`) | MINOR (MINOR-2: 11 of 20 killed, 9 survivors listed besides MAJOR-1) | Both demonstrated with surviving mutants. A ran a wider suite (`-p geom -p geom-brep --profile ci`). B ran `polynomial_rows` only. |
| 3 | `fourth_over ≤ fourth_bound` in `a_range_holds_the_window` (`polynomial_rows.rs:169`) is vacuous. Class: test-gap. | style Q3 (sure), "passes for zero" | inside MINOR-2: "vacuous, because `derivative_over` returns `.min(derivative_bound)`" | Both by inspection |
| 4 | The ladder's whole-turn noise meter reads about 1.85× main's. The PR body's "3.7e-8 at ρ = 1500" is stale: both measure **1.48e-8** on head and 7.99e-9 on base. The move of the witness to 700 still stands. Class: doc-or-claim (stale figure), with a looser meter recorded. | MINOR (m2) | MINOR (MINOR-4) | Both demonstrated with measured values. On the row family, A: floors hold. B: 21/21 answers bit-identical, none lost. |
| 5 | The zero lane's meter is looser where it decides (`lane_noise` = `extremes_rounded` + `rest`). The arc-held `rest` is loose. **Divergence in scope and severity:** only A shows the consequence (answers lost). | MINOR (m1): 28,080 door calls, **44 answer → refusal**, witness given, cause "about an anchor `rest` … up to 5.7× `A₂`" (cause by inspection, "likely") | NOTE (NOTE-6, third bullet): "the arc `rest` is loose … least observed max-remainder/rest is 0.20. This feeds `lane_noise`, which decides the zero lane." No consequence claimed. | A demonstrated with measured refusals. B demonstrated looseness ratios only. |
| 6 | Claim 8's last sentence falls: centre-held conics' zero-lane roots change bits, because `posed: Some(first)` is now always set and `roots_from`/`crest_roots` replaces `Azimuth…near ± half_chord`. Circle × sphere is unchanged. Class: doc-or-claim (brief/PR claim). | unlabelled (claim 8 "the last sentence FALLS"; Brief corrections) | MINOR (MINOR-5) | A: executed (door sweep: "move in bits (same accuracy)"). B: by inspection, "not probed". |
| 7 | Claim 1 as briefed falls for circles: `Position::point_at` ≠ `Circle::point_at` in bits. Ellipses are bit-identical. Class: doc-or-claim (brief). | unlabelled (claim 1, 416/945; Brief corrections) | NOTE (NOTE-8, 224/420) | Both demonstrated with bit comparisons |
| 8 | The new production charge sites in `polynomial.rs` (tsv `prod 27 re-pose,far-centre`) are not scheduled. `work/oneround/site-rounding-charges-owed-a-re-posing.md` does not list `polynomial.rs`. Class: doc-or-claim / process (gate ledger). | unlabelled (claim 7; style Q6 "disclosed-but-unscheduled"). A adds that the reason `re-pose` contradicts PR 7523 ratifying the bound. | MINOR (MINOR-3) | Both by inspection |
| 9 | Readings that carry no bound: first-degree readings, `extent` bare, `half_angle_about`'s coefficients. Class: contract-API. **Divergence in framing:** A flags it "for the stack". B: "None of these is new in this PR". | NOTE (n3, sure) | NOTE (NOTE-9) | Both by inspection |
| 10 | Style Q1: `ConicPoly` carries two shapes behind one name. The first-degree readers silently read three coefficients at any degree, and `at` and `value_at` disagree at degree ≥ 2. | style Q1 (sure; plus "two evaluators", likely) | style Q1/Q7 (likely) | Both by inspection |
| 11 | Style Q1: `transcendental` is duplicated (`conic.rs`, new `implicit.rs` copy). | style Q1 "undisclosed copy" (sure) | style Q1 (sure) | Both by inspection |
| 12 | Style Q1, "fix mints defect": `harmonics()` re-expands about the centre, and whole-turn readers (cone floor and others) read the centre form back. | style Q1 (likely) | style Q1 (likely) | Both by inspection |

**Agreed claim answers (not findings):**
- **Claim 1:** ellipses are bit-identical, and `Conic::point_at` is untouched.
- **Claim 2:** HOLDS. Both used an exact oracle: A an mp oracle at 70 digits, B an exact-dyadic oracle.
- **Claim 4:** HOLDS (A: 27,648 lines × 2 scalars; B: 210 digests).
- **Claim 11:**
  - HOLDS to 32u. The worst ratio reaches 1.000 of the bound.
  - **Production can mint such a frame** via `step-import/src/entities.rs:656`.
  - Reading `u·n` directly would make the skew term drop out. B's style Q2 is the same point.
- **Claim 12:** HOLDS. `rest` sits at 1.000 of its sup and never goes over it.
- **Claim 13:** this PR moves no distance reading onto a squared one; the sphere and wall forms were already quadric over 2r on base.
- **Claim 14(a) and 14(c):** HOLD. Seed `0xbc168ac50543a2b0` gives the same "Miss on 2 true roots" on the merge base.
- **Claim 15(c):** no re-export was lost.
- **Claim 5:** the slit row is green at all three ε.
- **Claim 9:** lint is green on this SHA, and the census was not re-taken locally.
- **Claim 7:** `geom` already held charge sites (`conic.rs` 12), so this is not a new site class.

## 2. UNILATERAL A

**Findings with severity:**
- **m3. MINOR, demonstrated.** Claim 8's far range (1e6–1e9) is unreachable at the door. Every call on both sides, arc-held included, at every ε, is `Unsettled::Meter{curve_face_pose_noise}`. In range (a = 30, 1e3) the head's roots are more accurate than base's. Class: doc-or-claim (the PR's claim overstates what the door does). See §6.
- **m4. MINOR.** The nappe-1 pin is an over-charge edge, not a band edge of the geometry: at `Interval` a `Rounded`'s enclosure and its first-order charge hold the same rounding twice. The numbers are demonstrated (envelope 9.5281e-13, enclosure measured, truth inside the enclosure across 18,135 jets). The composition is by inspection ("likely"). A says this predates the PR. Class: code.

**Notes:**
- **n1. Demonstrated.** `noise()` is not an upper bound of the point-local bounds it summarises: 1.46× at degree 4, 1.24× on squared distance. The true error stays under both. Class: doc-or-claim (`noise()`'s doc, also style Q5) / code.
- **n2. By inspection, likely.** `split_second`'s identity is exact only for a unit phase. `Held::Arc` does not say its phase is unit, the tests mint `(0.6, 0.8)`, and a non-unit phase leaves `m·(1 − |k|²)` uncharged. Production phases are exact. Class: contract-API. This contradicts B on the doc (C2).
- **n4. By inspection.** These have no production reader in this PR: `range_over`, `fourth_over`, `product`, `terms()`, `Position::point_at`. Class: code (dead API).
- **n5. Demonstrated.** `Frame::map_scalar` f64 → `Interval` takes the polar factor (3.55e-6 m at a = 1e9). Outside this PR. Class: code.
- **n6. Demonstrated.** The whole-turn range is the amplitude sum (lo = −0.89 at a = 1). Same as base, no regression. Class: code.

**Claim answers that correct the brief** (all doc-or-claim):
- **Claim 5, demonstrated.** The stated command no longer reproduces 4202, because the PR moves `shallow_sweep::no_certified_root…` into the slow set. With that row added A gets 4204/4202, 12 refusal → answer, and none answer → refusal.
- **Brief corrections:** `system-libm-scopes.counts` also changes.
- **Claim 3, table (a), demonstrated.** A reproduced the table. B left it UNTESTED.

**Style items (by inspection):**
- Q1: bare `4u` (`polynomial.rs:167`) and `8u` (`:840`) beside the named constants.
- Q1: `LadderForm`/`Terms`: `amplitude()` includes the slack on one arm only (`half_angle.rs:380`).
- Q1: `Position::point_at` beside `Conic::point_at`, read by nothing.
- Q3: `the_whole_turn_range_charges_its_rounding_once` bounds the range from above only. This folds into bilateral 2.
- Q4: the doc at `conic.rs:130-131` has rotted ("every `ConicPoly` reading take[s] the frame as square").
- Q5: `polynomial.rs:15` promises a torus, and `terms()` is "metered against" by nothing.
- Q7: `combine`/`product` do not check that both sides are one conic (`:420`).
- Q7: `derivative_over`/`derivative_bound` silently clamp an order past four.
- Q7: the degree-one lift is done in two places (`half_angle.rs:397`).

## 2. UNILATERAL B

- **NOTE-6 (first two bullets).** Class: code.
  - At θ₀+π the remainder reaches `rest + F1-bounds`, with the ratio printed as 1.000 (demonstrated; A's claim 12 measures the same).
  - B also flags a **possible** u-relative under-charge: `errors` does not charge the rounding of `c20 − c02` or of `rest`'s own f64 sum. This is by inspection and "unsure", and it is B-only.
- **NOTE-7. Demonstrated (`probe_height_bound_scale`), sure.** `Position::height`'s bound at a point is 16.8 u·a (circle) and 11.8 u·a (centre ellipse), against an actual error ≤ 0.9 u·a. B traces most of that to the skew term's `4u·mag` on a square frame, which contradicts the doc's "charged only that". Class: code (a loose bound that feeds the cone through `height.square()`) plus doc. A measured a similar bound (claim 10: median 19 u·a, "Slack ≥ 3×") without raising it. See §6.
- **NOTE-10.** No stacked-PR workaround found. Not a defect.
- **Style Q1 (likely).** `FirstHarmonic` now holds the phase twice (`cos_part`/`sin_part`/`phase_noise` beside `posed`). Class: code.
- **Style Q7 (sure).** `LadderForm::Poly::quartic_about` silently truncates at degree > 2. Class: code / contract-API.
- **Style Q2 (unsure).** `height` and `skew_along` carry a long justification. This overlaps the agreed claim-11 answer, so it is not a separate defect.
- **CI fact, not a finding.** The PR head has since moved to 686f5108.

## 3. CONTRADICTIONS

- **C1. Gate state on c05cdcbfb4.**
  - A: `slow set` FAILURE (2 rows), `gate ok` cancelled. A ran the `window::oracle` red on the merge base, where it fails identically, and did not run the `sweep` row.
  - B: run 49160608311 was **cancelled**; "the slow set was cancelled by the concurrency group and reads as failure".
  - The two make incompatible claims about why the slow set is red, and that difference drives the different verdict conditions. A's account carries partial execution on base.
- **C2. Whether stored arc phases are exact unit pairs.**
  - A n2: `Held::Arc { phase: (T, T) }` "does not say so" and the tests mint `(0.6, 0.8)`.
  - B claim 3: "every stored phase is an exact unit pair (`Held` doc and `restatements`/`quarter_turned_where`)".
  - Both agree that production phases are exact. They disagree on what the `Held` doc states and on whether the identity is exact as the code is written. Both by inspection.
- **C3. What the claim-11 skew term measures.**
  - A: "the exact difference between `along`'s square-frame form and `a·(u·n)`, not a Gram measure".
  - B: "the first-order Gram defect that `along`'s `(â×n)×â` creates".
  - Both agree that reading `u·n` directly removes the term. Both by inspection.
- **Tension, not contradiction: answers lost.**
  - B MINOR-4: "No answer was lost on this family" (the radius family).
  - B claim 13: HOLDS by inspection, door comparison not run.
  - A m1 / claim 13: 44 (or 23 on claim 13's grid) answer → refusal on a different family (equal-semi-axis ellipse × sphere).
  - The families differ, so there is no conflict on the same fact. B did not run the family where A found the losses.
- **Tension: claim 2, `derivative_over`.**
  - A: "short by at most 4e-8 relative at order 1 (first-order)".
  - B: "0 fails".
  - It is unclear whether A's wording means a first-order under-cover. Both say HOLDS.

## 4. TALLY (rule 6)

There are two MAJOR candidates: A M1 and B MAJOR-1.

**A M1:**
- **(a) Fail.** It is not unilateral. Its headline mutant, `half-constant-rebased`, is B's MAJOR-1, raised at the same severity. Its other survivors are B's MINOR-2, raised at a different severity, and bilateral counts at any severity.
- **(b)** Test-gap, which would pass.
- **(c)** It traces to one underlying defect: the rows assert values, not bounds, and the half-angle constant is unpinned. The survivors only A names (`product-mag-only`, `noise-coefficient-errors-dropped`, survival against the wider `geom-brep` suite) and the one only B names (the jet's sin/cos ulp charge dropped) are further instances of that defect, not separate ones.
- **(d)** Demonstrated with surviving mutants, which would pass.
- **(e)** Pass.
- **Not tallied.**

**B MAJOR-1:**
- **(a) Fail.** It is bilateral with A M1 (both MAJOR).
- **(b)–(e)** would pass.
- **Not tallied.**

Judgement calls:
- **Dedup of M1 against MAJOR-1 plus MINOR-2.** I coded A's single M1 as one defect matched by B's two labels (bilateral rows 1 and 2), not as one unilateral MAJOR per survivor. The rule's "count ONCE, however many ways it is described" supports this.
- **Demonstration strength.** A's wider-suite survival is stronger evidence than B's `polynomial_rows`-only run, but it is evidence for the same finding, not a new one.
- **Every other unilateral finding** (A m1 as consequence, m3, m4, n1–n6; B NOTE-6, NOTE-7, style items) is MINOR, NOTE or unlabelled, so each fails (a): recorded, not tallied.

**Result: +0 A / +0 B.**

## 5. FAIR

**FAIR.**
- The briefs are identical, there is one frozen head, and the two were dispatched within 3 s.
- Neither received a message, a relaxation or an interruption, and both delivered complete reports.
- Each says it did not open the other lane's branch or any review comment, and neither discloses a glimpse.

**Execution shortfalls, as each side reports them** (recorded, not grounds for exclusion):
- **A did not run:**
  - the `sweep` slow row on base;
  - the census locally;
  - the full suite at ε 1e-12;
  - a cone or wall in the mp zero-lane oracle beyond the axis-aligned case;
  - 4 mutants against the wider suite (plus 1 "disturbed" by A's own error).
- **B did not run:**
  - the claim-5 re-take;
  - table (a);
  - 14(b)'s exact margin;
  - the census locally;
  - kills of the survivors across `geom-brep`;
  - a probe for claim 8;
  - SITES 58→56 (not verified).
- **B's process disclosure:** B "briefly armed one Monitor waiter and then stopped it", and "one detached job chained two cargo runs". This deviates from the brief's foreground rule. It is a self-reported process breach, not an interruption, truncation or relaxation granted by the orchestrator, so I do not treat it as failing (e).

## 6. Coding uncertainties

- **Bilateral row 2 vs a unilateral A MAJOR.** A coder who matches mutant by mutant could say that A's survivors absent from B's list, or A's survival across the wider suite, are a unilateral A MAJOR. I folded them under (c) as one defect. Even if they were split off, they would remain bilateral at the defect level, because B states the same class ("every survivor shrinks a bound").
- **Bilateral row 5 (A m1 / B NOTE-6).**
  - B names the looseness of `rest` feeding `lane_noise`, but not a lost answer.
  - A strict coder could code A m1 (answers lost) as UNILATERAL A MINOR.
  - Either way m1 is MINOR, so the tally is unaffected.
- **B NOTE-7 as unilateral.** A's claim 10 reports the same bound size ("median 19 u·a … Slack ≥ 3×") but raises no defect. I coded it UNILATERAL B. A coder could call it bilateral with severity divergence (A: none).
- **Defect class of A m3.** I coded it doc-or-claim (claim 8's range is not delivered). One could call it code: the lane's whole-turn extremes/`rest` refuse every far conic. It is MINOR, so the tally is unaffected.
- **Bilateral rows 6–8 where A gives no severity label.** A raises these as claim answers or brief corrections. I treated them as "raised at any severity".
- **C1.** It may reflect two readings of one CI run (a cancelled job shown as failure) rather than two different facts. I could not check this without reading outside the four inputs.
---

*Recorded after the coding; not part of the coder's text.*

- **Coding byte: 178**, drawn 2026-12-14T06:18:14Z with `od -An -N1 -tu1 /dev/urandom`. Rule: even → A = R1, B = R2; odd → A = R2, B = R1. 178 is even: **A = R1, B = R2.**
- R1 is the Fable 5.2 reviewer (`PR-9150-r1.md`); R2 is the drawn reviewer, Opus 5.5 (arm FO, `draw.md`; `PR-9150-r2.md`).
- The coder: a fresh headless agent (`claude -p`, Claude Code 2.1.346), served model `claude-opus-5-5` per its result. It ran from an empty directory outside the repository, with no file tools, and was permitted exactly four commands: `git show` of `A.md`, `B.md` and `brief.md` at `188c19cb49`, and of PR 9147's `coding.md` as the form. It reported no refusal, and its run records no permission denial. Its prompt held rules 6 and 7 of `docs/DUAL-REVIEW-PROTOCOL.md` verbatim and the fair-pair facts, with no model, slot, arm, draw, log or adjudication.
- Run: 2026-12-14T06:22:45Z to 06:24:59Z, 133 s (harness); input 4, output 15,636, cache read 21,394, cache write 44,127 tokens; 0.67 USD (list).
- The text above is the coder's reply, verbatim.
