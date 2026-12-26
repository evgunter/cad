# Review of PR 11690, "a spheroid face is read by every reader at rest"

Frozen head `a492b6c983a4911d1632eca4b3c01f56909f59c7`, the change alone
`e5b14b1a2b1f..a492b6c983a4`. The PR's body was read again at
2026-12-26T20:45Z: it is the text of 18:33Z, with its mutant table, and
the PR has no comments and no review threads. **The PR's head has moved
since** (to `5a2f057e0817`, 19:54Z). I did not read the new head: this
is a review of the frozen one, and a finding here may already be met
there. Everything below that says "ran" was run on this head in the
worktree of this report branch, with the probes in `review/probes/` and
the env-switched mutants this branch adds (`M8_MUTANT`; with it unset
every site is the head's code, and the head's 93 spheroid rows pass in
that build).

## Verdict

**APPROVE-WITH-FIXES.**

No unsound body was accepted by anything I ran: 3168 bodies with an edge
moved off its spheroid, 70 with a face's sense flipped (at three ε) and
every drawn bowl whose walls meet were refused, and every edge that the
pcurve door and the edge certificate both accept stands within 0.90 ε of
its spheroid by a 30-digit distance (at ε = 1e-6 over the 954 rows that ran). The distance bound, the contraction
and the curvature reading are right by derivation and by oracle.

What needs fixing is on the other side: sound bodies that the sphere's
twin passes and the spheroid's does not (M1, m1), and tests that do not
hold what the PR says they hold (M2, m2), which the author has in part
already found.

Counts: **2 MAJOR, 4 MINOR, 8 NOTE**, and 27 style findings.

## MAJOR

### M1. A sound thin-walled spheroid bowl is refused by the embedding, and its sphere's twin is embedded — DEMONSTRATED

- **Where**: `crates/geom/src/cover/carrier.rs:279` (`arc_forms`: a plane,
  a sphere, and `Meridian::of(surface)?` at `:309`, which a spheroid has
  none of), read by `crates/topo/src/clearance/part_distance.rs:1144`
  (`off_carrier_along`); what is left for a spheroid is
  `off_round_along` (`:1162`) and `carrier_floor` (`:196`), each a box.
- **Input**: `review/probes/sweep_bodies.rs`, `sound_bowls`: the upper
  half of the spheroid `(a, c)` less that of `(a − 0.001, c − 0.001)`,
  revolved by the revolve's own door, ε = 1e-9, asked of
  `topo::clearance::embedded` with the budgets the PR's own
  `a_spheroids_revolve_is_embedded` uses.
- **What happened** (tier 3 passes on every row):

  | radii | bowl | turn | embedding |
  |---|---|---|---|
  | (1, 1) sphere | poled, bored | full, 1 rad | **Embedded** (4 of 4) |
  | (1, 1.5) | poled, bored | full | `Refused(BandGap { SelfGap, separation: (0.0, 0.001) })` |
  | (1, 1.5) | poled, bored | 1 rad | Embedded |
  | (1.5, 1) | poled, bored | full | `Refused(BandGap …(0.0, 0.001))` |
  | (1.5, 1) | poled | 1 rad | `Refused(BandGap …)` |
  | (1.5, 1) | bored | 1 rad | Embedded |
  | (1, 10) | poled, bored | full | `Refused(BandGap …)` |
  | (1, 10) | poled | 1 rad | `Refused(BandGap …)` |
  | (1, 10) | bored | 1 rad | Embedded |
  | (10, 1) | poled, bored | full, 1 rad | `Refused(BandGap …)` (4 of 4) |
  | wall 0.2: (1, 1.5), (1.5, 1), (1, 10), (1, 100) | poled, bored | full, 1 rad | Embedded (16 of 16), as the sphere's 4 |
  | wall 0.2: (10, 1) | poled | full | `Refused(BandGap …)`; the other three Embedded |
  | wall 0.2: (100, 1) | poled, bored | full; poled 1 rad | `Refused(BandGap …)` (3 of 4) |

  The two faces refused share an edge, and the part read is a rim of one
  against the other wall, which it stands 0.001 m (a million ε) from. The
  bracket's low end is 0.0: the reading stalled (`STALL_CUTS`, 256 idle
  cuts) before any piece of the rim read clear.
- **Why, by reading**: a circle about a sphere's own axis reads its
  distance from the sphere "to rounding however long the arc is"
  (`arc_forms`' own words). A spheroid has no such reading, so a rim is
  read by its box, whose `ρ` is as wide as the piece is long, and a piece
  has to be cut to about the gap's length before `off_spheroid` reads
  past zero. A coaxial circle's `(ρ, h)` is one point of the meridian
  half-plane, and `off_spheroid` at that point is the whole answer.
- **Why MAJOR**: the brief's claim 2 names bowls, and asks whether the
  sphere's twin refuses where the spheroid's does. It does not. The PR's
  table says of the embedding "wherever the sphere's body is"; its row
  (`…revolves_to_a_spheroid.rs:319`) draws no bowl. `embedded` is read by
  `topo::shell` (`shell.rs:2093`, `:5254`) and `draft.rs:1687`, so this
  is not a test-only door. It is a refusal and not a wrong answer: the
  refusal names the bracket truthfully.
- **By the wall's thickness** (`sound_bowls_by_wall`, the bored bowl, a
  full turn, unit least radius): at a wall of 0.3, 0.1 and 0.03 the
  spheroids (1, 1.5) and (1.5, 1) are embedded, in 1 to 5 s where the
  sphere's twin takes 0.1 to 0.3 s; at 0.01 and 0.003 they are refused
  (11 to 50 s), and the sphere is embedded at every wall. So a spheroid
  shell thinner than about a hundredth of its radius is not embedded,
  and a thicker one costs ten to thirty times its sphere's (claim 11).

### M2. Sixteen of my 24 mutants pass every spheroid row, four of them readers that answer plainly wrong; and three rows name a mutant they cannot go red on — DEMONSTRATED (mine), author-reported (two)

- `crates/topo/src/spheroid_region.rs:445-447`
  (`a_placed_point_is_mapped_with_its_query`) and `:393-396`
  (`beside_a_section_no_point_reads_the_wrong_side`): the PR's body now
  says that each names a mutant it does not fail on. I did not re-run
  those two mutants. They are still in the head as written, so the
  rows' docs are untrue at the frozen head.
- `crates/geom-brep/src/implicit.rs:1905-1908`: the row's doc names "the
  outer bound with its factor σ" among mutants "each past the distance".
  It is not past the distance (the PR's body says so too): the doc is
  untrue at the head. With `σ²` in place of `σ` it is past it, and the
  row catches that (`outer_squared`).
- **Mine**: `expand` (`spheroid_region.rs:48` and
  `geom/src/surfaces/spheroid.rs:266`: the face mapped onto the sphere of
  the **greater** radius, an expansion by up to `M/m`) survives all 93
  rows. The module's whole stated reason is that "the map is a
  contraction, so no margin read on the image is more than the body's
  own". Nothing fails when it is not one.
- **All 24** (`M8_MUTANT=<name>`, the 93 rows; each survivor is a full
  run of 93 passed; the sites' lines are this branch's, within a line or
  two of the head's):

  | Mutant | Site | What it does | Result |
  |---|---|---|---|
  | `contain_on_anywhere` | `topo/src/contain.rs:1325` | the residual read as zero: every point is "on" the spheroid for containment | **survives** |
  | `normal_anywhere` | `topo/src/face_normal.rs:536` | the same for the normal: a normal is given at a point off the surface | **survives** |
  | `contact_gradient_unsquared` | `geom-brep/src/contact.rs:2689` | the contact form's gradient with `a/c` in place of `(a/c)²` | **survives** |
  | `crest_of_a_sphere` | `topo/src/cover.rs:1007` | the crest in a direction is the greater sphere's, not the spheroid's | **survives** |
  | `roll_least` | `geom/src/cover/carrier.rs:233` | m2 | **survives**, and is past the distance at 100:1 |
  | `expand` | `topo/src/spheroid_region.rs:48` | the image on the greater sphere | **survives** |
  | `cap_greatest`, `channels_greatest` | `topo/src/cover.rs:644`, `:1954` | a window's allowances read on the greater sphere | **survive** |
  | `one_sphere_least` | `topo/src/clearance.rs:5193` | a turn of the chart moves a point by the lesser radius | **survives** |
  | `outset_unscaled` | `topo/src/clearance.rs:6922` | the window's outset without its `M/m` | **survives** |
  | `no_pole_slivers` | `topo/src/injective.rs:7145` | a spheroid gets none of the sphere's slivers at a pole | **survives** |
  | `turn_no_slack` | `geom-brep/src/edge_wedge.rs:1564` | the turning bound without the band's slack | **survives** |
  | `divisor_no_squash` | `geom-brep/src/curve_face/composite/walk.rs:974` | the metre divisor without `max(1, a/c)` | **survives** |
  | `hessian_first_term` | `geom-brep/src/implicit.rs:608` | the Hessian form's first term altered | **survives** |
  | `arms_both_max` | `geom-brep/src/curvature_arm.rs:158` | both arms the run's greatest | **survives** |
  | `coax_lever_greatest` | `geom-brep/src/pcurve_cache.rs:9211` | the author's own uncaught one, run again | **survives** |
  | `ball_greatest`, `outer_squared`, `roll_no_second_order` | `carrier.rs` | the three other terms of `off_spheroid` | caught, `a_spheroids_distance_bound_is_under_its_distance` |
  | `arm_greater`, `minrad_least` | `curvature_arm.rs:90`, `implicit.rs:533` | the curvature at a parallel | caught, `a_spheroids_bends_are_its_charts` |
  | `sine_equatorial`, `chart_distance_zero` | `pcurve_cache.rs:9220`, `:16137` | the chart's sine, the chart's distance | caught, `a_parallels_image_is_certified_on_its_own_spheroid` |
  | `arm_along_greatest` | `topo/src/chart_region.rs:3455` | the arm along the meridian | caught, `a_spheroids_arms_are_its_charts_least_speeds` |

  I proved a fault only for `roll_least` (the oracle). The first four
  are wrong on their face (under the first, a point a metre off a
  spheroid reads as on its surface), and the body rows still pass, so no row asks a spheroid's
  containment, normal, contact gradient or crest a question whose answer
  depends on the spheroid. Some of the rest may be equivalent or on the
  safe side (`turn_no_slack`, `arms_both_max`, `outset_unscaled`); I did
  not settle which. The mesh crate's rows and the two symbolic rows were
  not in the 93.
- **Why MAJOR**: the PR's claim is that every reader reads a spheroid,
  and its evidence is these rows. For the readers in `topo` the rows
  hold that a sound body passes and hold almost nothing about what each
  reader answers; claim 10 is broken for two thirds of what I tried.

## MINOR

### m1. At ε = 1.37e-12 sound bodies are refused that their sphere's twins pass, one of them inside the PR's stated range — DEMONSTRATED

`review/probes/sweep_bodies.rs`, `sound_f64`, `sound_interval`,
`sound_dual`, `CAD_TOLERANCE_EPS=1.37e-12`, at the origin. Each refusal
is the revolve's own (`NotFinished` or `DescriptionUncertified`), so
tier 3 is never asked.

| scalar | radii | refused | by |
|---|---|---|---|
| `Interval` | (10, 1) | 3 of 10: the zone, the high zone and the bud, each turned 1 rad | pcurve `Certify { Escalated { check: Envelope } }` |
| `Interval` | (1, 10) | 1 of 10: the high zone turned 1 rad | tier 3: "a face's contribution is undecided" (volume) |
| `Interval` | (1, 100), (100, 1) | 10 of 10, 8 of 10 | `Envelope`, `AnalyticRung3(Stalled)` |
| `f64` | (1, 30), (0.05, 5), (5, 50), (1, 100), (5, 150) | 10, 10, 6, 13, 13 of 15 (on (1, 30) every wedge and no full turn) | `VolumeUncomputable` (two of (5, 150)'s are `KernelLimit`) |
| `f64` | (100, 1), (150, 5), (500, 5), (5, 500) | 10, 9, 13, 14 of 15 | `AnalyticRung3(KernelLimit { operand: Spheroid })` |
| `f64`, tilted | (1, 10) | the high zone, full and 4 rad: built, then refused by tier 3 once turned onto a slanted axis | "a face's contribution is undecided" (volume) |
| `Dual64` | (1, 100), (100, 1) | 8, 5 of 10 | `VolumeUncomputable`, `KernelLimit` |

Every sphere in the same grids (radius 0.001, 0.05, 1 and 5 at `f64`,
1 at `Interval` and `Dual64`) passes, as do all shapes to 10:1 at
`Dual64`, and at `f64` all to 10:1 but (5, 50) and the tilted one above
((50, 5), 30:1 oblate at unit size and every shape of least radius
0.001 pass too). Each refusal is honest (undecided, or a named kernel limit).
The PR's body says the spheroid rows pass at this ε, which is true of
its rows: at 10:1 they draw only the whole spheroid
(`…revolves_to_a_spheroid.rs:105-106`), and neither the 10:1 oblate
wedge zone at `Interval` nor a 10:1 zone on a slanted axis is among
them. At ε = 1e-9 and 1e-6 nothing in range
refuses (below).

### m2. `off_spheroid`'s rolling radius is not held by any row where it matters: the rolling ball at the least radius `m` survives all 93 rows, and is past the distance at 100:1 — DEMONSTRATED

- **Where**: `crates/geom/src/cover/carrier.rs:233`
  (`let radius = least.powi(2) / greatest`), held by
  `crates/geom-brep/src/implicit.rs:1910`
  (`a_spheroids_distance_bound_is_under_its_distance`), whose radii stop
  at 10:1.
- **Mutant** `roll_least`: `radius = least`. All 93 rows named
  `spheroid` in `geom`, `geom-brep`, `topo` and `sweep` pass (220 s).
- **It is a fault, and only past 10:1**: by the 25-digit oracle
  (`review/probes/rollmut.py`), on points 0.001 to 5 radii of curvature
  under 61 latitudes the mutant reads past the true distance at 0 of 566
  and 0 of 570 points on (1, 10) and (10, 1), and at 12 of 604 and 16 of
  608 on (1, 100) and (100, 1), by up to 2.2 times. The author's mutant
  "that ball at the equatorial radius" is caught because on (10, 1) it
  is `M`, not `m` (73 of 570 past, by 1.13 times).
- So the claim "exact to first order at 100:1 at the pole" (brief, claim
  4) is true of the code (0 of 12 940 oracle points and 0 of 750 boxes
  past the distance, shapes to 100:1 and 1:100, sizes 1e-3 to 1e5) and is
  pinned by no test of the PR.

### m3. Claim 9 does not hold to the bit: a sphere's `SpherePolarRate` margin is re-associated — BY-INSPECTION

`crates/geom-brep/src/pcurve_cache.rs:14963`. The base reads
`T::zero() - b_r.dot(d_hat) * aa / radius.get()`, which is
`((b_r·d̂)·aa)/R`. The head reads
`T::zero() - b_r.dot(d_hat) * poled.sine(aa)`, which is
`(b_r·d̂)·(aa/R)` (`PoledChart::sine` is `h / self.polar`, `:9219`). In
`f64` the two differ in the last place for about a third of random
operands (34 805 of 100 000, `review/probes/README.md`). The value is the
margin handed to `decide_reported(ChartClass::SpherePolarRate, …)` on a
**sphere's** meridian, so a sphere's margin, and anything that records
it, moves by a rounding. A verdict moves only for a margin within a
rounding of its band. I did not build the base to exhibit a moved
record: that is why this is by inspection. Every other sphere arm that
the PR routes through `PoledChart` I read as the same expression
(`polar_read_radius(radius, h/radius)`, `(wa/R).asin()`, the levers,
`farthest_at` through `own_size`, `carrier_floor`'s `.or_else(round)`
which a kind with forms never reaches).

### m4. Nothing in the PR draws a spheroid past 10:1, and the far row is 60 m at the fine ε — BY-INSPECTION, with the runs above

- `…revolves_to_a_spheroid.rs:105-106` (10:1, the whole only), `:337`
  (the embedding, to 10:1), `spheroid_region.rs:265` (`RADII`, 10:1),
  `implicit.rs` (`STRETCHED`, `SPHEROID_RADII`, 10:1). The brief asks
  1:100 to 100:1; the PR's body says "to 10:1" each time, so this is
  disclosed. m2 and m1 are what it costs.
- `…revolves_to_a_spheroid.rs:155`:
  `let far = if tol().eps() < 1e-10 { 60.0 } else { 985.0 }`. The PR's
  table says "at the origin and 985 m off" with no ε. At 1.37e-12 I ran
  985 and 990: every body with a planar face refuses
  `PastRoundingReach`, the sphere's twin with it (5 of 15 each), so the
  60 is a true limit shared with the sphere. The table should say it.

## NOTE

- **N1. "Exact to first order" is true and is all that is true**
  (DEMONSTRATED, oracle). Inside, `off_spheroid` keeps, of the true
  distance, at worst over the latitudes: 0.997 at a depth of 1e-5 of
  `R = m²/M`, 0.88 at 1e-4, 0.54 at 1e-3, 0.27 at 1e-2, 0.07 at 0.1 (the
  worst is at 100:1, between the pole and the equator, where the
  inscribed ball takes over). Outside it keeps 0.97 at 0.01 `R`, 0.76 at
  0.1 `R`, a third at `R`, and saturates near `m` far away. The PR's
  body says so in one line ("Deep inside it is the inscribed ball's").
  What follows: on a 100:1 spheroid of unit least radius (`R` = 0.01 m) a
  curve 1e-5 m inside already reads at half its distance. Nothing I ran
  was wrong for it: a looser bound from below refuses more, and accepts
  nothing.
- **N2. The room the contraction loses is `M/m`** (DEMONSTRATED,
  `spheroid_region::tests::review_m8_room_lost`, band (1e-9, 1e-8), four
  planes, eight stations, 53 offsets each way, 3392 questions a shape):
  no wrong side on any of seven shapes; a point is still refused out to
  0.9, 8.3, 8.6, 83, 86, 72 and 75 times the band's far end on
  (1, 1.0001), (1, 10), (10, 1), (1, 100), (100, 1), (0.01, 1) and
  (1, 0.01). So claim 3 holds, and a face on a 100:1 spheroid has no
  readable interior within 0.86 µm of an edge at the default band.
- **N3. Near a pole a true parallel is refused as `ResidualExceeded`, a
  decided word, and the sphere's twin says the same** (DEMONSTRATED,
  `edges_on_spheroid.rs`): the parallel at `sin v = −(1 − 1e-9)`, on
  every shape and at each ε, and on spheres of radius 1e-3 to 500
  (`the_sphere_twin`). It is the base's, not this PR's: 64 of 891 sound
  rows at ε = 1e-9, all of them the two parallels nearest a pole, and no
  other parallel or meridian.
- **N4. An edge well inside the band can be refused** (DEMONSTRATED):
  of 1584 parallels and meridians moved off their spheroid at ε = 1e-9,
  126 that stand within 1 ε of it are refused, the nearest at 0.014 ε (a
  parallel at `sin v = 0.9` of a 100:1 oblate, its radius grown by 3 ε:
  the surface is nearly flat there, and the image is certified by its
  radius). Completeness only.
- **N5. At ε = 1e-6 a spheroid whose radius of curvature is tens of ε is
  refused as a sliver** (DEMONSTRATED): (0.001, 0.03), (0.001, 0.1),
  (0.1, 0.001), 3, 7 and 10 of 15, by the revolve (`SliverJoin`,
  `SliverRim`) or the profile. The sphere of radius 0.001 passes. `m²/M`
  is 33 ε and 10 ε there: a true refusal.
- **N6. The clearance half of claim 1 could not be asked of a built
  body** (see "What I did not run"). The profile door refuses every
  drawing of it, which is the right outcome and is not this PR's.
- **N7. `Shrink::conic` builds its circle from one semi-diameter**
  (`spheroid_region.rs`, BY-INSPECTION): exact for a plane section of
  the spheroid, and for an edge that is only within the band of one the
  image is no circle, by about ε·R/r for a loop of radius r. It can
  matter only once an aslant edge is admitted; today `unprojected`
  refuses those first.
- **N8. Four `sweep` rows are red in the PR's own run and were not run
  on the base** (the PR's body). None has a spheroid in it by name; I did
  not run them either.

## The claims

| # | Claim | State | What I did |
|---|---|---|---|
| 1 | no unsound spheroid body passes | **held** for an edge off its face and a flipped sense; **not settled** for walls or shells that meet | Ran: 3168 bodies (11 shapes 1:100 to 100:1 and the sphere, six kinds of body, the radii moved ±1.5 to ±100 ε together, singly, and the centre shifted), all refused, at ε 1e-9; 70 flipped faces refused at each of 1e-9 and 1e-6, and 57 at 1.37e-12 (the other 13 not built); 1584 single edges at ε 1e-9 and 1.37e-12 and 954 at 1e-6, the accepted ones within 0.90 ε, 0.64 ε and 0.90 ε of the spheroid by oracle. Walls that meet: built none (below) |
| 2 | sound ones pass at each scalar and ε | **broken** by M1 (embedding) and m1 (finest ε); **held** otherwise | Ran: `f64` 540 bodies (36 radii pairs to 100:1, sizes 1e-3 to 500, five shapes, three turns): 540 pass at 1e-9, 520 at 1e-6 (N5), 442 at 1.37e-12 (m1). 985, 990 and 60 m off: 315 of 315 at 1e-9 and 1e-6. `Interval`, `Dual64`: 80 of 80 each at 1e-9 and 1e-6. Tilted and embedded: 80 of 80 at 1e-9 and 1e-6; at 1.37e-12, of 67 built, 60 pass tilted and 66 are embedded. `Sym`: not run |
| 3 | the shrink is a contraction, edges go to circles at the same parameter, sides kept | **held** | Derived by hand (conjugate semi-diameters of a circle; the normal by the inverse transpose). Ran N2: 0 wrong sides of 23 744, room lost `M/m` |
| 4 | the distance is bounded on both sides | **held** (it is a bound from below, and never past zero on the surface; "both sides" is both sides of the surface) | Own oracle (mpmath, Eberly's root, checked against brute force): 12 940 points and 750 boxes through the Rust `off_spheroid` at `f64` and `Interval`, 0 past the distance beyond 2.3e-16 of the scale (the probe's assertion trips on 110 rows, each a point of the axis or the equator's plane where the bound **is** the distance and the oracle's figure was rounded down one place). Tightness in N1 |
| 5 | the curvature reading | **held**, by derivation and the PR's row | Derived `√q·min(q, a²)/(ac)` and its monotonicity by hand. Mutants `arm_greater`, `minrad_least` caught. Read every reader of `\|∇F\| − 1` and of the residual's size that the diff touches: none takes it for an elevation off the band. Oracle: the residual is within [0.53, 1] of the distance outside and [1, 5.2] inside, as its docs say |
| 6 | the chart's margins, seam, pole, whole turn | **held as far as run**; read for the rest | Ran the sound bodies (full turns, 4 rad, zones at the pole). Read `PoledChart`, `certified_arms`, `ChartChannels`. Did not probe a turn within ε of whole |
| 7 | `unprojected` refuses all and only aslant edges | **held** | Ran 891 parallels and meridians at each of three ε (at 1e-9 only N3's near-pole rows refuse; at 1.37e-12 also the kernel-limit rows of m1) and 308 leaning sections at each: 79, 137 and 23 are read, each leaning no more than 1.0 ε off a parallel or a meridian, and each that leans more is refused |
| 8 | census and clearance, spheroid × other kind | **partly held**: M1 | Ran spheroid × plane, × cone, × itself through the embedded rows. Kind-reader sweep by a script of my own shape (sphere-only `matches!`/`if let` with no spheroid nearby): 73 hits, the production ones sampled, one stale roster (S5) |
| 9 | no other kind's answer moved bit for bit | **broken to a rounding**, m3 | Read only; no base build |
| 10 | the tests can go red | **broken**: M2, m2 | 24 mutants of my own against the 93 rows, 8 caught and 16 not; the two removed files' rows that still apply (the tables, the offset) are held in `a_spheroid_is_read_or_refused_as_unbuilt.rs` |
| 11 | cost beside the sphere's twin | **held** for tier 3; the embedding of a bowl is 10 to 30 × (M1) | Tier 3 on ten bodies a shape, wall time on a loaded box: `f64` 0.95 to 2.0 ×, `Interval` 1.2 to 1.6 ×, `Dual64` 1.3 to 1.8 × the sphere's. `Sym` not run |

## Spec deviations

Reported by the PR:
- STEP's row is owed (the writer is on main, not in this base).
- The lens of two spheroids is out (its rim is aslant).
- Tests stop at 10:1.

Not reported:
- **The row said the mesher "can ask for a finished body again"**
  (`work/ovoid/a-spheroid-face-is-read-by-every-reader-at-rest.md`).
  `crates/mesh/src/tessellate.rs:698` still takes `&Body<f64>`. Nothing
  schedules it.
- **"The test support that stretched a sphere's body into a spheroid's
  is gone"** is true of `stretched_along` and `restate_on`. A local
  `stretched` remains at
  `crates/sweep/tests/a_spheroid_face_is_read_at_rest_as_its_spheres.rs:37`
  and is called at `:252` with 0.4: a dome whose rims are not on its
  restated face. That row reads only the surface, so it is sound as a
  test; the sentence overstates.
- **The far row at the fine ε** (m4).

## Rubric

1. **Correctness of what is there — 4/5.** The mathematics is right
   everywhere I could check it against an oracle or by hand.
2. **Completeness against the claims — 3/5.** Bowls, the finest ε past
   10:1, and nothing past 10:1 pinned.
3. **Idiom and structure — 4/5.** One home for the distance bound, one
   chart for both poled kinds; a few twice-spelled facts (S1–S4).
4. **Test quality — 2/5.** Sixteen of 24 mutants pass, three rows' docs
   name mutants they do not catch, and the room lost is hidden behind an
   allowance a hundred times too wide.
5. **Honesty of docs and comments — 4/5.** The PR's body is unusually
   candid (it reports its own uncaught mutants). The code's docs lag it:
   M2's three docs, S5, S6.

## Style

Questions exercised: **Q1** (prose grep of the lane's two patterns over
the added lines: no hit; data search for twice-written radii: S1–S4),
**Q2** (S7, S8, S13), **Q3** (m2, M2, S9–S11), **Q4** (S5, S6, S14),
**Q5** (S12, S15, S16), **Q6** (S17–S20), **Q7** (S21–S25), **Q8** (S26, S27;
I read `spheroid_region.rs`, `carrier.rs`' spheroid half, `implicit.rs`'
spheroid arms and `pcurve_cache.rs`' poled arms whole, the rest by hunk).

The few that matter most: **S9, S10, S1, S21, S17**.

- **S1** (Q1, sure). `crates/geom-brep/src/implicit.rs:533` and
  `crates/geom/src/cover/carrier.rs:233`. The least radius of curvature
  `m²/M` is spelled twice, as `radii.least().powi(2) / radii.greatest()`
  and as `least.powi(2) / greatest`, with no method on `SpheroidRadii`
  beside `least`, `greatest` and `least_radius`. m2 is the mutant of one
  of them. Probably one of several: the curvature at a parallel is
  spelled in `curvature_arm.rs:84-91` and again inside
  `implicit_hessian_form`.
- **S2** (Q1, likely). `crates/geom-brep/src/pcurve_cache.rs:9186-9237`
  (`PoledChart`, heights squashed by `a/c`) and
  `crates/geom-brep/src/pcurve_cache/projected.rs:3260`
  (`Meters::Spheroid`, `z * (equatorial / polar)` by hand) and
  `line_incidence.rs:105` (`(a / c).powi(2) − 1` by hand) and
  `closed_bound.rs:632`. The squash is one idea with four spellings in
  one crate.
- **S3** (Q1, likely). `crates/topo/src/spheroid_region.rs:48` computes
  the map's factors from `radii.least()` while the image's radius comes
  from `SpheroidRadii::least_radius` (`geom/src/surfaces/spheroid.rs:266`).
  Two places decide which sphere; my `expand` mutant had to change both.
- **S4** (Q1, unsure). `PoledChart { least }` (`pcurve_cache.rs:9211`)
  is a third copy of "the lesser radius" beside `radii.least()` and
  `certified_arms`' (`chart_region.rs:3454`).
- **S5** (Q4, sure). `crates/topo/src/cover.rs:493-500`. `aim_narrows`
  lists "a sphere, a torus or a spindle, whose crests are read"; a
  spheroid's crests are read now (`cover.rs:999`). The roster is
  conservative as it stands, and the doc is stale either way. The class:
  hand-written kind rosters in `matches!`; my sweep found this one in 73
  hits and sampled the rest.
- **S6** (Q4, sure). `crates/topo/src/face_normal.rs:487-490`. The
  `# Errors` section still lists "a spheroid" among the kinds with no
  normal; the arm at `:535` reads one.
- **S7** (Q2, likely). `crates/geom/src/cover/carrier.rs:197-219`. 23
  lines of proof over 16 lines of code, and the proof's third bound has
  two terms "made defined at the centre" that the code carries as
  `deep / least` and `M²·max(1 − σ², 0)`. The proof is right (I redid
  it). It is the only record of why those two terms are safe, and
  nothing tests them apart (the mutant without the second-order term is
  caught; one without the `deep / least` term I did not try).
- **S8** (Q2, likely). `carrier.rs:207-208`: "taken without its factor
  σ ≥ 1". The code discards a factor that would make the outer bound the
  tangent plane's own distance, and the comment says so without saying
  why. The bound is looser for it (N1's outside column).
- **S9** (Q3, sure) ★. `spheroid_region.rs:432`:
  `Err(_) => assert!(turned.abs() < 1e-6, …)`. On a 10:1 body the map
  can refuse out to 8.6 bands (N2), about 1e-7 m; the allowance is 1e-6
  rad on a body of radius up to 10, a hundred times that. An assertion
  that gets easier as the thing gets worse: the room lost could grow
  tenfold unseen.
- **S10** (Q3, sure) ★. `implicit.rs:1941`:
  `let bend = 2.0 * most.powi(3) / least.powi(4)`. The first-order row
  allows a second-order slack with this coefficient, which is 2000 on a
  10:1 body. It is the true order of the loss (N1), so the row cannot
  see the bound get tighter or looser by a factor of a few; with m2 it
  also cannot see the rolling radius.
- **S11** (Q3, likely).
  `a_spheroid_face_is_read_at_rest_as_its_spheres.rs:102`
  (`tier_3_answers_a_spheroids_body_as_its_spheres`). It restates each
  sphere as the spheroid of **equal** radii, so every spheroid arm is
  read at `a = c`, where `m = M` and most of this PR's choices (least or
  greatest, squash, shrink) cannot show.
- **S12** (Q5, sure). `…revolves_to_a_spheroid.rs:316-319`
  (`a_spheroids_revolve_is_embedded`): the doc and the PR's table say
  "wherever the body of a sphere's arc in the same profile is". The row
  asserts that the sphere's is embedded and then that the spheroid's
  equals it, so there is no "wherever": the conditional in the prose is
  not in the code. It reads as a row that once had to skip something.
- **S13** (Q2, likely). `pcurve_cache.rs:16098-16103`: `chart_distance`'s
  doc says a spheroid's is "a bound from below too". The function's
  name and its other arms are distances; two of its arms are now lower
  bounds, and each caller has to know which way it may read them. The
  type says nothing.
- **S14** (Q4, likely). `work/ovoid/*.md`: other rows' logs still name
  `unbuilt_kind` and `stretched_along` as live. They are logs, so
  perhaps right to leave; a reader searching for the name finds a door
  that is gone.
- **S15** (Q5, likely). `spheroid_region.rs:11-16` (module doc). It says
  that the map shrinks the room and that the reader then refuses, and
  not by how much: the factor is `M/m` (N2), which is the number a caller
  needs to know whether a face on a thin spheroid can be read at all.
- **S16** (Q5, unsure). `crates/geom-brep/src/edge_nurbs.rs`
  `unprojected(kind)` takes a kind and answers for "a general carrier";
  the name does not say that it is a property of a (carrier, kind) pair
  that the callers finish by hand (`lane_of`, `projected.rs:2511`).
- **S17** (Q6, sure) ★. The mesher's finished body (above): a disclosed
  spec item not done and not scheduled.
- **S18** (Q6, likely). "It is owed once the base has main" (STEP). That
  is a condition and no schedule: no row under `work/` holds it that I
  found.
- **S19** (Q6, likely). The cost of the two symbolic rows, "139 s and
  175 s", is a measurement in the PR's body and in
  `.config/nextest.toml:4926-4927`; they are in the slow set, so a
  register takes them again. The first-order claims of `off_spheroid`
  have no register (m2).
- **S20** (Q6, sure). "Not run yet: the gates since `a73bbca1477`,
  clippy, the doc gate, …". The head is not gated. I did not run them
  either.
- **S21** (Q7, likely) ★. `spheroid_region.rs:11-16, :48`. The doc's
  reason for a contraction is that two crossings decided apart on the
  image are as far apart on the body. With the boundary read on the body
  first, that is the only thing I can see an expansion onto the greater
  sphere getting wrong, and the expansion would lose no room (N2).
  `expand` passes every row, sides included, so no row draws the case
  the reason is about (two edges within a band of each other). Either
  the room is given away for less than it seems, or the reason needs its
  row.
- **S22** (Q7, likely). `pcurve_cache.rs:9214`:
  `_ => unreachable!("PoledChart: only a sphere and a spheroid …")`. An
  invariant held by a panic where the two callers already match on the
  kind; a constructor from the two payloads would make it a type.
- **S23** (Q7, unsure). `crates/topo/src/clearance.rs:6922`: the window's
  outset is scaled by `M/m` inline in a `match` guard. It reads as a
  correction applied where it was noticed, and not as where a chart's
  metric lives.
- **S24** (Q7, unsure). `off_spheroid` takes `rho_sq` and `h`
  (`carrier.rs:220`), a square beside a length. Of its two callers one
  has the square (`implicit.rs:286`) and the other squares an interval
  for it (`carrier.rs:175`), which is where an interval's width doubles.
- **S25** (Q7, unsure). `curvature_arm.rs:150-160`: the pair is
  `(min, max)` of the lesser radius at the run's two ends; the second
  slot is the greatest of the **lesser** radius, not the greater
  principal radius. `arms_both_max` (both slots the max) passes every
  row, so either the first slot is not read on a spheroid or no row
  holds it.
- **S26** (Q8, likely). `pcurve_cache.rs` is past 17 000 lines and this
  PR adds a struct and its impl to it (`:9186`); the file already has
  `pcurve_cache/` children that the squash is spelled in (S2).
- **S27** (Q8, unsure).
  `work/ovoid/a-touch-of-one-solid-with-itself-along-a-circle-is-not-looked-for.md`
  is filed "by reading, not run". It is on every kind and so not this
  PR's, but it is the one soundness hole the PR's body names, and it
  sits in a tracker row with no test.

## What I ran, and what I did not

Ran (all on the frozen head, in `target-m8`):
- `review/probes/off_spheroid.rs` (`geom`, test `review_m8_off`) against
  `oracle.py`'s 12 940 points and 750 boxes.
- `review/probes/edges_on_spheroid.rs` (`geom-brep`, `review_m8_edges`)
  at ε 1e-9, 1e-6 and 1.37e-12, and `the_sphere_twin` at 1e-9 and
  1.37e-12; `edges_truth.py` for the 30-digit distances.
- `review/probes/sweep_bodies.rs` (`sweep`, `review_m8`): `sound_f64`,
  `sound_f64_far`, `sound_interval`, `sound_dual`,
  `sound_tilted_and_embedded`, `unsound_flipped_sense` at the three ε;
  `unsound_edges_off_the_surface`, `cost`, `sound_bowls`,
  `sound_bowls_by_wall`, `unsound_drawn_bowl` at 1e-9.
- `spheroid_region::tests::review_m8_room_lost` (`topo`, in the module).
- The 93 rows named `spheroid` or in
  `an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid` in the
  four crates, slow ones included, less the two symbolic ones: 93 pass
  with every mutant off (187 s). Then once a mutant, stopping at the
  first failure.

Cut short or not run:
- **Walls and shells that meet (claim 1).** Restating a wall moves it
  off its own seam meridian, which tier 3 rightly refuses for the edge
  (`unsound_bowl_inner_through_outer`, stopped after its first shape;
  `unsound_bored_bowl`, stopped the same way: both are left in the probe
  file and are not evidence). Drawing the crossing in the profile
  (`unsound_drawn_bowl`) is refused by the profile door from 20 ε short
  of touching to 1e5 ε through (`MeetingUnread`, `MeetingUndecided`,
  `TangentialContact`, `NonSimple`), on (1, 1.5), (1.5, 1), (1, 1) and
  (1, 10), full and 1 rad where they ran; the bodies it built, walls
  1000 ε apart at the nearest, pass tier 3, and the embedding refuses
  all of them but the sphere-walled wedge (`BandGap`, or its budget). A cavity breaking
  out, shells touching on the axis, a folded wedge and a zone with its
  rims exchanged: not built.
- **The base** was never built: claim 9 is read, not run.
- **`Sym<f64>`, `Sym<Interval>`**: not run (the PR's two rows take 139 s
  and 175 s alone on a quiet box; this one was at load 13).
- **`mesh`'s spheroid rows, clippy, the gates, the four red `sweep`
  rows**: not run.
- **`edges_off_the_spheroid` at ε = 1e-6** stopped at a panic of my own
  fixture (a grown radius gone negative on the smallest shape) after
  954 of 1584 rows; the 954 are counted.
- The kind-reader sweep was sampled, not exhausted.
- The first build was killed by the kernel for memory once (three jobs
  beside another lane's); everything after ran at one job.
