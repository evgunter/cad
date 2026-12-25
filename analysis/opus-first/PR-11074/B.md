# Review of PR 11074 at 3d82b8d6b5 (merge base 91b1e93a09)

## Verdict: APPROVE-WITH-FIXES

The PR is a strict improvement over the merge base in everything I ran: no case went from right to wrong, 18 wrong meets and 4 wrong cuts became refusals or right answers, and about 160 of 540 drawn cuts that refused now build right. One silent wrong body of exactly the family the PR says it cures is still there (MAJOR-1). It is not a regression, and the check that would catch it already exists for `∩`. The fixes I'd ask for are: refuse (or file and disclose) MAJOR-1, and correct the PR body where it overstates (MINOR-2, MINOR-3).

**Gate:** the PR is a draft, so hosted CI ran only `merge ref`, `change filter` and `gate ok` at 3d82b8d6b5; every test and lint job reads `skipped`. The gate is therefore the author's local run at 855849a1c2 as the body describes it. I could not check that run beyond seeing the suites' rows pass in my own builds of the head (the 7 rows matched by `a_boolean_of_overlapping_solids`, the 6 changed rows I selected, 26 lib rows).

## Findings

### MAJOR

**MAJOR-1. `(p ⊔ q) − t` with `t` inside the overlap of `p` and `q` builds a wrong body where the pieces' outers do not cross.** `crates/topo/src/boolean/shell_witness.rs`, `held_once` (returns `Ok` when `op != Intersect`). DEMONSTRATED. Confidence: sure.
- Pose: `p` = cube [0,10]³ with cavity [2,8]³, `q` = [7,9]×[4,6]×[4,6] (pokes through the cavity wall), `t` = [8.2,8.8]×[4.5,5.5]² (inside both).
- The rule gives 2 solids, 5 shells, volume 790.8 (the cavity once in each piece). The head returns 2 solids, 4 shells, 791.4, with no refusal, in either member order.
- The merge base returns the same wrong body, so this is not a regression.
- The same pose under `∩` refuses `SolidsOverlap` correctly. Where the outers cross, or one piece is nested in the other, `−` is saved by `Pieces`; here the piece sort accepts, because `q`'s skin crosses only `p`'s void shell.
- It falsifies the body's "This PR cures the wrong answers" and claims 1 and 6.
- Row: `a_cut_of_overlapping_pieces_by_a_target_in_their_overlap_is_by_the_rule_or_refuses` in `crates/topo/tests/review_11074_probes.rs`, red at the head, `#[ignore]`d with that reason.
- Reach: a kernel caller, or a document body of two overlapping solids with no `⊔` to distribute over (a split side). I did not drive it through a document.

### MINOR

**MINOR-1. A cut that the merge base builds right now refuses `ToolSeatUnread`.** `crates/topo/src/boolean/nary.rs`, `tool_parts` (records pushed to `riding`), then `material.rs`, `Through::onto_material`. DEMONSTRATED. Confidence: sure for the pose, likely for the class.
- Pose: target [2,4]×[1,4]×[1,3]; tool `⊔` of [2,4]×[3,4]×[3,4], [1,2]×[2,3]×[2,4], [1,2]×[1,3]×[3,4]. The last two overlap; the first touches both at a shared corner; the target only touches the tool.
- Base: right (1 solid, 12.0). Head: `ToolSeatUnread { record: 0, cells: [Vertex, Vertex] }`.
- The same tool built without the assembly door (no recorded touch) builds right at the head, so the recorded touch is what refuses: its vertex was fused by the union of the overlapping pair.
- This is 1 of 540 drawn cuts, and the only right-to-refused transition in the sweep. It falsifies claim 3 narrowly. Probe: `review_a_cut_touching_a_tool_of_two_overlapping_and_one_beside`.

**MINOR-2. A document's cut by the overlapping `⊔` refuses on a second naming refusal that the PR body and the filed row do not mention.** `crates/editor-core`, naming of `t − ⊔`. DEMONSTRATED. Confidence: sure it happens; unsure whether base differs (no editor build at base).
- With the crossed bars, 5 of 9 targets refuse `Naming(SharedRim { found: NotAdjacent })` at f64 and Interval: a plate between the bars' tops and bottoms, a corner block beside both, a plate under y's bottom, a block across one arm of each, and one member order of a corner block over y's top.
- Which refusal that last pose gets (`SharedRim` or `OneOperandSeam`) depends on the order the bars are listed in.
- Only targets that see one bar's skin, or the post in the overlap, build; there every face, edge and vertex is named, 12 of 12 fillets build, and a further cut and union build.
- So the document surface is narrower than "still refused: a cut whose result keeps a vertex where the skins cross". `a-vertex-where-a-cuts-tool-pieces-cross-has-no-name.md` covers only `OneOperandSeam`.

**MINOR-3. `SolidsOverlap` covers only whole uncut shells; most meets and cuts that one run cannot hold refuse as `Join`, `JoinDesync` or `Pieces`.** `shell_witness.rs`, `held_once`; the `BooleanError::SolidsOverlap` doc in `boolean/mod.rs`. DEMONSTRATED. Confidence: sure.
- Over 540 drawn meets, 12 refused `SolidsOverlap` and 182 refused `Join`/`JoinDesync`.
- The variant's doc ("a meet whose operand's pieces overlap inside the other operand's material") reads wider than the check. `JoinDesync` is documented as a kernel fault, so the user is told "kernel bug" where the cause is the overlap.
- The work row discloses this; the PR body does not.

### NOTE

- **A union panics, at base and head alike.** `(⊔ of two bricks apart) ∪ (⊔ of two resting bricks)` hits `unreachable!` at `crates/topo/src/boolean/holdings.rs:336` ("a dropped B face … is held by kept face …"). Operands are a=[(2,4),(0,1),(1,4)], [(1,4),(2,3),(0,3)] and b=[(2,4),(2,3),(1,2)], [(0,4),(1,2),(0,4)]; neither has overlapping solids. Not this PR's, and not filed by me. DEMONSTRATED, sure.
- **`t ∪ (p ⊔ q)` with `t` inside both returns the assembly as it stands** (2 crossing solids, overlap counted twice), at base and head. The row text says a union leaving crossing outers refuses `Pieces`. The rule for `∪` here is unstated, so I did not count it wrong. DEMONSTRATED, likely worth a ruling.
- **Some refusals are `ClassificationInvariant`** (4 meets, 2 unions on lattice poses), identical at base.
- **The slow set holds every new integration row**, down to 0.3 s. On a PR the fast set runs only the new unit rows in `solid_contain`.

## Claims

1. **Falsified** by MAJOR-1 for `−` with an overlapping target. Otherwise held:
   - 1,620 f64 cases (540 each of `−`, `∩`, `∪`; one to four bricks a side; two build doors) at the default ε, with no wrong `−` or `∩`.
   - 540 of the same at ε 1e-6 and at 1.37e-12, with identical outcomes.
   - 360 `−`/`∩` cases at Interval, each agreeing with f64.
   - 19 named poses (nesting, cavities, a solid in another's cavity, touches, three and four solids) in both operand orders.
   - Checked on solid count, shell count and volume against a grid oracle.
   - Curved: not tested.
2. **Held as far as tested.** Cavity and in-cavity poses are right in both orders. By inspection, no production caller hands two solids' faces to one ray (`SolidFaces::of_body` is test-only; the rest select a solid or a shell). That an undecided solid "still stands in the record" is unpinned (mutant F3 below).
3. **Falsified narrowly** (MINOR-1). Everything else moved from refused to right, or stayed.
4. **Held by inspection** (three axis boxes that meet pairwise share a point) and by no wrong cut in the sweep. No row pins it (mutant F2).
5. **Partly tested.** Where a document's cut builds, every cell is named and downstream fillets and Booleans build. Most poses that keep a meeting of the two skins refuse (MINOR-2). Names against the merge base were not compared. The lost-region and crossing logic in `material.rs` was read, not exercised beyond that.
6. **Falsified**: it lets MAJOR-1 through and under-covers (MINOR-3). No over-refusal found: targets in one piece touching the other's face, edge or corner from outside all build.
7. **Not tested row by row.** The changed rows pass at the head. The sweep agrees that cuts by touching unrecorded solids now build right.
8. **Held for answers and time; the decision log was not compared.** Tools of 1 to 16 solids apart take the same time as base within noise (debug, 3 runs; 16 solids about 1.9 s both). A chain of 16 overlapping solids cuts right in 6.4 s (debug). The comparison of logs with base was dropped when the disk filled.
9. **Held with one near-parallel**: see Style 1.

## Scope and ergonomics

- For a kernel caller, a cut by overlapping pieces now just works, including three at one cell and a chain of 16.
- `∩` and `−` of an overlapping target mostly refuse, and the refusal is typically `Join`, which gives no hint that the overlap is the cause.
- Through a document, the new capability is reachable only where the target sees one piece's skin, or lies inside the pieces.
- A recorded touch can make a tool refuse where the same geometry without the record builds (MINOR-1).

## Planted faults

Eleven env-switched mutants, run against the new topo suite, six changed rows, and 26 lib rows (`body_material_rows`, `near_rows`, `nary`, `material`, `shell_witness`, `separation`). The patch is in `notes/mutants.patch`.

**Killed (4):**
- F1: no pair is ever judged for overlap.
- F5: a near selection reads every solid's faces.
- F7: `held_once` off.
- F8: one reached solid dropped.

**Survived (7):**
- F2: the target's box ignored in `reaches`.
- F3: `left.clear()` removed.
- F4: no pruning of solids in `place_reached`.
- F6: only a decided `In` counts as holding in `held_once`.
- F9: pairs that only touch are joined too.
- F10: a lower record in a seat-only group never refuses.
- F11: the separation certificate ignored.

## Style

Questions exercised: Q1, Q2 (lightly), Q3, Q4, Q5, Q6, Q7. Q8 only for `solid_contain.rs` and `nary.rs`. **The three that matter most are 2, 3 and 4.**

1. `crates/topo/src/boolean/nary.rs:1571-1587` (`tool_parts`) against `:1267` (`judged_pairs`). A second pair-judging loop with its own hull predicate reuses the `HULLS_MEET` site, whose name says "two members' hulls meet" while the predicate here is a three-box test with the target. Two near-parallel prunings under one name. Likely.
2. **`crates/topo/tests/a_boolean_of_overlapping_solids.rs`, `a_section_of_overlapping_pieces_is_right_or_refuses`.** Both verbs refuse `Join` at the head, so the `if let Ok` body never runs and the row asserts nothing. Shown by `review_what_the_section_row_reaches`. Sure.
3. **Same file, `a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`.** It draws `fuzz::scaled(1)` round and accepts any refusal for `∩` and for cuts with more than one target piece, so a change that made all of those refuse would stay green. Its oracle checks solid count and summed volume, not shells; MAJOR-1's body differs in shells too. Sure.
4. **`crates/topo/src/solid_contain/near_rows.rs`, `a_body_of_several_solids_asks_those_a_ray_reaches`.** It measures faces resolved, which does not change when every solid is asked (F4 survives), so the pruning that its name states is unpinned. The class: a row named for a mechanism that asserts a quantity the mechanism does not move. Sure.
5. `shell_witness.rs:382`. "A solid the shell's witnesses do not decide it outside of counts as one that holds it" is stated in the doc and pinned by nothing (F6 survives). Sure.
6. `nary.rs:1592`, "two that only touch stay two", and `:1636`, the `ToolSeatUnread` for a lower record in a seat-only group: neither went red in the rows I ran (F9, F10). Other suites may pin them; I did not run the whole binary. Unsure.
7. `nary.rs:1599-1602`. `JudgedRow { judgement: place }` indexes the local list of judged pairs, skipped ones included, and no `NaryRun::judgements` holds that list for a tool's fold. An index with no table behind it, if anything ever reads it. Unsure.
8. `nary.rs:1558-1565`. `member(k)` carves and finishes a solid afresh for each pair it is judged in, and again for its group. Not how I'd do it; quadratic finishes for a crowded tool. Likely.
9. `nary.rs:1630-1641`. In a group joined by both a seat and an overlap, a lower record between the seat-joined pair is now spent silently, where a seat-only group refuses it. The comment's reason ("that union decides its solids' meetings") is true of the overlapping pair, not of the seated one. Unsure.
10. `crates/topo/src/boolean/material.rs`. About 500 lines of lineage and lost-region logic (`lost_after`, `LostAt::meets`, `lost_in`, `crossings`) arrive with no unit row in the file's own `mod tests`; only a call signature changed there. Their coverage is `names_the_tools_cells`, which checks that keys resolve and that two counts agree. Sure.
11. `solid_contain.rs:1838-1846` (`place`) and `held_by`. `Answering::Any` is documented as "any answering rung gives the one answer", but this ladder answers `In` from a solid and `OnBoundary` from the last rung. It may be sound; it reads as a stretch of the declared contract. Unsure.
12. `crates/topo/src/boolean/site.rs:15` still says a subtract "whose tool's solids rest on each other"; the door is now also for overlap. Stale text, code right. Sure.
13. `boolean/mod.rs`, the `SolidsOverlap` message. Its recourse "unite the pieces first" changes the answer (one solid where the rule gives two). Likely.
14. `.config/nextest.toml`. The timing comment block for the new rows is a measurement that nothing re-takes; the file has many such, so this is the class, not this instance. Unsure.
15. Q6. The disclosed gap in the PR body (the unnamed crossing vertex) is scheduled. The `SharedRim` refusal (MINOR-2) and the `−` hole (MAJOR-1) are neither disclosed nor scheduled.

## Ratings

- **Idiom and structure: 4.** `BodyMaterial` is a clean single home for the per-solid question and the old whole-body selection is gone from production; `tool_parts` is growing a second judging loop.
- **Test quality: 3.** The new rows are red on base and kill the central mutants, but one row is vacuous at the head, the drawn row accepts most refusals, and 7 of 11 planted faults survive.
- **Honesty of docs and comments: 3.** README and module text match the code; the PR body's "cures the wrong answers" and its list of what a document still refuses are both wider than what runs show.

## Branch, and what I did not get to

Branch `bypiece/review-11074-k7vq2`, commit `1b2d33300ec` (probes only; sources are the PR's). Probes are in `crates/topo/tests/review_11074_probes.rs` and the `review_11074` module at the end of `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`. Logs are in `/root/.local/share/cad-work/rev-11074-q/notes`. The target directory and the base worktree are deleted.

Not done:
- Curved operands (the `sweep` rows were read, not extended).
- The decision-log comparison with base.
- Document names against base.
- The viewer and Python suites.
- The whole `topo` binary under each mutant.
- Row-by-row reading of the nine changed expectations.

Isolation:
- I read no other reviewer's branch, notes or logs.
- The build-slot status and `ps` showed me that another lane (`rev-11074-m`) was building an editor-core test named `rev_doc`; I saw nothing of its content.
- I once stopped my own queued build with a pattern `pkill`. The process list afterwards showed the other lane's waiter still alive.
- A disk-full notice arrived mid-run. One editor build failed on it and was rerun after I cleared my incremental cache and binary copies; no finding rests on the failed run.
- I posted nothing on GitHub.

