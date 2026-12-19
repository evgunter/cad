# Review: horn-beside-vertex (PR 9516), first review

- **Frozen head reviewed:** `3292b18592` (`embedcorner/horn-beside-vertex`, merge base `8bb750d9d5`; CI on the head is green).
- **Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 7 NOTE.
- The read-alone arm is sound as far as I could attack it: 480 adversarial unit configurations, none read wrongly. What is owed is a body row (which I show can be built today), a correction of the `Undecided` argument, and a hole in the written proof for a curve read from both ends.

All probes are measurement-only branches named `embedcorner/review-horn-beside-vertex-probe-r2-*`. I reused nothing from the earlier attempt's branches.

## Probes run (hosted `probe.yml`)

| probe branch (commit) | run | what | result |
|---|---|---|---|
| `-r2-unit` (`6cdc595c12`) | 50490755494 | head + three probe rows in `lens_reading_rows` | horn matrix: 80 fired, 0 violations |
| `-r2-mut-undecided` (`b5543a683d`) | 50490781505 | `l.leaves == Leaves::Undecided` dropped, all of `topo` | 5275 pass; only my 3 always-panicking probes fail; 4 tilt cells change |
| `-r2-mut-oneuse` (`efe646b8f1`) | 50490791206 | `[uo]` replaced by `uses.first()`, all of `topo` | 5275 pass; nothing reds |
| `-r2-body` (`f18ae5c63a`) | 50491027834 | head + a `sweep` row: pipe ∪ bar asked whole and pair by pair, as built and turned far out | whole refuses at `10v3 × 16v1`, `Vertex(14v1)`; 89 of 91 pairs `Embedded` in each pose |
| `-r2-body-nohorn` (`8f16c383e5`) | 50491036304 | the same row with `horn = false` | whole refuses at `4v1 × 10v3`, `Edge(13v3)`; 81 of 91 pairs `Embedded` in each pose |
| `-r2-gate` (`3782e95f29`) | 50490832312 | implementer's gate-measure base + an assert that every built union reads `Embedded` with every pair asked | 15 pass, 9 editor-core fail (the PR's nine) + the witness |
| `-r2-gate-9515` (`7556134b96`) | 50490844029 | the same + PR 9515's `injective.rs` diff | identical to `-r2-gate` |
| `-r2-gate-mut-undecided` (`9df0c7ac35`) | 50490855593 | the same + the `Undecided` mutant | identical to `-r2-gate` |

The three unit probes (`r2_probe_horn_matrix`, `r2_probe_tilted_line`, `r2_probe_far_through`) and the body probe (`r2_probe_the_witness_pairs_asked_alone`, in `crates/sweep/tests/verbs_germarms.rs`) always panic with their table, so the table is in the run's log.

## Claims

### 1. The read-alone arm is sound: HOLDS (likely)

**By inspection.**
- **"Every column the line meets holds the curve's run" is decided, not assumed**, in the case with no far end. `line_advances(l, column, toward(!onward))` is a strict enclosure sign, so the line lies in the columns behind `V`. `graph_read`'s step 1 requires the run to pass both ends of the columns, so those columns hold `E`'s own run.
- **`lens_leaves` is decided over `R`**, the rectangle after `clear` (`(x, y)`, the cell widened to `V` and to the run's range), which is larger than the cell. It reads the bend at second order, enclosed over the whole run from `V` through its last piece meeting `R`, with interval arithmetic and `definite_as`. Every other piece of `E` must miss `R` (`lens_runs`).
- **The side follows from the guards, not from tangency.** The doc's "the loop turns back along the ray" does not need exact tangency: the line's column step and the curve's are decided opposite, so the line's normal toward its face has the opposite sign on the other axis to the curve's face side. With `E` above `O`'s line along that normal, `O` is on `E`'s face side in every column they share.
- **A curve that leaves `R` by another side, or turns past a quarter:** the run must stay a monotone graph over the columns or `graph_read` refuses before the arm is asked. The probe's big cell (0.35 by 0.17 against a radius of 0.5) is read at all ten angles.
- **Conceded, as the PR says:** `lens_bends` lets the curve's first-order rate be off the face within the band at the tie's arm, so the curve may dip below the line by a sub-band amount beside `V`. `present_plane_corner` concedes the same.

**DEMONSTRATED, `r2_probe_horn_matrix` (run 50490755494).** A horn along a ray at ten angles (0 to 5.9 rad), bend either way, loop either way, tie truthful, lying or absent, in four cells (holding `V`, beside `V`, big, 1e-5 wide): 480 configurations.
- The arm fired in all 80 configurations that are a sliver face with a truthful tie.
- It fired in none of the other 400. These include the consistent reflex horn (the face is everything but the sliver, tie truthful), which the lane's rows do not hold: their "tied away" case is a sliver with a lying tie.

**Not demonstrated:** the far-end case in MINOR 3 below.

### 2. The `Undecided` precondition is redundant with the tie: FALSIFIED as stated; harmless within ε (sure)

The PR argues that where `leaving` decides `Reflex`, "the tie cannot put the curve on the line's face side as well". It can.

**DEMONSTRATED, `r2_probe_tilted_line`.** The line is tilted toward the arc by 1e-9 to 1e-12 rad, with the tie kept, in a cell a tenth of the tilt wide at `V`. There `leaving` decides `Reflex` at first order and `lens_leaves` still holds, because the tilt times the arm is inside the band.

| cell at tilt 1e-9, tie kept | head | `Undecided` dropped |
|---|---|---|
| a tenth of the tilt wide | `Local(None)` | curve alone |
| 4 tilts wide | curve alone | curve alone |
| `(−0.01, 0.05) × (−0.01, 0.01)` | curve alone | curve alone |

The same holds at 1e-10, 1e-11 and 1e-12: four cells change under the mutant.

- So the filter is live: it changes a verdict, and no row pins it.
- No existing verdict moves without it: all of `topo` is green under the mutant, and the gate probe's 25 tests are identical.
- It is not a soundness defect. The line stands above the arc there by about 1e-19 m, far inside what the tie already concedes.
- One consequence the PR does not state: with the filter, a large cell reads the horn and a small enough child refuses it. At the depth floor (cells near 2e-6) a tilt inside the band is never decided `Reflex`, so the walk does not reach this today.

### 3. The one-use line and `line_advances` guards: `line_advances` HOLDS (sure); the one-use guard is unpinned (sure)

- **`line_advances`** is load-bearing and pinned. Without it the fixture of `a_line_continuing_its_curve_is_not_admitted_by_the_tie` reads a curve whose continuation has the line on its far side.
- **One use.** `[uo]` refuses a line used twice, a slit. **DEMONSTRATED:** with the guard dropped, all of `topo` is green (run 50490791206). By inspection it is defence only: taking the wrong use flips `n`, and `lens_leaves` then fails. The brief's claim that the row pins both guards is wrong for this one.
- **A line that advances back and then bends** (a polyline): the first line is `O`; its far end is admitted in `R`, and the next line is a wall beside, read by `graph_beside` against the curve in its own column. That path is the existing one and I found nothing wrong in it (by inspection, likely).

### 4. No verdict moves outside the witness family: HOLDS (likely)

- **The census reproduces.** The implementer's two runs read 19 refusing unions without the fix (18 `Departure`, 1 `BoundaryMeetsItself`) and 9 with it, the same `BoundaryMeetsItself` at 1.4e-17 m in both. No test went from pass to fail.
- **DEMONSTRATED, the ten are certified with every pair asked.** nextest hides a passing test's output, so the PR's probe never showed the verdict of a union that built. On `-r2-gate` I made that verdict an assertion. All 15 passing tests still pass, so every union the gate builds in them reads `Embedded` with every pair asked at the gate's budgets. The refusal multiset is byte-identical to the implementer's fix run.
- **No `Crosses` is masked, as far as these tests can show.** In the base run each of the ten refused `Departure` only. The gate's own crossing witness found nothing on them before or after the fix.
- **Limits.** This is 25 tests. The PR reports neither the per-solid census nor the tour walk, which the program names as its measure (NOTE 5). The head's CI is green, which covers every pinned `clearance::embedded` row in `topo` and `sweep`.

### 5. The owed body row: the deviation is NOT acceptable as stated (sure). See MINOR 1.

### 6. The new refusal and the filed rows: HOLD (sure), with one addition

- **DEMONSTRATED, the trace is right.** The witness refuses `Uncertified { 10v3, 16v1, Vertex(14v1), Departure }` at the gate (run 50490832312), and also on the head alone with no gate, as built and turned far out (run 50491027834).
- **DEMONSTRATED, PR 9515 does not part the pair.** With its `injective.rs` diff applied, the witness refuses at the same pair and the same vertex, and editor-core's nine are unchanged (run 50490844029). The P0 row stands. Caveat: 9515's head carries a later main and does not merge onto the gate-measure base, so I applied its code diff alone; its test-row conflicts keep this side.
- **A second pair the row does not name.** `14v1 × 15v1` (plane against plane) refuses `Departure` at `Vertex(18v1)` in both poses, with and without the fix. It reads as the same shape on the bar's other face.
- The P3 two-arc row is right by reading: `curve_onward` refuses a curved other edge that runs back, and no reader takes the tie for it.

### 7. The `cover-kind-match` rename: honest in substance, a dodge in form (likely)

- **DEMONSTRATED.** I ran the gate's counter on `horn_graph` alone. Named `reach` it counts one `arm`; named `cell` it counts none. The rename is exactly what clears the gate.
- **In substance the gate fired falsely.** The rectangle arrives as the argument `r`. Nothing in the `Surface::Plane` arm reads a region off the kind; the match is there for the frame, to build `n`.
- **In form it is the blind spot the gate's header lists:** "a region built under a name the vocabulary does not hold". The new name is also wrong for this file: in `graph_read`, `cell` is the piece's cell widened to the vertex, and what `horn_graph` builds is `R`. `lens_graph` builds the same value and calls it `reach`.

## Findings

### MINOR 1. The owed body row is neither built nor scheduled, and it can be built from main's fixtures. DEMONSTRATED.

The PR says no fixture builds a line-arc cusp solid. `sweep`'s own `pipe()` and `bar_on_the_wall(0.0)` build the witness, and sibling lanes keep their body rows in `sweep` (`topo::clearance::embedded` on a built body, asked of chosen faces). My probe row does this on the head with no gate, in 6 s:

| asked | head | horn arm off |
|---|---|---|
| whole body, both poses | refuses `10v3 × 16v1`, `Vertex(14v1)` | refuses `4v1 × 10v3`, `Edge(13v3)` |
| cylinder × plane pairs alone | all `Embedded` | 8 refuse `Departure` in each pose |

The eight pairs are `4v1 × 10v3` (`13v3`), `4v1 × 16v1` (`18v5`), `6v5 × 10v3` (`28v1`), `6v5 × 16v1` (`25v1`), `5v3 × 14v1` (`19v1`), `5v3 × 15v1` (`23v1`), `7v3 × 14v1` (`22v1`) and `7v3 × 15v1` (`24v1`).

- So the reading can be pinned on main today: eight pairs `Embedded`, and the whole body pinned refusing at its named exit, which the program allows.
- I ran two poses. The mirrored and non-dyadic poses are not run.
- The deviation is disclosed in the PR body and filed nowhere under `work/`, so it is unscheduled (style Q6).
- The witness's refusal is not gate-only: asked directly, the head reproduces it.

### MINOR 2. The `Undecided` filter is live and unpinned, and the PR's argument for it is wrong. DEMONSTRATED (claim 2).

It needs either a row (the tilted fixture above is one) or the argument corrected at the site. The only comment at the site says no order of contact decides the line.

### MINOR 3. `horn_graph`'s proof does not cover a curve read from both ends. BY-INSPECTION, unsure of reach.

- The doc's first step is "every column of `R` it meets holds `E`'s own run from the vertex". Under `far_through`, `R` is widened past `E`'s far end and the graph there is `E` continued.
- `lens_leaves` reads `E`'s own span only (`e.arc`), so nothing decides the continuation against the line where the line runs past the far end's column.
- Nothing in the arm asks `th.far.is_none()`, and no row holds a horn with its far end in the cell.
- I believe it is sound for a circle or an ellipse, since the whole conic lies on one side of its tangent line; that argument is not written.
- `r2_probe_far_through` tried eight such cells and every one read `Local(None)`, including the controls. So my fixture did not reach the arm and shows nothing either way.

### NOTE 1. The one-use guard has no row and no mutant (claim 3, DEMONSTRATED green under the mutant).

### NOTE 2. The lane's rows are axis-aligned only. DEMONSTRATED otherwise by the matrix.

The line lies on the chart's `u` axis in every row, as the witness's bar does as built. The matrix reads ten generic angles and the body probe a turned pose, and both agree with the PR. The matrix would serve as a row, and it holds the consistent reflex horn the rows lack.

### NOTE 3. The tip-to-tip row could name `14v1 × 15v1` at `18v1` (claim 6, DEMONSTRATED).

### NOTE 4. The tip-to-tip P0 is still open with PR 9515's code applied (claim 6, DEMONSTRATED).

### NOTE 5. The program's measure is not reported. BY-INSPECTION.

`program.md` names the per-solid census through the gate and the tour walk. The PR reports the witness and a 24-test editor-core probe. I did not run the census either.

### NOTE 6. The witness's second body is still unmeasured, as the PR says (`1v1 × 10v7` across `32v1`). My body probe asks pipe ∪ bar only.

### NOTE 7. The unit's commits carry a model-naming `Co-Authored-By` trailer, so the head is not blind to its reviewers. BY-INSPECTION.

## Corrections to the dispatcher's claims

- **"A merge of the head with `origin/embedgate/gate`" does not merge.** The head against the gate's tip (`10dca666b7`) conflicts in eight files, `crates/topo/src/clearance.rs` among them. I ran the gate probes on the implementer's measure base instead (main `8bb750d9d5` with gate `1d77c0819f`, 99 commits behind the gate's tip). Its `horn_graph` and arm are the head's but for the `reach`/`cell` rename.
- **Claim 3** says the row pins the one-use guard. It pins `line_advances` only.
- **Claim 5's premise** ("no builder for a line-arc cusp solid") holds for `topo`'s fixtures and not for `sweep`'s, where body rows of this kind live.
- **"Gate-only":** the witness test is gate-only; the refusal is not.

## Style

Questions exercised: **Q1** (prose grep and a data grep for the copied constructions), **Q2** (blame of doc against code), **Q3**, **Q4** (grep for who cites the arm choice, in code and prose), **Q5**, **Q6**, **Q7**. **Q8 only in part:** `injective.rs` is 66,432 lines. I read lines 15,380 to 17,000 end to end, and `corner_of`, `present_corner`, `leaving`, `present_plane_corner` and the `lens_reading_rows` fixtures. I did not read the whole file.

1. **Q1, sure.** `crates/topo/src/injective.rs:15795-15805` copies `present_plane_corner`'s construction of `n` (`:14005-14022`): the frame, the line's two chart points, their order by the use, `toward_face`, and the lift to space. The copy declares itself in a comment ("`present_plane_corner`'s `n`"). `corner_extreme` builds a line's normal a third way at `:17022`. One home for this would also take the `Surface::Plane` match out of the scope the gate reads, with no rename.
2. **Q1, sure.** `:15805-15813` copies `lens_graph`'s `Presented` (`:15721-15729`) field for field under a different name. This class is wider than the PR: the grep `zero: Zero::None,` finds six such literals between 13,865 and 15,811.
3. **Q7, likely.** Naming `R` `cell` to pass a vocabulary gate (claim 7). In this file `cell` already means something else.
4. **Q4, sure.** `:16343-16351` says "the one that keeps that `R` with such an edge is the one where `leaving` decides the edge onto the face's side". There are now two such arms. The code is right and the sentence rotted.
5. **Q4, sure.** `lens_leaves`' doc (`:15559-15564`) lists its readers and their shapes and does not list `horn_graph`. `present_corner`'s step 1 (`:12177`) lists what places `O` on `E`'s face side as `leaving`, `leaves_curve` and `leaves_line`, and has no tie for a curve read edge.
6. **Q4, likely.** `stops_by` (`:16958`) says its callers hold that "`O` leaves onto the curve's face side". For a horn that now rests on the tie's conceded second order, not on `leaving`. The horn reads come back with no stop recorded (`stops 0` in the probe, against `stops 1` for the first-order arm), so nothing is wrong today; the premise has a second, weaker source the sentence does not name.
7. **Q2, likely.** `horn_graph`'s doc is a 14-line proof over about 45 lines of code, written in the same commit. Two of its steps are enforced nowhere as written: "every column ... holds `E`'s own run" (MINOR 3) and "the loop turns at the vertex back along the ray", which is true but follows from `line_advances`, which the doc does not say.
8. **Q2, sure.** The doc's last sentence does not parse: "So `O` is admitted as an edge `leaving` decides onto the face is, its far end with it."
9. **Q3, likely.** `a_line_continuing_its_curve_is_not_admitted_by_the_tie` (`:64100`) asserts only that the result is not one shape. Any refusal passes it, including a fixture that breaks before the arm. The PR's mutant shows it is reachable today; nothing keeps it so. Where else: the lane's "not read" cases assert `Local(_)` only, which is also what main returned before the fix.
10. **Q3, likely.** In `a_plane_horn_shared_along_its_curve_is_read_from_its_tie` the "tied away" case is a sliver with a lying tie, a state tier 3 cannot produce. The state it stands for, a reflex horn with a truthful tie, is not in the row (NOTE 2).
11. **Q6, sure.** The body row is disclosed and unscheduled (MINOR 1). The `Undecided` filter is "kept as a cheap filter with no mutant" on an argument that is false (MINOR 2).
12. **Q6, likely.** The counts 19 and 9 are in the tip-to-tip row's body as a measurement with nothing to re-take them. A row under `work/` is a dated writeup, so this may be acceptable; I flag it because the row will be read after the gate moves.
13. **Q5, unsure.** `graph_read`'s doc header now says the horn "is read alone the same way". It is not quite the same way: the first-order arm places the line strictly, the horn within a concession, and the two differ in whether a stop is recorded.
14. **Q7, unsure.** The arm is asked for `OnShared::Both` as well as `Read`. I could not find a body where a plane's line and arc are both shared with one partner at a horn, and the first-order arm is open to `Both` the same way.

## Wall-clock

- **Build slot:** about 2 minutes waiting, then abandoned (two sibling `topo` test builds were ahead). No local build ran.
- **Building locally:** none. Seeding the target took 3 seconds.
- **Hosted CI:** about 14 minutes from the first dispatch to the last completion, eight runs.
