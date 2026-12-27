# Second look at PR 11562: a section searched past its edge

Head `dafc1455108`, merge base with main `c6438114eef`. **Verdict:
APPROVE-WITH-FIXES.** No MAJOR. I found no wrong or partial body in 3663
readings, and every test that fails here fails on main too. The fixes are a loss
the body does not name (1), a search that cannot help half its callers (2), and
refusal arms that nothing holds (3).

"Ran" is a build at optimisation level 1 with debug assertions on; "read" is the
source alone. `u` is a file's stated uncertainty. The question to Ev about SSI's
branch still stands before a merge.

## My draw against main

Bodies from the kernel's own Booleans (crossing rods, tapers, bored balls,
chamfered shafts, leaned holes, lofted walls), read back at full digits, at a
stated 1e-5 and 1e-6, and at 7 and 8 digits.

| set | readings | here | main | lost |
|---|---|---|---|---|
| rods, cones, balls, lofts, ε 1e-9 | 840 | 579 | 289 | 0 |
| the same kinds, ε 1e-6 | 1050 | 805 | 478 | 0 |
| the same kinds, ε 3e-8 | 280 | 186 | 109 | 0 |
| the same kinds, ε 1.37e-12 (small: slow) | 46 | 27 | 17 | 0 |
| twisted lofts with prism posts, ε 1e-9 | 450 | 39 | 35 | 0 |
| twisted lofts with prism posts, ε 1e-6 | 645 | 135 | 117 | 6 |
| those lofts, 8 other stated u from 2e-6 to 1.4e-4, ε 1e-9 | 352 | 332 | 318 | 4 |

Every body read here has the native one's counts and face kinds, and its volume to
4e-6 of itself. The last row was compared with main's readings alone.

## MINOR

**1. The second-fit loss is wider than the body says** (ran, sure). The body puts
all its ε 1e-6 losses down to the coarse march, and the second fit at 1e-9 only.
Two of my lofts (all 6 readings lost at 1e-6) import on main and refuse here at
`EdgeOnDescription`: the printed curve stands 1.17 and 1.39 u off the marched one.

- It is chance and not a trend. The same two files refuse on main at ε 1.3e-6,
  one also at 1.5e-6, and are read here at both. Over the set: 15 here, 23 on main.
- The kernel fits one section twice, each within ε of the walls, so two fits may
  part by up to 2 ε, and the file is ours. PR 11743 is expected to cure it; that
  was not run.
- **Fix:** say so in the body, and give the cause a row, as the coarse march has.

**2. For a spline wall the wider balls change nothing, and the same march is run
up to four times** (read, and ran on one file; sure). `section_of` hands `domain`
only to `section_closed`. A spline wall's lane never sees it, so `read_section`
(`build.rs:1016`) passes over a march in the band, runs the identical one at 1.75,
3 and 1, and refuses.

- On a file that refuses so, the margin is 1.206552780751569e-3 with the four
  balls and with the edge's own ball alone, digit for digit. The PR's own row says
  the same of `wall-2` 58.
- The comment there and `march_in_band`'s doc ("another region may place
  elsewhere") are false for `Ssi` and `FromMiddle`. No answer is wrong.
- **Fix:** ask a spline wall's pair once and drop those two arms. Or, better, let
  the turns move the seed for it, which is what the P2 row asks for.

**3. Five arms of the search are held by no test** (ran, sure). With each one
taken out, all 575 tests of step-import pass at 1e-9 and none of 93 files that
only this head reads changes at 1e-6:

- `served_pair`: a component that fails to carry is passed over (`:1807`); a
  tangency at a wider ball answers (`:1808`); any other refusal at a wider ball is
  passed over (`:1738`).
- `cut_beside`: an end with no foot counts as cut (`:2041`).
- `read_section`: a march in the band is passed over (`:1018`).

Each only chooses between refusing now and asking again, so none can let a wrong
body in. **Fix:** a row for each that has a case, and take out the rest.

## NOTE

**4. Native bodies are refitted, within their bounds** (ran, sure). At ε 1e-9
none of 172 bodies changes its counts or face kinds; some volumes move in their
last digits, by at most 1.4e-12. At 1e-6, 258 drawn, the most is 1.0e-8, and always
inside the stated volume bounds. Two chamfered shafts that main's Boolean refuses
at 1e-6 are built here; one has main's 1e-9 volume to 1.1e-10, the other was not
compared.

**5. No test holds `spline_trim`'s snap to the domain's end** (ran, sure). Without
it two of 93 volumes move slightly.

**6. Two reds of main have no row that names them**: `a_boolean_of_overlapping_drums::a_cut_by_round_pieces_near_each_other_...`
and `a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_...`.
Both fail alike on `c6438114eef`.

## In SSI's own commits (for its own PR)

**S1. NOTE. No test tells a march with no exit from one that stops at the ball
where the ball holds the section** (ran, fairly sure). With `BallExit` used in both
cases, step-import's marched rows and the `ssi` unit rows pass; geom-brep's larger
suite was not run with it. The other mutant, a
crossing pushed without `close_at`, is caught.

**S2. Nothing wrong found in how this PR uses them.** A march that closes only
backwards is now one closed branch, and a count that disagrees with the sweep's
still refuses.

## The claims

1. **The balls in turn: holds.** The counts and marches of each ball are whole on
   their own, an undecided one is passed over and never read as "absent", and an
   end with no answer refuses. The levers stay the edge's. With the edge's own ball
   alone, 64 of 93 readings are lost at 1e-6; with the clearance ignored none is lost
   and 16 volumes move slightly. The ladder's unit rows catch both, and also an own
   ball never asked and a sphere's reading taken as an answer.
2. **The crease rule: holds.** Every arm in the body's table builds its carrier
   from the faces (read). On edges of six bodies with smooth walls, a corner of 0 or 0.5 u
   imports with the same body and one of 1.5, 3, 10 or 100 u refuses, at the middle
   and beside an end. One edge takes my 1.5 and 3 u beside its end, rightly: that
   corner runs along the curve and stands 0.43 u across it at 3. Tests catch both
   always cutting and never cutting.
3. **`spline_trim`: holds.** On the same edges: vertices off by 1.5, 3, 10 and
   30 u, swapped ends and a print run backwards all refuse; 0.5 u imports. A print
   that runs past its end imports. One that passes its vertex and comes back
   imports with the right body or refuses, and never gives another body. Dropping
   the twice-run answer, the closed-start answer, the off-curve miss or the open
   curve's order is caught, and with the last two dropped the bad files I tried
   still refuse at a later check. A vertex on two passes takes the nearer, which
   has its P1 row.
4. **Against main: holds but for finding 1.** The cause given for the five is
   right, and I could prove it. Four of my readings are lost to it. I cut the
   printed curve of three of them at the edge's vertices and changed nothing else:
   main then refuses all three, with the margin this head has on the same cut file,
   digit for digit. It is no worse than main's: 4 refusals here, 6 there, of 352.
5. **Native answers: hold**, as in note 4. `replace_face`'s list of widths was on
   main already and only moved.
6. **Cost: level.** Six of the slowest files, alone on the machine: 103 s here, 91 s
   on main; the worst is 28 s against 22 s. Over all files both
   read, side by side, this head took less time in total at 1e-9 and at 1e-6. At
   1.37e-12 the slowest takes 175 s against 179 s.

## Tests run

| suite | result |
|---|---|
| step-import, ε 1e-9 | 575 passed, and 248 unit rows |
| step-import, ε 1e-6 | 574 passed, 1 failed: the corpus gate, main's |
| geom-brep, sections and marches, 1e-9 | 680 passed, 6 failed, the same six on main |
| topo, 1e-9 | not whole: 1450 passed; 7 failed, each with a row on main |
| sweep (the Boolean's), 1e-9 | not whole; every failure seen fails alike on main |

The last two were stopped by my time limits. Of sweep, the rows up to
`a_lofts_wall...` and part of the `bool`, crossing and section rows ran.

## Style

- `section_domain.rs`: the module text's paragraph on the widening is wrapped badly.
