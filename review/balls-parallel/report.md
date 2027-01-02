# Review: where a parallel's image lies on a ball (PR 12488)

Head `24f9dca2709e6691cecaf375afddb87da9b0122c`, base
`b35ef81c4870fe1203b23a3114346ea28cbb8584`. One full review.

## VERDICT: APPROVE-WITH-FIXES

On a ball the change does what it says: in every draw the gap is held, the
bound is the gap itself, and nothing that main accepted is refused. On a
spheroid the claim is stated too strongly. The new image is the rim's central
projection, and on a tall spheroid that stands farther from the rim than main's
image did. A class of rims within ε that main imaged is therefore refused here,
and nothing in the PR says so. No whole valid body changed from built to refused
in my draws, because an earlier check already refuses the same rims.

"Main" below is main's formula put back behind a run-time switch in the head's
own build (the `asin`, `polar_read_radius` and the charge), and not a second
build of the base.

## Findings

### MAJOR

**M1. A rim within ε of a tall spheroid, which main images, is refused, and the
doc says that this cannot happen.** DEMONSTRATED.
`crates/geom-brep/src/pcurve_cache.rs`, `PoledChart::parallel_point`, and
`sphere_parallel_rows.rs`,
`a_parallel_within_the_band_images_within_it_at_every_latitude`.

- The doc says that "at every latitude it moves along the surface by no more
  than the point does". That holds on a ball. On a spheroid of radii `a` and `c`
  the image stands up to `(a² + c²)/(2ac)` times the rim's distance away from
  it: 1.25 at 2:1, 1.67 at 3:1, 2.6 at 5:1, 5.05 at 10:1. The readings reach
  those factors.
- Main's image, at the rim's height, is nearly the nearest point away from the
  poles of a *tall* spheroid, so there main is better. On a flat spheroid, and
  beside any pole, the head is better.
- The rows miss it. They move a rim along the axis only, by half an ε at most,
  and the tallest spheroid is 2:1, where the factor leaves room.
- The row that this unit works from
  (`work/oneround/site-rounding-charges-owed-a-re-posing.md`) asks that "a class
  of valid bodies that a unit newly refuses is reported before it lands". The
  PR is SILENT on this one.

`PcurveCache::certify` on whole turns at ε 1e-9, 400 rims a line, `d` the rim's
distance from the surface along its normal:

| c/a | d | both accept | head only | main only | neither |
|---|---|---|---|---|---|
| 1 | 0.5 ε | 136 | 264 | 0 | 0 |
| 1 | 0.9 ε | 56 | 344 | 0 | 0 |
| 0.4 | 0.9 ε | 33 | 204 | 0 | 163 |
| 2 | 0.9 ε | 34 | 236 | **58** | 72 |
| 3 | 0.9 ε | 24 | 197 | **117** | 62 |
| 5 | 0.5 ε | 111 | 186 | **103** | 0 |
| 10 | 0.25 ε | 154 | 150 | **96** | 0 |
| 10 | 0.5 ε | 44 | 158 | **198** | 0 |

ε 1.37e-12 and 1e-6 read alike. One pose: `a` 0.4423, `c` 2.2114, the rim at
0.8156 of `a`, half an ε inside. The head answers `Escalated { check:
MapResidual, margin 1.238e-9 }`, and main certifies.

*Reach today.* The same class is refused through `mef` where the rim is
described by one chart (`EdgeDescriptionSpec::Chart`) and at the mint where it
is on a pair: 44 of 252 poses each. In 756 bodies cut flat, with the rim an
`Intersection`, none was built by main and refused here. Rung 3 refuses those
rims first, by the factor that the new OVOID row describes. Once that row is
cured, this image is what refuses them. Confidence: sure of the class and the
doc; likely that no valid whole body meets it today.

*What would close it*: the doc and the row's doc saying what holds on a
spheroid, the class named in the PR, and a tracker row for the spheroid's image
at the nearest point (with the chart's inverse, which reads the same
projection). Re-posing it here is not needed for the merge.

### MINOR

**m1. The bound is formed the long way round, and over a box it is twice as wide
as main's.** DEMONSTRATED. `pcurve_cache.rs`, `incidence`, the
`SphereParallel` arm. The comment and `EnvelopeStatement` both say that the
factor is `κ = r/m − 1`. The code instead forms `rho = R·(out/point)`, squares
it, and `class_circle` recovers `κ` from `ρ² − ‖a_r‖²`. At `Interval`, with the
rim's radius a box of half-width `w` on a unit ball, the envelope is 6.24·w,
where main's is 3.08·w. So at `w` = 0.3 ε main certifies rims of radius 0.6,
0.1, 1e-3 and 1e-5, and the head refuses all four (`EnvelopeTerm(Radius)`, upper
end 1.87e-9). Passing `κ` straight to `constant_and_pair` reads 4.00·w, and
brings the `f64` family's worst from 24 to 16 u·D. Confidence: sure.

**m2. The family does not hold the whole margin, or the admitted draws.**
`sphere_parallel_rows.rs`, `a_parallels_miss_holds_the_floor_at_every_latitude`.
It reads the `Radius` term alone and not the total, for radii ratios of 0.4, 1
and 2. Over ratios from 0.01 to 100, radii up to 0.9 of the box and centres
anywhere in it, I read the total at up to 24.7 u·D of 32, where the PR says 14.
The charge may still go, but the room is 1.3 times and not 2.3. Confidence:
sure.

**m3. The new OVOID row covers half of what it found.**
`work/ovoid/a-rim-half-an-epsilon-off-a-flat-spheroid-is-refused-as-a-kernel-limit.md`.
Rung 3 refuses rims off *tall* spheroids too, away from the pole: at 2:1 a rim
0.9 ε off, at 3:1 one 0.5 ε off, at 5:1 one 0.25 ε off. The title and the body say
"flat", and name 2:1 as a case that builds. A lane that cures the flat case
alone would close it. Confidence: sure.

**m4. No exact row sees the squash.** With the squash dropped or applied twice
in both the derivation and the check, the family row and
`a_parallels_miss_reads_its_exact_pose` stay green, the second because it is a
ball only. The ε/2 row, the body row and the older fuzz do catch it. A
spheroid's exact pose is below. Confidence: sure.

### NOTE

**n1.** On very flat spheroids a rim that is *on* the surface to its stored
digits can still be refused: 639 of 4000 at a ratio of 0.01 and 158 at 0.02,
with centres out to the box's edge. Main refuses 3218 and 2933 of them. It is
M1's factor on the coordinates' own rounding. Confidence: sure.

**n2.** The bound leaves out the rounding of the stored angle, which main's
charge was there to cover. The true gap passes the envelope by at most 5.6
roundoffs of the ball's size plus its centre's largest coordinate, well inside
the floor. The doc of the arm no longer says so. Confidence: sure.

**n3.** A rim tilted by 0.9 ε is refused, here and on main alike
(`MapResidual`, 1.125e-9). It is not this unit's. Confidence: sure.

**n4.** `a_cone_sections_form_stays_within_its_bound` goes red on most free
seeds. It reads cones, fails the same with main's formula, and is already filed
under `work/green/`. Confidence: sure.

## The claims

**C1, the bound holds the gap: stands (executed).** 18,000 turning circles at
three ε, and 12,000 still ones at two, the incidence test skipped so that they
could stand off by up to half the radius. Radii 1 mm to 900 m, ratios 0.01 to
100, rims from the equator to 20 Kε, centres and tilts to 0.95 ε, whole turns
and arcs, both windings. The image less the edge was formed at 60 digits and its
largest length read at 4,001 points a span. The envelope is never under it by
more than rounding (n2). On a spheroid the charge is the gap in the world.

**C2, not much larger: falsified on a tall spheroid (executed).** Against its
own image the bound is tight: at most 1.0003 times the gap for a centred,
untilted rim. Against the rim's distance from the surface it is M1's factor. On
a ball it is the distance itself. On balls and flat spheroids, at three ε for
the ball, none that main accepted was refused.

**C3, the critical places: stands (executed),** on a ball, a flat and a tall
spheroid, as a whole turn and as an arc:

| place | answer |
|---|---|
| still at the pole, on it or half an ε in or past | check 2, `IntervalNotForward`, as main |
| turn in the band's gap | no image, `NoGeneralLane` or `GeneralLane`, as main |
| turn at 1.0001 Kε | certifies; main refuses |
| turn at 2 Kε, its centre 0.9 ε past the pole | certifies at 0.9 ε; main has no angle |
| the same, 5 ε and 20 ε past | incidence undecided, then off, as main |
| still or turning at the ball's centre, or near it | incidence refuses, as main |
| the same with the incidence test skipped, `h = 0` | latitude and envelope both NaN, so it refuses |
| the equator, on it, 1e-320 up, or ε/2 out or up | certifies |
| a tilted great or small circle | the projected image, unchanged |
| a circle far off the surface | incidence refuses |

**C4, the corners agree: stands (read, with the body row executed).** I
searched for `sqrt` over a difference of squares or a product of `(r − x)(r +
x)`, and listed `atan2`. No reader takes an existing parallel's latitude or
radius off its height. Roots that the author does not name, all harmless:
`geom/src/cover/carrier.rs` (`arc_forms`, `√(square − h²)`, at `Interval`, so
only wide beside an axis); `topo/src/offset_axial.rs` (`crossing_of`) and
`topo/src/shell.rs`, which build or search and compare with no image. The three
`asin`s are as the author says.

**C5, boxes and duals: stands (executed), but see m1.** 4,000 boxes of every
length, half at a still winding, 20 members each: none of the 80,000 is above
its box's bound. No box that holds the axis gave a finite bound at a turning
winding. At a dual the latitude's tangent is `atan2`'s at mid-latitude, near
the pole, at 30 Kε from it and at the equator, and zero for a still circle.
Main's is infinite or NaN beside the pole.

**C6, the charge may go: stands (executed), with less room than stated (m2).**
The harness's reading can go red: `value.min(hi)` drops the low end, and the
distance to `hi` is still held both ways. Main's formula fails it.

**C7, nothing else moved: falsified at the image (M1, m1); stands for the bodies
I built.** Both restated rows read right. The zone row passes at 1.37e-12 and
fails there with main's formula. The doc of
`a_zero_winding_parallel_near_the_pole_is_bounded` is true of the new image.

**C8, the rows can go red: stands (executed).** 187 rows of `pcurve_cache`, and
the two `topo` rows:

| plant | new rows that caught it | older rows |
|---|---|---|
| main's formula whole | all four, and the body row | the zone row, at the least ε |
| the `asin` in the derivation alone | ε/2, still circle, body | 3 |
| the lift dropped | exact pose | 3 |
| the squash dropped, or twice (both places) | ε/2, body | 3 |
| the squash dropped, derivation alone | ε/2, body | 3 |
| a still circle at its own direction (both) | still circle, exact pose | 1 |
| the same, derivation alone | still circle | 3 |
| the latitude's sign | ε/2, still circle | 12 |
| the lift's sign | none | none |

The last is no defect: the lift enters only squared, or in a product whose size
is taken, so its sign changes no reading.

## Deviations from the rows that the unit closes

- `a-km-sphere-zones-pcurve-envelope-escalates-its-radius-term-at-1e-12`: met.
- `site-rounding-charges-owed-a-re-posing`, U7: the site is re-posed and the
  count is right. The newly refused class is SILENT (M1). "The admission floor
  covers it, with its family's test read at `Interval`" is met in part (m2).
- The flat spheroid's smaller offset in the body row: reported, with a row (m3).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 as far as the arms, their callers and
the two row files. Those that matter most come first.

- **One latitude, spelled in several places** (Q1). `PoledChart::parallel_point`
  with `direction_angle`, `mesh/src/join.rs:655` and `:659` (`atan2(h/c, ρ/a)`),
  and `pcurve_cache/projected.rs:1781` each write a spheroid's latitude of a
  point. The PR's argument is that they agree, and nothing holds them to it.
  Any cure of M1 has to change all of them. Likely one of a class: the chart's
  inverse has no single home. (likely)
- **The comment states a formula that the code does not use** (Q2, Q5).
  `pcurve_cache.rs`, the parallel's arm: "`1 + k` times it, `k` the point's gap
  from the sphere over its distance". No `k` is formed there; see m1. (sure)
- **A row that has lost its subject** (Q4).
  `a_zero_winding_parallel_near_the_pole_is_bounded` runs two cases that differ
  by the sphere's parallel's radius at that height. A still circle now images
  at the pole whatever that radius is, so the two cases read one thing. (likely)
- **The retired formula is told five times** (Q2): in `parallel_point`'s doc,
  `sphere_parallel_rows.rs`'s header and two of its rows, and
  `rim_near_a_pole_rows.rs`'s header and row. Each re-derives why `asin` was
  bad. One telling, at `parallel_point`, would serve. (sure)
- **A bare sentinel** (Q7). `parallel_point(beta: i32, ..)` takes a winding only
  to ask whether it is zero, and each caller passes it on to
  `class_circle`, which asks again. (unsure)
- **The body row's shrunk offset names no row** (Q6).
  `rim_near_a_pole_rows.rs`: "a flat spheroid's incidence is read up to its
  radii's ratio over the distance" gives no link to the OVOID row that would
  let it go, and `half` is shadowed by another `half`. (sure)
- **Ragged reflow** in `parallel_point`'s doc ("without bound at the pole. A"),
  in the body row's doc and in the U7 paragraph. (sure)

## Rubric

- Idiom and structure: **4**. One small method read by the derivation and the
  check, a charge and a helper gone; `κ` is taken the long way round.
- Test quality: **4**. Every defect planted is caught; the draws stop at the
  ratio and the offset direction that hide M1.
- Doc and comment honesty: **3**. Careful and mostly exact, but the central
  sentence is false on a spheroid, and a refused class goes unsaid.

## Executed, and only read

Executed: C1 30,000 draws; C2 66,000 poses on both formulas at three ε; C3 138
poses; C5 4,000 boxes, 15 duals and 70 chains; C6 104,000 draws on the head's
formula at two ε, and the author's row at three; C8 ten plants; 756 cut bodies
on both formulas with the rim an `Intersection`, and 252 under each of three
other descriptions; the PR's five new rows and the zone row.

Only read: C4's search; the census table of six charges in the ONEROUND row; the
PR's table of single rims; the slow rows, and the fast sets, which I did not
repeat. The author's gate had not run on the head when I looked: its build and
test jobs read "skipped".

## Rows worth keeping

Both go in `sphere_parallel_rows.rs`. The first is red at the head, 12 of its 24
poses refused (4 with main's formula), alike at ε 1.37e-12, 1e-9 and 1e-6. It
belongs with the tracker row that M1 asks for. The second passes, and fails with
the squash dropped or doubled and with main's formula.

```rust
/// **A rim half an ε off a tall spheroid, across its surface, is imaged
/// within ε of itself.** *Red today* past a ratio of `2 + √3` of the radii:
/// the image is the point's central projection, which stands up to
/// `(a² + c²)/(2ac)` times the point's distance away from it.
#[test]
fn a_rim_within_the_band_of_a_tall_spheroid_images_within_it() {
    let band = band();
    let mut off = Vec::new();
    for polar in [2.0_f64, 5.0, 10.0] {
        for cosine in [0.1_f64, 0.5, 0.7, 0.9] {
            for share in [0.5, -0.5] {
                let sine = ((1.0 - cosine) * (1.0 + cosine)).sqrt();
                let m = (polar * cosine).hypot(sine);
                let d = share * band.zero();
                let (rho, h) = (cosine + d * polar * cosine / m, polar * sine + d * sine / m);
                let frame = tilted();
                let surface = Surface::Spheroid {
                    frame,
                    radii: geom::SpheroidRadii::fixture(1.0, polar, Tol::witness()),
                };
                let circle = Curve3::circle(
                    frame.origin() + frame.axis() * h,
                    frame.axis(),
                    geom_core::Size::fixture(rho),
                    frame.u_ref(),
                );
                let image = chart_pcurve(&circle, &surface, band).unwrap();
                if let Err(e) = PcurveCache::certify(image, 0.0, TAU, &circle, &surface, band) {
                    off.push(format!("polar {polar}, cos {cosine}, {d:e} off: {e:?}"));
                }
            }
        }
    }
    assert!(off.is_empty(), "{} refused: {off:#?}", off.len());
}

/// **The arm's exact pose on a spheroid**: radii 40 and 12.5, a circle of
/// radius 12 at height 5, whose squashed point is 20 from the centre, images
/// at radius 24 and height 10, a miss of 13.
#[test]
fn a_parallels_miss_reads_its_exact_pose_on_a_spheroid() {
    let surface = Surface::Spheroid {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radii: geom::SpheroidRadii::fixture(40.0, 12.5, Tol::witness()),
    };
    for side in [1.0, -1.0] {
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, side * 5.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(12.0),
            Vec3::unit_x(),
        );
        let read = radius_term(&surface, &circle, 1);
        assert!((read - 13.0).abs() <= 1e-13, "{read:e}");
    }
}
```
