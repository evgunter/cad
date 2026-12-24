# Re-review of PR 10121 at `ac2a95da0` (reviewer A)

**Verdict: APPROVE-WITH-FIXES.** All four earlier MAJORs are closed. No wrong side at the point was found. There are four new MINORs: a refusal that depends on which end is read, a known point on the wrong side far round a torus tube, and two code comments that say no pose is known where one is.

Isolation held: I saw nothing of the other review. Probes are on `lever/corner-side-review-a` at `169c8141b`, in `claim/edge/rows/review_b.rs`, on top of this head by a merge. **Two of its five rows fail on this head on purpose**; they are N1 and N2 below. I also made two of `any_seat.rs`'s helpers `pub(super)` and dropped my old `review_a.rs`, whose probes you had taken in.

## Earlier findings

| # | Finding | State | By |
|---|---|---|---|
| MAJOR 1 | a closed edge leaving by its stop | closed | `a_departure_answers_the_side_first_stood_clear_on` at effort 40 and the closed-circle row at effort 20, on fresh seeds |
| MAJOR 2 | arcs past half a turn `Together` | closed | `stand_off` at effort 12; my curved search, full circles included |
| MAJOR 3 | the wall read in place of the edge | closed near the edge; N2 is what remains | curved search, below |
| MAJOR 4 | the floor against a returning edge | closed | the hairpin row passes, and fails with `keeps_off` taken out |
| MINOR 5 | the offset along the normal | closed | reading; `any_seat`'s side search at effort 20 |
| MINOR 6 | misnamed refusals | closed | reading; N1 qualifies the body's last class |
| MINOR 7, 8 | mutants, pair count | closed | body; N3 and N4 qualify the survivors |
| NOTE 9, 10, 11 | tie, `wall_side`, hosted gate | closed as disclosed | reading |

## New findings

**N1. MINOR. `departed` refuses from one end what it answers from the other.** `curve_face/carrier_distance.rs:1191-1201`. DEMONSTRATED by `a_nearly_closed_arc_departs_by_both_ends`.
- Pose: a unit circle leaving a plane at 0.05 rad, its span short of a full turn by 5ε, at ε 1e-9. Both ends are meetings.
- From Start: `Off { Positive }`. From Stop: `InBand`, margin 5.0e-9. With gaps of 0, 0.5ε and 50ε, both ends answer.
- Cause: meetings are listed ascending. From Stop, the other end's meeting comes first while `own` is still `None`, so `at_the_end` is asked and its `?` refuses. The end's own meeting is next in the list and would have settled it.
- So this departure is refused though it was rightly answered, and the refusal is an accident of order. The body's "an edge whose own two ends stand 1 to 10ε apart" is true only from Stop, where the end's own meeting is also found.

*The smallest natural body.* I found none, and I think there is none (BY-INSPECTION, no body built). The edge needs two distinct vertices 1 to 10ε apart: a slit ring or a C-shaped rim whose gap is that wide. The census reads two distinct vertices at one position as a contact (`CensusContact::VertexVertex`), and I expect a pair in the band to refuse there before a sector is read. I did not run that.

**N2. MINOR. Against a wall, the known point can stand on the other side of the edge than its claim says.** `claim/edge.rs`, `Walled::sine` (651), `square` (703), `against_wall` (763). DEMONSTRATED by `a_known_point_stands_on_the_side_told`.
- Pose: a torus of radii 2 and 0.11766. A parallel through the oblique (Villarceau) circle's point at `t = 2.79645`, run 3.6479 rad, against that whole circle.
- The answer is `Clear(Negative)`, right at the point. The known point is the parallel's far end. It is 0.228 m from the circle, and at its foot it is 0.056 m to the **left**. It turns to the left from about 0.9 of the way out.
- Cause: the wall is square enough throughout (sine 0.94), but the 30° test bounds only the offset out of the wall. The foot-to-point vector also has a part within the wall (here, in the circle's plane), and once the gap is about the tube's diameter that part decides the side.
- Extent: 3 such known points in about 1,300 posed pairs, all on tori, at gaps of 0.18, 0.23 and 0.62 m. None at a gap under the face's least turning radius, in about 2,600 pairs.
- `AllOnSideOrZero` and `SomeNonzero` both carry the side out to there, and the README says "off the other edge on that side". The answer at the point is right, so this is not MAJOR. A reader that uses the part or the known point's own side would be wrong.

**N3. MINOR. "No pose of the walk is known that shows the slope's term" is wrong.** `claim/edge.rs:1024`, and the body's list of survivors. DEMONSTRATED by `a_dip_that_ends_at_a_crease_is_read`.
- Pose: a quadratic spline with a double knot at ½, against a line, at ε 1e-9. Heights at the control points are 0, 9.1ε, −1.8ε, 50ε, 100ε at x = 0, ¼, ½, ¾, 1. The piece boundary falls on the crease, so the middle and the bend accept the first half though it ends 1.8ε under.
- The head refuses in band, which is right. Without the term the row fails.
- Your own `stand_off::an_answer_is_the_edges_own_stand_off_anywhere_in_space` also catches this mutant, at effort 2 seed 5 and effort 6 seed 77. That it survived is a matter of the seed drawn.

**N4. MINOR. "No pose is known" for what the sine loses within a piece is wrong.** `claim/edge.rs:726`. DEMONSTRATED by `a_known_point_is_no_further_round_a_tube_than_the_wall_is_square`.
- Pose: two oblique circles of opposite families on a torus of radii 2 and 0.26770, from `t = 2.81284`, the first run to 4.33832.
- With the term the known point is 0.373 m off and 0.270 m to the left, as told. Without it the known point is the end, where the wall's sine is 0.476, and it stands 0.0024 m to the **right**.
- The comment's argument is that such a piece "is halved, and one of its halves' middles refuses". Without the term nothing asks for the halving: a piece with a square middle whose feet run out is `Settled`.
- The same row catches dropping the face's turn from `square`.

**N5. NOTE. The sentence "Against a wall this needs no reading: the whole other edge lies on its wall"** (module docs, `claim/edge.rs`) is right for the floor. For the side it is not: see N2. BY-INSPECTION.

## The five things you asked to have broken

1. **`departed`**: no wrong side in the departure search at effort 40. One departure newly refused that was rightly answered (N1).
2. **Where the part ends**: held. Nothing answered rested on points past either edge's end by more than ε, with B often ending early, full circles, and pairs both past half a turn.
3. **The wall reading**: the side at the point held. The part's side fails at large gaps (N2). The bound on the face's turn held by reading for the sphere, cylinder, cone and torus, and for the spline face by the saddle search. The angle and the distance along the face are both applied where needed: dropping either loss is caught (N4).
4. **The other edge coming back**: held in a plane. Every floor on curved faces was at most the true distance.
5. **The offset along the normal and the refusals' names**: held. **Terms with no known pose**:

| Term | Result |
|---|---|
| the slope | pose found (N3) |
| the sine's loss in a piece | pose found (N4) |
| the foot's own error | none found |
| the slack | none found |
| the least speed | none found |
| `κ·d ≤ ½` | none found |
| the foot moving only out | none found |
| a part read together running past the end | none found; the only shape I can construct on paper is a fold inside the zero, between two stations |

For the six with none found, your arguments read as right to me. The same holds for `beside_to`'s own neighbourhood test (`kept`), which has such a comment but is not in the body's list.

## Not tested

`Interval` on curved faces (its planar row ran); spindle tori; random creased splines; a body for N1; any `topo` suite. I did not rerun the suites or `clippy` that the body reports.

## Deviations, scope, ergonomics

- No deviation from the specification beyond N2. The README's corrected sentence on where the part ends matches the code.
- Scope is right: `departed` has to change here because `against_wall` rests on it.
- Taking `FaceAt` in place of a bare normal makes the caller say which face it means, and it is what lets the turn be bounded.

## Rubric

- **Idiom and structure: 4.** `Walled`, `Normals` and `Pair` each hold one argument; the file is 1,305 lines and still growing.
- **Test quality: 4.** The searches hold answers to the edges and not to the code. One of them catches a listed survivor, so the mutant table was read from too few seeds.
- **Doc and comment honesty: 4.** The survivors are disclosed beside the code; two of those comments are wrong (N3, N4).

## Style

Questions exercised: Q2, Q3, Q4, Q5, Q7.

- **Q2, sure, matters most.** `claim/edge.rs:676, 726, 802, 933, 1024, 1032, 1039, 1055, 1063`: nine comments report the state of a search for poses. That is a fact about the test suite, it goes stale silently, and two were stale on arrival.
- **Q5, sure, matters most.** `claim/edge.rs:172-176`: `Clear` promises that every point out to the known one is "on the same side or within the band's zero". N2 is a counterexample.
- **Q4, likely.** `claim/edge.rs:726-731`: the argument leans on a halving that only the term itself causes.
- **Q7, likely.** `carrier_distance.rs:1191-1201`: whether the span is closed is a fact about the span, asked inside a loop over meetings and only for some of them. N1 comes from that.
- **Q3, likely.** The body's mutant results do not say which seeds or effort they were run at, so "survives" cannot be read as more than one draw.
- **Q7, unsure.** `claim/edge.rs` holds the planar walk, the wall reading and the face's turn in one file, and the three share little but the result type.

## What I ran

- Curved-face search: 4 seeds, 2,586 pairs posed at ε 1e-6, 1e-9 and 1e-12 on spheres, cylinders, cones, tori and saddles. 2,294 `Clear`, 58 `Together`, 16 `Apart`, 218 refused; all right with the sign checked only at gaps under the face's turning radius. Two flags from my first version were faults in my own oracle, one at a closed joint and one in the normal it used; I checked the first by separate arithmetic.
- Your searches on fresh seeds: departure at effort 40, closed circle and side at 20, `stand_off` at 12. All passed.
- 14 mutants planted locally and reverted, each over `claim::edge` at effort 2. The six terms with no pose, and `kept`, also over the curved search at effort 6 and over `stand_off`'s and `any_seat`'s main searches at effort 5.
