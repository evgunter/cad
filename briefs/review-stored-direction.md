(ONEROUND orchestrator) You are the REVIEWER of the unit on `oneround/stored-direction` in `evgunter/cad`: every stored direction becomes one type that holds a unit vector, is divided by its length where it is made or moved, and carries no factor that rescales a line. A FULL review. Review the FROZEN head `f2fadaea96977915cc6af259c6b02417947a8ca5` and nothing later. **Diff against `699af135ba08a675efac77ac983ae36bb6b02c9e`**, the main that it holds. No PR is open.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The unit's row, `work/oneround/a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge.md`, its "Decided" above all, and every other row that the diff touches under `work/`.
- `crates/geom-core/README.md`: "A stored direction" and "A stored frame" (ratified: Ev, PRs 9965 and 9007), "Float rounding" with "No site holds a rounding bound", and "Where an iteration stops". The bold sentences are the rule; "Today …" is the means, and the diff rewords it.
- PR 9965's comments (`gh api 'repos/evgunter/cad/issues/9965/comments?per_page=100'`): what Ev approved, and the version to go back to if a read that divides loses verdicts.
- `crates/geom-core/src/linalg/{unit_vec,rigid_motion}.rs`, `real.rs` (`unit_along`, `corrected_unit`, `nearest_unit`), `crates/topo/src/transform.rs`, before and after.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO DOOR STORES THREE NUMBERS AS UNIT ON SOMEONE'S WORD.** Every way in divides, or stores the image of a unit vector under an operation that keeps length over the reals. Look at serde, STEP import, the document, Python, a sketch's lifted direction, a chord, `stated`, anything under a test feature that a normal build can reach.

C2. **A DIRECTION SETTLES.** At `f64` what is stored is its own answer: made from its own numbers again it keeps every bit. `corrected_unit` ends for every finite input, is right for huge, tiny and subnormal vectors, for one with zeros, and poisons what has no direction. The README also says that nothing measures how far from unit three numbers are, and `corrected_unit` compares lengths to choose between stored forms, as the frame's rule does: is that the same thing under another name, and does any DECISION read it?

C3. **A MOVED LINE STILL ENDS AT ITS MOVED VERTEX**, with no parameter changed: once, and after 30 and 300 moves, for lines from 1 µm to the box's diagonal, at the box's edge, at 1e-9, 1e-6 and 1.37e-12. The same for a spline's row, a pcurve and a sweep's rulings, whose rescaling went. Measure base against head. A body that the base builds, moves or cuts and the head refuses is a finding whatever its cause.

C4. **NOTHING IS LOST AT `Interval` AND `Sym`.** The enclosure of a made direction holds the exact unit vector for every value in the box, at a box that touches an axis plane, one that holds zero, and one very wide. The image's box holds the exact image's unit vector, although it is never divided: is that so where the motion is itself an enclosure, or a product of many? The symbolic form of a moved direction is right to use undivided, and no form claims a length that its numbers do not have.

C5. **`Dual`:** the tangent of a made and of a moved direction is right (against a finite difference), also where the correction loop ran twice or not at all.

C6. **THE EXACT MOVES** (`image_of`, `permutes_axes`): a translation, a half turn, a relabelling of the axes and a mirror in a coordinate plane keep the numbers up to order and sign. No other motion is taken for one of these.

C7. **FRAMES.** Frames now use the same correction for their columns, so some differ from main in the last place. Is a STEP import still a fixed point for frames AND directions (import, export, import again: the same bits)? Does a golden or a digest move, and is each move right?

C8. **`mapped.rs`: A REVOLVED POINT TURNS ABOUT ITS AXIS AS STORED**, where it divided the axis again. Same surface, same seam, same vertex? And the aim door's frame at an enclosure "now holds a rotation": was it wrong before, and is it right now?

C9. **WHAT PINNED THE FACTOR WENT WITH IT**: three test files are deleted and many rows restated. For each: what defect did it catch, and does something still catch it? The four `Interval` poses that were listed as refusing and now answer: are the answers right?

C10. **NOTHING IS LEFT OF THE FACTOR**: names, parameters, errors, Python tags, doc sentences, tracker text. The README's paragraph says what the code does, and says it shortly.

METHOD.
- **You share this machine** (4 cores, 15 GB) with other agents that build. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, or a worktree there, detached at the frozen head, with your OWN target directory outside every checkout; the same again for the base. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh`. One large compile at a time, and expect to wait for the slot: read, and write your probes, meanwhile.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running.
- The implementer is running the whole fast set, the 1/30/300 probe and the slow tests that read a moved line on this same head, and I send you what they find. None of that is yours to repeat for its own sake. Spend your runs on probes of your own, base against head, and what looks wrong.
- Plant at least: the plain quotient in place of `corrected_unit`; a moved direction divided at `Sym`; `permutes_axes` true for a small turn; one deleted factor row's defect.
- Never build with `--all-features` for a slow run. Set `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` to save disk.
- Mark a claim you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, and dispatch nothing.

THE REPORT. Write `review/stored-direction/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-stored-direction-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the row: reported, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
