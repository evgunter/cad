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
