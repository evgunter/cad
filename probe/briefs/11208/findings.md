# Review of PR 11208 at e799d2288c

**Verdict: APPROVE-WITH-FIXES.** No false "nowhere" found. The fixes are one test gap and some stale text; none is in the code's answers.

## MAJOR

None.

## MINOR

**M1. The point half of `no_crossing`'s second way is not held by the PR's own rows.** DEMONSTRATED, sure.
Mutant: `no_crossing` asks `terminal_sliver` where it asks `Indeterminate::in_band`. A member whose tilt is in the band is then no longer covered (a point margin is never terminal), while its box still is. So the box says "nowhere" where its members refuse, which claim 5 forbids.
- All ten rows of `two_edges_asked_once_rows` stay green, the drawn one also at `CAD_FUZZ_EFFORT=30` (120,000 draws). Of the 590 `census::` rows one goes red, `edges_meet_rows::a_pair_is_named_in_key_order_whichever_order_it_is_asked_in`. It asserts an order quirk and reaches this by accident.
- `a_tilt_in_the_band_at_every_member_leaves_no_room_for_a_crossing` reads "at a point" at `p = 5e-9`. There the second edge's line passes through the first's start, so an end's distance of zero answers. Its doc ("nothing but the tilt says that they do not cross") is false at that member. (That cause is by inspection; the green is demonstrated.)
- My hunt goes red under it: 17 readings of a box over 25,000 pairs at each zero, `CAD_FUZZ_SEED=21`.

**M2. Text that the PR leaves stale.** BY-INSPECTION, sure.
- `docs/predicate-dimension-audit.md`, the `CensusRead::EdgesShareRun` row: it still names `collinear_overlap` alone, with "the spans' order, the shared length and the lines' gap" as its readings. `parallel_overlap` now records under that name too, with the parallel screen inside.
- `crates/topo/tests/census_words.rs`, doc of `every_census_predicate_on_the_log_has_words`: it names "the parallel read" among the predicates listed there. The PR took `EdgesParallel` off the list.
- `line_segments_overlap`'s doc (`census.rs`): "the parallel screen settled in band, then the overlap" is the retired `settle_in_band` road.

## NOTE

**N1. At `f64` an undecided pair pushes more than on main.** DEMONSTRATED, sure. `crossing_run` now pushes `EdgesBeside` where it is in the band, so in one sample `ee_meeting` hands its caller five causes where main handed three. This was so in 3,646 of 400,000 drawn member readings. No answer moved, nor a crossing's point or a run's bounds, bit for bit. In 1,500 drawn bodies at `f64` and 300 at `Interval` no finding differed. The body does not say that the pushed list grows.

**N2. What is pushed and what is recorded can disagree on finality.** DEMONSTRATED; likely harmless. Beside an open screen `ee_meeting` and `parallel_overlap` return `Err(screen)`, and what `no_run` left open reaches only the door. So the caller can be handed a cause with `terminal_sliver` true beside a record that says a split may answer (68 `Interval` and 89 `Sym` readings of each question in 12,000 boxes). `k_stats::ask_of_several` has `soften` for this. By inspection main pushed the screen alone too, and I found no reader that acts on the pushed flag here.

**N3. Claim 4, measured.** DEMONSTRATED, sure. Over 80,000 boxes:
- 20 that main refused as final are open here, which is the intended change.
- 133 that main answered "nowhere" now answer `None`. Each was already open on main's record, so no answer that main left with nothing open is lost.
- 20,345 answers that main left something open beside are clear here (both questions counted).

By inspection a split ends: a leaf whose `EdgesBeside` is decided or wholly in the band leaves a final refusal where the rest is final.

**N4. Way (b) needs `K > 2/√3`.** BY-INSPECTION, sure. The ends' distances include the gap between the lines, up to `ε`. So across the line they are `√(K²−1)·ε` each, and not `Kε`. At `K = 10` that is 19.9 ε against 10 ε. The doc says "past `Kε` apart across that line" without the gap.

**N5. The two orders of one pair can differ at `f64`**, one refusing and one saying "nowhere": 63 of 200,000 member poses for each question. DEMONSTRATED, and the same on main. `edges_meet` takes key order for this reason. The body's "both orders" is of a box against its members, which holds.

## Claims

1. **Held.** 300,000 pairs drawn at each zero (1e-9, 1e-6), both orders, `Interval` and `Sym<Interval>`, about 65 members each: a grid, points near both ends and the centre, and where the two edges come nearest. About 1.14 million "nowhere" answers. No member met, refused, or recorded otherwise.
2. **Held, each way alone.** Boxes where only one way holds: apart 2,763, tilt 96, the crossing's reading 8,623. No member crosses. Where none holds (2,106), some member crosses in 158, and all of those are left open. By reading: a crossing's closest point projects into both spans, so it lies in the run. A gap past `Kε` over the run, or projections that part, therefore exclude it, whether or not the two are parallel and whichever end comes first.
3. **Held** by reading. Only the pair's own readings are asked inside the closure, and an answer that carries a value has none left open. `PairReads` counts a pair undecided off the log, so one that is left nothing is now clear, rightly.
4. See N3.
5. **Held** in the hunt, `RunStart`/`RunStop` included.
6. **Held** but for N1.
7. **Held** but for M1; mutants below. The new row holds the decision (an undecided pair is unclean), and the row that it names holds the reading in place at every copy. By inspection the two compose, since both go through the one `unclean` list.
8. **Held.** No `EdgesCross` is left in crates, demos, tools, docs or scripts. `crossing_reading` and `settle_in_band` survive in tracker rows and the review log, as history.

**My ten mutants** (590 `census::` rows; unmutated all pass):

| fault | rows red |
|---|---|
| a shared length of zero is called `Apart` (near the body's first) | 3 |
| a run's ends are left off the `EdgesMeet` record | 1 |
| a run found beside an open screen is taken for none | 3 |
| an edge level with the other's end counts as past it | 1 |
| a refusal always ends unsettled | 1 |
| `parallel_overlap` asks no run beside an open screen | 2 |
| `parallel_overlap` takes an open screen for no run | 1 (the drawn row alone) |
| the tilt way asks for finality | 1, by accident (M1) |
| a gap in the band counts as clear | 8 |
| a crossing is answered "nowhere" inside `crossing_run` | 6 |

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not in depth: Q6, Q8. S1 and S2 matter most.

- **S1 (Q7, Q5), sure.** `SharedRun::Apart` and `NoLength` say one thing on the record, and `no_crossing` acts on the difference. `k_stats::Answer`'s contract allows that "only where every reader takes them for one, and the type's doc says so"; neither holds. It is safe today because the choice stays inside the question. The type is a recorded answer and a private reading at once.
- **S2 (Q1), sure.** `parallel_overlap` and `collinear_overlap` record two different questions, with and without the screen, under one name, `EdgesShareRun`. `collinear_overlap`'s one caller outside tests is `edges_overlap`'s fallback, itself off the verdict log, so its door serves mostly tests.
- **S3 (Q2), sure.** `ee_meeting`'s doc is a proof by cases longer than its body, and `no_crossing`'s doc proves part of it again. Nothing ties a line of the proof to the arm it covers, so a new early return in `crossing_run` could void one unseen.
- **S4 (Q3), sure.** The drawn row mixes a search with a floor (`answered > 1000`), which the implementer discipline (section 8) asks not to do. The floor does not scale with the effort, and counts any answer, not those beside an open screen. Its band is fixed at 1e-9. As a module of `census.rs` it has no `gated_to!` marker.
- **S5 (Q7), likely.** `impl Value for Meeting` puts an enum in a trait whose doc says that it is implemented for no enum, so that a choice cannot slip through. The reason given holds, but the trait's doc is no longer true as written.
- **S6 (Q5), likely.** `ask_past_a_definite_no` reads "nowhere" off `!answer.carries()`. An answer type with a second value-less answer would have its open readings dropped in silence. Only the doc says so.
- **S7 (Q7), unsure.** `crossing_or` does not say what the "or" is. "Found by reading" in a row's doc is history, not invariant.

## What I ran, and what I only read

**Ran**, on `topo`'s unit-test binary at opt-level 1, on this machine: the 590 `census::` rows, the PR's drawn row at effort 30, the hunt (three seeds), the ten mutants, and the comparison with main.

**The comparison with main is with a port**, not a build of main: main's chain functions copied from `e3c2872b30` into a module (only the question's name changed, since `EdgesCross` is gone) and switched in. Every measured "on main" number rests on it.

**Not run:** any other crate or suite, the slow rows, the body's 52 boxed lofts and 1,600 random splits, clippy, and the drawn bodies at any tolerance but 1e-9. The hosted results are the body's; I did not open those runs. The body's slow runs were still unfinished when I read it.

Nothing was pushed or posted. I deleted my build folder. Kept, uncommitted, in /home/user/rv-11208:
- /home/user/rv-11208/crates/topo/src/census/rv_11208_gen.rs (generator), rv_11208_hunt.rs (claims 1, 2, 5) and rv_11208_dump.rs (claim 6) beside it, registered in `census.rs`
- /home/user/rv-11208/crates/topo/src/census/rv_11208_old.rs (main's chain; not registered without the patch)
- /home/user/rv-11208/probe/briefs/11208/mutants-and-main-chain.patch (the switches and the registrations; applies to the head's own `census.rs`)
- /home/user/rv-11208/probe/briefs/11208/findings.md (this report)
