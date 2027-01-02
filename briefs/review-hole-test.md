(ONEROUND orchestrator) You are the REVIEWER of `oneround/hole-test-reads-the-face` in `evgunter/cad`, PR 12444. `point_in_loop` certifies that a loop and a point lie in one plane before it says whether the point is inside. It read them against the plane through the loop's first corner; it now reads them against the plane that the caller hands, origin and axis. A single FULL review of a small diff. Review the FROZEN head `b7a2afcb2bd0073d2010c477463b158d51f44f12` and nothing later, against main at `e88b00ca2873688321b5039840b74d3267d1b146`.

**What a mistake here costs.** The test is a guard: a loop read in the wrong plane is a wrong region, so a guard that passes what it should not is a silent wrong answer about what a hole is inside of. And a caller whose plane is not quite its loop's now refuses where it answered.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body, and the row that it closes, under `work/oneround/`.
- `crates/topo/src/containment.rs`: the module docs, `point_in_loop`, `point_in_loop_projected`, `certify_plane`, `OffPlaneCause`, and the consumers of the last three.
- Each production caller: `draft.rs` (`rings_nest` and the check of the result), `chord_join.rs` (`side_of_run`), `shell/outline.rs` (`holds`), `splitting/section_loops.rs` (`nest`), `splitting/finish.rs` (`nest_slit`), and what each does with an `OffPlane` refusal or an escalation.
- `crates/geom-core/README.md`, "Float rounding", "Stored lengths" and "Where a carrier is held".

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO PRODUCTION CALLER HANDS A PLANE THAT IS OFF ITS LOOP.** Take each caller yourself and trace where its frame comes from and what has put every corner, carrier and query on that plane to ε at that moment. Look hard at bodies that are read in the middle of an operation (a run that is not yet a face's loop, a face about to be rechartered, a section plane given by the user, a draft's result before it is at rest).

C2. **NOTHING THAT MAIN ANSWERS IS REFUSED.** Main passes a loop that stands as a whole off its plane by more than ε, since it never asked. Look for a body that reaches that in any caller, natural ones first: a split at a plane that passes within ε of a face, a union of plates at heights under an ε apart and then a split or a shell, an import. Run what you find on both trees.

C3. **A FAR ORIGIN DOES NOT COST THE ANSWER.** The first corner was beside the loop. A face's frame, or a split's, can hold its origin far from the loop: the split's plane is held at its point nearest the world's origin. What does `(p - origin) . axis` round to there, at the least ε, inside the session box, and is that inside the band's own room? Main had the same axis and a near origin.

C4. **THE GUARD STILL GUARDS.** A point or a loop past the band off the handed plane refuses, each by its own cause, and the reading that follows (`point_in_loop_projected`, along the axis) is right for corners up to ε off on opposite sides, for arcs and splines as for lines. Main held the query within ε of the first corner, and the branch lets it stand up to 2 ε from it. Does any reading after the guard rely on the narrower one?

C5. **OVER A BOX**, a definite answer is one that holds for each member. At `Interval` the face's own origin has its own width, where the corner's width cancelled against itself. Is any answer at `Interval` lost by that, in the rows or on a body that you draw?

C6. **THE CHECK IN `side_of_run`** (`Held::in_band`) reads the same plane as the test, and was not weakened by taking the face's.

C7. **THE ROWS CAN GO RED.** The author has not yet shown them red. Show it: the first corner's plane put back; the origin ignored for the query alone; the loop's check dropped; the query's check dropped. Say which row caught each. And each test that handed an axis through another point and now hands the plane: did any of them mean to hold that the origin is not read?

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Four other reviewers work on this machine beside you (4 cores, 15 GB of memory, 25 GB of free disk among you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. The queue is long now: read C1, C3, C4 and C6 by hand first, and write your probes as one test file, so that one build of `topo` and `sweep` serves them all. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, build it with `-j 2`, one crate at a time, and not beside another large build. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at ninety minutes of work beside the waits, most of it on C1, C2 and C4. The author runs the fast rows of `topo`, `sweep` and `editor-core` at the three ε; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/hole-test/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-hole-test-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the rows that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
