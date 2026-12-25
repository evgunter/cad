# Review of PR 10977 at `28964f23ec4` (base `79c8d9a3722`)

## Verdict: APPROVE-WITH-FIXES

The diff moves no value, and the gate and its self-test pass. Two things have to change first:
- **The new P2 row is a P0.** A wrong body is built through `WITNESS_SEGMENT_CAP` at its own value, 128 (finding 1).
- **Four `cap` markers are the wrong class**: `BALLS`, `GROWN_ON`, `LOOKED`, `DEFAULT_MAX_CELL_DEPTH` (findings 2–4).

Paths are under `crates/topo/src/` unless said.

## Findings

**1. MAJOR, DEMONSTRATED, `sure`. A reached `WITNESS_SEGMENT_CAP` builds a wrong body at 128, with no finding, at `Tier3Prime`.**

The row (`work/scalar/a-reached-cap-picks-whether-two-faces-are-glued-…md:13-14, 38-40, 55-61`) and the PR body say no input is known at the cap's own value and no wrong body was found.

*Input:*
- Bar A is `[0,10]×[0,1]×[0,1]`. Its end at x = 10 is a half circle of 64 chords, radius 0.5.
- Bar B is `[0,1]×[0,9]×[1,2]`, with its end at y = 9 made the same way. It rests across A, flush at x = 0 and y = 0. The two seat faces have 67 segments each.
- The tool is both bars through `finish_assembled(Assembled::of_solids(..))`.
- The target U is the L prism `(4.5,-0.5) (5.5,-0.5) (5.5,5.5) (-0.5,5.5) (-0.5,4.5) (4.5,4.5)`, z 0.5 to 1.5. It joins the bars away from the seat.

| Segments | Cap | Census | `U ∪ tool` |
|---|---|---|---|
| 64 + 64 | 128 | 0 findings, 1 face pair | refused, `TouchesItself` |
| 67 + 67 | 128 | 0 findings, 8 lower cells, no face pair, `Tier3Prime` | **builds**, 1 solid, `Tier3Prime` |
| 67 + 67 | 1024 | 0 findings, 1 face pair | refused, `TouchesItself` |

- **The body is wrong.** At `(0.5,0.5,1)` it reads `OnBoundary`, and at z = 0.9 and z = 1.1 it reads `In`. The seat is left inside it as a crack.
- `U ∪ (A ∪ B)` has 148 faces and area 118.711. This body has 150 faces and area 120.711, so the seat is counted twice. The volumes agree.

*Path:*
1. `chart_region.rs:2566` refuses.
2. `opposed_area` drops the refusal (`census.rs:9597`).
3. The pair falls through at `census.rs:9103`.
4. `record_at_rest` holds lower cells only.
5. `Held::apart` (`boolean/ops.rs:7710-7747`) looks for a face-face record, finds none, and passes the body. Its own doc says that the census and tier 3′ do not read this case.

- **The row names the wrong readers.** It lists `nary.rs` and `material.rs`. `ops.rs:7733`, the guard that is lost, and `vtxfac.rs:222` also read face pairs.
- **The cut that the row left unrun refuses.** Slab − tool gives `EdgeInFace`, which tells the user "a kernel defect; report it". A block all round gives `Revert`. With the seat's face pair recorded, both poses build.
- **Reach:** STEP import runs the same door (`step-import/src/lib.rs:1341`) and refuses only on findings, of which there are none here. I did not run the importer.
- By the brief's own rule the row is P0. The two `WITNESS_*` markers are right to stay `unsettled`. `WITNESS_CELL_CAP` shares the path, but I did not reach it.

**2. MINOR, DEMONSTRATED, `sure`. `BALLS` (`lean.rs:74`) is no `cap`: more balls turn an answer into a refusal.**
- The marker says "a lower bound can only leave the selection in band". The doc above it (`:70-72`) says "more only raise the bound from below". On a cone that is false.
- `along` keeps the farthest advance, but the bound read at that length (`Ruled::whole`, `Ruled::short`, `both_ways`) is not monotone in it.
- *Input:* a 3° cone frustum, radius 0.05 to 1, with the pull 3.4e-9 rad past the half-angle and ε 1e-9.

| Balls | Bound from below | `decide_between`, as `leans_as` asks it |
|---|---|---|
| 8 | 1.035e-8 | `Positive` |
| 16 | 9.922e-9 | refused, in band |
| 64 | 9.636e-9 | refused, in band |

- Its sibling `RIM` (`:67`) is `construction` on the same ground. No wrong answer results.
- I asked `face_lean` and `decide_between` directly. `editor-core` was not built.

**3. MINOR. `GROWN_ON` (`loop_winding/turn.rs:151`, DEMONSTRATED, `sure`) and `LOOKED` (`:128`, BY-INSPECTION, `sure`) are no `cap`s.**
- `Region::search` (`:628`) reads a turn only where every point found agrees, and otherwise refuses as `Crosses`. A lobe that is not looked from is not seen.
- *Input:* a figure of eight with its crossing at the origin.
  - The right lobe reaches x = 1 in edges about 0.2 long.
  - The left lobe is 5e-10 smaller, in edges about 0.1 long.
  - 70 edges in all.
- At 16 the loop reads a turn, with no finding of it. At 24 and above both caps refuse, `LoopTurnUndecided` / `Crosses`.
- The PR body calls the same search's `LOOKED`, `LEVELS` and `MOVED` in `clear_point.rs` `construction` on exactly this ground, "That is why they are not caps".
- `LOOKED`'s marker also names a second pick, the two edges that a refusal names.
- **What it costs:** in the variant whose lobes meet at vertices, check 9 refuses the body as `LoopCrossesItself` at every count, so there it moves only which findings are told.
- `CLIMBS` (`:156`) holds at `f64`, since the deepest centre of each turn is kept. Over a box, `unsure`: one more point can make `beside` escalate.

**4. MINOR, BY-INSPECTION, `sure`. `DEFAULT_MAX_CELL_DEPTH` (`clearance.rs:810`) states its own pick and is still `cap`.**
- The marker says "where a violation is looked for, and so which is reported, turns on it too". Under the gate's tie rule that is `construction`.
- Path: `probe_here` (`clearance.rs:4641-4650`) → `offer` → `BoundVerdict::Violated` → `editor-core/src/clearance.rs:2476-2500` → `pncad/src/analysis.rs:366`.
- The witness is an answer that a user reads. For an upper bound, a probe declined as `BoxDependent` also ends the walk there (doc at `:4622-4627`).

**5. MINOR, BY-INSPECTION, `sure`. Embedding does not have "only two hosts".** `editor-core/src/clearance.rs:1681-1745` asks it of one body under `StrictlyPositive` (`strict_same`, `same_body` into `engine.sweep`), with this depth constant at `:192`. Refusals there are typed (`ClearanceRefusal::Engine`), so the other embedding caps still hold. The body's sentence and its table row are wrong.

**6. MINOR, BY-INSPECTION, `sure`. `MINTING_PASSES` (`census.rs:15945`): the class holds, the reason does not.** The body is finished, as an `AtRestBody` at `Bar::Tier3`, with the findings handed back (`validate.rs:13853-13900`). Nothing "bars the body from being at rest". Import then refuses; the `editor-core` product keeps the findings. No finding says that the passes ran out.

**7. MINOR, BY-INSPECTION, `sure` of the reasons, `likely` of the outcome. Both `floor` reasons are false beside zero.**
- "Halves no further" (`spline_trim/side.rs:134`) and "no more bits to cut" (`edge_pieces.rs:16`) fail for a coordinate or parameter near 0. An `f64` there halves far past 60, and chains are held about the chart's start, so places near 0 are ordinary.
- `PLACE_HALVINGS` (`injective.rs:12455`) and `ROOT_HALVINGS` (`offset_derive.rs:2396`) are `construction` for exactly this ("save about a parameter of zero").
- The outcome holds on another ground: a point that near an edge is not clear. For `MOST_PIECES` the finest piece ends the loop first on any edge under about 7e13·ε, which is 96 m at the least ε.

**8. NOTE, DEMONSTRATED on toy inputs, `sure`. `site_scan.py` can take a production file for a test file, silently.** `re.search(PATH_MOD % name, raw)` takes the first `#[path] mod NAME;` in the raw file. A comment, a `#[cfg(not(test))]` twin, or an inner `mod` of that name earlier in the file each made it exclude `real.rs`. Nothing in the tree is spelled so today (claim 6).

**9. NOTE, BY-INSPECTION. Smaller inaccuracies.**
- `LOOKS` (`part_distance.rs:478`) says "every stretch is looked at"; the loop returns at `:808` once the cost is over. `sure`
- `MOST_CUTS` (`cover/stretches.rs:403`) does not say that it sets how `STRETCHES` is spent, and so whether the side is read. `likely`
- `STALL_CUTS` refuses as `BandGap`, which names no bound. `sure`
- `REFINE_HALVINGS`: the body omits its reader at `census.rs:6013`. `sure`
- `DEFAULT_MAX_MIN_SEP_PAIRS`: the "reader" cited at `clearance.rs:2798` is a constant's definition. `min_separation` has no production caller. `sure`
- The body says that three test files were read as production. Five were: also `boolean/crossing_review_a.rs` and `census/pierce_tilted.rs`. `sure`

**10. NOTE, DEMONSTRATED, `sure`, outside this PR. The same crack is built with no cap at all.** Three two-bar tools with true arcs have census findings and no records. Each unions with a similar L into one solid with the seat's middle `OnBoundary`, at `Tier3`. There the findings are told, but `Held::apart` still rests on the record alone.

## Claims

1. **No `cap` picks: falsified** for `BALLS`, `GROWN_ON`, `LOOKED`, `DEFAULT_MAX_CELL_DEPTH`. `CLIMBS` is not settled over a box. The other 35 hold (table).
2. **Spline side: holds.** A certificate that would pass `PIECES` ends the reading at once, so raising it moves no answer. `NotFound` is true: its doc says the search may have missed the point, and its sentence says none "is found". `CHORDS` is `unspendable`, not `construction` as the brief has it.
3. **`unspendable`: holds, but for the reason of `LOOKS`.** `BISECTED`: a geometric bisection from any finite ratio ends in about 16 of its 32 steps.
4. **`floor`: the outcome holds, both reasons do not** (7).
5. **The P2 row: the paths are as told, the cost is not.** *Rest:* falsified (1). *Glue:* holds by reading. A parted pair enters `verified.one_carrier` and `rest_contacts` as a glued one does, and only the result's records differ (`one_carrier_glue`, `ops.rs:7508`). No glue was run.
6. **Gate change: holds today.** 86 files are newly excluded crate-wide. Every one is mounted by `#[cfg(test)]` and none by production code. Five of them are not already excluded by name. Latent hole: (8).
7. **Nothing moved: holds.** The code in the diff is five loops with a named count, and one assert message.

## The 40 caps, read to the reader's end

| Constant | End | Holds |
|---|---|---|
| `CLUSTER_BUDGET` | window refused, or the touch read as the face's, as if shown on it | yes |
| `PLACEMENT_TRIES` | face reading refuses | yes |
| `REFINE_HALVINGS` | `TangencyUnsupported`, `NotCertifiable`, or an escalation in band | yes |
| `CHOICE_PAIRS` | `SharedVertexCrossings` | yes |
| `NEARER_READS` | `BranchUnfound`; every sign answered is certified | yes |
| `BALL_VISITS` | point refused; another ray is cast, and every ray that answers agrees | yes |
| `PAIR_VISITS` | `LoopsNotShownApart`; the volume refuses | yes |
| `side.rs` `PIECES` | `SplineSideWhy::RanOut` | yes |
| `EPS_READS` | no ε named, and not why | yes |
| `MINTING_PASSES` | finding kept, body finished at `Tier3` | yes, reason wrong (6) |
| `ENCLOSURE_PIECES` | check 6 refuses. A slit's area never passes at any count. A merge passes over an unread hole, and check 6 re-reads that loop | yes |
| `LOOKED` | an unseen lobe reads as a turn | **no** (3) |
| `GROWN_ON` | same | **no** (3) |
| `CLIMBS` | deepest kept | `f64` yes, box `unsure` |
| `BALLS` | the bound can fall | **no** (2) |
| `CAVITY_MAX_CELL_PAIRS` | `CavityUncertified` | yes |
| `PAIR_MAX_CELL_PAIRS` | `InterferenceUncertified` | yes |
| `ARC_SPLIT_BUDGET` | wider cuts, which can only refuse | yes |
| `DEFAULT_MAX_CELL_DEPTH` | refuses, and picks the witness | **no** (4) |
| `DEFAULT_MAX_BRACKET_PAIRS` | `BracketBudget`, or left open to the cells | yes |
| `DEFAULT_MAX_MIN_SEP_PAIRS` | wider bracket; tests only | yes |
| `CUSP_DEPTH` | refusal stands | yes |
| `FINE_SPLITS` | refusal stands | yes |
| `past_line` `HALVINGS` | wider extent | yes |
| `SEARCH_ROUNDS` | lower bound stands | yes |
| `NEAR_CUTS` | not shown clear, cells read | yes |
| `CONTACT_PIECES` | pair split | yes |
| `CHAIN_HALVINGS` | winding undecided, split | yes |
| `CHAIN_VISITS` | same | yes |
| `WITHIN` | wall not told, split | yes |
| `NARROW` | wider ends, certificate withheld | yes |
| `LEAVES` | piece not told, split | yes |
| `END_READINGS` | crossing withheld | yes |
| `edge_piece` `DEPTH` | wider piece, certificate withheld | yes |
| `RUN_CUTS` | `BracketBudget` | yes |
| `FEET_BUDGET` | left to the cells | yes |
| `RUN_STATIONS` | no side, left to the cells | yes |
| `WITNESS_CELLS` | `CellBudget::WitnessCells` | yes |
| `CLOSER_CUTS` | lower distance, left to the cells | yes |
| `STALL_CUTS` | `BandGap` | yes |

## Style

Exercised: Q1, Q2, Q4, Q5, Q6, Q7, Q8. Q3 only on the gate's new self-test case. **S1–S3 matter most.**

- **S1. Docs and markers name opposite classes** (`sure`; class). `chain_parity.rs:21-25`: "**A cap**" above `construction`. `pcurves_rings.rs:95-102`, twice: "a work bound" above `construction`. `spline_region.rs:71-78`: "a cap" above `unsettled`. The seven docs that said "no cap" were swept, but the ones that say "a cap" were not. I would look at every doc above a non-`cap` marker.
- **S2. One search, two class vocabularies** (`sure`). `clear_point.rs` and `loop_winding/turn.rs` are the same search over a sheet and a plane. They share the names `LOOKED` and `CHORDS`, and nothing says that one mirrors the other. Finding 3 is that drift.
- **S3. Half a reason hidden after a semicolon** (`sure`; class). `DEFAULT_MAX_CELL_DEPTH` and `LOOKED` both end in "turns on it too". That phrase is what the tie rule was written for, so a grep for "too" and "and so which" over `cap` markers would find these.
- **S4. The class has two homes** (`likely`). `BALLS`, `PAIR_VISITS` and `LEAVES` say "A cap" in the doc and again in the marker. If a class changes, the doc stays behind, as in S1.
- **S5. Markers by reference** (`likely`). "As `LOOKED`", "as `PIECE_DEPTH`" and "ends as `ENCLOSURE_PIECES`'s does" send a reader to another constant, twice in another file. `turn.rs:127` packs three facts into one clause.
- **S6. Comparatives with nothing to compare to** (`likely`). "Stands wider", "stands lower" and "stands looser" do not say than what. "Refuse by their own bounds" and "refuses as its own reading states" name no refusal, though the gate's help asks how it is told.
- **S7. "No loop" for numbers that decide much** (`likely`). `LOOKED_BESIDE`, `MOST_CUTS` and `FIRST_LOOK` are marked by what they are not. Their neighbours say what turns on the number.
- **S8. `WITNESS_CELLS = RUN_CUTS`** (`unsure`). One number has two roles and two refusals, so a factor on one moves the other.
- **S9. `test_only(code, raw)` finds a mount in one text and reads its path from another** (`likely`). The two are joined by name and not by place, which is the root of finding 8.
- **S10. Evidence that cannot go red** (`sure`; Q6). The row's scaled-cap table came from a throwaway test that is in no file. Nothing would show it stale, and it missed the case that breaks.

The seven docs that lost "Part of the construction, and no cap" say as much as before (`sure`).

## Deviations

- *Disclosed:* new constants of #10970 marked here, and `site_scan.py` changed for nine other gates. Both improve things.
- *Disclosed:* `DEFAULT_MAX_CELL_DEPTH` kept as `cap` with a second half. Not an improvement (4).
- *Disclosed:* what a cut builds was not run. That gap hid finding 1.
- *Silent:* none found.

## What I ran, and what I did not

- **Ran:** the gate and its `--selftest` (pass), `work.py lint` (0 problems), and a script comparing the old and new exclusions over 1,544 files.
- **Ran:** one probe example on `sweep` (`f64`, ε 1e-9), with dials on `BALLS`, `GROWN_ON`, `LOOKED` and `WITNESS_SEGMENT_CAP`. In finding 1 the 128 rows ran at the shipped value.
- **Read:** the whole crates diff, all 97 markers, and every `cap` to its last reader.
- **Did not run:** the test suites, clippy, any mutant, the `Interval` scalar, STEP import, `editor-core`, `LOOKED` at another count, `WITNESS_CELL_CAP`, or any glue.
- **One slip:** I ran `git stash` and at once `git stash pop` in my worktree. The stash list is shared with your checkout. It held only my entry and is empty again.
- The target directory and the worktree are deleted. The probe is kept at `/tmp/claude-0/s/185214582322/scratchpad/zz_probe.rs`, with its dials in `/tmp/claude-0/s/185214582322/scratchpad/probe-dials.patch`. Run it with `own` and `ref` for finding 1, `edge` for 2, `eight` and `pinch` for 3, `arcs` for 10.
