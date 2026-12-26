# Review of PR 10761, "a line meets a screw's wall in its flat section"

Frozen head `9c37cf35e`, against `58cbc227c`. Full review, letter M.

## Verdict: NOT-MERGEABLE-AS-IS

I found no dropped crossing and no wrong side. Both proofs hold as I derive them, and the speed-up is real. Three things block the merge, and none is a fault in the algorithm:

1. No gate has run on this head, and it conflicts with its base inside the walk itself.
2. A new test goes red on about 1 seed in 22 while the code is right.
3. The new tests pass a broken turning proof that silently drops crossings.

"Demonstrated" means that I ran it. "Read" means that I did not.

## MAJOR

**1. No gate ran on the frozen head, and the merge will change the walk under review.** *Demonstrated.*
- The PR conflicts with `newverbs/screw-sweep`, now at `6a23d59f6`, so CI made no run. The hosted "merge ref" check is red on this head and says so.
- The last green CI run is on `9bd804b3a`, six commits earlier. Those six add `region_rows.rs`, the reworked `one_to_one` and most of the tests.
- The conflicts are in `line_patch.rs`, `sections_swept_along_a_screw.rs`, `.config/nextest.toml` and `from-computed-sites.sh`.
- The base has moved the walk's decisions onto `one_sided`, `Wanting` and `Pending`, and changed what "within the band" says. This PR edits the same functions. The merged walk is new code that nobody has read or run.

**2. `the_section_reads_what_the_walk_of_every_turn_does` is red on about 1 seed in 22.** `crates/geom-brep/tests/a_line_meets_a_screws_wall_in_its_section.rs:259`, asserts at 284 and 286. *Demonstrated.*
- 2 of 44 fresh seeds failed. `CAD_FUZZ_SEED=1018` and `CAD_FUZZ_SEED=2015` fail on the untouched head. The row draws a new seed each run.
- The code is right in both. The whole-wall walk reports a long cell as an unread stretch, and `near_line` proves that part further than the band from the line's stretch, so the section leaves it out. Seed 1018 is `Stretches` for the whole wall and `Ok` for the section.
- The row asks for the same kind of answer both ways, which the unit does not promise. The doc at `line_patch.rs:1314` makes the same mistake: what is dropped is not always "what the walk's own first test would read of it".

**3. The new tests cannot see the turning proof's constant go wrong.** `line_patch.rs:838`. *Demonstrated.*
- With `T::integer(4)` changed to `T::integer(16)`, the `line_patch` unit rows and the screw integration rows pass, and `a_region_shown_one_to_one_meets_no_line_twice` passes at ten times its effort too.
- That mutant drops crossings without a word. My comparison finds 9 dropped in 2,447 lines, for example case 38.0, a canal band at ε = 1e-12, answered `Ok([])` with two crossings there.
- This is the limb that makes the test a proof, and every spline face now rests on it.

## MINOR

**1. An answer can become a refusal.** *Demonstrated, rare.*
- `rv_compare`, seed 1, case 749.0 (a rational patch, ε = 1e-9): the base answers `Ok` with two crossings, the head gives the same two and 2 unread stretches. It is 1 of 8,073 lines that the base answered.
- In case 1107.1 a crossing that the base found is inside an unread stretch at the head.
- Likely cause, read and not traced: `within` (`line_patch.rs:703`) now also stops on the region's own planes, so a larger region is called a stretch before a smaller one is grown and read.
- "Both additions only answer more" in `work/splice/log.md` is therefore false.

**2. Five allowances in `near_line` are weakly tested or not tested.** *Demonstrated.* My probe `rv_near listed` kills all five in seconds. All are in `screw_fit/line.rs`.

| Mutant | Line | Shipped rows |
|---|---|---|
| the hull's `least` left out of the near reach | 152 | never killed (9 seeds) |
| near reach by pole size, not by projection | 150 | never killed (9 seeds) |
| half the climb left out of the ball's radius | 162 | killed on 1 of 15 seeds |
| `grown` left out of the far reach | 160 | killed on 2 of 9 |
| the pad at the stretch's ends | 266 | killed on 7 of 9 |

**3. One way out neither walks the whole wall nor reports.** `line_patch.rs:1346`. *Read, and I could not reach it.* If `Cells::about_parts` answers `None`, the read is refused as "does not cut", with no fall back to `read_measured` and no call to the guard. A wall that `ScrewNet::read` accepts should not get there.

## NOTE

- **What still grows with the turns:** a line beside or skimming the thread. Skimming the crest costs about 13 ms a turn at ε = 1e-6 and 23 ms at 1e-9, nearly all in the walk, and is no faster than the whole-wall walk. At 160 turns and 1e-9 it runs out of visits and is refused whole. *Demonstrated.*
- `ScrewNet::parts` is worked out again for every line, about 0.2 ms, though it depends on the net alone. `stretch` beside it is held in a `OnceLock`.
- At 80 turns and ε = 1e-6, one of 12 points asked of the rod is refused. It is a refusal and not a wrong side.
- **A gain that the PR does not mention:** at ε = 1.37e-12 the base refused all 12 points asked of a 10-turn and a 20-turn rod and spring, and at 1e-9 all 12 of a 40-turn spring. The head answers every one.

## The claims

1. **`near_line` leaves out nothing within the band: held.** 689,137 points were put just inside the reach of a line (1 ppm, and up to 1 % for the smallest reaches about an axis 100 m out, where `f64` needs the room), at corners, edges and insides of parts, and none was left out. That covers both hands, climbs from 0.01 to 30 times the radius, 0.05 to 40 turns, lines and arcs, axes up to 100 m from the origin, and all three ε. Spline sections cannot be tested, since the fit refuses them (`CurveKind`). A further 1,194 lines, with 3,001 meetings found by Newton's method over the whole wall, lost none. Four were flagged, all near tangencies, where the walk had the same crossing on the same side with `t` up to about 1e-10 m from Newton's, past my allowance of 3e-11.
2. **Both additions are proved: held, by derivation.**
   - *Turning.* `B` is one matrix for the whole rectangle, the hulls are joined over every part, and each point's numerators are a positive multiple of its gradients, so `x·J·B·x` keeps one sign along the chord. `4ab > c²` is the right condition for a doubled off-diagonal.
   - *Own planes.* Any unit normal square to the line gives a lower bound on distance.
   - *Premises.* Rational, closed and trimmed charts are within them. At a pole a gradient is zero, so the test does not answer. At `f64` the signs are exact on rounded numbers, as the cone test's already were.
3. **Moved answers are right: held for crossings, broken for "only a refusal become an answer"** (MINOR 1). On 5,864 lines against free, rational, revolved (with poles), offset and canal patches, no crossing was dropped, none was invented, and all 5,214 lines answered by both agree. Ordinary answered lines cost the same time as before (2.13 s against 2.07 s) with about 40 % of the visits.
4. **A wall walked whole says so: held for every case where the section does not answer**, with the unreached exception of MINOR 3.
5. **The times: held.** Release build, 40-turn M6 rod:

| ε | Base | Head |
|---|---|---|
| 1e-6 | 13.3 s | 0.40 s |
| 1e-9 | 0.48 s | 0.36 s |
| 1.37e-12 | not measured | 1.7 s |

   At 20 turns and 1.37e-12 it is 2.96 s against 0.82 s. The brief's 30 s and 1.3 s are the same ratio on a slower box or build.
6. **The band's edge: held** to 1 ppm by the PR's own row and my probe. Below that I only read it: the normals are unit to rounding.
7. **The tests can fail: broken** (MAJOR 3, MINOR 2). 34 mutants. These also survived a single run of the shipped rows:
   - either side of the off-diagonal check alone. Dropping both is killed on 5 of 6 seeds, so one side nearly implies the other here;
   - the second diagonal's sign, which is equivalent, since the product then goes negative;
   - `within` without the region's own planes, which changes only cost and refusals;
   - the `2·within` pad on the span, never killed in 9 seeds and perhaps redundant.
8. **The structure: mostly held.** There is one walk, and one question (`OneToOne`) with two sufficient tests that cannot contradict each other where both are sound. A moved wall gets this for nothing, since the net is read again from its description. So should a cut wall that keeps its description. I read that and did not run it.

**Corrections to the brief.** The third ε is 1.37e-12. Asked for 1e-12, the run used 1e-9, and my own first run at "1e-12" was mislabelled for that reason. The base has moved since `58cbc227c`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only in passing.

**The ones that matter most**

- **[Q1, sure] The Bézier row of one span is written out twice more.** `geom_core::spline::pieces::span_row` (`pieces.rs:101`) is public, generic over the scalar and the vector, and does exactly this. The PR adds `piece_controls` (`spline_incidence.rs:1029`) and `bezier` (`screw_fit/line.rs:74`). `line_patch.rs` already imports from `pieces`. Probably one of a class: `screw_fit.rs` has its own `blossom` too.
- **[Q1, likely] A chart's cells are now cut in two ways.** `Cut::of` refines the whole net and `Cell::of_chart` evaluates one cell, and they round apart. The comment on `alongside` in the integration test explains that away. MAJOR 2 is not caused by it, but it is why that row needs a tolerance at all.
- **[Q4, sure] Two sentences are untrue:** `line_patch.rs:1314` and "only answer more" in the splice log.

**The rest**

- **[Q5, likely]** `line_patch::read` (`line_patch.rs:1234`) has no caller in production now, and walks a screw's wall whole without telling the guard. The next user will find the shorter name first.
- **[Q2, likely]** The module header's account of the regions is over 100 lines, and the turning proof is told both there and at `turn_together`. Two copies of one proof will drift.
- **[Q2, sure]** `.config/nextest.toml:3131` says "the last seven on a box that takes twice as long". It counts lines of a list by hand and goes wrong at the next insertion.
- **[Q7, unsure]** `one_to_one` matches `Turning` and sends everything else to the cones by `_`, so a third test added to the array would silently run the cone test.
- **[Q7, unsure]** `chosen_step` is a function around one call, and seems to exist so that the `from_place` gate has a name to list.
- **[Q3, likely]** `a_line_out_through_a_thread_is_read_in_few_regions` pins `visits <= 600` and `crossed >= 30` for one seed. That guards the cost and says little about being right.
- **[Q8, unsure]** `line_patch.rs` is 2,092 lines and now also knows about screws. `read_on` and `near_parts` could sit beside the walk and not in it.

## What I ran, and what I did not

Ran, all in release builds:
- `rv_compare`: base against head on 9,079 lines; the oracle on seed 1 at the head.
- `rv_near`: `listed` at the three ε, `walked` at `f64` with 134 answers at enclosures, and `cost` from 5 to 160 turns.
- `rv_rods`: whole rods and springs on both sides, 1 to 160 turns, with points asked of each.
- 34 mutants, and one that drops two limbs together (`mutants.patch`, switched by `RV_MUT`), against the `screw_fit` and `line_patch` unit rows, the PR's integration file and `rv_near listed`.
- 44 seeds of the section row and 17 of `region_rows`. `rustfmt`, `work.py lint` and the `from-computed-sites` gate pass.

Did not run:
- the merged tree, which does not exist yet;
- the full suites, clippy or the other gates;
- the new `sweep` rows `a_long_rod_says_what_it_holds` and `a_long_spring_says_what_it_holds`;
- a loft or fillet built through its own door (my canal and free patches stand in for them), a line against a cut wall, or a dual or symbolic scalar;
- the base at 40 turns and 1.37e-12.

The probes are in `crates/geom-brep/tests/rv/` and `crates/sweep/tests/rv/` on `newverbs/review-screw-line-probes`. `listed` and `compare` would be worth keeping: between them they catch the constant in MAJOR 3 and all five allowances in MINOR 2.
