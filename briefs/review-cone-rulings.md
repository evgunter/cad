(ONEROUND orchestrator) You are the REVIEWER of `oneround/cone-rulings-beside-the-region` in `evgunter/cad`, PR 12442: a cone's section with a wall, a sphere or another cone is swept along the cone's rulings, and each ruling is now measured from a circle of the cone beside the region, where main measures it from the apex, tens of metres to kilometres away. A single FULL review. Review the FROZEN head `233cb10e0152f7a0aefb1bcf16aa795aef665ea6` and nothing later, against main at `7c20fec5a28a595c3e6b6640496491cdd3638e66`.

**What a mistake here costs.** The sweep says how many pieces a section has in a region, and where each is. Main refuses most of the poses that this unit answers. A piece lost, or one that is not there, is a wrong body where there was a refusal, and the sweep is a certificate: nothing after it counts the pieces again.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body, and each row under `work/` that the diff touches.
- `crates/geom-brep/src/pair_section/ruling.rs` whole, `cones.rs` and the sweep that they serve, `intersect.rs` where the diff is, `implicit.rs` (`elevation_from_circle`, `apex_within_reach`), and what the Booleans make of a section's refusals (`crates/topo/src/boolean/`).
- `crates/geom-core/README.md`, "Float rounding", "Stored lengths", "Re-posing, never charging" and "Where a carrier is held".

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE SECOND FLOOR** on a ruling's clearance from a partner cone, `|E|/20L`, is a lower bound on how far the ruling stands from being tangent. **Read this first, and derive it yourself before you read the body's five steps.** It is new mathematics, and the cells that the sweep discards as clear rest on it. Then try it against an exact minimum over drawn pairs: needles, flat cones, equal slopes, a ruling along the partner's asymptote, the apex of either near the region, the region's circle inside and outside the partner. By how much does the least ratio clear it?

C2. **THE FIRST FLOOR STILL HOLDS** (`|E|/16|u|`), and the greater of two lower bounds is read at a box as at a point.

C3. **THE RULING FROM THE CIRCLE.** Its discriminant does not depend on the circle, every length read is the region's own, and the choice of the circle changes no answer. Nothing divides by what may vanish. What of a region that holds the apex, one that crosses to the far nappe, and a circle whose radius is near zero?

C4. **EVERY PIECE, AND NO OTHER.** Draw your own poses, in kinds that the author may have left out (the draw has drafts of 5° to 0.1°, a round rod, an oval one, a needle, a tapered hole, a ball, five regions): half-angles near π/2, two cones of one slope, axes that meet or nearly do, apexes that nearly meet, a partner whose apex lies on this cone, regions much smaller and much larger than the section. Count the pieces by an independent reading in extended precision.

C5. **THE 38 THAT STILL REFUSE ARE NEAR-TOUCHES**, and nothing that main answers is refused but by the far apex. At 1e-6 also, where the branch refuses 258 of 5,000.

C6. **PAST THE REACH IT REFUSES, AND NOTHING ELSE MEETS IT.** `implicit::apex_within_reach` asked of the region, where the section is swept. The body says that ordinary rods past the bound, which main answers rightly, are lost: on a 1 m boss a draft under 8 arc seconds at ε 1e-11. Is the question asked of the right place for a large region, and is the refusal said as a limit of the kernel, with a recourse that works?

C7. **THE PARTNER'S APEX ON THIS CONE** is divided out as before, and no pose comes to that division with the apex only near.

C8. **OVER A BOX**, a count holds for each member, and no answer is wider than main's.

C9. **NO CHARGE IS OWED** in the sweep, with main's gone: what each remaining reading rounds to is inside the band's own room, for a region inside the reach. Find the one with the least room.

C10. **THE ROWS CAN GO RED.** Plant at least: the second floor dropped; its 20 made 4; the circle taken at the apex; the partner's distance unfactored; the apex's division taken always, and never; the refusal past the reach dropped. Say which row caught each.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Three other reviewers work on this machine beside you (4 cores, 15 GB of memory, 28 GB of free disk among you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. The queue is long now: read and derive C1 to C3 by hand first, and build probes against `geom-brep` alone with `--express 590`. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, build it with `-j 2`, one crate at a time, and not beside another large build. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at three hours or less, most of it on C1, C3, C4 and C9. The author runs the area's slow rows and the bodies; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/cone-rulings/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-cone-rulings-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the rows that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
