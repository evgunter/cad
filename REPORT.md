# Round 6, at b9e0f601f5948878d4aaf02f1ab7c52fcca7e3ab: NOT MERGEABLE, two MAJOR

Read: 33e5f80cfc3 and its row. Main below is the merge base, bc601286bf3. Lines are of the head.
Probes: `crates/sweep/tests/review_dc5.rs`, by the names given.

## MAJOR 1: a crossed body that main refuses is still served (claim 2)

`faces_moved_apart.rs:513`: with no rim shown past its own middle, an unread rim is passed by. But the head
also newly serves moves of a rim that is read `Within`: a leaning cone that closes as the wall goes out.
Main refuses it `CornerSection`.
Body: the block of the PR's row, x 0..4, y -12..12, z -3..30, its thin hole and its leaning
`lofted_cylinder`, and for the far bore a cone with its apex at (9, 0, 21), axis (-1, 0, -0.6), slope 0.4.
The wall x = 4 moves out by 3.4. Main refuses; the head serves and finishes it, 148 of 2730 points wrong.
The cone alone is served right. The same for two more cones. Head at ε 1e-9, 1e-6 and 1.37e-12, main at
1e-9 and 1e-6 (`a_cone_for_the_far_bore`). Of 33 cones that main refuses and the head serves alone, 5 let
the splines pass (`cones`).

## MAJOR 2: right bodies that main serves are refused by the rule (claim 3)

An unread rim need not have moved. A straight hole of splines does not slide, and the straight edges of a
groove are lines, which have no centre, so `offset_derive.rs:1308` says `Unread` of both, and a rim
elsewhere that slid past its middle makes both count.
Body: a block x 0..4, y -8..8, z -4..8, less a straight `lofted_cylinder` along x at y = z = 0, a groove
(a cylinder of radius 1.25 along y about x = 5, z = 2.4, which clears it by 0.15), and a notch of radius 0.3
in the top edge, its axis through (4, -3, 8) along (1, 3, 0). The wall x = 4 moves out by 0.5. Main serves
it right at 1e-9 and 1e-6; the head refuses `MovedFacesUnread` at the three tolerances. With the rule taken
out the head served the two smaller leans right. The same with the groove along z (`lost`).
In a sweep, 20 of 20 such bodies with a groove, and 0 of 20 with a thin round hole there (`kept`).

One mend for both may be to read an open arc's slide, and a line's, off its two corners: the straight one
stood still, and the leaning one slid.

## Met, not of this commit: a notch that all but leaves its edge

Main serves and the head refuses `MovedCornersPass` 13 of 21 such moves (`leaving`), with the rule or
without. Block x 0..4, y -8..8, z 4..8; a notch of radius 0.2, axis through (4, 0, 7.8) along (1, 0, 1), still
0.083 deep after; wall out by 0.4. Main's body agrees with the formula at the points sampled.

## Held

- Claim 1. The 26 bodies of round 5 refuse at the three tolerances. Those with an upright far hole stay
  served crossed, as on main. The row passes at the three, and goes red with the rule taken out.
- Claim 3, by chance draws: 161 moves of the earlier walls and 51 with grooves, every one that main serves is
  served. Of 1742 that main serves in a broader draw, 8 refuse, all `MovedFacesMeet`. Four of them are a
  ball that the wall moved in over; the other four were not checked by hand.
- Claim 4. No sweep met an open arc of a loop, so this was read in a copy of the formula and not in the
  kernel. On a rim as long the way it slides as across, or longer, cut in two or more, no slide past the
  whole rim was read `Within`. On a rim much shorter that way it can be (231 of 6000), so "errs only towards
  refusing" is not so in general. A leaning bore slides along its long way. No body was found.
- Claim 5. Only null scaffolding has no certified curve, by the type's documentation, so no finished body
  reaches that arm. What does reach `Unread` on right bodies is lines: MAJOR 2.
- The PR's rows in the offset and draft modules: 139 passed.

Not run: Interval, `sweep --test all`, the doors that move many charts at once, and all 171 moves of round 5
(the time limit stopped the draw at 161).

# Round 5, at 5f91998e9c30a40c641e4a7a25d37243bed86aa0: NOT MERGEABLE, one MAJOR

Round 4's MAJOR is mended. The spline skip is mended for a round hole that slides past a spline, and not
for a spline that slides past a round hole.

## MAJOR: a leaning hole of splines that passes another hole is not seen to slide, so the move is served crossed where main refuses

`crates/topo/src/faces_moved_apart.rs:414` (`slid`) asks `offset_derive.rs:1231` (`centre_moved`) how far a
rim moved. The rim of a spline hole is open spline arcs, before and after. `centre_moved` reads an open
spline arc only where the new curve is periodic (`:1256`), and else says zero (`:1273`): "no centre" comes
back as "did not move". So the rim is never in `slid`, `passed_by` holds (`:185`), and the pair is skipped
at `:191`. The set printed for such a move is `slid {}`, at every distance.

Where the spline hole is the only thing that moves, main serves the same crossed body (96 of 96 moves by
size, lean and turn), so that alone is no loss. But the head now lays cuts again, so another hole in the
same wall decides it. Body: a block x 0..4, y -80..80, z -12..12, less
- a round hole of radius 0.1 along x at y = z = 0,
- `lofted_cylinder` (radius 1) leaning to it in y by 0.5 per x, its rim clear of the first hole's,
- a round hole of radius 0.2 at y = 6, z = 0 leaning in y by 0.5 per x, far from both.

The wall x = 4 moves out by `replace_faces_offset` until the spline hole's mouth is past the first hole's.
Main (34abbac7239) refuses `CornerSection`, on the far hole's seam. The head lays that seam again and serves
a body that finishes, with the two holes crossed: 111 of 2731 sampled points wrong. The same for
26 of 26 such bodies whose far hole the head serves: far leans 0.5 to 5, radii 0.2 and 0.8, the spline leaning
0.5 or 1. The far hole alone: main refuses, the head serves it right.
Probe: `a_cut_laid_beside_splines_that_pass` in `crates/sweep/tests/review_dc5.rs`.

What would mend it: a changed rim whose slide cannot be read counts as slid. To keep what main serves, that
can hold only where a cut was laid again.

## Held

- The five leaning bores: `MovedFacesMeet`, at ε 1e-9, 1e-6 and 1.37e-12. All 20 sizes refuse. The round
  bore past a spline hole refuses `MovedFacesUnread` at the three tolerances.
- No other way past the check was found by reading. The public offset doors end in `adopt_moved`
  (`replace_face.rs:2822`), called at `replace_face.rs:3430`, `cuts.rs:1290`, `offset_axial.rs:1203`,
  `offset_together.rs:553` and `offset_general.rs:130`, with `Then::Done`. `Then::CutsAreLaid` is only the
  inner move at `cuts.rs:1238`, whose outer one asks. `Then::Shell` is only `shell.rs:2303,2310,2324`.
  A draft asks `faces_stand_apart` before its finish (`draft.rs:1164`).
- The spline pocket sunk through a spline hole stays served, as on main.
- Nothing lost. Beside main: random walls with one to three cuts, two seeds, 171 moves that main serves
  right are all served right (and 20 that it refuses), and a round post with two radial holes, 20 of 20,
  where 14 crossed bodies that main serves are now refused.
  Beside round 4's head: the named, overtaking, facing, conic and splined sweeps answer the same; passing
  and sliding ran other numbers of cases and show no wrong body.
- `MovedFacesUnread` came up in the sweeps only where main refuses, or where the move was served raw and no
  finish took it.
- The PR's rows (`an_offset_past*`, `draft_*`): 128 passed.

Not run: mutants (the lane's), `sweep --test all`, Interval, and the main comparison at the other two
tolerances. The MAJOR was run at ε 1e-9 only. Sweeps of the round post stopped at their time limit.

# Review of PR 11527 at 0e1eb527dd4 (merge base b5f270cd568)

**Verdict: NOT-MERGEABLE-AS-IS.** I found no wrong body. But the plainest case the PR is for, a round hole bored straight into a wall, is refused at small angles, up to 2 degrees with the pivot at the hole's own height. 2 degrees is the viewer's default. A lone pocket whose rim slides past its own width is refused too. Both refusals say something false, and both fail at both scalars.

Probes: `crates/sweep/tests/review_draft_curved_probes.rs`, binary `review_dc`, on `newverbs/review-draft-curved-probes`. All ran at opt-level 1.

## Findings

**MAJOR 1. A small draft of a holed wall is refused, where a larger one is served. DEMONSTRATED** (`review_plain_f64`, `review_plain_interval`, `review_small_f64`).
`topo/src/replace_face.rs`: `moved_region` (6125), `inside_its_reading` (6444).
Block 4 x 3 x 2, level bore square to the wall at height 1. Refused / first served angle (steps 0.25, 0.5, 1, 1.5, 2, 2.5, 3 degrees):

| bore radius | pivot at the axis | 0.3 above | 1.0 above |
|---|---|---|---|
| 0.25 | to 2 / 2.5 | to 0.5 / 1 | to 0.25 / 0.5 |
| 0.5 | to 2 / 2.5 | to 1 / 1.5 | to 0.5 / 1 |

- The same at f64 at 1e-9 and 1e-6, and at Interval at 1e-9. Bosses do the same.
- Cause, by trace: the old circle's cover is tight and the new ellipse's is about 7% loose (radius 0.15 reads 0.1606). The ball grows by twice the slide only, so a small slide leaves the new edge's cover outside it. `region_widths` widens only for an in-band section, not for this refusal.
- The refusal says the edge "moves farther than its curve was looked for". It moved less. It then advises drafting before the hole is made.
- It also breaks the other lever: a refusal that says "use an angle nearer to zero" can lead into this one (fuzz seed 2, case 120).
- Rate in my fuzz at f64: 84 refusals beside 1345 served.
- The author's rows miss it: their pivots and angles all give a large enough slide.

**MAJOR 2. A rim that slides past its own width is built with one half reversed, and the sound draft is refused. DEMONSTRATED** (`review_lone_f64`, `review_lone_interval`, `review_crossing_f64`).
`topo/src/offset_derive.rs:940` `running_with` (unchanged code, newly reached this way).
- One blind pocket alone in the wall: 48 of 162 drafts refused at f64 (1e-9 and 1.37e-12), 47 at Interval. Example: lean 0.6, radius 0.06, 8 degrees, pivot 1 below.
- Cause: the new half-ellipse takes its sense where it passes nearest the old half's middle. Once the rim has slid past its own half-width, that point is on the other half, so both halves cover one half. The trace shows 41 pairs of a rim's two halves meeting on the wall.
- The refusals say "face 4v1 runs into face 10v1" (its own pocket) or `SweptPast`. Neither is true.
- A hole bored straight in does it as well: radius 0.06, height 1, -14 degrees is refused at f64 and served at Interval. By arithmetic it starts near `h tan(a) sin(a) > r`, so a small hole far from the pivot meets it at ordinary angles.
- No wrong body came of it: `curved_edges_stand_apart` or the finishing gate always caught it.

**MINOR 3. `not_finished` names a wall that is not at fault. DEMONSTRATED** (fuzz seed 2 case 401 at 1e-6; Interval seed 5 case 79). `draft.rs:1080`: with two drafted walls on one ball, the pole refusal names the first drafted wall found round the ball. That wall alone is served; the other alone refuses.

**MINOR 4. A wall's rim that crosses a ball's seam is reported as two walls running into each other. DEMONSTRATED** (seed 2 cases 37, 177). The edges that meet are the rim and the sphere's own meridian, on the sphere. The text says "face 5v1 runs into face 4v1", two walls that only share their corner edge. The limit is real; the sentence is false.

**MINOR 5. Tangent neighbours are recognised only at tangency. DEMONSTRATED** (`review_near_a_fillet`, 1e-9). A round off tangent by 1e-9 or less says `NeighbourTangent`. From 1e-7 to 1e-5 it says the wall "no longer crosses" the round, at 2, -2 and 0.01 degrees alike, from a graze of sine 7e-8 to 7e-6. "Nearer to zero" does not help.

**MINOR 6. Two documents still say what was true before. By inspection.** `docs/GUIDE.md:1645` ("The walls are planes among planes. A curved wall, or a curved neighbour, refuses") and `crates/pncad-py/pncad.pyi:2724` ("a curved wall or neighbour").

**MINOR 7. Three new decisions have no row that can fail. DEMONSTRATED.** See claim 9.

**MINOR 8. `faces_stand_apart` refuses some sound drafts, and names no drafted wall. DEMONSTRATED** (seed 2 case 187 at 1e-6; four such refusals in the f64 fuzz at 1e-6 and 1.37e-12: conical holes, a channel, an edge hole). In case 187 it cannot certify the undrafted face 2v1 against the cone it already met, and offers "no way through yet". Without the pair reading the same draft is served, and agrees with the formula.

**NOTES**
- A hole in an upright edge is refused as `SweptPast` or `Corner` when the corner edge passes the cylinder's seam line. True of the edges, though the solid is sound. The page does not say so. DEMONSTRATED.
- At Interval some moved poses refuse as `Undecided` or `Restate` (6 `Restate` in 140 cases), mostly at scale 30. Not triaged.
- The *Not yet* table leaves out torus and spline neighbours at Interval, which the PR body states. By inspection.
- `work/demos/the-heatsink-tapers-its-fins-with-a-draft.md:19` cites `NeighbourNotPlanar`, which is gone. By inspection.

## Claims

1. **No wrong body: held** in what I ran. 1345 served drafts at f64 (1e-9 twice, 1e-6, 1.37e-12) and 82 at Interval (1e-9) agree with a CSG formula at sampled points. The checks for surviving keys, panics and an untouched input raised nothing. I checked volumes only through the author's rows.
2. **Bad rims never accepted: held.** Within 1e-8 degrees of three thresholds at both scalars, over an apex, with two walls on a bore, and with pockets that cross ahead of the wall. All past the threshold were refused.
3. **No false refusal: broken.** MAJOR 1, MAJOR 2, MINOR 8. `not_finished` names the wrong wall (MINOR 3); I did not see it hide a defect. In `faces_stand_apart`, plane against curved gives the false refusals; curved against curved gave none.
4. **Closed-form roots: held.** 6000 poses, 23,990 roots asked at Interval, 0 wrong, at each ε. 10,504 were read as the whole line, which is safe.
5. **`moved_region`: the reason given is wrong, the outcome held.** A larger ball makes `inside_its_reading` accept more, not less. But in the shell, offset, mitre and join rows all 606 plane readings gave the same slide as before, and undoing the change failed none of the 661 that pass. The dumbbell and mitre rows I judged by reading: not loosened, though the mitre row at 1e-6 takes any `ShellError::Face`.
6. **Planes alone: held**, by reading and by `draft_plane_walls` and `draft_fuzz`. Not compared bit for bit with main.
7. **Refusals true and useful: broken.** MAJOR 1 and 2, MINOR 3, 4 and 5.
8. **Documents: broken** (MINOR 6). The viewer read right; I did not run it.
9. **Tests can fail: partly.** Rows that caught each mutant:

| mutant | caught by |
|---|---|
| wrong root, circle / conic; no closed form | 2 / 3; 3 Interval rows |
| old slide reading; pole arm; passes arm | 1; 1; 1 |
| `sections` / `held` skip the forward reading | 2 / 1 |
| no curved face pairs at all | 1 |
| tangent neighbours not read | 1 |
| **no `curved_edges_stand_apart`** | **none** |
| **no curved-against-curved pairs** | **none** |
| **no "rest of the turn" reading in `keeps_forward`** | **none** |

The last two changed no verdict in 420 fuzz cases either. Without the first, the gate still refuses, in worse words.

**The sliver test** fails at Interval and passes at f64 on **both main and the head**, at 1e-9, 1e-12, 1.37e-12 and 1e-6, with the same margins, while its fixture is built. It is not this PR's.

## Scores

- **Structure 3/5.** The offset steps are reused well; the refusal naming and one edge reading are second copies.
- **Test quality 3/5.** Good closed forms, but no small angle, no small rim, and three decisions untested.
- **Honesty of docs 3/5.** The limits are stated with care; two live documents and several refusals are false.

## Style (questions exercised: Q1 to Q7)

*Matter most:*
- **Q1, sure.** `draft.rs:2347` `curved_edges_stand_apart` is nearly `replace_face.rs:6482` `moved_edges_apart`: the same loop, dedup set, `apart` and `meet_off_joints` calls, and the same "undecided waits" rule. Two homes for one rule will drift.
- **Q1/Q7, sure.** The pair in a refusal is chosen by `named` (1447), `named_at_a_contact` (1467), `pair_at` (1970), `named_at` (1983), `passed_at` (2128), `wall_beside` (1086) and `passed_by` (2498), each with its own fallback. MINOR 3 and 4 both come from here.
- **Q5, sure.** `draft.rs:2023` turns `OffItsReading` into "it moves farther than its curve was looked for". The check compares a loose cover with a guessed ball, and does not measure how far anything moved.

*Others:*
- **Q1, likely.** `keeps_forward` (1940) and `runs_forward` (2108) repeat `corners_in_order` (`replace_face.rs:6198`).
- **Q7, likely.** `NeighbourLimit::Method(&'static str)` flattens several typed causes into prose, so no caller can match on them.
- **Q2, likely.** The comment on `moved_region` calls the radius a hit-rate heuristic. The PR now relies on it for a rotation, where it misses often.
- **Q3, sure.** The `keeps_forward` "rest of the turn" loop looks like a case that cannot arise; nothing shows otherwise.
- **Q4, sure.** The stale sentences of MINOR 6 cite the premise that this PR removed.
- **Q6, unsure.** The curved-pair reading is disclosed as the least sure part, with no row to hold it.
- **Q7, unsure.** `draft.rs` is about 2650 lines, and its header carries the proof as a list.

**Class:** one reading is taken from a nearby guess (a ball, a nearest point) that suited small parallel moves, and a turned wall breaks the guess. Other steps shared with the offset may hold the same assumption.

## What I ran, and did not

- **Ran:** the above; the draft rows under 13 mutants at 1e-9 (`ring_shaped` and `draft_fuzz` under the three uncaught ones only).
- **Two spiric-cut rows failed** in my opt-1 build of `sweep`'s `all`. By reading they use no draft or offset. I did not compare them with main.
- **Interval at 1.37e-12:** the fuzz stopped in my own fixture's placement, so only the closed roots ran there.
- **Not run:** `a_spline_walled_hole_...` (read only), the viewer, Python, the document rows, clippy and the full gate. The PR is a draft, so CI has not run its jobs.
- `replace_face.rs` and `offset_derive.rs` were read in the changed and shared parts, not in full.
- My branch fails `every_suite_file_is_aggregated`, because its probe file is not in `all.rs`. That is my doing.
- I did not learn which model wrote the code.
