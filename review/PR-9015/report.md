# Review of PR 9015 (`oneround/line-foot`): a line against a quadric read from its foot

Frozen head `ee2635833b02b062c56484a13952b10f08088bbe` (the checkout was that sha).
Merge base `f414657b2604`. Everything below was taken on those two trees and nothing later.

## VERDICT: NOT-MERGEABLE-AS-IS

At `f64` the unit does what it says and is better than main everywhere I could measure:
0 wrong verdicts on about 426,000 direct readings where main reads thousands wrong, no
containment verdict moved on about 20,000 points, and nothing newly refuses outside the band
at ε ≤ 1e-9.

It is not mergeable as it stands for one reason. The unit also deletes the certified lane's
`Moved` readings (PR 7724's landed fix) and the four rows that pinned them, describes those
rows as pinning "only the charge", and measured nothing at `Interval`. At the door, a boxed ray
that main answers with two roots now refuses (MAJOR 1). That is a class that newly refuses,
found before landing, and the unit's own rule is that Ev hears of it first. Either the Interval
readings come back, or PR 7724's acceptance table is re-taken on this head and the result is
put in front of Ev.

## Findings

### MAJOR

**MAJOR 1. `crates/geom-brep/src/curve_face/line_quadric.rs`, `datum` / `wall_quadratic`
(and the deleted `Moved`, `nearest_rows`, `nearest_fuzz`). Confidence: sure for the door,
unsure for how far it reaches. DEMONSTRATED.**
The deleted rows did not pin the rounding charge. `the_nearest_points_b_is_zero_over_the_box`,
`the_nearest_points_c_is_the_lines_distance_over_the_box`,
`a_clamped_approachs_b_and_c_are_the_moved_offsets` and
`nearest_fuzz::the_nearest_points_c_is_no_wider_than_the_moved_offsets` pinned `Moved`'s met
readings at `Interval` and `Sym<Interval>`: over a boxed start, `b` is zero by construction and
`c` is the line's distance form. That was the landed fix of the closed P1 row
`work/boxfinish/a-holes-finish-climbs-the-ladder-on-eight-pose-disc-decisions-that-end-indeterminate.md`
(PR 7724). On head the shift is one chosen point, so a start box that slides along `d⊥` enters
the offset at full width. Probe (`ival.rs`, below), a ray tilted 10° off a 1.2 mm wall whose
start a box moves ±1 cm along `d⊥` (base's own deleted `along` fixture):

```
CAD_TOLERANCE_EPS=1e-9 <base>/ival   along amp=0.01 r=0.0012 off=0 half=1   two widths [1.152e-1, 1.152e-1] escaped 0/66
CAD_TOLERANCE_EPS=1e-9 <head>/ival   along amp=0.01 r=0.0012 off=0 half=1   refused:Discriminant
```

On narrower boxes of the same family head answers, 0.4% to 20% wider than base (e.g.
`1.377e-2` against `1.152e-2`). The lane's battery and its meter are `f64` only, the hosted
run's interval oracle job was skipped, and PR 7724's acceptance (the tour's certified study:
`curve_face_pose_disc` decided against undecided, and the finish's time per leaf) was not
re-taken by the lane or by me. By that row's own account the finish did not refuse before the
fix, it set the ray aside and climbed the ladder, so what I expect a user to see is cost on
certified hole finishes, not a refusal. I could not confirm that either way: a plain `Interval`
box does not pass the profile door, so the reach needs the study itself.

### MINOR

**MINOR 1. `work/germ/the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged.md`,
"Closed ... no further charge is owed". Confidence: sure. DEMONSTRATED (the wrong placement is
on main too).**
The closing text says `cos²α`'s rounding "moves the surface by at most `u` times the run's
reach". For a narrow cone it is `u/sin²α` relative. My cone battery at ε 1e-9 holds 45
readings (half-angle 1e-5, radius 1e-2 at the run, at every place and statement) where base and
head both answer `ConeRoots::Two` with roots up to 2.2e-8 m off the cone of the stored
half-angle, 22 ε, judged at 70 digits with the exact cosine. `ConeCharge::disc_error` has no
term in `A`'s or `cos²α`'s rounding, as on main. The row asked for exactly that and is closed
with it open.

**MINOR 2. The cone's re-posing has no row. Confidence: sure. BY-INSPECTION.**
The PR body says it is "sent to the program as a finding" and the closed germ row says it is
"the parent census row's". `grep -rln ConeCharge work/` hits only rows this diff edited, and
`work/oneround/site-rounding-charges-owed-a-re-posing.md` does not name it. A disclosed
deviation with no file (`work/README.md`, "disclosing a residue is not scheduling it").

**MINOR 3. `crates/geom-brep/src/curve_pair/pose.rs`, `line_line`:
`on_one_line(u1, ends_a, ends_b, T::zero())`. Confidence: likely. BY-INSPECTION.**
`geom_core::one_line`'s contract, untouched by this diff, says `produced` is zero only for ends
that are given points, never computed, and its own row says it goes red where `produced` is
dropped. `line_ends` returns evaluated ends (`origin + dir·t`), and their evaluation is not
re-posed here, so the charge left before its formula's re-posing, against the unit's own
principle. In the box the dropped amount is under 5e-13 m and my battery reads no wrong `Apart`
(P9), so this is a contract and doc break, and a wrong verdict only for a carrier stated tens
of kilometres out.

**MINOR 4. `work/cpair/the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged.md`,
closed. Confidence: likely. BY-INSPECTION.**
The row asked for a crossing placed from the span ends nearest it and for a row counting the
escalations away. Head places it from the two span starts, `off = unit2.distance(mid)` and
`one_line(.., unit1, unit2)` still read the carriers' stored origins, and no row counts
anything. The carrier-origin half of the crossing is done; the rest is not.

**MINOR 5. `crates/geom-brep/src/curve_face/line_quadric.rs`, `ConeCharge::far` and its doc.
Confidence: likely. BY-INSPECTION.**
"Main's formulas verbatim" holds for the charge's arithmetic (P6) and not for what it bounds.
Main formed the offset as `(q − apex) + d·shift`; head forms `(q + d·shift) − apex`, which
rounds at the coordinates' size. For a line stated beside a cone that stands 1 km from the
origin the offset is off by about 1e-13 while `rounding_charge(far·near)` is about 4e-15.
`cone_charge_fuzz` draws its apex from the unit cube and cannot see it. My cone battery at the
box's corner saw no verdict move, so this is the bound's meaning, not a wrong answer found.

**MINOR 6. `line_quadric.rs` `datum` and `curve_pair/pose.rs` `line_line`'s `crossing`: the
datum is evaluated in world coordinates. Confidence: sure. DEMONSTRATED.**
Head forms `p = q + d·shift` and then `p − centre`, and `(b₀ − a₀)` from two evaluated ends;
main formed `(q − centre) + d·shift` and `(o₂ − o₁)`. So head's floor is `u·|coordinates|`
however the line is stated, where main's was `u·|q − centre|` for a line stated beside its
body. That ordinary case, with the body far from the origin, got less accurate:
- a wall's or a sphere's roots, line stated at its foot, body at `(990, −985, 970)`, ε 1e-12:
  the root's point stands up to 3.9e-15 m off the surface on base and 7.8e-14 m on head;
- two lines crossing at a sine of 1e-3, each carrier stated at its span, at the same place:
  the crossing is placed within 8.6e-14 m of the true one on base and 9.9e-11 m on head
  (99 ε at ε 1e-12; still within 1e-13 m of both lines). With the carriers stated 1 to 2 km
  out head is the better one (1.7e-13 against 1.1e-12 at a sine of 1).
Both are under the admission floor and no verdict in my batteries turns on it, so this is not a
wrong answer. It is a re-posing that swapped one far length for another where the difference
`(q − centre) + d·shift` holds neither.

### NOTE

**NOTE 1. PR body, "Base's wrong verdicts are the edge door's start reading". Confidence: sure.
DEMONSTRATED.** It understates main. On my battery main is also wrong at ε 1e-9 (596 door
readings, radius ≤ 1e-2, 241 of them stated 1 km out), and main's charged ray reader answers a
definite `Tangent` outside `Kε` 24 times at ε 1e-12 and 3,639 times at ε 2.5e-13. Head: 0.

**NOTE 2. ε 1e-6, the edge door. Confidence: sure. DEMONSTRATED.** 24 readings move from a
definite answer to a refusal outside the band (a wall or sphere of radius 1e-4, 100 ε, the line
stated 2 km out, 30 ε inside the tangent; the method's own escalation), and 43 move the other
way. Too small and too marginal to call a class.

**NOTE 3. Statement independence inside the band. Confidence: sure. DEMONSTRATED.** Outside
`Kε` every one of 18,304 groups (one line stated at 0, 1 m, 1 km, 2 km) reads one outcome.
Inside it, 1,276 of 4,160 ray groups and 587 of 4,160 door groups read different outcomes by
statement at ε 1e-12, which a band reading may.

**NOTE 4. P5's argument. Confidence: likely. BY-INSPECTION.** `2√(2rKε)` is about two roots of
one wall. For two faces it does not apply: a shallow root is misplaced along the ray by the
residual's rounding over the sine of incidence (about 7e-10 m, 70 `Kε`, for a unit wall at the
box's edge grazed 1e-8 deep), which is what main's slack was. What protects the order is a
different fact that neither the PR nor the code states: a crossing mis-ordered against that
root lies within the rounding of the wall's carrier, so the ray reaches it across the wall's
own boundary in band of an edge, which the edge reading owns. My rim, edge and seam families
moved no verdict.

**NOTE 5. `scripts/gates/bare-rounding-sites.tsv` against PR 9010. Confidence: likely.** Both
edit the `solid_contain.rs` and `curve_pair/pose.rs` counts; whichever lands second must
re-derive them. `RayHit::slack`'s new doc also names the torus slack PR 9010 is said to delete.

## Per claim

- **P1 stands (executed).** 425,984 direct readings (4 ε, 3 places, radius 1e-4 to 900, angles
  to the axis from 90° to 1e-4 rad, statements 0 to 2 km, three runs each): 0 wrong, 0 roots
  farther than ε from the surface (worst 4.5e-13 m at ε 1e-9, 1.9e-13 m at ε 2.5e-13).
- **P2 stands, and more (executed).** NOTE 1. Reached through `geom_brep::curve_face::cross`,
  which is public; I did not build a Boolean that shows it.
- **P3 stands outside the band (executed)**, NOTE 3. A direction that is not unit cannot be
  stated through `geom::stated_direction` (read only).
- **P4 stands (executed at `Interval`, read at the rest).** `Interval`: 35 boxed configurations,
  0 of 66 sampled members' roots outside the enclosure in each; a point of the foot's enclosure
  is an exact parameter of the true line, so the quadratic about it encloses the truth. `Sym`:
  the datum is that point's literal, the same quadratic. `Probe`, `f64`, `Dual`: the default,
  the value itself. What it costs at `Interval` is MAJOR 1.
- **P5 stands (executed), its stated reason does not cover two faces.** NOTE 4.
- **P6 stands (executed and read).** The charge's four formulas are main's term for term
  (`over_root_slope` inlined). Cone readings: every class equal to base's on 8,736 readings at
  each of ε 1e-6, 1e-9, 1e-12; on the lane's battery two move at ε 1e-12, both in band
  (`edge`, D = 30, h = ∓0.3 ε: refused to a touch, a touch to refused), both right. The plant:
  see "Mutants".
- **P7: one class at `Interval` (MAJOR 1); none found at `f64`.** Section below.
- **P8 stands (read only).** The across reads stay at the stored origin, and nothing in the
  code says so (Style 7). Not executed: I built no line × conic battery.
- **P9 stands (executed).** See "What I executed".
- **P10 stands (read only).** The pose is one that refuses; the twin's `enters_material`
  enclosure straddles zero inside `Kε`, a band refusal. Not run.
- **P11 falsified in part.** "Pinned only the charge" is false for four rows (MAJOR 1).
  Mutants below.
- **P12 falsified in part (lint executed: `ok (0 problems, 0 warnings)`).** MINOR 1, 2, 4.
- **P13 stands (executed).** No diff under `crates/geom-core`. The gate script reads 777 sites
  on head and 779 on base. `line_quadric.rs` 5: the two charges in `disc_error`, `Rounded` in
  `charged`, two charges in `slack_at`. `curve_pair/pose.rs` 4: the gap's charge, a
  `Rounded::exact`, an `f64::EPSILON·(N+1)`, the speeds' charge. `solid_contain.rs` 4: two
  torus `rounding_charge(t.abs())`, the incidence's and the rise's.
- **P14: left sites listed (read only).** Section below.
- **P15 stands by the record (read); the reds on the base tree: see "What I executed".**

## What newly refuses (P7)

| what a user would see | base | head | reading |
|---|---|---|---|
| A certified (`Interval`) ray over a parameter box that slides its start along the line by more than about the wall's radius: `line_wall_roots` (a 1.2 mm hole's wall, a ±1 cm box) | two roots | refuses, discriminant undecided | MAJOR 1. One body: the wall of radius 1.2e-3 about `z`, the ray `(−0.05 + 0.01u, 0, 0) + t·(sin 10°, 0, cos 10°)`, `u ∈ [−1, 1]`. Reach through a public door not measured. |
| ε 1e-6: a line stated 2 km away against a wall or sphere 100 ε in radius, 30 ε inside the tangent, through `curve_face::cross` | one or two meetings | refuses (the method's escalation) | 24 readings, with 43 moving the other way. NOTE 2. |
| anything else at `f64` | | | none found |

Counts both ways, outside `Kε`, direct battery (53,248 door and 53,248 ray readings per ε):

| ε | definite on base, refused on head | refused on base, definite on head | wrong on base, right on head |
|---|---|---|---|
| 1e-6 | 24 | 43 | 0 |
| 1e-9 | 0 | 411 | 596 |
| 1e-12 | 0 | 4,387 | 2,623 |
| 2.5e-13 | 0 | 2,837 | 6,793 (and 8 roots off the surface) |

The reverse column, one body each. Wrong on main, right on head: a wall of radius 1e-4 at
`(0.3, −0.2, 0.1)`, a line square to its axis passing 1e-7 m outside it, stated 1 km along
itself, ε 1e-9: `curve_face::cross` on main answers two crossings; head answers none. Refused
on main, answered on head: the same wall at ε 1e-12 with the ray reader, the line 2 km out and
1e-8 m outside: main refuses, head answers a miss.

Containment (`topo::point_in_solid`), base against head: a cylinder (radius 1, 0.01, 30), a
ball, a drilled block, a block with a 1e-4 wall beside its hole, each turned and unturned, at the origin, at
`(600, −550, 500)` and at `(950, −940, 930)`; points off a wall, shallow rays, grazes whose
root lands 30 ε to 1e5 ε from a rim, rays through a rim and through the Boolean's seam.
33,720 points at ε 1e-12 and as many at ε 1e-9 on the primitives, and 13,431 at ε 1e-12 on
four Booleans built at each place (a cylinder united with and cut by a ball, united with and
slotted by a brick through its wall): no verdict moved, no wrong side on either tree, the same
refusals in band. Every body that builds on base builds on head. (A ball centred exactly on the cylinder's wall refuses
`ResultInvalid` on both trees at every place; not this unit's.)

## Spec deviations

- The cone kept charged: reported in the PR body. Its follow-up has no row: MINOR 2.
- The torus untouched: reported.
- `line_conic`'s across reads left at the stored origin: reported in the PR body, SILENT in the
  code (Style 7).
- `Moved`'s `Interval` readings deleted and their rows described as pinning the charge:
  SILENT (MAJOR 1).
- `on_one_line` handed zero for computed ends against `geom_core::one_line`'s contract:
  SILENT (MINOR 3).
- The germ cone row closed on an argument that does not hold for narrow cones: SILENT
  (MINOR 1).
- The cpair row closed with its "nearest end" and counting row not done: SILENT (MINOR 4).
- The fixture escape in `verbs_germarms2_interval` widened: reported.

## Sweep for the shape (P14)

My patterns: `\bw0\b`, `let at = |t|`, `origin + (d|dir) *`, `.origin -`,
`q - (center|origin|apex|c)`, `norm_squared() - X.powi(2)`, `param_within(`, `ray.line()`, and
the callers of `.param(`, `.distance(`, `.height(`, `.offset(`, `height_along(`. Blind to: a
formation through a destructured name other than those, anything inside `geom`'s own `Line` and
`Conic` methods, and 2-D forms; the 181 `.distance(` callers were counted, not read.

| site | shape | owner |
|---|---|---|
| `line_quadric.rs` `LineTorusQuartic::of` | `w0 = q − centre`, `perp = w0 − d·shift` | disclosed; `work/inside/line-torus-coefficients-…` |
| `curve_face/pose.rs` `line_wall_read` | `at_mid = wall.distance(line.origin + d·mid) − radius` | the datum's own floor, plus the wall's stored origin: disclosed, `work/germ/the-line-wall-arm-…` |
| `curve_pair/pose.rs` `line_line` | `off = unit2.distance(mid)` from `o2`; `one_line` handed the stored-origin lines | cpair; not named as left in the PR's list |
| `curve_pair/pose.rs` `line_conic` | `height_of(o)`, the seed `o + û·…`, `height_along(o, m)`, `belly_along(o, m)`, `height_along(o, u×m)` | cpair / onecopy; named in the PR body, not in its sweep list |
| `pair_section/cylinders.rs` `region_span` | `to = centre − origin`, `off = √(|to|² − t²)`, half-chord `√(R² − off²)`: a line × ball chord from the stated origin by a difference of squares | `pair_section`; **not in the PR's sweep list** |
| `extent.rs` `range_along(ray.line().origin, dir)` | `(centre − q)·d` | a run bound, no decision |
| `line_quadric.rs` `ConeCharge::far` | `w0.norm()` | MINOR 5 |

`geom::Line::param_within` has no caller left in geom-brep, topo or sweep.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (Q8 on `line_quadric.rs`, read end to end
on head; Q1's prose grep and Q2's grep over the seven touched source files: 3 and 1 hits, none
a copy).

1. **Q4, sure.** `crates/geom-core/src/real.rs:831`, `Real::meet_readings`' doc cites
   `line_quadric::Moved`, which is gone. Its remaining callers are `curve_pair/pose.rs` and
   `props/closure.rs`. The door was added for `Moved` (PR 7724); what is left of its reason
   should be re-read.
2. **Q4, sure.** Open or parked rows still citing deleted symbols, not annotated:
   `work/germ/the-line-cone-depth-rung-is-levered-by-the-carriers-reach.md:46`
   (`Centred::charged`), `work/splice/line-torus-quartic-…-counts-the-start-twice.md:12`
   (`Moved::nearest`, `Moved::along`, named there as the model fix),
   `work/boxfinish/an-offset-read-twice-…:15`, `work/boxfinish/the-ray-walks-curved-and-fallback-readings-…:34`
   (`About::Nearest`), `work/oneround/site-rounding-charges-owed-a-re-posing.md:54, 370`.
   `crates/geom/src/curves.rs:838`, "Kept for bits: … `curve_pair`'s far-carrier charge reads
   this rounding", cites the charge this PR deleted (likely).
3. **Q5, sure.** `line_quadric.rs:5-8`, the module header says the torus's quartic is
   "depressed about the same point". `LineTorusQuartic::of` never calls `datum` and the PR body
   says the torus was tried and taken out. The header reads as if it were re-posed.
4. **Q2 / Q5, sure.** `ConeCharge`'s doc defines its terms "as the wall's and the sphere's
   were": by code that no longer exists.
5. **Q3, sure.** `nearest_rows::the_boxed_rays_wall_crossings_are_bounded` asserts finite roots
   and containment of 17 members with a `1e-12` relative pad and no width ceiling. Containment
   gets easier as the enclosure degrades; it goes red only at an unbounded root. It is the one
   `Interval` row left over the box and it cannot see MAJOR 1.
6. **Q3, sure.** `wall_root_rows::a_ray_from_far_keeps_a_walls_roots` and
   `…_a_spheres_and_a_cones_roots` assert roots "right to 1e-12 m" at `t ≈ 4e5`, where one ulp
   is 5.8e-11. They pass because the fixtures are axis-aligned and the shift is exact; they do
   go red for the stated-point mutant. The fixture stands 400 km out, past the box the unit
   argues in.
7. **Q2, likely.** `curve_pair/pose.rs` `line_conic`: the projections are read from the span's
   start and the across reads from the stored origin, and the only comment is about the first.
   The reason for the second (the far-graze seed) lives in the PR body alone. Two origins in
   one function with no sentence between them is the shape the next reader "fixes".
8. **Q3 / Q6, likely.** `crates/sweep/tests/verbs_germarms2_interval.rs`
   `assert_the_fixture_escape`: the new arm admits any `SectorSide` escalation whose predicate
   is `enters_material`; the measured enclosure `[−5.70e-12, 5.70e-12]` is in a comment, not
   an assertion, and the arm skips the germ-frame exclusion the other arms apply. The
   function's doc header still says the one escape is an edge certification.
9. **Q3, likely (see Mutants).** `crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs`
   `a_far_rays_wall_crossings_lie_within_the_band_of_their_true_roots`: from 1e3 m the
   stated-point reading loses about 5e-11 on a root, inside `band.zero()` at ε 1e-9, so the row
   can catch the datum's removal only on the 1e-12 row. The deleted `off_any` assertion was the
   half that showed the fixture bites.
10. **Q7, likely.** `on_one_line(.., T::zero())` and `OnOneLine::of(.., T::zero())`: every
    production caller of `geom_core::one_line::on_one_line` now passes zero for `produced`. A
    knob never varied, whose contract says when it may be zero (MINOR 3).
11. **Q7, unsure.** `RayHit::slack` is fed `T::zero()` by hand at six sites in
    `solid_contain.rs`; only the cone and the torus carry one. A constructor without it for the
    plane, the wall and the sphere would say so in the type.
12. **Q7, unsure.** `line_sphere_roots` maps `LineQuadric::Parallel` to `Miss`, an arm the
    sphere's read never produces (on main too): a dead arm that would silently be a miss.
13. **Q5, unsure.** `Centred` is `pub` with a `pub offset` used only by `offset_at`; `datum`'s
    doc, "every quadratic of this module is read from it", is true only because the quartic is
    not a quadratic.
14. **Q1, unsure.** Head's `p = q + d·shift` then `wall.offset(p)` / `p − centre` reads the
    datum in world coordinates; main's nearest form `(q − c) + d·shift` did not. For a line
    stated beside a body that stands far from the origin head's floor is the coordinates' and
    main's was the body's. Both are under the admission floor and my battery at the corner
    shows no verdict for it; the form that keeps both properties is `(q − c) + d·shift`, and
    I would have written that.
15. **Q6, sure.** `docs/predicate-dimension-audit.md`'s cone depth row dropped the "`A` and
    `cos²α` uncharged" disclosure while `disc_error` still charges only `B` and `C` (MINOR 1).
16. **Class note.** Findings 1, 2, 3, 4 are one class: a deletion whose citations were swept by
    symbol in code and not in prose or rows. Where else I would look: `docs/`, the READMEs'
    clause text (I found nothing false in `crates/geom-brep/README.md`), and `memories/`.

## Rubric

- **Idiom and structure: 4.** One `datum`, three quadratics, `Centred` shrunk to what it holds;
  the cone's charge split off cleanly. Marked down for `RayHit::slack`'s hand-fed zeros and
  the two origins in `line_conic`.
- **Test quality: 2.** The `f64` far-ray rows do catch the datum's removal, but the four rows
  that pinned the certified lane were deleted under a wrong description, the one `Interval` row
  left cannot go red short of infinity, the sweep far-ray row bites only at ε 1e-12, and the
  battery that carries the "nothing newly refuses" claim is `f64` only.
- **Doc and comment honesty: 3.** The PR body is unusually candid about the cone and the census;
  against that, "pinned only the charge", the module header's torus sentence, the closed cone
  row's argument and the unstated second origin.

## Mutants (P6, P11)

Planted on the frozen head, one at a time, the tree restored after each. Rows run: geom-brep's
lib tests under `line_quadric`, `curve_face::`, `curve_pair::pose`, `curve_pair::meet_rows`,
`far_graze` (494 tests; unplanted: 491 pass, 1 red, the inherited window oracle row). topo's
and sweep's suites were not run against the mutants.

| mutant | red rows |
|---|---|
| the datum replaced by the stated point (the lane's) | 7: `wall_root_rows::a_ray_from_far_keeps_a_walls_roots`, `…_a_spheres_and_a_cones_roots`, `line_cone_rows::a_root_the_parameter_cannot_place_within_the_band_is_refused`, `…an_edge_ending_at_the_apex_has_its_double_root_at_that_end`, `…an_edge_through_the_apex_has_its_double_root_there`, `pose_rows::a_span_through_a_cones_apex_is_through`, `window_rows::a_line_by_a_cones_apex_in_band_is_a_window_over_its_spread`. The lane's claim still holds with the cone's charge back. |
| roots read on the discriminant's Zero arm (the lane's graze mutant, wall and sphere only) | 8: `circle_sphere_rows::a_line_through_a_sphere_has_two_roots_on_it_and_a_clear_one_misses`, `circle_torus::in_band_sweep::a_circle_grazing_a_torus_is_answered_truly_or_not_at_all`, `end_rule_rows::a_graze_is_its_ends_by_the_same_rule_at_every_distance`, `pose_rows::a_higher_order_contact_escalates_on_kappa`, `…a_short_span_far_from_a_touch_is_apart`, `…a_touch_reaching_into_the_span_is_its_ends_meeting`, `…a_touchs_arc_holds_the_in_band_arc`, `window_rows::a_graze_in_band_on_each_rung_is_a_window_over_its_reach` |
| roots read on the discriminant's indefinite arm | 2: `pose_rows::each_rung_escalates_on_itself`, `window_rows::a_graze_in_band_on_each_rung_is_a_window_over_its_reach` |
| the wall's foot unclamped | 1: `wall_root_rows::a_near_axis_rays_exit_root_is_right_to_the_band` |
| the clamp at the wrong end | 2: `nearest_rows::the_boxed_rays_wall_crossings_are_bounded`, `wall_root_rows::a_ray_from_far_keeps_a_walls_roots` |
| `b` taken as exactly zero on the sphere | **0: survives.** No row in the set reads a sphere's roots from a datum that is not its foot to rounding (likely; a far-stated, inexactly stated sphere row would catch it). |
| the plane's advance from a plain dot product | **not planted** (it needs topo's suite, which I did not build). |
| the cone's charge deleted (`disc_error` and `slack_at` zero) | Reproduced through the public door: `sweep::revolve` of `(1,0), (1.0000001,1), (1,1)` about `y` through 0.3 rad answers `NotFinished { NegativeVolume }` where head and base build 5 faces. On my cone battery at ε 1e-12 the planted tree also answers a definite miss for lines that cross a cone of half-angle 1e-7 (at least 25 readings, 3 ε to 1e6 ε inside), where head refuses. `tools/tess-meter` was not run. So the charge is doing real work and "no datum on the line makes the apex form well conditioned" stands (executed for the plant, read for the argument). |

## What I executed, and what I only read

Batteries and oracles are in `/home/user/rv` on the reviewing machine (not pushed): crate
`bat/` (`tests/direct.rs`, `cone.rs`, `contain.rs`, `pair.rs`, `ival.rs`, `wedge.rs`), built
against each tree with its own target dir (`/home/user/review-target`, `-base`, `-hc`), run as
`CAD_TOLERANCE_EPS=<ε> <target>/release/deps/<test>-<hash>`; oracles `oracle.py` (exact
rationals and 60-digit roots from the stored bits), `oracle_cone.py` (70 digits, exact cosine),
`oracle_pair.py`, `judge_ct.py`, with `cmp.py`, `indep.py`, `p2.py`, `floor.py`, `pairerr.py`.
The files are short; a fix pass can lift them as they are.

Executed:
- **direct** (`line_wall_roots`, `line_sphere_roots`, `curve_face::cross`): 106,496 readings
  per ε per tree at ε 1e-6, 1e-9, 1e-12, 2.5e-13, base and head. Head 0 wrong at every ε.
  Base wrong: 0, 596, 2,623, 6,793.
- **cone** (`line_cone_roots`): 8,736 readings per ε per tree at ε 1e-6, 1e-9, 1e-12; every
  class equal between the trees; 45 roots off the stored-angle cone on both at ε 1e-9
  (MINOR 1).
- **containment** (`topo::point_in_solid`): 33,720 points per ε per tree at ε 1e-12 and 1e-9
  on six primitive bodies, 13,431 at ε 1e-12 on four Booleans: no verdict moved, none wrong.
- **line × line** (`curve_pair::pose::pose`): 10,080 readings per ε per tree at ε 1e-12 and
  1e-9, sines from 1 to 1e-11 and 0, carriers stated 0 to 2 km from their spans, gaps 0 to
  1e5 ε, overlapping and disjoint spans: every class equal between the trees, no `Apart` or
  `Parallel` for spans within ε of each other. The crossing's placement: MINOR 6.
- **Interval** (`line_wall_roots::<Interval>`): 35 boxed configurations per tree (MAJOR 1, P4).
- **the wedge** (`sweep::revolve`, 21 frustum wedges): head equals base on all 21; the plant
  above.
- **the lane's own battery**, door family, on the merge base and head at ε 1e-12 and 1e-9:
  base wrong on the cylinder and sphere at ε 1e-12 (165 by my cruder classing, against the
  lane's 127 on its earlier base), head 0; the two cone readings that move are named under P6.
- **mutants**: seven planted, table above.
- `python3 scripts/work.py lint`; `scripts/gates/bare-rounding-allowlist.sh` on both trees.
- The hosted run 48899570744, read job by job from the API: head sha `ee2635833b`; red only in
  "slow set" (18 run, 2 failed) and `gate ok`. Green jobs with a skipped step: `change filter`
  (the merge step), `test (kernel)` and `test (app)` (two conditional notices), `step export
  fixtures` (a cached install). Skipped jobs: three cache primers and the interval oracle.

Not executed, read only:
- The two inherited reds **on the merge base's own tree**. I saw the window oracle row red on
  the head (my unplanted run) and read both in the hosted log; neither file's asserting test
  is edited by this diff (the window oracle's directory is untouched; the sweep file's hunk is
  at lines 330 to 368, the red test at 163). Both rows are present and open on base and head:
  `work/green/main-red-the-window-oracles-pinned-red-reads-radius-as-a-size.md` and
  `work/ciw/main-red-the-seam-split-census-refuses-a-side-on-a-pcurve-envelope-escalation.md`.
  Whether the head's kernel change moves the second's refusal is not shown by the record.
- P8 (`line_conic`), P10 (`verbs_germarms2_interval`), the plane-advance mutant, topo's and
  sweep's suites, `tools/tess-meter`, `demos/`.
- What the gate did not run that this diff reaches: the slow set at ε 1e-6 and 1e-12, the
  2,713 slow tests the diff did not edit, the interval oracle job, the nightly every-ε suite,
  `demos/wild` at ε 1e-12.
- Shared ground: `ray_crossings`' signature is unchanged and the `Err(_) => false` arm
  `onecopy/value-discards-…` lists is untouched; `RayHit::pair_as` has no code change. PR
  9010's file list shares `curve_face/pose.rs`, `curve_pair/pose.rs`, `circle_sphere_rows.rs`,
  `solid_contain.rs` and the gate's tsv with this diff (NOTE 5); its diff was not read.

Isolation: I read no other review of this PR, no comment on it, and nothing else on
`oneround/briefs`. Two read-only helpers I started did the tracker rows, the gate counts, the
run's record and the sweep; their findings are folded in above and I checked the ones I rest a
finding on (MAJOR 1, MINOR 1, MINOR 6) by running them.
