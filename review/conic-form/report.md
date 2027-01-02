# Review: a conic's form on a cone, about the held point (PR 12446)

Two heads are covered, and each result names its own.

- **H1** = `6a75f62c712`, against main `e0adbc45957`. All eight claims were tested here.
- **H2** = `41d055b9924`, against main `bc601286bf3`. It differs from H1 in `geom/src/curves/conic/polynomial.rs` and a tracker row. I tested how the second direction is read, repeated C1 and C2, and repeated the draws of C3 that matter.

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. I found no wrong answer from `cross` on either head. MINOR 1 and MINOR 2 are corrections to what the PR says. MINOR 3 is a row to add.

## Findings

**MINOR 1. Near-level sections of flat cones are refused more often than on main at the least ε.** `implicit::conic_cone_form` (the length), PR body "No cell refuses more". Confidence: sure. DEMONSTRATED.
The PR's statement is true of its own draw, and false of sections tilted by a little. Cones within 0.17 rad of flat, ε 1.37e-12, conics as large as the cone's own section, tilts from 1e-8 up to the bound given, 4,500 draws a row:

| head | tilt up to | main refuses | head refuses | answered on main, refused now |
|---|---|---|---|---|
| H2 | 1e-6 | 1,428 | 1,951 | 589 |
| H2 | 1e-3 | 2,126 | 2,236 | 291 |
| H1 | 1e-6 (9,000 draws) | 2,871 | 3,952 | 1,228 |

At ε 1e-6 and 1e-9 the same draws refuse fewer in total, and still about 250 of 4,500 flat ones are newly refused at 1e-9. "Four single poses, all with small conics" therefore understates it: these conics are metres across. One of them has radius 12.3 m, slope `k` 4531.57 and crosses by 1.26 µm. The refusals are loud, and most of those I printed are `ConeRootSlack`. I accept the trade, but the PR should state it.

*One pose traced* (H1, flat, ε 1e-9). The length falls from 925 to 2.08. Main reads `EdgeFacePose::SecondHarmonic` at 1.9e-10, so zero, and places the roots in the first-harmonic lane. The head reads 8.5e-8, so definite, goes to the quartic ladder, and its slack (1.0e-6 m) is past the band. Main's longer length had made the second harmonic look smaller than it is. I switched the two changes separately on H1: the length alone accounts for every moved answer.

**MINOR 2. `apex_spread`'s charge does not cover what its offset rounds to, away from the world's origin.** `curve_face/conic_quadric.rs:577`, comment at `:585`. Confidence: sure. DEMONSTRATED (H1; this code is the same on H2).
The comment says each term is no longer than the carrier's reach from the held point, or the depth. The point itself is formed in world coordinates, so its rounding follows its distance from the origin. Over 4,000 conics through an apex, against 60-digit arithmetic:

| apex from the origin | held at the apex: past the charge | held at a circle: past the charge | worst |
|---|---|---|---|
| 0 | 0 | 0 | 0.23 of it |
| about 1 m | 214 of 1,018 | 113 of 1,007 | 76 times |
| over 100 m | 622 of 694 | 528 of 785 | 7.8e4 times |

The worst error is about 5e-14 m, where the charge was 8e-19 m. Main has the same gap and the same charge at the apex hold, and the error is far under any ε, so nothing here blocks. The comment claims more than holds.

**MINOR 3. The mutant that the PR lists as caught by nothing can be caught, and a row for it is below.** `Position::squared_distance`, PR body "Mutants". Confidence: sure. DEMONSTRATED on both heads.
"That form's other roundings are wider" is not so where the form is a distance from a point. Take the conic's centre out along `x` and a second direction with no part along `x` but its rounding: then the whole slope of a sphere's form at 0 is that rounding. With `squared_distance` read off the stored `v` alone, 56 of 64 such circles leave the bound, by up to 16.4 times it. Unplanted, none do (worst 0.63 of the bound on H1, 0.92 on H2).

**NOTE 4. An elliptic wall's second direction, and a plane chart's, are still taken as exact.** `curve_face/conic_elliptic.rs:74`, `elliptic_wall.rs:383`, `pcurve_cache.rs:14837`. Confidence: likely.
These hand a surface's `v_ref()`, which is a rounded `axis × û`, to `Position::height` as its exact `n`. It is this PR's defect on the surface's side. On H1, 1,000 of 1,000 drawn heights along a wall's `v_ref` were off the exact product's by more than their bound. The gap is the cross product's own rounding times the distance, so about 1e-15 m at 10 m. If the stored direction is meant to be the wall's, that should be said. I did not look for an answer that it moves.

**NOTE 5. Some coefficient bounds hold to first order only.** `Position::squared_distance`, `conic_cone_form`. Confidence: sure. DEMONSTRATED.
- About an axis, a constant or a square whose true value is second order can carry an error of exactly 0. It was off by 2.4e-22 m² at most. This is the same whichever `v` is read, and older than this PR.
- New on H2: in the plain distance, 96 of 20,000 `σ` coefficients pass the bound for the exact direction by a unit in the last place. There the coefficient is all rounding, and `second_off` carries none of its own.

No value or range at a parameter left its bound in any draw, since the evaluation's own charge covers both. "Each coefficient's bound holds" is false only in this sense.

**NOTE 6. No row now holds a conic's end in the band's gap on a cone.** `cone_end_rows::an_arc_ending_at_a_shallow_crossing_of_a_cone_owes_its_ends`, `cone_end_rows.rs:115`. Confidence: likely.
The first arc used to assert `CrossWhy::End` at its start. It now asserts only `is_err()`. I planted "a cone's end in the gap reads as off" and ran the 710 fast rows of `curve_face` (H1): one went red, `an_end_at_the_apex_is_held_by_the_poses_apex`, which draws lines. A conic at a cone whose end alone is in the gap would restore it. I looked at seven starts of this carrier at six ε and found none that refuses on its end.

**NOTE 7. The closed tracker row describes H1.** `work/oneround/a-cone-sections-form-derives-its-apex-at-f64-as-if-it-were-exact.md`. Confidence: sure.
It says that the two rows are green on 60 seeds. The PR body says that this was two earlier forms, and that the present one was run on 24.

## The claims

| Claim | Result |
|---|---|
| C1, the form | **Stands (executed), both heads**, but for NOTE 5. H1: 9,000 poses and 45,000 parameters; H2: 6,000 and 30,000. Half are held at circles 1e-9 to 1e3 m up. No value and no residual left its bound (worst 0.993). |
| C2, the lesser length | **Stands (derived, and executed on both heads).** With `g = ρ cos α + \|a\|` and `m = cos²α·ρ² + a²`, `m ≤ g² ≤ 2m`, and `g` is the distance from the apex times the sine of an angle. On the poses of C1, `g ≤ L`, `\|F\| ≤ \|res\|` and the floor all hold. After rounding each maximum is still a bound, because `range_over_turn` is widened by more than the square root loses. At `Interval` the enclosures hold too. |
| C3, what was decided right | **Falsified as worded** (MINOR 1). No right answer became wrong. I found no reader that still takes `per` or `floor` for the reach from the apex (read). |
| C4, the second direction | **Falsified for surfaces** (NOTE 4). For conics it stands (executed). On H1 I tried a reading that needs neither bound, `v·n` plus the compensated remainder of each cross product: 1,200 poses and 109 rows, all green. H2 does this. |
| C5, the apex's spread | **Falsified as worded** (MINOR 2). At the apex hold the charge equals main's (executed, 2,000). |
| C6, no wrong miss on main | **Stands (executed).** It is the right question: `cross` ships and the door does not. Of 17,411 draws the door counts low in 423 (H1) and 537 (main). On its own arc `cross` is right in all of them. On an arc over the roots it is right in 5 and 3, and refuses the rest. |
| C7, the three changed tests | **Stands, with NOTE 6.** The arc row still goes red with a cone's end and run unread, at its second arc (executed). The two `pn_apex` rows are value for value the same on a cone held at its apex (read), and pass. They were not wrong on today's cones, as the PR says. |
| C8, the rows can go red | **Stands (executed)**, with MINOR 3. Table below. |

On main's form the judge called a few answers wrong at ε 1.37e-12. The two I printed are circles of radius 24 and 30 km, met less than 0.1ε past ε, where a coordinate's own rounding is as large.

### Mutants

Planted behind a run-time switch, over the conic, cone and apex rows of geom-brep and the `a_conics_form` and `pn_apex` integration rows. Unplanted, all pass on H1 (79 and 30).

| Mutant | Head | Red |
|---|---|---|
| form about the derived apex, taken as exact | H1 | `a_cone_sections_form_stays_within_its_bound`, `an_ellipses_form_stays_within_its_bound_on_every_chart` |
| length without `√2` | H1 | `a_conics_form_stands_between_its_floor_and_the_residual` |
| longer length always; either length alone | H1 | the same row, each |
| floor without its square root | H1 | the same row, and `two_crossings_under_eps_apart_in_depth_are_one_touch` |
| held radius dropped | H1 | six rows, both "within its bound" rows among them |
| apex spread's rounding uncharged | H1 | `the_apexs_spread_grows_with_the_held_circles_distance` |
| `height` off the stored `v` alone | H1, H2 | `a_flat_cones_level_circle_holds_…`, `a_cone_sections_form_…` |
| `height` off the exact product alone | H2 | `a_height_near_the_axis_holds_its_exact_jet`, `a_heights_pair_bounds_hold_where_its_dots_cancel` |
| `squared_distance` off the stored `v` alone | H1, H2 | none of them; the row below |

## The three checks asked for on H2

**1. Both bounds, for both directions.** 20,000 poses in exact rational arithmetic, over centred and anchored ellipses. They include frames and directions along which a product cancels, exactly or down to 1e-16. ε is no input to either reading, so the three ε enter in check 2.
- `height`: no coefficient is past its bound, for the stored `v` or for the exact product.
- `squared_distance`: as NOTE 5, and otherwise none.
- The cone's form, needles included, judged with each `v` in turn: 6,000 poses, no value past its bound.

Each bound needs its half. Read off one direction alone, `height` left the other's bound in 2,785 poses (off `v`) and 5,778 (off the product). `squared_distance` off `v` alone left it in 1,287.

**2. The rounding moves no answer: confirmed on H2.** I put the head beside the head with both readings off `v` alone, at ε 1e-6, 1e-9 and 1.37e-12: 54,000 draws on cones (half of them near-level sections) and 23,818 on spheres and walls. No answer moved and none was wrong.

**3. The surviving mutant can be caught**: MINOR 3. The row passes unplanted on H1 and H2, and goes red on both with the mutant. It uses only what the crate's tests already have.

```rust
/// **A sphere's form holds a conic's second direction as stated**: where
/// the conic stands along `û`, its slope is `2·E·b·v_x` over the length, of
/// a centre `E` out along `x` and a second direction with no part along `x`
/// but its cross product's rounding.
///
/// Mutant: `squared_distance` read off the stored direction alone, red.
#[test]
fn a_spheres_form_holds_its_conics_second_direction_as_stated() {
    use crate::exact_q::Q;
    let q = Q::of;
    for i in 0..64 {
        let (a, b) = (0.1 + 0.02 * f64::from(i), 0.3 + 0.013 * f64::from(i));
        let w = Vec3::new(0.0, -a.sin(), a.cos());
        let frame = geom::Frame::new(
            Point3::new(100.0, 0.0, 0.0),
            Vec3::unit_x() * b.cos() + w * b.sin(),
            Vec3::unit_x() * -b.sin() + w * b.cos(),
        );
        let circle = geom::Circle::new(frame, geom_core::Size::fixture(1.0));
        let (n, u) = (frame.axis(), frame.u_ref());
        let vx = q(n.y).mul(&q(u.z)).sub(&q(n.z).mul(&q(u.y)));
        // Radius 0.5, so the form's length is 1.
        let form = crate::conic_sphere_form(&circle, Point3::origin(), 0.5);
        let slope = form.f.jet_at(0.0)[1];
        let gap = q(slope.value).sub(&q(200.0).mul(&vx)).ratio(&q(1.0)).abs();
        assert!(gap <= slope.error, "{i}: {gap:e} past {:e}", slope.error);
    }
}
```

I ran it as written on H2, put in `pcurve_cache/circle_lane_rows.rs` with no probe in the tree: green as the head stands, and red with `second_off` left out of `squared_distance`. On H1 I ran it as a probe that counts.

## Spec deviations

Against the row that the PR closes:

- "A row draws sections of cones held at circles and at their apexes, and the form is within its bound of the exact one for each": met.
- The change of length is outside that row. The PR reports it. Its cost is under-reported (MINOR 1).
- The weaker assertion in the arc row is reported. That no other row took over what it held is SILENT (NOTE 6).
- The row's count of seeds is from an earlier form: SILENT in the row, reported in the body (NOTE 7).

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Not exercised: Q5, Q8.

- **S1 (Q1), matters most.** `implicit.rs:1013`, and the same in `conic_cone_residual` (`:1129`). The axial part `(r + k·h)·cos α` is written by hand in both, and the doc links `canonical_form::cone_axial`, which is that formula. `:1018` also divides by the slope, as `Cone::above_apex` does. The running types may be why, but nothing says so. Confidence: likely.
- **S2 (Q1, Q7).** `polynomial.rs:186` and `:251` (H2). `height` reads twice and takes the larger error, and `squared_distance` carries the same difference as a charge on each component. One idea has two mechanisms in neighbouring functions, and no text says why they differ. Confidence: likely.
- **S3 (Q6).** `polynomial.rs`, `squared_distance` (H2). "It adds no rounding charge" holds by the census of marks. The difference still enters through `with_charge`, and `geom-core/README.md:434` says that no site holds a rounding bound. The count is kept, and the practice grows by one reader. Confidence: unsure.
- **S4 (Q1, Q7).** `polynomial.rs:142` (H2). Three notions of a conic's second direction now live side by side: the stored `v`, the exact product, and the polar factor that the conic oracle reads. The doc of `second_off` explains the first two well. I would want one place that says which one a conic *is*. Confidence: unsure.
- **S5 (Q3).** `cone_end_rows.rs:115`. `assert!(read.is_err())` passes on any refusal, so a regression that refused everything would pass there. It is NOTE 6 seen as a test. Confidence: sure.
- **S6 (Q2).** `implicit.rs:1002`, `implicit.rs:1126`, and line 15 of `tests/a_conics_form_on_a_cone_is_a_number_at_every_slope_held.rs`. New doc lines are left unwrapped, well past their neighbours. Confidence: sure.

The class: one formula or one idea, spelled a second time beside its first.

## Rubric

- **Idiom and structure: 4.** The form asks for no apex and reads only stored numbers. S1 and S2 are the exceptions.
- **Test quality: 4.** Nine of the ten forms that I planted on H1 went red on a named row. The tenth needed the row above, and one assertion was weakened.
- **Doc and comment honesty: 4.** The body reports its surviving mutant, its unrun suites and its changed tests. "No cell refuses more" and the comment in `apex_spread` claim more than holds.

## What I ran, and what I only read

Ran, H1:
- C1 and C2: 9,000 poses. C4's alternative: 1,200.
- `cross` beside main's form: 162,000 general draws, then 54,000 more with the apex's own root excused. Near-level sections: 202,500 in three runs, and some smaller ones. Cones held at circles: 36,000 on the head alone.
- C5: 4,000 conics through an apex. C6: 17,411 draws on each form.
- geom-brep's `curve_face` and lane rows, unplanted: 790 passed and none failed before my time limit stopped the run. Ten planted forms over 109 rows, and two more over the end rows.

Ran, H2:
- 20,000 poses of the two readings, unplanted and under each of three planted ones. 6,000 poses of the cone's form.
- 54,000 cone draws and 23,818 on spheres and walls for the rounding. 81,000 near-level draws beside main's length.
- 145 rows unplanted, all green, and three planted forms over them.

"Main" above is main's length and its reading of `v`, switched on inside the head's build. It is not a build of main.

Only read: the readers of `per` and `floor`, the `pn_apex` changes, and the sites of NOTE 4 but for the wall's height. Not run: topo, sweep, clippy and the slow sets. The length's and the spread's mutants were not repeated on H2, where that code is unchanged.

In the first 162,000 draws my judge called 572 answers wrong on both forms. All but 2 were conics through the apex, whose double root the pose answers and the judge did not excuse. The other 2 were ellipses thinner than ε. With both excused the later draws had none on the head.
