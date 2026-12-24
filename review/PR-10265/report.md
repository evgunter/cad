# PR 10265, full review

Two heads were reviewed:

- `7c7fe14da` (merge base `21523eaf2`), the frozen head of the brief.
- `c018bed8f` (main merged at `b5f71c32d`), the current head. The lane's own
  delta since the first was read. It removes `swept_region`, respells two
  matches, and changes pins, rows and the body.

**Verdict on `c018bed8f`: NOT-MERGEABLE-AS-IS.** M1 and M2 stand. Their code
is unchanged by the delta, and both were reproduced on the new head. M3 is
fixed. Each of the two goes away with a sign change (tried, below).

## The second head

**M1 on `c018bed8f`** (`crates/step-import/src/build.rs:1073` and `:1505`).
The same 46 exported bodies at ε 1e-9: 12 import, 34 refuse. 20 of those name
"an edge across a marched loop's start" and 12 say "the file is damaged".
With the feet negated on a loop run back, 44 import, and the other two stop
on an undecided meeting.

**M2 on `c018bed8f`** (`crates/step-import/src/normalize.rs:397`, unchanged).
All nine sphere zones still refuse without a seam.

**M3 is fixed.** `lever-doors.sh` and `cover-kind-match.sh` pass with
`GATE_BASE=b5f71c32d`.

**a. The custom shaft's export. The re-import may move it; the account of
how is wrong.** DEMONSTRATED, sure.

- *Could import keep it as printed?* No. `[import]` 2 builds every cache from
  the description, "no value the file printed becomes a cache".
  `[tolerance.boundary]` asks for a body within ε, and that is what I
  measured. So the movement is allowed.
- *It is not rounding, and it does build up.* Each trip moves the samples of
  the marched holes further the same way, by a step that grows, until the
  sum nears ε. Then it jumps back.

  | run ε | step, first trips | farthest from the first export | behaviour |
  |---|---|---|---|
  | 1e-10 | 2.0e-11 | 8.4e-11 | jumps back every 5 trips |
  | 1e-9 | 3.4e-10 | 1.0e-9 (just under ε) | repeats every 12 trips |
  | 3e-9 | 1.5e-11, about 5% more each trip | 2.9e-9 | 46 trips of drift, then a jump of 2.9e-9 |

  Ten trips at ε 1e-9 is less than one cycle. The volume holds to 1e-15 and
  the one vertex printed as moved moves 4e-19 m, so I read the samples as
  sliding along the curve (inferred, not measured).
- *The pin is looser than the principle.* The test allows 2ε between trips 2
  and 3 only. The contract is ε, and nothing I ran passed it. A pair of
  neighbouring trips also cannot see a drift.
- The body and the new row both say that the movement does not build up.
  That is true of ten trips at 1e-9 and false as a description. (MINOR)
- *One cause with `TAIL_TURBINE`?* Not the same mechanism, I think (likely).
  The turbine's movement is two corners, once, by 1.2e-12 m, and then it is
  byte-identical to trip 8. The shaft's vertices stay and its samples never
  settle, on a scale set by ε. What they share is broader: what import builds
  depends on the digits printed (a root's seed there, the march's ball here)
  and not on the description alone.

**b. `gripper_trigger` at ε 1e-6 and 1e-7. Typed, and half true.**
DEMONSTRATED, sure. MINOR. "whether the traced branch has left the domain's
slab is undecided", with its margin, is true. The rest is not. It goes on
"which the kernel does not yet construct ... the lane that would: a section
construction for this pair", and names
`an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses`. The kernel
does build that pair: the same edge passes at 1e-9. The row filed for the
real cause is not named, and neither is any lever. The custom shaft gets the
same text at 1e-7, and also at a run ε of 1e-8, which neither the body nor
the row lists.

**c. The two rods' allowance is fitted.** DEMONSTRATED, sure. MINOR. It uses
ε, a length, as a relative volume. Measured, against the volume pads the two
bodies already carry:

| ε | relative difference | difference, m³ | the two pads, m³ | allowance, relative |
|---|---|---|---|---|
| 1e-9 | 7.9e-13 | 2.2e-17 | 1.1e-13 | 1e-9 |
| 1e-7 | 1.4e-10 | 4.1e-15 | 6.4e-12 | 1e-7 |
| 1e-6 | 1.7e-9 | 4.8e-14 | 9.9e-11 | 1e-6 |

At 1e-6 the allowance is about 600 times what is needed. The pads would hold
it at every ε here, and `wild.rs` already uses a pad that way. They are not
tighter (about 3.5e-6 relative at 1e-6), but they are what the measurement
owes, where this number is not.

**d. A duplicate row.** NOTE. Main now has
`main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12`; this PR
files the same red again as `...-at-eps-1e-12`.

**The hosted gate on `c018bed8f`** had only its slow set finished (green)
when I last looked. Lint, kernel and closure were queued. The closure run
that was red on the first head failed on the cost of two `topo` rows this PR
does not touch.

**What the first head's findings become:** m1, m2, m5, m6, n1, n2 and the
style section stand, since the delta does not touch their code. m3 stands:
the shaft still reports the band's edge at 1e-6. m4 stands for the loop-start
row and the ring row. Claim 4 is dropped with `swept_region`. Claim 3's runs
hold, since the lane's change to `ruling.rs` is the same on both heads. S7
grows: `wild.rs` now has three special cases by file name.

Everything below is the report on `7c7fe14da`, with its line numbers.

# The first head

**No wrong body was found**, no base answer moved, and no file that imported
at the base changed.

## Findings

### MAJOR

**M1. A marched loop that runs back is cut in the middle of the edge.**
`crates/step-import/src/build.rs:1106` (`opened`) and `:1535` (`param_at`).
DEMONSTRATED, sure. Claim 6 is false.

`opened` takes its feet on `PeriodicNurbs3::whole_loop()`, whose doc says it
is in the stored data's own sense, "for a reading that depends on neither
the sense nor the parameter". `clamped_view` takes the loop's own, oriented
parameter. After `running_with` has turned the loop back, a foot at `s` is
the parameter `-s`. The cut then lands inside the edge, or, on a whole-loop
edge, away from its vertex.

Example, edge `#364` of a bored pipe: the edge prints on `-0.8697..-0.0718`,
the feet read 0.8697 and 0.0718, and the cut is at 0.4707, which is the
edge's own middle.

I exported 46 bodies the kernel built (24 crossing cylinders and cones, and
22 with a loop split by a slot 0.04 to 1.2 of the rod's radius wide) and read
them back at ε 1e-9:

| | import | refuse |
|---|---|---|
| base | 0 | 46 |
| head | 9 | 37 |
| head, feet negated on a loop run back | 43 | 3 |

With the sign corrected, the 20 split-loop bodies that import have the native
volume (relative difference below 1e-10). I did not record native volumes for
the 24 crossing bodies.

- 21 of the head's refusals are "an edge across a marched loop's start",
  the refusal that `a-marched-section-edge-across-its-loops-start-refuses-at-import`
  is closed for. The message (`build.rs:2856`) still names that closed row
  as the lane that would fix it.
- 13 are "no intensional description certifies ... There is no way through:
  the file is damaged; report it to the program that wrote it". The file is
  our own sound export.
- Of the three left, two miss by 2.4e-6 m on one edge (`loop_bore_01`,
  `loop_union_01`) and one is an undecided meeting (`ruled_23`). Not traced.

`param_at`'s `Periodic` arm, new in this PR, has the same fault: on a
reversed loop it answers the unreversed parameter. In `running_with` the
loop has not been turned yet, so I saw no wrong sense from it, but any later
caller with a turned loop gets the wrong place (`span_on` takes any carrier).

`two_united_crossing_rods_read_back` does not catch this, and neither does
TAIL_TURBINE: its edges are arcs of a marched loop, but it imports, so none
of them meets this. No test reads back an arc of a loop that runs back.

**M2. A seamless sphere band never imports.**
`crates/step-import/src/normalize.rs:397`. DEMONSTRATED, sure.

`mint_band` builds the sphere's seam with `sphere_meridian`, whose parameter
starts at the pole on `+axis` and grows as `v` falls. The seam is then
stated from the low rim to the high rim in increasing parameter, so it goes
the long way round, through both poles. The body refuses at rest: "a face's
boundary passes one point twice and crosses itself ... kernel defect or a
damaged file; report it".

Every case refuses: zones from -0.5 to 0.45, 0.7 and 0.8 of a unit ball,
plain, bored and with one pocket, and 63 of 63 legal statements of the bored
zone. The seamed statements import. With the meridian's axis negated, all
nine zones import at the native volume.

The PR body, `NormalizationKind::SeamlessPeriodicBand`'s doc and the
`normalize.rs` docs all say that a sphere band is minted. No test holds one,
and no row records the refusal.

**M3. Two gates are red on this head.** DEMONSTRATED, sure.

With `GATE_BASE=21523eaf2`, and on the hosted lint job:

- `lever-doors.sh`: `RAISED of_cover_within crates/step-import/src/build.rs: 0 -> 1`
- `cover-kind-match.sh`: `RAISED arm crates/step-import/src/entities.rs: 0 -> 1`
  and `crates/step-import/src/normalize/singularity.rs: 0 -> 1`

Both pass when no base is given, which would explain the PR body's
"`scripts/gates/` pass".

### MINOR

**m1. A legal ball with a pole inside its boundary refuses with "the
distance NaN m".** `build.rs:1601` (`held_gap`). DEMONSTRATED, sure. **Not
new:** 13 of 30 one-bound domes give it at the base and at the head. The PR
widens its reach to ringed faces (70 of 240 poses of a bored ball).

`held_gap` folds with `f64::max`, which drops NaN, so a carrier with a NaN
frame reads as distance 0 and is accepted as holding the edge. The carrier
comes from `generators_through` at a pole a rounding off its axis. With the
fold made to keep NaN, 0 of the 240 poses give this refusal. The text the
user sees is broken too: "if this distance is intended, , or, if it is not,
import with ε_in ≥ NaN m". No row records it.

**m2. The seam's margin is not certified, and its refusal can be false.**
`crates/step-import/src/chart.rs:233` (`blocked_azimuths`). Claim 5.

- DEMONSTRATED, sure: a ring 5.8 rad wide leaves 0.48 rad clear, and all 33
  statements refuse with "interior rings together cover every azimuth". The
  range is widened by a whole sample step (0.36 rad) on each side. Rings of
  0.6, 4 and 5.2 rad read right in 33 of 33 each.
- BY-INSPECTION, likely: the doc says an extremum between two samples
  "cannot pass" the longest step. That holds for circles and not for a
  spline edge with a spike between samples. `clear_azimuth` then compares
  with a bare `>` and no band, and nothing keeps the chosen azimuth out of
  band of a rim's vertex. I expect refusals from this, not wrong bodies.

**m3. `EdgeSection`'s lever did not work in either file that shows it.**
Claim 7. DEMONSTRATED, sure. At run ε 1e-6 the custom shaft reports
9.999999999456245e-6 m, which is the band's own edge, and says "it is
undecided whether the two are one", though nothing was compared for being
one. At the offered ε_in of 1e-5 it refuses elsewhere (`#351`).
`nearpolar_split` (2.16e-6 m) refuses again at 1e-5 with the opposite
advice. `[tolerance.recourse]` offers only what the verdict makes true.

**m4. Three closures say more than was done.** Claim 9.

- `a-marched-section-edge-across-its-loops-start...`: its done condition is
  the arc read "whichever way the loop's start falls". M1 is the
  counterexample.
- `an-edge-refusal-reports-a-distance-that-follows-the-band`: its done
  condition wants no cell undecided and the reading reported as what it
  read. The shaft meets neither. A new row does carry that remainder, and
  the closure says so.
- `step-import-refuses-a-ring-the-kernel-measures` says two oppositely
  winding bounds are read as a band's rims. True of the reading, but no
  sphere band gets past the mint (M2).

The ringed-cylinder row and the TAIL_TURBINE end-foot row are done as
stated. Neither has a "Done when", nor has the ring row, so the dispatch's
phrase fits only the first two.

**m5. One stated outer bound overrides every inference refusal.**
`crates/step-import/src/entities.rs:1707`. BY-INSPECTION, sure of the code.
`(Some(s), Err(_)) => Ok(s)` covers `OrientationContradicts` and
`NoUniqueOuter`, which are decided, as well as the undecided ones the claim
describes. No probe got a wrong body from it: the later gates refused.

**m6. `curved_bounds`' last refusal is false for one legal case.**
`entities.rs:2440`. BY-INSPECTION, likely. A rim beside a ring that passes
through a pole has one winding bound and one unread, and is told that its
bounds "bound no one region".

### NOTE

- **n1.** Several stated outer bounds whose geometry does not decide now
  refuse on planes too; the base took the first. The PR's rule is the better
  one, but it is a change of behaviour. No fixture turned on it.
- **n2.** The foot-structure row of the closed ring row's table lacks its
  closing `|`.
- **n3.** Hosted `test (kernel)` fails on
  `contact::tests::a_cover_records_the_piece_closest_to_the_band`. That is
  main's own red and has a row
  (`main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12`).

## The claims

1. **No wrong body: holds in everything I ran.** Every subset of outer
   flags, reversed restatements, rotated starts, both bound orders and every
   contradictory sense flip, on a ringed cylinder, frustum, cone to its tip,
   torus, torus band, bored ball, ball cap and ball zone. Contradictions
   refuse typed. Volumes were compared with the native body, not with a
   closed form of my own. The three third-party files match the PR's table.
   A cone band on the negative nappe was not run.
2. **Decided from geometry: holds, with m5 and m6.** No answer turned on
   bound order. By reasoning, a sampled polygon that misses a bulge can give
   a false "no unique outer" and not a wrong acceptance. I found no
   counterexample.
3. **Only refused sweeps change: holds.** Random and degenerate pairs with
   the ball's boundary placed on, one or two ulps off, and a few bands off a
   meeting, at all three ε:

   | | f64 | interval |
   |---|---|---|
   | same answer | 10793 | 3197 |
   | new answer | 4230 | 1248 |
   | **answer moved** | **0** | **0** |
   | panics | 0 | 0 |

   I checked the f64 new answers against a separate dense count of the
   section, except for pairs through a cone's apex. 110 differed at first.
   98 of those are explained by arcs that end at nodes, which my count does
   not join. Three are arcs shorter than my sample spacing; for one I
   checked by hand that its witness is inside the ball. The other nine are at
   1e-12 with cut points 2.1e-11 to 4.4e-11 m outside the ball, against an
   escalation edge of 1e-11. Some unmoved answers have such points too, so I
   read it as the cut's precision there and not as this change. Interval
   and apex answers were compared with the base only. The nesting step holds
   up to an ulp at the band's edge, where the outcome is another valid
   tiling (by inspection).
4. **The widened ball: holds.** 210 files (every STEP fixture in
   `step-import` and `step-export`, and 76 generated) at ε 1e-9, 1e-6 and
   1e-12, base against head. No body became a refusal, and every file that
   imported at the base kept its census and its printed volume.
5. **Seam margin: not certified** (m2).
6. **`opened`: false** (M1).
7. **`EdgeSection`: partly** (m3).
8. **The weakened pins: the turbine's is sound.** The second trip moves two
   of 1806 coordinates by at most 1.16e-12, and trips 3 to 8 are
   byte-identical, so it is a settling step and not a drift. The first trip
   moves 29 coordinates by up to 4.5e-2, with the volume unchanged; I did
   not find out why. I did not remeasure the `VOLUME_MOVE_MM3` allowances.
9. **Rows: m4.** M2 and m1 have no row.

## The gate

The hosted run (51512911895) is red: lint on M3, `test (kernel)` on n3. The
slow set and the mesh budget passed. Its interval, demos, python, viewer and
tools jobs were skipped, so the gate is not covered by it. The local
evidence does not cover it either, since the gate scripts were run without a
base.

## Style

Exercised: Q1, Q2, Q4, Q5, Q7. The first three matter most.

- **S1 (Q1), sure. `opened` and `param_at` against `PeriodicNurbs3`,
  `build.rs:1100`, `:1532`.** The curve type already keeps the sense in one
  place and says which door drops it. Import reaches past that to the stored
  base and works out parameters itself, a second and incomplete reader of
  the loop's orientation. M1 is what it cost.
- **S2 (Q1), likely. A bound's winding is read in several places.**
  `chart::image` samples it, `normalize::chart_direction` takes two samples,
  and `mint_band` reads it from the rim's axis, with a long comment on why
  sampling was wrong there. `topo::pcurves` has its own reading of a built
  body's loops, which needs a `Body`, so import cannot call it as it stands.
  `curved_bounds` now decides "band" from the sampled reading and
  `mint_band` decides the direction again from the structural one. Nothing
  makes the two agree.
- **S3 (Q7), sure. Outer, rim and ring are positions in a list.**
  `CurvedBounds` names the three cases and is then dropped. What travels on
  is `loops[0]`, `loops[0..2]` when `band` is set, and `ring_arcs(.., from)`
  with 1 or 2 passed by hand. A type that kept the rims, the outer bound and
  the rings apart would have made confusing them impossible, and the
  "internal:" refusal for a band without two rims would have had nothing to
  say.
- **S4 (Q5), sure. Docs that promise a sphere band.** `lib.rs`
  (`SeamlessPeriodicBand`) and the `normalize.rs` docs; see M2. The
  `mint_band` arms for four surfaces look alike, and only the sphere's
  parameter runs against `v`, which nothing there says.
- **S5 (Q4), sure. Comments made untrue.** `build.rs:2856` offers a lane the
  PR says is built. `blocked_azimuths`' "cannot pass" (m2). `sides_read`'s
  "where none does, no leaf ends there" (`ruling.rs`) is not true of
  `DividedCone`, whose leaves run where `smooth` is not positive.
- **S6 (Q7), likely. Sampling density carries correctness.** The seam's
  clearance now rests on `PER_EDGE = 16`, a number chosen for another
  reading. Nothing at the constant says so.
- **S7 (Q1), likely. A special case by file name.** `SETTLES_ONE_TRIP_LATER`
  in `wild.rs` has its own branch and an early `continue`, where a number of
  trips per file would be the same rule for all of them.
- **S8 (Q7), unsure. Errors as strings.** `curved_bounds` returns
  `&'static str`, so its callers cannot tell its causes apart and the tests
  match prose.
- **S9 (Q2), sure. Small things.** Doc lines left unwrapped, at about 105 to
  130 columns, in `lib.rs`, `normalize.rs`, `build.rs` (`swept_region`,
  `span_on`) and `ruling.rs`. `normalize.rs:78` still says "(M7-5)" where the
  PR removes it elsewhere.

## Deviations

- Silent: no sphere band (M2); split loops in one of the two senses (M1).
- Reported and accurate: the tube band, the spline wall, rings that cover
  every azimuth (though see m2), and the shaft at a coarse band.

## Ratings

- **Idiom and structure: 3.** `cut_at` is a small change to one ladder and
  moves nothing. Against it, S1 to S3.
- **Test quality: 3.** The ringed walls are stated many ways and checked by
  census and volume. But no test covers a sphere band or an arc of a loop
  that runs back, and both are claimed.
- **Doc and comment honesty: 3.** The remainders are mostly filed with
  numbers. The sphere band, the "whichever way" closure and the gates line
  are not true.

## What was run

- The first head's `step-import` tests with my probes added, in debug and at
  opt-level 2; the same corpus walk on the merge base.
- On `c018bed8f`: the generated bodies, the sphere zones, the shaft's round
  trips, the rods at five ε, the two coarse files, and the two gates. The
  third-party files and the statement sweeps were not rerun there.
  `import-probes.patch` applies to this head.
- The sweep comparison (`sweep-probe.patch`), three seeds at each ε at f64,
  and three at interval except where a run was stopped.
- `lever-doors.sh` and `cover-kind-match.sh`, with and without a base.
- Not rerun: the suites the PR body lists.

`import-probes.patch` adds switches read from the environment, all off by
default: `REVIEW_OPEN` (M1's sign), `REVIEW_FIX` (M2's axis),
`REVIEW_NANFOLD` (m1's fold), and `REVIEW_LOOP` and `REVIEW_NAN` to print.
They are there to show the cause and are not proposed as the fix.
`review_generate` writes the generated bodies and `review_corpus` walks
directories of files. No third-party file is included.
