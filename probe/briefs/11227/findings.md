# Review of PR 11227 at a611d28ba63d38a641c9eac87222567eb5d78b21

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no false proof and no certified leaf lost. Two statements in the shipped docs are wrong: one about order (M1), one about time (M2).

Probes are on `refs/heads/review/a-wider-ring-in-the-ladder` (d0e871d13a1, never merge). That branch also merges `boxfinish/the-sine-and-cosine-of-an-arcsine`, with a one-number compile fix.

"Without the ring" below means the head with `SymRetry::kept_atom()`. By reading, that equals main; **I did not build the merge base**.

## MINOR

**M1. Whether an ask is answered does depend on what was asked before it (claim 2).** DEMONSTRATED, sure.
- **What the doc says:** `crates/geom-core/src/sym.rs:5172`, "whether an ask is answered turns on the ask alone, and not on what was asked before it".
- **Cause:** `walk` (sym.rs:5234-5247) writes the root's `turn::settle` stop on the root node's `lost_*` mark. If that node is later part of another margin, it counts as stopped and is rebuilt and counted. In the other order it is taken free.
- **At the shipped `RING_WORK` and drive budget:** one margin is proved when asked alone (`Early`, attempt 3, 8,388,520 units). It is left open when its part `(sin(π/6)·A·x + B·x)·poly` was asked first (`probe_the_roots_fold_makes_the_order_count`). I tuned that margin to sit just under the bound, so the window is narrow.
- **In 12,000 drawn cases without algebraic functions:** no proof changed, and the work count differed 6 times. A second hunt, with them, was cut at its time limit after case 3890 of 12,000: 3 cases differed in work, none in proof.
- **Confirmed:** with the note removed, the four differing cases I re-ran agree and the lost proof returns.
- **The note looks unneeded.** All 240 `sym::` rows and the hunts stay green without it, and by argument a fold that reaches zero never stops at the bound. So the body's "no ask needs it" holds, and the note is what breaks the order claim.
- `an_ask_comes_to_the_same_work_in_any_order` cannot see this: its generator draws no twelfth of a turn.

**M2. The time given for `RING_WORK` does not hold for every form (claim 8).** DEMONSTRATED, sure.
- `rational.rs:449-465` counts one unit for any dyadic coefficient step. Typed digits that are only added and multiplied are all dyadic.
- At opt-level 1, a dyadic ask of 7,524,992 units took 4.1 s (0.2 s without the ring). A non-dyadic ask of 6,927,973 units took 0.35 s.
- So the bound is about ten times looser in time for dyadic forms. `drive.rs:404`, "some five seconds of a dev build", was read off one kind of form.
- The work is still bounded; only the figure is wrong.

**M3. `drive.rs:367`, "On documents it costs nothing that shows", is wider than its evidence.** BY-INSPECTION, likely. The body reports the tour about 5 % slower and 17 of 2,952 draws over twice the time, and this PR files a row on that price. The sentence is true of the documents it lists.

**M4. No row holds the clearing of `ring_past` when an identity is registered.** DEMONSTRATED, sure. My mutant 19 drops `ring_past.clear()` in `state` (sym.rs) and all 240 rows and the hunts stay green. By reading, an ask past the bound would then stay unanswered after a registration that could prove it.

## NOTE

**N1. Wide-box fillets now reach an older false flip.** DEMONSTRATED, sure for one draw.
- With the ring, 3 of the 40 fillet draws of seed 1 end in `FlipCrossing` at `ChartSingularityRead::AtVertex` (Positive to Zero), and 2 in `Parted`. All five have 12 rounded edges, and all were `Undecided` without the ring.
- For draw 11 the same flip appears **without the ring** at ±1e-12, so the PR does not cause it. A flip at that width is almost certainly not a real crossing. I found no tracker row for it; the nearest is `work/boxfinish/a-box-certifies-a-lifted-ball-whose-members-part-at-a-chart-singularitys-reading`.

**N2. One arc draw parts only with the ring** (kind 2, seed 1, draw 20). DEMONSTRATED that it parts; cause unknown.
- It parts at choice 2696: the nominal reads `SpanRead::On`, the leaf `OverlapRead::CornerMeets`. It does so at every width down to 1e-12.
- Without the ring that leaf is refused at every width too, so nothing is lost.
- Switching off each reader that acts on a proof (`one_curve`, the envelope cap, `Recorded`) changed nothing.

**N3. The kept-atom attempts have no work bound.** DEMONSTRATED, sure; older than this PR. A block joined with a turned cone (kind 1, seed 1, draw 5) takes 823 s without the ring and 908 s with it (run side by side), with the same refusal and counts. Stack samples put much of it in the kept-atom attempts.

**N4. Refused leaves can cost far more.** DEMONSTRATED, sure. Most 12-edge fillets went from under 1 s to 50-100 s and are still refused. In one of them about 20 of 25 samples were outside the form code, in the leaf's own certificates. That fits the doc's "run on to their end", but a study that splits pays it at each leaf.

**N5. `docs/K-REPORT.md:2638`** describes what ships as a 256-bit ring. BY-INSPECTION, unsure: it may be meant as history.

## The nine claims

1. **No false proof:** holds. 0 false in about 28,000 drawn cases (over 110,000 asks), about 18,000 asks being known non-identities. By reading, no store is missing from the body's list.
2. **Order:** false as worded (M1).
3. **An unstopped form is the wider one:** holds in every memo check. The row's generator reaches gcds (through division), alignment, roots and closed forms, but not trig settling.
4. **Every stop noted:** no missing note found. `turn::settle`'s is unneeded, and harmful to claim 2.
5. **Readers of the mark:** no defect found, by reading.
6. **The three acting readers use the keeping door:** yes. `Recorded::of` enforces it by type; `PassedEnvelope::at` and `one_curve` are held by one row each.
7. **Nothing certified lost:** holds on 369 draws (table below). I did not check gained draws against `f64` members.
8. **Bounded work:** yes in units, not in the stated seconds (M2).
9. **Rows can fail:** the settle note's mutant survives, as does my `ring_past` mutant (M4). Every other mutant turned at least one row red: stops not noted or not carried, half-done results kept, held nodes not counted, asks past the bound not marked, the count restarted at the door, memo keys without the ring bound, and the gates on size and on asking a zero.

Claim 7, ±1e-6 to ±1e-3, one leaf, editor-core's public drive:

| shapes | draws | certify without | certify with | lost |
|---|---|---|---|---|
| turned cylinder, frustum or cone with a block | 19 | 14 | 14 | 0 |
| arc sketch with a block, half of them turned | 250 | 31 | 62 | 0 |
| fillet of a block's edges | 100 | 15 | 33 | 0 |

- 87 draws ran at the head. The other 282 ran with the arcsine lane merged in, and a few of those are documents whose nominal does not build.
- The turned solids are the thin part: the draws are slow, and cones were skipped in the second seed.

## The block-and-ball lead

**The ladder has no such cost, and `RING_WORK` was not put to the test by it.** Subtract, intersect and union over ±1e-6, with plain and typed digits:

| build | result | seconds, without and with the ring |
|---|---|---|
| the head | leaf refused | 0.6 to 1.3, same counts |
| the head with the arcsine lane | all certify | 0.5 to 0.9, same counts |

The ring attempt proves nothing here and adds no time. The 200 s intersect belongs to running the whole tier at 1024 bits, which I did not reproduce.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Most important first.

- **S1 (important, Q7).** The work count is threaded by hand through `form_in` and `walk`: `counted`, `ring_built`, `form::spend` and `spent_out` at about ten places (sym.rs:4515-4780, 4906, 5234-5250). Forgetting one shows only as an order dependence or a half-built form kept. Seven of my mutants live here. Sure.
- **S2 (important, Q3).** "The ring bound stands for the budget too" is an invariant in prose (trig.rs:363, `Session::reductions`), true only because `attempt_budget` depends on nothing else. No type or assertion holds it, and `ring_stop_rows.rs` has to clear both memos because of it. Sure.
- **S3 (important, Q2/Q6).** `DEFAULT_SYM_RETRY`'s doc (drive.rs:363-413) is some fifty lines of measurements: two sets of draws, an earlier main, the tour, the vessel, six dear asks. Nothing re-takes these numbers, and M2 and M3 are already two that mislead. Sure.
- **S4 (important, Q1).** `decide_keeping_proof` and `decide_measured_keeping_proof` (k_stats.rs:3150, 3171) stand beside `decide_reported` and `decide_measured`, differing only in what is asked. A caller who picks the plain door gets a weaker answer with no sign of it unless its consumer takes `ProofSought`. Likely.
- **S5 (Q3).** Only `Recorded::of` requires `ProofSought`. The other two acting readers call `.proven()` on it at once, and the same line would compile with the plain door and `marked_proven()`. Sure.
- **S6 (Q1).** Three names now say "proved zero": `ProofSought::proven`, `DecidedBy::Identity`, `Discharge::Proven`. The last is built from `marked_proven`, so its `Numeric` can mean "the dear attempt was not made", which its doc does not say (`crates/topo/src/coincidence.rs`). Likely.
- **S7 (Q2).** `marked_proven` (predicate.rs:3510) needs a paragraph to say what its `false` means. The name warns that something is odd, but not what. The rename touches 44 added lines for three acting readers. Likely.
- **S8 (Q4).** form.rs:1390 says each `SETTLE_GCDS` answer is held "with whether the work ran out computing it". It now holds a `Since`: stop, shortfall and units spent. The doc of `settle_gcd` repeats the old account. Sure.
- **S9 (Q4).** recorded.rs:53 documents a parameter `decided` that is now `sought`. Sure.
- **S10 (Q1).** certify.rs `residual_verdict` became generic over "the decision, or one that holds it", and two callers pass `|decided| decided` (5821, 7592). That is a type parameter and a closure for one caller's sake. Likely.
- **S11 (Q3).** form.rs:1772, "Every reader of the bound notes here", is enforced by nothing but the drawn row. A new reader that forgets fails silently as a missing proof. Sure.
- **S12 (Q7).** `Pass::retry_at` infers which kind of pass runs from the bit width. A ring retry at or below 256 bits is therefore a different pass, with none of the four limits. `SymRetry`'s doc permits that retry but does not say so. Likely.
- **S13 (Q2).** `SymRetry`'s type doc argues non-monotone reach at length, and the sym.rs module doc (around 670-690) argues it again with the same figures. Likely.
- **S14 (Q4).** `SymRetry` opens with attempts "on THREE of the four rungs"; the ring attempt uses two, which is said only at the end of the next paragraph. I found no text elsewhere that still says the ladder has two attempts. Likely.

## Ran and only read

**Ran:** the 240 `sym::` rows, 19 mutants, the drawn hunts, the timings, the drives above, and stack samples.

**Only read:** the PR body and its comment, the earlier findings, the whole diff, the E12 text, the tracker rows, and claims 5 and 6.

**Not run:** topo's unit tests, sweep's `all`, the PR's own geom-brep and editor-core rows, any whole suite, and the merge base.

**Timings** were taken on a box shared with other lanes, some under a debugger, so read them as ratios.

Nothing of mine is still running. My worktree and target directory are left in place.

---

# Decisions of the orchestrator (2026-12-27 07:35Z)

A good result: 0 false proofs in some 28,000 cases and none lost in 369 draws. Two sentences are wrong, and one of them hides a fault. Everything below is for one fix pass. No new unit of measurement: where a cure changes which asks are answered, the two sets of draws (1,460 and 1,472 of 1,600) are run once more at the end, hosted, and nothing else is.

**M1: TAKEN, the first thing.** "An ask remembered by its expression alone is order-free" was the condition on which this form was approved, so the order dependence goes, however narrow. The root's `turn::settle` stop leaves the node's mark. If you find an ask that has to know of that stop, it travels with that ask's own result and is not written on the node. The row: your generator draws a twelfth of a turn and algebraic values too, and the reviewer's tuned margin (`probe_the_roots_fold_makes_the_order_count` on the review branch) stands as a fixture, both orders, seen red with the note back.

**M2: TAKEN, as doc now and a row for the rest.** The doc of `RING_WORK` says what is true of every form: it bounds the work, and a unit of a dyadic step takes up to ten times as long as another. It names no seconds. A P3 row: dyadic steps are counted as one unit whatever their size, with the two asks measured. Not weighed here, since it moves which asks are answered.

**M3: TAKEN** with S3.

**M4: TAKEN.** A row: an ask past the bound, an identity registered, the same ask proved. Red under the reviewer's mutant 19.

**N1: a row of its own, P2**, with the draw and its width (±1e-12, without the ring too): a box flips `ChartSingularityRead::AtVertex` where no member does. The lane that is rewriting that reader is told, and runs the draw on its head.

**N2: a row, P2**, with the draw and choice 2696. No trace here.

**N3: a row, P2** (the kept-atom attempts have no bound on their work: the turned cone and the block, 823 s). It is main's.

**N4: into the row that you already file on the price**: a refused leaf that the ring lets run on, 1 s to 50-100 s, and a study that splits pays it at each leaf. One line in the body too.

**N5:** look; if the sentence speaks of what ships, correct it.

**S1, S11: TAKEN as far as one type goes.** A form that comes out of a build carries what it cost and whether it stopped, and there is one way to take the form out, which charges the ask. If that closes most of the ten places, do it; the drawn row then guards the rest. If it turns into a rewrite of `form_in`, stop, say so in the body and file it P2.

**S2: TAKEN.** The key holds the budget, or a value that the budget is computed from in the one place that computes it. Then the prose goes, and so does clearing both memos in `ring_stop_rows.rs`.

**S3, S13: TAKEN.** The docs keep the rule, the reason for the shape of the ladder and one pointer. The figures live in the PR body.

**S4: argued down.** The two doors differ in price, and that is what a caller chooses. **S5: TAKEN**, which is what makes S4 safe: the two readers that act on the mark take `ProofSought` as their argument, so that the plain door does not compile there.

**S6: TAKEN as a sentence** on `Discharge`: what `Numeric` does not say. **S7: argued down**: the name was chosen to stop a reader from acting on it, and S5 does the rest.

**S8, S9, S14: TAKEN.** **S10: TAKEN if** the two callers that pass the identity can call a plain function; else leave it.

**S12: TAKEN.** Which kind of pass runs is said by the retry and not inferred from a width. If that is more than a small enum, one sentence in `SymRetry`'s doc instead.

Main has moved: PR 11768 (your sibling, the third method), LATHE's elliptic cylinder (PR 10460, 194 files, a new surface kind) and more. Merge it first, compile the tests of topo, sweep, geom-brep and editor-core, and run your own rows on the merged head. Then sha + body. I read the delta; no second review.
