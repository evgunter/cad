A straight edge that touches a cone at a slant, and ends a few millimetres past the touch while still within the tolerance ε of the cone, now has that touch counted as its end's meeting with the cone. Until now the touch was read as lying inside the edge, and the end got no meeting and no refusal.

The kernel gives a meeting to an edge's end when the edge's *run* from the meeting to that end, the stretch of the edge's own line between the two, stays within ε of the surface. PR 10260 reads a line's run on a plane, a cylinder and a sphere from a closed form. A cone had no such reading, so the kernel fell back on the straight distance between meeting and end, which is long for a shallow touch. This PR gives the cone its closed form.

**No Boolean's result is known to move.** The fast rows of topo and sweep that name a cone, frustum, taper, draft or apex (443) were run with a trace on the new reading. It answers 915 runs there, and every one is off the cone, where it had no reading before. Some of those bodies build (`a_rod_unions_with_a_frustum_on_its_cap`), and all 443 rows pass. No run is on the cone, which is the case this PR is for, so the change shows at `curve_face::pose` and `cross` alone, as PR 10260's did.

## What changed

- **A cone is one more surface in the one list** (`curve_face::carrier_distance::ConvexLine`, arm `ConeLine`). On one nappe (one of the two halves that meet at the apex) the signed distance from the cone is convex along a line. So over a run it is greatest at an end and least at one point, in closed form.
- **A run across the apex is split** where the line crosses the plane through the apex square to the axis. The crossing is read, and each side of it. Nothing is refused for standing at the apex, and no side is asked which nappe it is on.
- **Which of the two readings is taken is a choice, not a decision** (`curve_face_end_run_apex`, ledger row F63 in `docs/predicate-dimension-audit.md`). The split reads any run, so nothing rests on the choice and it stays off the log.
- **One reading of a convex distance** (`Stretch`) serves the cylinder, the sphere and the cone. It takes the place of the cylinder's own case for a line parallel to its axis: a line with no nearest point stands nowhere under its tangent at either end.
- **`ends_agree` checks a line's end on a cone**, as it does on a cylinder. An end given a meeting whose vertex is decided off the cone is refused as a contradiction. It went unchecked before.

## What it moves

- **Spans on a cone:** about 56,000 drawn at each of ε 1e-6, 1e-9 and 1e-12, against `5e5f577be0`. `cross` refuses none that it answered, and answers 1,306 that it refused. Most other changes are an inside meeting that becomes an end's.
- **Line/cylinder and line/sphere:** nothing. 240,000 of the draws of PR 10260's review read alike in all four readings. A random draw is seldom exactly parallel to the axis, so that case rests on its own row.
- **Bodies:** 168 cone/block pairs near a tangent, 1,008 ops at each of ε 1e-9 and 1e-6: no answer moves. None of these poses builds with or without this change, so they show only that the refusals stay.

## Checked against 50-digit arithmetic

- 45,000 runs, a third at each ε, many of them at or beside the apex: none is read wrongly.
- 60,000 runs of 100 m along lines within 1e-6 rad of the cone's own angle, either side, where rounding decides whether a least point exists: none is read wrongly.

Both counts allow for rounding at a band's edge: 0.01 ε in the first and 0.05 ε in the second.

## What it leaves

- **A circle's, an ellipse's or a spline's run on a cone** is still unread. Filed as `work/oneround/a-conics-run-on-a-cone-is-read-by-its-chord-alone`.

## Tests

- `curve_face::cone_run_rows` (new, 8 rows): touches beside an end, dips, runs through and beside the apex, lines about as steep as the cone, the same at `Interval`, and an end's vertex off the cone.
- `a_line_touching_a_cone_is_not_read_as_staying_on_it` held the piece walk's reading of a cone, which no line reaches now. It holds the same of a circle, as `a_circle_touching_a_cone_is_not_read_as_staying_on_it`.
- `line_run_rows::a_run_parallel_to_the_axis_reads_its_one_distance` encloses its direction more widely: to a milliradian, the tangent now decides what the drift left open.

**Mutants** (at ε 1e-9 and 1e-12, over the line-run, cone-run, end-rule, pose, slack-end and span rows), each red:

| Mutant | Rows red |
|---|---|
| a line on a cone has no reading | 5 |
| the cone's least point not read | 1 |
| that point not held to the run | 3 |
| the least over the whole line not read | 1 |
| the crossing of the apex's plane not read | 2 |
| the side before the crossing not read | 1 |
| the side after it not read | 1 |
| the line taken to climb the wrong way | 2 |
| the ends always taken to share a nappe | 2 |
| the ends never taken to | 1 |
| a tangent's fall not read | 1 |
| no tangent from the root | 2 |
| no tangent from the end | 2 |
| a run too short to fall not read as such | 2 |
| the side of the nearest approach never settles a gap | 2 |
| a line with no nearest point not told apart | 6 |
| the cylinder's least point not read | 4 |
| an end's point on a cone not read | 1 |

## What ran

**On `d5969f1bb8`**, which is the head but for two lines in a tracker file:

- geom-brep's fast set at ε 1e-9 and at 1e-12: 3,457 of 3,457 each;
- the 443 cone rows of topo and sweep at ε 1e-9, all green, with the trace added;
- the eight mutants that touch the split, the whole-line least and an end's point. The other ten ran on earlier text of this branch;
- the 105,000 runs read again: the same as those checked against 50-digit arithmetic;
- clippy with all targets and features and `-D warnings` on geom-brep, topo and sweep; every gate, with `GATE_BASE` at main `4bfd9e8e6d`; the workspace doc pass; `work.py lint`.

**On earlier text of this branch:** the cone, line and end-rule rows at ε 1e-6, and the comparisons with `5e5f577be0`.

**Not run:** the slow sets, the rest of topo's and sweep's fast sets, and editor-core.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs4rQs38RtdfaieDGSP
