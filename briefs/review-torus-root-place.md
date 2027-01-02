(ONEROUND orchestrator) You are the REVIEWER of `oneround/torus-root-place` in `evgunter/cad`, draft PR 12435: where a line crosses a torus is read on the line's own distance to the tube, where main takes the root of a quartic. A single FULL review. Review the FROZEN head `abd7748c8f762621bbe252d4535eac07d92d1d5d` and nothing later, against its base `7be8f2974debb9b6bbbd0a2dbc543bec562418a2` on main.

**What a mistake here costs.** Every ray that meets a ring, and every line edge that does, takes its crossings from this door. One placed off the tube, one lost or one given twice puts a point on the wrong side of a ring, and nothing says so: main does that now on thin rings, which is why the unit is a P0. At an enclosure a crossing that the answer leaves out is a certificate that is false.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body, and each row under `work/` that the diff touches, with `line-torus-coefficients-lose-a-shallow-crossing-to-their-formation`.
- `crates/geom-brep/src/curve_face/torus_place.rs` and its rows, `line_quadric.rs` (`line_torus_roots`, `LineTorusQuartic`), `roots.rs`, `quartic.rs`; what `structure_ends`, `middle`, `from_place`, `between`, `meet_readings` and `bracket_mid` promise in `geom-core`; and the four callers of `line_torus_roots` (`topo`'s `solid_contain.rs`, `ring_path.rs`, `spiric_plane.rs` and `release.rs`, and `line_method`).
- `crates/geom-core/README.md`, "Float rounding", and DESIGN `[failure]`.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **A PLACE IS ON THE TUBE.** Within a rounding of its point, at every size: R/r from 1.01 to 1e6, R from a millimetre to the session box, lines from anywhere in the box, square to the axis, along it, in the ring's plane, and beside each of those. Against 60 digits of your own, not the author's double-double. How far is the worst, in ε, and how far along the line?

C2. **EACH CROSSING ONCE.** The windows are parted half way between the quartic's roots, `g` has opposite signs at each window's ends, and there are as many as the count. So none is lost and none is given twice. What if the count itself is short (the row named above), so that a window holds three? What if two roots of the quartic stand within a rounding, or out of their order by what the quartic's rounding moves them?

C3. **THE SEARCH ENDS**, always, and soon. By the argument beside it, and by trying to make it run: lines that graze, a rate near zero, a place at the axis or on the core circle, where `rho` or `from_core` is zero and the rate is no number, enormous ratios, `NaN` from `middle`.

C4. **AT AN ENCLOSURE THE CROSSING IS IN THE ANSWER** at every member of the box. Work `held`'s argument through by hand: the mean value theorem, the map of `X` into itself, what `meet_readings` may be handed, a box of the line's direction and of the torus's radii and axis, wide boxes as well as rounding-wide ones. Then hold members against it, at the box's corners too. `a_boxs_root_holds_every_members_crossing` went red under no planted fault: why, and can it be made to?

C5. **THE TANGENT AT A DUAL** is the crossing's own, through every path by which `held` returns.

C6. **THE RECORD.** "The search only proposes, and nothing goes on the record." Its comparisons are on numbers that it chose. Is what it does read of the box (the two signs, the inclusion) owed to the record by DESIGN and the README, as its neighbours put theirs?

C7. **`Unparted` IS MET ONLY OVER A BOX**, and is a limit of the kernel and said as one. What does each of the four callers do with it? Is there a body that builds on main and refuses here?

C8. **THE CALLERS.** One of them, `solid_contain`, charges a torus's root `rounding_charge(|t|)`, and a root on a shallow line is good only to its point's rounding over the sine (the author says so and has no wrong answer from it). Look for the wrong answer. PR 11880, which lands first, orders a ray's crossings by the points between them, and deletes charges there: read this unit beside its head `28263d57a4a` too, for C8 alone.

C9. **THE ROWS CAN GO RED.** Plant at least: the quartic's root put back; the windows' signs unread; the windows parted at the roots and not between them; `X` never doubled; the rate read at the place alone; the tangent lost. Say which row caught each.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Another reviewer works on this machine beside you (4 cores, 15 GB of memory, 35 GB of free disk between you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, build it with `-j 2`, one crate at a time, and not beside another large build. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at three hours or less, most of it on C1 to C4. The author ran the area's slow rows; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/torus-root-place/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-torus-root-place-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the rows that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
