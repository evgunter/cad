# PR 8532 — blinded correspondence coding (rule 6 instrument)

Inputs read: `docs/DUAL-REVIEW-PROTOCOL.md` rules 5–7, `A.md`, `B.md`. No
source file was opened; no finding needed one to decide dedup. Rule 6(e)
(fair pair) is not coded here.

## 1. Verdicts

| | Verdict on the ladder |
|---|---|
| A | NOT-MERGEABLE-AS-IS (states "everything else is APPROVE-WITH-FIXES grade") |
| B | APPROVE-WITH-FIXES ("No MAJOR") |

## 2. Counts as each report labels them

| | MAJOR | MINOR | NOTE | Style bullets |
|---|---|---|---|---|
| A | 1 (M1) | 8 (m1–m8) | 6 (n1–n6) | 10 (one is "see n3", one is a class note for m2/m3) |
| B | 0 | 5 (1–5; item 1 holds four sites) | 9 (6–14; items 6, 7, 8, 10, 12 are claim confirmations that assert no defect) | 14 |

## 3. Correspondence table

Abbreviations: DEM = the report states it was demonstrated by execution;
INSP = the report states by-inspection; "unlab." = the report gives no
label and the entry after it is how the text reads. B's MINOR 1 is one
labelled item naming four sites; the sites are written 1a (`enclosure_hull`),
1b (`plain_constant`), 1c (`zero_everywhere`), 1d (`store.rs` dt/dp).

### MAJOR, MINOR and NOTE findings

| # | Finding | A item (severity) | B item (severity) | Coding | Class | A demonstrated | B demonstrated |
|---|---|---|---|---|---|---|---|
| F1 | `certified_endpoint_census` row red on the head: `Interval::copysign_kink` makes a third endpoint read, pin says 58, tree reads 59; row is outside what the PR gate ran | M1 (MAJOR); also "Silent: M1" under Spec deviations | — | UNILATERAL-A | code | DEM (red on head, green on merge base, green again with the read hoisted) | — |
| F2 | `SolveScalar::zero_everywhere` for a dual is a selection that reads every tangent slot, so a K-slot build can take another branch than the one-slot build; "slot i is the one-slot build" cannot hold through it; body lists it as a formula site | m1 (MINOR); "Silent: m1" | — | UNILATERAL-A | contract-API | DEM at the function, INSP for a build (A's own split; "No document-level witness") | — |
| F3 | `Kink::apply`: a settle applied to slot 0 only survives all four of the author's `slots` rows | m2 (MINOR) | — (B item 7 reports a different mutant, "the decision applied to slot 0 only", as red on the author's rows, and reads the decoration cap by inspection; it raises no gap) | UNILATERAL-A | test-gap | DEM (surviving mutant, red under A's pushed row) | — |
| F4 | `stackup.rs` `Record::read`: restoring the positional `measured.deriv` passes every existing row; nothing exercises `BindingViolation::Options` | m3 (MINOR) | — (B items 9 and 10 describe the reader and the mapping, "Read, not mutated"; no gap raised) | UNILATERAL-A | test-gap | DEM (surviving mutant, red under A's pushed row) | — |
| F5 | `impl<T: Real> Tangent<T> for T` (and `for Slots<T, K>`) admits `Dual<Dual64>`, `Dual<Sym<f64>>`, `Dual<Dual64, Slots<Dual64, 4>>`; the module doc's "nothing else is a dual" has no sentence for them | m4 (MINOR) | 11 (NOTE) | BILATERAL — severity divergence MINOR / NOTE | contract-API | DEM (compiles and runs) | INSP |
| F6 | `eval/memo.rs:30` "spec D2/D4" became "spec D4/D4" through the merge's alias rename | m5 (MINOR) | 2 (MINOR) | BILATERAL — same severity | doc-or-claim-only | DEM | DEM |
| F7 | Stale text after the trim and the one-seed premise: PR body "2, 4 and 8 only" against {4, 8}; `m10_4_seed.rs` "two slots carry both"; `eval/mod.rs` "exactly one binding gains tangent 1.0"; `dual.rs` first paragraph "one scalar parameter" | m6 (MINOR) | 4 (MINOR) | BILATERAL — same severity | doc-or-claim-only | INSP | INSP |
| F8 | Evaluator-level rows run K = 4 at f64 only: no K = 8 and no interval base through the evaluator; the fixture's tangent digest fed no tangent for the interval dual | m7 (MINOR); Style bullet 3 | 3 (MINOR) | BILATERAL — same severity | test-gap | DEM ("by my rows passing where none existed") | DEM ("measured on the tree"; rows pushed, green) |
| F9 | `dual.rs` `sqrt` forms `r + r` inside the per-slot closure, so the module's "value-side factors are computed once" is false there; bits unaffected | m8 (MINOR) | Style bullet 5 (`dual.rs:916`, "sure") | BILATERAL — severity divergence MINOR / Style | doc-or-claim-only | INSP | unlab.; by reading |
| F10 | Two further geom-core rows red on the head are main's: they fail identically on the merge base | n1 (NOTE) | — | UNILATERAL-A | doc-or-claim-only (informational; not this PR's defect) | DEM | — |
| F11 | The trim to {4, 8} was made inside the merge commit and shows only in its combined diff | n2 (NOTE) | passing, inside MINOR 2 ("`git show --cc` ... the merge's own line: the `D2`→`D4` alias rename for the K = 2 trim"; "I read every other line the merge wrote") | BILATERAL — NOTE / passing mention | doc-or-claim-only (informational) | unlab.; read of the merge's combined diff | inside a DEM item |
| F12 | The cost claim that chose {4, 8} is neither guarded nor reasoned at its site; the figures live only in the PR body | n3 (NOTE); Style Q6 "see n3"; Spec deviations "the K = 2 figure is in the body only" | 5 (MINOR); 13 (NOTE, partial re-measure) | BILATERAL — severity divergence NOTE / MINOR | doc-or-claim-only | unlab.; timing re-measured at opt-level 1 (same order as the body), the unguarded claim by reading | INSP (item 5); item 13 executed, stated as neither confirming nor refuting |
| F13 | DUAL-DESIGN DL2 still names `impl<T: ContentBits> ContentBits for Dual<T>` | n4 (NOTE) | — | UNILATERAL-A | doc-or-claim-only | unlab.; by reading | — |
| F14 | The seal impls admit any `D`; both call it harmless | n5 (NOTE) | 11 (NOTE), last clause | BILATERAL — same severity | contract-API | unlab.; by reading | INSP |
| F15 | `verbs/src/mono_anchors.rs` anchors `Dual<f64>` only; the first K-slot caller code-generates those doors in editor-core | n6 (NOTE) | — | UNILATERAL-A | code | unlab.; by reading | — |
| F16 | `SpanLocate::enclosure_hull` reading the other operand's slot 0: no row of the PR fails | — (A pushed a span-door row and reports span hull/clip "stay in their slots" in Claims 2, but states no gap; see section 6) | 1a (MINOR) | UNILATERAL-B | test-gap | — | DEM (surviving mutant, red under B's pushed row) |
| F17 | `SpanLocate::plain_constant` reading slot 0 only / `each` short-circuiting: no author scalar row fails | passing, Claims 10 ("`each` short-circuit: red only on my `plain_constant` row at scalar level, and on the memo rows") and Rows pushed | 1b (MINOR) | BILATERAL — severity divergence unlabelled passing mention / MINOR | test-gap | unlab.; executed (mutant, own row red) | DEM (surviving mutant, red under B's pushed row) |
| F18 | `zero_everywhere` reading slot 0 only: no row of the PR fails at that site | passing, inside m1 ("The corpus never reaches it") and Rows pushed (`a_normal_moving_in_any_one_slot_is_not_aligned`, "pins m1's every-slot read") | 1c (MINOR) | BILATERAL — severity divergence passing mention inside a MINOR / MINOR (see section 6) | test-gap | row pushed; A states no mutant against it | DEM (surviving mutant, red under B's pushed row) |
| F19 | `store.rs` per-slot dt/dp has no K-slot row | Style bullet 10, class note ("`store.rs`'s per-slot dt/dp (no K-slot row; I did not write one)") | 1d (MINOR) | BILATERAL — severity divergence Style / MINOR | test-gap | by reading; no row written | DEM (surviving mutant, red under B's pushed row) |
| F20 | n > K chunking is not in the tree: nothing splits a request, it refuses; body says "expressible", dispatch says "splits" | — | 9 first sub-bullet (NOTE); "Silent: ... the chunking wording" | UNILATERAL-B | doc-or-claim-only | — | "Read, not mutated" (INSP) |
| F21 | No row runs past the count at a K-slot scalar (5 parameters at K = 4) | — (A executed that case in Claims 5 and pushed `five_parameters_refuse_at_four_slots_and_bind_at_eight`, without stating that no row existed; see section 6) | 9 second sub-bullet (NOTE) | UNILATERAL-B | test-gap | — | unlab.; by reading |
| F22 | Corpus documents hold up to 106 continuous parameters, so ⌈n/K⌉ is 14 builds at K = 8; flagged for the request unit | — | 14 (NOTE) | UNILATERAL-B | doc-or-claim-only (forward note; no defect asserted) | — | unlab. |

Merges made under rule 6(c):

- F7: A m6 and B 4 are each a list of stale statements; four entries are
  common, A alone has the body's "Slots of 0, 1 or an uncompiled count"
  pair, B alone has `dual.rs:226`. One defect: text not updated with the
  change.
- F8: A m7 and B 3 name the same three holes (K = 4 only, f64 only, the
  value-only interval fixture). A alone adds "the corpus row seeds only
  each document's first four parameters"; A's Style bullet 3 ("the
  fixture's two `ValueChannelBits` impls had drifted (m7)") is the same
  fixture defect and is folded in.
- F12: A n3, A's Style Q6 bullet, B 5 and B 13 are one unguarded cost
  claim plus each side's re-measurement of it.
- F5 and F14 are kept apart although B puts both in item 11: A labels them
  separately (m4, n5) and they are different impls.
- B's MINOR 1 is split by site (F16–F19) rather than merged with A's m2 and
  m3 into one "site with no failing row" class; the other reading is in
  section 6.

### Claim confirmations (no defect asserted; not counted as findings)

| Claim | A | B | Agreement |
|---|---|---|---|
| One slot unchanged | Claims 1, executed (1,039 + 105 runs) | 6 (NOTE), executed (1,039 + 159 runs) | both HOLDS; B notes no node in its set failed, A's set includes 12 refusals |
| Kinks decided on values only; an f64 kink row can fail | Claims 3 | 7 (NOTE) | both HOLDS |
| Memo key and priors | Claims 7 | 8 (NOTE) | both HOLDS |
| Seeding refusals, no swallowed refusal | Claims 5, executed | 9 (NOTE) body, "Read, not mutated" | both HOLDS |
| One production reader, now by parameter | Claims 6 | 10 (NOTE) | both HOLDS, each lists its sweep's blind spots |
| Gate run 49025270347 green on the frozen head | Claims 11 | 12 (NOTE) | both; A adds the local full-suite count 1425/1428, which is F1 and F10; B states the full suites "ride the gate" and did not run them |

### Style findings that correspond across reports

| # | Finding | A | B | Coding |
|---|---|---|---|---|
| S1 | `Dual::constant`/`variable` beside `still`/`seeded(_, TangentSlot(0))` | Style bullet 2 (sure) | Style bullet 1 (sure) | BILATERAL |
| S2 | The slot count stated in several places (`Tangent::SLOTS`, `SeedScalar::SLOTS`), with `seed`'s `None` and the const giving two refusals kept in step by convention | Style bullet 1 (likely) | Style bullet 2 (likely) | BILATERAL |
| S3 | `Kink::Hull` constructible at f64 and answered by `tangent_hull` returning NaN; `copysign` passes `self.deriv` twice | Style bullet 5 (likely) | Style bullets 3 (unsure) and 4 (likely) | BILATERAL |

Style bullets already carried by a row above: A bullet 3 (F8), A bullet 8
(F12), A bullet 10 (F19), B bullet 5 (F9).

Remaining style items, A only: `Seeding(Vec<(TangentSlot, VarId)>)` stores a slot equal to its index; `seed_env` guarded by `is_empty` twice and `PriorRefusal` using "slot" for a second thing; the memo row never asserts a cross-seeding run reused anything; `dual.rs` header 203 lines in a 3,080-line file; `dual_slots.rs` re-running the unseeded one-slot build once per empty slot (second half of bullet 3); the pointer to `PlaneUnitTarget` in the class note.

Remaining style items, B only: `TangentSlot(pub usize)` answered by `Option` at run time where `D` is known; `Compiled` as a public name says nothing about slots; `Evaluation::seeding()` beside a public `deriv` field makes "ask by parameter" a convention; `analysis.rs:841` puts a 0-based index beside a count; `max_kink`/`min_kink` four near-copies; `feed_node` digests a failed node as the constant 1; no shared alias for the four-slot type; pre-existing `dual.rs:1290-1297` "at least for now" against DL1; `tangent_digest_nodes` a second walker beside `value_digest_nodes`.

### Totals

MAJOR / MINOR / NOTE-level findings after dedup (F1–F22): 11 BILATERAL
(F5, F6, F7, F8, F9, F11, F12, F14, F17, F18, F19), 7 UNILATERAL-A (F1, F2,
F3, F4, F10, F13, F15), 4 UNILATERAL-B (F16, F20, F21, F22).

Style-only: 3 BILATERAL (S1–S3); 6 items A only, 9 items B only.

## 4. Tally candidates (rule 6 (a) through (d))

- **F1 — A's M1, the `certified_endpoint_census` row red on the head.**
  Qualifies: (a) raised as MAJOR by A and B never mentions the census row,
  the endpoint count or the third read at any severity (B's nearest text is
  a Style bullet on `dual.rs` `copysign_kink(..).apply(self.deriv,
  self.deriv)` and one on `max_kink`/`min_kink`, both about other things,
  and a statement that the gate is green); (b) class code, a production
  read that a pinned census counts; (c) one item, nothing merged into it;
  (d) stated as DEMONSTRATED: red on the head, green on the merge base,
  green again with the read hoisted.

There is no other MAJOR in either report, so no MAJOR is excluded by a
clause.

## 5. Unilateral MINORs each direction

A only:
- m1 (F2): `zero_everywhere` is a tangent-reading selection; the slot-i claim does not hold through it.
- m2 (F3): `Kink::apply` settle-on-slot-0 mutant survives the author's rows.
- m3 (F4): `stackup` `Record::read` positional-read mutant survives; `BindingViolation::Options` unexercised.

B only:
- 1a (F16): `SpanLocate::enclosure_hull` has no row that fails when it reads the other operand's slot 0. This is one site of B's four-site MINOR 1; the other three sites are bilateral through passing mentions in A.

No labelled B MINOR is unilateral as a whole item.

## 6. Unsure how to code

1. **Granularity of the "no failing row" findings (F3, F4, F16–F19).**
   Reading taken: one finding per site, since each needs its own row and
   each report demonstrates its own with a separate mutant; this gives A
   two unilateral test-gap MINORs (m2, m3) and B one unilateral site (1a).
   Other reading: one underlying defect, "new K-slot sites and arms with
   no row that fails when they are broken" (A's own class note names it so
   for m2/m3), described through six sites; then A m2, A m3 and B 1 are a
   single BILATERAL MINOR and the totals become 9 bilateral / 5
   unilateral-A / 3 unilateral-B. The tally is the same under both.
2. **F18, `zero_everywhere`.** A and B both land on this function with
   different complaints: A that reading every slot makes it a
   tangent-dependent selection (F2), B that nothing fails if it reads only
   slot 0 while "the code is right by inspection". Reading taken: two
   findings; F2 unilateral-A; F18 bilateral because A says "the corpus
   never reaches it" and pushed a row that pins the every-slot read.
   Other reading: A's sentence is about its own probe's reach, not a
   test-gap finding, so F18 is UNILATERAL-B. A third reading folds F2 and
   F18 into one bilateral "this site is unpinned and undecided" finding;
   not taken, because B asserts the code right where A asserts a claim
   broken.
3. **F16, `enclosure_hull`.** A pushed
   `the_span_door_and_the_harmonic_composite_agree_slot_for_slot` and says
   in Claims 2 that span hull/clip stay in their slots, but never says an
   author row was missing; A also reports "zip reads other slot 0" as red
   on the author's rows, where B reports the hull-specific mutant green on
   them. Reading taken: UNILATERAL-B. Other reading: A's pushed row is a
   mention of the same gap, making it BILATERAL.
4. **F21, past the count at K slots.** A ran five parameters at four slots
   (Claims 5) and pushed a row for it under m7's heading "my rows passing
   where none existed", but the text of m7 lists other holes and not this
   one. Reading taken: UNILATERAL-B at NOTE. Other reading: BILATERAL,
   folded into F8.
5. **F3 against B item 7.** B reports "the decision applied to slot 0
   only" in `Kink::apply` as red on four author rows; A reports "a settle
   applied to slot 0 only" as surviving them. Reading taken: different
   mutants in one function, and B raises no gap, so UNILATERAL-A. Other
   reading: B addressed coverage of `Kink::apply` and found it adequate,
   which is a mention of the same ground; rule 6 codes what was raised, so
   it stays unilateral, but the two statements should be read side by
   side.
6. **F1 class and form of demonstration.** Class could be read as code
   (an added endpoint read) or as a stale test pin; both are inside 6(b).
   The row is red in A's local run, not in the PR's CI run, which did not
   execute it; coded as a red probe under 6(d). B's "the gate is green on
   this exact SHA" and "the full suites ... ride the gate" are not coded
   as a mention of the finding.
7. **F5.** Same finding, one factual difference: A says the
   `Tangent`/`Slots` breadth is new with this PR, B says "the base had the
   same breadth". Coded BILATERAL with the divergence recorded; class
   contract-API, with a doc-only reading available since both tie it to
   the "nothing else is a dual" sentence.
8. **F9 class.** Coded doc-or-claim-only because both reports frame it as
   the module doc's statement being false with bits unaffected; a code
   reading (K redundant interval additions per root) is available.
9. **F8 and rule 6(d).** Both label it DEMONSTRATED, but what was executed
   is new rows passing, not a red probe. It is a MINOR, so the tally does
   not turn on it.
10. **Fixture duplication in Style.** A's "the fixture's two
    `ValueChannelBits` impls for a dual had drifted" and B's
    "`tangent_digest_nodes` beside `value_digest_nodes` ... the kind that
    drifts" are both about duplicated fixture code that drifts, on
    different pairs. Reading taken: not the same item (A's folded into F8,
    B's listed as B-only style). Other reading: one bilateral style
    finding.
11. **Claim confirmations.** B numbers items 6, 7, 8, 10 and 12 as NOTEs,
    A carries the same content in an unnumbered Claims section. They
    assert no defect and are tabled separately, outside the totals;
    counting them as bilateral NOTEs would add 5 to the bilateral count
    (6 with the seeding confirmation in B item 9).
