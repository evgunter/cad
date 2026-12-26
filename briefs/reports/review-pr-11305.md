REVIEW OF PR 11305
Frozen head 20b342b370, merge base 188a3a73f5. Rows and probes: branch `scalar/review-a-joined-pair-that-only-touches` at bdf59131c7. It is a probe branch, not to be merged whole: it adds a second sweep test target.

**Verdict: APPROVE-WITH-FIXES.** I found no pair wrongly read as sharing no area. No silent wrong answer turned up in 2,000-odd unions and 120 real seats.

## Findings

**1. MINOR (new here, sure, run). A line contact that runs along a strut or a seam is read definitely wrong at its end.**
- Where: `census.rs:3270-3305` (the line branch of `in_overlap_closure`), through `some_sector` (`:2889`) and `Pairs::holds`.
- A cylinder wall that keeps its seam passes the seam's end twice, so its cone is [rim, seam] and [seam, rim]. The line along the seam is strictly inside neither, so the answer is `Some(false)`: "the overlap does not reach this touch". It does reach it.
- Row: `rv_a_line_contact_along_a_seam_reaches_the_seams_end`. A `seamed_drum` stands against a slab side, tangent along the seam: `Some(false)` in both orders with nothing pushed. Turned one radian, so the contact is off the seam: `Some(true)`, which is right.
- By reading, main answered `Unbuilt` here (two passes), so `CensusUndecidable`. An honest refusal has become a wrong definite reading.
- It is loud: `Declared::confine` lets the lane's finding stand. The user is told of an unrecorded contact that the pair on record does answer for.
- The same face at the seam's midpoint reads `Cone::Full` (`Halves::Both`), so the two readings of one seam disagree.
- `corners_meet` is not affected: a corner has width, and it shares one side of the strut or the other.
- Not shown: the whole path from a public door to that finding. The fixture is `cfg(test)`. DESIGN `[topology]` says a wall keeps the cuts its author wrote.

**2. MINOR (not this PR's change, sure, run). The `OnEdge` case the body discloses IS reachable through public doors, and needs a row.**
- Row: `rv_two_edges_of_one_face_that_kiss`. Two discs of radius 0.5 and height 1 touch at the origin and are joined by a plate, in two union orders. Both build one solid of 6 faces, with **no vertex at the kiss**, 3 records, and `validate_pseudomanifold` = `Ok`.
- A wedge foot is then set on top with its corner at the kiss, as an assembly:

| build order | foot over left disc | foot over right disc |
|---|---|---|
| plate second | no `VertexOnEdge` | 2 spurious `VertexOnEdge` |
| plate last | 2 spurious `VertexOnEdge` | no `VertexOnEdge` |

- The truth is none on either side: the seat holds the corner both times. The answer turns on which arc `contain` meets first.
- The `OnEdge` arm is not in the diff, so main should answer the same (read, not run on main).
- The op itself is right: union with the foot gives one volume and one surface area for both sides.
- I could not reach the accepting side (a touch absorbed that should be a finding). The body for it, a block less two tangent round holes, refuses `CarryRefused`.
- It cannot give a wrong "no area", by reading: `arc_interiors_meet` cuts every edge at its meetings and places the pieces' midpoints, so the kiss is never the only witness.
- **Band: P3**, loud and rare. `tangent_sectors` (`census.rs:14232`) already reads "held inside two edges (a pinch)", so the reading to share exists.

**3. MINOR (sure, run). The `passes.len() == 1 ||` guard in `some_sector` (`:2905`) is unpinned.**
- With the one-ray filter applied always, all 171 rows I ran stay green (`census::tests`, `census::arc_interiors`, `lone_vertex_rows`).
- What it decides: a face that passes the point once, out and back along one edge that is no wrap tip. With the guard that is unread; without it, `Ok(true)`. The loss is on the loud side. Pin it or say why not.

**4. NIT (sure, read).** `Cone::Passes`' doc (`:2855`) says "never one at a time", and `shared_middles` (`:10957`) takes them one at a time. That use is sound (claim 7), but the sentence is false as written.

**5. NIT (sure, read).** `InteriorsUnread::Unbuilt`'s doc (`:18577`) is not re-wrapped: 104 columns.

**6. NIT (sure, read).** The PR body still says "Not finished" under Verification and *running* for the last mutant.

## Your three questions on the body

1. **"Both can now only learn an exact answer."** True of areas. Not of a line contact along a strut or seam (finding 1), where the answer is definite and wrong. `overlap_holds` is asked of aligned pairs, which meet over an area, so it does not reach that. `rest_witness` only proposes directions, and `shares_a_point_along` certifies a point in both faces.
2. **The `OnEdge` disclosure:** finding 2.
3. **The scenes:** below. The refusal by `TouchingBoundary` is gone at this head.

## Claims

1. **The rule: held.** My oracle works from the angles alone: 1 to 5 stretches, struts, notches and pieces from 30 zeros wide, ends tied exactly or by a hair, shuffled pairings, both orders, both facings. 5,000 pairs asked in both orders gave 10,000 answers: 332 none, 9,668 some, 0 unread, **0 wrong**. An earlier 20,000-pair run printed 3 wrong lines; all 3 were impossible shapes from my generator (stretches out of order), since fixed. Its bias: pairs that share nothing are only 3% of the answers.
2. **Monotone questions: held** for `corners_meet` through both levels, by argument: every sector read holds the true one, so one certified `false` is sound whichever end gave it. `holds` is monotone too, but asking it of each sector misses the ray between two of them (finding 1).
3. **Leaving and arriving along one direction: held.** By the same argument an undecided end cannot turn into "none"; only a certified `false` on a larger sector can. Tangent arcs were run end to end in the round scenes (bent post sides, discs tangent to the rim at the pinch). Two arcs of slightly different radius were not built as such.
4. **Copies under two `PointKey`s: not settled.** By reading, `corners` then holds one key's passes only. `planar_interiors_meet` probes each face's own vertices, so a miss needs both faces doubled at the point; that is so on main too. No op result I built showed it: posts and notches added one at a time to one pinch all read right.
5. **Passed twice because of the surface: partly settled.** Cylinder seam end: `Unbuilt` before; now right for areas and wrong for a line along the seam. Torus meeting point: four struts, which by reading gives the full turn less four rays. Cone apex and one-lune pole: a single pass, unchanged. Only the cylinder was run.
6. **Every asker.** `confine` asks whether the *point* is in the overlap's closure, not which sector the touch is in. So a seat over one pass answers for a touch at another pass of the same point, as at any other corner. By reading that is consistent; I did not build your two-sector body. In the run scenes, no op accepted a real seat.
7. **`shared_middles`: held.** It only proposes. A strut gives a zero chord, which `UnitVec3::chord` poisons, and `place` should then drop it (read).
8. **Escalations: held.** A cause is pushed where the question stays unread. The line branch still pushes the causes of sectors that another one settles, but `confine` drops that record when the answer is definite.
9. **Rows: held, except the guard in finding 3.** Mutants, behind an env switch, never committed:

| mutant | rows red |
|---|---|
| each pass by itself | 2 |
| first arriving edge alone | 4 |
| last arriving edge alone | 3 |
| one-ray filter dropped | 1 (the strut) |
| **one-ray filter always** | **0** |
| `any` for `all` | 3 |
| unread counts as shared; as not | both red |
| first start that shares none answers | 4 |
| facing not mirrored | 11 |
| point passed twice unread (old behaviour) | 5 |
| first corner only | 5 |
| escalation reported beside an answer | 1 (the sliver) |

## Scenes

`rv_pinches`, my own scenes. A block has 1 to 3 posts or notches with their tips on its rim, a slab at any angle about that point, sometimes a piece hanging beneath, and a bar that joins them. Volume **and** surface area are held against a plane oracle apart from the kernel. 10 runs of 60 scenes, 4 random orders each; 94 scenes were skipped because their outline was not simple or a fixture cut refused.

| | orders | right | refused | wrong |
|---|---|---|---|---|
| unions, straight, ε 1e-9 (2 seeds) | 480 | 478 | 2 | 0 |
| unions, straight, 1e-6 and 1.37e-12 | 480 | 480 | 0 | 0 |
| unions, round, ε 1e-9 (4 seeds) | 688 | 672 | 16 | 0 |
| unions, round, 1e-6 and 1.37e-12 | 376 | 359 | 17 | 0 |

- No union refused `JoinedRestUnread`.
- **The dangerous side:** 120 assemblies whose slab truly rests on the block, then joined by the bar. All 120 refused (`TouchesItself`, `CarryRefused` or `VertexReadTwice`).
- Assemblies that share no area: 157 built right, 84 refused, 1 mismatch. That one (seed 2, scene 2, round) has 7.9e-4 too much area, and my own operand is invalid: the post's arc rises 5e-6 over the rim into the slab. The old behaviour gives the same number.
- Against the old behaviour (the "unread" mutant, same head) on two seeds: 24 union orders and 20 assemblies went from `JoinedRestUnread` to built right. Two further assemblies went from it to `ResultInvalid` (an unrecorded `EdgeEdgeOverlap`): still refused, by another name. No order that built before is refused now.
- `ClassificationInvariant` (round, seed 4, scene 4, order [4, 2, 3, 0, 1]) and `NonManifoldResult` (round, seed 3, scene 55) are the same under that mutant, so not this PR's. The first reads as a kernel fault on plain solids and may want a row of its own.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 through finding 2. Q8 only for `census.rs` near the change.

- **Q1, matters most (likely).** `face_cone` and `tangent_sectors` (`:14232`) are now two readers of "a face's sectors at a point, one per pass". They differ on just the two cases above: the seam, and two edges held inside. The body's sweep names `tangent_sectors` as reading one sector per pass already, and does not say that it also reads the case `face_cone` leaves out.
- **Q7 (likely).** `Cone::Passes(Vec<Corner>)` pairs a leaving edge with an arriving one, and `some_sector` never uses the pairing. Two lists, of starts and of ends, would say what is meant and make "never one at a time" true by type. `shared_middles` also only wants starts against ends.
- **Q2 (likely).** `some_sector`'s doc carries the whole soundness argument, and "`true` of every sector that holds one it is `true` of" is a rule nothing enforces on the closure passed in. The sentence about the start's own ray took me three readings.
- **Q5 (sure).** `cones_meet`'s doc has one sentence running over five lines with three links and "`y`'s" twice; the inserted clause broke it.
- **Q3 (unsure).** `turn_a_wedge_about` steps by 5 degrees from 1 with a 7-degree wedge, so no wedge shares a bound with the slab. Ties are left to the sliver row, which has one shape.
- **Q4 (sure).** `:14987` still says "a face meeting the point twice over" refuses. That is the touch analysis's reader and not this one, so it is not made stale here; it reads as if it were.

## Executed, and not

Executed: the topo rows named above under 13 mutants, the angle oracle, the seam row, the kiss row, and the battery at ε 1e-9, 1e-6 and 1.37e-12. I ran most of the binaries directly and not through nextest, so per-test isolation was not exercised.

Not done:
- a build of main (every "before" is the mutant or a reading);
- the PR's two new sweep rows, and `opposed_area` saying "no area" of every pair;
- cone, sphere and torus bodies;
- two vertices under two keys within ε;
- your two-sector body for `confine`;
- `rv9_random` itself;
- the lane's fast and slow rows, clippy and gates, as told.

## Deviations

The disclosed `OnEdge` limit has no row and owes one (finding 2). I found no silent deviation from the brief.


SECOND LOOK AT PR 11305
Fixed head f9aa75a0f2 (the change: 4d4868f258). Rows: `scalar/review-a-joined-pair-that-only-touches` at a66abfade9, a probe branch, not to be merged whole.

**Verdict: APPROVE.** No wrong `Ok(false)` found, and no wrong `Ok(true)`. The seam finding is mended. What is left is three nits.

## 1. The oracle: clean

Rewritten in two parts. In both, half of the pairs are drawn from the other shape's gaps, their ends often tied to the gap's own or 30 zeros inside it. 1 to 5 stretches; every pair asked in both orders. The class with its own row is left out: every pass of the point is on one `PointKey`, and no corner lies on another edge.

**Bounds alone** (6,000 pairs a run, 12,000 answers; no struts, since they cancel before this level):

| ε | none | some | unread | wrong |
|---|---|---|---|---|
| 1e-9 | 6,298 | 5,702 | 0 | 0 |
| 1.37e-12 | 6,256 | 5,744 | 0 | 0 |

**Whole bodies, through `face_cone` and `cones_meet`** (1,500 pairs a run). Each face is a prism's, as petals or as one outline with notches, facing the same way or opposed. Struts are grown from the point by `mev`: none, one or two in each stretch of either face, a little over two struts on average on the first face.

| ε | none | some | unread | wrong |
|---|---|---|---|---|
| 1e-9 | 1,548 | 1,452 | 0 | 0 |
| 1.37e-12 | 1,602 | 1,398 | 0 | 0 |

- Of the same faces, 15,679 lines through the point (along each strut, along two bounds, one anywhere): each in or out as the angles have it, none unread. On the old head every line along a strut that my oracle asked, 626 of them, was read out.
- 6,679 strut tips: every one `Full`.
- No fixture was refused.
- **Bias:** all edges here are straight. Curved ones are only in the scenes. I ran no mutants against the new oracle; yours are 12 of 12 red.

## 2. The seam row and its twin: mended

Both read `Some(true)`, in both orders, with nothing pushed, at both ε. The PR's own copy of the row is green too.

## 3. Scenes, seeds 7 and 8, ε 1e-9

| | union orders | right | refused | wrong |
|---|---|---|---|---|
| straight | 480 | 480 | 0 | 0 |
| round | 352 | 339 | 13 | 0 |

- 32 round scenes were skipped (outline not simple, or a fixture cut refused).
- The 13 refusals: `SlitFaceGlued` 5, `Escalated` 4, `CrossingsAlongAContactLine` 3, `SharedVertexCrossings` 1. None is `JoinedRestUnread`. I saw the same kinds at the first head; I did not run these two seeds on the old behaviour to compare them one by one.
- A slab that truly rests, then joined by the bar: 57 assemblies, all 57 refused (`TouchesItself` 50, `CarryRefused` 7).
- Assemblies that share no area: 69 right, 30 `ResultInvalid`, 1 mismatch. **Not a crack:** in round 7/45 my hanger dips 1.3 mm into the block, so the operand is invalid. The first head gives the same number, with and without the "unread" mutant.
- The two kissing discs answer as before, 2 false `VertexOnEdge` on one side by build order, as your new row says.

## 4. `some_sector`'s argument, by reading: holds

- **The rule.** For a start `s`, the true sector lies in the one from `s` to every end. So one certified `false` on any of them settles that start, and `true` needs all of them, the true one included. It rests on each single answer being right and on both lists being whole. Neither the order of the ends nor their pairing enters.
- **`corners_meet`, asked of `x` with `y` fixed:** sharing an open stretch with part of a sector is sharing it with the whole. Monotone.
- **The nested question in `cones_meet`:** "some sector of `y` shares with this sector of `x`" is an "or" of such questions, so monotone in `x`. The inner call is exact for each `x` it is handed, a sector wider than any the face has included. An inner refusal stays a refusal and never becomes `false`. `Full` on either side answers before either level.
- **`holds` (a line):** strictly inside part of a sector is strictly inside the whole. Monotone. What it missed at the first head was a ray *between* two sectors. That needs one ray to end one sector and start the next, and for one edge end this is now cancelled.
- **Cancelling is sound:** a half-edge starts once in a face's loops, so it stands at most once in each list, and the two lists keep one length. A closed rim leaves by one half-edge and arrives by the other, so it does not cancel.
- **Two DIFFERENT edges along one ray (a slit of two edges).** Nothing cancels, rightly.
  - *Areas.* The sector from the one side to the other has two bounds that run together, so it is `None` in `corners_share`: never `false`, never `true`. The start on the slit is settled only by another end that reads `false`, which is sound by the rule. Otherwise it is unread. So no wrong `Ok(false)`; the cost is a refusal for what lies past that side of the slit, unless another start answers `true`. The PR's row pins this at 0 and half the zero band.
  - *A line along the slit* reads "not inside", since it is on the boundary of both sectors. I take that to be right: unlike a seam, these are two boundary edges with nothing between them. It differs from the seam's answer, and no comment says so.

## 5. Style, of what changed since my report

Better: the two lists say what is meant, the filter and its guard are gone, and the docs of `Cone`, `some_sector` and `cones_meet` are plain. `some_sector`'s now reads in one pass. The *Not yet* marks stand beside the certificates they weaken and link their row.

- **NIT (sure, Q5).** `Corner`'s doc (`census.rs:2627`) still says "One corner of a face ... the face's material". `some_sector` now builds a `Corner` from every start to every end, and most of those are not the face's material. Say "a sweep between two rays", or that it need not be a corner the face has.
- **NIT (sure, Q2).** The doc of `two_edges_leaving_a_pinch_as_one_do_not_say_what_is_between` (`:21652`) is hard to follow from "A wedge in the quarter is unread at both, but where the other bounds say which", and that line is not wrapped.
- **NIT (likely, Q3).** The same row asserts `said.contains(&None)` and not which of the four answers is unread. One that started to refuse all four would stay green.

## Not done

The suites, clippy and gates (as told); a build of main; two pieces with curved sides at the `cones_meet` level; ε 1e-6 at this head; the scenes at any ε but 1e-9.
