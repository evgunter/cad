# Conic root slacks: the fix pass, read again

Head `22c3ef5aca`, against main `bbff9690f1`, which is merged into it.
Nothing later was read. The first report is `report.md` beside this one.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. **No wrong answer was found on a cone**, in about 936,000 aimed
arcs at three ε, most of them of kinds that neither side had aimed. Main
answers about 62,000 of the same arcs wrongly. No whole Boolean that main
builds is refused. No crossing is passed over at `Interval`.

What is left: one mutant that a new row names is green (MINOR-6), and one
sentence of the PR body on `Interval` is not true of this head (MINOR-7).

## What became of the first findings

| Finding | Now | How I know |
|---|---|---|
| MAJOR-1, a cone's ends unread | **cured** | My own draw again (families 5 and 6, 3,000 conics each, seed 1): 0 wrong at each ε. Main has 1,603, 1,182 and 1,680 wrong at 1e-9, 1e-6 and 1.37e-12 |
| MINOR-1, `Interval` refuses for a root elsewhere | **cured in part** | A bracket is the window now. About 1% of clear arcs still refuse at 1.37e-12, and a few at 1e-9 (MINOR-7) |
| MINOR-2, kind swap green | **cured** | The held marks cleared: `bracket_rows` is red at each ε, with 30 other rows at 1e-9 |
| MINOR-3, exchanged brackets green | **cured** | The held list reversed: `bracket_rows` is red at each ε, with 10 other rows at 1e-9 |
| MINOR-4, a row that skips refusals | **cured** | Read: the first-harmonic row panics on any refusal of its 81 depths. It passes at each ε |
| MINOR-5, a GERM row left open | **cured** | Read: closed, with its rows named |
| NOTE-1, torus arcs rightly refused | stated | In the PR body |
| NOTE-2, `start` acts only at an enclosure | stands | Nothing was asked |
| NOTE-3, rows red at 1e-6 on their own fixtures | already filed | `no_certified_miss_on_a_graze` is still red there, on a fixture's radius. GREEN's rows name it |
| NOTE-4, volumes that do not add up | **argued down, rightly** | Below: both of my pairs are right bodies |
| NOTE-5, four roots on a torus | stands | An oracle's limit, not the door's |
| Style 1, 4, 5, 6, 8 | cured | Read |
| Style 2 | cured where named | Read, with floors on two cone sweeps (NOTE-8) |
| Style 3, 7, 9, 10 | not addressed | 10 in part: two doc lines wrapped, two new ones not |

### NOTE-4, measured finer

| Pair, ε 1e-6 | Resolution | Union | Expected from the other volumes | Miss |
|---|---|---|---|---|
| ball × frustum | session's | 2.470927420 | 2.471565643 | 6.4e-4 |
| | 1e-6 m | 2.471571798 | 2.471571798 | 2e-11 |
| slab-cut rod × rod | session's | 6.665620242 | 6.665618942 | 1.3e-6 |
| | 1e-6 m | 6.665618927 | 6.665618942 | 1.5e-8 |

A wrong body can still add up, so I integrated the ball ∩ frustum on its
own, as a stack of two-circle lenses: 0.05945826, and the body's is
0.05945835. The implementer's reading of the first pair holds, and it holds
of the second, which it did not look at.

## New findings

### MINOR-6. A row names a mutant as red that is green — sure, DEMONSTRATED

`bracket_rows::an_arc_clear_of_every_crossing_is_answered_over_an_enclosure`
(`bracket_rows.rs:162`) says: "Mutants: the residual read over the root and
not at its bracket's end, red". I put that back at `half_angle.rs:834`, as
`let at_root = residual(root);`:

```
±0e0: 753 arcs, 0 refused
±2e-13: 753 arcs, 0 refused
test result: ok. 1 passed; 0 failed
```

All 659 `curve_face` and `half_angle` rows are green under it at 1e-9, and
so are the cone, bracket, ellipse and gap-end rows at 1.37e-12. At 1e-6
the only red is NOTE-3's, which needs no mutant. The row's second mutant,
the whole stretch as the window, is red (27 of 753 arcs).

The reason is that the two cures overlap: a root that is not read now
leaves its bracket as the window, and that is off a clear arc. So nothing
holds the first cure, and it matters. On my draw of 180 conics against
walls and spheres at 1.37e-12, the mutant refuses 86 of the 309 arcs that
the head answers on exact inputs, and 33 of 250 at ±1e-14. A row would
ask for a crossing that is *on* the arc.

### MINOR-7. The PR body's sentence on `Interval` is not true of this head — sure, DEMONSTRATED

The body says: "about 1% of arcs clear of every crossing are refused at the
least ε, where inputs 1e-14 wide cannot settle the reading. None is at 1e-9
or 1e-6."

Counted: arcs against walls, spheres, tori and cones that main answers with
no meeting, which stand more than 0.05 rad from every root, and are refused
here.

| ε | exact inputs | ±1e-14 | ±1e-11 |
|---|---|---|---|
| 1.37e-12 | 26 of 1,706 | 27 of 1,962 | not run |
| 1e-9 | **2 of 1,785** | **9 of 1,777** | 20 of 2,121 |
| 1e-6 | 0 of 1,857 | 0 of 1,857 | 1 of 1,853 |

- **It happens at 1e-9.** Key `1 27 61`: a circle against a wall, the arc
  `[2.5805, 2.7501]`, its roots at 5.405 and −0.242.
- **It happens on exact inputs, so their width is not the cause.** By
  reading, the cause is the search's own scalar. `roots_between_extremes`
  (`circle_roots.rs:226`) starts from the azimuth of the extreme, which at
  `Interval` is an enclosure, wide where the harmonic is shallow. Every
  midpoint is then as wide, and the residual there cannot show a sign. For
  that key the residual reads `[−1.03e-5, 9.8e-6]`, on a turn where it is
  never more than 4.7e-7 in size.
- **The larger loss is not on clear arcs, and the body does not say it.**
  An arc with a crossing on it is refused where its own residual reads so.
  Of the arcs against a parallel torus that main answers, this head refuses
  174 of 925 at 1.37e-12 and ±1e-14, and 196 of 973 at 1e-9 and ±1e-11. It
  gains 338 and 216.

None of this is a silent miss, and the lane gains more than it loses. What
to fix here is the sentence. The wide start is a row to file.

### NOTE-6. Circles are refused for want of pieces too — sure, DEMONSTRATED

The body and
`work/oneround/a-run-that-nearly-lies-on-a-surface-spends-its-pieces.md`
say that every right answer lost so is on an ellipse. A circle that touches
a cone within ε, on an arc with both ends inside the run beside the touch,
spends the 64 pieces as well, and is then refused over its whole span
(`PoseRung::Kappa` on `EndRunRead::Budget`): 10 right answers in about
105,000 arcs aimed at a touch. A circle through the apex loses 12 in about
105,000, on `CrossRead::EndOwed`: the end is on the cone, and the run to the
apex is not proved. The coordinator's acceptance covers these as I read it,
but the row should say "conics", not "ellipses".

### NOTE-7. The change cures a wrong answer that the body does not claim — sure, DEMONSTRATED

A touch on a cone whose run in band reaches one end is that end's meeting
(C5). Main always reads it as inside the arc: 361 of about 105,000 arcs
aimed at a touch. This head gives it to the end.

### NOTE-8. The floors hold against a lucky seed, and do not see the slack come back — sure, DEMONSTRATED

| Sweep | Floor | Least share answered, this head | On main |
|---|---|---|---|
| `certified_answers_hold_against_the_quadric_form` | 90% | 95.7% to 99.5% by ε | the same |
| `grazes_and_apex_passes_never_certify…` | 50% | 67.7% | the same |
| `an_arc_aimed_at_a_crossing_of_a_cone…` | 33% | 58% | 48% to 54% on my like draw |

The first two are over 75 runs (25 seeds at each ε), and the third over 40
seeds. No seed comes
near a floor. But main, with the slack, clears all three. So the body's
"now go red on one" is true of the 81 depths and of the shallow torus
poses, and is not true of the cone sweeps. A door that refused half of the
aimed arcs would pass. I would not hold the change for it.

### NOTE-9. Two sentences beside the new code are not true — sure

- `cross.rs`, `owed_ends`: "An end between the band's zero and its
  escalation from the apex never comes here: the pose refuses it."
  Demonstrated: 300 arcs of a conic through the apex, with an end 1.05ε to
  9.9ε from it, are refused by this pass and not by the pose. The answers
  are right, and the sentence is not.
- `half_angle.rs:1014`, `Located`: "Only a walk makes one". By reading,
  `placed_between` makes one now, for an arm that has no walk.

### NOTE-10. "None is newly refused" was measured before the cone's ends were read — sure, DEMONSTRATED

On the first review's draw, 2 of 18,000 whole turns are newly refused, both
on a cone and both rightly: a seam 9.6ε off the cone, and a touch 1.3ε deep.
Seven more are on my other draws.
"None that was right" would be true.

### NOTE-11. Near the apex an approach in the band's gap is passed without a word — likely, on main too

At ε 1e-6, five arcs that run by the apex come within 8.8ε of the cone
between their meetings and are answered with no window there (key
`8 754 4`). Four of the five are answered so on main. Not this change's.

## The seven questions

1. **My arcs again.** Above, 0 wrong. Newly refused and right: one, at 1e-6
   (key `6 814 1`, an ellipse on a turn short by 4.5e-7 rad, which the head
   cannot tell from a whole one). Six more have an end 1.00ε to 1.13ε or
   9.92ε off, so they are in the gap and refused rightly.
2. **The unit that is new stands.** Aimed for the first time: conics
   through and beside the apex at any angle to it, across both nappes, on
   either nappe, ends at a tangency from 0.01ε to 14ε deep, whole turns
   from a crossing, turns short of whole by 12ε to 0.1 rad, short arcs about
   a crossing, and half-angles of 1e-4 to 0.03 from either limit.

   | Cone arcs | Arcs, three ε | Main wrong | Head wrong |
   |---|---|---|---|
   | the first draw | 88,137 | 4,465 | 0 |
   | the new kinds | 528,838 | 32,732 | 0 |
   | circles and ellipses, new arcs | 319,479 | 24,643 | 0 |

   My oracle lets a meeting hold an end across a closed span's gap, as the
   filed row leaves it, so the one known case would not show.
3. **Nothing that a drawing makes is newly refused.** The table below.
4. **`Interval` passes nothing over.** 214,256 arcs in 11 families (exact
   inputs, ±1e-14 and ±1e-11, three ε): every crossing on an arc is a
   meeting or lies in a window. By reading, both changes are sound. The
   residual is monotone between the bracket's ends, so two ends on the
   surface put the root there. And an open bracket's ends carry proved
   signs, where a closed one still gives up its whole stretch. Dropping the
   root windows is red (two rows at 1e-9), and so is calling a closed
   bracket the window (`window_rows`, one).
5. **NOTE-4**: above.
6. **The rows.** A cone's end and run unread: red at each ε, both new rows.
   The apex's copy as the pose names it: red at each ε. The whole stretch
   as the window: red. The residual over the root: green (MINOR-6). The
   floors: NOTE-8.
7. **The PR body.** True of this head, but for MINOR-7, NOTE-6, NOTE-8 and
   NOTE-10. "Main answers 4 to 5% wrongly" is of that draw. Mine give 4% to
   8%.

### Whole Booleans

Four operations each, `f64`, head against main:

| Scenes | Built on both | Lost | Gained (operations) |
|---|---|---|---|
| a frustum cut by a slab near a rim, square or tilted | 420 | 0 | 0 |
| a hole through a frustum: central, off centre, breaking its side | 45 | 0 | 0 |
| a turned part (chamfer, two tapers) cut or drilled | 327 | 0 | 0 |
| a pointed cone cut near its apex, or drilled | 357 | 0 | 0 |
| a frustum cut first, then cut again or drilled (split) | 268 | 0 | 0 |
| a turned part cut first, then cut again or drilled (split) | 325 | 0 | 0 |
| a frustum and a sector whose arc nearly touches it | 1,174 | 0 | 348 |
| a frustum and a rod, or a ball and a frustum, nearly touching | 180 | 0 | 44 |

- "Built on both" means that both operands were made. That is 3,096 scenes at
  the three ε: 9,800 operations are answered here and 9,408 on main.
  **Nothing that main answers is refused.** No volume differs from main's by
  more than 1e-7 of the operands', and in every scene the four volumes add
  up to 1e-6 of them.
- At `Interval`, 80 sector scenes at 1e-9 and 1.37e-12: 0 lost, 12 gained.
- **What I did not see.** Scenes were cut off by time, and I checked that
  this hides no slowdown. 592 scenes of the first draw passed 3 s on this
  head, and pass 3 s on main as well. The 53 of the other draws that
  passed 90 s were run again with 400 s: three still do not finish, on
  either tree. Two scenes timed alone take the same processor time on both.
- These are random scenes of drawn shapes, placed near a rim, a tangency or
  the apex. They are not a user's drawings.

## Style

Exercised: Q1, Q3, Q4, Q6 and Q8. **1 and 2 matter most.**

1. **(Q1, sure)** `half_angle.rs:1017`. `Located`'s field `slack` now holds
   either a slack, whose ends are proved nowhere, or a bracket, whose ends
   are. The doc has to say which in five lines, and no reader can ask. The
   two differ in what may be read off them.
2. **(Q6, sure)**
   `work/oneround/a-run-that-nearly-lies-on-a-surface-spends-its-pieces.md`.
   "Six to eight", "1e-6 (one or more)": a count that its writer does not
   have. The same figures stand in the closed row beside it and in the PR
   body, and no row repeats the draw.
3. **(Q3, sure)** `cone_end_rows.rs:232`, `cone_rows.rs:596` and `:697`.
   The three floors are asserted, and no row's doc says that it has one, or
   why it stands there. The reason is in a VIGIL row.
4. **(Q8, sure)** `ellipse_rows.rs:360` and `topo/src/boolean/reduce.rs:4267`.
   Doc lines edited and not wrapped again, the class that the first report
   named.
5. **(Q4, unsure)** `tools/k-lint/tests/cli_contract.rs:259` still uses the
   retired `circle_torus_root_slack` as sample data.

## What was executed, and what was only read

- **The door at `f64`**: 13 families, about 1,070,000 arcs against my
  128-bit oracle, head against main at 1e-9, 1e-6 and 1.37e-12. It was
  extended for the apex and for a touch, and its extremes are now sampled
  finely about the apex.
- **The door at `Interval`**: 250 conics in each of 11 families and 1,320
  arcs or more in each. At `Dual`, the stored tangents of walls, spheres,
  tori and cones on whole turns and one arc, at 1.37e-12: the worst is
  4.7e-4 relative, against 6.6e-4 on main. The two sets of arcs are not the
  same, since the head answers more.
- **Nine mutants** on every `curve_face` and `half_angle` row at 1e-9, and
  on the cone, bracket, ellipse and gap-end rows at the other two.
- **`curve_face` rows on the head**: green at 1e-9, but for
  `a_graze_of_a_far_centred_conic_is_read_wrong_nowhere`, which is filed as
  red on main.
- `work.py lint` is clean.
- **Only read**: `profile`, whose sweeps now draw to the walls of the box,
  the snowman, the tracker rows, the README and the audit page. No suite of
  `topo`, `sweep` or `profile` was run on this head.
