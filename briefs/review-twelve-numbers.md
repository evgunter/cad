(ONEROUND orchestrator) You are the REVIEWER of the unit `no-door-takes-twelve-numbers-as-a-rigid-motion` in `evgunter/cad`: a rigid motion can no longer be made from twelve numbers that a check admits, only by a construction (an axis and an angle, or two stated directions). A FULL review. Review the FROZEN head `d1e106ee62474ea5cf2698d47ec0c99663d607a4` (on `oneround/twelve-numbers`) and nothing later. **Diff against `9c72a6fbaf011a4cc039e7c08ac2934bdfd4cbfc`**, the main that it holds. No PR is open; the draft body is `twelve-numbers-body.md` on `oneround/twelve-numbers-body` (`git show origin/oneround/twelve-numbers-body:twelve-numbers-body.md`).

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The unit's row, `work/oneround/no-door-takes-twelve-numbers-as-a-rigid-motion.md`, and every other row that the diff touches under `work/`.
- `crates/geom-core/README.md`, "A stored frame", which is the ratified rule (Ev, PR 9007), and `docs/DESIGN.md`'s `[import]`, `[one-way]`, `[loud-failure]` and `[unrepresentable]`.
- `crates/geom-core/src/linalg/rigid_motion.rs` and `crates/geom-core/src/test_support.rs`, before and after.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO PUBLIC PATH FROM TWELVE NUMBERS IS LEFT.** No production door (serde, Python, STEP, the viewer, a drag, a gizmo, a `From`, a public field, a feature-gated one that a normal build can reach) makes a motion or a frame from numbers that are not a rotation up to the last places. The test-only doors, `try_rigid` and `stated` under `Frame::admitted`, cannot be reached without the test feature, and no dependency of a shipped crate turns that feature on.

C2. **THE FRAMES ARE MAIN'S, BIT FOR BIT**, in STEP's import, the solver, the editor's poses and the viewer's display, except where the body says otherwise. Compare base and head on drawn inputs, not on one.

C3. **A SAVED LAYOUT DOES NOT DRIFT.** Saving and loading over and over changes nothing after the first load, and that load moves an axis by rounding alone, for ANY motion that the editor can hold: long products of turns, half turns, tiny turns, an axis almost along the reference, positions at the session box's edge. If some pose never settles, or a load refuses what a save wrote, that is a MAJOR.

C4. **WHAT CANNOT BE READ IS REPORTED BY NAME, AND NOTHING ELSE IS LOST.** An old layout file's frames are each skipped and reported, and the rest of the file is read. A truncated, half-new, duplicated or non-finite entry is refused or reported and never placed somewhere silently.

C5. **DROPPING `PlacementReMinted` HIDES NOTHING THAT `[import]` ASKS TO BE REPORTED.** The unit says that a STEP `direction` is a ratio vector and that the reference is projected by definition, so building the frame is what the file means. Check that against the standard as the crate states it. How far off square may a reference lean before the import says something: 1°, 60°, parallel? Is any input that main refused or reported now placed in silence? `PlacementSnappedToIdentity` still reports the size of the move, truly.

C6. **THE SOLVER'S ANSWERS ARE THE SAME.** `mate_holds`, `unplaced`, `turn_onto` and the seats decide as before on what a user can write. Look where `check_rigid`'s refusal was what stopped a bad pose: is there an input that main refused and this head places, or the reverse?

C7. **PYTHON AND THE VIEWER** say what they do: `FrameError`'s `non_finite`, the columns read out, the `.pyi` and the binding census, `FrameNotFinite` for a typed infinity. No message still speaks of a pose that is not rigid.

C8. **THE RESTATED ROWS STILL GUARD WHAT THEY GUARDED.** Five are in the body, under "Rows restated". For each: what defect did it catch before, and does something still catch it? `a_heights_bound_holds_on_an_admitted_skewed_frame` went from 28 u to 6 u, and the seam's row now asks another question. The re-pinned mesh digest: is the new digest right, or merely new?

C9. **`try_rigid` READS ITS MARGINS A METRE FROM THE ORIGIN**, which departs from the row ("asks at the band alone"). Does any suite now pass on a pose that is no rotation, or build one that production cannot hold? Is `stated` (which keeps a frame's bits) used where the ordinary door would do?

C10. **NOTHING IS LEFT OF WHAT ONLY THE CHECK USED:** decision names, words, errors, helpers, doc sentences, tracker rows, the README's *Not yet* and the lists that the gates keep.

METHOD.
- **You share this machine** (4 cores, 15 GB) with other agents. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, or a worktree there, detached at the frozen head, with your OWN target directory outside every checkout; the same again for the base. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh`. One large compile at a time.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running.
- The implementer is running the whole workspace's fast sets, the unit's rows at 1e-6 and 1.37e-12, the demos, the benches and the Python tests on this same head, so none of those is yours to repeat for its own sake. Run what tests a claim: probes of your own first, then the rows around what looks wrong. The slow sets have NOT been run by anyone; run those of `editor-core` and `step-import` that read a pose or an import.
- Plant mutants for C8 and C3: at least the reference read back unprojected; the layout read through `from_axis_and_reference` in place of the stated door; one restated row's defect put back.
- Never build with `--all-features` for a slow run. Set `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` to save disk.
- Mark a claim you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, and dispatch nothing.

THE REPORT. Write `review/twelve-numbers/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-twelve-numbers-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the row: reported in the body, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
