# Confirming read of PR 11327 at 67440a3ae0 (base 1d9d98c7692, built and run beside it)

## Verdict: NOT-MERGEABLE-AS-IS

The flat cases that A and B found are cured, and they agree with `blend(p) ⊔ q` in several hundred scenes. But the fix pass brought two regressions: ordinary scenes that main builds and the head refuses. It also says one overlap for certain where there is none. All three come from what the carves now name as cut off or minted.

**How I tested.** A runner on my branch reads scenes from a file. It blends the assembly whole, then each piece alone and then assembled, and compares body, records by coordinates, overlaps and unread pairs. I ran the same scenes on main for the findings below. I confirmed the cause of M1 and M2 by switching off one line for each.

## New findings

**M1 (MAJOR, regression). A piece that rests clear of a rounded or chamfered round rim refuses the blend.** DEMONSTRATED, sure.
- **Code:** `crates/sweep/src/blend/naming.rs`, `BlendNaming::lineage`, the loop over `self.strips`.
- **Scene:** a rod of radius 0.5, its top rim cut at 0.2, and anything standing on the top inside the trimline. A concentric rod of radius 0.1, a centred 0.2 square and a square of half-width 0.2 all fail with `ContactCarry { Unread { record: 0, cells: [Edge, Face] } }`.
- **Count:** 32 of 32 runs refuse (22 scenes, both verbs on some). Main builds all 32.
- **Round a post's foot** (filled to 0.8 from the axis):
  - Clear of the fill, a block over x 0.8..1.2, y 0.1..0.5, whose nearest corner is at 0.806, refuses.
  - Three blocks that touch the circle and a rod tangent to it from outside refuse too. Main builds each of these.
  - 18 other runs with a block clear of the foot build on the head.
- **Cause:** the lineage now names the rim's trims as minted in the support. Main named only `trims` and `feet` there. So the round trim is read against the other piece's face, which the confirm cannot read. No removed part holds the touch, so the carry refuses, even though the two faces' own rest did land.
- **Proof of cause:** with the rim trims left out of `minted`, every one of these scenes builds again.
- No row has a piece on a blended rod's top. The row "clear of a foot" uses x from 1.2, which happens to read.

**M2 (MAJOR, regression). Two pieces that share only an edge, both blended alike there in one request, refuse `MintedMeeting`.** DEMONSTRATED, sure.
- **Code:** same file, `lineage`, the push of `split.at` into `minted`.
- **Scene:** cube [0,1]³ and cube [0,1]×[1,2]×[1,2], with the upright edges (1,1,0–1) and (1,1,1–2) both blended at 0.2. Fillet and chamfer refuse. Main builds both, and its chamfer equals the direct side.
- The same happens for two cubes side by side that share an upright edge, and for B's M2 scene with the L's two uprights and the block's upright. A random scene (own1-43) hit it too, and main builds that one.
- Two requests in sequence build on the head, and refuse on main.
- **Cause:** each split vertex is now a minted cell of its edge, and two of them meet with no rest of two faces to hold them. Without that push, all of these build except that B's scene then differs from the direct side in its records.
- The PR body says two pieces cut alike rest on each other. That holds only where two faces rest.

**M3 (MAJOR). A certain overlap that is not there, in the pocket of a mixed corner.** DEMONSTRATED at f64 and Interval, sure. Main refuses `Stale` in the four of these I ran there, so it is a new false statement and no regression from a right answer.
- **Code:** `crates/sweep/src/blend/open/planar.rs` (`blank_phase`, the strip of each chord), `ContactRecords::resting_on`, `reach::covered`.
- **Scene:** the L, chamfering at 0.2 its crease and the two top edges that meet it at (1,1,1). A small block sits on the wall at x 1..1.02, y 1.01..1.02, z 0.95..0.97.
- **Result:** the head says one overlap. `blend(p) ⊔ q` says none and nothing undecided. A Boolean `∩` of the block and the blended L is empty.
- **By hand:** the corner's flat runs through (1,1.2,0.8), (1.2,1,0.8), (1.1172,0.8,1) and (0.8,1.1172,1). It meets the line x = y = 1 at z = 0.941, so the block is in air.
- **Cause:** the wall is parted along the strut from the corner to the foot. The crease's half is called covered up to the corner, but near the top the other two bands have taken that material away.
- It scales with the size. 10 of 90 random scenes at such corners show it, with leaning walls too, and the smallest pieces near the top are the ones hit.
- So "what still touches a covered strip … is in the material that covers it" is false at a mixed corner. The rows try only the pocket on the top and the one at the foot, not the walls.

**M4 (MAJOR, A's MAJOR 2 half-fixed). A round piece tangent to the wall at the trimline still refuses the chamfer.** DEMONSTRATED, sure. Main refuses it in the same words.
- **Code:** `census/made_touches.rs`, `let_go`.
- **Scene:** A's own rod, radius 0.8 about (1.8, 1.5), and radius 0.7: `NotFinished { CoincidentWedgesOverlap }`. The direct side builds and says one overlap. Radii 0.1 to 0.6 build.
- **Cause (by inspection):** `let_go` needs `!left(of)`. Where a curved pair stays unread, the record is kept, and the gate then refuses it.
- The rule says an overlap is a finding and never a refusal. Neither README lists this as *Not yet*.

**m1 (MINOR). The blend also says "undecided" where the request does not touch the other piece.** DEMONSTRATED, sure. In 16 of the 90 mixed-corner scenes it says so of a small block clear of the fill, and the direct side says nothing. The body and the tracker row allow this only where the request also cuts the other piece.

**m2 (MINOR). A third difference that no tracker row covers.** DEMONSTRATED, sure. A block across a notch whose two creases are both filled overlaps both fills. The assembly says 2 overlaps, the blend 1. The README's "one per pair of pieces" may intend that, but the new row would go red on it, and the body says there are only two differences.

**m3 (MINOR). Conditions that no row in the new file catches.** DEMONSTRATED for that file only. I did not run the faults on sweep's or topo's rows. I ran it without its three round-foot rows.

| Planted fault | Rows red |
|---|---|
| `said` always true in `made_touches` | 0 |
| a record is let go although the reading found it (probably equivalent, the gate records it again) | 0 |
| any two faces count as planar in `two_planes` | 0 |
| `contact_grown` empty | 0 |
| the one-sided filter off (matters only to a split or Boolean) | 0 |
| `left` ignored | 1 |
| `grown` not named | 1 |
| mixed pocket not named | 1 |
| unread cells not handed on | 1 |
| split pieces not named removed | 2 |
| an undecided entry not upgraded | 2 |
| `covered` never says | 2 |
| `resting_on` always yes | 7 |

**NOTE 1.** Where the `⊔` itself could not decide (every corner of one piece on the other's boundary), it records nothing. The carry then has nothing to carry, and the blend says nothing of touches that `blend(p) ⊔ q` records. Example: triangle (1,1.3) (1,1.05) (1.1,1) by the L. The `⊔` does say the touches. This is A's NOTE 2, and I found it in all-flat scenes too.

**NOTE 2.** Two random scenes differ the other way: the assembly leaves flat touches unread and the blend records them. The new row would go red on such a scene.

## A's and B's findings

| Finding | State |
|---|---|
| A MAJOR 1, rests up to the trimline from inside | Cured on straight trimlines: walls, bars, corner point, side edge, two- and three-band corners, nook. Refused at a round one (M1). |
| A MAJOR 2, leaning into a chamfer | **Half-fixed**: triangles cured, A's rod not (M4) |
| A MAJOR 3, docs say done | **Not cured**: true again of M1 and M4 |
| A MINOR 1, the cap's corner | Cured: `cut_off`'s guess is gone, the carve says it |
| A MINOR 2, `on_removed` drops what it cannot read | Cured by argument: `resting_on` drops it too, but the doc says who answers. I found no silent case. |
| A MINOR 3, conditions with no row | Partly (m3) |
| A MINOR 4, hosted gate | Not re-checked |
| B M1, false overlap and piece order | Cured: y = 1.3, 1.4, 1.45, and the row with both orders. A new false overlap is M3. |
| B M2, cap cut and filled | Its silent loss is cured, also with [1,2]² blocks. The variant with the block's upright now **refuses** (M2). |
| B M3, touches that end on the trimline | B's four scenes cured, both verbs. Refused at a round trimline (M1). |
| B m1, support that another band fills | Cured |
| B m2, `lineage`'s doc | Cured |
| B m3, "recorded once" claims too much | **Half-fixed**: planar and area were added, but "on one of them or on both" is still untrue of a split. `ContactRecords::placed` drops a held pair only off a cut. By inspection, likely. |
| B m4, faults that survive | Partly (m3) |

## Claims

1. **Falsified**, by the table.
2. **Falsified** by M3. Held otherwise:
   - 160 random requests that also blend the other piece, each kind of its edges, orders shuffled: 137 the same, 23 with only the surplus "undecided", no false and no missed overlap.
   - Behind a thin wall, in a notch, and by a line or a point: held.
   - Two different carves whose strips lie side by side on one support: not tested.
3. **Held** for silence. About 480 random scenes on the L (one band, several, own bands, two requests), plus some 70 by hand. 120 of the 480 were the "own" set, most of which refuse on both sides. In the two-request set 46 of 120 were bad scenes of mine. No touch lost in silence but NOTE 1. The two-request scenes that count one overlap fewer had it said at the first request.
4. **Held for silence, falsified for refusals** (M4). Cost: with 50 other pieces, half of them touching, a blend away from any touch took 6.4 s on the head and 6.7 s on main (debug build, busy machine). A blend that keeps a touch took 9.6 s, and main refuses that scene. I could not isolate the new step's own cost.
5. **Falsified**: round trimlines (M1) and a tangent rod (M4). Held for flat pieces at straight trimlines, both verbs, f64 and Interval.
6. **Held** for Booleans: 130 random `−`, `∩`, `∪` over touching pairs print the same on head and main (58 with records, 16 refusing on both). Split, shell, draft and `⊔` by inspection only.
7. **Partly.** The oracle is independent. But it counts overlaps without saying between which pieces, it ignores all unread pairs beside an overlap, and it is wider than reality in m1, m2 and NOTE 2. It has no piece on a blended rod's top.
8. **Held** as far as the two rows go. They hid no overlap or touch in my scenes. m1 and m2 fall outside them.
9. **Held.** 95 scenes at 1e-6 and 1e-12 give the same tally of verdicts at each. The least ε itself was not run.
10. **Falsified.**
    - Body: "A piece that ends on the edge of the fill is read there as anything else is", "Two pieces … cut alike", and "Where the rule is still not met".
    - Sweep README: "*A touch on a strip that `F` covers* is in the added material".
    - The new test's doc on the pocket row says a chamfer's band ends "through the corner, and leaves no pocket". It passes 0.06 to 0.15 off the corner, at sizes 0.2 to 0.5.

The red rows: I take all five as main's, as your later message settled, and did not run them. M1 and M2 are red on no existing row that I know of.

## The two rules in `crates/topo/README.md`

- **"A touch is recorded once": mostly follows.** DESIGN `[topology.records]` calls a record "a pair of the body's cells … whose interiors meet". Read literally, a made edge that crosses the other face's interior is such a pair, and DESIGN names no exception for one that a rest holds. The `⊔`'s census already records only the two faces there, so the rule brings the carry in line with it. It is a reading of DESIGN that DESIGN does not state, so it is worth one sentence to Ev. "On both" is also not what a split does.
- **"A kept piece that does not read is let go only for an operation whose gate reads it again": decides something new.** DESIGN says that records are "never re-derived at the gate", and that a touch arises from the carry or "where cells it minted meet". Here a kept cell is relabelled as grown (`with_grown(unread)`) so that the gate decides it afresh. `[topology.tiers]` lets a gate read the cells a door *made*, and this one was not made. I think the behaviour is sensible, but by the test in CLAUDE.md it is Ev's to agree. The body's "decide nothing that the paragraph decided otherwise" undersells it.

## Style

Questions exercised: Q1 to Q5, Q7. Q8 for `strips.rs`, `made_touches.rs`, `naming.rs` and the carry.

- **(matters most) Q7, sure.** `naming.rs`, `lineage`: `minted` now serves two readers. The carry asks "may the touch have landed here?", and `MadeCells` asks "is this new?". Adding rows to it changed the first answer for scenes no one was looking at. That is M1 and M2.
- **(matters) Q7, sure.** `Strip::covered` is the convexity of one crease, fixed when the strip is cut. Whether the final material covers the strip depends on every band at the corner. That is M3.
- **(matters) Q3, sure.** The row file's scenes were chosen near earlier findings. Nothing in it walks a plain case per band shape, such as "a piece resting clear of the blend" for the rim, ruled, mixed and annulus carves.
- **Q7, likely.** `made_touches.rs` runs the gate's reading once to drop records, and `validate_made` runs it again to record. Two readings that must agree.
- **Q7, likely.** `Strips::hold` keeps a cursor (`before`) into another struct's two vectors and must be called once per carve. No type holds that.
- **Q2, likely.** `strips.rs`, `shape`: where a curve is refused, a member is dropped with no trace. The body says no scene reaches it.
- **Q1, unsure.** `reach::covered` picks a face for a cell by its own `match`, as B noted beside `added_material`.
- **Q3, likely.** `a_blend_over_an_assembly…`: `added: want.added` and the conditional `unread` overwrite fields before comparing. Listing the allowed differences by scene would be plainer. The file's 17 rows took 6 min 38 s here on a busy machine.
- **Q4, sure.** "D1" is still cited in `contact_records.rs` and `naming.rs`, which DESIGN lists as old numbering.

Ratings: structure 3/5, tests 3/5, honesty of docs 3/5. The body is candid about its limits, but it does not know of M1 and M2.

## Branch, and what I did not get to

Branch `bypiece/review-11327-cq7m3`, commit 6274dd07172300b886d5a999cebd4b95fbe1a526. `crates/editor-core/tests/review_c/` holds the runner (test target `review_c`, `SCENES=<file>`), the scene files (`clear.txt`, `kiss.txt`, `pocket.txt`, `pk.txt`, `curved.txt`, `ab.txt`) and `faults.patch` (faults 18 and 19 are the two causes). It prints and asserts nothing, so it is not a row for the suite. `every_suite_file_is_aggregated` and clippy were not run on it.

Not reached: split, shell and draft by a run; sweep's and topo's own suites; the new rows at another ε; random scenes at Interval beyond about 45; cones and spheres; self-touch; the viewer and Python. PR 10424's new rim carve is not in what I read. M1's cause is in the lineage and not in the carve, so I expect it to survive that merge. My targets and the base worktree are deleted.

