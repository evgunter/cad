# Review of PR 11533 at `c889b729b4`, against `2cc079359c` (lane quad-plover)

## Verdict: NOT-MERGEABLE-AS-IS

The enclosures are sound in everything I ran, and the fix does what the row asked: claims that main leaves undecided after 34 to 153 s are answered. Two things stop the merge, both demonstrated. A resolution that main meets now ends at the wall (M1). Three rows of the sweep slow set pass on main and fail here (M2). Both come from how the walk prices and weighs area, not from the block rule.

Probes: branch `review/quad-plover-7kq2x` (`48d725ca50`). `PLOVER_LOG=1` prints each batch, and `PLOVER_FAULT=n` switches on a planted fault. "Head" below is that branch with no fault on: the PR's code plus logging and the off switches. Main carries the same logging. Release builds on a loaded 4-core box, so work counts are the evidence and times are indicative.

## MAJOR

**M1. A resolution that main meets now ends at `Wall`, because it bought area it did not need.** `crates/topo/src/props.rs:904-935` (`resolution_waits`). Demonstrated, cause confirmed by a control. Confidence: sure.

Body: the PR's own disc segment, wall degree (5, 2), weight factors [1, 1000, 0.001], resolution 2e-6 (`p3_steeper`).

| | stop | volume | work left before the last flux round it needs (2,588,672) |
|---|---|---|---|
| main | Met | [0.5707915, 0.5708017] | 2,938,304 |
| head | **Wall** | [0.5706481, 0.5710861] | 2,331,584 |
| head, area weight in `resolution_waits` set to 0 (fault 10) | Met | same as main | 2,938,304 |

- Head spent 606,720 on four area rounds (the third whole-face unit of each of the last four batches). That is exactly the gap between 2,938,304 and 2,331,584. The dearer first reading is outside this budget and plays no part.
- They bought little. The least area is what the meter divides by. It went from 6.1808 to 6.2152, which is 0.56% off the length. The area's width was 2.8e14, nearly all of it above.
- The rule prices a unit of area width at half its effect on the least area, "since the width comes off either end" (`:899`). On these caps the width comes off the top. The rule's other test, "unmet at the greatest area too", almost never holds once the greatest area is absurd, so the wider the area, the sooner area is bought.
- The others I ran at 2e-6 still answer `Met`, for more work: (5,1)[1,1e4,1e-4] 61.8 M against 56.7 M, leaving 2.2 M where main leaves 7.3 M; (8,1)[1,200,.01] 5.84 M against 5.26 M; (11,1)[1,20,.05] 2.04 M against 1.67 M. The PR's own table shows the same (1.91 M against 1.77 M, both met).
- This contradicts "Nobody pays for a tighter area than the question needs" (PR body, and README O6 as re-worded).

**M2. Three rows of the sweep slow set go red.** Demonstrated on both trees, one process per test: each passes on main and fails on head. Confidence: sure. The PR says hosted run 51942251354 is "queued". It has finished, as a failure, with 8 red rows of 1949. These three are the PR's:

1. `review_volume_tolerance::told_under_a_budget_that_ends_first_the_claim_holds_under_that_budget` (`review_volume_tolerance.rs:115`). `Budget::readings(128)` now allows about 8.8 M work on this rod, where main allows 0.95 M, because a reading now includes its area. The budget no longer ends first, so the row tests nothing until it is re-fitted. The same `k` means about 9 times the work here for any caller of the public door. The PR says that readings cost more, and not that public budgets grow with them.
2. `tcost_k3_certificate::a_multi_solid_certificate_split_across_rounds_continues_to_the_measurement` (`tcost_k3_certificate.rs:671`). Gate 2 + continuation 4 against one measurement's 10. Main reads one cell a batch; head reads two. `batch_end` lets a batch about double what is spent, and "spent" starts at 46,720 instead of 3,712, so the first batches also take a cell of the other prism that main never refined. The row pins that a gate plus its continuation is one measurement, and that no longer holds.
3. `a_lofted_lens_blade_certifies_its_sign::…_and_its_number` (`:185`). The blade's pinned volume and pad bits moved. The PR's list of moved baselines does not name it.

I did not run the other five red rows on main. Each has a row under `work/green`, `work/nearpoint` or `work/borders` that names the test. I did not check that each message matches its row.

## MINOR

**m1. A claim is still sent to flux alone where a narrower area would decide what it is told.** `props.rs:1255-1272`. Demonstrated. Sure of the effect, likely of the reading. Claim V ≤ V₀ at ε = 1.37e-12, body 1e-3 high, wall (5,1)[1,200,.01]: every batch up to 56.7 M work weighs flux only, and the refusal says the claim would hold at 0.079 m. With area weighed once the volume's width is small beside the change at the *greatest* area (fault 20), it says 8.1e-13 m within the same budget. The same holds for [1,100,.02] (0.117 against 8.1e-13) and (8,1)[1,20,.05] (7.1e-6 against 8.1e-13). Main at 1e-9 is worse still (57.7), so this is unfinished and not a regression. The cause is that `waits` reads the round at an area floor that is itself far too low (0.003, where the area is about 0.57).

**m2. Where only the area is wanted, a batch still fills with flux.** `props.rs:1888` (`widest_first`), `run.rs:919`. Demonstrated. Likely. `worth_beside` drops area blocks beside a better flux unit, and nothing drops flux beside a better area unit. (5,2)[1,1000,.001], V ≤ 0.9 V₀: the deciding batches took a 41.9 M flux cell beside area units of 40,448. Fault 20, which runs area units alone when one ranks first, settles the same claim in 25.5 s against 82.6 s. The others: 1.7 against 8.4 s, 9.3 against 33.5 s, 1.1 against 1.9 s.

**m3. The new ranking has almost no test.** Demonstrated by planted faults. Sure for the suites named. These leave all 112 of topo's `props::` unit tests green, and the four claim and wide-area rows I ran of `a_spline_walls_volume_holds_at_every_degree`:
- 6: `worth_beside` always true. 7: `ClaimRound::waits` always both.
- 8 (unit tests only, not run on the four rows): `area_taken` not restored with its area. 9: the extent gate's own walk never run.
- 10: the resolution's area weight zero. This is the weight behind M1.
- 13: a `moved` area not read again.

These leave geom-brep's 233 `props::quad` tests green:
- 2: the `2·off` term of the lune charge dropped. My own 30,000-case probe did not catch it either, so I have no witness that it is needed.
- 4: the `fixed` lunes dropped in `Sum::read`. 12: `rest` lost on a refine.
- 14: a refused finer polygon made an error of the call. See m4.

Red as they should be: 1 (mean reach halved), 3 (`off·most` dropped, 5 rows), 5 (mean used for the full reach), 11 (area work not charged). I did not run the rest of `topo::all`; that build was killed for memory.

**m4. A deleted test leaves its property unguarded.** Sure. `a_level_whose_polygon_refuses_leaves_the_area_read` pinned that a finer polygon's refusal is not the face's. The property survives at `area_blocks.rs:707-722`, and fault 14 removes it with nothing red.

**m5. The weights' evidence is a circle.** `area_blocks.rs:33` says "fitted to one probe (PR body)", and the PR body says "table at `w_area_cell`". No probe is committed, so nobody can retake it. By the doc's own 1.45 µs a unit, (11,1) is 51 units a cell and is charged 23, (4,4) rational is 86 and charged 50, (1,1) polynomial blocks are 240 and charged 152. Read. Sure.

## NOTE

- **n1.** `props.rs:2816-2845`: re-deriving a trimmed face whose area is held reads its flux a second time at `area_taken`, although the held area is the same at either round. A whole round wasted. Read. Likely.
- **n2.** `props.rs:6497` says a face keeps "the narrower flux and the narrower area, always". The `FaceState::Area` arm takes the new area unchecked. It is sound, and none of my 24 refined charts ever widened.
- **n3.** `settle.rs:102-105` says a reading "depends on the geometry and not on how the surface is cut into faces". One chart cut into 1, 2, 4, 8 tiles is charged 3,072 to 24,576 for area. A rational flux already scaled this way (1,856 to 14,848), so the PR widens an old inaccuracy.
- **n4.** `Block::finer` (`area_blocks.rs:561`) reads an infinite width as nothing to gain. I found no way to reach it.
- **n5.** `work/quad/log.md` says eleven rows closed. The PR lists twelve.

## The claims

1. **`covered` holds the region's area: stands.** 7 families of random polygons (self-crossing, touching, holes, chords on cell sides, near-vertical), judged by an exact rational clipper: 22,973 readings, no miss (`plover_covered`, `judge.py`).
2. **An unreached cell is all in or all out: stands.** Same run: 9,471 cells read as whole or empty, all right.
3. **The lune charge: stands.** 30,000 random sums against my own reference integral, 14,704 with a cut boundary, none outside. The bound is attained (use of width 1.0000). It goes red under faults 1, 3 and 5.
4. **The mean distance: stands.** Same run, and 19,675 rounded evaluation points in exact arithmetic (325 degenerate cells skipped).
5. **`waits` never flux alone where area could decide: false** for an undetermined claim (m1).
6. **`worth_beside`:** no early stop seen. It works one way only (m2). The first reading's price does depend on the cut (n3).
7. **Flux and area from different rounds: stands**, by reading and by the runs. Fault 8 leaves topo's `props::` unit tests green, so none of those guards it.
8. **Nobody pays more than needed, nothing slower: false on steep walls** (M1), true on ordinary bodies (below).
9. **No wide area left: none found.** (5,1)[1,200,.01] and (8,1)[1,20,.05] in three poses each: V ≤ 0.9 V₀ and V ≤ 1.1 V₀ settled. Five steeper walls, up to 1e4 in weight, in one pose: V ≤ 0.9 V₀ settled. The [1,1e6,1] body does not build on either tree.
10. **The twelve rows:** I read four in full (`area-climb-rows…`, `early-round-decisions…`, `the-trimmed-area-share…`, `a-met-resolution…`) and each is answered. m4 is the gap in the tests that went with them. I did not audit the other eight in full.

## On real bodies

- 128 STEP fixtures less `rim_back`, at 2e-6 and 1e-7, twice each: 212 answers on each tree, every stop the same, every enclosure overlapping, no area wider, and **no batch bought an area block**. Totals, best of two: 27.9 s here, 62.0 s on main. `rim_below_its_corner` is most of that (18.4 against 47.8 s at 1e-7, one batch fewer). The largest slowdown is 31 ms (`wave`), on a loaded box.
- `rim_back_on_the_plate` at 2e-6, 8 runs each, interleaved: 10.1 to 20.3 s here, 10.5 to 21.0 s on main. The order of the pair flips with load, so the author's 12.7 against 17.1 s is noise, as they took it.
- Steep walls, V ≤ 0.9 V₀: refuted here in 1.1 to 82.6 s. Main refuses all five, after 34 to 153 s.

## Ratings

- **Idiom and structure: 4.** One rule replaces three, `climb_area` and `AreaRounds` are gone, and each block is an enclosure by itself.
- **Test quality: 3.** The block rule is well held (faults 1, 3, 5). The walk's ranking is not (m3).
- **Honesty of docs and comments: 3.** Reasons are given throughout, but "nobody pays" is false, a finished red run is called queued, and the weights cite themselves.

## Deviations from the row that the PR does not disclose

- Public budgets stated in readings now buy more work: about 9 times on the one body I measured (M2.1).
- A gate plus its continuation is no longer one measurement's rounds (M2.2).
- README O6 says "That is by decision (Ev)" of "nobody pays for a tighter one than a question needs". The old text gave Ev's decision as "a tighter one is built when a caller needs it". The PR discloses a re-wording, but the sentence credited to Ev is a different one. Unsure whether that matters to Ev.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. Q7 and Q8 gave nothing. Findings marked * matter most.

- *** Q5, sure.** `run.rs:912-920`, `props.rs:1885`, README O6 and the PR body all promise that no question pays for an area it does not need. The code keeps that for blocks beside a better flux unit only. Areas bought by whole-face rounds never meet the test, and those are what M1 bought. Four places state one promise that the code half keeps.
- *** Q3, sure.** The class is "a weight or a choice in the walk's ranking". Six of them can be broken with none of the walk's tests that I ran going red (m3). The new row asks that a claim is decided within a sixteenth of the budget, which the five of them that I ran on it still manage.
- *** Q4, sure.** Putting the area in the reading's price invalidated what others cite: `SPLIT_BUDGET`'s and `rod`'s fitted budgets, the one-measurement property in `tcost_k3_certificate.rs`, and `settle.rs:102-105`. The PR's sweeps look for uses of `removable` and `AreaRounds`, and not for uses of the reading as a unit.
- **Q1, likely.** The density's derivative grids are spelled out in four places: `patch.rs:318-339`, `patch.rs:388-393`, `rational.rs:364-365` and `trimmed.rs:3431` (`area_source`). The order of the six-grid array is a convention that each repeats by hand. The rectangle lanes' area pass builds the same grids that the flux lane builds again beside it.
- **Q2, sure.** `area_blocks.rs:33-48` carries a table of µs readings that no code reads and that disagrees with the function under it at high degree. A reader cannot tell which is meant.
- **Q6, likely.** "Half of it in the mean, since the width comes off either end" (`props.rs:899`) is offered as the reason for a weight. The PR's own witness, a cap with a tight least area and an upper end of 1e10, is the case where it fails.
