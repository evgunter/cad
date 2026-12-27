(ONEROUND orchestrator) You are the REVIEWER of `oneround/crossing-lines-gap` in `evgunter/cad`, draft PR 11767: the gap of two crossing lines, and how a ray passes a line edge, are read without a quotient that rounding grows in. A FULL review. Review the FROZEN head `f352de6e31` and nothing later, against `origin/main` at its merge base (`git diff origin/main...f352de6e31`).

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11767`, `gh api repos/evgunter/cad/issues/11767/comments`), and each row under `work/` that the diff touches.
- `crates/geom-core/README.md`, "Float rounding". At `f64` nothing holds, combines or decides a rounding bound: a chain is short enough for the admission floor (`32·u·D`), or it is re-posed.
- `UnitVec3::cross`; `Reach::common_perpendicular` with `CylinderCylinderPose::decide`; `census::{RayPass, line_passes}`; `census::point::Skew`; `solid_contain::edge_meets` with `edge_gap.rs` and `Waiting`; each before and after.

THE CHANGE, SHORTLY. ε is the tolerance: a distance under ε reads zero, one over Kε (today 10ε) reads apart, between them the reading refuses. The plain cross of two nearly equal unit directions cancels, so a normal made from it is off by a roundoff over the sine. The unit reads the cross as `(u + v) × (v − u) / 2`, which cancels nothing. The ray's questions (does the line come closest ahead of my start, and inside the edge?) were places along the lines, and are now distances off the other line. Two hand charges of rounding go.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **The normal and the sine are good to a few roundoffs at any angle**, at `f64` and at every scalar built on it. Check the unit directions as they are stored (their lengths are off one by a rounding), signed zeros, antiparallel directions as well as parallel ones, and the branch on `T::WITNESS` for each scalar that the code instantiates: what a `Dual`'s tangent is, and that a symbolic form is what it was.

C2. **No pose of two cylinders gets a wrong side, and none that main answers rightly is refused**, by an exact oracle of your OWN and not `exact_pass`: radii within a few ε of each threshold, sines from 1 to the least admitted, 1e-9, 1e-6 and `test_utils::least_eps()`, both signs of the angle, axes stored at far origins. The body says that main decides poses that this refuses, and that all but four are in band by the exact reading.

C3. **The foot.** It is no better than before, while the gap beside it now is. Find a reader that acts on both and can be told two things of one pose: the ruled side's discriminant and slope, the nodes, the touch, the bisector's ellipses, the pair ball. Go up to whole Booleans of near-parallel rods and holes for a sample.

C4. **The ray: a point's place against a solid is never wrong, and is answered wherever main answers it.** This is the claim that matters most, since a wrong one says nothing.
  - The start: `edge_meets` used to set the ray aside where the start straddled the passage and the gap was within the band. Follow what does that now, for an edge met whose lines come closest within the band of the ray's start.
  - `Met` carried a span along the ray, and carries one place now, which moves by the rounding over the sine. The argument is that whatever else the ray meets over that distance is in band of the edge. Attack it: a face crossing, another edge and a vertex near that place, and the order that the count reads them in.
  - The ends that now wait: 20 to 50 of some 28,000 passes a line. What becomes of a point whose every aim has one? Count points with no answer, on main and on the head, over bodies with near-parallel aims and edges as well as over random ones.
  - The reach `top`: any point of a line now says where it runs, and `far` is one of them. What was the ray's far end asked for before, and is it still?

C5. **Over a box** (`Interval`, and a box over a dimension) no reading is wider than main's, or a body's certificate is not lost by it. A lost enclosure is not the same as a wrong one: say which you see.

C6. **`Skew`** answers what it did, or better: its touch point, its `kappa`, and its refusals, near parallel above all.

C7. **The README's sentence** on how a family is held (by the enclosure, "or of its exact value where the reading turns on a stored direction's last bits") is true of the two families that use it, and opens no way round the rule for others.

C8. **What went**: `decide_past_between` with its rows, 253 lines of `near_parallel_rows.rs`, 172 of `segment_fuzz.rs`. What did each guard, and does something still guard it? The poses of `a_box_is_not_read_past_a_corner_that_stops_a_member` were changed: was the old pose's new answer right, and does the row still say what its name says?

C9. **The sweep for siblings** reads one line at a time. Search in another shape for a normal that is a cross of two directions over its length, or a sine read as `1 − cos²`, and list what you find. Which of them decide something near parallel?

C10. **The rows can go red.** Plant at least: the plain cross put back in each reader; an end of the edge read against the wrong side; the start's reading dropped; `off_ray` and `off_line` exchanged; the gap read from one pair of points only.

METHOD.
- **You share this machine** (4 cores, 15 GB, about 44 GB of disk free) with other agents. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout; the same again for main. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running.
- The implementer reports the fast sets of geom-core, geom-brep and topo green at 1e-9 before the last merge of main, with three reds at the other two ε that main has too. The fast sets on this head and the slow rows are running on their machine, and are not in yet. Run whatever helps you judge a claim, theirs included. Spend most on probes, and on main against head.
- Never build with `--all-features` for a slow run.
- Mark a claim that you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/crossing-lines-gap/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-crossing-lines-gap-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the brief `briefs/crossing-lines-gap.md` (branch `oneround/briefs`): reported, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
