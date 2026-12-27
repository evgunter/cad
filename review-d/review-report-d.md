# Review of `lathe/boolean-elliptic-wall`, D, E, F (head 124998cb8d0)

**D** (dba97c9197b..bce8675513a): **APPROVE WITH FIXES**
**E** (bce8675513a..3e3752aa986): **APPROVE WITH FIXES**
**F** (3e3752aa986..124998cb8d0): **APPROVE**

No wrong count, no wrong volume and no panic was found on the unfaulted kernel. What the fixes ask for is
a refusal that says something untrue (D1) and rows that would notice a fault (E1, D2).

Paths are under `crates/geom-brep/src/pair_section/` where no crate is named.

## The questions asked

**D, is the shrink a true floor in metres? Yes (read).** `S = (m/a)uu' + (m/b)vv' + dd'` with `m` the lesser
semi-axis is 1-Lipschitz and takes the wall onto the round cylinder of radius `m`. So `|dist(Sp, axis) - m|`
is at most the distance from `p` to the wall, for any `p`, and nothing about the cone enters. Apex inside,
slant and a far apex are all covered by the same line. It is a loose floor at a high ratio, which costs refusals
(D3) and never a wrong count.

**D, does the march find every component? In every pose tried (seen).** Balls against a count by rulings,
rings against a count of contour components on a grid, ratios 1.05 to 20: 60 poses at 1e-9, 200 at 1e-6
and 12 more, 0 to 4 loops, all counts right. One case looked wrong (1 against my 2): my grid was too
coarse, and at 4000 cells it gives 1.

**E, is the count ever 1 or 3, or 4 where 2 are true? No (seen).** 30 000 pairs over the three eps: 8000 at 1e-9,
8000 at 1.37e-12, 8000 at 1e-6, and 6000 more. Gaps 0 to 1e5 eps either side of a touch; nearly equal
sections moved, turned and scaled; ratio 1, 1+1e-6 up to 100; one inside the other; sections turned
against each other; a tilt inside the band's zero. Own count from the extrema of each section's distance
round the other, both ways. 0 wrong, 0 odd, 0 counted with a touch nearer than eps, 0 panics, and every ruling
on both walls. Every doubtful pose refuses by name, and the refusals reach out to about 30 eps, and to 300 eps for
near-equal sections at ratio 100. No pad at f64 stands in for a decision.

**F, is a true miss ever told as `Short`? By one wall's rulings yes, by the pair no case found (seen).**
See F1. The planted losses you asked for still panic: with the first seed dropped (`RA_FAULT=44`) all 27
two-loop cylinder pairs panic, at ratios 1, 2 and 8.

## MAJOR

None.

## MINOR

**D1. A ball let into an elliptic wall off every edge refuses as an unsupported pairing.** Seen.
`crates/topo/src/boolean/ops.rs:8389-8435` (the scan's last arms), `ops.rs:2502` (`section_pass_takes`),
`crates/topo/src/boolean/ops/interior_cuts.rs:161`.
A post of unit circle, height 2, leaned by v = (1, 0, 2); a ball of radius 0.15 centred on the wall at angle 4.0
and mid height; the ball's seam turned so that it misses the wall (turn 3 of 6 in `ball_turned`). Intersection
and difference refuse with `CurvedBooleanUnsupported`: "cannot yet work out where one solid's elliptic
cylinder face meets a face of the other solid: that pairing of faces is not supported yet. Recourse: reshape the
parts so every meeting is a plane against a plane, cylinder, elliptic cylinder, sphere ...". The recourse lists
the very pairing that was refused. The other 5 turns of the same ball build, with volumes that agree. The upright round
post builds at all 12 turns. Also a random pose: seed 2 case 11 of `tools`, ratio 6, all four operations, at 1e-6
and at 1e-9, whose round twin builds.
Since D the pair does have a section, so the comment "No arm of the section pass takes an elliptic
cylinder against a sphere" is stale. With the kind let into `section_pass_takes` (my `RA_FAULT=60`) the same
poses refuse truly: "the loop is certified, and cutting it in is not built". `interior_cuts::cut_in` takes a torus, a
cylinder and a cone there and not this wall. I found no tracker row that names it.

**D2. Four faults in D's new code leave every row green.** Seen, on 55 geom-brep rows and 47 lib rows named for
the elliptic wall and the pair sections, and on the ball and frustum rows of
`a_ball_and_a_ring_cross_a_leaned_post` at 1e-6.
  - `cones.rs:1166`, the partner's arm by the greater semi-axis;
  - `elliptic_marched.rs:48`, the lever by the greater semi-axis;
  - `cones.rs:737`, the form's slack dropped;
  - `ruling.rs:1047`, `Oval::residual`'s sign lost inside the wall.
Two more are green in the geom-brep rows and were not tried on bodies: `cones.rs:1054`, no axis to wind about, and
`ruling.rs:1046`, the residual four times too long (in my cone probe this one costs 5 more refusals of 60).
The levers matter most: a lever too long by the ratio reads an angle's zero as a crossing. Red as they
should be: the vector shrunk or not, the turn doubled, the second-order term dropped, and the greater radius
(faults 23, 25, 26, 27).

**E1. `farthest` without the distance between the centres leaves every row green, and it makes a false
coincidence.** Seen. `abreast.rs:184-198`. With `(c1 - c2).norm()` left out, about 120 of 2500 of my pairs, equal
sections moved apart, are told `CoincidentSurfaces`. No geom-brep row and none of the three `two_leaned_posts` body
rows turns red. The code as it stands is right; the case that a row lacks is two equal sections a clear distance apart.

## NOTE

**D3. A cone refuses more on a thin wall than on its round twin, away from any touch.** Seen. Of 300 poses at 1e-9,
38 refuse against 17 round. Of those with every margin over 1e4 eps, 14 against 3: 8 at ratio 40, 2 or 3 at ratio 8,
and the round twin's own 3. The predicate is `RulingRead::CutStraddle`, where a loop crosses the region's
ball. In words. The tracker's table says how near a touch each refuses, and does not say this.

**D4. The cone's sweep is about a hundred times slower than the round one.** Seen: the 300 poses took 409 s against 3.7 s
round, not split by cause. The repo's row
`a_frustum_combines_with_a_leaned_post` took 496 s alone at 1e-9 (opt level 1, a loaded machine), and the whole of
that file with the parallel rows 1458 s.

**D5. Bodies whose round twins build, refused in words.** Seen at 1e-6. Rings, seed 1: case 1 intersection and
case 3 difference refuse as `EdgeInFace { CarrierUnread }`, and both round twins build. This is the span of a spline
against the wall, tracked in `a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots`; the ring row in
the tree has an upright ring alone and does not meet it. A ball of 1.0 on a ratio 1.5 post (seed 2 case 1) escalates on
the fitted carrier's third limb; not compared with round.

**E2. Two of 180 parallel-post operations hand back a body that validation does not pass.** Seen: seed 7 cases 6 and 29,
the post cut from the tool, ratio 6, at 1e-6 and at 1e-9. The findings are `CensusUndecidable`, "a curved face of one is
within reach of the other". The round twins pass. The volumes were not read. I take it to be the known
gap (`an-elliptic-cylinder-face-is-not-read-by-the-embedding-or-clearance`), by reading only. That row says such a body
"passes its tiers at f64", and these two do not.

**E3. Three guards never fire.** Seen: the odd count, the arcs' standing off, and the arc's sign
(`abreast.rs:114`, `:128`, `:136`) change nothing over 5000 pairs when removed, and no row holds them. They are
sound as a last defence. Nothing shows that they work.

**F1. `Short` can hide a loss that was not reached.** Seen on one wall. The walk goes depth first and stops at the first
cell that runs out (`ruling.rs:3907-3910`), so the cells after it are never read. A rod 30 eps off a cone,
its second branch dropped: the rod's rulings say `Missed`, the cone's alone say `Short`.
`coverage_of_either` therefore still says `Missed`, at six frame turns. It needs both walls to run out before
the loss, and I found no such pose; five other turns ran past my 260 s or spent the sweep's cells. The tracker row
`a-boolean-of-a-thin-rod-30-eps-off-a-cone-panics-in-a-debug-build` says that a check short on both walls is
silent, and does not say that what it is silent about may be a loss in cells it never read. Over 60 other
pairs at 1e-6 (95 dropped branches, ratios 1, 2 and 8, round, elliptic and cone partners) every loss was `Missed`.
Faults in F's own code are caught: `Missed` told as `Short` turns 5 rows red, and the wide wall first turns the drill
row red. One is not: `coverage_of_either` answering `Short` where the second wall proves a miss (`ruling.rs:3579-3581`).

## Style

Exercised: Q1, Q3, Q4, Q5, Q6, Q8. Q2 and Q7: nothing to report. The class: *a new arm lands in the
geometry, and what stands on "there is no such arm" one crate up is not visited*. The two that matter most are S1 and S2.

- **S1 (Q4, sure).** `crates/topo/src/boolean/ops.rs:8389-8397` and the roster doc at `ops.rs:2478-2500`. Both
  rest on the pair having no section, which D ended. The premise is in prose and in a roster arm, so nothing failed to
  compile. D1 is what a user sees of it.
- **S2 (Q3, sure).** `cones.rs:1166`, `elliptic_marched.rs:48`, `abreast.rs:184`. Each picks one of two quantities that
  are equal on a round wall, and the rows cannot tell which was picked. The commit "The cone's bounds on an
  elliptic wall each have a row" is true of the bounds and not of the levers.
- **S3 (Q1, likely).** `ruling.rs:1005` `Oval` is a second type for the same section beside
  `cylinders.rs:211` `Section::Oval`. They hold different things (reciprocals and shares there, a frame and the semi-axes
  here) and the names do not say which is which.
- **S4 (Q5, likely).** `ruling.rs:3537-3554`. "To a debug assertion that asserts nothing then" is honest where it
  stands. The callers in `ssi.rs:4300` and `:4420` read as a check of every section.
- **S5 (Q6, unsure).** `ssi.rs:4403` states a calibration by its date, with the probe it came from not in the tree, so
  a later reader cannot run it again.
- **S6 (Q8, likely).** `cones.rs:705`. The unreachable's message, "pairs a cone with a cylinder or a cone", leaves out
  the elliptic wall that now comes the same way.

## What ran

- `abreast`: 30 000 pairs, as above.
- `marched`: 272 poses. `cones`: 1150 poses against roots on rulings (300 at 1e-9, 500 and 150 carried at 1e-6, 200 at
  1.37e-12). The few differences from my count are all an apex within eps of the wall, which the kernel names a node or
  a touch, rightly. Of the carried ones about 34 of 133 refuse, not compared with round.
- Bodies against a quadrature: 180 parallel-post operations and over 100 ball, frustum, ring and post operations at 1e-6.
  Six came out as wrong volumes, and **the fault was my quadrature's**: for one the closed form gives 0.968324017707282
  and the kernel 0.968324017707283; for the other a finer integral gives 2.60970570, as the kernel does
  (`post_volume.py`).
- The repo's 10 rows for leaned balls, rings, frustums and parallel posts at 1e-9: green. Clean run of the 102
  geom-brep rows: green.
- 22 planted faults. `python3 scripts/work.py lint`: 0 problems.

## Not checked

- The whole suites. Bodies at 1.37e-12, and at 1e-9 only a few.
- A loss hidden as `Short` by both walls, beyond six frame turns of one rod.
- The share of the cone's extra time by cause.
- Rings beyond five random poses: they take minutes each.
- STEP and Python surfaces, beyond reading F's leaf.

Probes, fault patch and logs: `/tmp/claude-0/s/048966761900/scratchpad/probes-d/`.
