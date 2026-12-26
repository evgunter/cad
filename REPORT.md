# Review of PR 11538, "Shell: a rod with a slanted hole shells"

Head 6459c128c22c, against merge base dd7f0ee40b3d. Probes, case lists and
their output on both heads: `probes-11538/` on this branch.

## Verdict: APPROVE-WITH-FIXES

No body I built is wrong, and nothing that main builds is lost: of 426 random
specs main builds 249 and head builds 315. No MAJOR. The fixes asked for are in
words, in rows and in what is filed: two of the three causes still refuse some ordinary
drilled rods, some at walls of 0.1 and 0.2 mm, with sentences that are false.

## Findings

### MINOR

**1. `past_its_reading` tests the corners alone, and a loop's tip between them
can still stand outside the ball.** `replace_face.rs`. DEMONSTRATED, sure.
Run of R 10 mm less a hole of r 1 mm at 20°, hole seams at 0.296 rad, three run
seams, one of them at `y = 0`, wall **0.1 mm**: it shells at 2 of 10 poses that I turned the whole
body to, and refuses `MovedCornersPass` at the other 8. The seams stand 0.296 rad
apart round the loop on both walls, since the run's meets the loop at `y = 0`
whatever the wall. Traced at pose 0.6: the ball's radius is 3.335 mm, the corners stand
3.272 and 2.941 mm from its centre, and the section comes back as an open arc
whose two ends are on the ball, 0.27 mm apart. The ball cut the tip off, and the
tip is inside the edge. What is left is the rest of the loop, so the edge's feet
read backward. An open arc has no period, so `on_its_turn` returns at once and
`corners_in_order` says that the corners passed. They did not.
The same cause, traced: 18°, r 1.5, t 2.5, seams 2.002 and 1.015; and 20.8°,
r 3, off −1, **t 0.2**, seams 0.25 and 0.227, one run seam.
- `work/shell/a-moved-edges-region-reads-the-dihedral-at-one-point.md` names this
  remainder ("corners are inside the ball and whose middle bows out of it") and
  says in its text that such an edge refuses `MovedEdgeOffRegion` or escalates.
  Here it refuses `MovedCornersPass`, so the row does not lead anyone to it.
- The user is told that the seams pass. A thinner wall does help (0.05 mm shells).
  Turning the seam to 0.4 or 0.6 rad does not, and to 1.0 does.

**2. `on_its_turn` places the old edge's middle by its nearest foot, and on a
thin loop that foot can be on the loop's other side**, which is the hazard that
the function exists to mend. DEMONSTRATED, sure. 39.3°, r 1, off 5.3, t 1.129,
hole seams 1.724 (three), run seam −1.022; 39.7°, r 1, off 5.93, t 1.5, seams 0;
26.8°, r 0.7, off 1, t 1, run seams −1.59, opened. In each the trace shows "middle
outside" the right arc, and the refusal is `MovedCornersPass` though the seams'
order round the loop is unchanged, 2.09 rad apart at the closest. It fails safe:
I found no wrong arc accepted. But "the old edge's middle" is a heuristic witness,
and the doc comment, README and row state it as what the arc *is*.

**3. The body's headline case still refuses between the angles that were
tried.** DEMONSTRATED, sure. r 1.5, t 2.5, both seams at 0 (the grid's shape), at
**30.6°**: `VertexDisagreement`, 0.54 mm, "There is no way through yet", natively
and from STEP, at every run length. 30.5° and 30.7° build, and so do t = 2.4 and
2.55, so the sentence is false too (t = 2.45 refuses). Traced: `read_ends` seeks
the corner's foot from the old end's (0.6866) and stops at the turn's end, 1.0,
with a gap of 0.54 mm; the true foot is at 1.00645, gap 1e-12. This is the third
cause again, one step earlier than `on_its_turn` can act. The window is narrow: all 77
cases of a coarser sweep, 22° to 59.6°, build. The body's "with both seams at 0 they shell at every wall" holds of its
five angles only.

**4. The new row's premise is wrong for part of what it covers.**
`a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through.md` says "The
refusal is right and its words are not". DEMONSTRATED, likely. The same
`NoBranch` sentence comes where no seam passes another: 48.65°, r 2, t 2.5, seams
−1.05 and −3.07 (0.68 rad apart); 57.3°, r 1, off 0.5, t 2.5, seams 0.83 and 0.011
(0.95 rad); 54.2°, r 1, t 1.5, seams −0.47 and 0.031; a tapered hole at 37°,
r 1.5, t 2 (this one's order by a check that ignores the taper). By that order
those bodies exist, so the refusal is wrong and not only its words,
and "or says that the seams passed" in *Done when* would make it false.

**5. Three parts of the change can be taken out with every row that I ran still
green.** DEMONSTRATED on the PR's three unit rows and on the bodies of its native
sweep rows (I did not run the whole suites on mutants), likely for those:
- `runs_forward`'s new "less than a turn" half, which every offset door now asks;
- `on_loop`'s landed corners;
- `on_loop`'s other arcs' middles.
The unit row builds `OnLoop` by hand, so nothing pins what `on_loop` gathers, and
its "a turn long" arc is mended before `runs_forward` sees it. The body presents
the turn check as a change of behaviour; no row goes red for it.

**6. `kept_root` can give a wrong crossing in silence.** DEMONSTRATED at the
function, sure; no body shows it. It believes the Newton's root wherever the sense
agrees, and never asks whether it is the first. On a torus the first and third
crossings have one sense: tube radius 1 grown by 0.109, a line whose crossings go
from (−3.35, −1.77, 2.20, 3.20) to (−5.13, −3.48, 0.03, 1.82), corner 0: it gives
0.028, two crossings on. A cone gave 117.0 for −2.64. Of 1500 random lines each:

| wall | line slides up to 1 | up to 2 | main's Newton wrong |
|---|---|---|---|
| torus | 2 wrong, 43 no root | 2 wrong, 214 no root | 154, 453 |
| cone | 0 wrong, 41 no root | 3 wrong, 136 no root | 121, 240 |

Slides are per axis, in tube radii or units. At slides up to 0.3 there are none
wrong in 400 of each kind, cylinder and sphere included. So it is far better than
main, and the corner's pairwise agreement stands behind it, but the doc comment
("otherwise the first crossing from `seed` that does") reads as if the first were
always the answer.

### NOTE

7. `crates/geom-brep/README.md` O4 states both rules without the exceptions of
   findings 1 to 3. CLAUDE.md asks for a *Not yet* beside the rule, with a link.
   BY-INSPECTION, sure.
8. `kept_root`'s reach: "a corner past that has run through the whole edge" is not
   so for an edge that grows. It can only refuse. BY-INSPECTION, likely.
9. `Incident::ran` is empty where the edge has no certified curve, and the `zip`
   then drops the corner's candidates without a word. I found no way to get there,
   since `plan_edge` refuses such an edge first. BY-INSPECTION, unsure.
10. The 60° by 2.5 mm body of the new row refuses `NoBranch` natively and
    `MovedCornersPass` from STEP. DEMONSTRATED, sure. The row does not say so.

## The claims

1. **Held.** 315 bodies built on head from random specs, plus 95 in the angle
   sweeps: each within 1e-7 (and the kernel's own pad) of a quadrature over the hole's disc that uses no
   kernel code (typically 1e-10), and tier 3 green. Up to 40 points each about the
   moved loops, half of them at the tips, all placed on the right side by
   `point_in_solid`. Covered: 15° to 90°, r 0.5 to 8.5 mm, offset axes, one to
   four seams on the hole and one to three on the run, at any angle, tees and crosses, blind and tapered
   holes, a cone, two holes, opened shells, single walls moved in and out.
2. **Fell at the function, held on every body** (finding 6). Near a touch and past
   both crossings it refuses.
3. **Held** for cylinder, sphere, torus and cone in the survey above, walls moving
   both ways. A radius moved past zero refuses at the mint. A cone moved past its
   apex and a closed carrier's crossing: read, not run.
4. **Held** that it is not believed wrongly and that it ends: it reads once more
   and never loops. **Fell** as a mend: finding 1.
5. **Held** that a wrong arc refuses, for the seam counts above.
   49 bodies whose seams pass or meet all refuse, and still do with either half of
   the test, or either part of `others`, removed: what stands behind catches them.
   It also refuses right arcs: findings 1 and 2.
6. **Held** on the survey: no body that main offsets is refused. I did not aim at
   the axial door or the planes' door.
7. **Held for the 15**: the arithmetic is right, and the 60° body shells at
   0.20 mm and refuses at 0.25. **Fell outside the grid**: of 104 native refusals
   on head I count about 23 whose seams keep their order round the loop, by a
   check that reads only the first hole. Findings 1 to 4 are their classes.
8. **Held.** Of 115 bodies sent through STEP, 103 read back and could be shelled:
   82 build both ways and 21 refuse both ways. The other 12 were refused by the
   import, on `importgate`'s march-exit reading or on an in-band length.
9. **Held.** Native, main to head:

   | survey | specs | both build | only head | only main |
   |---|---|---|---|---|
   | drilled rods | 116 | 59 | 29 | 0 |
   | other bodies | 70 | 53 | 6 | 0 |
   | thin holes, close seams | 150 | 74 | 20 | 0 |
   | single walls and openings | 90 | 63 | 11 | 0 |

   No volume was wrong on either.
10. **Held for what the body names, not for all.** Each of the three mends out, or
    `kept_root` reading the other side, turns at least one body row and, but for
    the first mend, a unit row red. Each half of the arc's test turns only the unit
    row red. Finding 5 has what turns nothing red.
11. **No cost that I can see.** Release, three runs each, main then head, in
    seconds: plain rod 0.003 to 0.006 and 0.006 to 0.007; tee 1.13 to 1.16 and
    1.18 to 1.24; square drilled rod 2.5 to 2.8 and 2.5 to 3.5; 45° drilled rod
    2.8 to 2.9 and 2.5 to 3.0. The tee is about 6% slower, inside the noise of
    this box or near it.

## Deviations

- *Reported*: the 15 refusals, the false sentence at 60°, the import that refuses
  at 25°, and that the mutants ran before the last merges.
- *Silent*: that the first and third causes are mended in part (findings 1 to 3).
  The row that this work answers says "Three readings were off, each its own
  cause", and nothing filed keeps what is left of the third.

## Rubric

- **Idiom and structure: 4.** The three mends sit where each reading is made, and
  each fails towards a refusal. The parallel `ends` and `ran` are the weak spot.
- **Test quality: 3.** The rows pin real bodies to closed volumes and the main
  mutants go red. Finding 5, and each cause has one pose on the native side.
- **Doc and comment honesty: 3.** Careful and mostly exact, but findings 2, 4, 6
  and 7 state a heuristic as a rule.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only for the filed rows. **The two that
matter most are marked.**

- **[most] Q1. Two readings of "runs forward, by less than a turn" stand side by
  side.** `runs_forward` and the `ahead` closure in `on_its_turn`
  (`replace_face.rs`) decide the same `MovedEdgeRun` and ask the same two
  questions, one at `speed_inf` or the start's speed and the other always at the
  speed of the run's start. The audit table has to give them two rows. If they part
  in the band, one names the edge as in order and the other refuses it. Sure that
  they are two; unsure that it can bite.
- **[most] Q7. `Incident::ends` and `Incident::ran` are parallel vectors joined by
  `zip`**, in an order that a comment keeps ("in `ends`' order"). One entry per end
  would hold it by type, and could not go short (note 9). Sure.
- Q1. `offset_axial::on_the_old_turn` and `replace_face::on_its_turn` answer one
  question, which turn an end is named on, by two rules (nearest the old span;
  the arc that holds the middle), under nearly one name. Neither mentions the
  other. Likely.
- Q1. The drilled-rod fixture and its closed volume are written twice:
  `drilled`, `taken` in `a_drilled_rod_read_back_shells.rs`, and `slanted`,
  `tee_volume` in `shell_pipe_tee.rs`. `sweep::test_support` is in reach of both.
  Sure.
- Q1. `on_loop`'s `middle` spells out `Curve3::mid_point`. Sure, small.
- Q7. `kept_root` takes `(edge, span)` beside `carrier`, and its one caller passes
  the same carrier as both. Sure.
- Q2. `kept_root` and `on_its_turn` carry arguments about as long as their code,
  and `kept_root`'s is where the "first crossing" claim outruns it. Likely.
- Q4. `corners_in_order`'s comment says that each door names its ends on the old
  edge's turn first. For an open arc of a loop no door does (finding 1). Likely.
- Q7. `plan_edge` grows a `corners` slice that every call but one passes as
  `&[]`, for a second pass that re-plans the whole edge. Unsure.
- Q3. `a_loops_arc_is_named_where_it_is_its_own` ends by asserting `runs_forward`
  against `own > 0.0`, which no arc in its table can use to test the turn. Sure.

## What I ran, and what I did not

Ran, in release: the prober on 426 random specs on main and head, 101 more on head
in the angle sweeps and traces, nine mutants switched by an environment variable
on five of the PR's bodies and (five of them) on 49 refusals, and the timings.
In dev: the PR's three new `topo` unit rows under the nine mutants, and my survey
of `kept_root`. `work.py lint` passes.

Not reached: the PR's own `sweep` and `step-import` test binaries (I ran their
bodies through my prober), the whole suites, clippy, other tolerances, the interval
scalar, spline walls, a hole through a ring at body level, and the axial and
planes' doors. My first run of the single-wall specs had the hole's move with the
wrong sign in the prober; those were run again, and only the second run is kept.

Isolation: I opened none of the places that the brief closes.

Start 14:16 UTC, end 16:47 UTC, 2026-12-26: past the two hours, most of it
builds. Tokens, from my own transcript a few calls before the end: input 102, output
54048, cache write 2717231, cache read 7585094.
