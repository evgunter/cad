# Review of PR 10902 at `5c334f82bd3` (merge base `c60e1c6575a`)

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 6 NOTE.

No answer was found lost, flipped or wrong. One claim in the PR body is false:
escalations are added, on a cone, by both of its mechanisms.

## What was run

"Base" is the same binary with no cover read and no joined path, which by
reading of the diff is the merge base's reading. It is not a build of the merge
base. "Demonstrated" means run; "inspection" means read.

- **Random regions** (`probes/`, `logs/comparison.txt`): 226,352 points at the
  region doors, each read three ways: base, head alone, and head beside up to
  four points already placed. Cylinder, cone, sphere, ring torus and spindle
  sheet; line, circle and spline edges; holes down to 5e-8 apart; points in and
  near the band, by corners, on the mirror nappe and near the apex. 29,952 of
  the points are at `Interval`, over boxes of half-width 0 to 1e-3 in the query
  and, on the cylinder, in the holes' height. **0 flipped, 0 lost, 0 wrong
  against the chart.** Refusals that became answers were right wherever the
  chart's truth was clear of the band. No exempt reading became an escalation.
- **Slow `sweep` rows** with a shadow of base in the three doors. Of 137
  rows picked by name (holes, rods, tees, rings on curved walls), 59 finished
  green, 9 were stopped at a time limit and 69 were not reached: an unoptimized
  build. 215,148 readings: **none differs, none adds an escalation**, 431 carry
  fewer (`logs/sweep_shadow.txt`).
- **Faults** (`logs/faults.txt`): the PR's, and five of mine.
- **One figure** (`probes/review_pins.rs`, `logs/pins.txt`).

Not run: duals and `Sym`; spiric edges; edges stood off a sphere or a torus;
callgrind; the slow rows not reached above. The suites were not run again.

## MINOR

**M1. An answer can carry an escalation that it did not carry before**
(demonstrated; `region.rs` `read_path`, `Path::Joined`, and `meetings`). The PR
says "No escalation is added". In 12,512 cone points that base answers, 15 clean
answers gain one from the covers alone, and 54 with the joined path; 419 and 439
go the other way. Two causes:

- *Joined.* `door.aimed` reads the placed point through the cone's chart, and
  `AzimuthCut::Chart` escalates where that point's azimuth is in band: near the
  apex, or 1e-9 to 1e-8 m from the chart's cut. The path then answers without
  ever using the azimuth, and `read_in_turn` keeps the escalation. One such
  vertex marks every later one joined to it.
- *Covers alone.* An earlier path that an off-path edge used to set aside now
  answers, with its own undecided readings, where base answered from a later,
  clean path.

The answers are right. The cost is on the record: `k_stats` says that the
subdivision driver takes an escalation on a node's log as the reason that it did
not decide, so a leaf that certified at base could now fail to. It also occurs
at `Interval` (point boxes, `logs/comparison.txt`). That a real leaf is lost is
by inspection: no `sweep` row showed one. Asked: do not record the placed
point's azimuth where the path does not use it, and correct the PR's sentence
and the row's `## Closed` for the second cause. Row:
`rows.patch`, `a_placed_vertex_leaves_nothing_on_the_next_ones_record`, red at
the head and green on the base reading.

**M2. The row that states M1's claim cannot see it, and none compares at
`Interval`** (demonstrated; `ruled_region_rows.rs:2699`,
`an_edge_cleared_by_its_cover_is_one_the_leg_does_not_meet`). It asserts that
every kept escalation is one of base's ("nothing new is"), over one coarse
lattice at `f64` where that happens to hold. The PR's statement about a leaf
over a box has no row at all.

## NOTE

**N1. The `unreachable!` is reproduced** (demonstrated; `one_region.rs:423`). A
creased spline hole under half a millimetre across on a wall of radius 1 m
panics `door_side` as the filed row predicts. At one seed 123 of 1,200 points by
thin creased holes are refused this way, and 1 of 1,200 by holes with smooth
edges. Counts are identical at base, so the PR did not cause it. It is a
hand-built region: still no body is known. The filed row should say so, and its
"where every path is blocked" is too strong: `Evidence` ranks Blocked over
InBand, so one blocked path is enough where none answers. Row: `rows.patch`,
`a_crossing_no_path_could_place_is_answered_by_door_side`.

**N2. A vertex's refusal depends on which were placed before it**
(demonstrated). On cones with spline edges 12 refusals became answers beside
placed points, 10 without, and the predicate that a refusal names can change.
No answer did.

**N3. `CycleSides`' memory has no row of its own** (demonstrated). With the
wrong side kept (fault 8), the PR's five rows stay green; two `tier3_tests` rows
on a lens catch it by accident. Fault 10 is likewise caught only by an older
row.

**N4. The hosted gate has not run on this head** (checked). The PR is a draft:
its one `ci` run on `5c334f82bd3` is the "draft, nothing runs" one, every test
job skipped. "gate ok" there says nothing.

**N5. The margin's premise is the caller's** (inspection). Twice the band is
enough because an edge stands at most a band off its face. A public
`point_in_solid` caller who passes a band finer than the body's own could have
an edge cleared that the crossing used to land on. `[tolerance.epsilon]` has one
epsilon a run, so this may be out of contract; `past_twice_the_band` could say
whose premise it is.

**N6. Check 6 builds the region again for each singular point** (inspection;
`validate.rs`, the `door_region` call), so twice on a whole sphere, which is the
cost that `CycleSides` was made to remove.

To run the probes: apply `probes/instrument.patch` to the head, put the
checkout's absolute path for `REPO` in it, and copy `probes/review_pins.rs` to
`crates/sweep/examples/`. `rows.patch` applies to the head by itself.

## The claims

1. **Holds**, within what was run. By inspection the bound is sound for the
   whole edge and leg: a round leg counts as its whole circle, a line runs from
   its start to its end, and a NaN is not decided `Positive`. A skip records its
   verdicts and samples, not its escalations. No decision that an answer rests
   on was found to leave the record. Duals are by inspection only.
2. **Holds for answers. False for escalations** (M1).
3. **Holds.** Both legs clear of every edge that is no slit, the parallel passes
   the placed point, and an undecided or refused point is never kept. Seams, the
   band, the mirror nappe and the apex were all in the random points.
4. **Holds** (inspection, and the shadow above). Only `placed` varies with the
   vertex, and a cut starts with none.
5. **Holds in kind.** Edges crossed with my comb of pins, head against base:

   | pins | readings | head | base |
   |---|---|---|---|
   | 1 | 24 | 252 | 1,132 |
   | 3 | 120 | 668 | 4,204 |
   | 10 | 960 | 2,320 | 34,304 |

   My wall is two faces, so the counts are not the PR's. From 3 pins to 10 the
   crossings now grow 3.5 times, as the pins do, and the readings 8 times, as
   the pairs do. That supports the reason given. That the distances are half of
   what is left was not checked.
6. **Holds.** Every fault that the PR names turns the rows it names red.
7. The distances row says what is so, by inspection; its figures were not taken
   again. The `unreachable!` row needs N1's two corrections.

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- **Q1, sure.** `contain.rs:1506` (`CycleSides::of`) and `contain.rs:1210`
  (`curved_interior_placement`) now both choose a region door by surface kind,
  and `solid_contain.rs:1187` to `1266` does so a third time. Before, one
  function was "the one dispatch" and took a cut. A new kind has to be added to
  each by hand.
- **Q3, sure.** `ruled_region_rows.rs:2745` asserts
  `gained > 0 == (what == "cone")`: that the wall gains nothing. At
  `Interval` my cylinder probes do gain, so this pins the lattice and goes red on a harmless change.
- **Q1, sure.** `contains` and `contains_beside` are the same pair, with the
  same doc, in three doors (`ruled_region.rs:515`, `torus_region.rs:346`,
  `sphere_region.rs:325`), and `FaceRegion` then matches three arms with one
  body in both `cut` and `side`. The sphere also chains `joined` itself where
  the others get it from `region::walk`.
- **Q6, likely.** `PLACED = 4` (`contain.rs:1488`) is a tuning number with an
  argument and no measurement, and nothing takes the ten-pin figures again.
- **Q5, likely.** `Course::clear_of`'s doc (`region.rs:1192`) promises "or
  within the band of it", while its round implementation asks twice the band.
  Two margins under one name.
- **Q2, unsure.** `past_twice_the_band` has thirteen lines of argument for two
  lines of code, resting on premises (an edge's stand, a corner's gap) that
  nothing there names or checks. See N5.
- **Q7, unsure.** `validate.rs:10196` calls `surface_cycles` for `is_err()`
  alone, and the region's builder then walks the same cycles again.
- **Q7, unsure.** `placed` is a `Vec` with `remove(0)` standing for a ring of
  four.
