# Confirming read of PR 11130 at b30079bd33

## Verdict: APPROVE-WITH-FIXES

I hold no MAJOR. The earlier MAJOR is cured at its cause, for `∪` and `∩`, flat and curved, at f64 and Interval. No wrong body turned up, and nothing that built at 5a97b30c60 refuses now. What is left is two record faults, a gap in the rows, and some overstated text.

I closed early, as you asked. "Not reached" is at the end.

## Findings

### MINOR 1. The stated lineage calls an edge removed that the result holds, so the door decides an operand's record again
**Where:** `BooleanBody::lineage` and `own` in `boolean/lineage.rs`, over `material.rs` `Own`, which gives each result edge one operand edge. It is used by `carry_between` in `by_solid.rs`. **DEMONSTRATED**, sure.

- **Scene:** A is `[0,2]×[0,2]×[0,1]`, `[0,1]×[0,1]×[0,2]` (overlaps the first) and `[0,1]×[2,3]×[1,2]` (touches the first along an edge). B is `[2,4]×[0,2]×[0,1]`, flush with the first, so the union extends that edge.

| Call | Runs | What the three records cite |
|---|---|---|
| A ∪ B | 3 | one `Carried`, two `Decided(9)`, `Decided(10)` (2 new rows) |
| B ∪ A | 3 | all `Carried` |
| A without the overlapping piece, either order | 1 | all `Carried` |

- **Why:** I held the stated lineage to the run's own ledger, record by record. In a drawn union the lineage said `Removed` for an edge that the ledger had carried onto a joined edge. In the door, `carry_between` takes such a record as `Stale` and passes on in silence. The gate then finds the touch afresh.
- **Effect:** the touch is not lost here. But the citation is wrong and depends on operand order, against `[topo.by-solid]` ("cites the operand's record") and THE RULE. A touch that the at-rest census cannot decide would become unread. I did not build such a scene.
- **Not new:** 5a97b30c60 gives the same citations. No row covers it.

### MINOR 2. A touch can be on record and also be said unread
**Where:** `SolidRuns::unread`, from the gate's `finish_made` and `record_at_rest`. **DEMONSTRATED**, sure of the output, unsure of the cause.

- **Scene:** `[1,2]×[2,3]×[1,3]`, `[1,4]×[1,4]×[0,2]`, `[3,4]×[3,4]×[2,3]` united with `[2,4]×[3,4]×[3,4]`, `[0,1]×[0,3]×[2,3]`, in either order.
- **What happens:** the overlap of two edges at (1, 1.5, 2) is recorded as `Decided(17)`. `unread` also holds `UnrecordedContact { EdgeEdgeOverlap }` with that witness, whose advice is to move the geometry.
- The two solids overlap elsewhere, which is the operand's own. At 5a97b30c60 this scene had `unread` 0, so the new reading of pairs across operands brings it out.
- It was 1 of the 377 flat drawn operations that built. It also weakens the rows: `records_what_the_runs_do` excuses any missing touch once `unread` is not empty.

### MINOR 3. Nothing tests `SolidFrom::undecided`
**Where:** `Runs::from` and `holder` in `by_solid.rs`; the rows. **DEMONSTRATED**, sure.

- With `None => from.undecided.extend(read)` made to say nothing, the module's 36 undrawn rows all pass. Every row that mentions `undecided` asserts that it is empty. So a silently empty `from`, the finding that this cures, could come back unseen.
- The case is easy to reach: a square prism turned 45° whose four upright edges lie on a box's walls, met or united with that box in a run that also reads a second box 100 away.
- What it says there is loose. The meet "may be" of the box 100 away, and in the union the far box "may" come from the prism. The solids' boxes already rule both out.

### NOTES
- **4. "Carved once" holds for a cut's target only.** `Runs::run` carves through `Side::part` on every call. So a meet carves each unit again for each unit of the other side, and a union carves two solids for each trial pair, then again for a group of several. The body's "Each piece is carved and finished once" stands under a table of cuts but reads as general. BY-INSPECTION, sure.
- **5. `[operations]` order of evidence in the body.** Its count of 22 faults, 19 red, is of the author's own set. My set below has a new survivor, MINOR 3. DEMONSTRATED, sure.
- **6. Two runs can record edges in a seat that one run does not.** In a few lattice meets the stated lineage lands a rest on 2 to 8 more edge or vertex pairs than the ledger does. Some of those are on record nowhere in the one run. The rest's record holds them, so nothing is lost. DEMONSTRATED for the lineage against the ledger, likely.

## Claim 1: the rows of `fixes.md`

| Row | Result |
|---|---|
| MAJOR, a touch between operands | **Cured** |
| A MINOR 2, the rows test records | **Cured** for records; half-fixed for `from` (MINOR 3) |
| Refusals on flush draws | **Cured.** `JoinDesync` and `ResultInvalid` are gone from the list; `ClassificationInvariant` has its row |
| A MINOR 4, `from` empty | **Cured**, but see MINOR 3 |
| A MINOR 5, cost | **Cured**: table and P2 row are there |
| B MINOR 2, a divided seat | **Left as decided**: a row and a README sentence |
| A NOTE 6, both walls | **Cured** in code; no row is red without it, as the body says |
| A NOTE 9, "comes back as it was" | **Cured**: README and a P3 row |
| A NOTE 7, B NOTE 6 | **Left as decided**, in piece C's row |
| B NOTE 5, one row each | **Cured** |
| Style: the Boolean's own `lineage()` | **Half-fixed**: it has its own file, but disagrees with the ledger (MINOR 1) |
| Style: `of_runs` and `descent` | **Cured** (`Pieces`) |
| Rest of Style | **Cured**, but the dated `bounds:` comment still stands five times in `by_solid.rs` |

**Reviewers' red rows:**
- k7wq: the 10 rows I ran pass, both drawn ones and the Interval one among them. I left out its cost row and its prism row.
- k7q3: `red_a_unions_touch_is_lost_beside_an_overlap` passes. `red_two_runs_say_less_of_a_divided_seat_than_one` is still red, as `fixes.md` decided.

## The other claims

2. **Held** for loss in silence; **falsified** for "exactly once" and for citation (MINORs 1, 2). My oracle was the `⊔` of the runs' own bodies. At the new head it found no silent loss in any curated scene I ran: posts, stacks, trays, pins, rings, balls, drums, and nine kinds of touch across two overlapping pairs or across a union. By argument, an overlap that the gate finds is always an operand's own: in a meet both operands must overlap there, and a union joins whatever the other operand overlaps. I found no counterexample.
3. **Held.** 1,420 operations compared between the two heads:

| Set | Operations | Differ |
|---|---|---|
| Curated scenes, f64 and Interval | 789 | 8 |
| Touches across operands, f64 and Interval | 182 | 36 |
| Drawn bricks, f64 | 449 | 9 |

   - None that built now refuses. One that refused `SolidsOverlap` now builds.
   - All the others gain records or things said unread, the one in MINOR 2 among them.
   - The gate cannot refuse for what it reads: `validate_made` fails only through `validate`, which runs before it.
4. **Mostly held.** `from` was true wherever I checked it, and never silently empty. Weak points are MINORs 2 and 3.
5. **Falsified** by MINOR 1. The ledger and the lineage are still two derivations of one fact. On the flush-within draw, 128 records landed alike.
6. **Partly.** Eleven faults, planted one at a time, against the module's 36 rows that are neither drawn nor tried in every order:

| Fault | Result |
|---|---|
| `holder` answers the first solid | red |
| no face is said grown | red |
| a solid inside several joins them | red |
| a filled hollow counts as "as it was" | red |
| minted cells dropped between runs | red |
| `undecided` never said | **survives** (MINOR 3) |
| `unread` emptied | survives in `topo`; the `sweep` row for a shaft in its bore asserts it, by inspection |
| pairs carried from B read again | survives here; the unit row in `made.rs` asserts it, by inspection |
| `of_one_material` needs both walls | survives, as the body says of its like |
| vertices minted in a face not stated | survives, drawn rows too; probably equivalent |
| a cut's tool cells taken as carried | survives, drawn rows too; probably equivalent |

7. **Half.** "Carved once" is true of a cut's target only (NOTE 4). The cost table has the right shape, but I could not check its seconds: the machine was at load 9 to 18. I got 2.8, 8.9, 46 and 230 s for the cut, and 0.5, 3.1, 15 and 128 s for the `⊔`.
8. **Mostly held.** The scenes of the five new flush rows, and the panic's three bricks, each end as their row says; I ran them all but the two disc-and-pin scenes of the germ row. The README is false only where MINOR 1 is. I saw nothing new decided. `work.py lint` passes.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q7. The first two matter most.

- **`boolean/lineage.rs`, module doc (Q1, Q2), sure.** It says that the ledger "reads the same facts" at another time. That sentence reconciles two derivations by prose, and they differ where edges are joined. Nothing holds the two together. The class is a single-valued map (`Own`) read as if it were a full lineage; I would look at other readers of `Own::edges`.
- **`by_solid.rs`, `carry_between`, `Err(CarryRefusal::Stale { .. }) => continue` (Q2), likely.** The doc argues that a record that lands nowhere went with removed material. That rests on the lineage being complete, which nothing checks.
- **`a_boolean_of_overlapping_solids.rs`, `union_by_the_rule` (Q3), sure.** It repeats `Groups::of`'s `within` logic step by step, the order-dependent filter included. A fault in the rule itself would agree with its oracle. I looked for a nest where the order of operands matters and found none: each one refused in both orders.
- **`records_what_the_runs_do` (Q3), sure.** One unread finding anywhere excuses every lost touch in the scene. It should at least be about the same two solids.
- **`by_solid.rs`, `Groups::of` (Q7), likely.** `joined`, `within` and `link` are three structures for one relation, and the filter depends on the order of the keys. The comment that explains it took me several readings.
- **`by_solid.rs`, `Runs::from` (Q7), likely.** About 70 lines with three policies in one match, and `from` is the name of the method, a local and a field.
- **`SolidFrom::undecided` (Q5), likely.** "Those it may come from" promises more care than is taken, as in MINOR 3.
- **`by_solid.rs`, the dated `bounds:` comment (Q2), sure.** Five near-copies in one file.

## Not reached

- The second half of the curated scenes ("plate on posts" with a pair beside it is among them), and the end of the first half: I stopped both comparisons at 789 common operations.
- The `sweep`, `editor-core` and `topo` library rows; every source gate and clippy.
- Tolerances other than the default.
- A quiet-machine check of the cost table.
- The cause of MINOR 2 inside the census, and a scene where MINOR 1 turns a record into an unread pair.
- Merging main. Hosted CI at this head: I did not look.

## Branch

`bypiece/review-11130-c4zt` at `91ebc17935`, pushed; nothing posted on GitHub. It holds probes and must not merge: it has fault switches (`C_FAULT`) and a lineage-against-ledger probe (`C_DIFF`) in `crates/topo/src`, and both earlier reviewers' rows. Run these from it:
- MINOR 1: `a_record_on_an_edge_that_the_union_extends` in `crates/topo/tests-review/drawn_11130.rs`. I ran that row at the old head only; at the new head I ran the same scene through `a_scene_told`.
- MINOR 2: `what_flat_bricks_leave_unread` in `confirm_11130.rs`, with `SCENE="122313,141402,343423;243434,010323"`.
- MINOR 3: `a_solid_whose_corners_all_lie_on_the_walls` in the same file.

Logs are in `/root/.local/share/cad-work/review-11130-c/notes`. The target directory, the older worktree and the binaries are deleted, and no run of mine is out.

