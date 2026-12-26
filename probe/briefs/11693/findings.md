# Review of PR 11693 at ad21f50a88b

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The cure is right wherever it reads: of about 36,000 drawn kernel operations, 2,783 merge a face and part it, and the head has not one wrong face or line among them, where main has 2,666 operations wrong. Every one of the 117 that main had right is kept. No panic was reached. Two statements of the body are too wide, one hole in the subject itself is unfiled, and three mutants survive the new rows.

## Findings

**MINOR 1. A cut by a tool whose solids touch still names a half for a tool face that it does not touch.** DEMONSTRATED, sure. `Through::tool_faces` (`material.rs`) replaces a face of the united tool by ALL the tool's faces that it holds, for every piece, and nothing reads the piece against them. The grooved, stepped bar less an assembly of two boxes that touch at y = 2, under the apex: the half over 0..2 is said to hold the bottom of the box over 2..6, and the other half the bottom of the box over -1..2 (`documents material`; `kernel material`, holdings against sampled area). In a document both halves' names cite both boxes.
- The head cures the step's part of it and not this. Main has it too, and it needs no parting: two towers cut by the same tool show it. So the PR does not cause it, but it is the same symptom as the P0 that the PR closes.
- It is against the title ("named for the operand faces that it holds"), `Holdings`' "exactly the set of member faces whose area it holds", and N2 ("defined by the finished body and the members").
- I found no row for it. SEAL's `a-row-on-a-merged-face-of-a-cuts-material-names-one-tool-face` is about coincidence rows, and says that "the holdings state it whole". Fix: file it, and say it in the body.

**MINOR 2. "Newly refused: 0" does not hold for bodies at a tilt.** DEMONSTRATED in the kernel, sure. Of 1,984 merged and parted operations on turned bodies, 236 (12 %) have a face whose holding is now `HeldRefusal::Overlap { Unread(TouchUndecided) }`. Of 799 on axis-aligned ones, none. The shape: a body whose faces already meet along an apex line (an earlier step) is trimmed flush again. The new piece on one side shares only that line with the other side's face, and `region_meeting` cannot say so once rounding parts the two copies of the line.
- Main built all 236 and named each of them wrongly, so no right name is lost, and the refusal is typed.
- But for `wlong`'s slanted wedges the author's families are axis-aligned, so they could hardly see it.
- In a document I did not reach it. The earlier step leaves a groove's line that runs on under a wall, and both main and the head refuse to name that ("a crossing's edge has no piece the boolean classified at the crossing"). Once that is cured, these documents will meet this one.
- The body's paragraph on ATREST's six `inset` documents names the same open answer of `region_meeting`, "at a corner". Here it is along an edge, and it is this PR's new reader that asks. Fix: say it in the body, and file it with the shape above. I found `TouchUndecided` in no open row but this one's own.

**MINOR 3. Three mutants pass all six rows of `parted_merge_rows`.** DEMONSTRATED for those rows, sure. I did not run the rest of topo's suite against them.
- The groups of a line that leaves its face whole left out (`slit` in `parted_groups`): the line's row is then wrong as on main, in 34 of 254 merged and parted operations of my family. The doc comment there argues for the case, and no row holds it. A groove under a tall bar with a flush step beyond the bar's end is the least shape (`kernel hand`, `beyond`).
- The line read by `Edges` in place of `Points`. It changes the record in 60 of the 254. No row says which is meant (Style 3).
- `all_read` taken as true. No row has a face that refuses beside a substitution row.
- Caught: merges not followed; a piece read by touch in place of area (by the lump of wedges alone).

**NOTE 4. The silent shrink is BORDERS' row and nothing else, but the body describes main wrongly.** DEMONSTRATED, sure. 171 drawn edits, compared on both sides, that deepen the groove under a filleted edge: every changed fillet on the head (34 of 34, with those that main did not finish) ends at the apex, and the piece that keeps the name is the one that still holds the whole merged set.
- Newly silent on the head: 20 (16 refused on main, 4 panicked). Silent on main and refused now: 19. Silent on both: 11. So main did not simply refuse, as "before, both halves had the wrong name and the edit refused, or panicked" says.
- 7 edits on an edge that the groove does not divide were carried by main, and refuse now. Main carried them by a wrong name (the half still claimed the whole merged set), so the refusal is N2's. The user sees it all the same, and "What a user may notice" leaves it out.

**NOTE 5. `FaceDescent::held` answers before anything was read.** BY-INSPECTION, sure. See Style 1.

**NOTE 6. A hole in a face that is then parted refuses `ResultInvalid { RingOutsideOuter }`.** DEMONSTRATED, sure, and the same on main. About 3 % of my operations: the parting leaves the hole on the wrong piece. The least: the bar with a step on both sides and a square hole at x 0.5..1, y 3..3.5, trimmed to z = 1. I found no row, but searched only by its words.

## The claims

1. **For every other face the two agree.** Holds, but for MINOR 1. 33,000 other operations, compared on both sides. Merged and parted faces of a cylinder could not be built: 108 documents (four shapes, nine first corners, three ways to cut) refuse alike on main and head, before the reading.
2. **`parted_groups`; no row reaches the second merge.** Holds as far as I could test. A probe in `merge_after_parting` printed nothing over 23,000 drawn operations and the hand-made ones. By reading, `Remerge::after` folds the earlier group into the later, so a kept face is listed once and the map in `FaceDescent::of` drops nothing.
3. **Area against touch.** Not reachable in a pair at the widths asked for. The foot and the apex are edges of one operand, and at the foot's 0.1 to 11 ε my bar is no valid body; at 15, 20, 50 and 1000 ε all 27 readings (nine corners, three ways to cut) agree and are right, at ε 1e-9 and 1e-6. A foot before the apex puts the apex on the step's own top, which no body allows. The argument that no other operand brings a border so near is mine, by inspection, likely.
4. **The panics.** `descend_face`: not reachable, by inspection, sure. All its callers ask `merged` (two or more held) first, and an empty holding stops before it. A substitution's added face is in the same `held_faces`. `of_records`: not reached. The P0's own panic is gone in every document I had.
5. **Over a box.** No new refusal. Nine documents at ±1e-3 and ±1e-6. Where main certifies in one leaf, so does the head: with the step's end moving, the trim's height moving, the block's thickness moving, and with no groove. The first two put the new read over the box. With the apex or the step's foot moving, the drive splits to its budget on both sides, with the same leaves and reasons (`GermJoinRead::Nearest`), so it never gets to say how the new read does there. With the box over the block alone main panics, and the head drives. One document does not build at its nominal on either side. Every member that I built on the head has the nominal's names.
6. **The lineage's whole group.** No fold found that builds other than it should. A verdict is about two carriers, and the group is on one. By inspection, likely.
7. **`crossing` and `components`.** By inspection only. Where nothing was merged the answers are the same. Where a face was merged, `crossing` now also counts an A face that was absorbed, which main missed, so it can name a component where main said "every one". That is more right.
8. **A name that main has right is kept.** Holds: 117 of 117, and no wrong name on either list on the head. See MINOR 1 for a family where both are wrong.
9. See NOTE 4.
10. **What it costs.** Nothing that I could measure: bars with 2 to 160 merged faces, with a groove and without, are within the noise of main (17.3 s and 18.0 s at 160 with a groove).
11. See MINOR 3.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only for the filed rows. The first two matter most.

1. **Q7, `descent.rs`, `PartedRegions::of_divisions` and `FaceDescent::held`. sure.** The order "divided, then read" is held by a comment in `boolean_op_given`. Between the two, `divided` has rows and `faces` has none, and `held` then falls through to `whole`: the very answer that the PR calls wrong, in silence. The type knows that it is unread and does not say so. Anyone who builds a `FaceDescent` before the door, or from a hand-built naming, gets it.
2. **Q1, `material.rs`, `restate`. sure.** After a cut by a united tool there are two answers to "what does this face hold". `Holdings` expands a material face to all its tool faces, and `parted.rekey_b` maps it to one, by key order. So `FaceDescent::held`, "the only reader", differs from `Holdings::of` on the same result. No caller meets it today.
3. **Q5, `PartedRegions::read`, the line's `RegionMeets::Points`. likely.** `Holdings::lost` promises the faces whose area a lost region held, and a line's row now also lists a face that the line meets at one end only (443 rows in one family). `HeldPart` then gives that face an empty outline. I saw no name go wrong by it. The word "touches" is in the docs of `PartedRegions`, and not in those of `Holdings`.
4. **Q1, the names. likely.** `held`, `among`, `whole`, `source`, `clone_source`, `clone_key` and `lost` are seven words on one type, for two questions (what it holds, what it may hold) and three steps of a key's history. `among` and `whole` differ only for a parted face, and `among` on `RegionRead` is the group while `among()` on the descent is the group or the merge.
5. **Q2, `boolean/mod.rs`. sure.** `pub use descent::{…}` was put between the comment "Crate-internal: tier 3's check 11 …" and `joinable_at_rest`, the item that it is about. The comment now stands over a public export.
6. **Q4, `at_rest.rs`, `components`. sure.** `descent.held(face).ok()?` turns an unread holding into `Unlocalized::Unnamed`, whose doc says that a face "descends from no named face of either copy". The same condition in `crossing` is said in words, and without the refusal's own. So one cause has two reports, and the first is untrue.
7. **Q7, `scripts/gates/holdings-one-reader.sh`. unsure.** It bans a field read of two public fields that nothing outside topo's `src` reads today. The readers that are left are tests, which it does not scan. Private fields with an accessor for the tests would say it by type. It does work, and its self-test can fail.
8. **Q1, `LostRegions::parts` and `NaryStep::parts`. unsure.** One function now fills both, which is an improvement. But a pair's parts live in `LostRegions` and a fold's on the step, so a reader has to know which door it came by.
9. **Q2, `holdings.rs`, the module docs. sure.** The pair door's paragraph was edited without a re-wrap and has a line of over 100 columns.
10. **Q3, `drawn_grooved_bars_hold_what_they_meet`. likely.** It draws one groove, an axis-aligned bar and one cut. Each of the three findings above lies just outside that.
11. **Q4, SEAL's row** still names `descend_face` as "the reader to check". It reads the holdings now, so its last question is answered. sure.

## What I ran, and what I only read

- **Ran**, at the head and at the merge base 4eb4c897894, from two small crates outside the workspace: `kernel` (`mix`, `hand`, `foot`, `material`, `cost`) at ε 1e-9, and `mix` and `foot` at 1e-6 too; `documents` (`boxes`, `hand`, `curved`, `material`, `plain`, `turned`, `chain`, `across`, `meet`). `foot` and `chain` ran at the head only. The comparison with main covers the seeds that both sides finished. `turned` was not compared, as main's process hung after a panic; `plain` was run one seed to a process for that reason.
- **Ran**: the PR's six topo rows as a light test, clean and with six mutants; the new gate and its self-test; `prose-no-debug`, `pin-cites-an-open-row`; `work.py lint`. All green but the mutants that were caught.
- **Not run**: any whole suite, clippy, the author's harness, topo's own test binary, the editor-core rows of the PR. Three more mutants are in the patch and not judged: `read_parts` left out passes the topo rows, which do not look at parts, and `rekey_b` and `rekey_parts` left out I did not run.
- **Read only**: claims 6 and 7, the panics' callers, `Remerge`, `Through`.
- **A limit**: areas are sampled at 400 points, so a face left out that is under about 1 % of the piece is not seen.

## Probes kept

In `/home/user/rv-11693/probe/briefs/11693/`, uncommitted: `kernel/src/main.rs`, `documents/src/main.rs`, their `Cargo.toml` (with paths to that worktree), `cmp.py` (main against head), `mutants.patch` (chosen by `RV_MUT`).
