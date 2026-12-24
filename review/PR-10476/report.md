# Review of PR 10476, "tapered bends", at `9083fd165`

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 5 NOTE, 9 style.

The feature does what it says. Every taper and ball that I imported on this
head refuses on its base, no body that imports on the base stopped importing,
and each stored edge is the native union's. The fixes are one reading that is
undecided where its answer is clear (MINOR 1), and three statements to
correct or file.

The branch has since moved to `e12a46351`, a merge of `importgate/pipe-bends`
with that PR's review fixes. This report is about `9083fd165` alone.

## The hosted run covers nothing

`gate ok` is green on `9083fd165` over skipped jobs: the PR is a draft, so
lint, the test shards, the slow set and the 1e-12 walk were all skipped. The
local evidence in the body covers `step-import` and the related `geom-brep`
library tests. **The gate still has to run on a ready PR before a merge.** I
started the rest of `geom-brep`'s integration tests in a release build; they
did not finish in 500 s, so I have no result for them.

## MINOR

**1. A ball inside the ring, 1 to 10 ε off the tube's radius, reads undecided
although no circle is near.** `crates/geom-brep/src/section_circle.rs:229-247`.
DEMONSTRATED, sure. `root` turns a tangent that does not exist into a station
of zero, so the width is the ball's own radius, and `Circles` is asked of
`|radius - tube|` before `OutsideSpine` is asked at all. In a fuzz at ε 1e-9,
1e-6 and 1e-12, every one of 1,714 such balls at 3 ε was undecided, with the
nearest meridian circle at least 2,200 ε away and mostly millions. The test
`a_pair_clear_of_the_circle_is_not_undecided` says that such a pose "is no
question"; its ball is wide of the tube, so it misses this one.

`step-import/src/build.rs:948-949` refuses on that before it looks at the
printed edge, so claim (c) fails for this pose once PR 10265 lands. At this
head the bodies refuse earlier for another reason ("more than one bound").
On a trial merge with 10265 (`6f416b44d`), our own union of a donut (ring 1 m,
tube 0.25 m) and a ball in the spine's plane, centred 0.7 or 0.6 m from the
donut's axis:

| ball's radius over the tube's | merge | merge without the circle call |
|---|---|---|
| 0 | imports | imports |
| 3 ε | **refuses, `Circles` undecided** | imports |
| 1000 ε | imports | imports |

**2. Our own ball on a bend, a fraction of ε off, finishes, exports and
refuses to import, and the lever named does not work.** DEMONSTRATED, sure.
The elbow of the PR's own test, united with a ball whose centre stands 100 mm
or 10 mm behind the end:

| behind | off by | native | import |
|---|---|---|---|
| 100 mm | 0.3 ε | finishes | imports |
| 100 mm | 0.5, 0.9 ε | finishes | refuses, vertices 1.35 and 2.42 ε apart |
| 10 mm | 0.3 ε | finishes | refuses, 7.5 ε |
| 10 mm | 0.5, 0.9 ε | finishes | refuses, 12.5 and 22.5 ε |

The same at 1e-6, and at 1e-12 for the 100 mm rows. It is no regression: the
base refuses all of them. But `[tolerance.boundary]` promises these bodies an
import, and neither its *Not yet* list nor a row names them. The refusal says
to import with ε_in at or above the miss. With the file declaring a larger
uncertainty (1e-6, 3e-5 and 1e-4 m) each refused again, at "no intensional
description certifies".

This answers claim (e) for the half-ε case. For a *foreign* file the refusal
is a fair reading: the vertices it states are not on the walls' crossing
within its own ε_in. For our own export it is not, and the body describes only
the first. A taper of ours cannot reach it: the native union refuses at 0.3,
0.5 and 0.9 ε (half-angle 0.29).

**3. At 3 ε, "tighten the tolerance" leads to a second refusal.**
DEMONSTRATED, sure. The 3e-9 m taper that refuses at ε 1e-9 with that lever
was tried at 2e-10, below the 3e-10 the message asks for. It refuses after
48 s on the march's cell budget. It is MINOR 2 of the 10467 report through the
new call at `build.rs:949`, with a slower ending.

**4. The flare row says that no body of ours was found, and one line of
modelling makes one.**
`work/importgate/a-flare-that-runs-into-a-bend-refuses-to-import.md:27-29`.
DEMONSTRATED, sure. The PR's own elbow united with a revolved flare (fillet
0.1 m, tangent at the elbow's start) finishes natively, exports, and refuses
at the tangency on this head, on the base and on the trial merge. The row
names that construction and says it was not tried. P3 rests on it. The taper
row, the same defect on a body of ours, was P0, and `work/README.md` puts a
broken promise of a design page at P1 or above by default.

## NOTE

**1. No test fails if the printed edge is ignored.** `build.rs:956-963`.
DEMONSTRATED, sure. Two mutants pass all ten tests of
`a_bent_pipe_round_trips.rs`: the gap multiplied by zero, and an undecided gap
read as a miss. Claim (b) rests on this match and nothing holds it. I could
not build a body whose edge lies on another component beside a circle: the
native union refuses the cone that pokes through a bend. For that case the
claim is by inspection only: `printed_on` bounds the whole trim, and a spline
far from the circle gets a finite bound that reads apart. A spline that
certifies no bound gets `NaN`, which reads as in band, and refuses. How often
that happens I did not measure.

**2. `holds` was loosened for every test in the file, for one new case.**
`crates/step-import/tests/a_bent_pipe_round_trips.rs:131`, from 1e-13 to
1e-12. DEMONSTRATED, sure. Back at 1e-13, "half-angle 0.01" alone fails, by
3e-13 of the volume; all of 10467's tests pass. The body says that those pass
unedited, which is true of the tests and not of the helper that judges them.

**3. A ball whose centre is very near the end reads no circle.** DEMONSTRATED,
sure. `OutsideSpine` is asked of `reach - ring`, about s²/(2·ring) for a
centre s behind the end. On a 1 m ring that is undecided or none below about
0.14 mm at ε 1e-9, and 4.5 mm at 1e-6, for an exact ball whose two circles are
2s apart. It may well be right, since a centre moved by ε there moves the
circle by ε·ring/s. The doc comment does not say it.

**4. What 10467's report found in the shared code holds here too**: the loose
lean bound (its MINOR 3) and nearly equal rings (its MINOR 1). By inspection,
sure. I did not check the fixes now on the branch.

**5. The two PRs merge.** With 10265 there is no conflict, all ten tests pass,
and so do the taper and flare results above.

## The claims

| | result |
|---|---|
| a. only circles both walls hold, and all | **Holds.** 12,000 random tori at each of three ε, each with a cone, a ball at a tangent, a ball in the spine's plane and a ball anywhere. No circle returned was over 1.05 ε off either wall. Every exact cone gave one, on either nappe; every exact ball clear of NOTE 3 gave two. Operand order never changed the answer. |
| b. the printed edge over its whole trim | **By inspection**, and untested (NOTE 1). The nearer of two circles is tested: taking the further fails the ball test. |
| c. no edge that imported before is worse | **Holds at this head** for what I ran. It **fails** beside 10265 (MINOR 1). |
| d. the native edge, and native behaviour | **Holds.** Same faces and edge descriptions for the taper, the ball, and a donut with a ball that holds both circles (cut, common and union). 18 Booleans across the ball's joint gave the same volume native and imported, one with a face in the joint's plane. |
| e. the refusals are true | 3 ε: true, lever fails (MINOR 3). Half ε: true of a foreign file, not of ours (MINOR 2). Clear miss: true, 48 s here. |
| f. import is the right home | **Agreed.** For a cone the circle need not be the whole section, and only import holds a printed edge to tell which part is meant. |

## Style

The two that matter most are first. Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.
Q8 only for the two source files.

1. **Q3, the match on the printed edge cannot go red**
   (`step-import/src/build.rs:956-963`). It is the whole of the safety
   argument in the PR body, and two ways of removing it pass every test. Sure.
2. **Q5, the "is no question" test covers one of a ball's two sides**
   (`section_circle.rs`, `a_pair_clear_of_the_circle_is_not_undecided`). Its
   name and doc state a rule for every pose in the band. The case it tries is
   a wide ball just outside the spine, and the rule is false for a ball just
   wider than the tube, inside it. Sure.
3. **Q5, `balls` says "none" and computes zero** (`section_circle.rs:227-231`).
   The comment calls the length and the width "none where the tangent or the
   ball falls short". They are zero there, which the next line reads as a real
   length. Sure.
4. **Q7, the existence test comes after the reading that assumes it**
   (`section_circle.rs:233-247`). `Circles` is a question about circles, and
   whether there is a tangent to centre them on is asked second. The order is
   deliberate, for the wide ball, and no comment says so. Sure.
5. **Q1, two shapes for one job** (`section_circle.rs:216`, `:264`). The cone
   and the cylinder go through `on_the_axis` and `one_circle`; the ball sums
   its own miss, decides `Circles` itself and builds its own circles. So the
   band policy for one reading has two homes. Likely.
6. **Q5, "Each is read and built as `shared_section_circle`'s"**
   (`section_circle.rs:177-179`). True of the cone. The ball is read by
   another sum and a second decision. Sure.
7. **Q4, `Circles` now names three questions** (`section_circle.rs:41-42`).
   Its doc says "the two walls' own section circles are one". A cone or a ball
   has no section circle of its own in the module's sense, and the module doc
   speaks of its width. Likely.
8. **Q6, a measurement with nothing to retake it** (the taper row's "0.11 s
   (debug)", and "46 s" in the `ssiedge` row). Nothing computes with either,
   and the rows give no reason. Unsure.
9. **Q2, the module doc says who may not use the tangent circle, and the
   crossing circle's warning is elsewhere** (`section_circle.rs:15-22`,
   `:184-185`). "Never the section" is the condition that keeps a Boolean from
   being wrong, and it is prose on a public function that returns a plain
   `Vec`. Likely.

## Deviations

Reported by the PR: the ball, which the row did not ask for; the draft gate;
the checks not run. Silent: the loosened `holds` (NOTE 2).

## What I executed

- `crossing-circle-fuzz.patch`: the fuzz, release build, at three ε. My own
  search for the nearest circle sometimes missed one that the function had
  found on both walls, for cones; so I used it to judge undecided balls and
  not to fault a cone.
- `import-probes.patch`: tapers, balls, flare, two circles and Booleans, on
  this head and on 10467's head in separate target directories. **An earlier
  "base" run of mine had linked this PR's code, because the two shared a
  target directory. I threw it away and repeated it**, after checking that the
  base binary holds no `crossing_section_circles`. The 10467 report did not
  share a target directory with other code. At 1e-12 only the first five ball
  rows finished in my time limit, three of them on the base.
- A trial merge with 10265, and the same with the circle call removed.
- Eight mutants: six caught (both nappes, both circles, out of plane, site
  distance, lean, nearer circle), two survive (NOTE 1).
- `holds` at 1e-13, at three ε.
- Not run: the body's own suites, clippy, `topo`, `sweep`, the docs gate.

## Confirmation: MINOR 1 is fixed

Run on `main` at `b3354a4a25` (which holds this PR as `cc71e8178b`) merged with
PR 10265's head `99825165056`. The merge is local only: it conflicts in
step-import's `build.rs`, `entities.rs`, `error.rs` and `lib.rs`. I kept main's
`BuildQuestion` with an arm for 10265's `SectionExit`, and 10265's reading of a
curved face's bounds. ε is 1e-9, 1e-6 and 1.37e-12. DEMONSTRATED unless marked.

- **Ball beside the ring** (function): 1,714 to 3,430 random poses each at 0,
  0.3, 1, 3, 30 and 1e4 ε off the tube's radius, on each side of the spine. All
  read none, and none undecided. At `9083fd165` all 1,714 at 3 ε were undecided.
- **Donut and ball united** (ring 1 m, tube 0.25 m), exported and imported: the
  ball 0.6, 0.7, 1.3 and 1.4 m from the axis; 0, 3, -3 and 1000 ε off the
  tube's radius, and 9 ε at the inner two; both orders. 36 of 36 import at each
  ε, 108 in all, at the native volume within 1.3e-15.
- **The tube's own ball a hair outside the centre line**: at 0 and 0.3 ε the
  function answers none, always. At 1 ε it is none or undecided by rounding, at
  3 ε undecided, from 30 ε none. No body of ours reaches import with it: the
  native union with an elbow or a donut refuses at every offset I ran, 0 to
  1000 ε (at ε 1e-9). Import would ask only for an edge that lies on the placed
  circle, which stands some √(2·ring·offset) along the pipe from the ball.
- **The delta since `9083fd165`**, read in full: nothing wrong found. The edge
  is asked before the pair, and an unbounded gap falls through. The two rows
  state MINOR 2 and MINOR 4 as I measured them, and `holds` is back at 1e-13.
- NOTE (BY-INSPECTION, unsure): `OutsideSpine` is still asked before `Circles`,
  so a ball 1 to 10 ε outside the spine reads undecided where its circle misses
  by more than 10 ε. The fuzz has 48 of 1,714 at 1e-6 and 30 ε. It matters only
  for an edge that lies on that circle.

`main` now ignores an ε below 1.37e-12 and runs at 1e-9 instead. My first run
"at 1e-12" was such a run; I threw it away and repeated it at 1.37e-12.
Probes: `confirm-probes.patch`.
