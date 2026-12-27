# Review of PR 11768 at 3f8d13516502f891c26ca08227983b72464a22df

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no wrong sign and no form that is another number. Before the merge: the red row you already have (F1), the debug assertion's condition or its sentence (F2), and one row that tests nothing (F3).

Probes: `review/early-form-read`, 9a927c05f3 (`sym/read_early_probe_rows.rs`, `editor-core/tests/probe_early.rs`, mutants by `EARLY_MUT=1..7`; `drive` receipts in `sym::early_probe`). Never merge it.

## Findings

**F1 (MINOR, must be fixed: hosted red). READ, sure.** `a_site_turned_along_its_arc_is_placed_only_by_a_foot_with_no_reach` fails at ±1e-3, "a reach of zero", in job 160876216806. I agree with your comment: the new answer is right. A bound enters as `Numbered::Bound`, the identity test keeps it an unknown, and the door reads it at its number, so the zero is measured and not proved. `Allowance::apply`'s doc says the same. Its row doc ("Under a bound nothing is proved, and its enclosure is second order in the box") must go too. The body's Tests and Checks sections do not say that an existing row changes its answer. The slow set beyond "the added tests" was not run on this, so another row that pins "undecided" may sit there (unsure).

**F2 (MINOR). DEMONSTRATED, sure.** The debug assertion fires where no rule is wrong. `sess.reads.moved` is a fact of this session, but a value can be made in another session over another box. Probe `probe_a_value_carried_from_another_box_is_no_rules_fault`: `100·(√(x²) − |x|) + x/1000` made over `x ∈ ±0.001`, read in a second leaf whose bracket is `[300, 1000]`. The first two methods meet the value, the early form reads `[0.3, 1]`, the value `±0.1`, `moved` is false, and the build panics with "a rule rewrote it to another real". With the third method off, the same ask is undecided. With the assertion quiet (mutant 7, what a release build does) the door declines and the caller gets the value's own `Err`, so release is sound.
  Reach: I know of no drive that does this. E6 serves a node from an earlier replay only where the leaf does not change its inputs, so its brackets are equal (by reading, likely). But existing rows do carry values between leaves (`review_a_place_made_in_another_leaf_...`), and the module doc's "Where it misses the value's enclosure over brackets that no one moved, a rule is wrong" is false as written.

**F3 (MINOR). DEMONSTRATED, sure.** `an_early_form_with_no_enclosure_declines` passes with the method off (mutant 1) and with "no enclosure" made to drop what the first two methods read (mutant 5). It asserts `out.is_err()`, `asks == 1` and `by_early == 0`, which hold in all three. Mutant 5 survives every row that I ran against it (list at the end). `counts.unsettled == 1` would tell mutant 5 apart.

**F4 (MINOR, the body). DEMONSTRATED, sure.** "`cut_cylinder`, where no variable ended in four minutes" does not hold here: at one leaf, ±1e-3, opt-level 1, variables 1, 2, 3 and 5 of its 6 ended in 24.5, 24.7, 5.0 and 3.0 s, each refused. Variable 0 had not ended after 6 minutes with or without the method, and variable 4 not after 1 minute. The early form is not the cause (table below).

**F5 (NOTE). DEMONSTRATED, sure.** The method also builds forms for picks. `Asks::Pick` is asked neither the point reading nor the identity test, and then takes the whole door, so an open pick now builds an early form too (`probe_a_pick_builds_the_early_form`: settled Negative, `by_early` 1). The body and the module doc name only the refuted margin as the case where the form is missing. The effect is good. The account is incomplete.

**F6 (NOTE, cost). DEMONSTRATED.** There is no budget on time. The limits are the per-form term and degree caps and the per-rule step caps. At their end a node freezes, the form is then not enclosable, and the door goes on with what it had.
- Drawn graphs of a few dozen nodes, seed 0x33, effort 2: the row took 6.3 s without the method and 38 s with it, 32 s of that in 4,202 early asks, the worst single ask 1.4 s.
- The dearest shape in a separate timing run was rule D over `5/4·atan X` with a large `X`: 2 plain terms, 1,461 early terms, 0.15 s.
- I could not make a natural margin dear. The area of an outline of 1 to 12 arcs with a moving bulge took at most 1.7 ms, and turned or offset loops of 4 to 24 corners at most 3 ms.

**F7 (NOTE). DEMONSTRATED, sure.** Many forms are built only to be refused. `enclose_form` enters `sqrt`, `abs`, `min` and `max` atoms alone, so one `sin` or `atan` atom left in the form means no enclosure. In `cut_cylinder` none of the 52 forms asked for in variables 1, 2, 3 and 5 was enclosed.

## The claims

1. **The form is the margin's own number: holds.** I read each rule's condition:
   - A, B, D, H, G and A0 are identities of values. G's split needs `D > 0`, taken from the form's syntax.
   - F needs strict positivity, also syntactic. `atan2(0, N) = 0` needs `N ≥ 0`, and at `N = 0` the value is invalid.
   - The decision read is the only one that reads the box. It encloses over the whole bracket, and finds a place unbracketed.
   - No rule holds only up to a sign, a scale or a band. The registry is not in this walk (`WalkKind::Early`), and neither are the retries (attempt 0 only).
   - Harness: every early form valued atom by atom at the members, corners included, against the expression's own interval there, under the shipped rules and 11 sets with one rule shut. Two distinct seeds of 1,800 graphs each: 15,879 forms, about 10,500 of them other than the plain form, 236,588 valued member checks and 119,807 enclosure checks. None disjoint.
2. **The sign is each member's own: holds.** My rule shapes (select, min, max, roots of squares, quotients, arcs, copysign) through the author's checker. Early form settled, negative/positive: 14/37 and 15/23 at seed 0x11, 21/79 and 11/7 at 0x33. No conflict. The harness of claim 1 also draws boxes that end on a domain's edge. Three longer runs reached my time limit. The parts that finished showed no conflict.
3. **The exceptions: hold.** A place does not cancel against an expression equal to it at one member. Two places of one number, and two bounds, are separate unknowns, each read at its number. An opaque value cancels only with itself. A hull is an unknown keyed by its operands. A `free_identity` margin never reaches the door (`over_its_box`).
4. **Valid values alone are enough: holds.** Nine expressions at a domain's edge (`x/x`, `x²·x⁻²`, `√x·√x` across zero, `asin 2x`, `atan2(0, x²)`, `tan` over its pole and others): each with a member that has no value has an invalid value, and the method is not asked. In the harness, no member without a value stood under an answering enclosure.
5. **No zero and no proof change: holds**, by reading, and by the drawn rows, which compare Zero too. The answer is never `as_proven` (mutant 4 is killed). F1 is a measured zero where there was none.
6. See F2. In release, "declined" is what the caller sees.
7. **Cost**, one leaf, ±1e-3, one binary with a switch:

| drive | with | without | early asks | early time |
|---|---|---|---|---|
| die 60 / 80 / 100 | 15.3 / 16.1 / 15.0 s | 14.8 / 14.5 / 14.3 s | 1 / 0 / 31 | under 1 ms |
| cut_cylinder 1 / 2 | 24.5 / 24.7 s | not run | 17 / 17 | 4 / 8 ms |
| cut_cylinder 3 / 5 | 5.0 / 3.0 s | not run | 17 / 1 | under 1 ms |
| die_composed 0 / 5 | 0.47 / 1.66 s | 0.46 / 1.77 s | 10 / 2 | 2 / 5 ms |
| loft_prism 0 / 9 / 20 | 0.28 / 0.26 / 0.26 s | 0.29 / 0.26 / 0.27 s | 1 / 4 / 1 | 1 ms or less |

   Every verdict that I have both ways is the same. The runs shared the machine with other drives. The `die` runs with the method went first, so their 3 to 11 % is not the method's: its own time is under 1 ms.

8. **Mutants**, over the new rows and their neighbours:

| mutant | outcome |
|---|---|
| 1: method off | killed by 5 rows |
| 2: asked of an invalid value | killed by 2 rows |
| 3: enclosure not met with the others | killed by `a_wider_early_form_leaves_the_values_ends` |
| 4: answer marked proven | killed by `two_spellings_of_one_distance_leave_their_pad` |
| 5: no enclosure taken as the door's decline | **survives** (F3) |
| 6: the early memo kept across a moved bracket | survives the new rows, killed by 4 older `sym` rows; no new row is needed |
| 7: the assertion quiet | survives, as it should: no rule is wrong |

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The two that matter most are S1 and S2.

- **S1 (Q4/Q5, sure).** Text that this change makes false:
  - `SymRules::read_door`: "Not a rewrite and not the tier's: a read of the box, beside it".
  - `without_the_algebra`: the door "is no form-level algebra but a read of the box beside the tier". The door now reads the tier's algebra, so shutting a rule changes what the door settles, and a differential by rule no longer measures the identity test alone.
- **S2 (Q5, sure).** Sentences that still count two:
  - `read.rs`: "so both methods read it at that number", "so both methods read it there", "Neither method narrowed an invalid value", "or the two enclosures miss each other", "whose two enclosures missed", and `ends`' "The normal form is not asked", which gives the reason for one form of two.
  - `signed.rs`: `enclose_form` is "the read door's second method".
  - `real.rs`, `meet_readings`: "The door's second method ... reads past one that cancels".
  - `scalar.rs`: "its normal form included".
  - `place_review_rows.rs`: "each of the read door's two methods alone". Those rows were not extended to the third.
- **S3 (Q1/Q2, likely).** Step 3 of `read_in` is step 2 again: enclose, meet, decline, settle, count, narrow. It differs in the counter and the assertion. `form_enclosure` and `early_enclosure` are the same pair one level down.
- **S4 (Q7, likely).** The assertion stands on the third method only. The normal form is called an exact rewrite too, and its miss declines in silence.
- **S5 (Q2, likely).** The method's soundness is argued in the module doc, again in its Soundness list and again at the call. "Its enclosure is as good as its zero" is the argument, and the rest repeats it.
- **S6 (Q3, sure).** `a_refuted_margin_is_read_on_its_normal_form` and `with_the_door_open_a_refuted_margin_is_read_on_its_normal_form` keep names that say one form. The second now counts two.

## What I ran and what I only read
- **Ran**, at ε 1e-9 only: my seven probe rows and the price rows; the mutants over 11 of the PR's and older rows; all of geom-core's `sym` rows but the one ignored (227 pass at the head's behaviour); the drives above; `work.py lint` (ok).
- **Read**: the brief's files; the rules' modules for their conditions, not every line of `form.rs`, `gcd.rs` or `rational.rs`; the hosted log for F1.
- **Not done**: other ε; the press-fit table, which needs the deletion's branch; the 1,600 drawn pairs; clippy. The tracker rows that the diff touches: I read the diff of each and found nothing to correct.

---

# Decisions of the orchestrator (2026-12-27)

The verdict stands: approve with fixes. No second review; the orchestrator reads the fix pass.

- **F1, TAKEN.** As decided before: the row says both answers, now equal, and its doc says "a measured zero"; a case that still tells "no reach" from "a reach of zero", or a P2 row; siblings searched, slow rows too. The body says that an existing row changes its answer, and why. The slow set runs hosted at this head.
- **F2 and S4, TAKEN, by taking the assertion out.** The two forms are treated alike: where a form's enclosure misses what the others read, the door declines. What the assertion watched is a claim about the rules, and a claim about the rules is held by a drawn row: the reviewer's harness of claim 1 (each early form valued atom by atom at the members, corners included, and its enclosure met with the value's in one session over brackets that no one moved) goes in as that row, trimmed to a fast size, and it is red with one rule spoiled. The sentence "a rule is wrong" goes with the assertion, or moves to that row's doc.
- **F3, TAKEN.** The row reads something from the first two methods that must survive, and counts `unsettled`: mutant 5 red.
- **F4, TAKEN.** The body's sentence on `cut_cylinder` is measured again, with its opt-level and leaves, or goes.
- **F5, TAKEN.** The module doc and the body say when a form is missing: a refuted margin, and an open pick.
- **F6, TAKEN as a sentence** in the module doc: what bounds the method (terms, degree, steps), and that nothing bounds its time.
- **F7, no action.** 52 forms in a few milliseconds.
- **S1, S2, TAKEN**, all of them.
- **S3, TAKEN.** With the assertion gone, steps 2 and 3 are one step over a form: one function, given the form and its counter.
- **S5, TAKEN.** One statement of the argument, in the module doc.
- **S6, TAKEN** for the second name; the first may keep its own if it reads the normal form alone.
