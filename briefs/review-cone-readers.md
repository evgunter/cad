(ONEROUND orchestrator) You are the REVIEWER of `oneround/cone-readers-from-the-held-circle` in `evgunter/cad`, draft PR 11948: every reader that took a cone's `v`, or a height, as measured from the apex now asks the cone, so that a cone may later be held at a circle beside its wall. A single FULL review. Review the FROZEN head `e9af05e0360276e31e7af0791186841173c8ca70` and nothing later, against its merge base with main, `41fefcf02be5301dcfd6283dbb3bd9fede22bdee`.

**What a mistake here costs.** Nothing today: every mint still holds a cone at its apex, where both measures agree. The cost comes two steps later, when a mint first holds a circle. A reader that still measures from the apex then reads another place of the wall, and says nothing. One such reader, `clearance::window_of`, dropped a touching pair and answered `Holds`. So this review is the last cheap look: a reader missed here is a silent wrong body then. And any answer that this diff changes TODAY is a finding.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11948`), and `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md` at the frozen head: its families A to F say which readers are this unit's and which are not.
- `crates/geom-core/README.md`, "Where a carrier is held", with "Float rounding".
- `crates/geom/src/surfaces/cone.rs` whole.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO OUTCOME CHANGES TODAY.** At the apex hold every reading gives what main gives, at `f64`, `Interval` and `Sym`: verdicts, refusals, and what goes on a box's record. Look for a formula that is equal in the reals and rounds otherwise, and for a lever that moved.

C2. **ONE FORMULA FOR BOTH HOLDS.** `radius_along`, `above_apex` and `slant_from_apex` are right from a circle on either nappe, on a wall that grows and one that narrows, and of a slender one: signs, the sense of `v`, and the side of the apex.

C3. **EVERY READER OF FAMILY E IS HERE.** This is the claim that matters most. The author found them by (a) following the 118 production calls that take a cone's frame, held point or axis line, and (b) a build that holds the cones at circles. Search a third way, of your own: every place where a cone's chart `v` (from a pcurve, a UV box, a chart point, a trim) meets a number that is not a `v` of the same cone: `v == 0`, `v`'s sign, `v·sin α`, `v·cos α`, a `max(|v|)`, a grading, a memo key, an equality of two cones' `v`. Say for each reader you find which family it is, or that it is missing.

C4. **THE BUILD THAT HOLDS CIRCLES SHOWS WHAT IT SAYS.** Its switches are on `oneround/cone-mutant-never-merge`. Judge what it cannot reach: `geom-brep`'s and `topo`'s own tests do not depend on `sweep`; a wall that narrows upward is held at the circle's mirror on the other nappe, not at its own circle; import and offsets are mints too. Is a reader left that only one of these would red? Take the table of rows left red, and check a sample of the "80 that state the position themselves" and all of the 10 of rounding: is one of them a real reader in disguise?

C5. **`clearance::window_of` IS CURED**, and its class is: another reader that cuts cells, a grid or a region from a window, and that would answer from a window off the face.

C6. **THE COST IS A REFUSAL, NEVER AN ANSWER.** A reading right beside the apex may refuse from a far circle. Look for one that answers wrongly there instead: a sign of a small difference of two large numbers, uncharged. Nothing in the diff adds a charge, an allowance or a count of ulps.

C7. **THE PROJECTED IMAGE** of a slender wall is refused from each hold and never answered. `ProjectedChart::v_of_slant` is the one place that says what its `v` is measured from. Nothing else in `projected` or its readers assumes the apex, but what the row lists as family F.

C8. **THE ROWS CAN GO RED.** The author planted 36 readers back to their old reading and says that a row catches each. Take a dozen of your own choosing, in all four crates, `replace_face`'s window gate among them (it has no row, by the body). Say which row caught each.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Two other reviewers share this machine (4 cores, 15 GB of memory, 29 GB of free disk among you). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded.
- Aim at three hours or less, most of it on C3, C2 and C4. C3 is mostly reading, and does not need to wait for a build. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- The author still runs the slow cone rows of topo and geom-brep, and sweep's last three parts, under the circle builds. Do not repeat them whole; run any one of them that you have a reason to doubt.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/cone-readers/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-cone-readers-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the row's family E; the readers that you found by C3, as a table; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
