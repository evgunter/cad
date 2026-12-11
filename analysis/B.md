# Review — `sym/lowterms` at `efe187c279` (lowest terms, E12)

Unit: `work/sym/the-mitres-feet-distance-freezes-at-sym.md`, against merge-base `fe5428dac5`. Full review.

## Verdict: NOT-MERGEABLE-AS-IS — 1 MAJOR · 9 MINOR · 6 NOTE

No false proof found. The blocker: the frozen head does not build its own test
targets under the feature set the workspace gates use.

## Findings

**M1 (MAJOR, DEMONSTRATED) — the head does not compile geom-core's tests under
`sym-profile-testing`, and two profile tests are stale once it does.**
`crates/geom-core/src/sym/signed.rs:630` calls `Form::quotient(a, b)` with two
arguments; the function takes three (the `Cx`). E0061. The feature is on in any
build that has `editor-core` or `geom` beside `geom-core`
(`crates/editor-core/Cargo.toml:182`, `crates/geom/Cargo.toml:43`) and under
`ci.yml:370` (`clippy --all-targets --all-features`). Runs: 48714292926
(pristine head, `features=sym-profile-testing`: build fails with exactly this
error); 48713604126, 48713607781, 48713639907, 48713644868 (geom-core and
editor-core in one probe: same error, in code no mutant touched). With the one
argument supplied (`-headfix`, run 48714295871) two more reds appear that the
unit caused and did not move (`profile.rs` is untouched by the diff):
`sym/profile.rs:1781` `a_term_budget_refusal_is_a_terms_freeze_on_the_product`
(a 4-pair product no longer refuses at `max_terms = 3`, the gate is now
`128·max_terms`) and `sym/profile.rs:1929` `rule_g_is_clocked_by_branch_and_part`
(`div_exact` succeeds 0 times: the quotient arrives already cancelled).

**m1 (MINOR, DEMONSTRATED at the function, NOT reproduced through a document) —
`settle_gcd`'s memo omits an input.** `sym/form.rs:1297-1311`: the key is
`(num.digest(), k.digest(), max_work)`; the gcd also depends on the thread's
coefficient bound (`Rat::of_bigints`, the verifying division refuse past it),
which `rational::with_coeff_bound` changes per retry attempt. Probe
`rX_the_memo_serves_one_coefficient_bounds_answer_at_another` (my branch,
`form.rs:1854`) is red both ways: after a 16-bit ask the default-bound ask is
answered `None` where a fresh gcd gives the factor, and the reverse. The doc
("a pure function of the two polynomials and the work") is false as written,
and the tree's own discipline says so elsewhere: the per-node memo keys the
ring bound (`sym.rs:4485`), and `trig.rs:467-490` pins that mutant for the
closed-form memo. Reach: only a ladder with `bits: Some(_)` — not the shipped
`kept_atom` (bits `None`), but `m10_10_evidence_interval.rs:39` (`ring_512`)
and the `sym_9` rows. Never unsound (every cancellation is an exact division).
**The `[178,2]` vs `[172,8]` reading: I did not reproduce it.** On hosted
runners the parameter D-tab read the same alone, three times running, after the
literal D-tab, after the boss, and after both, with the memo (48715425659) and
with the memo emptied after every ask (48715428838); a memo hit equalled a
fresh gcd on every ask of the moved editor-core rows (48711780443), and
those rows' pins hold with the memo off (48712734333). I then tried my own
candidate through a document: on one thread, both D-tabs under a ladder with a
512-bit attempt (they read `[176,4]` and `[180,0]`), then the parameter D-tab at
one attempt — still `[172,8]` (48717091612). So the omitted bound is a latent
defect I could not make a document show, and **the cause of the lane's reading
is still open**: nothing I ran makes that row depend on history. I cannot say
whether it is a defect; an unexplained order-dependent reading is unresolved
evidence against claim 3 and should be reproduced by whoever saw it.

**m2 (MINOR, BY-INSPECTION, likely) — the per-node reduction memo's key no
longer separates the shipped ladder's rule-A-off attempt.** `sym.rs:4466-4472`
erases `sqrt_square`/`abs_square` from the key, but `reduce_noting` is handed
`sess.cx(true)` (`sym.rs:4509`), whose root relations are on exactly when
`sqrt_square` is (`sym.rs:2804`). The session and `sess.reductions` are shared
across attempts (`walk`, `sym.rs:4717`), and `SymRetry::kept_atom`'s second mask
is `sqrt_square: false` (`sym.rs:2243`). So attempt 0's reduction (roots
reduced) answers the rule-A-off attempt for an equal input form. Sound; it
contradicts the memo's own doc ("the rules … are in the key, because a retry
attempt runs its walks under its own").

**m3 (MINOR, DEMONSTRATED) — `Form::add` leaves a root square in the
numerator.** Its doc (`form.rs:880-882`: "root-free cofactors … no root
relation is asked") is false: a key may be a root (the `Form` doc says so at
`form.rs:708`). Probe `rX_a_sum_over_a_root_key_leaves_a_square_in_the_numerator`
(`form.rs:2262`): `1/s + s` holds `s²` and `(1/s + s) − (1+X)/s` is not the
zero form. The walk masks it (`form_in` applies `Form::reduced`); sums inside
rules (`signed.rs`, `turn.rs`, `trig.rs`) are not re-reduced. Incompleteness,
and a breach of E12's "no form carries one to a power of two or more".

**m4 (MINOR, DEMONSTRATED for the held square; rest BY-INSPECTION) — budget
effects that neither freeze nor report.** `rX_a_held_square_is_a_budget_effect_nothing_reports`
(`form.rs:2306`): `(s·x)·s` at a one-term budget is built holding `s²`, no
refusal noted (`form.rs:985,994`). A gcd that runs out of work keeps the factor
silently (`form.rs:1302`), and `DIV_STEPS_CAP` (`form.rs:449`) is a fixed
65,536, not scaled by the budget. None sets `budget_frozen`, so a row these
cost a proof reads `OneConstruction`, not `Budget` — and the census shows that
shift (die: 56 `VertexFusion unproven/Budget` on main, 0 on the branch, 44
`OneConstruction`). `SymBudget::max_work`'s doc (`sym.rs:1400`) says gcd work
is "failing typed (`Budget`)"; it is not. Claim 5's "refusal is loud" holds for
products and sizes only.

**m5 (MINOR, DEMONSTRATED) — thin teeth on the new machinery.** `form.rs` grew
811 lines and no unit test. Mutants, geom-core suite then seven editor-core rows
(box mitre, both D-tabs, `decide_3`, `sym_9` receipt, two at-rest rows):
- root relation dropped: killed, 13 geom-core + 5 editor rows (48714308982, 48714599305).
- `projected_coprime` always coprime: killed by ONE row, `gcd::tests::a_factor_shared_past_the_keys_variables…` (48714312592).
- `settle_gcd` always declines: killed by ONE geom-core row (`decide_4…a_shared_factor_neither_half_divides…`, 48714577002); all seven editor rows, the mitre included, pass (48714610184).
- `mint` never splits square-free: SURVIVES geom-core (48714583434); killed by the box mitre alone (48714615203).
- no `rationalize_constants`: SURVIVES geom-core (48714571707); killed by the literal D-tab alone, `[174,6] → [172,8]` (48714604545) — which confirms the item's account of that row.
- memo keyed without the work bound: SURVIVES geom-core (48714316351; editor not run).
- products summed in reversed order: SURVIVES geom-core (48714320717). The sum is exact, so only a refusal can see the order; no unit row pins that (my F2 does).

**m6 (MINOR, DEMONSTRATED locally) — rustdoc reds the unit introduces.**
`cargo doc -p geom-core --document-private-items` with the gate's lints:
`sym.rs:1730` links the deleted `quotient` module; three
``[`Form`](super::form::Form)`` links do not resolve where their docs are
inlined; `sym/trig.rs:125` trips `redundant-explicit-links`. (My invocation
also printed feature-dependent baseline errors, so I did not run
`scripts/doc-gate.sh` itself.)

**m7 (MINOR, BY-INSPECTION) — a geom-core row stopped proving.**
`tests/decide_4_root_quotient_rows.rs:545` `the_split_spelling_is_what_the_quotient_trades`:
the dial-off arm was `proven` on main and is pinned `refused`. Shipped rules are
unaffected, but the item says no geom-core row stops proving.

**m8 (MINOR, BY-INSPECTION) — a fixture whose premise went was not re-cut.**
`editor-core/tests/sym_9_retry_interval.rs:400` `sym_9_the_drive_writes_the_ladders_receipt`
now pins `retried 0`: the receipt's ladder column and second-attempt text are
no longer exercised by the row named for them.

**m9 (MINOR, BY-INSPECTION) — `reduce_roots`' rewrite is not refusal-identical.**
`form.rs:1331-1395`: it builds every factor before checking, counts cancelled
monomials against the size, and checks degree at the end. "Changes no form"
holds only where old and new both succeed.

NOTES (BY-INSPECTION unless said):
- n1. `gcd.rs:339` `brown` has no trial division at inner levels; correctness rests on the final division over Q (`gcd.rs`, verified by fuzz below). A wrong inner gcd can only cost lowest terms, never a value.
- n2. `form.rs:288` `mul_sorted` allocates `pairs` entries up front: up to `128·max_terms` (≈ 50 MB transient at 4,096 terms).
- n3. `atrest_operation_rows_quiet.rs:634` `a_blends_turn_is_quieted_by_no_gap_and_never_refuses` asserts the opposite of its name; the unit filed an item for it (disclosed, scheduled).
- n4. `sym_rule_e_rows.rs:350`: the SYM-5 "must not fold by syntax" pin is inverted into a gain. Sound; a deliberate earlier pin changed meaning.
- n5. The branch-side census (48706329261) ran `sym/lowterms-census2` @ `1aa94cf774`, not the head; the two differ in `replay.rs` doc text and four test pins only (checked by diff).
- n6. Three geom-core rows are red on every run including the unmutated head (`certified_endpoint_census`, `recourse_roster`, `sym_rule_f_rows::the_copysign_mint_sites…`). The unit touches none of the files they count, so I read them as base drift (main has since changed two of the three tests); not run on base.

## Claims

1. **No false proof — holds.** Read `Poly::mul`, `reduce_roots`,
   `rationalize_constants`, `settle`/`mint`, `mul_crossed` and the retirement of
   rule E whole. Fuzz `rX_fuzz_the_form_has_the_expressions_value`: 36,000
   random expressions over params, `sqrt`, `abs` and quotients; 172,098 exact
   point checks; 1,188 zero forms all truly zero; 1,422 poisons all for
   valueless expressions; no false form, 2 incompletenesses.
   `rX_fuzz_the_crossed_product_is_the_whole_settles`: 1,282/1,282 equal. A
   factor vanishing at the point is covered by the four-source argument: every
   key is a factor of a denominator the value channel divided by.
2. **The gcd is exact — holds.** By reading, a constant from `brown` is exact, so
   `projected_coprime`'s Gauss argument stands. `rX_fuzz_the_gcd_is_the_gcd`
   (400 cases, 55 with a non-trivial cofactor gcd), `rX_unlucky_points…` (an
   unlucky Brown point, vanishing leading coefficients, an unlucky projection →
   `Some(false)` then the full gcd says one), `rX_fuzz_the_squarefree_split…`:
   all green locally and hosted (48713495901). A decline is never read as
   coprime where a cancellation depends on it.
3. **The memo cannot change an answer — falsified at the function (m1);** not
   through any document replay I ran, with or without a wider-ring attempt
   first. The lane's `[178,2]` was not reproduced and its cause is open.
4. **Speed-ups exact — holds for values;** `mul_sorted` refuses exactly where the
   inserting loop does (F2: 28 formed / 29 refused, identical). `reduce_roots`
   differs in refusals (m9).
5. **Budget honest — partly.** `replay.rs:60-77` states measured costs that match
   the census logs (109 s vs 61 s; rows 121–181 ms). Silent effects: m4.
6. **No proof lost — holds on the corpus.** I re-read both census logs
   (48706318049, 48706329261): 35 documents each, 60.6 s vs 109.2 s, no proof
   kind below main on any document, row counts equal; die gains
   `MarginIdentity` 24→40 and `CarrierVerdict` 6→10. Literal D-tab `[174,6]`
   confirmed by mutant. Exceptions: m7, m8.
7. **Tests have teeth — partly (m5).**
8. **Docs honest — partly:** M1's stale tests, m1/m3/m4 doc claims, m6, and the
   Style items.

## Spec deviations (E12)

- Held powers: a form does carry a root to a power ≥ 2, neither reduced nor
  frozen (m3, m4). Disclosed in `Form`'s docs; no scheduled follow-up found.
- A form is not in lowest terms after a gcd decline. Disclosed; same.
- The plain walk keeps roots opaque; `abs²` only under `canonical_root && abs_square`. Disclosed; narrowing rather than improvement.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8 (read `form.rs` and `gcd.rs` end to end). Q7 lightly.

- **Q1** `form.rs:1314` `indets` and `gcd.rs:453` `variables` do one job (sorted distinct indeterminates) in two modules; `gcd.rs:688` `monic` sits beside `root.rs:209` `content_split`, a near twin. Neither names the other. `likely`.
- **Q1/Q4** Three thread-local or session memos now exist (`SETTLE_GCDS`, the per-node reductions, the closed forms) with three different rules for what goes in the key; m1 and m2 are both that drift. `sure`.
- **Q2** `sym.rs:4480-4483` justifies erasing two rules from a key by what "this pass would only refuse again" — a comment carrying an invariant the code (the `cx` argument) contradicts. `likely`.
- **Q3** `sym_9_the_drive_writes_the_ladders_receipt` (m8) cannot go red on the ladder's column any more. `sure`. `m10_sym_drive_memo_interval`'s `FREEZING_TERMS 16` and `a_drive_serves…`'s `RETRY_TERMS 64` re-cuts still freeze and still test their names. `likely`.
- **Q4** `SymBudget::max_terms`' doc (`sym.rs:1384`, "The most terms one form may hold") and `Poly::mul`'s doc (`form.rs:236-241`, the inserting loop and the old refusal) describe the pre-unit gate. `sure`.
- **Q5** `rational.rs:490-494`: `of_bigints` and `parts` were inserted into the middle of `of_f64`'s doc comment, so `of_f64`'s first sentence now heads `of_bigints`. `sure`.
- **Q5** `Form`'s clause (i) says a key "denotes a real the value channel divided by"; after the square-free split a key is a factor of one. `likely`.
- **Q6** The held-power and not-lowest-terms deviations are narrowings with no item under `work/`. `likely`.
- **Q7** `settle_gcd` as a process-lifetime thread-local, emptied wholesale at 16,384, outliving sessions and documents: I would have hung it on the session like the other two memos. `unsure`.
- **Q8** `form.rs` is 1,825 lines: arithmetic, the settle pipeline, root handling and a memo. `unsure` whether that is one module.

## Rubric

- Idiom / structure: **3** — the arithmetic is clean and well layered (`gcd.rs` especially); the memo keys and silent caps are not.
- Test quality: **2** — integration rows only for 811 new lines of `form.rs`; three of seven mutants survive geom-core; feature-gated tests left red.
- Doc / comment honesty: **3** — deviations are disclosed and the measured figures check out, but six doc claims are false or stale (m1, m3, m4, m6, Style Q4/Q5).

## Executed

Local (geom-core, build slot): my nine probes (`form.rs`/`gcd.rs` `rX_probes`); `cargo doc` with the gate's lints. Hosted: 48713495901 (probes), 48714292926 (head + feature), 48714295871 (headfix + feature), 48711780443 (memo hit = fresh gcd), 48712734333 (memo off), 48715425659 / 48715428838 (history, with / without memo), 48717091612 (history after a wider ring; red by design, it prints its readings), mutants 48714308982, 48714312592, 48714316351, 48714320717, 48714571707, 48714577002, 48714583434, 48714599305, 48714604545, 48714610184, 48714615203. Census logs 48706318049, 48706329261 re-read.

Not done: the full editor-core suite on any mutant (seven rows only); the three baseline reds on base; `doc-gate.sh` itself; m2 and m9 by execution.
Branches (all plain pushes, based on `efe187c279`): report and probes `sym/lowterms-review-X`; probe branches `sym/lowterms-review-X-{head,headfix,nomemo,memocheck,hist-head,hist-nomemo,hist-wide,mut-noroot,mut-proj,mut-memokey,mut-sortorder,mut-norat,mut-nogcd,mut-nosqfree}` and `-mut-{noroot,norat,nogcd,nosqfree}-ed`.
Disclosure: a bare `git branch` showed me the NAMES `sym/lowterms-review-X` and `analysis/second-reviewer/sym-lowterms`, and a directory listing showed `ana`, `cad`, `row-notes.md` beside my scratch; I opened none of them and read no PR comments.
