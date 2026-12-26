# Review of PR 11480 at eba1e819d4 (against 275945ea50)

## 1. Verdict

**APPROVE-WITH-FIXES.** The core representation holds up under use and under planted faults. Two things need fixing or stating before merge: `split` silently turns one shared point into two (finding 1), and the head has no test evidence — the PR is a draft, so hosted CI ran nothing, and the body's suites ran before the head (finding 3).

## 2. Findings

**MAJOR 1. `split` silently un-shares a named point that one profile reads twice.**
`crates/editor-core/src/refactor.rs` ~947–977 (the `relined` closure and the `node.operand_rows()` loop).
- Input: declare `c = Point2(0.5, −0.25)`; one profile with two circles, both `Operand::Var(c)`; extrude; place; `editor_core::split` over {profile, extrude, placement}.
- Result: the part's two centres are two variables. The first is named `c`; the second is unnamed with its own two coordinate variables. No refusal, no maintenance row.
- `inline(split(d))` then fails `same_up_to_ids` (want `Circle { centre: Var(..) }`, got `Circle { centre: Pose2(Written ..) }`).
- Cause, by inspection: `vars.map` records the carried point only after the node's insert, so the second row of the same node is written again in place.
- Control: the same point shared by two profiles on one frame crosses as one variable (`a_split_carries_a_point_two_profiles_share_as_one`, green).
- This is the brief's bore case, and it falsifies "nothing splits silently" for the split door. I did not find it stated in the PR body.
- Confidence: sure. DEMONSTRATED by `a_split_and_an_inline_carry_a_shared_point_as_one` (red).

**MAJOR 2. The path editor's write of one moved coordinate on a named point is refused; the filed issue and the body say something else.**
`crates/viewer/src/session.rs:385` `carry_unmoved`, `Point` arm at 444–463.
- When one coordinate is unchanged and the other moved, the kept coordinate becomes `Formula::var(<the point's coordinate variable>)` inside a new in-place point. `Lowering::slot` lowers a lone variable to itself, so that anonymous coordinate gets a second reader.
- Input at the core door: bore on named `c`; `SetProgram` with loop 1's centre `[Formula::var(x_of_c), 9.0]`. Result: `EditError::SharedVarNeedsName` on the anonymous x.
- The same refusal occurs for a named point with a single reader. A named point's coordinates are anonymous whenever the point was written as numbers, so this is the normal case.
- With both coordinates moved the step does leave the point, which is what `work/selfref/the-path-editor-unshares-a-named-point-it-moves.md` describes. The one-coordinate case is a refusal asking the person to name a variable they never saw.
- Reachable today only in documents whose point was named through the API (the viewer names no point yet).
- Confidence: sure at the core door (DEMONSTRATED by `one_coordinate_moved_on_a_shared_point_…` and `a_named_point_one_step_reads_moved_…`, both red). That the viewer writes exactly this formula is BY-INSPECTION; I built no viewer.

**MAJOR 3 (process). Nothing has run at the head.**
- Hosted CI for eba1e819: workflow "draft, nothing runs"; every job skipped except `change filter`, `merge ref`, `gate ok`.
- The body says suites ran at `2ad19ee363` / `26df1ef6c0`, with only `cargo check` at the head. Clippy, the doc gate, the Python suite and the demos were not run, and slow-set reds are listed as open.
- Confidence: sure (`gh api …/check-runs`, and the body).

**MINOR 4. `written_operand` writing a named point by its variable has no test in the unit's own file.**
`crates/editor-core/src/doc.rs:2960`. Mutant F (a named written point written in place) passes all 8 rows of `tests/a_point_argument_is_one_read.rs`. Only my `set_program_keeps_and_shares_as_written` caught it. The wider suite may catch it; I did not run it. Confidence: sure for the 8 rows. DEMONSTRATED.

**MINOR 5. A profile written again as held cannot be inserted beside itself when it is a free profile.**
`as_written` of a free profile reading named `c` yields `Var(c)`. Inserting that copy refuses `PointElsewhere`. That is correct by Q4, but it means "copy this profile" needs a frame or a fresh point, and nothing tells the caller which. On one frame the copy shares `c` (4 readers, checked). Confidence: sure. DEMONSTRATED. Ergonomics, not a bug.

**MINOR 6. A wrong-arity point in a file refuses as `Parse { "trailing characters" }`, not as a typed shape fault.**
Three ids in `Pose2.Written.at`. It is refused, but the message does not name the point. Confidence: sure. DEMONSTRATED by `the_load_door_refuses_each_malformed_point`.

**NOTE 7. `Doc::the_slot_reading(x)` is `None` for a coordinate of a point read twice, and also for a coordinate of a named point read once through two nodes.** `first_reader` is what answers. Callers that speak a value "by its one reader" get the tag form. Consistent with VR2; worth a doc line. DEMONSTRATED.

**NOTE 8. A coordinate write that moves a shared point is reported only by where the value now sits.** `SetParam` at the pin's `Center.x` returned empty `maintenance` while two other readers in another node moved. Whether "reported so" (claim 5b) needs more than the shared address is a judgement for the author. DEMONSTRATED.

**NOTE 9. Body claims that have no test (the body says so itself):** parameter-source, sensitivity, range and content-key walks with a shared point; condition (c), since there is no non-written point form yet.

## 3. Claims

1. **No geometry moved — held for the persisted fixtures; not settled beyond them.** I compared all 6 changed `.pncad`/`.cad` fixtures base against head with my own script: every profile/path program, each id replaced recursively by its definition, order and x/y position preserved. All 6 identical. An x/y swap at evaluation (mutant X) is killed by 3 of the PR's rows. I did not re-run the body's dump comparison. Both `m10_6_certifying_keys` hashes changed (ids shift); I could not check that independently.
2. **Every point argument is one read — held** in step, loop, authored and persisted forms (read all `src` diffs; `slot_tables.txt` shows one `@` seat per point). The Python and viewer sides still write pairs by design and lower through the same door. The viewer's `written_program` is a second expansion (Style S3).
3. **A shared point is one value through every door — falsified for `split` (finding 1).** Held for coordinate `SetParam` (all readers move, named coordinate kept), `SetVarValue`, `DefineVar`, save/load/replay, `SetProgram` (add a reader, reorder, drop a reader, restate by variable), delete of one reader, and incremental against fresh evaluation. No merge of equal points seen. Undo/redo not exercised separately from replay.
4. **Unnamed point has one reader at both doors; malformed shapes refused typed — held.** Each of these refused:
   - length at seat: `SlotVarKind`, both doors
   - unminted id at seat: `OperandUnminted`
   - old pair at seat: `Unreadable`
   - angle as coordinate: `LineShape/Scalar`
   - unminted coordinate: `LineShape`
   - self as coordinate: `DefinitionCycle` at load, `DefinitionVarKind` at edit
   - unnamed point read twice: `SharedVarNeedsName`
   - unnamed coordinate in two points: `AnonymousVarUnread`
   - point at a revolve's line seat, by variable and in place: `SlotVarKind`
   - line↔point and length↔point redefinitions: `VarKindFixed`
   
   So the `unreachable!`s in `eval/wire.rs` and `wire/pose.rs` are guarded. Arity is the exception (finding 6).
5. **Number listing — held.** With one node reading `c` twice: `slots` lists x and y at each reader's address; `reader_counts` is c=2, x=1, y=1; `var_readers(x)` is the node once; `free_vars` is 5; `free_reads` holds x once. Dropping a reader removes no coordinate. A write at one address moves all readers. (c) is untestable today. The Q6 departure is stated in the body with its conditions; I read it as within Q6's principle (one slot; coordinates addressed, not stored).
6. **Expressions, variables, diagnostics — held where probed.** Coordinates as `qx` and `w*0.5` follow their drivers. A deleted named coordinate refuses at `step 2 … Coordinate { Target, Y }`. Units/notation, solver parameters and ranges: read only, not run.
7. **Save/load/replay — held.** `load(save(d)) == d`, same bytes, the log replays to `d`. A previous-version pair refuses `Unreadable`, per DESIGN Band 4 (no migration before the first release) and as the body says.
8. **Tests can go red — mostly held.** Against the 8 PR rows: A (edit door skips `first_point_fault`) killed; B (load door skips it) killed; C (census drops point seats) killed by 6 rows; D (coordinates double-counted) killed by all; E (write to the other coordinate) killed; X (x/y swap in `res_point`) killed. **F survived** (finding 4). The split and SetProgram-keep cases have no PR row at all.
9. **Later units — fit, with two things to undo or extend:**
   - `refactor.rs` carries a pose "with its first reader" per node. Any unit that lets one node read one definition at several seats (centre/vertex reads will) hits finding 1.
   - `repetition.rs:440` strips a block's index only for `Node::Profile` point seats. A path's points in a block would need the same arm.
   
   `Pose2Def` taking further variants and the `S::Read` associated type look like the right seam for definitions reading an earlier piece.

## 4. Deviations from spec

- Q6 departure (coordinate addresses kept, derived): **reported** in the body.
- `TargetX/TargetY/Target2X/Target2Y` survive for `AtX/AtY`: reported.
- Untested walks and unrun suites: reported.
- Split un-sharing (finding 1): **silent**.
- One-coordinate path-editor refusal: **misreported** (the issue describes leaving the point, not refusing).
- No *Not yet* row beside PATHS-DESIGN §1b for the unbuilt point forms; no design page touched at all: **silent**.

## 5. Rubric

- **Idiom and structure: 4.** `Slot::Read` makes the pair unrepresentable in stored form; one census (`reads_in`); addresses derived by `OperandSlot::number` and its inverse. Marked down for the positional double-walk in `lower_loops` and the role table spelled twice (Style).
- **Test quality: 3.** The 8 rows are sharp — six of seven planted faults die, several by more than one row. But the refactor door, the SetProgram keep path and `written_operand` are unpinned, and one of them hides a real bug.
- **Honesty of docs and comments: 3.** The body is candid about what did not run. The filed issue and the body's viewer sentence describe behaviour the code does not have in the one-coordinate case. "A line is no point, and a point no line" is tested in one direction only. `LineShape`/`first_line_fault` now name point faults.

## 6. What using it showed

Pie slice (apex and arc centre on named `q = (qx, w·0.5)`) plus a pin about `q` in a second profile on the same frame.
- Declaring the point and reading it by `Operand::Var` or `Operand::Name` is pleasant. Three readers across two nodes just work, and moving `qx` or `w` moves everything, incrementally and fresh.
- `PointArg::Center.x()` as an address reads well.
- Friction: 
  - a free profile cannot share a point with another node (must draw on a frame first; the refusal is clear)
  - writing one coordinate at a reader's address moved another node with no notice
  - the arc's ends had to be written as `qx + 4` by hand (later units)
  - `turn` is a reserved name (unrelated)
  - an unnamed radius is collected and re-minted on every `SetProgram` restatement, churning ids for unchanged numbers

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5. Those that matter most: **S1, S2, S3, S6**.

- **S1 (Q1/Q2) `crates/editor-core/src/edit.rs:2668` (and 1317, 2418).** `lower_loops` lowers every point first, then hands them back positionally with `|_, _, _| points.next()` and `unreachable!("one read per point, walked in one order")`. Two walks must agree on order, and only a comment holds that. The closure already receives the `PointArg` and step it could key on. Class: an invariant kept by parallel traversal order. Confidence: sure.
- **S2 (Q1) `crates/editor-core/src/program.rs:2134–2275` against 4731–4951.** Which `PointArg` each variant's field is appears once in the `*_roles!` macros (emitting `ArgRow`) and again in each `try_map_slots` body. A new step kind edits both, and a mismatch would mis-address silently. Confidence: likely.
- **S3 (Q1) `crates/viewer/src/sketch.rs:911` `written_program` against `crates/editor-core/src/doc.rs:2960` `written_operand`.** Two written-point expansions with different rules for a named point (the viewer expands in place, core writes the variable). Finding 2 lives in the gap, patched by `carry_unmoved`. Class: the viewer re-deriving a core form. Confidence: sure.
- **S4 (Q1) `crates/viewer/src/sketch.rs:3853` `leg_role` and `crates/viewer/src/widgets.rs:2845` `twin`.** These repeat `PointArg::arrival` (`pub(crate)`) and `program.rs:2101` `twin`. Confidence: sure.
- **S5 (Q1/Q3) `crates/viewer/src/sketch.rs:3817` `end_respelled`.** A table bridging `StepArg::TargetX` and `PointArg::Target.x()`, two addresses that print the same label "target x". Two spellings of one place leak into every consumer. Confidence: likely.
- **S6 (Q3/Q4) `crates/editor-core/src/persist/check.rs:712, 1528`.** `first_line_fault`, `SnapshotError::LineShape`, `LineFault` and `Doc::line_shape_fault` now report point faults ("LineShape … Coordinate(Y)"). A reader of a refusal is told a line is malformed. Confidence: sure.
- **S7 (Q1) `crates/editor-core/src/var.rs:853/937`.** `VarDecl::kind()` and `dim()` are now two matches over the same variants. Confidence: likely.
- **S8 (Q2) `crates/editor-core/src/repetition.rs:440`.** A `Node::Profile`-only special case for point seats in blocks, beside a generic `operand_rows` walk. Confidence: likely.
- **S9 (Q4) `crates/editor-core/tests/display_contract.rs:1104`, `tests/edit_recorded_notation.rs:448`, `tests/switch_program_vocabulary.rs:1514`.** Comments and a dump-word list still name `CenterX`, `PointX/Y`, `ViaX`, which no longer exist. The `"CenterX"` forbidden word can no longer fail. Class: stale role names in test prose. `VARIABLES.md` itself has no "two slots per point" prose; VR3's list of definitions does not mention a written point. Confidence: sure.
- **S10 (Q5).** No *Not yet* marker beside PATHS-DESIGN §1b or `[variables.poses]` for the forms this unit leaves unbuilt, which CLAUDE.md asks for. Confidence: likely.
- **S11 (Q3) `crates/pncad-py/src/py/doc.rs:3265`, `py/trace.rs:120`.** The polygon door addresses every corner as `PointArg::Point` though later corners live at `Target`. Pre-existing and tracked (`work/pydoor/polygon-door-refuses-at-point-slots-…`), carried through unchanged; that issue's text still says `PointX`. Confidence: sure.

## 8. What I ran, and what I did not

**Ran:**
- A probe binary `<probe>` (editor-core, opt-1, under the build slot): 13 probes of mine plus the PR's 8 rows mounted by path. 18 green, 3 red; the reds are findings 1 and 2.
- Seven env-guarded mutants against it. All mutants are reverted; the working tree is clean of them.
- The fixture comparison script: `/tmp/claude-0/s/002318966344/scratchpad/<lane>/cmp.py`.
- `gh` for PR state, check runs and comment counts (0 comments, 0 reviews).
- Style greps.

**Pushed:** `selfref/<lane>`, commit 1031ea6b13 on top of the frozen head: `crates/editor-core/<probe>/probe.rs` and a `[[test]]` entry in `crates/editor-core/Cargo.toml`. It is a standalone target, not folded into `tests/all.rs`, so the aggregation guard may object. It was rustfmt'd after the last build and not rebuilt since.

**Read:** all of the change under `crates/*/src` except `graph.rs`, `seatclass.rs`, `axispick.rs`, `combine.rs`, `placement.rs` and `coincide/*` (2–6 lines each, stat only). The PR's own test file in full. Goldens sampled.

**Not done:**
- No viewer, pncad or Python build or test.
- No whole suite, clippy or doc gate.
- Undo/redo apart from replay.
- Ranges, sensitivities, solver parameter lists and units with a shared point.
- The body's dump comparison.

**Other:** build-slot waits took most of the wall time. Per the dispatcher's disk message: `CARGO_INCREMENTAL=0` is in my build script, my target has no `debug/incremental`, and it stands at 8.3 GB. I saw nothing of the other review: no branch, directory or comment.
