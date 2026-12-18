# Delta read of PR 9015 (`oneround/line-foot`) after fix pass 1

Frozen head `3d2ddca8460b6504f41e338537597b9cddbd61ce`, read detached. Unit base
`git merge-base origin/main 3d2ddca846` = `958941424b`. My first read was of `ee2635833b`
(`report.md` beside this file). The unit's own diff against its base is 30 files; in code:
`line_quadric.rs`, `curve_face/pose.rs`, `curve_pair/pose.rs` (the crossing closure only),
`meet_rows.rs`, `circle_sphere_rows.rs`, `solid_contain.rs`, two sweep test files.

## VERDICT: APPROVE

No MAJOR, no MINOR. The MAJOR of the first read is fixed, and I checked it by running it, not
by the body's word. Three NOTEs and a short style tail follow; none gates.

## 1. The fix list, item by item (checked in the code)

| item | disposition | how checked |
|---|---|---|
| 1. MAJOR 1, the certified lane's met readings | **fixed** | `Moved::nearest_read` is back with `T::meet_readings` on `w·d` and `|w|²`; `wall_quadratic`, `sphere_quadratic`, `line_cone_quadratic` all take it. My Interval probe (`probes/bat/tests/ival.rs`, 35 configurations): head's output is **byte-identical** to the base's (`cmp`), including the row that refused (`along amp=0.01 r=0.0012 half=1`: two roots, widths 1.152e-1). The four rows are back and `a_start_sliding_across_the_wall_widens_no_root_past_its_spread` is new. Planted: the two meets removed → 3 rows red (that row, `the_nearest_points_b_is_zero_over_the_box`, `…c_is_the_lines_distance_over_the_box`). The tour's certified drive (PR 7724's acceptance) I did **not** re-take; the lane's table and the +2.5% ruling stand on its word. |
| 2. MINOR 6 / 5, Style 14: body-relative datum | **fixed** | The offset is `(q − centre) + d·shift` (`Moved`). `floor.py` on my battery at ε 1e-12: a root's point off the surface, line stated at its foot, body at the corner: base 3.9e-15, old head 7.8e-14, head **3.9e-15**; every place and statement now equals base's figure. Planted: the sphere's offset formed as `(q + d·shift) − centre` → `a_body_far_from_the_origin_is_read_at_its_own_scale` red. `line_line`'s crossing: section 2 below. |
| 3. MINOR 3, Style 10: `one_line`'s contract | **fixed** | `curve_pair/pose.rs` differs from base only in the `crossing` closure; `produced` at `line_line` and all of `line_conic` are main's; no diff under `crates/geom-core`. |
| 4. MINOR 1, Style 15 | **fixed** | The germ row is `open`, carries the 45 readings and the `u/sin²α` reason; the audit's cone depth row names `ConeCharge::charged` and says `A` and `cos²α` are uncharged; `ConeCharge`'s doc says the same and cites the row. |
| 5. MINOR 2 | **fixed** | `work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md`, open, P1, parent the census row; every `ConeCharge` site's `bare-rounding` marker names it. |
| 6. MINOR 4 | **fixed** | The cpair row is `open` and narrowed. |
| 7. NOTEs 1 and 4 | **fixed** (NOTE 4 in code; the body's figures not re-read) | The protecting fact is written at `RayHit::pair_as`, marked "argued, not proved here". |
| 8. Style 1–4, 6–9, 11–13 | **fixed**, 16 **in part** | 1: `real.rs` has no diff against base and `Moved` exists again. 3: the header now says the torus's "formation is its own". 4: `ConeCharge`'s doc defines its own terms. 8: the escape asserts the enclosure inside the band's escalation and the doc header names both escapes. 12: section 3. 16: Style 3 below. |
| 9. Mutants | **fixed** | Sphere `b` = 0 → `a_ball_read_from_a_line_stated_far_along_itself_keeps_its_roots` red (planted by me). The plane row `a_shallow_rays_plane_crossing_is_read_off_the_planes_offset` exists; I read it and did not plant its mutant (sweep's suite was not built). |

`python3 scripts/work.py lint`: `ok (0 problems, 1 warning)`.
`scripts/gates/bare-rounding-allowlist.sh`: OK, 260 sites.

## 2. Two lines at a sine of 1e-3: is head worse than main where a verdict could see?

No. Measured on my line × line battery at ε 1e-12 (10,080 readings per tree, exact oracle), the
crossing's distance from the true crossing, worst over three places:

| sine | carriers stated | base | head |
|---|---|---|---|
| 1e-3 | at their spans | 8.6e-14 | 1.2e-13 |
| 1e-3 | 0 and 2 km out | 1.3e-10 | 2.1e-10 |
| 1e-3 | 1 km and 0 | 7.1e-11 | 1.2e-10 |
| 1e-3 | 1 km and −2 km | 2.1e-10 | 1.9e-10 |
| 1e-3 | 2 km and 2 km | 7.8e-11 | 1.9e-10 |
| 0.1 | 2 km and 2 km | 1.2e-12 | 1.5e-12 |
| 1 | 1 km and 0 | 4.5e-13 | 1.3e-13 |
| 1 | 2 km and 2 km | 1.1e-12 | 4.8e-13 |

Head is up to 2.4 times worse than main at a sine of 1e-3 with both carriers 2 km out, and
better at a sine of 1. Both sit at the problem's own floor there, `u·(kilometres)/sine`, about
2e-10. What a verdict reads is the candidate's distance from the two lines, which is the
placement error times the sine: 2e-13 m at worst, under ε at the least admitted ε (2.5e-13) and
far under `Kε`. No class differs between base and head on any of the 10,080 readings at ε 1e-12
or at ε 1e-9, and no `Apart` or `Parallel` is read for spans within ε of each other. Nothing is
past the band or the admission floor.

## 3. `unreachable!` on the sphere's `Parallel` arm

Truly unreachable, at every scalar (read; sure). `line_sphere_roots` matches
`pose::line_sphere_read`, whose whole body is `discriminant(…)`, and `discriminant` constructs
only `Two`, `Apart`, `Graze` and `Undecided`. `LineQuadric::Parallel` is constructed in one
place, `line_wall_read`, which the sphere's read never calls. No input, `f64` or `Interval`,
reaches the arm; it can only fire if a later edit makes the sphere's read answer the wall's
rung, which is what it is there to say. My battery called `line_sphere_roots` 13,312 times at
`f64` with no panic.

## 4. Defects the pass introduced

None found.
- **Rounding bounds at `f64`.** The unit adds none. The only `rounding_charge` / `Rounded`
  sites in its diff against base are `ConeCharge`'s five, which are main's moved onto the
  struct and marked for re-posing. `Moved` at `f64` takes the first reading alone; the wall's,
  the sphere's and the plane's crossings carry no slack. `line_line`'s `produced` is main's,
  unchanged, per item 3.
- **Anything main deleted coming back.** The unit's diff against its base touches the 30 files
  named above and nothing else; no file main removed is in it, and `real.rs`, `curves.rs` and
  `one_line.rs` are main's.
- **The ray's clamp `(−span, span)`** (main's): a root inside `(0, span)` with the approach
  behind `−span` leaves the clamped datum between the approach and that root, inside the wall,
  so the offset is at most the radius and the form stays well conditioned (read).

## 5. Probes and batteries re-run on the head

The whole direct battery, not a sample: 106,496 readings at each of ε 1e-6, 1e-9, 1e-12 and
2.5e-13 (425,984).
- **Wrong verdicts: 0** at every ε.
- **Against the first head** (`cmp.py`): no reading outside `Kε` changed class at any ε, so
  nothing moved toward a refusal. Refusals outside `Kε`: 336 at ε 1e-6 (the same 336 as the
  first head; NOTE 2 of the first report), 0 at the other three.
- **Roots' placement**: section 1 item 2, and NOTE 1 below.
- **Cone** (8,736 readings at ε 1e-9 and at 1e-12): every class equal to base's.
- **Line × line**: section 2.
- **Interval**: byte-identical to base, 0 of 66 members escaped in every configuration.
- **Wedge** (21 frustum wedges through `sweep::revolve`): the same 21 answers as the first head
  and base.
- **Containment** (`topo::point_in_solid`): 33,720 points at ε 1e-12 and 33,720 at ε 1e-9 on
  the six primitive bodies: no verdict moved against the first read's base, none wrong. The
  Boolean bodies were **not** re-run (they outran my time cap).
- **Unit rows** (geom-brep lib under `line_quadric`, `curve_face::`, `curve_pair::pose`,
  `curve_pair::meet_rows`, `far_graze`): 544 pass, 0 fail on the head. Three mutants planted,
  above; the tree restored after each.

Not run: topo's and sweep's suites, `tools/tess-meter`, the tour's certified drive.

**The hosted run 50392037493** (read by its jobs): head sha `3d2ddca846`, attempt 1. Red:
`slow set` (19 run, 1 failed), `test (kernel)` (two steps: default ε, and ε 1e-6 / 1e-12; 15,299
run, 1 failed in each), `gate ok`. Skipped jobs: three cache primers and the interval oracle.
Green jobs with a skipped step: `change filter` (the merge step), `test (app)` (two conditional
notices), `step export fixtures` (a cached install).
- `sweep` `an_aimed_ray_from_far_reads_a_split_side_right::a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`:
  "at ε 1e-9 at least 18 build", 13 of 21 built. **Main's (likely, by the record).** The row
  `work/tesslie/main-red-a-seam-split-a-hair-off-tangency-builds-13-of-21-poses-since-the-quarter-turn-trig.md`
  is on the unit's base, open, and names the same 13 of 21. The test (line 190) is outside the
  unit's hunks in that file (333 on). I did not re-run it on the base's tree.
- `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint`: **main's (sure).** The
  unit has no diff under `crates/geom-core`; the row
  `work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md` is on the base,
  open.

## NOTEs

**NOTE 1. The least admitted ε, a line stated 2 km out. Confidence: sure. DEMONSTRATED.** At ε
2.5e-13, 22 of the ray reader's roots stand a little more than ε off the wall (worst 2.94e-13),
all with the line stated 2 km along itself; the first head had none (worst 1.9e-13) and base had
8 (worst 2.7e-13). At 2 km one spacing of the root's own `f64` is 2.3e-13, so this is the
parameter's floor and well inside `Kε`; head is back at main's figure, not past it.

**NOTE 2. The boxed direction at `Interval`. Confidence: sure. DEMONSTRATED.** For a ray whose
tilt is boxed (my `tilted` family) the first head's enclosures were about half of main's
(e.g. 4.84e-1 against 9.98e-1 and 1.18). With `Moved` back they are main's again. Not a
regression against main; a gain the first head had by accident and this one does not.

**NOTE 3. Not this unit's: two perpendicular skew lines read `Pose::Parallel`. Confidence: sure
it is on main, unsure it is a defect.** On the unit's base and on the head alike, two lines at
a sine of 1, 100 ε to 1e5 ε apart, answer `Pose::Parallel` (540 readings per ε) where the tree
of my first read answered a candidate. "No point meets" is true of them; "parallel" is not.
It came with a merge of main (the cpair clear screen), and the unit's diff does not touch it.

## Style (what the pass added)

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q8 not repeated (I read `line_quadric.rs`'s
production half again, not its tests end to end).

1. **Q3, likely.** `nearest_rows::a_start_sliding_across_the_wall_widens_no_root_past_its_spread`
   pins each ceiling to main's measured width to 17 digits. It does go red when the meet goes
   (planted). It also goes red for any change of one ulp in an enclosure's end, which is a
   ratchet on bits and not the width's meaning; a ceiling a few percent above the measurement
   would say what the row is for.
2. **Q3, unsure.** `wall_root_rows::a_ball_read_from_a_line_stated_far_along_itself_keeps_its_roots`
   passes at 0.51 of its floor, fails the `b` = 0 mutant at 0.91, and draws the line at 0.75.
   It bites (planted), on a margin of a factor 1.8 between a measured figure and a threshold
   chosen between two measurements.
3. **Q4, unsure.** The citation sweep (class note 16) annotated the rows it found; two still
   cite deleted symbols with no note: `work/germ/the-line-roots-door-is-still-built-in-topo.md:25`
   (`About::Nearest`) and `work/green/main-red-the-ringless-cone-face-probe-builds-at-1e-12-where-it-pins-a-refusal.md:44`.
   Both read as history; say so or leave them.
4. **Q7, likely.** `verbs_germarms2_interval.rs` `assert_the_fixture_escape` reads the
   enclosure's ends by parsing `lo: ` and `hi: ` out of the margin's `Debug` text. It asserts
   the right thing; a rendering change breaks it for no geometric reason.
5. **Q2, sure, and fine.** The comment at `RayHit::pair_as` is long and says it is argued, not
   proved. That is the honest form of it, and it is the only place the fact is written.
6. **Q5, unsure.** `Centred`'s doc says "the coordinates' size is in none of" the coefficients.
   True of the offset; the wall's `w₀⊥ = wall.offset(q)` still reads the wall's stored origin,
   which the open row `work/germ/the-line-wall-arm-…` owns.

## Rubric

- **Idiom and structure: 4.** One datum (`Moved`), three quadratics, the cone's charge beside
  them with its row named at every site.
- **Test quality: 4** (was 2). The certified lane is pinned again with a row that goes red when
  the meet goes, the far-body and far-ball rows bite, every mutant I planted is caught.
- **Doc and comment honesty: 4** (was 3). The header, `ConeCharge`'s doc, the reopened rows and
  the "argued, not proved" note say what is so.

Probes, oracles and mutant scripts are the ones under `review/PR-9015/probes/`; this read used
them unchanged, plus three plants (`MEET`, `B0`, `WORLD`) made by hand on the head.
