# Review of PR 10381, head 042c89c69 (reviewer r2)

**Verdict: NOT-MERGEABLE-AS-IS**, for one finding (MAJOR-1). It is a safe but
false refusal, it hits 38 of the 132 thin-wall tees I tried and the plainest
tee's +1 mm offset, and the PR does not disclose it. A small change to the containment reading removed it in every pose
I re-ran. I found no wrong body: about 340 shells and offsets built, each valid
at rest and within 1e-6 of a reference volume. For tees that reference is my own
integral. For cones, balls, box cuts and the manifold it is the kernel's
boolean of the inset operands, which the offset lane has no part in.

"Probe" is `crates/sweep/tests/probe_r2.rs` on this branch, run as
`CASES=<name prefix>` with tests `probes` and `probes2`. Logs and the mutant
patch are in `review-r2/`. ε is 1e-9 unless stated. Lengths are in mm: `R/r` are
the radii, `off` the thin axis's offset, `st`/`sb` the seam turns of the thin and
big rod in radians, `t` the wall.

## MAJOR
**MAJOR-1. The containment check refuses moved edges that lie well inside their
ball.** `replace_face::inside_its_reading` (called by `end_derived`).
DEMONSTRATED. Defect: sure. That it should block: likely.

- The check asks `|cover.center − ball.center| + cover.radius ≤ ball.radius`, the
  ball that encloses the moved edge's cover inside the ball the section was read
  over. That is sufficient and very loose.
- Plain tee 10/6, the run's wall grown by 1 mm (`grow tee big+1`): the moved edge,
  sampled at 65 points, reaches 7.00 mm from the centre of a 9.17 mm ball. The
  cover's ball is 3.20 off with radius 6.07, sum 9.26, so it refuses
  `MovedEdgeOffRegion { OffItsReading }`. The text says "the moved edge left the
  region its section was read over. There is no way through yet". Both halves are
  false for this input.
- How often:
  - `replace_faces_offset` of the plainest 10/6 tee by +1 mm refuses, whichever
    of the two walls is grown. By +5 mm the run's wall builds.
  - 38 of 132 thin-wall tees refuse to shell, all with this cause
    (`CASES=wall`: 11 radius/offset pairs, `st` 0, 0.4, 0.9, 1.3): 18 of 44 at
    t = 0.02, 14 of 44 at t = 0.1, 6 of 44 at t = 0.3. Examples: 10/9 on axis at
    t = 0.3; 10/6 off 3 at t = 0.1.
  - A tee with a box cut through its loop refuses at t = 1 (`cut loop-corner tee`).
  - A rod of 4 on a frustum at t = 0.3 refuses, and the same body turned and moved
    builds. A rod of 6 does the reverse.
  - A thinner wall can refuse where a thicker one builds (`seam past`: 0.1
    refuses, 0.3 and 0.35 build).
  - At ε = 1e-6, 18 of the 132 refuse for this cause.
- The region ladder does not help: it climbs only on a reading in the band, and
  containment is read after it.
- Evidence of the cause: with the margin read as the ball's radius less
  `Cover::distance_range(Point(ball.center)).1` (mutant `insidefar`, still a bound
  over the whole edge), all 132 wall cases build at the right volume, as do
  `grow tee`, `grow ang`, `cut loop-corner`, `seam past .1` and all of `kind cone.1`.
- The check predates the PR, and `work/shell/a-moved-edges-region-reads-the-dihedral-at-one-point`
  (P2) covers balls that are really too short. This is another cause, the marched
  lane makes it common, and "What still refuses, by name" omits it.

## MINOR
**MINOR-1. A seam that slides off the loop refuses `CornerSection { NoRoot }`,
"There is no way through yet", undisclosed and unfiled.** DEMONSTRATED, sure.
- Where one wall's seam meets the loop near its extreme, the inset loop no longer
  reaches the seam. 10/6 tee with `sin sb` = 0.599 refuses at t = 0.1, 0.598 at
  0.2, 0.595 at 0.5. With `sb` = 0.5, `st` = 0.9 it refuses at t = 3 and more.
- 2 of 5 rod poses on a frustum of slope −0.5 hit it (I read the named vertex and
  seam line back for both).
- It is the sibling of the filed "seam slides past another" row, but a different
  refusal, with no recourse named, though a thinner wall is one.

**MINOR-2. `ReanchorCollapse`'s recourse is false for a moved edge.** DEMONSTRATED,
sure. `turned_over` feeds it. 10/6 tee, off −3.9, `sin sb` = 0.152,
`sin st` = 0.95: the short loop edge is 0.756 mm long. Walls of 0.5 and 0.4 refuse
with "use a wall thinner than that edge is long", and both already are. 0.35
builds. Two seams slide along the loop faster than the wall's thickness near the
loop's extreme.

**MINOR-3. A corner of three curved walls refuses, undisclosed and unfiled.**
DEMONSTRATED, sure. A 10 mm run with a 6 and a 5 mm branch that overlap
(`kind manifold crossing`) refuses `CornerSection { Unsupported: "a moved surface's
root along a spline edge is solved for a plane only" }`
(`offset_derive::analytic_root`). With the branches apart it shells at the right
volume. "At the poses listed below" hides it, and I found no row for it.

**MINOR-4. Most of the pick is held by no row** (claim 9, table below). The turn
test, the sense and cosine tests, the tie refusal and the slide bound's existence
can each be removed with every row I ran green. In
`a_cross_with_offset_axes_shells_closed_and_open`, "each edge must take the loop on
its own side" is not tested: always taking component 0 passes. DEMONSTRATED, sure.

**MINOR-5. `place_on_pair`'s foot arm runs on no body I could build.** A trace over
the PR's sweep rows and all `grow`, `cut` and `glue` probes reached it zero times.
Replacing the foot by the edge's start (`footend`) or removing the arm (`nofoot`)
leaves every row green. In the equal tee the node arm also gives the foot's answer
(`nodefoot` is green). It is new code that places vertices, with no witness.
DEMONSTRATED, sure for what I ran.

**MINOR-6. The mitre row's text is wrong: the cause can be named.** DEMONSTRATED,
sure. `work/shell/the-shell-of-two-mitred-half-rods-…` says "that reason does not
carry over" and "the cause is not found". It does carry over. The corner at
(½, √¾, ½) lies on both walls, the cutting plane and the cap, and the four inset
surfaces share no point. At t = 0.05 the inset cap, plane and `A`'s wall meet at
(0.55, 0.7746, 0.6207). The plane and both walls meet at (−0.0354, 0.9493, 0.0354).
Their distance is 0.84606, the refusal's gap to every digit I computed. With the
cap at x₀ = 0.2 the same formula gives 0.40489, and the door gives 0.404886. So it
is a right refusal: the corner must split in two.

## NOTE
- **NOTE-1. The ladder misses one kind of band reading.**
  `SectionVerdict::march_in_band` matches `SsiError::Escalated` only. At ε = 1e-6,
  3 of the 132 wall cases refuse `Carry(Refused(March(CertificateEscalated …)))`,
  which the ladder does not climb on. DEMONSTRATED that they refuse; that a wider
  ball would serve them: unsure.
- **NOTE-2. Two seams that end at one loop vertex part.** A tee cut by `z = 1.3`
  and glued back keeps a ruling on the branch and an arc on the run that end at one
  vertex. The inset moves them apart, and it refuses `VertexDisagreement`, 0.226 mm.
  Safe and geometrically true, but both edges are the kernel's own. Undisclosed.
  DEMONSTRATED, likely.
- **NOTE-3. "Offset the body at a certifying scalar" is no recourse at
  `Interval`**, a certifying scalar where the march does not exist
  (`NurbsLaneUnsupported`). The wording is older, but the PR rewrites the sentence
  and adds a case to it. BY-INSPECTION, likely.

## Claims
1. **Pick: held for soundness, too strict nowhere I found.** No wrong loop or
   direction in any run: radii 9 to 11 against 10 in 11 steps, crosses, angles
   30° to 90°, walls from 0.001 to 5.99, moves of +5 and −3. The slide ratio in the
   PR's rows is at most 1.03, and no refusal in my four runs came from the
   bound, so 2 is ample. With turn, sense, tie and part all off, five near-equal
   cases take a wrong loop, and each still refuses `VertexDisagreement`. When it
   refuses a body it should build: not at the pick, but at MAJOR-1.
2. **Wider region: held.** The whole edge is checked through a cover of its span,
   not by samples, against the ball that was read. It is the check itself that is
   too loose (MAJOR-1). It has no row: `inside` off is green.
3. **`place_on_pair`: node held, foot not settled.** Equal tees and crosses at 90°
   and 60°, seams at and through the nodes, build right. The foot was never
   reached (MINOR-5). Corners that change order refuse (MINOR-2).
4. **Strut: held.** Extruded either way, revolved, turned, moved, cut and notched:
   right volumes. `nostrut` and `strutkeep` turn rows red.
5. **Periodic readers: held, with no third found.**
   - `carried_alike`: for two moved cylinders or cones each image is a translation
     along its own normal at the middle, so they agree only where the walls are
     tangent there. The old code gave the same answer elsewhere. By argument.
   - `edge_crossings`: runs only at a corner with no root, and the trace never saw a
     periodic edge there.
   - `plan_reanchors` answers a held periodic edge with `NurbsLaneUnsupported` at
     `f64`, false if reached. A moved analytic surface roots such an edge first, so
     I found no input.
   - The wrap is held: `netcentre` and `feetturn` turn rows red.
6. **Volumes held; refusals fell.** Built right: 30° to 90°, 1:2 to 1:20, a big
   radius of 0.1 mm to 1 m, 100 m from the origin, turned, every subset of open ends, revolved
   rods. ε = 1e-6 and 1e-12 on seven poses each. The refusals are neither all right
   nor true (MAJOR-1, MINOR-1 to 3).
7. **Fell for the walls' order, by a refusal only.** At 55°, moving the run then the
   branch refuses, and the other order builds; MAJOR-1 is the cause, and with
   `insidefar` both build the same volume. Union operand order made no difference.
   Face and edge order: not tested alone.
8. **Held.** Mitre: on the cap x = ½ the moved wall gives y² = 1.05² − ¼, `B`'s wall
   z = √(1 − y²) = 0.38406, the plane z = ½: gap 0.11594. `verbs_offd`: r = 0.86009
   − 2z/3 meets 0.75 − z/2 at z = 0.6606, r = 0.4197, as the row asserts.
9. **Fell**: see the table.
10. **Mitre: a right refusal** (MINOR-6). Other scalars: safe by inspection, not run.

### Mutants

`S` is the nine sweep rows (the seven of `shell_pipe_tee`, the cone pair, the
mitre). `U` is the topo unit rows (marched, no-one-loop, section's end, moved
endpoint). "–" is not run.

| part | mutant | S | U |
|---|---|---|---|
| turn test | way by cosine alone | green | green |
| candidates against the edge | kept | green | green |
| cosine must be positive | dropped | green | green |
| tie refusal | takes component 0 | green | green |
| slide bound | off / 1.0 / 0.7 | green / green / red | green / red / red |
| disagreement | first point decides | green | red |
| pick | component 0 always | green | – |
| run back | dropped | red (5) | red |
| nearest turn in `feet_of_span` | dropped | red (5) | green |
| wider region | one width | green; red (3) at 1e-6 | green |
| pose asked again over the wider ball | dropped | green at 1e-6; – at 1e-9 | green |
| containment | off | green | – |
| foot | removed / edge's start | green / green | – |
| node | removed / foot / first node | red / green / green | – |
| strut | refused / not moved | red (7) / red (6) | red / red |
| section's end is no edge's end | dropped | red (mitre) | red |
| `turned_over` | off | red | – |
| net centred on the corner | starts at it | red (4) | – |
| whole turn on one vertex | dropped | green | – |
| `carried_alike`, `edge_crossings` fixes | undone | green | – |

The slide bound at 1.0 and the disagreement are held by
`an_edge_no_one_loop_continues_refuses` alone. Its tie arm accepts `BranchesTied`
or `BranchesPart`, so it cannot hold the tie refusal. Its last case asserts only
`is_err()`. The wider region is held at ε = 1e-6 and by nothing at the default ε.

## Deviations
- Reported: no mutants, no rows for the two periodic fixes, `f64` alone, cost.
- Silent: MAJOR-1, MINOR-1, MINOR-3, NOTE-2. "What still refuses, by name" reads as
  complete, and is not.

## Rubric
- **Idiom and structure: 4.** One carry with no case for a kind, typed refusals;
  the slide formula is written twice.
- **Test quality: 3.** Volumes against outside references are strong. The rows sit
  at t = 1 mm on poses that build, and most parts of the pick have no row.
- **Doc and comment honesty: 3.** Limits are marked and filed with care, but the
  refusal list is incomplete, and the mitre row denies the true cause.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: I read the changed functions
and their callers, not all of `replace_face.rs`. The first three matter most.

1. **The slide and its factor 2 are written twice** (Q1; sure).
   `offset_derive::continuing_at` and `replace_face::moved_region` both form
   `(|r_a| + |r_b|)/sin θ`. One uses `SLIDE_REACH`, the other a literal
   `from_f64(2.0)`, and only `SLIDE_REACH`'s doc comment ties them. Since the ball
   now widens up to three times, "a component past it is one the reading was not
   made for" is no longer quite true either.
2. **The unit row climbs its own copy of the ladder** (Q1, Q3; sure).
   `pose_reach_rows::continued` re-implements `derive_edge`'s climb with a `find`,
   without the pose question, the ruled-pair condition or the containment check. So
   it cannot see a fault in the real ladder, and the marched unit rows pass over the
   very step that refuses in MAJOR-1.
3. **`place_on_pair` documents inputs that nobody has shown** (Q5; likely). "A closed
   edge's one vertex, a joint along one curve" are named as if met. The whole-turn
   branch of `read_ends` is in the same state.
4. **`derive_edge` grew by nested closures** (Q7; likely): `posed`, `read`, `in_band`
   and the climb, in a function that was already long. The body of `posed` keeps its
   old indentation, so rustfmt seems to have given up on it.
5. **`turned_over` drops an escalation** (Q2; unsure). It returns a `bool`, and a
   comment says that the attach door refuses a run in the band. No row holds that
   for a periodic carrier.
6. **`corner_of_root` takes two adjacent bools**, `derived` and `marched` (Q7; sure).
   The second implies the first, and the test calls read `(…, true, false)`.
7. **"A spline section of two analytic walls is a marched one"** in `solve_corners`
   is inferred from the surfaces' kinds (Q2; likely), while `Sectioned::over`
   already knows it and is dropped before the corner is solved.
8. **Every row of `shell_pipe_tee` but the equal tee uses t = 1 mm** (Q3; sure). A
   thin-wall row could have found MAJOR-1.

## Executed
- Probes: 444 cases in four runs, of which 341 built, plus re-runs with mutants,
  `insidefar` and other ε. Library at opt-level 1.
- Mutants: 24 against `S`, plus two more on most of it (`pick0` without the mitre
  row, `footend` on `shell_pipe_tee` alone); 15 against `U`, built at opt-level 0.
- Not executed: the whole of either test suite, clippy, the gates, `Interval` or
  other scalars, `shell_rounded_box` under mutants, face and edge order alone, a
  torus wall, imported bodies (a likely source of a vertex on one pair alone).
- Isolation kept. Process listings showed the other reviewer's program names
  (`probe1`, `probe4`, `rows`, `shell_pipe_tee`), and no content.
- Start 06:00 UTC, end 08:30 UTC, 2026-12-24.
- Tokens, from my own transcript, counting each message id once, taken shortly
  before this report was written: input 94, output 69,040, cache write 3,146,167,
  cache read 7,228,334.
