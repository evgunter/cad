# Review of PR 10659 at `f700fc30d` (full: claims and style)

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 5 NOTE, 9 style.

The feature does what it says. Every flare of ordinary proportions that our verbs build onto a bend, and that exports,
comes back with its volume and face kinds, at three ε. Nothing that imports on the base (`4b7d32ab3`) changed. The two
circle functions held against exact distances. What to fix: the flare's height is asked at the wrong length, so long
fillets of ours finish, export and refuse (m1, with a one-line trial that fixes it), and the refusals misname the question
and withhold a lever that works (m2).

**No hosted test has run on this head.** The PR is a draft: lint, tests and slow set are skipped, and `gate ok` was
queued when I looked. The body says that `step-import`'s default set ran at 1e-9 only, and lists no whole run of
`geom-brep`. The gate has to run before a merge.

## MINOR

**m1. A long fillet that leaves the bend almost tangent finishes, exports and refuses.** `crates/geom-brep/src/section_circle.rs:171-181,
471` (`FlarePlane`, `height`). DEMONSTRATED, sure. The touch is told from the crossing by the circle's *height* off the flare's
centre plane. The walls' slope there is `height / fillet`, and what it moves at the rim is that times the pipe's radius.
On a fillet longer than the pipe's radius the height is clear of the band while the walls are tangent to well within ε.
Tube 0.25 m, bend rings 1 and 5 m, ε 1e-9, the union our own:

| fillet | heights at which the native body finishes and import refuses |
|---|---|
| 5 m | 2 ε |
| 10 m | 2 to 5 ε on ring 1; 20 ε seen on ring 5 |
| 40 m | 2 to 25 ε |
| 200 m | 2 to 100 ε |

57 of the 74 bodies that finished refuse. (At 1e-6 it is 58 of 75.) At 2 to 9 ε the reading is undecided. From 11 ε it is
read "crossing", and the certificate then refuses it: "the faces are not shown to cross (margin 6.875e-11 m of the
crossing angle ...)". So two readings of one question use two levers.
- No regression: the base refuses all 74.
- `[tolerance.boundary]` promises these files, and this PR takes the link off its *Not yet* list with no row left.
- `flare-slope-at-the-rim.patch` asks the smaller of the height and the slope at the rim. **All 74 then import**, each joint
  a shared row. The PR's own `a_bent_pipe_round_trips` tests stay green, and my written flares at 15 slopes from 0 to 0.8 rad
  still import. The ten `section_circle` unit tests pass too.

**m2. The refusal asks the wrong question, and withholds a lever that works.** `crates/step-import/src/build.rs:1020-1041`, `error.rs:96-104`,
`a_bent_pipe_round_trips.rs:1010-1036`. DEMONSTRATED, sure.
- *Wrong question.* The crossing reader is asked first and shares its readings with the touching one. So a flare meant to be
  **tangent**, 3 ε wide or aside, refuses with "whether an edge's surfaces cross along the circle ... move the
  edge's surfaces so they **cross** along it". What would answer it is that they touch.
- *Withheld lever.* Where only the height is undecided, the decision passes on either side, and a smaller tolerance decides it.
  My written flare with height 1e-7 m refuses at ε 3e-8 with only "move the surfaces", and the same file imports at 1e-9.
  `[tolerance.recourse]` asks for "tighten" there. `CROSSING_READING` passes on Zero alone, which is not true of this reading.
- The new test `a_flare_off_the_section_circle_refuses_in_band` asserts the wrong ending for the "along" case.

The margins stated are the real misses.

**m3. A sloped flare of ours, 0.5 or 0.9 ε off in width, finishes, exports and refuses, and no row says so.** DEMONSTRATED, sure.
Fillet 0.1 m, slope 0.4 rad: "the file's statements miss each other by 1.18e-9 m" (2.13e-9 at 0.9 ε). At 0.3 ε it comes
back. The same at 1e-6 and 1.37e-12. This is the ball's row
(`a-ball-of-ours-a-fraction-of-eps-off-a-bends-circle-does-not-re-import`) for another wall. That row, and the *Not yet* line,
name a ball alone. Widening both is enough.

**m4. A refusing Boolean on our own body is found, reported and not filed.** PR body, "Booleans". DEMONSTRATED, sure. See claim 6:
a brick through the joint of a pipe and its flare is plain modelling, and it refuses on the native body and mostly on the
import. The body says "I did not look into why", with no row. I found none by searching `work/` for `CrossingInsertion` and `OnPair`.

## NOTE

- **n1.** "Seven refuse on both, on an edge that a crossing could not be put on" holds of the native body alone. On the
  import four of the seven refuse as `EdgeUndescribed` (tangent drift on a torus), and the needle's three on the joint's shared
  row, whose chart image is refused (`FidelityV`). Sure.
- **n2.** A sloped flare on a whole ring finishes and **export** refuses it ("spiric: export tolerance not met"). It seems to be
  `work/export/spiric-step-spline-bound-is-second-order.md`'s, and not this PR's. Likely.
- **n3.** On a whole ring the native union refuses every tangent flare (`TangencyUnsupported`), so full turns are reached by no
  tangent body of ours. `path_sweep` refuses bends out of one plane (`NotPlanar`); only written files cover those. Sure.
- **n4.** Off by up to ε on a sloped flare, the volume comes back up to 2.3e-10 m³ away. That is under ε over the walls'
  area, so it is what `[tolerance.boundary]` allows. Sure.
- **n5.** `pipe_joint`'s `stated.shared(band)?` (`build.rs:1338`) cannot fail at the run's band: `section_circle` has asked the same
  candidates, edge and readings, and refused first. Only the second call, at the file's band, can. By inspection, likely.

## The claims

| # | result |
|---|---|
| 1 | **Holds at ordinary proportions**: 63 native bodies with one flare and 24 with two, a waist, S-bends or a flared bore came back at 1e-9 and 1.37e-12 (60 and 24 at 1e-6), none refused or changed. Rings 0.02 to 50 m, arcs 0.001 to 5.5 rad. **Fails for m1 and m3.** Full turns and out of plane: n3. |
| 2 | **Holds.** About 80,000 built pairs at each ε, up to 550 m from the origin, equal and nearly equal tubes, on or up to 1e4 ε off; and 240,000 nested, coaxial, parallel, linked and random pairs. No circle was over 1.01 ε off either wall, and every exact pair was found. Tangent circles: sine of the walls' angle at most about ε over the tube. PR 10471's fault is not here: nothing divides by a distance of centres. That it "crosses" at slope 1e-10 is m1. |
| 3 | **Holds.** Never both, and no change by operand order, in the same runs. `shared_section_circle` and `coaxial_tangent_circle` answered none of the answered pairs. |
| 4 | **Holds for what I ran.** All 134 committed STEP files: same outcome, census, volume bits and re-export. 79 imports of our own crossings 200 to 5000 ε off a circle, declared at 1e-7 to 1e-4 m, same on both. Sloped written flares, which this PR moves from refusing to importing, did not import on the base in any row that finished. |
| 5 | Misses real. Question and lever: **false**, m2. |
| 6 | Holds: only `step-import` calls them. The two that differ are not a defect of either geometry: both bodies hold the joint on one circle. The union stores it as `OnPair`, and cutting that edge asks a tangent description that a torus cannot certify (`TangentDriftUnargued`). The import stores a shared row, as `path_sweep` does. The weaker record is the union's: m4. All 21 Booleans on a *sloped* flare answer alike on both. |
| 7 | The named body imports, so the removal is right for it. What still refuses of this kind: m1 and m3 at import, neither filed. |

## Style

Exercised: Q1 to Q7; Q8 for the two source files. **S1 and S2 matter most.**

- **S1 (Q1, Q7), sure. Away from the P1 row, on balance.** `section_circle.rs:428-480`, `build.rs:948, 1336`. A seventh public function now
  answers the row's question. `flares` computes what the row asks for, one circle with its height, which says whether it
  is a touch or a crossing. The API then splits it in two by `Meets`, and import places the same four candidates
  twice, in two functions, and drops the first answer. m2's wrong question is the fourth fault of that hand-kept order.
  `stated_circle` is a step toward it: one rule for "the edge first, then the walls".
- **S2 (Q7), sure.** `section_circle.rs:125-139`. `PlacedCircle` gathers one optional condition for each kind of wall (`outside`, `flare`),
  each `None` for all the others, and `shared` runs through them. Which go together is held by convention. A
  third wall kind would add a third.
- **S3 (Q3), sure.** `a_bent_pipe_round_trips.rs:1010`. The test takes any `BuildEscalated` and asserts only a missing phrase. It cannot see that the
  question is the crossing's for a tangent flare, and it pins m2's second half as wanted. The taper's twin checks the
  predicate and the sentence.
- **S4 (Q4, Q5), sure.** `build.rs:1206-1212`: `tangent`'s doc still lists "the section circle two legs of a pipe share" and rests "no pair is of the
  last two kinds at once" on `shared_section_circle` alone. The flare's kind is not named. The header of `section_circle.rs:1-3`, and that
  of the test file (`:1-6`), have the same gap.
- **S5 (Q1), likely.** `section_circle.rs:438` (`flares`) builds a pretend `Section` with the wall's miss added to the radius, so that `miss` sums it.
  It is right, and it takes a derivation to see. `beside` is where a wall's section against a bend's is otherwise built, and the flare
  is not in it.
- **S6 (Q2), likely.** "In the centre plane, where the wall runs along the flare's axis" (`:43`, `:148`) states an exact fact, and the code reads
  it to ε of height. The gap between them is m1, and no comment says that a height is not a slope.
- **S7 (Q1), likely.** `build.rs:948-951, 1035-1040`. The edge's gap to the circle is read up to three times for one crossing edge: in
  `stated_circle`, in `section_circle`, and again after `running_with`.
- **S8 (Q1), unsure.** The new unit helper `read` and the ball's test each spell "how far a point is off a wall" by
  `implicit_residual / implicit_gradient`. One helper would do.
- **S9 (Q6), unsure.** `.config/nextest.toml:1167`: two new timings that nothing retakes, as in the siblings.

## Deviations

Reported: the default set at one ε; the gates that fail; the Booleans not looked into. The last is not scheduled (m4).
Silent: m1 and m3 against `[tolerance.boundary]`, m2 against `[tolerance.recourse]`.

## What I executed

Head and base in separate worktrees and target directories, optimised builds. `import-probes.patch` (native flares, ends, near
misses, long fillets, written slopes, the 134 files, off-circle crossings, Booleans) and `circle-fuzz.patch`. Head at 1e-9
throughout; native, ends and near also at 1e-6 and 1.37e-12. Base at 1e-9.
`flare-slope-at-the-rim.patch` is a trial, in a third worktree. No product code is changed on this branch.

Cut short or not run: the base's written slopes, since each marches to its cell budget; the native rows on the trial (24 back and none refused
when time ran out); the body's own suites; clippy; the docs gate; no mutants. My written bulbs were spindle tori, so bulbs rest on the native
rows and the PR's own tests.
