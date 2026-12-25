# Review of PR 11227 at 8dea99871d

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no false zero, no proof of the narrower ladder lost, and no draw lost. The PR's head has since moved to 33ad206119. I did not review what came after the frozen head.

Rows, hunt, switches and draws are on `review/wider-ring` (5274d0f2fa, never merge). `probe/ring-review.md` lists them.

## Findings

**MINOR 1. A form handed over loses proofs that the attempt makes without it.** DEMONSTRATED, sure. (Claims 2 and 3.)
- At the drive's dials with `c = 1/3`, `c⁶·F − F·c³·c³` and `(F + c⁶) − c³·c³ − F` are proved for `F = (1+x+y+z)^9` (220 terms). They are not proved at `^10` (286 terms) or `^11`.
- An attempt handed nothing proves them at the same 256 terms, and so does one at the session's terms. The three cost the same, about 5 ms.
- Cause: handed nothing, `F` freezes at 256 terms and stands as one indeterminate on both sides. Handed over whole, it makes the product or sum above it freeze instead, differently on each side.
- So "a proof is lost nowhere for it" and the doc's "deliberate" paragraph do not hold. `a_form_taken_from_the_first_attempt_keeps_its_terms` pins the behaviour that costs the proof.
- Red row: `a_large_form_beside_a_stopped_factor_is_still_proved` (ignored).
- Nothing is lost against main, which has no ring attempt. I did not find a document that does this. On 400 prism draws, an attempt that skips nothing at the session's terms certifies the same 371. My nearest document-like shape, a squared dot product over six parameters, is proved.

**MINOR 2. Two guarantees have no row that can fail.** DEMONSTRATED, sure. Each mutant is green in `geom-core`'s 214 `sym::` lib rows and in 52 integration rows from five of its retry and symbolic modules.
- `WalkScope::drop` not restoring the budget: the session stays at 256 terms after a ring attempt, and proofs that main makes are lost.
- `ring_stopped()` removed from the alignment in `Rat::add`: `(1 + 2^-300) − 1 − 2^-300` is no longer asked.
- Rows to take, green at the head and each red on its mutant: `the_sessions_terms_stand_after_a_ring_attempt` and `a_sum_the_bound_would_not_align_is_asked_at_the_wider_ring`.

**MINOR 3. The cost claim undersamples its tail.** DEMONSTRATED, sure. (Claim 4.) Times are wall time, four processes at once.
- On my 400 draws, those whose answer does not change take 114.5 → 139.6 s (+22 %), against the stated 3.7 %. The worst is 2.2 → 10.5 s (4.8×), against 3.3×.
- Five draws make nearly all of it, at 2.9 to 4.8×. All five certified already. Repeats of two gave 1.8–2.0 → 7.9–8.9 s and 2.5–2.7 → 9.9–13.9 s.
- On the first 60 draws of each of the author's seeds I see no overhead (68.7 → 66.9 s), so the author's number is honest for those seeds.
- The changed draws go 8.9 → 47.5 s, the worst 0.22 → 10.7 s (49×).
- The doc and the body should say that about one draw in a hundred pays 3 to 5×.
- On hand-made margins that no attempt proves, the worst were 4.2 → 62 ms (15×) and 0.47 → 4.1 s (9×). I found nothing unbounded.

**NOTE 4. `reduce_per_node`'s doc is now false.** BY-INSPECTION, sure. It says "The budget and the step cap are fixed for the session". The ring attempt runs under another budget. `reductions` and `trig_closed` stay right only because the bits imply the budget, and neither key says so. My check hit this by asking at 1024 bits under two budgets, and `trig_closed` answered one with the other's form. The shipped ladder cannot do that.

**NOTE 5. Other mutants that survive the same rows.** DEMONSTRATED that they survive; `unsure` that they matter.
- The top rung never asked by the ring attempt.
- The door rung gated on the early walk's stop.
- The stop not carried over a `Reading` node, or not noted at `turn::settle`.
- Not reds by nature (cost or conservative only): `ring_door` not cleared, a found gcd not taking its notes back, the top reduction at full terms.
- My 14 s hunts showed no loss that I can pin on any of these, so some may be unreachable. No row shows that the ring attempt's top rung proves anything.
- Killed by existing rows: the alias note dropped, and the door handed early forms.

**NOTE 6. A red that main has too.** `sym::read::review_probe::random_programs_hold_every_member` fails with `CAD_FUZZ_SEED=0x6703c55c32627da9`, on main 764aeb671d as well: "INVALID DECIDED WITH UNDEFINED MEMBER", a `Select` over an `acos` out of its domain. The read door is not in this diff. A search of `work/` for the row's name found nothing, so it probably needs filing.

## The claims

1. **Nothing false: held.** 67,007 random cases (156,713 asks) gave no zero for a margin whose `f64` values differ. 1,043,523 early forms and 101,006 door forms without a stop were rebuilt from nothing at 1024 bits. One differed, and that was my check's own fault (NOTE 4).
2. **Notes: held, apart from MINOR 1.** I read the gcd, `turn`, `signed`, `manifest`, `root`, `trig` and `algebra` and found no unnoted stop. In the hunt, 11 of 1,826 ring proofs' worth of asks were lost against an attempt that skips nothing at the same terms, all at session budgets of 64 or 256 terms. I replayed two of the 11; both are proved at 4,096.
3. **Refuted as worded**, by MINOR 1. The smaller terms alone also lose proofs: at 4,096 session terms, 6 random asks are proved at the session's terms and not at 256. I replayed all six.
4. **Bounded on what I tried**; see MINOR 3.
5. **Held on what I ran.** `retried` is hashed into `NodeRecord`'s identity. I saw no comparison of it between witness and leaf, by a search and not a full trace.
6. **Held on my seeds.**
   - Prisms (7101 to 7104, 100 each): 342 → 371 certify, none lost. For all 371, the `f64` record at seven members, both ends included, equals the nominal's.
   - Curved (80 documents, a prism with a cylinder, half of them turned): 40 → 45, none lost. One goes from refused to a parted record, at the same reading where another draw parts with no retry at all.
   - "Main" here is the head with the ring attempt off, not main's own build.
7. **Docs**: MINOR 1, MINOR 3, NOTE 4 and the style items.
8. **Rows**: MINOR 2 and NOTE 5.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **Q2, sure.** "Every reader of the bound notes here, and a memo … notes it again" (`form.rs`, `ring_stopped`) is enforced by nothing. Three memos do it by hand, and a fourth would fail silently as a lost proof. The check that would enforce it exists: rebuild each unstopped node at 1024 bits and compare forms (`run` in `ring_review_rows.rs`). It went red on the alignment mutant within 14 s.
- **Q1, sure.** `refused(Refusal::Ring)`, `ring_stopped()` and `fell_short()` are three notes of a refusal under two protocols. One is a counter compared before and after. The other is a flag taken, saved and put back (`let before = take_fell_short()`). Both now run side by side in `settle_gcd`, `closed_forms` and `reduce_per_node`. The counter is the simpler one.
- **Q1, likely.** `ring_early` and `ring_door` repeat `budget_short`'s carry-to-parents, written out again at the `Reading` arm and the combine arm. Only the ring's is carried at the alias arm.
- **Q7, sure.** `form_in` takes four bools (`early`, `registry`, `first`, `wider`). `first && wider` is meaningless and nothing forbids it. `WalkKind` and the attempt already say most of it.
- **Q7, likely.** `top_stopped: &mut bool` is written by attempt 0 and read by the last, through a function that every attempt calls. The other two rungs keep the same fact on the session.
- **Q5, sure.** `OverBrackets::ring_early` says a node outside it "has the same early form at every wider bound", and `SymRetry` says the same of work with no stop. That holds at the session's terms only, and the attempt does not run at those.
- **Q6, likely.** `attempt_budget` says "no measured ask is proved at the session's own terms and not at these". Nothing takes that again, and MINOR 1 has such an ask.
- **Q4, likely.** `SymRetry::without` still gives six decisions on the bracket and twelve on the link as the reason for two masks. The new table says the ladder proves nothing on either. What the kept atoms earn today is only in `die_composed`'s row.
- **Q5, unsure.** `question.rs` asks with `SymRetry::kept_atom()`, so `Expression::proves_zero` has no ring attempt. It may be meant, but neither the body nor the ladder's doc says so.

## Ran, and only read

- **Ran**: the hunt (four seeds of 45 s), replays, two hand-made tables, eleven mutants, the prism arms (none, ring, skip nothing at full terms, members), 240 of the author's draws, 80 curved documents.
- **Not finished**: `geom-core`'s whole integration binary passed my 100 s limit, so I ran only the 52 rows above.
- **Only read**: the leaf table on documents, the 384, 512 and 2048 bit counts, peak memory, `die_composed`, and the author's hosted runs. I did not run any `editor-core` row, the new slow one included.
