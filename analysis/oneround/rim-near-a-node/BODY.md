Two rods that cross at right angles, one of them capped near the point where their axes meet, now give the same kind of answer whichever rod comes first. Where the cap is a few tolerances ε from that point, some of these Booleans built one way and refused the other, or ended in a kernel fault. This is the slow-set red `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`. **It is not PR 9446's**: that merge and its first parent answer alike in every pose at 1e-6, 1e-9 and 1e-12.

## What changed

- **A move is refused only for what the move makes false** (`Body::certify_rebased_run`). When a vertex moves, each of its edges is certified again at its new ends. That also read again whether the edge's two faces cross clearly, which the move does not touch, over faces still half joined. An edge that gives the same refusal at the ends it has now is no longer refused for moving. This was already so for the two end checks. It now also covers every check that comes after them.
  - It holds because the end checks come first in `run_checks`, and no check after them reads an end. A move that takes an end off the curve is still refused for that end.
- **A carried chord's refusal in band stands by its margin** (`chord_join::carried_chord_refusal`). A chord carried from the section, whose end or whose crossing angle is undecided, is refused as undecided, with its margin. Before, an undecided end was a kernel fault and an undecided angle was a limit of the kernel.
  - The angle has a new refusal, `JoinError::SectionArcEscalated`. The end uses `JoinError::Escalated`.
- **`TangentArc` is deleted**, with its words: nothing reaches `Moved` once the move is not refused for the angle.

## The checks after the end checks

Read one by one, and none reads an end: the residual off each surface, the witness points, the crossing angle with its arm and tube, the tangent checks, the mapped source, the chart residual, the stated image, and the plane–spline and analytic hulls. `past_the_endpoint_pins` lists them in an exhaustive match, so a new check has to be placed.

`combine.rs`'s graft was looked at and left alone. It moves nothing: it mints a new certificate at the edge's own ends and needs its value.

## What it moves

960 cells at each ε (20 offsets, 8 poses, 6 operations), at the merge base `ed898495db` and here:

| ε | built | faults | wrong bodies |
|---|---|---|---|
| 1e-6 | 237 → 240 | 42 → 24 | 0 → 0 |
| 1e-9 | 235 → 235 | 42 → 24 | 0 → 0 |
| 1e-12 | 237 → 237 | 36 → 24 | 0 → 0 |

No cell faults here that did not fault there, and none that built there refuses here. **The faults left are all `JoinDesync`, with both caps past the meeting point.** That is an open row, `two-caps-one-off-the-station-desync-the-join`, and both counts are in it.

One other row reads a refusal's new type: `a_rod_crossing_near_the_cones_base_rim_refuses_in_every_order`. With the cone second, the same check at the same margin (`1.09e-9`) is now `JoinError::Escalated`. Its tracker row suspects that the miss is between the kernel's own points and not in the input. If so, a refusal by margin tells the user to move something that is not at fault. This PR does not settle that.

## The rim row

It runs 21 offsets and skips none. At the band's three edges (ε, 10ε and √(2Kε)) the two orders decide two true sizes on either side of the edge, so there each cell must build at its closed form or refuse typed. A hundredth to either side, and everywhere else, all six must answer alike. The exceptions are named in the row (`Owes`), among them the desync above. The pins at 0.3 and 1·√(Kε) were stale: all six build there.

Where one cap leaves a sliver too thin to decide, the row now takes `Refusal::InBand` as well as `Refusal::Margin`. Main's loop check has begun to read the same sliver and carries no margin, which turned the row red at every ε once main was merged. The refusal and the sliver's width did not move.

## Tests

**Mutants**, over `topo`'s euler, kill and chord-join rows at the default ε, and `bisector_nodes` and `rim_star_nodes` at 1e-6, 1e-9 and 1e-12:

| Mutant | Rows red |
|---|---|
| checks after the ends not excused | the gate's new row; the rim row at 1e-6 |
| every refusal, ends included, excused without asking at the present ends | 14 rows of `euler`, `euler_kill` and `review_m1_pr4` |
| the angle read before the ends | the gate's new row |
| the angle moved before the ends in the list | the gate's new row; the rim row at 1e-6 |
| the undecided angle's refusal dropped | the rim row and 4 others at every ε, 1 more at 1e-9 |
| the undecided arm's refusal dropped | the rim row at every ε |
| the undecided end's refusal dropped | the rim row at every ε |
| the angle that reads zero has no refusal of its own | the rim row and 2 others at every ε |
| **every check before the ends listed as after them** | **none** |
| **only the angle excused, no other later check** | **none** |
| **a later check's refusal excused without asking at the present ends** | **none** |

The last three are gaps in the rows, and no test was built for them. The mutants were planted on `48bb212c7b`, before main was merged. That merge moved no line of either repair.

**What ran.** The head is `fb049978c5`. It differs from `9945f703f9`, the merge of main, by six lines of `bisector_nodes.rs`, a slow-set file.

On `9945f703f9`:

- `topo` and `editor-core`, fast set, default ε: 9,563 pass.
- `sweep`, fast set, default ε: 3,008 pass.
- The 960 cells above, at each ε.
- clippy at all targets and features on the three crates, and `-p topo --lib`.

On `fb049978c5`:

- `bisector_nodes`, `rim_star_nodes` and the cone row, slow set included: 42 of 42 pass at 1e-6 and 1e-9, and 41 at 1e-12. The red is the glued rod below.
- clippy on `sweep`, and the gates.

On `48bb212c7b`, before the merge: 1,248 slow rows of `topo` and `sweep`, chosen by name, at the default ε: 1,228 pass and 20 are red. One was the cone row above, since re-pinned. 17 give the same message at the merge base, and the other 2 match the reds filed for main in `work/green/`. The slow set was not run again after the merge.

**Red at 1e-12, and main's:** `a_rod_glued_in_its_bore_answers_alike_in_either_order` fails at the merge base with the same message as on `48bb212c7b`, digit for digit. After the merge it stops on the same decision, with one of its two margins at `−9.38e-12` where it was `−9.28e-12`. Main itself was not run at that commit.

**Not run:** no `Interval` run of these rows was made beyond what the fast set holds.

## Tracker

- Closed: this row, `a-cap-ten-zeros-off-a-node-aborts-at-the-join` (moved here from `embedcorner`), and tang's `the-rebased-arc-mapping-renames-every-boolean-rebase-refusal`.
- Opened: `work/topo/a-stale-start-hides-a-moved-end-from-the-re-basing-gate` (P3). An edge whose start is already off its curve gives the same refusal before and after a move of its other end, so that move is not refused. It was so before this change.

## Where it departs from the item

- The item names PR 9446 and an offset of 0.3·√(Kε). The cause is not that PR, and the offset is 0.03. Both are corrected in the row; its id stays.
- At the band's three edges the row asks for less than that the orders answer alike, as above.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs8C68DpwbiuSgzubvi
