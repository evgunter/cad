(ONEROUND orchestrator) You are the REVIEWER of `oneround/balls-parallel-radius` in `evgunter/cad`, draft PR 12488: where the rim of a hole lies on a ball's chart is read off the rim's own point, where main reads it off the rim's height. A single FULL review. Review the FROZEN head `24f9dca2709` (resolve it to its full sha first) and nothing later, against its base `b35ef81c4870fe1203b23a3114346ea28cbb8584` on main.

**What a mistake here costs.** Every circle about a ball's or a spheroid's axis, so nearly every round hole in one and every spherical cap, takes its image in the chart and the certificate of that image from this code. A bound that reads too small certifies an image that stands off its edge, and nothing says so. One that reads too large refuses an ordinary body, which main does for a 10 cm hole in a 1 m ball whose rim is half an ε out.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body, and each row under `work/` that the diff touches.
- `crates/geom-brep/src/pcurve_cache.rs`: `PoledChart`, the sphere parallel's arms of `derive_class_zero` and `incidence`, `class_circle`, `constant_and_pair`, and what `EnvelopeStatement` and `EnvelopeTerm` promise; then the two new row files.
- `crates/geom-core/README.md`, "Float rounding", and how an admission family is read (`admission_family_rows`).

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE BOUND HOLDS THE TRUE GAP.** For every circle and every ball or spheroid, the envelope's total is at least the largest distance between the edge and its image over the span. Hold it against your own sampling at 60 digits: radii from 1 mm to the box, rims from the equator to the pole, centres off the axis, circles tilted by up to what the class admits, off the surface either way by much more than ε as well as by less, arcs as well as whole turns, both windings, and spheroids from very flat to very tall. On a spheroid the image is the squashed point brought along its direction: is the gap in the world at most what is charged, where squashing makes a distance shorter as well as longer?

C2. **AND IS NOT MUCH LARGER.** What does it read for a rim within ε of its surface, at worst, over the same draws? Is any refused that main accepted? Draw them on purpose: on main and here, the same poses, both ways.

C3. **THE CRITICAL PLACES.** Draw each on purpose and say what each answers: a still circle at the pole, in the band's gap about it, and one whose winding is decided but which is barely past it; its centre past the pole; a still circle on the axis at the ball's centre, or near it, where the point's distance from the centre is zero and the formula divides by it; a rim at the equator, where the height is zero; a circle that is no parallel of this surface at all.

C4. **THE CORNERS AGREE.** An edge's image, the chart's inverse at its ends and its neighbour's image at a shared corner now read one latitude. Say whether any reader still takes a parallel's latitude or radius off a height (the author names three `asin`s that stay, and a search that cannot match an `atan`). Look for one written with a square root: `√(R² − h²)`, `(1 − x)(1 + x)`.

C5. **OVER A BOX AND AT A DUAL.** The same arms at `Interval` over a real parameter box, a pole inside it included, and the image's tangent at a dual, near the pole and at it. `atan2` and the quotient by the point's distance each have a place where they are bad.

C6. **THE CHARGE MAY GO.** Its family reads at most 14 of the floor's 32 u·D, by the author's rows. Is the family the whole chain, from the stored circle and ball to the margin, over every frame and centre that the door admits? Is the harness's reading (`lo: value.min(hi)`) one that can go red?

C7. **NOTHING ELSE MOVED.** "No other row was restated." One existing row lost its pin at the least ε and one its doc; read both. A body that main builds and this refuses, or that builds with another image, is a finding.

C8. **THE ROWS CAN GO RED.** Plant at least: the height's `asin` put back; the lift dropped; the squash dropped or applied twice; a still circle imaged at its own direction; the sign of the gap. Say which row caught each.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Another reviewer works on this machine beside you (4 cores, 15 GB of memory, 35 GB of free disk between you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, build it with `-j 2`, one crate at a time, and not beside another large build. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at two hours or less, most of it on C1 to C4. The author ran the three crates' fast sets at three ε and runs the slow rows that name a ball, a sphere or a pole; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/balls-parallel/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-balls-parallel-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the rows that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
