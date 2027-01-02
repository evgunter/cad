# Third look at PR 11562: the head with 12424 and 12431 in

Head `acc8d5747e1246f7f10fe4d4e72fa38c59013e95`. "Main" is its merge base,
`7c20fec5a28`; "before" is `dafc1455108`, the head of the second look.

**Verdict: APPROVE.** No MAJOR: nothing is lost to this PR, no wrong body, and the
join holds one rule. One MINOR: two new tests do not hold what they say (1).

Runs are at optimisation level 1 with debug assertions on.

## MINOR

**1. Two new tests pass without the arm they name. Confirmed.** Each says "Red at
1e-6 if" its arm goes. With the arm out, both pass at 1e-6 and at 1e-9:

| Test | Arm taken out |
|---|---|
| `a_small_side_bore_into_a_through_bore_reads_back` | `served_pair`: a branch that does not certify is passed over (made an answer, at the first ball alone and at every ball) |
| `an_upright_hole_and_a_leaned_one_across_it_read_back` | `cut_beside`: an end with no foot counts as cut |

They may have held before 12424 was merged; I did not build that. None of 150
files that only this head reads is lost without either arm. **Fix:** a case that
needs the arm, or the text corrected and the arm's reason given. Neither can let a
wrong body in: each only chooses between refusing and asking another ball.

## NOTE

**2. Main has lost a body since the second look, and this head with it.**
`bored-ball/full.step` (20 kB, full print): a thin rod cut to length by a ball,
which I first called a bored ball. Refused from 1e-7 to 2e-6 with "a solid's volume
could not be computed ... a face's contribution is undecided". At 1e-9 it reads. Main read it at 1e-7 and
1e-6 at `c6438114eef`, and refuses it at `a3dc59d7885`. Not this PR's, and not
bisected: 533 merges lie between.

**3. Three more arms of the search are held by no test**: a later seed's refusal
passed over (`read_section`), a wider ball's refusal passed over (`read_section`),
and a wider ball that lists no branch for the edge passed over (`served_pair`). The
same 150 files all read without each. Same harm as in 1: none.

## My draw

Every body read has the native body's counts and face kinds, and a volume inside
the bounds of the two and the file's stated uncertainty.

| Set | Readings | Here | Before | Main |
|---|---|---|---|---|
| rods, cones, balls, lofts, 1e-9 | 840 | 583 | 579 | 290 |
| the same kinds, 1e-6 | 1,050 | 807 | 805 | 502 |
| the same kinds, 3e-8 | 280 | 186 | 186 | 113 |
| the same kinds, 1.37e-12 | 55 | 34 | 27 of 46 | 20 |
| lofts with posts, 1e-9 | 450 | 40 | 39 | 35 |
| lofts with posts, 1e-6 | 645 | 147 | 135 | 132 |
| those lofts, 8 other stated uncertainties, 1e-9 | 352 | 336 | 332 | 318 |
| sound cone tips, 1e-9 | 875 | 783 | 761 | 416 |
| sound cone tips, 1e-6 | 675 | 659 | 637 | 387 |
| sound cone tips, 1.37e-12 | 295 | 264 | 258 | 128 |

- **Lost:** against main, none. Against before, the five readings of note 2.
- The ten loft readings that the second look had as lost to main all read now.
- **C's cross hole at 8 digits** refuses at 1e-9 and reads at 1e-6, as before.
- **The 1.53 m tip** refuses at 7 and 8 digits at 1e-9, in the same words.
- **Time:** six slow files, alone on the machine: from 3% faster than main to about
  a fifth slower.

## The join: one rule

- The sweep that counts a section, the march, the finer march of a branch that does
  not certify, and the coverage check of debug builds all take one ball,
  `pose.domain()`. The edge's own ball (`pose.region()`) is left for levers, and for
  closed forms that no ball cuts. So 12424's ball is the one that this PR widens, and
  there is no second.
- A cone's tip between the two balls is judged against the wide one, in the listing
  and in the march.
- **Drawn:** 720 random pairs (rod and rod, cone and rod, cone and cone), the wide
  ball set to graze a loop of the section from either side by 0 to 1e5 ε, at ε 1e-9,
  1e-8 and 1e-6. 233 answers, each held against the whole section: no piece missing,
  none extra, none past the ball. 487 refusals, 485 of them the sweep's own reading
  of the sphere, which the import passes over, and 2 out of work.
- An earlier 65 had one "a listed cut end lies on a closed branch", which is the row
  `a-branch-that-leaves-the-ball-within-one-step-is-not-seen-to-leave`. In
  `served_pair` the next ball is then asked.
- By reading: the pose's levers stay the edge's own, and `spline_trim` is now the one
  reader of a spline's stretch, answering what main's `taken` did as well.

## The fixes since the second look

| Commit | |
|---|---|
| `00611978911`, a short flat edge's plane | Good. It only proposes the plane, and the unit row catches its removal. |
| `bf27d2cc2d0`, a spline wall asked from four places | Good: answers finding 2 of the second look. |
| `eb880014ebd`, arms out and two held | The arms are out, and nothing is lost; for the two held, see 1. |
| `bebe80ad07e`, the lofted post | Holds: red at 1e-6 with the middle alone. |
| `46b41a824d2` | Rows only. |

## Mutants

Against step-import's unit rows for the build, the trims and the charts, and 40 of
its tests at 1e-9 and 1e-6.

| Mutant | |
|---|---|
| the edge's ball for the wide one: cone sweep, cylinder sweep, cone march, cylinder march | caught, all four |
| the sphere's own reading taken as an answer | caught |
| a spline wall asked from the middle alone; its step in the band taken as an answer | caught |
| a short edge's plane not read off the whole | caught |
| a curve that goes over itself: its one run taken as the trim; not looked for | caught |
| the segment held to its section at any distance | caught |
| the two of finding 1, the three of note 3 | live |
| the edge's own ball not asked last | live here; `section_domain`'s unit row pins it |
| the finer march over the edge's ball | live |
| one pass found twice; the trim left out of the runs | live |

## Not done

The full suites of step-import, geom-brep, topo and sweep on this head. CI there ran
4 of its 23 checks. Whether the finer march's mutant can matter: no case of mine
reaches it.

# The last commit: `f7a761b07e914536053d5349433b5aa563dad7e1`

**Verdict: APPROVE.** Findings 1 and 3 are closed. Compared with `acc8d5747e1`; the
head also has a merge of main in it (`52ae9792ade`).

**Read.** The four arms removed each only chose between refusing and asking again, so
taking them out can only refuse sooner. What is left passes over two things: a
reading of the ball's own sphere, and a branch that does not certify. An end with no
foot on the branch now answers, and the check of the printed edge refuses it.

**Run.**

| Files | ε | Result |
|---|---|---|
| the 150 that only the last head read, and 73 that main reads at `7c20fec5a28` and did not in my earlier runs | their own, 1e-9 or 1e-6 | all 223 read |
| the same 223 | the other of the two | 198 read, the same as before |
| all three sets of lofts, which the seeds' arm touches | as above | 523 of 1,447 read, the same files as before |

No file is lost or gained, and every body has the same counts and face kinds and a
volume within the bounds.

**The two tests hold what they say.** With an uncertified branch taken as an answer,
`a_small_side_bore_...` is red at 1e-6. With one pass named twice,
`a_pass_between_two_stops_is_named_once` is red.

Not run: the full suites, which are the gate's.
