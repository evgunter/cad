# Review — `sym/lowterms` at `efe187c279`

Against the merge base with `origin/main`, `fe5428dac5`. A full review: claims 1–8 falsified by
execution where it was affordable, plus the style lane (`docs/prompts/reviewer-style-lane.md`).

## Verdict

**NOT-MERGEABLE-AS-IS.** The fixes are small, but two of the MAJORs are demonstrated defects:

- **The head does not build its own lib tests under `sym-profile-testing`.** CI's clippy job
  (`--all-targets --all-features`) and every workspace test build enable that feature, so the PR's
  CI goes red as it stands.
- **The settle memo can change an answer.** Claim 3 is falsified.

The algebra itself held up. Claims 1, 2 and 4 survived every falsification attempt, including a
20 000-tree differential of the arithmetic with the root relations on.

Counts: **MAJOR 2 · MINOR 6 · NOTE 6**. The style findings are listed separately.

## Findings

### MAJOR

**M1. The head's geom-core lib tests do not compile under `sym-profile-testing`.**
DEMONSTRATED in two places: local `cargo test -p geom-core --lib --features sym-profile-testing --no-run`
gives `error[E0061]`, and hosted run 48713760059 failed in its build step for the same reason.

- The fault is at `crates/geom-core/src/sym/signed.rs:630`:
  `Form::quotient(Poly::indet(PARAM), Poly::indet(OPAQUE))` passes 2 arguments, and the new
  signature takes 3 (`form.rs:850`, `cx: Cx`).
- The call sits in `signed`'s feature-gated `tests` module (`signed.rs:542-544`, under the
  `sym-profile-testing` gate).
- That feature is switched on by feature unification whenever geom-core builds beside `geom`,
  `editor-core` or `gate-features` (`crates/geom/Cargo.toml:43`, `crates/gate-features/Cargo.toml:39`).
  It is also switched on by CI's `clippy (--all-features)` and by its `--workspace` nextest builds.
- The lane's "whole suite green" (run 48658920066) was a geom-core-only run, which leaves the
  feature off. So the refusal-note rows in that module have not run on this branch.
- Fixed on my probe branches by passing `Cx::plain(..)`. With that fix, base run 48715149189
  (`sym/lowterms-review-X-base`) builds. Two feature-gated rows the lane never ran are then
  **red**, beyond main's 3 census reds:
  - `sym::profile::tests::a_term_budget_refusal_is_a_terms_freeze_on_the_product`
    (`profile.rs:1775-1781`). Its premise was "`(x+y)(x−y)` at a 3-term budget is refused before
    it is built". The budget split removed that premise: the gate is now `max_work = 384` pairs,
    and the product cancels to 2 terms, so nothing freezes.
  - `sym::profile::tests::rule_g_is_clocked_by_branch_and_part` (`profile.rs:1913-1929`). It
    expects rule G's "exact quotient" branch to fire. Lowest terms makes that step a no-op (the
    lane's own `rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms`).
- Both rows are fixtures that need re-cutting. Neither is a lost proof. But claim 6's "every
  moved pin is accounted for" does not hold for them. DEMONSTRATED (run 48715149189).

**M2. `settle_gcd`'s memo is keyed without the ring's coefficient bound, which the gcd's answer
depends on.** DEMONSTRATED by `rX_probe_the_gcd_memo_ignores_the_ring_bound`
(`crates/geom-core/src/sym/form.rs`, my branch), which is red.

- What the probe does:
  - It takes the pair `u·(x+1)` against the key `u·(y²+x)`, with `u = (2^70+1)x + y`.
  - At the default ring the gcd is `u`, and `Form::quotient` cancels it.
  - It then asks once under `with_coeff_bound(32, ..)`, which declines.
  - It asks the same `Form::quotient` again at the default ring.
- What it shows: the second answer is `None` and the form keeps `u` above and below the line
  (digest `88171…` against `17945…` fresh).
- The key is at `form.rs:1298`: `(num.digest(), k.digest(), budget.max_work())`. The gcd reads
  `coeff_bound()` through `Rat::of_bigints` in its reconstruction (`gcd.rs:578`) and through the
  `Rat` arithmetic of `div_exact_any` (`gcd.rs:589`).
- The tree's other two memos key on the bound for exactly this reason: `Session::reductions` at
  `sym.rs:4485-4490`, and `trig::closed_forms` at `trig.rs:363-366` ("a retry attempt builds under
  its own, and a refusal is kept").
- The memo is thread-local and outlives sessions. So a retry attempt at a wider ring
  (`SymRetry::bits`, run under `with_coeff_bound` at `sym.rs:4738` and `sym.rs:5049`) replays a
  first attempt's decline, or the reverse, across decisions and documents.
- Reach: the shipped ladders have `bits: None` (`sym.rs:2233`), so the default drive is not
  affected. `SymRetry::bits` is a public dial, and wider-ring rows exist
  (`sym.rs:5833`, `point.rs:854`).
- The docs that say otherwise are wrong too:
  - `gcd.rs:32-33`: "the answer is a function of the inputs; nothing is random";
  - `form.rs:1290-1291`: "The gcd is a pure function of the two polynomials and the work it may
    spend".

### MINOR

**m1. Two new rustdoc errors fail the doc gate.** DEMONSTRATED:
`RUSTDOCFLAGS=-D warnings cargo doc -p geom-core --no-deps --document-private-items`. I did not
run `--all-features`; neither error depends on a feature.

- `sym.rs:1730`: an unresolved link to `quotient`, the deleted module.
- `trig.rs:125`: "redundant explicit link target" on `` [`Form`](super::form::Form) ``.

**m2. `Form::add`'s claim "a sum of two reduced numerators times root-free cofactors is reduced,
so no root relation is asked" (`form.rs:880-882`) is false.** DEMONSTRATED by
`rX_probe_a_sum_over_a_root_key_leaves_no_square`, which is red.

- Probe: `(s+1)/s + s/t` with `s = sqrt(y)` leaves `s²` in the numerator,
  `(t + s·t + s²)/(s·t)`.
- Cause: a root atom is a key of its own below the line (`mint`, `form.rs:1044-1069`), so a
  cofactor carries it.
- `form_in` normalises each node's result afterwards (`Form::reduced`), so the walk's node forms
  are repaired.
- What is not repaired: forms built inside one combine. Two examples are `signed::order`'s
  difference, which is read for a sign, and `turn::product`'s sum and difference, which are atom
  arguments, so an atom gets keyed on a non-canonical form.
- The cost is missed identities, not false ones.

**m3. "Pairwise-coprime keys" (`form.rs:14-16`, `form.rs:684-691`, `form.rs:1047`) is not an
invariant.** DEMONSTRATED by `rX_probe_a_products_keys_are_pairwise_coprime`, which is red.

- In `1/(x²−1) · 1/(x−1)` the keys `x²−1` and `x−1` share `x−1`.
- A product adds the operands' keys (`form.rs:948-949`, `976-977`) and never refines them against
  each other.
- `Form::add`'s "least common multiple" (`form.rs:897-903`) is an lcm by digest. With overlapping
  keys it over-multiplies, and `settle` then cancels the excess.
- The form stays correct and canonical, since equality compares the expansion. Only the doc's
  invariant is wrong.

**m4. The budget's docs promise a bound the trial division does not have** (`form.rs:32-37`:
`max_work` bounds "the term pairs a product and the GCD and division work behind it may spend").
BY-INSPECTION.

- `div_exact_any`, settle's fast path, is capped by the constant `DIV_STEPS_CAP = 1 << 16`
  (`form.rs:447-449`, `384-389`). That cap counts quotient terms, not work, and does not move with
  the budget.
- Brown's univariate operations (`ugcd`, `udivrem`, `umul`, the contents at `gcd.rs:357-365`) spend
  no `Work`.
- The refusals are still loud (frozen or declined). Only the accounting claim is wrong.

**m5. Re-pinned rows still say "rule E off" where no rule-E-off tier exists.** BY-INSPECTION.

- `m10_derived_frame_tilted_interval.rs:179-185` says "with the rule off —
  `without_rules_f_g_h_and_the_read`, M10-10's tier bit for bit — the derived boss refused".
- The assertions at `:209-222` and `:416-424` say "certifies with rule E off".
- Lowest terms has no dial now, so `without_rules_f_g_h_and_the_read` does not turn rule E off, and
  these rows test rules F/G/H off. They no longer test what their messages say.
- Same class: `m10_10_evidence_interval.rs`'s `"no_e"` label.

**m6. The deleted `quotient` module and rule E are still cited as live.** BY-INSPECTION. This is a
half-fix of the sweep the PR did.

- `sym.rs:1716-1730` (`root_quotient`'s docs): "invisible to rule E", plus m1's broken link.
  `root.rs`'s header was updated to say the step is a no-op, but this field's doc was not.
- `sym/profile.rs:159`: "rule E" is still listed in the node time.
- `sym/rational.rs:375`: `quotient` is still in the module list.
- `geom-core/tests/sym_rule_f_interval_rows.rs:53`: "`quotient`'s side condition".

### NOTE

**n1. `sym/rational.rs:489-501`: a doc comment landed on the wrong function.** BY-INSPECTION.
`of_bigints` was inserted between `of_f64`'s doc comment and `of_f64`. Now `of_bigints` carries
"The exact value of a finite `f64`" and `of_f64` has no doc.

**n2. `settle_parts` freezes where the type's own docs say to poison** (`form.rs:1153-1156`).
BY-INSPECTION, *unsure* whether it can be reached.

- For a root key whose square is the zero form, it returns `None` (freeze).
- `Form::poisoned`'s docs (`form.rs:765-776`) say a value-less expression must poison, not freeze,
  because two freezes of one node cancel.
- Clause 1's interval refusal backstops it. Atom minting folds `sqrt(0)`, so I could not reach it.

**n3. `Form::mul_crossed` "changes no form" only while every gcd answers.** BY-INSPECTION.

- It holds when both operands are in lowest terms.
- At the work bound the crossed form and the whole-product settle can differ (the crossed one is
  more reduced).
- After a decline left an operand out of lowest terms, crossing skips the re-settle the whole
  product would get.
- Exact either way: no false form.

**n4. `sqrt_rational` changes the constant normal form without the item recording it.**
BY-INSPECTION. It splits a factor two out of a constant root, `sqrt(2f) = sqrt(2)·sqrt(f)`
(`root.rs:245-266`). This is disclosed only in commit messages (`65bf094d18`, `51b858072d`).

**n5. Measured numbers in code docs with no guard or "unguardable" note (Q6).** BY-INSPECTION.
Both are dated measurements, and nothing re-measures them.

- `form.rs:1293-1295`: "5016 of 9041 asks repeated".
- `coincide/replay.rs`'s BUDGET docs: 0.12–0.18 s a row, 109 s against 61 s.

**n6. The replay docs contradict an item that stays open.**
`coincide/replay.rs` now says "A filleted disc's supports and joints prove here in 13 ms each",
while `work/sym/the-blend-joints-prove-only-past-the-door-s-budget.md` stays `open`, titled "prove
… at 1024 terms and not at the coincidence door's 256". The disc's rows already read
`MarginIdentity` on main (`coincidence_door.rs:1580-1585`), so the item's title has rotted. Not this
unit's doing, but the unit wrote the contradicting sentence.

## Claims

**1. No false proof — holds (likely).** What I did:

- Wrote `rX_probe_the_forms_denote_their_trees` (`form.rs`, my branch), a random-tree differential:
  - trees over three parameters with `sqrt`/`abs` atoms, both constant and parametric;
  - built with `+ − × ÷` through the arithmetic with the root relations on (`abs` included);
  - each resulting form evaluated at 4 random points against the tree's `f64` value;
  - with forced zero spellings mixed in: `e·(y/y)`, `e·s/s`, `e + √2 − √2`.
- Result: 19 311 forms built and 6 463 zero forms, over 77 226 point checks, with no mismatch.
  That covers:
  - the root relation in `Poly::mul`;
  - `reduce_roots`;
  - `settle_root`;
  - `rationalize_constants` over constant roots;
  - lowest-terms cancellation;
  - `mul_crossed`.
- By inspection:
  - `rationalize_constants` multiplies by its conjugate only when the norm is a non-zero constant
    (`form.rs:1258-1265`), and only over keys whose atoms have constant, key-free arguments
    (`:1225-1230`), so no parameter key is touched.
  - A cancelled factor divides a denominator from the four sources (`form.rs:727-749`), so clause
    1's interval refusal covers the points where it vanishes. The `sym_rule_e_rows` row at `x = 0`
    pins one such case.
  - Retiring rule E and the zero normalisation is subsumed by `settle`.
  - The clause (i) wording is still accurate: `Form::recip` is the one minter of source-(i) keys.
- Nothing found.

**2. The gcd is exact — holds.** What I did:

- Wrote `rX_probe_random_planted_factors` (`gcd.rs`): 400 random pairs with a planted common
  factor, where:
  - 273 had numerator variables past the key's, so the projection ran;
  - some had a repeated factor, some a 2⁻⁴⁰ content;
  - some had rational coefficients.
- Results:
  - 400 answers, 0 declines;
  - every answer divides both inputs and contains the planted factor;
  - `projected_coprime` never said coprime;
  - every square-free split has the right product and pairwise-coprime, square-free pieces.
- By inspection:
  - The Gauss argument holds. `b`'s full-support image gives `g` p-integral with `v(cont g)=0`,
    hence `r` p-integral. `a`'s skipped-prime check gives `s` p-integral.
  - An `ā` that projects to zero is caught (`gcd.rs:649`).
  - Unlucky points are skipped on the leading coefficients.
  - Unlucky high-degree images only raise the degree, so a constant image is a proof.
  - Every non-constant candidate is checked by exact division over Q.
  - The docs skip the step that shows `s` is p-integral (NOTE-level).
- A decline is read as "keep the key" everywhere, and nothing reads coprimality for a sign.
- Mutant **rX-m2** (an inconclusive projection read as coprime): run 48714142030 red on
  `a_factor_shared_past_the_keys_variables_is_found_not_projected_away` and on nothing else.
  Teeth confirmed.

**3. The memo cannot change an answer — FALSE (M2).**

- Digest collision (128-bit), the work bound, thread nondeterminism: nothing found. The gcd's
  answer is still verified by exact division (`form.rs:1188`), so even a colliding hit cannot
  produce a wrong form. It can only change the canonical form, or freeze the node.
- The parameter D-tab: probe run 48713330449 (the `sym/lowterms-review-X-dtab` branch, opt-level
  as hosted) read:
  - `[172, 8]` alone;
  - `[172, 8]` after the literal D-tab in the same thread, with the memo on;
  - `[172, 8]` with the memo off;
  - `[172, 8]` after the literal D-tab in another thread;
  - `[172, 8]` twice in one thread.
- The literal reads `[174, 6]` every time. So the memo does not move this document. Its split runs
  with `SymRetry::none()` (`m10_8_harness.rs:206-213`), so no wider ring is ever asked, and M2's
  mechanism cannot be the cause.
- Pin history: `[178, 2]` was pinned at `97340a8e99` and re-pinned `[172, 8]` at `9f56ac2e9e`. The
  only code between those commits is `e02d8a82a9`, the sorted product.
- Run 48715110851 replays the same sequences at `97340a8e99`, and it also reads `[172, 8]` in
  every sequence. So neither the memo nor the sorted product produced `[178, 2]`. No in-process
  order I tried reproduces it, and the reading most likely came from an older tree or a different
  run. **Cause not reproduced; not a defect of this head** (*likely*).

**4. The speed-ups are exact — holds.**

- Wrote `rX_probe_the_sorted_product_refuses_where_the_loop_does`, a differential of `mul_sorted`
  against the inserting loop: 300 random operand pairs with up to 90-bit coefficients, at ring bounds
  96/128/160/200/256. All 1 500 agree, 1 186 of them refusals.
- Brown's map grouping (`dcdc9d7335`) builds the same descending groups. The old linear scan sorted
  descending, and the keys are unique.
- `reduce_roots`' single map sums each monomial's products in the old per-term order, and the
  products of a monomial times a polynomial never merge among themselves.
- `mul_crossed`: see n3.
- Mutant **rX-m4** (the sorted product's sums reversed): run 48715199470 **survives**: baseline
  reds only. No suite row pins the summation order. My differential is the only row that would
  catch it.

**5. The budget is honest — mostly.**

- The split is explicit: `WORK_PER_TERM = 128` at `sym.rs`, `max_work()`, the door's 512 at
  `replay.rs`.
- Refusals are loud: `Poly::mul` and `reduce_roots` note `Budget` and freeze; a gcd past its work
  declines.
- The replay docs state the measured cost (109 s against 61 s over the corpus).
- But the docs overstate what `max_work` bounds (m4).

**6. No proof lost; every re-pin honest — holds, apart from m5 and one non-shipped-tier loss.**

- The census: I pulled both runs' logs and diffed them. Runs 48706318049 (main at the merge base,
  `836e406b68`) and 48706329261 (`1aa94cf774`, whose `crates/geom-core` and `src/` equal the
  head's) total **60.6 s and 109.2 s**.
- No document has a proof kind below main. `die` moves `MarginIdentity` 24→40 and
  `CarrierVerdict` 6→10. Everything else is a re-labelled recourse (`Budget`→`OneConstruction`).
- Spot check: the literal D-tab reads `[174, 6]` (run 48713330449).
- Re-pins read:
  - decide_3 `[160,20]→[180,0]`, `[103,5]→[108,0]`, `[235,8]→[243,0]` (gains);
  - m10_9 `Buys(4→0)`, `Buys(58→77)` (gains);
  - sym_9 1436→1517 (gain);
  - the retry/freeze fixtures re-cut at 64 and 16 terms, which still exercise retry and freeze;
  - the bracket duplicate at `2e3·ε`;
  - the quiet-law row (filed as its own item).
- One loss, in a non-shipped tier: decide_4's "trade" row
  (`the_split_spelling_is_what_the_quotient_trades`). With the dial off, `off` moved from
  `"proven"` to `"refused"` (the dial-off tier no longer meets the split spelling). It is
  documented, and the shipped tier is unchanged.
- The un-ignored suite does not build under the workspace features (M1), so "green" is
  unestablished for `signed`'s feature-gated rows.
- Base run 48715149189 (head plus the one-line `signed.rs` fix): two un-re-pinned profile rows red (M1).

**7. The tests have teeth — partly.**

- Projection fallback (m2): caught by its unit row only.
- Root relation dropped (**rX-m1**: `Cx::is_root` false): run 48714999648 goes red on 19 rows
  beyond the baseline, among them:
  - `coincidence_door::a_filleted_box_proves_its_turn_at_every_corner`;
  - `sym_rule_e_rows` ×2;
  - `sym_9_retry_rows::the_rule_e_loss_is_closed_at_the_first_attempt`;
  - rule D's rows;
  - `sym_root_rows` ×4.

  Teeth confirmed.
- Memo keyed without the work bound (**rX-m3**): run 48714451402 shows **no row catches it**. The
  only reds are the 3 census rows that also red on m2, i.e. the baseline.
- Products summed in another order (rX-m4): run 48715199470 survives. No suite row catches it.
- No row pins the memo's key at all. My M2 probe is the first row that would.

**8. The docs are honest — no (m2, m3, m4, m5, m6, n1).** The Gauss argument and clause (i) are
right.

## Spec deviations

- The constant-root factor-two split (n4) is undisclosed in the item.
- The memo is keyed narrower than the item's own description suggests: "a pure function", key
  "(numerator digest, key digest, work bound)" (M2).
- The rest matches the item: the denominators are not rationalised over parameters, and the door
  is at 512.

## Style (questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8)

- **Q1** `form.rs:955-962` vs `form.rs:987-994`. `Form::mul` and `Form::mul_crossed` carry the same
  reduce → settle → `within` → fallback block, differing only in the fallback (`settle` with roots
  off, against `held`). It is one rule spelled twice. *sure*
- **Q1** `gcd.rs:453` `variables` vs `form.rs:1314` `indets`: the same sorted, deduplicated
  indeterminate list, written twice in two modules of one feature. *sure*
- **Q1** `content` names two different things: `form::content` (the shared monomial,
  `form.rs:1415`) and Brown's univariate content closure (`gcd.rs:357`). *likely*
- **Q2** `settle_gcd`'s doc (`form.rs:1290-1296`) asserts purity, and that assertion is what
  licenses the memo's key. It is the comment doing the code's work, and it is false (M2). *sure*
- **Q2/Q4** The four-source argument is now cited from `manifest.rs`, `root.rs` and `trig.rs` as
  `[Form]`'s "why the zero test stays a theorem". The references are prose anchors to a heading
  inside a type doc, which no link checker reads. *likely*
- **Q3** The memo is tested by nothing (rX-m3 survives). Nothing tests `Keys`' pairwise
  coprimality, `Form::add`'s no-square claim, or `rationalize_constants`' non-zero-norm guard
  directly in `form.rs`; `form.rs`'s unit tests are all `Poly`-level. *sure*
- **Q4** Rule E's retirement was swept in `root.rs`, `trig.rs` and `manifest.rs`, but not in
  `sym.rs:1716-1730`, `profile.rs:159`, `rational.rs:375` or `sym_rule_f_interval_rows.rs:53` (m6).
  It is a half-fix. *sure*
- **Q5** `Form`'s headline invariant ("pairwise-coprime keys", "no key shares a factor with the
  numerator") is stronger than what the code keeps across products (m3) or past a declined gcd.
  *sure*
- **Q6** `WORK_PER_TERM = 128` ("the mitre's ratio rounded to a power of two") and the door's 512
  are measured constants. The mitre row at 512 guards that 512 suffices. Nothing reds if 128 drifts
  (64 would still pass the 30 810-pair walk at 512). *likely*
- **Q6** The thread-local memo cap `1 << 14`, `SORTED_PRODUCT_PAIRS = 1024`, `DIV_STEPS_CAP = 1<<16`
  and the projection's `take(2)` primes are unexplained knobs that nothing varies. *unsure*
- **Q7** A memo in a thread-local that outlives every session is the shape that M2 came out of. The
  tree's other memos live in `Session` and are dropped with it. *likely*
- **Q8** I read `form.rs` (1 825 lines) and `gcd.rs` (881) end to end. `form.rs`'s module doc opens
  mid-thought ("**The documented limits.**" as the first line of the module doc), and the lowest-terms
  paragraph sits after it. *likely*

## Executed

| what | run | branch / sha | result |
|---|---|---|---|
| local unit probes: memo ring bound, keys coprime, root square in a sum | local | `sym/lowterms-review-X` | 3 red (M2, m3, m2) |
| local differentials: sorted product, planted-factor gcd, 20 000 random trees | local | `sym/lowterms-review-X` | green |
| local lib tests with `sym-profile-testing` | local | head | E0061 (M1) |
| local rustdoc `-D warnings --document-private-items` | local | head | 2 new errors (m1) |
| D-tab order probe | 48713330449 | `sym/lowterms-review-X-dtab` `01bf682cb6` | `[172, 8]` in every sequence; literal `[174, 6]` |
| D-tab at `97340a8e99` | 48715110851 | `sym/lowterms-review-X-pre` `aec5ffe503` | `[172, 8]` in every sequence |
| rX-m1 root relation dropped | 48713760059 (build broke on M1), 48714999648 | `sym/lowterms-review-X-m1` `4e401b666b` | 19 reds beyond baseline, the mitre row included |
| rX-m2 projection fallback skipped | 48714142030 | `sym/lowterms-review-X-m2` | 1 red beyond baseline (the shared-factor row) |
| rX-m3 memo without the work bound | 48714451402 | `sym/lowterms-review-X-m3` | survives (baseline reds only) |
| rX-m4 sorted product summed reversed | 48715199470 | `sym/lowterms-review-X-m4` | survives (baseline reds only) |
| base (head plus `signed.rs:630` fix) | 48715149189 | `sym/lowterms-review-X-base` `6502c7bb4c` | mitre row green; 2 `sym::profile` rows red (M1) + 3 baseline |
| census logs re-read | 48706318049 / 48706329261 | lane's | 60.6 s / 109.2 s, no proof kind lost |

The baseline reds are the same 3 on every run:

- `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
- `recourse_roster::every_decided_name_is_read_and_every_site_is_listed`
- `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`

They come from main: `recourse_roster.rs:173` on the merge base still lists `sym.rs: sign_within`
after `sym/valuation` moved it to `sym/scalar.rs`.

No other review lane's branch, scratchpad or comments were read.
