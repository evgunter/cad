# PR 11958, single FULL review: decisions, then the report

Decided 2026-12-28 by the orchestrator. The review counts: 0 MAJOR, 4 MINOR, 6 NOTE. No second review; I read the fix pass.

**The change at a last-bit gap (745efebe38f, the author's own, beside the review): IT GOES IN**, on the ground that is left: at a body under a general turn two steps' ends part by a last bit (9 of 2,500 notched scenes), a member then reads the cap, and a box proves the gap nothing and reads the cover (the review's N1). The allowance that the reading already has is taken off each gap once. The body says that, and no longer that a moving ring stays open: that was wrong at `Sym<Interval>`.

- **M1: TAKEN.** The sentence is narrowed to a stretch that straddles, with a *Not yet* beside it for a step that is on the locus at some members only, and a row: P2, since 34 of 34 such boxes were left open by other readers, and that count stands in it. The row names what it needs: the pick by `structure_positive` on the record, or the step read as both.
- **M2: TAKEN.** A witness that needs two passes, written down, no seed.
- **M3: TAKEN.** A step on the line and a farther cover on the same side.
- **M4: TAKEN.** Only the seam's poses are counted. If the record cannot tell them, the row goes.
- **N1: TAKEN** with the change; `stretch`'s sentence ("at a vertex two steps share there is no gap") is true of the curve and is put right for the two evaluations.
- **N2: TAKEN** in the body.
- **N3: MEASURE FIRST.** The side with the most stretches in a real document, over a box, its share of the drive's time. Under a tenth of the drive: a sentence in the body. Over it: the form comes back to me.
- **N4**: said in the body.
- **N5: TAKEN** into the row, with the class widened (`Enters` read `Zero` too).
- **N6: TAKEN** in the body.
- **Q1: TAKEN**: one line at each of `uncovered` and `runs_cover` on why there are two, once it is read. If no reason is found, that is a P1 row (two readers of one question), and not a comment.
- **Q2: TAKEN IN PART**: the cover rule is explained in one place, and the others point at it.
- **Q3 (the ring's allowance)**: the row asks the run through `of_chart`, as the reviewer's probe does, and not only the gap.
- **Q5: TAKEN**: a name that says the widest gap.
- **Q7**: the fixpoint stays, for the reason that M2's row now pins. The `??` is written out.

---

# Review of PR 11958 at 41c1811be42

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no certificate that this PR newly gives over a member that reads otherwise, no lost certificate, and no `f64` reading that moved. The fixes are one false doc sentence, two weak rows, and one count whose message does not say what it counts.

My rows, main-against-head switch, mutants and draws are commit `23ddc725808` on local branch `rv/11958-probes`, in worktree `/home/user/rv-11958`. Not pushed. The crate is in `probe/review-11958/`, and the unit probes are the `rv_*` tests in `shared_run.rs`. That commit instruments `shared_run.rs`, so it must not be merged.

## MINOR

**M1. The module doc promises an opening that one kind of box does not get.** DEMONSTRATED (unit), sure.
- The doc says that a side "that some members' boundary covers and others' does not holds both readings in one end … and is left open otherwise". That holds only where the *stretch* straddles.
- Whether a step is *on* the locus is picked by `structure_positive`, off the record. The step is then no cover for the whole box, and the cap stands, decided.
- Example: an edge off the locus by 3 ± 0.5 ε. Members read `Run Zero` or `Run InBand`. The box reads `Straddles` on both sides with **0 escalations**. The same happens at 3.5 ± 0.5, 4 ± 2 and 5 ± 2 ε.
- Main does the same, so it is not a regression, and it parts rather than certifies falsely.
- I tried to reach it with sliding rods (family 8). All 34 boxes were left open by other readers, such as `EdgePairPose::Offset` and `TangentLineRun`.
- By CLAUDE.md this wants a *Not yet* beside the sentence with a tracker row, or a narrower sentence.

**M2. The row that guards the passes catches a single pass only by luck.** DEMONSTRATED, sure.
- With the passes stopped after one, `a_cover_is_read_alike_in_any_order_and_over_a_box` went red in 15 of 60 runs. Its seed varies.
- No other row in `shared_run.rs` sees that mutant. A pinned witness is missing (implementer-discipline §8).

**M3. No row in `shared_run.rs` fails when `off`'s pick is dropped.** DEMONSTRATED, sure for these 26 rows.
- They stay green at 1e-9, 1e-6 and 1.37e-12.
- `on_locus` also enters the step as a cover at 0, so `hi` is already 0 unless a farther cover stands on that side. That is the case to pin.
- I did not run the topo or sweep rows on this mutant. Main may lack the row too.

**M4. Seven is what came out, and not what the title or message says.** DEMONSTRATED, sure.
- The pair has one curved wall besides the ball: the rod has 3 faces and 3 edges, the half ball 2 and 2. "A pose for each circle and each wall" does not make seven.
- The seven are one pose read five times after `MeetRead` and two after `SpanRead`. The count mixes the seam with the rims and with repeats.
- It is stable: seven in both orders at 1e-9, 1e-6 and 1.37e-12.
- Any unrelated `EdgeFacePose::SecondHarmonic` reading breaks it, and one dropped rim reading would hide a second look at the seam. Counting only the seam's poses would say what the title says.
- I did not run the "eight with a second look" mutant.

## NOTE

**N1. A last-bit gap at a shared vertex would now certify over members that read apart, but no real body I drew has one.** Mechanism DEMONSTRATED on hand-made boundaries; unreached by draws. Likely harmless today.
- I gave two steps one vertex whose place is computed by two different sums. The box proves the gap zero and reads `Run Zero`, while many `f64` members read `Straddles` through the cap. In one spelling 174 of 200 cases had such members.
- On main the box read the cap as well, so it could not certify `Zero` there.
- The same happens at `f64` for a ring in arcs from start 0.3, where the wrap is one ulp short. Main reads that alike.
- Real bodies: about 300,000 `f64` side readings had no gap in (0, 1e-9). They include over 30,000 with two steps meeting at a split vertex, some under rigid motions. About 210 box readings had none either.
- The safety rests on a step's image evaluating to the same bits as its neighbour's at their vertex. Nothing states or checks that. `stretch`'s doc says "at a vertex two steps share there is no gap", which is true of the curve and not of the two evaluations.

**N2. `f64` does move for a locus run shorter than twice `along_tol`.** DEMONSTRATED (unit), sure.
- Main's `covers` said "covered" for any stretches there, even `(5, 6)` against a run at 1. `uncovered` says 4.0 is left.
- The new answer is the better one. "At `f64` nothing moves" is true of the draws and not of the function. I did not reach it with a body.

**N3. The cost over a box grows about with the square of the stretches.** DEMONSTRATED, sure.

| steps in a turned ring | main, over a box | head, over a box |
|---|---|---|
| 8 | 0.27 ms | 19 ms |
| 16 | 0.42 ms | 91 ms |
| 48 | 0.84 ms | 1.05 s |

- At `f64`, 48 steps cost 0.44 ms.
- Real sides reached 36 stretches, from the 16 pieces of each crossing step, on a line, which is not tripled as a turn is. It is per side, face, pair and leaf.

**N4. At plain `Interval` a whole ring never reads as covered.** DEMONSTRATED, sure. τ's own bracket straddles, so the run is left open (one escalation). At `Sym<Interval>` the identity test settles it, whether the ring moves or not. Main read a decided cap at both, so this is better.

**N5. More seeds for `two-boxes-certify-over-a-member-whose-enters-read-has-another-sign`.** DEMONSTRATED, sure.
- `TIGHT=1 hunt box` 400065 and 400123, and plain 500028 and 500134.
- In all four the box reads `Enters` `Zero` and a member is decided. The filed row lists only `Positive` boxes, so it understates the class. The `TIGHT` pair certifies with main's reader too, and both plain runs count two.

**N6. The body's "all four are red with the ends read by their own brackets" needs its mutant named.** DEMONSTRATED for two. With main's reader put back in `of_chart`, two of the four go red. The ring and any-order rows call `uncovered` directly, so they need the change made inside it.

## The claims

1. **`uncovered` against an oracle: holds.** 200,000 draws: backward, zero-length, nested, off both ends, up to 25 stretches, starts in ±9, half of them round the turn. The only 6 mismatches are empty domains (N2). By reading, a start that crosses the cut inside the box can only straddle, never decide wrongly.
2. **A cover that every member has is seen: holds at `Sym<Interval>`.** Rings from 10 starts in 1 to 4 arcs read `Run Zero` with nothing open, both still and moving. So do two steps at a moving vertex, in 8 spellings. The enclosure alone is `[0, π/2]`; the identity test closes it. The feared sliver did not occur.
3. **`hi` bounds the exit: no counterexample.** By reading, every box entered as a cover is one at every member, so the pooled far edge is sound. The step-on-or-off case gives M1.
4. **A hull taken for a decision: not found**, except M1, which is no hull.
5. **Nothing moves at `f64`: holds** in the ~300,000 readings, old against new inside `of_chart`. Kinds:
   - prisms, laid rods and the hunt's revolved bodies;
   - domes and quarter tori in tubes, whole and partial, with turned seams;
   - slotted and drilled rods, and seam rulings split at a vertex;
   - ε 1e-9, with smaller draws at 1e-6 and 1.37e-12.
   - Not covered: elliptic cylinders, and any reading with `AlongDomain::Turn`, which no draw reached.
6. **Boxes against members:** none lost, no newly false certificate.

| draw | main's reader | head |
|---|---|---|
| split seam ruling, one side | 7 certify, 16 open, 37 part | 34, 26, 0 |
| the same, both sides | 9, 33, 18 | 27, 33, 0 |
| those two at ε 1e-6 | 22, 7, 25 | 43, 7, 0 |

   - Hunt `TIGHT` (~400 seeds asked, runs cut by time): 400425 parted, now certifies. 400076 parted, now open. 400121 refused, now builds and parts by `LinkRead::Wedge`.
   - Hunt plain: no seed common to both runs changed.
   - The partings that remain are other readers', mostly `LinkRead::Wedge`. A slotted rod touching a slab (`vtx`, family 7, seed 84) is one more scene for that row.
7. **The seam row:** M4.
8. **Mutants, at all three ε:**

| mutant | red rows in `shared_run.rs` |
|---|---|
| main's reader | 2 |
| turn copies left out | 1 |
| straddle reads the cap only | 1 |
| straddle reads the cover only | 1 |
| one pass | 1, by luck (M2) |
| `off`'s pick dropped | 0 (M3) |
| gap clamped at zero | 0, an equivalent mutant, since only the sign is read |

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7, and Q4 lightly.

- **Q1, matters most.** `runs_cover` in `crates/topo/src/census/curved.rs` also answers "do these runs cover this span". It also claims that no order is read, for the same boxed reason. It works by carried stops and decides on the record; `uncovered` works by a length off the record. Neither names the other, and the PR body reports no sweep for one. They may well need to differ, but nothing says why. `likely`
- **Q2.** `of_chart`'s doc is about 50 lines of rules, and one more went in. Cover is now explained in the module doc, that list, `SideRead`, a comment in `read` and `uncovered`. M1's false sentence is one of those five. `sure`
- **Q3.** M2, M3 and M4. The ring row's 1e-14 allowance also accepts a ring that reads just above zero, which is the failure it exists for. The ring's *run* is not asserted, only its gap. My `rv_rings` probe asks it through `of_chart`. `likely`
- **Q5.** `uncovered` says "how much … leave uncovered", but returns the widest single gap, less than the total where there are two, and halved or cut at the turn's zero. Only its sign is ever used, so the name and first sentence promise a measure that nobody has. `likely`
- **Q7.** The all-pairs fixpoint is heavy for what is a sorted sweep at every member. The order-independence it buys matters only where a box reorders starts, which is what M2's row fails to pin. `unsure`
- **Q7.** `let first = left.next()??` followed by `try_fold` packs three meanings of `None` into one line. `unsure`
- **Q6.** The deviations are filed: the `Wedge` partings, the `Enters` boxes and the least-ε red. That no drawn scene shows a straddling box is disclosed and rests on one unit row. My draws show none either. `sure`

## Run, and only read

**Run:** the 26 `shared_run` rows under the shipped code and 7 mutants at three ε; my unit probes; the `f64` and box draws above; the pose count; `scripts/work.py lint` (ok).

**Only read:** the dual numbers' `select_le_zero`, ERROR-DESIGN E6 and E12, the tracker files, `chart_boundary` and `touch_at_rest`.

**Not run:** the sweep row `a_touch_is_read_alike_where_a_height_is_boxed`, the hosted suites, the body's own seeds and its 25,000 draws, `main-red-large-turned-balls`, clippy and the gates. Several draws were cut by their time limit, so totals differ between the two modes; I compared by seed there.
