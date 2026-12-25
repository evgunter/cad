# PR 10961, second attack: head 1c3200411 (main 2ef88b95d merged in)

**Verdict: merge after fixes.** All MAJORs are fixed, and I found no wrong answer that comes from the record or the pick's mark.
One new MAJOR: a divided FACE also carries over in silence, and an inserted cut reaches it only since this PR. The PR says the seam is the only such shape.
The PR has moved to 03f8eb5b8 since. I read only parts of that diff (the `Copy` tag, now 69, with no duplicate found by a text search; `emit_topo.rs`) and ran nothing on it.

## MAJOR (new): a piece of a face that is divided upstream keeps its name on one piece
- Model: plate 12 x 4. An L-shaped slot, one ordinary tool, cuts off the land x 0..4, y 0..2. The land is selected. A notch x 1..2, y -1..2.2 then goes in BEFORE the slot, so the land is in two: x 0..1 and 2..4.
- The selection should refuse (N1: "where it is divided ... the name does not resolve"). It takes 2..4. Run on both trees (probe `d7_a_land_divided_upstream`):

| the slot | edit | main 2ef88b95d | this head |
|---|---|---|---|
| L-shaped, one tool | the notch is slid in by a value | takes 2..4 | takes 2..4 |
| L-shaped, one tool | the notch's cut is inserted | **refuses** | **takes 2..4** |
| slot and end trim, one list | value / inserted | takes 2..4 / **refuses** | takes 2..4 / **takes 2..4** |
| slot, then end trim, two cuts | value / inserted | refuses / refuses | refuses / refuses |

- Why (from the names and N2, not traced in the code): `Borders` cites the walls that divide the face at that one cut. The piece 2..4 still meets both of the slot's walls, so it has the old name. The piece 0..1 meets one, so it has another. The names differ, so nothing ties. No two tools are coplanar.
- It needs a piece told by two or more walls of one cut (an L, a pocket's corner, a list), and an earlier cut that divides that piece. With one straight wall both pieces should tie (reasoned, not run).
- I found no tracker row for it in `work/borders` or `work/refs`, and no *Not yet* at N1 or N2. The PR's table ("divided ... refuses, and the pieces are offered") and "the other 11 are one shape" do not cover it.
- Before merge: file it at P1, put a *Not yet* beside N1/N2, correct the PR's table and *Known gaps*, and add a row. The naming fix is N2's own question and can be its own unit.

## The seam along a merged wall (the author's 11 flags)
- The account of it is true. Run on both trees: a value move is silently wrong on both; an inserted cut or slot refuses on main and carries over here. It holds for one list or two cuts, and for tools that overlap, nest or only abut. README N3 (`names/README.md:427`) says so truthfully.
- It is not the only shape: see the MAJOR. My four runs on this head met the face shape and not the seam.
- How ordinary: two box tools with flush walls (a stepped or widened pocket), an edge along that wall selected, then a hole or slot across it where one side touches both tools.
- **My view: neither shape should block on its fix**, since main has both for a value edit and refusing needs a naming decision. But both are silent, and the PR's headline edit newly reaches them. So the merge should be a knowing choice with both stated, and the two rows next in line.

## MAJORs of the first round
| | state | shown by |
|---|---|---|
| mine M1 = other reviewer's 2: the line answers past a union, intersect or assemble | **fixed** | each gatherer x fillet/chamfer refuses |
| mine M2: the picked piece's mark | **fixed** | other copy, twin and own instance all refuse; inline keeps the selection |
| mine M3 = other reviewer's 1: a content tag used twice | **fixed** | `seg_content_tags_are_injective` green |
| other reviewer's 3: a split's half | **fixed** | its row is green, and mutants 2, 7, 10 turn it red |

## The attacks
1. **The record.** By reading, every edge that a boolean, blend or shell divides, shortens or joins is listed, so `keep_left`'s None = Elsewhere is right (`names/table.rs:964`). A split's None = Unfollowed is right too (:1027). `offer_left` (:1046) always adds an unfollowed stretch and every carrier keeps it, so an offer cannot become an answer. Run: the record against geometry, 60 recipes in 4 runs, below.
2. **The pick's mark.** Parts three deep, twins, a bare member beside, 7 paths x 2 instances, through place, split and gather, then a cut: no unmarked name, no id of a part's document. One cut re-pointed over 14 pieces shares only the tool's faces, the far block's names and the body row. Past a split, the same piece of two copies shares the split's own names, as the README says.
3. **Crossings.** `InterfaceCrossing::Mate` holds face names only (`names/role.rs:427`) and the record holds edges only, so `denotes` equals `lookup` there (`eval/wire.rs:1436`). No row can tell them apart, and no mate can land on another edge this way.

## MINOR
- No row picks a piece two or more deep. Mutants "innermost mark only" and "marks in reversed order" pass the suite; the first fails my probe (56 edge and 28 face names shared), the second passes that one too. Add a row that spells the nested mark.
- `offer_left` without its unfollowed stretch passes the suite. Pin that an offer never answers.
- A shell that forgets its divided seam pieces in the record (`names/emit_shell.rs:220`) passes the suite. Add a row.
- `names/README.md:153`, "a name past it says which piece of which copy": not so past a family of the pick, whose `of` lacks the outer instance's mark. Re-pointing the family's source to the other copy should carry over in silence. That is read from the names; my probe of the edit itself did not apply.
- Main's code, loud: inline of a copy refuses `NoSuchPiece` where a later step of a pick's path has an id that the outer part also minted, because `host_path` maps every step (`refactor.rs:5399`). Worth a tracker row if the filed inline issue does not cover it.

## Oracles on this head
- **Edits** (cuts, lists, splits, picks; with parts; with unions): 170 recipes, 1,036 edits: 182,223 selections held, 46,960 to nothing, 14 tied. 99 flags:
  13 "face divided, one taken" (1 with parts, 12 in one plain run); 60 "face of another maker" and 26 "edge of other faces".
  The log prints at most 4 of a kind per run. All 5 printed divided faces moved, in 2 recipes; all 27 other printed ones are the same place after a swap, i.e. coplanar makers trading order. The other 67 are counted, not looked at. 9 further lower-grade notes (face elsewhere 2, merged into more 7) were not looked at either.
  An earlier run (40 recipes, 72 edits, 12,791 held) gave 121 flags, all my own artefact for a moved plane, filtered since. Evaluating with a prior agreed with a fresh one throughout.
- **Record against geometry**: seeds 1, 11, 21, 61: asked 13,176; 1,164 answered by the record. One flag kind on the record, 12 times, in one recipe: a bar's wall runs through a hole's seam line and the upper stretch loses one of its two faces. By N2 that stretch is a seam, so the answer is right. 24 flags on plain rows in seed 1 were my tolerance.
  Three refusals where the edge stands whole: a round cut whose wall touches the plate's corner edge at (0,4). Loud; cause not traced.

## Mutants
Killed: the `Entry::Unique` filter in `keep_left` (**by the new unit row** `what_is_left_of_a_ties_candidate_is_not_the_tied_edge`; the 30-row suite stays green); half's None as gone; `keep_left`'s None as unfollowed; unfollowed dropped in `put_left` or `keep_left`; a row answering over a record; no mark at a pick; blend remnants unrecorded.
Survive suite and the table/placed unit rows: the four under MINOR, and `is_gone` ignoring unfollowed (looks equivalent).

## Ran / not run
- Ran: `names_pass_through_what_continues.rs` (30 pass), the names unit rows, my probes and oracles. No red met.
- Not run: anything on 03f8eb5b8, clippy, the full suites and slow rows, viewer, pncad, the fillet variant of the edit oracle.
- Worktree reverted, target directory and second worktree removed. Probe sources and logs: `/home/user/lanes/names-r1-logs/probe/{head,mine_d,d3}.rs`, `/home/user/lanes/names-r1-logs/run/`.
