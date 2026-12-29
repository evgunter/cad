# Review of PR 12068, frozen head 224c97e564

**Verdict: APPROVE-WITH-FIXES.** The kernel's behaviour is unchanged wherever it opened, the type holds, and the mode survives the wire, the content key and undo. What needs fixing is what some refusals tell the author, one place where the GUI picks a mode unseen, and rows that would not go red.

## MAJOR

None.

## MINOR

**1. `NoFlatEnd::Smooth` hides a refusal that said more, and its advice then fails, wherever the wall is at least as thick as the round.** `no_flat_end` (`crates/topo/src/shell.rs:4866`) sets aside only a capped `error`. The text is at `shell.rs:922`.
- Input: a 0.06 × 0.04 × 0.03 block with every edge rounded at r = 0.001, any face opened, t = 0.002. The same at r = 0.002 with t = 0.002, 0.004, 0.006, and at r = 0.004 with t = 0.004, 0.006.
- It says: "an open face runs smoothly into the face beside it … A square end would have one … open another face, or leave a sharp edge round this one".
- The refusal it hides, and the one the base gave: "a wall this thick leaves the spherical face a radius of -0.001 m, at or below zero. Recourse: use a wall thinner than the face's radius". The closed shell refuses at the same t.
- Following the advice (sharp edges round the top, same r and t) refuses again, on the radius. No other face opens either.
- "A square end would have one" is false there by the project's own row: `work/shell/a-wall-does-not-end-square-at-an-opening.md:60` lists "one beside a round whose radius is no more than `t`" as refused. O4 says a mode that has no place "names one that has".
- DEMONSTRATED (`survey`, `the_smooth_advice` in `crates/sweep/tests/review_12068.rs`). Sure.
- Where t < r the advice works: four of four poses opened.

**2. A saved closed shell, written as the refusal says, still does not load.** `no_mode` (`crates/editor-core/src/opening.rs:131`) says to write `"open": {"Closed": {"target": …}}`.
- The base stored a closed shell as a read of a selection with no names. That selection is still in the file after the edit, and the load refuses: "#22:07931408f6fdbc34 is not a selection a door writes: a set of faces holds at least one name, not 0", with no recourse. It loads once the author also deletes that variable, which nothing says.
- The PR's row (`a_file_with_no_mode_refuses_with_what_to_write`) follows the words to a load for the opened shell only. For the closed one it asserts that the text contains `"Closed"`.
- DEMONSTRATED (`hand_made_json` in `crates/editor-core/tests/review_12068.rs`, cases LEGACY CLOSED). The legacy file is one I made from a file of this head by the base's documented shape, not one that the base saved. Sure of the refusal, likely of the shape.

**3. The GUI writes a mode that the person is not shown when a closed shell is re-picked open.** `DocSession::repick` (`crates/viewer/src/session.rs:6856`) fills `STARTS_AT`.
- I ran the app by script: a sealed shell, *Re-pick tool…*, one face picked. The panel reads "target: 1 picked face to open on the copy of Union", then *Commit re-pick*, *Clear picks* and *Cancel*, with no "walls end" row. The commit writes flat.
- Only the shell tool's panel and the node's own rows call `opening_mode_row`. The mode does show on the node afterwards.
- Harmless while flat is the only one built. When the start moves to square, as the tracker row says it will, a re-pick writes square unsaid.
- Closing a shell by re-pick and opening it again also loses the mode it had (by inspection, same line).
- DEMONSTRATED for the missing row. Sure.

**4. The kernel's own refusal of a mode that is not built has no row.** With `shell_open_at`'s guard (`shell.rs:1932`) made to accept every mode, the 35 sweep rows and 47 editor-core rows I ran pass. A kernel caller asking for square then silently gets a flat shell. By grep, every `ModeNotBuilt` in the tree's tests is either reached through the document, which has its own copy of the check (`eval/wire.rs:777`), or a sample in the refusal-text table. My probe `unbuilt_modes_read_nothing` goes red.
- DEMONSTRATED for the rows I ran; by grep for the rest. Sure.

**5. No row carries a mode other than flat through split or inline.** `remap_node` (`crates/editor-core/src/refactor.rs:3053`) copies the mode correctly. If it wrote flat instead, nothing in the tree would see it: Square and Mitred appear only in the PR's own editor file, the refusal-text table and one GUI row, and none of those splits or inlines. The mutant survived the rows I ran, which do not include `asm4_split_inline`.
- BY INSPECTION. Sure.

**6. Four doc comments still say that an empty wall selection refuses at evaluation.** It now refuses at the insert. `Node::Draft` (`crates/editor-core/src/node.rs:2500`), `wire_draft` (`crates/editor-core/src/eval/wire.rs:3425`), Python's `Node.draft` (`crates/pncad-py/src/py/doc.rs:3839`) and its stub (`crates/pncad-py/pncad.pyi:2850`). The last two are the published Python docs.
- BY INSPECTION. Sure.

## NOTE

**7. "Has no place to end there" is not what the geometry says at two smooth neighbours.** On an L-step with a hollow round of R = 0.5, opened at the tread with t = 0.05, and on a tangent dome, the door refuses because *two* places tie, not because there is none. The hidden words are "the two azimuths stand the same distance from the corner being moved". Leaning the round 0.1°, 1° or 5° off tangent opens (volumes 1.4818, 1.4811, 1.4791), and so does leaning it the other way. At 0.0001° it refuses as `Face`, with the tie's words. O4 as ratified says flat has none at a smooth edge, so the PR follows its text. The question is the clause's, for Ev. DEMONSTRATED. Sure of the numbers, unsure that anyone wants the text changed.

**8. `NoFlatEnd` names no place.** It carries `face` and `wall`, and its text uses neither. With two faces open and one of them smooth, the author is not told which. The old text did not say either. DEMONSTRATED (`two_faults_at_once`). Sure.

**9. A tracker row was left behind.** `opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth.md` quotes `ShellError::Face { … TogetherAxialCorner }`. Its fixture now gives `NoFlatEnd::Smooth` at t = 0.01 and 0.2. The sibling dome row was updated. DEMONSTRATED. Sure.

**10. Python cannot change the mode alone.** `set_shell_open` takes the target and every face again and makes a new selection, and a loaded shell's faces and mode cannot be read back. A script that wants only the mode has to know the faces already. The GUI has an operation for it. BY INSPECTION. Likely.

**11. An edit in the old shape gets serde's words.** `{"Select": …}` or `{"Var": …}` as the `open` of an edit gives "unknown variant `Select`, expected `Closed` or `Faces`", not the repair text. I found no place that stores edits. DEMONSTRATED. Unsure that it matters.

**12. A cap that is read as `NoFlatEnd` would not be caught.** With the `capped()` guard in `no_flat_end` removed, all 35 sweep rows pass, and my survey prints the same lines. No fixture of mine reaches a cap at an opened face. DEMONSTRATED. Sure.

## The twelve claims

| # | Result | By what |
|---|---|---|
| 1 | Held at the kernel, document, wire and GUI. Python by inspection | An opening with no mode, `mode: null`, a closed shell with a mode and `faces: []` all refuse. `Opening::of_list` of nothing is `None`. In the recipe an empty `Operand::Select` can still be written inside `ShellOpen::Faces`, and refuses at the door. Python's constructor raises (read, not run) |
| 2 | Held in kernel, document and Python. **Fell** in the GUI's re-pick, which starts at one unseen | Finding 3 |
| 3 | Held in Rust: `topo::OpeningMode` with `ALL`. Python's enum and the content-key tags list it again, checked by the compiler | Reading. `Opening` is the right home, see Style |
| 4 | Held for opened. **Fell** for closed | Finding 2 |
| 5 | Held. "Merged" not settled: I found no merge in the repository, so I read it as replay order | Mode and thickness edits commute. A rim name fails by name while the shell is closed ("the shell rim of the end cap … no longer resolves … Recourse: rebind it") and resolves again on reopening. Closing or changing the mode reports the dropped selection as maintenance. A mode edit that carries an id a re-pick replaced refuses by name. The PR's own six rows pass |
| 6 | Held, with one exception that is reasonable | Kernel: square and mitred refuse `ModeNotBuilt` for t of 0.1, −1, 0, NaN and ∞, over a live, a repeated and a stale face. Document: the same at t = −1. A thickness that does not evaluate (1/0) and a blank that fails speak first |
| 7 | "Refuses nothing that opened" held. "Two causes not confused" held. "Hides nothing that said more" and "the advice works" **fell** where t ≥ r | See below, and finding 1 |
| 8 | **Held, to the bit** | See below |
| 9 | Held for what could be built. A saved document whose draft has no walls presumably loaded before, with that node failing, and does not load now. The PR body does not say so | Emptied selection refuses at load (run on a shell's selection). The draft case and the GUI's draft tool, which needs a picked wall first, by inspection |
| 10 | Held, but for finding 3 | See below |
| 11 | Held | `hollow_bodies_round_trip` and `shell_openings_read_back`: 13 of 13 pass |
| 12 | Six of nine document mutants and two of four kernel ones go red | See Mutants |

**Claims 7 and 8, base against head.** One probe, `crates/sweep/tests/review_12068_cmp.rs`, built at f46964102dd and at the head. It covers boxes, rounded boxes, bars with a bowed side, a stadium, wedges, frustums, a tangent dome, a half ball and a cap. Each is tried with every face, with pairs of faces where there are fewer than eight, and at four thicknesses: 1,132 cases.
- 259 open at both, with the same volume and the same hash of the whole answer's `Debug` (body, naming, need, rows).
- 283 of the refusals are now `NoFlatEnd`. The error inside each, put back in the old words, is the base's text exactly.
- The remaining 590 refusals have the same text. No line differs.
- Against a reference: the unit box opened flat at t = 0.1 has volume 0.424, which is 1 − 0.8 · 0.8 · 0.9.

**Claim 7, the advice.** Of my longer survey's 43 `Short` refusals every one opened at some thinner wall. Of its 249 `Smooth` ones, finding 1 is the failing part. `Face` refusals that remain are other faults: corners that pass each other, a radius used up, a spindle sheet, a frustum's edge that disagrees.

**Claim 10, run and looked at.** I built the viewer's `drive` example in debug, with a software Vulkan driver, and took my own pictures.
- No face held: no row. One face: "walls end", with flat chosen and square and mitred greyed. *Clear picks*: the row goes. The body alone: "a sealed hollow", and no row.
- After the commit the shell's own rows show the mode, and a sealed shell's do not. The picture is a box with upright walls and two pipes standing round the holes, right for flat.
- I did not switch between two shells in the running app.

## Mutants

`review_12068_mutants.patch` on this branch, switched by an environment variable. The rows run are `a_shell_says_how_its_walls_end`, `lib_g17_shell_node`, `a_draft_is_a_document_node` (47), and `a_flat_wall_has_no_end_there`, `shell_curved_mouth`, `shell_rounded_box` with one probe of mine (35).

| Mutant | Result |
|---|---|
| Content key without the mode | red |
| Mode saved as flat always | red |
| Mode not saved | red |
| Load puts in flat where none is said | red |
| Document's check for an unbuilt mode removed | red |
| Edit writes flat always | red |
| The two causes swapped | red |
| `face` and `wall` swapped | red |
| Kernel's check for an unbuilt mode removed | **survives** the PR's rows (finding 4) |
| `capped()` guard removed | **survives** (finding 12) |
| Split and inline carry flat | **survives** the rows run (finding 5) |
| Names in `SetShellOpen` not checked by `apply_with_names` | survives the rows run. Other suites may catch it |
| `edited_node` leaves out `SetShellOpen` | survives the rows run. Other suites may catch it |

## Deviations

- **Reported:** GUI starts at flat until square is built. A spline wall that stops short is not named, with a row. Minted ids of shells change on replay. A draft with no walls refuses at insert.
- **Reported as behaviour, but not as a departure:** the text approved on PR 10989 says "Parts already saved become *flat*", and this PR refuses to load them. The tracker row and DESIGN's Band 4 do ask for the refusal, so the two approved texts disagree and Ev should hear it.
- **Silent:** finding 3, finding 9, and the closed half of finding 2.

## Rubric

- **Idiom and structure: 4.** One value for faces and mode, exhaustive matches, one edit whose undo comes free. The check for an unbuilt mode is made twice, and re-pick has a special path for shells.
- **Test quality: 3.** The rows are short, named by what they claim, and catch the mutants on the wire, key and edit. The kernel door, split and inline, and the closed repair are not held.
- **Doc and comment honesty: 3.** O4 and the module text are accurate. Four stale comments, one stale tracker row, and a refusal text that is false for thick walls.

## Style

Questions exercised: Q1 to Q8 of `docs/prompts/reviewer-style-lane.md`, Q2 to Q5 in most depth.

**S1. `Opening` and `ShellOpen` are the right shape** (`crates/topo/src/shell/opening.rs`, `crates/editor-core/src/opening.rs`). The states that must not exist cannot be built in the kernel, and the document's type says closed or opened where the base had an empty list. The one gap is the authored form, where the faces are an `Operand` that may be empty. "Holds at least one" is there a door's check and not the type's. Likely.

**S2. One word serves three readers** (`crates/topo/src/shell/opening.rs:33`, `OpeningMode::word`). It is the refusal's prose, the panel's label and the file format's token. Rewording a button would change the format, and nothing at the definition says so. Likely.

**S3. Text that states what is built, beside a function that knows** (`shell.rs:825` and `shell.rs:922`). "Only one whose walls end flat. Recourse: open it flat" and "is not built yet" are literals, while `is_built()` decides the behaviour. When square lands, `is_built` changes in one place, and these sentences are wrong until someone remembers them. Sure.

**S4. The same check in two layers** (`shell.rs:1932`, `eval/wire.rs:777`). The document asks `is_built()` before it reads the thickness, and the kernel asks again. The document's copy is what puts the refusal ahead of the operands, so it has a reason. The cost is finding 4: every row meets the first copy, and the second is untested. Sure.

**S5. Two ways to write the opened faces** (`crates/editor-core/src/edit.rs`, `SetParam` at the open slot and `SetShellOpen`). The first keeps the mode and cannot reach a closed shell. The second writes everything. A mode change therefore restates faces that it does not mean to touch, and one that carries the old selection's id refuses after a re-pick. Likely.

**S6. The helper for "opened flat" is written again in each crate.** `shell_flat` (`crates/sweep/tests/common/mod.rs:1168`), `flat` (`crates/editor-core/tests/fixture/mod.rs:4732`, `crates/viewer/tests/common/mod.rs:1803`, `crates/viewer/src/test_support.rs:87`), and `Opening::of_list(..).expect("a face to open")` inline in several demo and import tests. Each is small, but the next change of the door's shape visits them all again. Sure.

## What I ran, and what I did not

- **Ran:** the PR's `a_shell_says` rows at the unmodified head (6 of 6). My probes in sweep and editor-core. The base comparison. 13 mutants. The two step-import suites. The viewer by script, with pictures. In all of them `CARGO_INCREMENTAL=0`, my own clone and target directory, and a build slot for each heavy command.
- **Did not run:** the whole suites of any crate (sweep's and editor-core's full test binaries ran out of memory when I built them here), the Python tests, clippy, the gates, and the demos. `asm4_split_inline` was not run against the mutants. I did not repeat the body's battery at other tolerances.
- One wider filter over editor-core's suite was stopped at 500 s with its output lost, and is no result.
- **Isolation:** I read none of what the brief sets apart, and glimpsed none.
- **Time:** 2026-12-29 02:06 to 03:32 UTC by this machine's clock.
- **Tokens:** input 152, output 76,446, cache write 1,431,895, cache read 14,408,754, over 76 message ids of my own transcript, each counted once, up to the writing of this report. The transcript's output counts may be partial.
