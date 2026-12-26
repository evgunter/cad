(ONEROUND orchestrator) You are the REVIEWER of the unit on `oneround/conic-root-slacks` in `evgunter/cad`: the doors that meet a circle or an ellipse with a wall, a sphere, a cone or a torus stop refusing a crossing because an `f64` cannot place it finely, and find most of those crossings by bisecting the surface's own residual where they used a closed form. A FULL review. Review the FROZEN head `93271ebfd8643a5a56e0b4cebc749488ba47ff3e` and nothing later. **Diff against `ad04cf3eee690e88456b8d2479df055ac3df6961`**, the branch that it is stacked on (reviewed apart: do not review what that one changed). No PR is open.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- Each row that the diff adds or touches under `work/`, above all `work/oneround/a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol.md` and `work/splice/an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none.md`.
- `crates/geom-core/README.md`: DL5.2 (a place, a proposal, a root), "Float rounding" with "Re-posing, never charging", and "Where an iteration stops". And `docs/DESIGN.md`'s `[failure]` and `[loud-failure]`.
- `crates/geom-brep/README.md` where it speaks of a span's meetings and roots.
- `curve_face/{circle_roots,circle_torus,conic_quadric,cross}.rs` and `half_angle.rs`, before and after.

THE CHANGE, SHORTLY. ε is the tolerance: a distance under ε reads zero, one over Kε (today 10ε) reads apart, between them the reading refuses. A pose decides, on distances, how many crossings there are and between which points. Its roots were then closed forms with a "slack": the place error that rounding could cause, metered, and refused in the gap. The implementer says that nothing may ask a crossing's place (DL5.2), so the slack goes; and that on every arm but circle × sphere the closed form solves a curve that has dropped an in-band term, so that its root can lie far along the arc from the real crossing. Those arms now bisect the real residual between two points that the pose decided on either side.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **EACH BRACKET HOLDS EXACTLY ONE CROSSING.** The module docs argue uniqueness from the pose's decisions and from K > 2. Attack the argument on paper and by search: near tangency at both extremes, two roots close together, an in-band second harmonic at its largest, an ellipse nearly flat, a cone near square and one far from it, a torus with a tiny tube or `r` near `R`, the parallel arm's tilt at the band. A bracket with none, two or three crossings, or one whose ends read one sign, is a MAJOR.

C2. **NO WHOLE-TURN ANSWER IS WRONG**, at 1e-9, 1e-6 and 1.37e-12, by an exact oracle of your OWN (not `conic_oracle`): the count, which crossing is which, the order on the arc, and entering against leaving.

C3. **ARCS.** `cross` on part of a turn: an end near a crossing, an end in the gap, an arc of a whole turn, one through the seam, a very short one. The implementer found nine wrong answers on cones at 1e-6, all for want of an end reading there, two of them new. That is known and is being cured as a unit of its own. Is there any other wrong or newly silent answer, on a cone or elsewhere? The slack was a net that nobody had named, so look for what else fell into it.

C4. **NOTHING THAT BUILT IS REFUSED, AND NOTHING THAT IS REFUSED STILL COULD BE READ.** Go up to whole Booleans for a sample in each family. A body that the base builds and this refuses is a finding whatever its cause.

C5. **THE BISECTION STOPS ON ITS OWN PROGRESS** and never on a count that picks a value, returns the same bits for the same inputs, and is safe on NaN, infinite and huge inputs. At `Interval`, `Dual` and `Sym` a root is what it was, or better: the tangent of a root is right (compare with a finite difference), and an enclosure holds the exact crossing.

C6. **`Proposed` AND NOT `Solved`.** Every reader of that mark (`topo` above all) does the right thing for a root that is now proposed. One row was loosened to accept both: does it still guard something?

C7. **THE KEPT SLACKS** (the cone's ladder and its run through the apex; line × cone) are kept for a reason that their rows state truly.

C8. **`profile`**: both one-line sites state the README's rule, and what they read outside the session box can never become a finished body. Three sweeps were narrowed to the box and three pins removed: what did they guard?

C9. **CLOSED ROWS ARE CLOSED TRULY.** Five are closed and two opened by this diff. For each closed one, is what it reported really gone?

C10. **THE TESTS.** Can each new or changed row go red for the defect that it names? Plant at least: a bracket end moved past a neighbouring root; the closed form put back on one bisected arm; the residual read with the dropped term still dropped; a root's kind swapped.

METHOD.
- **You share this machine** (4 cores, 15 GB) with other agents. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, or a worktree there, detached at the frozen head, with your OWN target directory outside every checkout; the same again for the base. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh`. One large compile at a time, and expect to wait for the slot: read and write probes meanwhile.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running.
- The implementer reports, on this head: the fast sets of geom-core, geom-brep, profile, topo and sweep green at 1e-9, and of the last four at 1e-6 and 1.37e-12; geom-brep's and profile's touched slow families green. None of that is yours to repeat for its own sake. Spend your runs on probes, on base against head, and on what looks wrong.
- Never build with `--all-features` for a slow run. Set `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` to save disk.
- Mark a claim you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, and dispatch nothing.

THE REPORT. Write `review/conic-root-slacks/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-conic-root-slacks-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the rows: reported, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
