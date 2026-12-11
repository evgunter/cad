# Blind correspondence coding: `sym/lowterms` at `efe187c279`, reports A and B

Instrument: DUAL-REVIEW-PROTOCOL rule 6 (BILATERAL / UNILATERAL, severity
divergence, tally (a)-(e)), coded blind per rule 7. Inputs: `A.md` and `B.md` only.
I did not read source: every same-defect question was settled from the reports' own
citations, which agree line for line where it mattered (`signed.rs:630`,
`form.rs:880-882`, `form.rs:1297-1311`, `sym.rs:1730`, `trig.rs:125`).
Verdicts: both NOT-MERGEABLE-AS-IS. A: MAJOR 2, MINOR 6, NOTE 6, style 11 bullets.
B: MAJOR 1, MINOR 9, NOTE 6, style 11 bullets.
Coding grain: one row per underlying defect. Where one side splits a defect the
other bundles, the row says so. DEM = demonstrated by execution; INSP = by inspection.
"Unlabelled" = raised in a claim verdict or the Executed section without a severity.

## BILATERAL

| # | Defect | A (sev, evidence) | B (sev, evidence) | Sev. diverges? |
|---|---|---|---|---|
| B1 | The head's geom-core lib tests do not compile under `sym-profile-testing` (`signed.rs:630`, `Form::quotient` called with 2 args, E0061), a feature on under workspace unification and CI's `--all-features` clippy. With the one-arg fix, two un-re-cut `sym::profile` rows go red (`a_term_budget_refusal_is_a_terms_freeze_on_the_product`, `rule_g_is_clocked_by_branch_and_part`) | M1, DEM (local E0061; runs 48713760059, 48715149189) | M1, DEM (runs 48714292926, 48714295871 and four probe runs) | no (MAJOR/MAJOR). Both bundle the compile failure and the two stale profile rows into one finding |
| B2 | `settle_gcd`'s memo key (`form.rs:1298`) omits the thread's coefficient bound, which the gcd's answer depends on, so one ring's decline is served at another. The doc's "pure function" claim (`form.rs:1290-1291`) is false; the other two memos key the bound | M2, DEM (probe `rX_probe_the_gcd_memo_ignores_the_ring_bound`, red). Also Spec deviations and style Q2 | m1, DEM (probe `rX_the_memo_serves_one_coefficient_bounds_answer_at_another`, red both ways); "NOT reproduced through a document" | **yes: MAJOR (A) vs MINOR (B)**. Same mechanism, same reach analysis (`bits: None` on the shipped ladder; wider-ring rows exist). B downgrades because no document replay shows it |
| B3 | New rustdoc errors: the broken link to the deleted `quotient` module at `sym.rs:1730`, and `trig.rs:125`'s redundant explicit link | m1, DEM (local `cargo doc -D warnings`) | m6, DEM locally; adds three `` [`Form`](super::form::Form) `` links that do not resolve where inlined | no (MINOR/MINOR). B's instance set is a superset |
| B4 | `Form::add`'s doc (`form.rs:880-882`, root-free cofactors so no root relation asked) is false: a sum over a root key leaves `s²` in the numerator. The walk repairs it via `Form::reduced`; sums inside rules (`signed`, `turn`, B adds `trig`) are not re-reduced | m2, DEM (probe, red) | m3, DEM (probe, red) | no (MINOR/MINOR) |
| B5 | Work behind the gcd and trial division is outside the budget's bound: `DIV_STEPS_CAP = 1<<16` (`form.rs:449`) is fixed and does not scale with the budget, gcd work is not accounted as the docs promise (`form.rs:32-37` A; `sym.rs:1400` B) | m4, INSP. Holds that the refusals "are still loud (frozen or declined)"; only the accounting claim is wrong | m4 (gcd-out-of-work and `DIV_STEPS_CAP` bullets), INSP, plus a census reading (die: 56 `Budget` on main, 0 on the branch, 44 `OneConstruction`). Holds the reverse: a gcd decline is silent and not typed `Budget` | no (MINOR/MINOR). **Substantive disagreement inside the row**: A calls the refusals loud, B calls them silent and mis-typed. B bundles this with a held-square budget effect, coded separately as U2 |
| B6 | Thin teeth on the new machinery: the memo keyed without the work bound and the sorted product summed in reverse both survive the geom-core suite; `form.rs`'s new code has no unit rows of its own | Claim 7 "partly" + style Q3, DEM (mutants rX-m3 and rX-m4 survive: runs 48714451402, 48715199470). Unlabelled | m5, DEM (same two mutants survive: 48714316351, 48714320717). B also has `mint` never splitting square-free and no `rationalize_constants` surviving geom-core, each killed by one editor-core row only | yes: unlabelled (A) vs MINOR (B). B's mutant set is a superset; A's two surviving mutants match B's two exactly |
| B7 | decide_4's "trade" row (`the_split_spelling_is_what_the_quotient_trades`): the dial-off arm moved `proven` to `refused`, against the item's "no geom-core row stops proving" | Claim 6, INSP, unlabelled; reads it as documented and in a non-shipped tier | m7, INSP | yes: unlabelled (A) vs MINOR (B) |
| B8 | A form is not kept in lowest terms past a declined gcd, against `Form`'s headline invariant; no follow-up item | Style Q5 (part: "or past a declined gcd") and n3 (`mul_crossed` skips the re-settle after a decline), INSP | Spec deviations bullet 2 and style Q6, INSP | yes: NOTE/style (A) vs spec-deviation/style (B). Low-grade on both sides |
| B9 | `rational.rs:489-501`: `of_bigints` was inserted inside `of_f64`'s doc comment, so the doc heads the wrong function | n1, INSP | style Q5, INSP | yes: NOTE (A) vs style (B) |
| B10 | `indets` (`form.rs:1314`) and `variables` (`gcd.rs:453`) are one job spelled twice | style Q1, INSP | style Q1, INSP | no |
| B11 | `settle_gcd` lives in a process-lifetime thread-local that outlives sessions; the other memos hang on `Session` | style Q7, INSP | style Q7 (and Q1/Q4's "three memos, three key rules"), INSP | no (style/style) |
| B12 | The branch-side census ran `1aa94cf774`, not the head | Claim 6, unlabelled; checked `crates/geom-core` and `src/` equal the head's | n5, INSP; checked by diff (doc text and four pins differ) | yes: unlabelled (A) vs NOTE (B). Both judge it benign |
| B13 | The `atrest` quiet-law row asserts the opposite of its name; the unit filed an item for it | Claim 6, unlabelled ("filed as its own item") | n3, INSP | yes: unlabelled (A) vs NOTE (B). Both accept it as disclosed |

Shared observations, not findings against the unit:
- Both re-ran the lane's unexplained `[178,2]` vs `[172,8]` parameter D-tab reading and
  neither reproduced it (A: runs 48713330449, 48715110851, concludes "not a defect of this
  head"; B: runs 48715425659, 48715428838, 48717091612, concludes "cause still open").
  A different conclusion from the same null result, but no defect is claimed.
- Both see the same three baseline reds (`certified_endpoint_census`, `recourse_roster`,
  `sym_rule_f_rows::the_copysign_mint_sites…`) as main's drift (A: Executed; B: n6).
- Both confirm teeth for the root-relation-dropped and projection-fallback mutants, and
  that the 64- and 16-term retry/freeze re-cuts still exercise their names.

## UNILATERAL A

| # | Finding | Sev. | Evidence | Notes |
|---|---|---|---|---|
| A1 | "Pairwise-coprime keys" (`form.rs:14-16`, `684-691`, `1047`) is not an invariant: `1/(x²−1)·1/(x−1)` keeps overlapping keys; `Form::add`'s lcm is by digest and over-multiplies | MINOR (m3, + style Q5) | DEM (probe `rX_probe_a_products_keys_are_pairwise_coprime`, red) | Doc-class: A says the form stays correct and canonical and "only the doc's invariant is wrong". B's style Q5 on clause (i) is a different doc claim |
| A2 | Re-pinned rows still say "rule E off" (`m10_derived_frame_tilted_interval.rs:179-185`, `:209-222`, `:416-424`; `m10_10_evidence_interval.rs`'s `"no_e"`) where no rule-E-off tier exists; they now test rules F/G/H off | MINOR (m5) | INSP | Test-message / test-gap. B's n4 (SYM-5 pin inverted) is a different row |
| A3 | Rule E and the deleted `quotient` module still cited as live: `sym.rs:1716-1730`, `profile.rs:159`, `rational.rs:375`, `sym_rule_f_interval_rows.rs:53` (+ style Q4) | MINOR (m6) | INSP | Doc-only. Its `sym.rs:1730` link is also in bilateral B3; the rest of the sweep B never mentions |
| A4 | `settle_parts` freezes where `Form::poisoned`'s docs say to poison (`form.rs:1153-1156`) | NOTE (n2) | INSP (unsure; could not reach) | |
| A5 | `Form::mul_crossed` "changes no form" only while every gcd answers | NOTE (n3) | INSP | Its decline half is folded into B8. B's fuzz found crossed = whole 1 282/1 282 but raised nothing |
| A6 | `sqrt_rational` changes the constant normal form (`sqrt(2f) = sqrt(2)·sqrt(f)`, `root.rs:245-266`), disclosed only in commit messages | NOTE (n4, + Spec deviations) | INSP | Spec/doc-class |
| A7 | Measured numbers in code docs with no guard (`form.rs:1293-1295`; `replay.rs` BUDGET timings) | NOTE (n5) | INSP | B checked the same `replay.rs` figures against the census and raised nothing |
| A8 | `replay.rs`'s new sentence contradicts the still-open blend-joints item | NOTE (n6) | INSP | Doc/tracker |
| A9 | `Form::mul` and `Form::mul_crossed` spell one reduce→settle→fallback block twice (`form.rs:955-962`, `987-994`) | style Q1 | INSP | |
| A10 | `content` names two different things (`form.rs:1415`, `gcd.rs:357`) | style Q1 | INSP | Adjacent to B's U9 (`monic` vs `content_split`), a different pair |
| A11 | The four-source argument is cited by prose anchor, which no link checker reads | style Q2/Q4 | INSP | |
| A12 | `WORK_PER_TERM = 128` is unguarded (64 would pass); the memo cap, `SORTED_PRODUCT_PAIRS`, `DIV_STEPS_CAP` and the projection's `take(2)` are unexplained knobs | style Q6 (x2) | INSP | |
| A13 | `form.rs`'s module doc opens mid-thought | style Q8 | INSP | B's Q8 (module size) is a different complaint |

## UNILATERAL B

| # | Finding | Sev. | Evidence | Notes |
|---|---|---|---|---|
| U1 | The per-node reduction memo's key erases `sqrt_square`/`abs_square` (`sym.rs:4466-4472`) though `reduce_noting` runs under `sess.cx(true)`, whose root relations follow `sqrt_square`; the session is shared across attempts, so attempt 0's reduction answers the rule-A-off attempt. Contradicts the memo's own doc (+ style Q2, `sym.rs:4480-4483`) | MINOR (m2) | INSP (likely; "not done by execution") | Code-class. A different memo and a different missing input from B2; A cites this memo (`sym.rs:4485-4490`) only as one that keys correctly on the bound |
| U2 | A held square at budget: `(s·x)·s` at a one-term budget is built holding `s²` with no refusal noted (`form.rs:985,994`) | MINOR (m4, first part) | DEM (probe `rX_a_held_square_is_a_budget_effect_nothing_reports`) | Split out of B's m4, whose other half is bilateral B5. Also feeds B's spec deviation "held powers" |
| U3 | `sym_9_the_drive_writes_the_ladders_receipt` (`sym_9_retry_interval.rs:400`) now pins `retried 0`, so the ladder column it is named for is unexercised (+ style Q3) | MINOR (m8) | INSP | Test-gap. A lists sym_9's 1436→1517 as a gain and does not mention the receipt row |
| U4 | `reduce_roots`' rewrite (`form.rs:1331-1395`) is not refusal-identical: builds all factors first, counts cancelled monomials, checks degree last | MINOR (m9) | INSP ("not done by execution") | Code-class. A's claim 4 judges `reduce_roots` exact on values, which B agrees; the refusal difference A never raises |
| U5 | `brown` has no trial division at inner levels; correctness rests on the final division over Q | NOTE (n1) | INSP | A states the same fact as a reason the gcd is exact, not as a finding |
| U6 | `mul_sorted` allocates `pairs` up front (≈ 50 MB transient at 4 096 terms) | NOTE (n2) | INSP | |
| U7 | `sym_rule_e_rows.rs:350`'s SYM-5 "must not fold by syntax" pin is inverted into a gain | NOTE (n4) | INSP | |
| U8 | `SymBudget::max_terms`' doc (`sym.rs:1384`) and `Poly::mul`'s doc (`form.rs:236-241`) describe the pre-unit gate | style Q4 | INSP | Stale docs, a different set from A3 |
| U9 | `gcd.rs:688` `monic` is a near twin of `root.rs:209` `content_split` | style Q1 | INSP | |
| U10 | Clause (i) says a key "denotes a real the value channel divided by"; after the square-free split a key is a factor of one | style Q5 | INSP | A's claim 1 reads clause (i) as "still accurate", so the two disagree here |
| U11 | `form.rs` at 1 825 lines may be more than one module | style Q8 | INSP (unsure) | |
| U12 | The plain walk keeps roots opaque; `abs²` only under `canonical_root && abs_square`, a narrowing | Spec deviation | INSP | |

## Tally candidates (rule 6)

- (a) UNILATERAL MAJORs: **none on either side.**
  - A's two MAJORs are both bilateral. M1 matches B's M1. M2, the memo key, matches B's m1:
    same key, same missing input, same mechanism, a probe of the same shape on each side.
  - B's one MAJOR (M1) is bilateral.
  - So no finding reaches (b)-(d). **Tally: A 0, B 0.**
- The closest call is B2. It is a demonstrated, code-class defect that A rates MAJOR and B
  rates MINOR, on the ground that no document replay shows it. Rule 6 codes it BILATERAL
  ("at any severity"), so it is a severity divergence and not a tally entry.
- (e) Fair pair, on the face of the reports.
  - Neither report says it was interrupted or truncated.
  - B's "Not done" list is a scope statement, not a truncation: the full editor-core suite
    on mutants, base-side reruns, `doc-gate.sh` itself, and executing m2/m9.
  - B discloses a glimpse of branch NAMES (`sym/lowterms-review-X`,
    `analysis/second-reviewer/sym-lowterms`) and of a directory listing, and says it opened
    none of them and read no PR comments.
  - Under rule 3 the orchestrator should flag that glimpse. It carried no findings, so
    6(e) does not exclude the pair on it.
- Unilateral MINORs recorded (rule 6, last sentence):
  - A to B: **3, 1 demonstrated.**
    - A1, pairwise-coprime keys: DEM, doc-class.
    - A2, "rule E off" messages: INSP, test-gap/doc.
    - A3, the stale rule E / `quotient` sweep: INSP, doc-only.
  - B to A: **4, 1 demonstrated.**
    - U1, the reduction memo key drops the root-relation rules: INSP, code.
    - U2, an unreported held square at budget: DEM, code.
    - U3, the sym_9 receipt row no longer exercises the ladder: INSP, test-gap.
    - U4, `reduce_roots` not refusal-identical: INSP, code.
  - None was raised as MAJOR, so none is a candidate.
- Severity divergences among the bilateral findings:
  - B2: MAJOR vs MINOR (the material one).
  - B6, B7, B12, B13: unlabelled in A, against MINOR/MINOR/NOTE/NOTE in B.
  - B8: NOTE/style vs spec-deviation/style.
  - B9: NOTE vs style.
  - B5 is MINOR/MINOR, but the two sides disagree on substance: loud refusals in A,
    silent and mis-typed ones in B.

## Headline

The two reviews converge on the blocker. Both find the identical compile failure under
`sym-profile-testing` and the same two stale profile rows behind it. Both also
demonstrate the same memo-key defect. The difference is its severity: A calls the
memo's ring-blind key a second MAJOR, and B holds it at MINOR because no document shows
it. Thirteen defects are bilateral. Both executed heavily, with probes, mutant
batteries, census re-reads and D-tab history replays, and both failed to reproduce the
lane's `[178,2]` reading.

The unilateral sides are of different kinds:
- A alone falsifies `Form`'s pairwise-coprime invariant by probe, and sweeps the stale
  rule-E prose and the "rule E off" test messages.
- B alone finds a second memo-key drift (the per-node reduction memo, by inspection), a
  demonstrated silent held square at budget, a receipt row that no longer tests its
  name, and `reduce_roots`' refusal drift.

No unilateral MAJOR exists, so the pair records a tally of 0/0.
