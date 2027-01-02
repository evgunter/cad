(ONEROUND orchestrator) You are the REVIEWER of `oneround/line-against-a-cone` in `evgunter/cad`, draft PR 12440: a line is read against a cone from its own point beside the piece, where main forms the quadratic from the cone's apex and charges for the rounding of its distance. A single FULL review. Review the FROZEN head `71018560ec12ccea57932ec9e2d0fa75dbbadce5` and nothing later, against its base `b6fe90fbf52ef61a78639ccee5d2b5a96eaf86a3` on main. Another unit's PR 11982 (a line parallel to a generator) is inside it, whole, and is in scope.

**What a mistake here costs.** Main refuses most lines beside a slender cone. This unit answers them, with no charge in place of the one it deletes. A crossing missed, one counted twice, or one put off the wall by more than ε is a wrong body where there was a refusal, and both an edge's reader (the Booleans) and a ray's (inside or outside) rest on it.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body, PR 11982's body, and each row under `work/` that the diff touches.
- `crates/geom-brep/src/curve_face/line_quadric.rs`, `pose.rs` and `cross.rs` where the diff is, `implicit.rs` (`elevation`, `apex_within_reach`), and every reader of what they return: `crates/topo/src/solid_contain.rs`, the edge and face readers of `crates/topo/src/boolean/`.
- `crates/geom-core/README.md`, "Float rounding", "Stored lengths", "Re-posing, never charging" and "Where a carrier is held".

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE FORM.** `A`, `B`, `C` about a point of the line off the axis are the exact quadratic of the double cone, and the point (the line's vertex held to its run, or the run's middle where `−B/A` is no number) keeps every term at the piece's own size. Work it through by hand, then against exact rationals or 60 digits of your own: half-angles 1e-7 to π/2 − 1e-4, runs of a millimetre to 100 m, apexes from on the run to the reach.

C2. **A ROOT STANDS WHERE THE LINE MEETS THE WALL.** Read again at its own place, twice. Is twice enough at every pose (near the apex, at a shallow crossing, where the other root is near, at the least ε)? How far off the exact cone does the worst answered root stand, in ε?

C3. **NOTHING MISSED AND NOTHING COUNTED TWICE.** No root on the far nappe is taken for one of the near one, and none is lost at the end of a run, at the seam between "one root" and "two" (`A` near zero, PR 11982's ground), or where the two meet. The depth, `disc/(|A|·f)`, is a distance and is decided as one. Your own draw, with poses that the author's (19,584 lines) may have left out: lines through or beside the apex, a run that ends on the wall, one that lies on the wall, one across both nappes.

C4. **NO CHARGE IS OWED.** With `ConeCharge`, the graze's bound, the root meter and the ray's slack gone, what each remaining reading rounds to is inside the band's own room for a run inside the reach. Find the reading with the least room, and say how much it has.

C5. **PAST THE REACH IT REFUSES, AND NOTHING ELSE DOES.** `apex_within_reach` is asked ahead of everything by both readers, an undecided answer refuses, and the refusal is typed as a limit of the kernel and told apart from a degenerate shape. Inside the reach, no body is refused for it. Is the question over a box the same as over each member?

C6. **THE RAY.** `solid_contain`'s ray against a cone uses the same reading. Every start that main placed is placed the same, or its refusal is one that the body's table explains. Look at rays that touch, that pass the apex within ε, and that run along a generator.

C7. **WHAT NEWLY REFUSES IS WITHIN 11 ε OF THE WALL.** The body says that in the draw at 1e-6 three runs clear by 10.4 to 11 ε newly refuse, from PR 11982's clearance, which divides by the largest factor over the run. How far can that go on a longer run, or on one that passes from near the apex to far from it? A class of ordinary bodies there is a MAJOR.

C8. **OVER A BOX.** At `Interval`, what answers on a box answers for each member, and the choice of the point and the re-reading do not widen an answer that main gave.

C9. **THE README'S TWO SENTENCES** say what the code does, and do not change what the page had decided.

C10. **THE ROWS CAN GO RED.** Plant at least: the quadratic formed from the apex again; the root not read again; read again once; the vertex not held to its run; the far nappe let in; the refusal past the reach dropped; the depth undivided. Say which row caught each. Look at the tests that the diff changes (`bool2_r1_probes`, `curved_copy_against_itself`, `a_ruling_through_a_box_corner_edge`, `window_rows`, `one_form_rows`): does each still go red on what it was written for?

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Others share this machine (4 cores, 15 GB of memory, 35 GB of free disk among you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, build it with `-j 2`, one crate at a time, and not beside another large build. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at three hours or less, most of it on C2, C3, C4 and C7. The author runs the area's slow rows and the bodies; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/line-against-a-cone/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-line-against-a-cone-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the rows that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
