(ONEROUND orchestrator) You are the REVIEWER of `oneround/one-face-corner` in `evgunter/cad`, draft PR 11955: the door that moves ONE face of a solid (`replace_face_offset`) now gives a corner of planes one place, where it read the corner once along each edge and refused when the readings disagreed. A single FULL review. Review the FROZEN head `f8196d165e809d1e6a297a59781776bf1dd1f210` and nothing later, against its base `e9d4b886fcee4caec112929b4bc3dc77c0ff31ed` (the head of `oneround/planar-corner-solve`, PR 11883, which another reviewer has: not yours, but read its corner solve, since this unit rests on it).

**What a mistake here costs.** Main refuses what it cannot place. This unit answers there, so a corner put in the wrong place is a wrong body where there was a refusal, and one that is off a face by more than the body's stored bound is a body that later operations refuse. An ordinary move whose answer changes is a finding too.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11955`), PR 11883's body, and each row under `work/` that the diff touches.
- `crates/topo/src/replace_face.rs` and `offset_together.rs` where the diff is, with every caller of `planar_corner` and of `offset_together`'s corner solve; `geom_core`'s `UnitVec3::{cross, meet}`; `boolean/vtxfac.rs` about `NodeCapLine`, and what reads its sign.
- `crates/geom-core/README.md`, "Float rounding" and "Stored lengths", and `crates/topo/README.md` on what a stored corner owes its faces.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE CORNER GOES WHERE THE MOVE PUTS IT.** Moved from where it stands, by what each wall is asked to move. Against exact arithmetic (or a double-double of your own) on the stored planes: bends of 12 ε to a radian, lengths 0.1 to 100 m, walls stored on their corners and up to half an ε off, moves along and against the normal, a corner of three walls and of more. It stands off no wall by more than it did before.

C2. **WHERE ONE EDGE STAYS, THE CORNER GOES ALONG IT.** The branch is taken exactly when one wall moves and one edge that stays ends at the corner. What of two edges that stay, of an edge nearly in the moving wall (its own quotient by a small sine), of a corner that then stands off a wall that is not the edge's?

C3. **THE DOOR STILL REFUSES WHAT HAS NO ANSWER.** Four planes that part; a wall that shrinks to nothing or an edge that turns round; a corner that passes another. Nothing is built that fails tier 3, that self-crosses, or whose volume differs from the one computed apart. Volume needs no more than a prism's formula: draw many and compare.

C4. **THE FALL-BACK IS MAIN'S.** Where the planes give no one point, the door reads along the edges as main does, and "refuses or parts by solid as main does". Look for a corner for which the new reading answers and main parted it by solid, and for one that a curved wall meets.

C5. **AN EDGE KEEPS ITS SECTION'S LINE WHERE THAT PASSES BOTH CORNERS**, and else runs between them. By which band, over what length, and is the stored edge then within its bound of both faces along its whole length, not at its ends alone?

C6. **ORDINARY MOVES ARE WHAT THEY WERE.** The author compared 14,816 corners on an earlier commit, before PR 11883's fixes came in. Take a fair part of it again on this head, `f64` and `Interval`: main's answer at the merge base against this one's.

C7. **`NodeCapLine`'s SIGN** now follows exact arithmetic, and no Boolean's answer moves with it.

C8. **OVER A BOX.** At `Interval`, a box that answers answers as each of its members, and the branch of C2 and the fall-back of C4 are decided on the record.

C9. **THE ROWS CAN GO RED.** Plant at least: the planes solved in place of the edge that stays; the corner solved absolutely and not as a move; the fall-back never taken; the fall-back always taken; the plain cross at the cap line; the edge always run between its corners. Say which row caught each.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Two other reviewers share this machine (4 cores, 15 GB of memory, 24 GB of free disk among you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. One large compile at a time. You will wait for the slot at first: read meanwhile.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at three hours or less, most of it on C1, C2, C3 and C5. The author runs the area's slow rows; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`, nor the other review of PR 11883. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/one-face-corner/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-one-face-corner-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the row that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
