# Review of PR 11796 (`ovoid/reader-answers-corners`, head `166c74468de4`)

The change is `git diff 76b80b8289..166c74468de4`. Every `file:line` is at that head. Probes,
switchable mutants (`RB_MUT=n`) and the judge are on this branch, `ovoid/review-corners-rB`:
`crates/profile/tests/rB.rs`, `crates/profile/tests/rB_rows.rs`, `review/judge.py`, and the cited
inputs under `review/cases/`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 7 MINOR, 7 NOTE. I found no false "clear" at `f64` or over a box that this PR brings, and
no loop that validates and should not. What is wrong is in what the PR says of its remainder, in rows
that do not hold what they are named to hold, and in one refusal's words.

## MINOR

**1. The rows for the corner's root stay green with the corner's root switched off or broken.
DEMONSTRATED.** `crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:1912`
(`a_boxed_corner_of_a_short_line_is_the_corner_alone`) says "Red below about a centimetre at 45°
where the roots are read from the carriers alone", and
`crates/profile/src/plane_differential.rs:417`
(`a_corner_of_a_line_known_to_a_wide_box_is_the_corner_alone`) says "Red where it is named beside
the whole of them". With `roots_from` never asked (mutant 1), both pass at 1e-9, 1e-6 and 1.37e-12,
and so do all of `in_one_plane_rows`, `plane_differential`, `ellipse_pairs` and `ellipse_segment`
at 1e-9. The other half of this PR answers those corners first: the carriers refuse and the spans
part them. They stay green too where the
angle is named at no turn (mutant 4), and `a_slender_arc_far_out_crosses_its_chord_at_its_corners_alone`
(`crates/profile/tests/ellipse_segment.rs:540`) stays green, at 1e-9 and 1.37e-12, where the corner's
reading replaces the carriers' at `f64` (mutant 15), which is the defect that it was written for.
Of seven mutants of the root, only the one that takes the wrong side goes red.
It also says how little `roots_from` and `named_in` still win. Over boxes of ±1e-3 ε, 5,000 pairs
drawn, seed 5, the reader still refuses 1,779 with them and 1,788 without at 1e-6, and 1,618 and
1,625 at 1.37e-12.

**2. A smooth run-on whose second leg is short is refused though its legs part, far past "some
100 ε in radius". DEMONSTRATED.** `crates/geom-brep/src/curve_pair/beside.rs:208-236`:
`parted_by_lines` halves both legs by the same share, and gives up as soon as either near part is
short of the escalation. So a host that needs k halvings before a line parts it refuses every leg
shorter than about 10·2^k ε. At 1e-6, an ellipse's quarter run smoothly into the circle of its own
end radius (the PR's own shape, with a shorter second arc or a more slender ellipse), through
`Profile::validate`:

| ellipse | end radius | refused, `MeetingUndecided { smooth: true }` |
|---|---|---|
| 10 mm by 1 mm | 0.1 mm | every length to 1.5 end radii |
| 1 m by 20 mm | 0.4 mm | every length to 1.5 end radii |
| 10 m by 0.1 m | 1 mm | up to 1,284 ε |
| 10 m by 0.2 m | 4 mm | up to 581 ε |

A circle of 0.9 of the end radius is refused as well. The body's first sentence, "joints some 100 ε
in radius", and the "Not won" item understate it. It is not only ellipses: a 1.21 m arc and a leg
11.3 ε long on nearly the same circle, in a three-segment loop that validates today through `seg`
(`review/cases/closed-1e-6.txt`), is refused by the reader.

**3. "Which no closed profile can hold" is not so. DEMONSTRATED.** PR body, first paragraph and "What
is left"; `crates/profile/src/plane_differential.rs:875`; `work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md:118`.
The argument is that the segment after the leg starts in the band of the other leg "and has no
vertex of that leg to share". In a loop of three segments it has one: the host's other end. At 1e-6:
line (8.8157 mm, 0) → (0, 0), arc (0, 0) → (9.71647 mm, 0.011178 mm) of radius 16.345 m, line back.
It validates through `seg`, the leg's far end is 9.899 ε off, and the reader refuses the corner.
Of 300,000 loops of three and four lines and arcs drawn at each tolerance, those that validate hold
11, 15 and 29 pairs (1e-6, 1e-9, 1.37e-12) that the reader refuses, some by this and some by
finding 2, of some 330,000 to 400,000 pairs. So it is rare, but "None of `seg`'s pair reader would
be needed" rests on it.

**4. The smooth refusal's new words are untrue of the loops that mostly reach it at a run-on.
DEMONSTRATED.** `crates/profile/src/validate.rs:299-310`. The words say that the two "may run too
close there to be told apart" and to change a radius by a per cent; the doc says that two that run on
are parted "however alike they bend". The words go to any undecided pair at a joint with no turn. At
1e-9 I judged 1,500 loops refused with them, 243 of them run-ons: in **all 243** the two arcs cross
or come back into each other's band somewhere else, often a metre from the joint
(`review/cases/smooth-that-cross-again-1e-9.txt`). The loop crosses itself cleanly, and the user is
told to change a radius at the joint. The PR's own `again` loop asserts only `is_err()`
(`crates/profile/tests/ellipse_pairs.rs:1213`), so nothing holds what it says.

**5. The census now refuses shallow corners that it cleared, on a curved face above all, and this is not said.
DEMONSTRATED on the shared reading, not on a body.** `beside.rs:287`, through
`curve_pair::apart_past_ends`. The body says that the census "falls to its walk more often". Where
`topo` gives no plane (edges on a curved face), the walk has no side to read there, so the answer
goes from apart to not shown. Over my hard draw 60 of 14,693 went so at 1e-6 and 110 of 7,330 at
1.37e-12; at `f64` none did where a plane is given. Over a box of ±1e-3 ε at 1e-9, 12 of 216 did with no plane, and 5 of 216
with one (`review/cases/census-boxed-1e-9.txt`), where four of the four that I could judge part for
good. None went the other way. Judged at 1e-6, 26 of 58
were false before (the legs do cross, so the new condition is right) and **32 part for good** and
are now refused, for example the pair at `review/cases/census-no-plane-1e-6.txt`, line 2.

**6. "*Not yet*" points at a row that this PR closes. DEMONSTRATED (by search).**
`crates/geom-brep/src/curve_pair/pose.rs:981-984` names
`the-plane-reader-refuses-corners-and-pairs-that-seg-answers`; the README's twin of the sentence was
moved to `a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe`. The same closed row is
still cited as open at `in_one_plane_rows.rs:1438` and `:2100`,
`crates/profile/src/plane_differential.rs:56`, `crates/profile/src/seg.rs:5305` and
`crates/profile/tests/rejections.rs:49`.

**7. A guard of the parted reading can be dropped, answers become false, and no row goes red.
DEMONSTRATED.** `beside.rs:228` asks that the far part of `b` stands past the near part of `a`.
Without it (mutant 20) 15 more of 40,000 pairs drawn at 1e-9 answer clear, and the 14 that I could
judge all cross or come back. The rows of `in_one_plane_rows`, `plane_differential`, `parted`,
`parted_fuzz`, `apart` and `spans_apart_rows` stay green. The same holds, more rarely, of the check
between the two halves with two shared vertices (`beside.rs:241`, mutant 22: 1 more, false) and of
`Joined` at twice its length (mutant 17: 3 more, all false). The first two lines are older than this
PR, but validation did not rest on them before it.

## NOTE

1. **The body's counts are of lines and arcs alone, and today only pairs with an ellipse arc go
   through this reader.** With ellipse arcs drawn, a fold that parts is common and not "three in
   some 150,000": of 700 refused folds that I judged at 1e-6, 71 part for good, 69 of them with an ellipse arc.
   Nearly all are of the kind that the PR names (they lean apart less than they bend).
   DEMONSTRATED.
2. `a_corner_that_is_refused_has_a_far_end_in_the_band` draws no short leg beside a long arc, so it
   cannot meet finding 2. It draws by a new seed at each run, so a rare such draw would turn it red.
   It passed for me at 480,000 corners a seed, three seeds at 1e-6.
3. `own_ends_clear` in `parted_past_ends` can be dropped and no row goes red (mutant 8), nor does any
   answer of 40,000 change: it looks to be a saving and no condition. Its doc does say "the cheaper thing to find".
4. Over a box at 1e-9 one corner newly answers clear where the arc is 0.16 ε short of a whole turn,
   so its far end is at the vertex too. `f64` answered it so before, `profile` refuses such an arc
   as nearly full, and the kernel reads the two ends as one vertex. No defect of this PR's.
5. `a_slender_arc_far_out_crosses_its_chord_at_its_corners_alone`
   (`crates/profile/tests/ellipse_segment.rs:540`) asserts `is_ok() || !NonSimple`. The first half
   adds nothing, and every other refusal passes.
6. `plane_differential.rs:58-82` gives each source the share it may refuse "over what it refuses
   today". This PR lowers what is refused, and the shares stand. BY-INSPECTION: I did not measure
   the slack.
7. PR 11769's subject (`pose/window.rs`, `holds_only`): the new reading runs only after a refusal,
   and reads nets and lines and no window, so it does not lean on it. `roots_from` feeds the names of
   roots into the same readings that ask the windows, over a box, and so leans on it there.

## The claims

1. **No false clear: held.** 450,000 corners and pairs drawn at `f64` (150,000 at each of 1e-6, 1e-9 and
   1.37e-12; shallow angles, folds, short legs, returns, slender ellipses, near
   whole turns, to 1 km out) and 54,000 at boxes of ±1e-3 ε, ±2 ulp and up to ±1 ε. Every one of the
   some 12,000 newly answered at `f64` was judged by `review/judge.py`, and 250 a population over
   boxes at 12 members each. All part, but three with a coordinate or radius past 1e4 m, and one
   9.985 ε apart 850 m out, which is `f64`'s rounding there. The judge missed clean crossings between
   its samples at first; I found that by hand, mended it, and judged everything again. NOTE 4 is the
   one case over a box, and is no defect.
2. **What is refused is refused for the reason given: broken**, by findings 2 and 3. On lines and
   arcs drawn as the PR draws them it holds (NOTE 2).
3. **The cap falls back to the refusal: held.** Of 997 and 1,269 long near-parallel pairs asked, 120
   and 480 reached 4,096 readings, and each kept its first refusal. The slowest took 139 ms in my
   build, whose `geom-brep` is not optimised, so I cannot confirm the body's 33 ms.
4. **`leave_apart`: right and enough, as far as I ran it.** By reading: where both have run `over`
   within the escalation of the end, a crossing is within the escalation of it. No newly clear pair
   crosses. The census's moves are finding 5.
5. **The corner's root: held for its answers**, over boxes of every width that I drew; the few "meets"
   that it adds do meet. `f64` did not move: no answer of the carriers' changed in the 450,000. That
   its tests hold it is broken (finding 1).
6. **Smooth joints: every loop that validates is a valid boundary.** Of 30,000 loops of an ellipse arc
   run smoothly into an arc, a line or an ellipse arc, equal and near-equal bends, both ways round,
   9,961 validate. I judged 700 of them pair by pair and none crosses. The new wording is not true of
   all that reaches it (finding 4). I extruded and revolved none (see the end).
7. **Order, frame and reversal: held.** 8,212 refused pairs: swapped or mirrored, the spans' reading
   never differed. Run backwards 8 did, and moved 5 did, each at an end off its carrier or by
   rounding far out. The carriers' own reading, which is
   not this PR's, differed far oftener (130 of them run backwards, 99 swapped).
8. **No rounding is charged: held, by reading.** `near + over` is in metres; `RootSide` reads the sign
   of a pure number, with no band.
9. **`Dual`: held. `Sym<Interval>`: not settled.** `Dual<f64>` and `Dual<Interval>` gave the class of
   their value in all 6,000 draws at three tolerances, and the corner's tangent was right in every
   newly answered one that I read. `Sym` was too slow in my build for a population: of one run of 14
   pairs all had `Interval`'s class, and in two longer runs that I cut short the few that differed
   were refused by `Interval` and answered by `Sym`.
10. **The tests go red for `leave_apart`'s condition and for the choice of line over walk, and not for
    most of `roots_from` nor for one guard of the parted reading** (findings 1 and 7).
11. **The tables: not re-taken as they stand.** I ran the row behind the first table at 480,000 corners
    for each of three seeds of mine at 1e-6 and it passed. My own counts are of another population.

### Mutants

Rows run at 1e-9: `in_one_plane_rows`, `apart_rows`, `plane_differential`, and for those marked *
`ellipse_pairs` and `ellipse_segment`. All are green at 1e-9 with no mutant. The first three
are green at 1e-6 and 1.37e-12 as well.

| mutant | rows that go red |
|---|---|
| 1* `roots_from` never asked | none |
| 3 `named_in` takes the first of several names | none |
| 4 the angle is used as it is named, at any turn | none |
| 5* the two roots swapped | none |
| 6* the root's side turned round | `a_joint_that_the_instance_excuses_has_no_crossing_but_its_own` |
| 7 a meeting on the other side ignored | none |
| 15 the corner's reading in place of the meet, `f64` too | none (and not the slender arc's row) |
| 2* no `Joined` condition | five, the two named for it among them |
| 16* `near - over` | four |
| 17* `near` doubled | none |
| 8* the own ends not read first | none |
| 20 far part of `b` against near part of `a` dropped | none |
| 21 far part of `a` against `b` dropped | two |
| 22 the cross check with two shared vertices dropped | none |
| 10* a refusal with another meeting found is read again | `a_leg_folded_back_over_its_neighbour_is_not_the_joint_alone` |
| 11 `beside` meetings not looked at | none |
| 12 a fault read again as a refusal | none |
| 13 the census's walk in place of the line alone | nine |
| 18 nets that show nothing read as apart (the cap too) | seven |

## Spec deviations

The three "Not won" items are as stated, but for what findings 2 and 3 add. Not disclosed: finding 5,
and that `roots_from` is left with almost nothing to do once the spans are read.

## Rubric

- **Idiom and structure: 4.** One entry (`closed_or_parted`), the shared census reading reused, the
  cap falls back to the refusal. The line and conic quadratic is written twice (below).
- **Test quality: 3.** Good drawn oracles for the spans; three named rows cannot go red for what they
  name, and a guard whose loss gives false answers is held by none.
- **Honesty of docs and comments: 3.** Careful in most places; the headline remainder, "no closed
  profile" and the smooth refusal's words say more than is so, and six comments cite the row that it closes.

## Style

Exercised: Q1 to Q8.

- **(most important) Q3, rows whose stated red is not red.** `in_one_plane_rows.rs:1912`,
  `plane_differential.rs:417`, `ellipse_segment.rs:540`. Each says what turns it red, and the other half of the same PR has made
  that untrue. The class is a row written against one of two mechanisms that both answer it. The other
  rows that say "Red by the carriers alone" ask `meet_by_carriers` and are sound. *sure*
- **(important) Q7, `roots_from` and `named_in` for very little.** `pose.rs:4783-4845`. Some 90 lines
  and their subtle naming rule now win about one refused pair in two hundred over a box. I would have
  asked whether they are still wanted after the spans were read. *likely*
- **(important) Q5, what is promised and not done.** `plane_differential.rs:875`, `validate.rs:299-310`,
  and the module docs of `plane.rs:69-76`, which name `apart_past_ends` where the function is
  `parted_past_ends`, a different one with other conditions. `crates/geom-brep/README.md:575` runs the
  two together as well. *sure*
- **Q1, one quadratic twice.** `pose.rs:2833` and `pose.rs:4799` both write out the conic's level along
  a line, `level + 2·half·x + bend·x²`, and solve it, one for whether it is clear and one for its roots.
  `geom`'s `roots_from` (`crates/geom/src/curves/conic/polynomial.rs:1258`) has the same name for
  another job. *likely*
- **Q1, `shown` beside `attempt`.** `beside.rs:661` and `:681` are near-parallel: one proves a sign with
  no band, the other reads past the band. The names do not say which is which. *unsure*
- **Q4, stale premises.** Besides finding 6, `validate.rs:708`'s doc of `smooth` still says "a smooth one
  or a cusp, where curves that bend alike cannot be told apart", which is now untrue of the smooth one.
  *sure*
- **Q6, measured numbers with no register.** `plane.rs:101-105` ("one pair in some 250,000", "about 30
  ms") and `beside.rs:556` ("some two hundred readings"). Nothing takes them again, and no reason is
  given at the claim. *sure*
- **Q7, one share for both legs.** `beside.rs:208-236` halves the short leg because the long one bends.
  Finding 2 is what it costs. *sure*
- **Q2, `leave_apart`'s doc.** `beside.rs:276-286` says that each one's far end is past the band. The code
  shows a run past it along `d`; where the two ends overlap the other way the distance is less by up to
  two zeros. *unsure*
- **Q8.** `pose.rs`'s module docs run to some twelve hundred lines before the first item. Each section reads well
  and I could not hold them together. *likely*

## What I executed, and what not

Ran: my probes (`rB_dump`, `rB_symmetry`, `rB_census`, `rB_scalars`, `rB_slow`, `rB_smooth`, `rB_closed`,
`rB_short`, `rB_replay`, `rB_pairs`) and the judge; the PR's own rows named above, clean and under the
mutants.

Not run: `topo`'s suite; any extrude or revolve (a sweep refuses an ellipse arc as unbuilt, but for a
revolve about its own axis, which I did not build); `rB_scalars` over `Sym` beyond a few pairs; timings in
an optimised build; clippy and the gates; the slow rows outside those named. A restart of the container
stopped my processes once and nothing was lost. Two of my first builds were cut short: one at the express
lane's 600 s, and one 2 s check that I ran outside the build slot by mistake.
