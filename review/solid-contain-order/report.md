# Review of `oneround/solid-contain-quotients` (PR 11880)

Head `41a5e69c0b624bbbb210f36a57ad11f51f31d51f`, against main at `bc19e36a7bc0c3e2ec39dcfd13cdc5c13600a2ba`.
"Least ε" is 1.37e-12. "Fast" is what the `ci` profile's default filter runs.

## VERDICT: APPROVE-WITH-FIXES

No point was found that main answers rightly and the head answers wrongly. The
thin wedges that main misreads are read rightly here, curved ones among them.
Three things do not hold as written. A thin-walled hollow ring at a large `R/r`
still reads wrongly at the least ε, as on main, and a union still loses a block
for it. The order "along the ray" is shown wrongly for two planes met far along
a ray. And four mutants of the torus and the cone that answer wrongly leave
every row that was run green.

## Findings

### MAJOR

**MAJOR 1. A hollow ring's walls are ordered wrongly, and a point outside the
material reads `In`.** DEMONSTRATED. Confidence: sure. Not a regression.
`solid_contain/along.rs` (module docs, `OnSurfaces::lever`, `OnSurfaces::order`),
`solid_contain/torus_ray.rs` (`TorusRay::crossings`).

A torus's root comes from a depressed quartic, whose coefficients are
differences of terms in `R²` and `R⁴`. By estimate that moves a root by about
`u·R²/r`, whatever the sine, which is the size of the walls misread below. The
lever counts `(|q| + |centre| + R + r)/sine`, so it passes the reach, and the
advances are trusted. The off-surface way fails too, since it needs the place
good to the headroom off its own carrier. So for this carrier neither way is the "proof by itself" that the module docs state.
The turns fix the count and the stretch, but not the place.

At the least ε, on the same draws (walls 1.1 to 10 Kε, whole answers with all
rays allowed):

| rings | build | right | refused | wrong |
|---|---|---|---|---|
| `R/r` 1e3..1e4, about the origin, 1,000 drawn | main | 884 | 8 | 3 |
| | head | 888 | 3 | 3 |
| `R/r` 1e4..1e5, out to 300 m, 1,500 drawn | main | 781 | 85 | 8 |
| | head | 785 | 38 | 6 |

Every draw that is wrong on the head is wrong on main. The two that only main
has wrong are bodies that the head does not finish (MINOR 1). One of the
head's: `R` 166.035, `r` 0.034430, wall 1.304e-10 m, `q` = (-40.90981355780202,
-23.732476677119116, 159.16048401239317), 2.3 cm clear of the material, `In`.

The Boolean goes with it: of 1,243 such rings (`R/r` 1e3..8e3) and a 0.1 m
block clear of each, 5 unions on the head come back with one solid of two, and
the block less the ring is empty, with no refusal. Main loses such blocks too.
Sizes: `R` 60 m, `r` 1.2 cm, wall 2.6e-11 m.

None was wrong in the rings drawn at `R/r` up to 1e3 at the least ε, nor at
1e-9 or 1e-6 at any ratio. The new torus rows draw `R/r` up to 10, and the
exact-order row up to 4, so none can see this. In the kernel's own order
(row 2 below), 30 of 20,000 draws show the inner wall before the outer one.

    CAD_TOLERANCE_EPS=1.37e-12 order_probe hollow 1000 1000 10000 0 22 1.1 10
    CAD_TOLERANCE_EPS=1.37e-12 order_probe ringblock 1500 1000 8000 3
    18673 shown, 30 wrong; ... FAILED

The first of the 30, about `+z` at the origin: `R` 275.41433642073616, `r`
0.04569181960748171, wall 7.858394022869282e-11, from (275.5326780493448,
0.0003151174282228979, 0.15744242390912933) along (-0.5754986946646915,
-0.001507003928721343, -0.8178013092300568). The outer wall is placed at
0.1515894267520821 and the inner at 0.15158942671192221, 4.0e-11 m before it.
`order_probe` is my own example, and is not on this branch.

**MAJOR 2. Two planes met far along a ray are shown in the wrong order.**
DEMONSTRATED on `OnRay::past`. No whole answer was found wrong by it.
Confidence: sure of the order, unsure that a schedule ray reaches it.
`solid_contain/along.rs`, `OnSurfaces::lever` and "Along the ray".

A plane's advance is `num / (n·d)`, and `n·d` is itself rounded by about `u`,
which moves the advance by `t·u/sine`. The lever holds `(|q| + |origin|)/sine`.
The advance enters only beside it, as `at.abs()` in `longest`, and never over
the sine. Where the ray's start and the planes' stored origins are near the
world's origin and the crossing is far, the lever is short by the larger term.

Row 1 below asks the kernel's own `OnRay::past` against exact arithmetic on the
stored planes: starts and origins within about a metre of the world's origin,
crossings 300 to 900 m along, sines mostly of 1e-4 to 1e-3, at the least ε. Of
19,048 orders shown, 1,013 are the wrong one. A separate check in rational
arithmetic of the "along the ray" way alone gives the same picture (1,066 of
22,067). With `|t|` counted over the sine too, none of those draws is within the
reach.

The schedule's first three rays are the axes, for which `n·d` is exact, so all
three have to be set aside first. My draws aimed at that did not manage to set
them aside, so they neither show nor clear a wrong answer.

    CAD_TOLERANCE_EPS=1.37e-12 topo-<hash> two_planes_met_far --nocapture
    19048 shown, 1013 wrong; ... FAILED

**MAJOR 3. Mutants that answer wrongly leave every row that was run green.**
DEMONSTRATED. Confidence: sure for topo's library rows. The integration tests of
`topo` and all of `sweep` were not run on a mutant.

At the least ε, wrong answers in my probes, and the 6,027 fast rows of topo's
library with the 7 new slow ones:

| mutant | wrong in the probes | fast rows | new slow rows |
|---|---|---|---|
| the torus's climb turned | 147 of 427 hollow rings, 180 of 500 grazed rings, 7 grazed walls, 1 rim | all pass | all pass |
| the torus's first pair of four dropped | 7 grazed rings, 1 grazed wall | all pass | all pass |
| the torus's last pair of four dropped | 1 grazed ring | all pass | all pass |
| the cone's climb turned | 1 near an apex, 1 grazed wall | all pass | all pass |

The exact-order row pairs each curved carrier with a plane. With one of the two
readings turned, the larger of them is positive, no order is shown, and the row
only counts fewer. Nothing pairs two curved carriers.

### MINOR

**MINOR 1. The head does not finish some thin rings that main finishes.**
DEMONSTRATED. Confidence: sure of the counts, unsure of the cause. Of 1,500
draws at `R/r` 1e4..1e5 and the least ε, main builds 874 rings and the head
829: 46 are lost and 1 is gained. Of the 46, main read the drawn point rightly
on 24, refused it on 20 and read it wrongly on 2. At `R/r` 1e3..1e4 it is 1 of
895. The refusals that I read are typed (`OrientationUndecided` on grazed and
in-band aimed rays, `ShellWinding`, `NegativeVolume`), so the loss is loud. The
body says that all 165 rings and tori at each ε finish.

**MINOR 2. No fast row orders two crossings.** DEMONSTRATED.
`.config/nextest.toml:5420` puts all seven new rows in the slow set. With the
advances put back everywhere, the levers' condition left out, or either single
reading trusted, the 187 fast rows selected about `solid_contain`, the walk,
the side reader and the reach stay green, and only the new slow rows go red.
With the stretch's ends
exchanged, which reads 26 points of 668 wrongly at 1e-9, topo's whole fast
library set stays green. The slow rows run per PR only when a diff edits their file or names them. An edit to
`ray_walk.rs` or `line_quadric.rs` would hear of it at night.

**MINOR 3. The torus charge's row is closed on a claim that does not hold.**
BY-INSPECTION with MAJOR 1. Confidence: likely. The row
`solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish` asks
for a root placed only at an incidence decided off zero, with a slack that is a
length over it. The head gives the root no slack, and the body says that it
"needs no charge". `torus_ray.rs`'s own header says that the place is good to
"the quartic's rounding over the slope", which nothing then counts.
`line-torus-coefficients-lose-a-shallow-crossing-to-their-formation` (P2, open)
names the same formation, for the count only.

**MINOR 4. A tracker row and an audit row still describe the old reach.**
Read. Confidence: sure. `docs/predicate-dimension-audit.md:704` gives
`reaches_root_in_band` as `levered(|d·n̂| + tilt + rounding, off)` plus a
rounding. `work/inside/no-row-reads-the-reach-margins-tilt.md` is open for the
tilt and that rounding charge, and both are gone. Its third part, the spline's
bracket, still stands.

### NOTE

**NOTE 1.** A place on no carrier (a vertex's mark, an edge's passage) is
ordered by the other's carrier alone, as "good to a rounding along the ray"
(`along.rs`, `order`). An edge's passage by a ray nearly parallel to it is good
to a rounding over the sine between them. The body's Limits do not list this
case. About 158,000 points drawn beside sharp edges and along them were
answered with none wrong. By inspection, unsure.

**NOTE 2.** `work/oneround/site-rounding-charges-owed-a-re-posing.md:52` still
lists the wall roots' slack and the torus roots' slack at `solid_contain`.
Read, likely.

**NOTE 3.** Mutants that nothing caught and that answered nothing wrongly here:
the greatest of the two levers in place of their sum, the stretch's ends left
out, and the sphere's climb turned. The first is the sharing of the headroom,
which the module docs argue for.

**NOTE 4.** A sibling orders places along a path by their gaps:
`region.rs`, `side_at_closest_as`, through `Crossings::closest`. It carries each
crossing's reach as an allowance. Whether a reach covers a shallow meeting was
not checked. Read, unsure.

**NOTE 5.** The one check run that the GitHub API returned for the head was
`merge ref`, which failed. The body says why: main has gained elliptic
cylinders, and the merge does not compile until they have a stretch.

## Claims

- **C1. Falsified** (executed): MAJOR 1. No point right on main was wrong here.
- **C2. Falsified** (executed) for a plane's lever and a torus's: MAJOR 1, 2.
  For planes against spheres, cylinders and cones the exact-order row and my
  probes stand. The off-surface argument stands for those (read).
- **C2b. Stands** (read). `rounding_reach_width` is the README's reach. The
  cone's charge is as it was.
- **C3. Stands** (executed for cones, walls, spheres and tori at `R/r` to 1e3).
  Ends exchanged gave 26 wrong of 668 at 1e-9.
- **C4. Stands** (read): given right pair orders, a sum hides no side.
- **C5. Stands with a gap** (read): the spans are filed. NOTE 1 is not listed.
- **C6. The count stands, the place is falsified** (executed): MAJOR 1.
- **C7. Stands** (executed on the fast rows, 0 wrong of about 13,500 grazed
  walls that answered and 33,000 grazed rings; the closed forms were read). With the bend
  left out two fast rows go red.
- **C8. Falsified for finishing** (executed): MINOR 1. The points that both
  builds read gave no loss: rims, shells and apexes had main's counts on the
  same draws, and 32 ring points that main refuses are read here. On the same
  rings the points took 19.5 s against main's 22.5 s in a plain build. Rays set
  aside per point were not counted, and rods through rings were not drawn.
- **C9. Stands** (read). The ladder certifies the total for every member, and
  each decided change of side holds at least one root, so each holds one.
- **C10. Falsified** (executed): MAJOR 3, MINOR 2, and the table below.
- **C11. Falsified** (read): MINOR 4, NOTE 2, NOTE 4, and Style 1.

### Mutants

Rows at the least ε and 1e-9. "Order" is `an_order_that_is_shown_is_the_exact_one`,
"exit" `a_ray_counts_a_steep_exit_before_a_shallow_entry_past_it`, "wedge"
`a_ray_past_a_thin_wedges_edge_does_not_order_its_faces_by_rounding`, "block"
`a_block_beside_a_thin_wedge_is_not_lost_from_their_boolean`. All four are slow.

| mutant | red |
|---|---|
| one reading alone, the first | order, exit |
| one reading alone, the second | order |
| the least in place of the greatest | order, exit |
| the levers' condition left out | order, exit, wedge; block at the least ε |
| the first lever alone | order |
| the second lever alone | order, exit |
| the greater lever, not the sum | none |
| lengths from the ray's origin | wedge, at the least ε |
| the stretch's ends exchanged | order |
| the stretch's ends left out | none |
| the climb turned: plane | 12 or more fast rows, wedge, block |
| the climb turned: cylinder | 6 fast rows elsewhere in topo's library (least ε) |
| the climb turned: sphere, cone, torus | none |
| advances back, two planes | wedge; block at the least ε |
| advances back, plane against curved | order, exit |
| advances back, everywhere | order, exit, wedge; block at the least ε |
| a pair of the torus's four dropped, either | none |
| the torus's count at the turns not compared with the ladder's | none |
| the bend left out of the reach | `the_ray_reach_reads_its_exact_pose`, `a_root_whose_reach_margin_lies_in_band_is_set_aside` (fast) |
| off the surfaces only | `a_narrower_box_by_the_same_corner_answers` (fast) |

The whole fast library set was run for the torus's, cone's and cylinder's climb,
both dropped pairs and the exchanged ends. The others had the 187 rows and the
seven new ones.

## Spec deviations

- The torus's root has no slack where its row asks for a length over a decided
  incidence. Reported in the body as "it needs no charge", which is MINOR 3.
- The rise is read without a division, as the row asks. Met.
- "A pair in band sets the ray aside" (the P0 row's cure) became "is summed".
  Reported in the body.
- The levers "along the ray" are a second means, where the P0 row names only
  the elevation. Reported in the body.
- The loss of thin rings at finish is SILENT.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: `solid_contain.rs` was read
about the change and not whole. The ones that matter most are 1, 2, 3 and 5.

1. **(matters) Q4, sure.** `solid_contain.rs:4581`: "`A` may be negative, and
   the count orders by advance anyway". The count no longer orders by advance.
   One of a class: comments beside a root's `push`.
2. **(matters) Q3, sure.** `torus_ray.rs:223` asserts `past > 0`, "every root is
   within its advance's rounding". It goes red when the roots get better, and it
   records in a passing test the fact that MAJOR 1 rests on.
3. **(matters) Q2, likely.** `along.rs:1`: the module docs argue for about sixty
   lines, longer than the code they defend. "Either means is a proof by itself"
   rests on a lever whose terms are never derived per carrier, and that is where
   the argument breaks.
4. **Q7, likely.** `ray_walk.rs:317` and `:328`: `OnRay` has one production
   implementor, and `BySpans` exists for tests. The walk's own rows therefore
   order by a rule that no reader uses.
5. **(matters) Q1, likely.** `solid_contain.rs:3702`: a `RootCross` holds `side`
   and `chart`, and for a wall and a sphere one is the other folded with the
   sense. A torus's outward sign is decided again from the incidence at the root
   (`root_outward`) though the turns have decided `chart`. Nothing asks that the
   two agree.
6. **Q1, likely.** `quartic.rs`, `depressed_quartic_turns`, and
   `line_quadric.rs:849`: the quartic is formed twice for each ray, once for its
   roots and once for its turns, and the depression is undone in both.
7. **Q5, likely.** `along.rs:96`: `halves` gives both crossings no ends where a
   middle is missing. Its doc says that the two are parted half way, and does
   not say that this is silent.
8. **Q2, likely.** `solid_contain.rs:3306`: `RayHit::slack` now serves one
   reader, `pair_as`, and its doc is a list of which carriers set it. A reader of
   `RayHit` meets `slack`, `runs` and the span as three accounts of one thing.
9. **Q3, likely.** `along.rs:577`: `advances > 0 && alone > 0` is a check that
   the draw is hard, gated on `escalate() <= 1e-8`. At 1e-6 the row shows only
   that some orders are shown.
10. **Q3, unsure.** `a_ray_counts_a_steep_exit_before_a_shallow_entry_past_it`
    takes any refusal as a pass, with `read > 100` of 6,000 as its floor.
11. **Q5, unsure.** `implicit.rs:403`: `implicit_bend` is public and poisons on
    a spheroid and a spline. Its caller's doc names only the singular points.
12. **Q7, unsure.** `solid_contain.rs:5471`: `offer_root` works out a run three
    ways by which `Option` is set. A type for "ordered, read later, unread"
    would carry it.
13. **Q6, sure.** The spans' row is a filed follow-up. The torus's place and the
    plane's far crossing have none.
14. **Q1, unsure.** `near_parallel_rows.rs`, `wedge`: it builds a prism, then a
    twin for its planes, and restates every face. Other rows of the crate build
    turned prisms their own way.

## Rubric

- **Idiom and structure: 4.** The order has one home and one door, and the
  classification stays with the caller's row. `RootCross` carries one sign twice.
- **Test quality: 3.** The exact-order row is strong for the pairs it draws. It
  draws no pair of curved carriers and no large torus, and no fast row orders.
- **Doc and comment honesty: 3.** The limits, the unrun suites and the merge are
  stated plainly. "A proof by itself" and "needs no charge" are not so.

## What was executed

The mutants, the two rows below and the head's side of the ring table ran on a
copy of the head that carries a run-time mutant switch, off for the head.

Probes against the public door, whole answers, truth in local coordinates at
`f64` with a margin about the boundary. On the head, right / refused / wrong:

| probe | least ε | 1e-9 | 1e-6 |
|---|---|---|---|
| sharp-edged profiles (planes, lenses, crescents), to 300 m | 16,483 / 0 / 0 | 36,561 / 6 / 0 | 38,000 / 36 / 0 |
| long thin wedges, to 100 m, out to 300 m | 20,685 / 0 / 0 | 23,535 / 0 / 0 | 23,097 / 0 / 0 |
| revolved sharp rims | 1,280 / 733 / 0 | 1,760 / 940 / 0 | 1,838 / 798 / 0 |
| near a cone's apex | 2,990 / 10 / 0 | 2,958 / 8 / 0 | 2,570 / 114 / 0 |
| thin shells of revolution | 2,553 / 295 / 0 | 2,652 / 250 / 0 | 2,652 / 250 / 0 |
| thin walls grazed | 4,524 / 582 / 0 | 4,612 / 538 / 0 | 4,322 / 444 / 0 |
| hollow rings grazed, `R/r` to 1e3 | 11,966 / 0 / 0 | 11,012 / 0 / 0 | 9,954 / 6 / 0 |

- Hollow rings, `R/r` 100 to 1e3: 3,941 right at the least ε and 4,000 at 1e-9,
  none wrong. `R/r` 1e3 to 1e5 at 1e-9: 7,816 right, 183 refused, none wrong.
- Solid ring caps: 80,000 at `R/r` 300 to 1e4 at the least ε, and 9,868 an ε at
  `R/r` 2 to 100, none wrong. An earlier draw reported 2 wrong at each ε. Those
  points were near the arc's far end, where my truth did not hold. With the
  draw kept near the cap there are none.
- Main, on the same draws, and fewer of them since its build was unoptimized:
  sharp profiles at 1e-9, 2 wrong of 1,137 where the head has none; rims, shells,
  apexes and grazes, none wrong; the rings of MAJOR 1.
- 23 mutants and the head itself against 187 fast rows and the 7 new ones at two
  ε, and against 8 probe sets. 6 of the mutants against topo's 6,027 fast
  library rows at the least ε. The unmutated head passes all of them.
- `work.py lint`: clean.

Only read: C2b, C4, C5, C9 and C11, and the diff of `ray_walk.rs`. Not run:
`sweep`'s sets, topo's integration tests, geom-brep's and geom-core's rows, the
side reader against main, rods through rings, spline walls.

## Rows to lift

For `along.rs`, `mod rows`. Both are red at the least ε on the head. They ran
at 40,000 and 20,000 draws with the prism built per draw. The form here shares
one body and draws 6,000, and has not been run. At `1e-9` and `1e-6` neither
was seen to finish, so gate them or check them there.

```rust
    /// `base` with its first two faces on `a` and `b`.
    fn on_two(
        base: &crate::Body<f64>,
        a: Surface<f64>,
        b: Surface<f64>,
    ) -> (crate::Body<f64>, [FaceKey; 2]) {
        let mut body = base.clone();
        let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).take(2).collect();
        for (&face, surface) in faces.iter().zip([a, b]) {
            let sense = FaceSense::ALONG;
            body.set_face_surface_unvouched_for_tests(face, FaceSurface::New { surface, sense })
                .unwrap();
        }
        (body, [faces[0], faces[1]])
    }

    /// **Two planes' order that is shown is the exact one, however far along
    /// the ray they are met**: planes through a common line, stored near the
    /// world's origin with the ray's start, and met up to 900 m along it at
    /// sines of about 1e-4 to 1e-3.
    #[test]
    fn two_planes_met_far_along_a_ray_are_ordered_as_they_stand() {
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let base = crate::test_support_fixtures::prism::<f64>(&square, 1.0, Tol::witness()).body;
        let mut rng = Rng::from_seed(0x9a7);
        let d = UnitVec3::along(Vec3::new(0.5, 0.25, 1.0));
        let (mut shown, mut wrong, mut first) = (0, 0, None);
        for _ in 0..6_000 {
            let size = 0.1;
            let mut near = || {
                Vec3::new(
                    rng.range(-size, size),
                    rng.range(-size, size),
                    rng.range(-size, size),
                )
            };
            let (q, slide) = (Point3::origin() + near(), near().x);
            let t = rng.log_uniform(300.0, 900.0);
            let lean = rng.log_uniform(5e-5, 5e-3);
            let (a, b) = d.get().orthonormal_basis();
            let turn = rng.range(0.0, core::f64::consts::TAU);
            let e = (d.get() + (a * turn.cos() + b * turn.sin()) * lean).normalize();
            let (x, y) = e.orthonormal_basis();
            let (turn, w) = (
                rng.range(0.0, core::f64::consts::TAU),
                rng.log_uniform(1e-6, 1e-1),
            );
            let normal = |turn: f64| (x * turn.cos() + y * turn.sin()).normalize();
            let off = normal(turn) * (band().escalate() * rng.log_uniform(1.1, 30.0));
            // The line passes the ray `off` aside, `t` along it.
            let o = q + d.get() * t + off - e * (t + slide);
            let planes = [normal(turn - w), normal(turn + w)];
            if planes.iter().any(|n| d.get().dot(*n).abs() < 1e-6) {
                continue;
            }
            let flat = |n: Vec3<f64>| Surface::Plane {
                frame: Frame::new(o, n, n.orthonormal_basis().0),
            };
            let (body, faces) = on_two(&base, flat(planes[0]), flat(planes[1]));
            let line = geom::Line { origin: q, dir: d };
            let along = OnSurfaces::new(&body, line, band());
            let of = |k: usize| {
                let denom = d.get().dot(planes[k]);
                let at = -geom::plane_offset(o, planes[k], q) / denom;
                let sign = if denom > 0.0 {
                    Sign::Positive
                } else {
                    Sign::Negative
                };
                let run = Run::about(faces[k], sign, (None, None));
                (
                    RayHit::crossing(faces[k], at, 0.0, 1).on([run, None]),
                    (at, at),
                )
            };
            let (a, b) = (of(0), of(1));
            // `num_a / den_a` against `num_b / den_b`, exactly.
            let of = |x: f64| Dyadic::of(x).unwrap();
            let exact = |n: Vec3<f64>| {
                let num = of(o.x)
                    .minus(&of(q.x))
                    .times(&of(n.x))
                    .plus(&of(o.y).minus(&of(q.y)).times(&of(n.y)))
                    .plus(&of(o.z).minus(&of(q.z)).times(&of(n.z)));
                let dir = d.get();
                let den = of(dir.x)
                    .times(&of(n.x))
                    .plus(&of(dir.y).times(&of(n.y)))
                    .plus(&of(dir.z).times(&of(n.z)));
                (num, den)
            };
            let ((na, da), (nb, db)) = (exact(planes[0]), exact(planes[1]));
            let mut truth = na.times(&db).minus(&nb.times(&da)).sign();
            if (da.sign() == Ordering::Less) != (db.sign() == Ordering::Less) {
                truth = truth.reverse();
            }
            let pairs = [
                (
                    OnRay::past(&along, (&a.0, a.1), (&b.0, b.1)),
                    Ordering::Less,
                ),
                (
                    OnRay::past(&along, (&b.0, b.1), (&a.0, a.1)),
                    Ordering::Greater,
                ),
            ];
            for (margin, order) in pairs {
                if negative(margin) {
                    shown += 1;
                    if truth != order {
                        wrong += 1;
                        first.get_or_insert((q, o, planes, a.1.0, b.1.0));
                    }
                }
            }
        }
        println!("{shown} shown, {wrong} wrong; the first {first:?}");
        assert!(shown > 1_000);
        assert_eq!(wrong, 0, "of {shown}");
    }

    /// **A hollow ring's two walls are met in their order**: a ray into the
    /// tube meets the outer wall first, the inner one a few bands on.
    #[test]
    fn a_hollow_rings_outer_wall_is_met_before_its_inner_one() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let base = crate::test_support_fixtures::prism::<f64>(&square, 1.0, Tol::witness()).body;
        let mut rng = Rng::from_seed(0x9a8);
        let (mut shown, mut wrong, mut first) = (0, 0, None);
        for _ in 0..6_000 {
            let spine = rng.log_uniform(1.0, 300.0);
            let minor = spine / rng.log_uniform(100.0, 1e4);
            let wall = band().escalate() * rng.log_uniform(1.1, 10.0);
            if wall > 0.3 * minor {
                continue;
            }
            let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let ring = |r: f64| Surface::Torus {
                frame,
                ring: RingTorus::fixture(spine, r, tol),
            };
            let (body, faces) = on_two(&base, ring(minor), ring(minor - wall));
            // From `back` outside the tube to near its middle.
            let v = rng.range(0.0, core::f64::consts::TAU);
            let aim = Point3::new(spine + 0.3 * minor * v.cos(), 0.0, 0.3 * minor * v.sin());
            let d = UnitVec3::along(Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            ));
            let q = aim - d.get() * (minor * rng.log_uniform(3.0, 30.0));
            let line = geom::Line { origin: q, dir: d };
            let entry = |r: f64| {
                TorusRay {
                    line,
                    torus: geom::Line {
                        origin: Point3::origin(),
                        dir: UnitVec3::exact_z(),
                    },
                    major_radius: spine,
                    minor_radius: r,
                }
                .crossings(band())
                .ok()?
                .into_iter()
                .find(|c| c.t > 0.0)
            };
            let (Some(outer), Some(inner)) = (entry(minor), entry(minor - wall)) else {
                continue;
            };
            if (outer.chart, inner.chart) != (Sign::Negative, Sign::Negative) {
                continue;
            }
            let hit = |k: usize, c: Crossing<f64>| {
                let run = Run::about(faces[k], c.chart, c.ends);
                (
                    RayHit::crossing(faces[k], c.t, 0.0, -1).on([run, None]),
                    (c.t, c.t),
                )
            };
            let (a, b) = (hit(0, outer), hit(1, inner));
            let along = OnSurfaces::new(&body, line, band());
            shown += usize::from(negative(OnRay::past(&along, (&a.0, a.1), (&b.0, b.1))));
            if negative(OnRay::past(&along, (&b.0, b.1), (&a.0, a.1))) {
                wrong += 1;
                first.get_or_insert((spine, minor, wall, q, d, outer.t, inner.t));
            }
        }
        println!("{shown} shown, {wrong} wrong; the first {first:?}");
        assert!(shown > 1_000);
        assert_eq!(wrong, 0, "beside {shown} shown");
    }
```
