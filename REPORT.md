# Review H of PR 11650 at 78095d878b7, against 462aae96c61

**Verdict: NOT-MERGEABLE-AS-IS.** A body whose shadows overlap by half a metre is `Proven` in about one
pose in sixty. The proof on paper holds. The code tries a direction that is not square to the pull.

## The claims

1. **BROKEN.** On paper each step holds: strip `2ρd`, ring and rim `2πρd`, near upright `2πρw`, torus twice, added
   as areas. In code a box over a ball, two solids, is `Proven` (M1).
2. **Held.** The constants are right on paper, and halving any of the five turns a row red (mutants 1–5). For a
   torus slightly off, "circles about the axis" is true to first order only; the error is of second order.
   Before M1, 300 asks of nested parts under a wide band gave 128 proofs and none was wrong; mixed sums were drawn.
3. **Held** where I could check. In some 2,800 drawn refutations no witness was wrong. Four that my sampled torus
   or ball missed were right when I read them again on a line of 10⁶ points.
4. **Not settled.** I built a wafer between two slits on flat double cones, one surface record. Under a wide band it
   is `NotDecided`, since a flat cone reads a lean of 0 from below. I did not reach the skip at the usual band.
   By inspection, skipping *another* face of the same surface could skip real material between two nappes.
   Setting aside by face instead (mutant 15) changes no row and no drawn answer.
5. **BROKEN**, beyond the known row: `Refuted` becomes `Proven` (M1), and `Proven` becomes `NotDecided` (M2).
6. **BROKEN.** Convex steps are undecided too (M3), one reason is false (m2), and one part takes 73 s (M4).
7. **BROKEN by M1.** f64 proves in some poses; interval refuted all 300 of its own turns of the same two solids.
   Otherwise the lanes gave the same tally on 30 drawn parts, as did f64 at 1e-6, 1e-9 and 1.37e-12.
8. **Mostly held.** 25 of 39 mutants die on the PR's rows. The survivors are under m5.

## MAJOR

**M1. A wrong `Proven`: a direction that is rounding is taken as square to the pull. DEMONSTRATED.**
`crates/topo/src/release.rs:810`, `:882` and `:894` take `direction(pull.cross(way))`, and `direction`
(`crates/topo/src/lean.rs:205`) takes any vector with a length above zero. Where `way` runs along the pull, the
product is only rounding, and scaled up it can point partly *along* the pull. "Apart" along it then means one
above the other. A ball's edge runs from pole to pole, so its chord is such a `way`.
- Body: a box (half sides 0.736 and 0.423, 0.491 high, from y 0.4057) over a ball of 0.610 centred at
  (0.445, −0.557, 0.217), pull Y. A line at x 0.1, z 0 is in the ball for y −1.01 to −0.10 and in the box from 0.41.
- As drawn it is `Refuted`. Turned with its pull, it is `Proven` in 18 of 1,200 poses at ε 1e-9, 19 of 1,200 at
  1e-6 and at 1.37e-12, and 15 of 1,000 for a second such pair. `point_in_solid` confirms in, out, in on the line.
- In pose 113 the way is `(0, −1, 0)`, whose part along the pull is 0.42; `rim_depth` answers 0.0 by it.
- Taking only a way square to the pull within 1e-9 (mutant 122, all three sites) gives 1,200 of 1,200 `Refuted`.
- The same pair held by arms as one solid was `Refuted` in 1,000 of 1,000 poses. I do not claim one solid is safe:
  the ways are the same, and only an earlier search stands before the proof.
- Probes `a_box_over_a_ball_turned` (fails, as it should) and `held_turned_f64`.
- `work/newverbs/a-moved-body-can-lose-its-refutation.md` says of moves that "None went to `Release::Proven`".

**M2. A proof is lost when body and pull turn together. DEMONSTRATED**, at all three ε; no page says so.
- A revolved shaft of two diameters, pulled across, and a mushroom pulled across: `Proven` as drawn, `NotDecided`
  after turns of 0.001, 0.1 and 0.7. The PR's own rows say `Proven`. Cause: `Scene::outline` offers a ruled face's
  axis and its edges' chords, and a full circle has none, so no strip runs *along* the axis. The scene's own two
  axes hide it. Adding `pull × axis` proves every turn, with all the PR's rows still green.
- It turns on how the body is made: two coaxial rods that are extruded stay `Proven`, and revolved ones do not.
- A box with every edge rounded: `Proven` as drawn, `NotDecided` in every turn (a plane and a corner's sphere). I
  infer the cause: the corner's cover goes about 1.8e-5 m past its edge.
- A half turn arch ending upright, a post through its crown: `NotDecided` in 2 of 6 turns. `rim_depth` asks for a run
  of exactly 0.0 (`release.rs:870`) and rounding gives 1e-17.
- Nine other kinds of part stayed `Proven` in 36 of 36.

**M3. A convex step with a curved edge is undecided on both sides of a plate. DEMONSTRATED**, both lanes and all
three ε. A boss or pocket shaped as a rounded rectangle, a D or a stadium is `NotDecided`; square and round ones are
`Proven`. The module doc says a boss parts "whatever its outline, as long as that is convex" (`release.rs:58`), and
the work row and `docs/DRAFT-DESIGN.md:21` list only steps that are not convex. `rim_depth` reads a whole edge
against one direction, so an arc's own sagitta counts. These are ordinary moulded parts.

**M4. Round pins in round holes take a minute. DEMONSTRATED.** A plate of 1,542 faces, release build: 7.7 s along the
pull, and 73 s (undecided) at 0.6° off it. With 390 faces: 0.5 s and 12 s. Four times the faces costs 6 to 15 times
the time. One solid with round bosses on both sides (870 faces) takes 2.6 s. L pins with 3,590 faces take 0.3 s. By
inspection, `face_nearest` (`release.rs:840`) rebuilds a face's boundary for every pair and every middle; I did
not profile it. Another agent was building while I timed.

## MINOR

- **m1. `PAIRS` counts pairs of edges read, not crossings** (`release.rs:193`, `at_crossings`). DEMONSTRATED. Two
  polygons of 100 to 400 sides whose overlap is thin and away from their first edges: 12 of 54 are missed, and none
  without the limit. The module doc and the PR body speak only of crossings past a number.
- **m2. A false reason.** DEMONSTRATED. Four holes askew by 0.1 to 0.3 ε answer `Unsettled` ("whether a face leans
  that way by more than the tolerance is not settled"), though each run is known to be within ε. `Together` is true.
  The PR's row accepts either.
- **m3. "Four round holes" is too kind.** DEMONSTRATED. One round hole askew by 0.3 ε is undecided.
- **m4. `Several` can name the wrong pair.** By inspection. It is returned when the *sum* passes ε, so the pair named
  may be parted well, and the earlier ones be the cost.
- **m5. Mutants that live**, on the PR's rows with one seed: 8 (a rim's inner point need not be deep), 12 (one range
  inside the other), 15 (aside by face), 19 (same surface skip dropped), 25, 26 (`over` prunes nothing), 27, 28 (one
  crossing for each face), 30 (curvature term of `aside`; topo's own unit test was not run on it), 32, 33, 35 (**no
  strips along a face's own edges**), 38, 121 (no `PAIRS`). No row would notice 35, and no row turns a body in the way that shows M1 or M2.

## NOTE

- The rows prove things on the world's axes, which are also the scene's own, so they cannot see M1 or M2.
- A reach is at most half the gap, so the test of the gap past K·ε never decides.
- A doubled line can be proven up to 0.7 of ε away by one strip, as the bound allows.
- CI at this head ran no tests: every job but the filter is skipped, and `gate ok` is green.
- `plain_solids` left about 50 of 2,000 undecided that my sampled lines show do not release. The row allows for it.

## Scores

- **Structure 3.** One proof, one search and one sum, cleanly apart. But "square to the pull" is a precondition that
  no type or test holds, and it broke.
- **Test quality 3.** The constants are pinned well. Pose is not varied where the proof depends on it.
- **Honesty of the docs 3.** Candid about limits and mostly right. Two sentences are false: convex steps, and what the
  limit counts. A third, that no move went to `Proven`, was true of its draws and misleads.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 and Q8 gave nothing worth a line.

- **Q1, `release.rs:1393`, `:1435`. Matters most. Likely.** `along` and `roots` solve a line against a quadric.
  `geom-brep/src/curve_face/line_quadric.rs:94` (`line_quadric_roots`) already does, with its own error bounds. Two
  solvers of one equation can come to disagree on a graze.
- **Q7, `release.rs:882`. Matters most. Sure.** `direction` promises a direction and not one square to the pull, and
  three callers read the second. The name at the call hides the condition, which is how M1 got in.
- **Q5, `release.rs:58`. Matters most. Sure.** "Whatever its outline, as long as that is convex" is a promise about
  the idea and not about the code. A reader who has a rounded boss will look elsewhere for the fault.
- **Q1, `release.rs:633` and `lean.rs:457`. Sure.** Two private types named `Rim` hold a face's edge for two uses, and
  `Outline` and `Below` are two outlines of one face. A reader must keep apart which is meant.
- **Q2, `release.rs:796`. Sure.** The doc of `overlap` says "the best strip or ring", and it tries rims too. The
  factors (`two`, `four`, over `π`) stand far from the proof that gives them.
- **Q3, `a_body_releases_along_a_pull.rs:659`. Sure.** `Together | Unsettled` accepts the false reason of m2, so the
  row cannot fail on it.
- **Q7, `release.rs:801`, `:1229`. Likely.** `(enough, every): (T, bool)` is a tuple with a flag, unreadable at the
  call as `(share, true)`; `line_near` needs an allowance for its type's complexity.
- **Q6, the work row. Sure.** M2 and M3 have no row. The list of what is left reads as whole, and is not.

**The class:** a condition that the prose proof states (square to the pull, convex, apart) is carried into code
as a comment or a name, and nothing there checks it.

## What I ran, and what I did not

Ran: the PR's 17 rows at 1e-9, 1e-6 and 1.37e-12; 39 mutants, and 122 for M1; probes of drawn solids (wide and
plain bands), nested shadows, convex steps, lenses, thin wafers, moved and turned parts, times. All on
`newverbs/review-outline-probes`: `crates/sweep/tests/review_outline_probes.rs` and `review-mutants/`.

Did not: topo's unit tests, the full suite, clippy or the gates; a profile of M4; claim 4 at the usual band; a large
draw of joined solids (`plain_joined` 25 and 30 parts, none wrong; the longer runs timed out); M1 for other shapes with
an edge or chord along the pull, but for three poses of a bored ball (`Refuted`). I learned no model's name.
