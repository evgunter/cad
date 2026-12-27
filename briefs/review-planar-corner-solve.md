(ONEROUND orchestrator) You are the REVIEWER of `oneround/planar-corner-solve` in `evgunter/cad`, draft PR 11883: where three planes meet after a move, the corner is solved for its own displacement, three planes are no longer asked whether they concur, and an edge between two near-parallel planes runs from corner to corner. A FULL review. Review the FROZEN head `c231a0cea7206a2dba9203cf7dd71d57721775c9` and nothing later, against `origin/main` at its merge base `b6f9bca5af788e2fff9007bbc5edc81b15e0d6a0`.

**What a mistake here costs.** Every shell, offset and draft of a flat-faced body places its corners here. The unit takes away two checks that refused (three planes that do not concur, a moved edge that leaves its stored direction) on the argument that they were false refusals. So the question behind every claim is whether either ever caught something real: a wrong body that builds and passes tier 3 outweighs everything else you could find.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11883`), and each row under `work/` that the diff touches; `work/oneround/a-corner-between-two-near-parallel-walls-is-refused-when-its-body-is-turned.md` is the one it closes.
- `crates/geom-core/README.md`, "Float rounding", "Re-posing, never charging" above all. At `f64` nothing holds, combines or decides a rounding bound.
- `crates/topo/src/offset_together.rs` whole; `draft.rs`, `turned` and the corner pass; `shell.rs`, `walls_cross`, `MovedWall::cut` and `cut_counting`; `offset_axial.rs`, `solve_corner` and `mint_carrier`; `replace_face.rs`, `corners_in_order`; `geom-core`'s `UnitVec3::meet` and whatever it stands on in `real.rs` and `sym/`.

THE CHANGE, SHORTLY. ε is the tolerance: a distance under ε reads zero, one over Kε (today 10ε) reads apart, between them it is undecided. Let two walls meet at a bend whose sine is `s`, a few ε over the wall's length `L`. A body holds a corner on its planes only to ε. Until now a moved corner was solved from the planes as they are stored, so what it stood off them slid it along the walls by up to `ε/s`. Now the corner moves by the one vector that goes as far along each normal as that plane was asked to move, and so stands off its planes as it did before. The edge between two such walls runs along its old direction where the far corner is on that line, and otherwise from corner to corner. `walls_cross` runs the two walls' common line through a corner that they share. A draft gives each plane's displacement: none for a plane that holds, and for a wall that turned, its new height at the corner less its old one.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO WRONG BODY IS BUILT.** With an oracle of your own (the exact offset or draft of the exact planes, in high precision), over bodies whose bends run from 2 to 1e6 times ε/L, turned and square, at sizes 1e-3 to 1e3 m and out to 500 m from the origin, at ε 1e-9, 1e-6 and `test_utils::least_eps()`: every corner that is built is within its claim (on its planes), every edge within ε of both its faces over its whole length, the volume right, tier 3 passed. Include corners stored up to ε off one, two or three of their planes; more than one bend beside each other; a short edge between two bends; concave and convex; a hole's wall; offsets inward, outward, and unlike on the two walls of the bend.

C2. **WHAT THE TWO CHECKS CAUGHT.** Find a body on main that `Concurrence` over three planes, or `EdgeAgreement` in the planar door, rightly refuses, and see what the head does with it. The doors read `NotConcurrent` as "this corner parts" (`group_by_point`'s walk, `CornerFault::Splits`): is any split lost or gained?

C3. **A FOURTH PLANE.** It is asked whether the corner's *move* goes as far along it as it asks. A corner may stand ε off that plane already, and the move miss by ε more. Can a body be built whose corner is past ε off a face, and what then reads it? Repeat the operation on its own result: do corners drift off their planes?

C4. **THE CORNER'S SLIDE IS HARMLESS, OR CAUGHT.** What places a corner along two near-parallel planes is looser than ε. What reads that place: the parameters, the pcurves, the third face's edges, a neighbour's bend, a later operation. Can an edge turn round, or two corners pass, without `corners_in_order` saying so, short edges included?

C5. **THE EDGE FROM CORNER TO CORNER** (`line_of_two_planes`). It lies on both planes over its whole length. `held` is `true` without a question in the planar door: is each corner there really on both planes? What an in-band gap picks is said to serve either way. What else used the edge's old direction or its anchor?

C6. **`walls_cross`.** A shared corner is taken to be on the common line, at no distance, and no side is read for it. Is a crossing of the two walls elsewhere still found, and none made up, where the walls share one corner, two, or a corner that they only touch? With no shared corner, is `meet` with the third direction as good as main's point?

C7. **DRAFTS.** A held plane, a turned wall, and both at one corner; a wall drafted by a large angle, by a tiny one, and by none; the wall's `near` point put on its own plane; bodies whose corners stand off. On ordinary drafts the head answers as main.

C8. **`UnitVec3::meet`**: no quotient by the sine of two near-parallel normals enters the displacement across them; what it does where two of the three are parallel, or all three nearly share a line; its form at `Interval`, `Sym` and a dual. A new operation on the scalar is there only if one that exists would not do.

C9. **NOTHING IS LOST**, on ordinary bodies: shells, offsets and drafts that main builds are built, at the three ε and at `Interval` and over a box.

C10. **THE ROWS CAN GO RED.** Plant at least: the planes' stored points as the side again; the three asked whether they concur; the fourth not asked; the edge always carried, and always from corner to corner; the corner-to-corner edge turned to run forward; `held` left out in the axial door; a shared corner read against the line. For each say which row caught it. One that would build a wrong body and that no fast row catches is a finding.

C11. **THE SENTENCES NOBODY CHANGED**, here and on the tracker, that still say that two solves are checked against each other, that a corner is solved from its planes' points, or that `EdgeAgreement` refuses. And siblings: other places in the kernel that place a point or an edge between two near-parallel planes from what is stored of them.

METHOD.
- **You may share this machine** (4 cores, 15 GB) with another agent. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout; the same again for main. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory. Probes over the public door build faster as an example against the library in release than as a test.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded.
- `sweep`'s tests reach these doors with less memory than `topo`'s own. What the implementer ran is in the PR's body. Run whatever helps you judge a claim, theirs included. Spend most on probes, and on main against head.
- Never build with `--all-features` for a slow run.
- Mark a claim that you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`, nor any branch whose name holds `review-planar-corner-solve` other than your own. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/planar-corner-solve/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-planar-corner-solve-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body or the rows, or SILENT. The spec is the row that the unit closes, named above.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
