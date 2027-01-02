# Review: the cone's readers from the held circle (PR 11948)

Reviewed at `e9af05e0360276e31e7af0791186841173c8ca70` against `41fefcf02be5301dcfd6283dbb3bd9fede22bdee`. Every `file:line` is at that head unless it says *main*.

The unit merged while this review was paused (`bca5f04eb5`, 2026-12-30), after another review. So each finding also says whether it stands on main at `7be8f2974de` (2027-01-02). **Main was read, and nothing was built or run on it.**

## VERDICT: APPROVE-WITH-FIXES

No body that ships today is answered otherwise, except by roundings at the band's own edges (finding 4). Two readers of the family were missed. One of them, in `topo::ruled_region`, is still wrong on main (finding 1). Fix it before any mint holds a circle.

## Findings

### MAJOR

**1. `RuledFaceRegion::aimed` reads `v` as the distance from the apex.** `crates/topo/src/ruled_region.rs:976-985`, main `:997-1007`. BY-INSPECTION. Confidence: `sure` that it is misread, `likely` that it can give a wrong side.
On the path that runs along `p`'s ruling to the target's parallel, the cone's arm takes `reach = |vt|`, sets the corner at `v = ±reach` and turns the leg outward by the sign of `|vt| − |vp|`. Both values are chart `v`s on the stored surface, from `region::level` (`chart_second`) and `QueryFoot::uv`. Take a wall held at a circle, `p` at `v = −0.5` and the target at `v = −0.2`, both on the opening nappe. The gap is −0.3, so the leg runs 0.3 toward the apex, to −0.8. The corner is placed at `+0.2`, and the second leg starts there. The true corner is at −0.2, outward. So the two legs are not one connected path, and the comment "it only steers" rests on their being one. `region::read_path` (main `region.rs:1754-1776`) reads the second leg where the first meets no edge, and takes its closest crossing for `p`'s side. So `p` gets the side of another point, and nothing refuses. `Path::Joined` is safe: it asks that the second leg pass the placed point, and refuses. `region::schedule` tries the aimed paths only after the four single legs, which is a reason that a build can miss this. No run that the body reports showed it.
**On main: STANDS, unchanged, and family E of the row does not list it.**

**2. `cell_region::path_on_face` reads a place's nappe as the sign of its `v`.** `crates/topo/src/cell_region.rs:1417`. BY-INSPECTION, `sure`. **The other review found this one. Mine did not:** I had listed `cell_region` only for its apex accessor. From a circle, a path between two places on the far side of the circle can run through the apex onto the other nappe and not be refused, and a path across the circle on one nappe is refused.
**On main: FIXED** (`95adac5a633`, by `radius_along`).

**3. A slender wall's projected image is answered from a circle, past its bound.** `crates/geom-brep/src/pcurve_cache/projected.rs:383` (`v_of_slant`), with `chart_frame`. DEMONSTRATED, `sure`.
The body, the row's family F and the doc of `a_projected_image_is_one_or_a_refusal_wherever_the_cone_is_held` all say it is refused from each hold and never answered. With the wall's axis along a coordinate axis, the far apex rounds along that axis alone. The image and its twin share that rounding, so no term of the envelope sees it. The unit's row stands on one axis, `(0, 0.6, 0.8)`, where the rounding falls across the axis.

- Command: the lib test binary of `geom-brep`, filter `cone_review_rows`, on the code at the end of this report.
- Output: `k = 1.2e-7, r = 0.33: 1.1873931837769233e-9 off, bounded at 5.05992582130886e-16`, and the same at `k = 1.1920928955078125e-7, r = 0.7` (1.467e-9) and `k = 2.3e-7, r = 0.7` (1.041e-9). The band's zero is 1e-9.
- 400 random axis-aligned walls held at a circle: 188 refused, 212 answered, 58 of them off by more than the band's zero, the worst by 2.65e-9. The merge base's `geom` and `geom-brep` refuse all 400, so the unit turned those refusals into answers.
- From the apex, head and base agree: 182 refused, 218 answered, 64 past the zero. That part is older than the unit, and part of it is the surface's own evaluation that far from its apex.

**On main: the circle's half is GONE by reading** (PR 12332 writes the image from the held point; `v_of_slant` is no more). The apex's half, which is what every mint holds today, looks unchanged and was not run there. Main's row still stands on the one tilted axis.

### MINOR

**4. "No outcome changes" is not so at the band's edges.** `Cone::above_apex`, read at `crates/geom-brep/src/pcurve_cache.rs:14663`, `:14818`, `:14920` and `:17602`. DEMONSTRATED, `sure`.
At the apex `above_apex(h)` is `(0 + h·k)/k`. That is not always `h` at `f64`, and at `Interval` it is wider by the slope's own width: `k` in `[0.1, 0.3]` takes 0.7 to `[0.233, 2.1]`. Over 18,000 answers on apex-held cones, head against base:

| Heights | What changed |
|---|---|
| away from the band, and every focal section | nothing, bit for bit, at `f64` and `Interval` |
| `f64` rims within an ulp of 1e-8 | 9 of 600 accepted became refused, 4 of 600 refused became accepted, 8 changed refusal |
| `f64` rulings there | 23 swap between a harmonic and a projected image |
| `Interval` rims at 1e-8 | 174 of 600 accepted became refused, 126 changed refusal |
| `Interval` rulings at 1e-8 and at 1e-9 | 299 and 300 of 600 go from harmonic to projected |

An in-band refusal's margin also moves by ulps on the record. The cone walk's bound (`chart_singularity::step_bound`) moved in 731 of 3,000 walks, by at most 4.4e-16 of itself. I saw no wrong answer among them. The `Interval` part matters most where a box gives the slope a real width.
**On main: STANDS.** `above_apex` is the same formula, and its doc says that it errs by a rounding "which only a point beside a far apex feels". The `Interval` widening is not in it.

**5. Three readers had no row, where the body says that each mutant is caught.** `sure`, by mutants (table under C8): the foot of a ruling whose origin is the apex (`other_foot`, `pcurve_cache.rs:9469`), the envelope's reach (`reach_from_apex`, `projected.rs:392`) and the chart box of a projected image (`v_of_slant` in the window). The rows at the end catch all three.
**On main:** the two `projected` ones are gone with that code, and its rows now read the box from each hold. The `other_foot` one: code STANDS (`pcurve_cache.rs:9534`), and whether one of main's new rows reds for it was not checked.

**6. `replace_face`'s apex-window gate has no row.** `crates/topo/src/replace_face.rs:2698`. The body reports it. The gate must read the `slide` and not the `shift`; on a mirror nappe held at a circle the `shift` refuses a small move that is sound. A row for it is at the end, and it was never compiled.
**On main: STANDS**; the gate has no held-circle row by name.

### NOTE

**7. `mint_band`'s gate no longer refuses a rim at the apex.** `crates/step-import/src/normalize.rs:359`, `likely` unreachable. `nappe_at` is a `signum`, which never answers 0, so the product is never 0. Main before the unit refused `v_s·v_e <= 0` at 0. It is also a bare sign of a small difference, uncharged. **On main: STANDS.**

**8. The row's lists miss `topo::injective::implicit_of`.** `crates/topo/src/injective.rs:25688`, `sure`. It lifts the apex at `Interval` from the stored numbers, which is family B's or D's concern and only refuses or widens. **On main: STANDS** (`:29350`, still unlisted).

**9. Docs that still say the apex reading**, `sure`. The class is "a closed form re-based in code and not in the sentence above it":
- `crates/topo/src/injective.rs:14093` (`|S_u| = |v|·sin α`), `:14118` (a cell through `v = 0`) and `:3097`.
- `crates/geom-brep/src/pcurve_cache.rs:11073` and the doc of `chart_sup_arms_at` (`v_sup·sin α`).
- `crates/topo/src/pcurves/decision.rs:1670` (`v > 0`).
- `crates/topo/src/replace_face.rs:2843` ("the action's own shift", now the slide).
- The row's family F names `ProjectedChart::from_apex`, which no code has.

**On main:** `decision.rs:1680` and `replace_face.rs:3255` STAND. The sentences of `injective.rs` and `pcurve_cache.rs` no longer match a search for their text. The row's sentence is gone.

## Claims

| | Result | Ground |
|---|---|---|
| C1 no outcome changes | **falsified** at the band's edges (4) | executed: 18,000 answers, two trees |
| C2 one formula for both holds | stands for the readers moved; finding 1 was not moved | read; both nappes of the held circle by the unit's rows, executed. A wall that narrows along its axis: read only |
| C3 every reader is here | **falsified** (1, 2) | read only |
| C4 the circle build shows what it says | stands as far as run | executed in part, below |
| C5 `window_of` and its class | stands | read only. No other reader cuts cells from a window off the face |
| C6 a refusal, and no new charge | no charge, allowance or ulp count in production code: stands. "Never an answer": **falsified** by 3 | read; 3 executed |
| C7 a slender image is refused | **falsified** (3) | executed |
| C8 the rows can go red | **falsified** for 3 of 13 mutants in geom-brep and mesh (5) | executed in geom-brep, mesh and step-import. **topo's ten mutants were never built** |

## C3: the readers

Three searches: every non-test use of the slope's sine, cosine and tangent; every comparison, sign, magnitude, product or zero taken of a `v`, in `topo`, `mesh`, `geom-brep`, `step-import`, `geom` and `sweep`; every arm on a cone. The second found finding 1, and only when it was repeated on main's source for this report. My first pass had stopped at `ruled_region`'s apex accessor.

**Still wrong from a circle on main**

| Reader | Family | On main |
|---|---|---|
| `topo::ruled_region::RuledFaceRegion::aimed` | E, **missing from the row** | wrong, and silent on `Path::Aimed` |
| `topo::injective::implicit_of` | B or D, **missing from the row** | refuses or widens |
| `ssi::enclose` (three), `ssi::crossing::of`, `section_cert::Cone::new`, `cone_torus` | D, listed | as the row says |
| `implicit::conic_cone_form` | C, listed | as the row says |

I found no other reader of `v` that is wrong on main. That is a claim of a search by text, and it has now missed one reader twice.

**Moved by the unit, and right from either hold**

| Crate | Readers |
|---|---|
| geom-brep | `pcurve_cache`: ruling, rim and focal derivation, `incidence`, `rim_slant`, `focal_section_envelope`, `focal_cone_vertex_envelope`, `cone_conic_incidence`, `ruling_miss`; `chart_singularity::{Shape, step_bound}`; `row_contact::row_clear_of_singularities`; `offset::{slide, shift}`; `closed_door::DoorReach::about`; `projected` (right but for 3) |
| topo | `Chart::poles`; `chart_region::certified_arms`; `clearance::{cone_slants, singular_lines}`; `injective::{on_nappe, face_nappe, singular_ends, present_chart_in, chart_regular}`; `decision::azimuth_rate_at`; `replace_face` (window, `transport_curve`) |
| mesh | `chart_table`, `trimmed`, `sizing`, `memo` |
| step-import | `mint_band`, `seam_vertex_on_loop`, `nappe_at`, the seam's generator |

**Right already, whatever the hold**: `geom::surfaces::{cone, along}`, `cover::{readings, carrier}`, `chart_point`; geom-brep's `closed_bound`, `patch`, `azimuth_lever` and `azimuth_lever_inf` (so `chart_sup_arms_at` and `pcurves_rings::arms`), `on_surface`, `edge_wedge`; mesh's `join`, `cert::cert_cone` (handed slants), `passed_by`; topo's `injective::iso_circle`, `shell::chart_read`, `clearance::{box_of, past_line}`, `chart_region::{copies_near, declared_chart, glued_pair_overlap}`, `part_distance`; `step-import/chart.rs`, `build::generators_through`; `step-export`; `props::quad_lane`'s placing.

**Ask the accessor for the apex (A, B, C, D or F, and not E)**: `ruled_region::{of, nappe, reaches_nappe}`, `lean::of`, `link`, `solid_contain::face_geo_arms`, `readback::face_pose`, `cell_region::cuts_in_one_piece`, `cover::{cone_region_reach, cone_hull_may_miss_apex, face_ends}`, `offset_axial`, `quad_lane::rim_face`, `props::curved`, `cone_shape`, `pair_section::coaxial`, `apex_nappe`, `blend::{arms::trace, reach}`, `step-import build::{choose_by, singular_point}`, `boundary_move`, `coaxial_cones`, `contact`, `intersect`, `ssi::{jet, pose, residual}`, `curve_face::{pose, conic_quadric, line_quadric, carrier_distance}`, `section_bounds`, the composite and `end_root` readers, `patch_carrier`.

## C4: the build that holds circles

Every cone built at its apex held 0.75 m up instead (`CONE_ALL=0.75`), on the head with the never-merge branch's switches.

- **step-import**: lib 252 of 252.
- **geom-brep**: 2,148 of 4,057 lib tests finished before the run was stopped. 9 red, and 2 more killed by the stop.

| Red row | What it is |
|---|---|
| `a_cones_loops_walk_alike_wherever_it_is_held` | states a `v` |
| `the_polynomial_gradient_is_the_implicit_normal_on_every_kind`, `the_canonical_forms_spellings_read_one_number` | the test takes the frame's origin for the apex |
| `a_parallel_at_the_cones_apex_is_a_point_circle`, `a_reach_holds_the_foots_crossing_up_to_the_touch` | state a `v` |
| `a_needles_and_a_flat_cones_residual_enclose_to_their_own_rounding`, `the_running_residuals_are_the_plain_chain` | rounding, two of the body's ten |
| `an_end_at_the_gaps_edge_inside_the_zero_keeps_its_meeting` | tori only. Red on the merge base too, and filed |
| `two_arc_held_ellipses_through_one_point_meet` | no cone. Filed as main's |

Run alone, `a_cones_second_channel_is_exactly_unit_and_stays_minted` and `a_term_reads_how_far_its_carrier_stands_off_the_chart` red as the body says. I saw no reader in disguise in these. Of the body's ten rounding rows, 3 were run, 4 more were read (`every_plane_cone_pose…`, `r2_probe_cone_seam…`, `an_interval_cone_face…`, `a_frustums_zero_pad…`) and 3 were not looked at beyond the body (the three that refuse). topo's and mesh's reds under this build were not run, and neither was the revolve switch. **The build has a blind spot**: it did not show finding 1.

## C8: my mutants

| Crate | Mutant | Caught by |
|---|---|---|
| geom-brep | a ruling's nappe by the raw height | `a_ruling_and_a_rim_take_one_image_wherever_the_cone_is_held` |
| | the focal lever without the held radius | `a_focal_image_off_its_section_is_charged_alike…` |
| | `other_foot` at 0 | **none** |
| | `cone_conic_incidence` by raw heights | the two focal rows |
| | the envelope without the apex's `v` | `a_projected_image_is_charged_where_its_cone_is_held` |
| | `reach_from_apex` as `v_reach` | **none** |
| | the window without `v_of_slant` | **none** |
| | `step_bound` by `sin α·\|v\|` | `an_oblique_loops_bound_is_one…` |
| | the coaxial door's lever from the frame's origin | `a_coaxial_doors_lever_is_from_the_apex…` |
| mesh | `rho_max` by `\|v\|·sin α` | `a_cone_faces_window_reads_its_widest_edge` |
| | the memo's key without the apex's `v` | none of the `cone` and `memo` rows; the surface's own data is in the key, so `likely` the same key |
| | the development's nappe about 0 | `a_cone_is_developed_about_its_apex…` |
| | a row's end by the sign of `v` | `a_cones_rows_stand_at_one_place…` |
| step-import | the gate by `v_s·v_e`; the generator from the held point; the nappe as `v`'s sign | `a_seamless_cone_band_takes_one_seam…`, all three |
| topo | ten, `replace_face`'s window gate among them | **planted and never built** |

"None" means: none of the 210 lib rows of geom-brep in the modules that build a cone at a circle. A cone at its apex reads alike under these mutants.

## Spec deviations against family E

- `aimed` and `path_on_face` are readers of the family and were not moved: **SILENT**.
- The image is answered where the row says refused (3): **SILENT**.
- `replace_face`'s gate without a row: reported.
- The slow rows not run to the end, and runs older than the last merge: reported.

## Style

The ones that matter most are marked **[*]**.

- **[*] Q1, Q7. One cone held three ways is built anew in each test module**, with the same slopes `[0.4, 1e-3, 1.2e-7]`: `chart_singularity.rs:2363` and `:2437`, `row_contact.rs:292`, `chart.rs:292`, `chart_region.rs:7563`, `clearance.rs:17890` and `:17942`, `replace_face.rs:10550`, `normalize.rs:903`, and beside them `thrice` in `cone_at_a_circle_rows.rs`. Each also states its own slack: 4, 8 or 16 `ε/k`. The class is a fixture with no home. `sure`. On main: stands.
- **[*] Q3. The slack grows as the wall thins.** At `k = 1.2e-7` the slack `16·ε/k` is about 3e-8 m, thirty times the band's zero, and `a_ruling_and_a_rim_take_one_image…` skips a refusal without a count wherever the slack passes a tenth of the zero. So the slender rows are weakest where the readings are hardest. `cone_at_a_circle_rows.rs:52`, `:403-410`. `sure`.
- **Q3. One pose.** Every row of `cone_at_a_circle_rows.rs` stands on one tilted axis, which is what hid finding 3. `sure`. On main: stands for the projected row.
- **Q1. `Apex::{slant, at_slant}` in mesh beside `Cone::slant_from_apex`**, whose only production caller is `row_contact.rs:157`. `sure`. On main the row says that mesh keeps its copy, and why.
- **Q5. `ReplaceFaceError::ApexWindow.shift` carries the slide**, while `MovedChart.shift` beside it is the chart's shift. `replace_face.rs:451`. `sure`. Fixed on main (`slide`).
- **Q1. `ConeOffset::new(..)` is built three times for one move** in `replace_face.rs:2698`, `:2886` and `:3097`. `sure`.
- **Q7. An `eprintln!` is left in a row**, `cone_at_a_circle_rows.rs:632`. `sure`. Gone on main.
- **Q4.** The sentences under finding 9.

## Rubric

- **Idiom and structure: 4.** One accessor each for the radius, the height and the slant, and no reader matches on the hold.
- **Test quality: 3.** A row for nearly every reader and named mutants, but one pose, a slack that hides the slender end, and three readers unheld.
- **Doc and comment honesty: 3.** The costs and the missing row are reported, and "never answered", "no outcome changes" and "each is caught" are each too strong.

## Executed, and only read

**Executed**, all at the head but the base comparison: step-import lib 252 of 252; mesh lib 337 passed, 3 ignored and 1 failed (`the_class_meshes_to_one_digest_at_every_eps`, filed under `work/green/` as main's); geom-brep's held-cone rows 18 of 18; my four rows, 3 passed and 1 red by finding 3; 16 mutants in three crates; the 18,000-answer comparison; the slender-wall tallies on both trees; the `CONE_ALL` runs above.

**Only read**: everything in topo and sweep, C3, C5, C6, all of main. geom's lib run hit its time limit with no failure seen and is not counted.

## Rows worth keeping

### geom-brep, compiled and run at the head

A module of `pcurve_cache`. The last row is red there by finding 3.

```rust
//! Rows a review of the cone readers kept: three readers that no row held,
//! and the slender walls whose projected image is answered.

use geom::{Curve3, Surface};
use geom_core::{Point3, Tol, Vec3};

use super::Pcurve;
use super::spline_door_rows::band;

/// The wall of slope `k` and radius `r` at the origin, opening along `+z`,
/// held there, half a meter up it, and at its apex; and beside each, the `v`
/// its rim at the origin has.
fn held(k: f64, r: f64) -> [(geom::Cone<f64>, f64); 3] {
    let slope = geom::ConeSlope::fixture(k);
    let at = |z: f64| geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
    let circle = |z: f64| {
        let radius = geom::Radius::fixture(r + k * z, Tol::witness());
        geom::Cone::at_circle(at(z), radius, slope)
    };
    [
        (circle(0.0), 0.0),
        (circle(0.5), -0.5 / slope.cos()),
        (geom::Cone::at_apex(at(-r / k), slope), r / slope.sin()),
    ]
}

/// The rim at the origin's first quarter, moved along the generators onto a
/// plane tilted by about `rise`.
fn quarter(k: f64, r: f64, rise: f64) -> Curve3<f64> {
    let root = core::f64::consts::FRAC_1_SQRT_2;
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, root), (0.0, 1.0, 1.0)] {
        let scale = 1.0 - k / r * rise * x;
        let along = rise * x / scale;
        let rho = r + k * along;
        points.push(Point3::new(x * rho, y * rho, along));
        weights.push(w * scale);
    }
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let net = geom::NurbsCurve3::new(knots.unwrap(), points, weights).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net))
}

fn projected(net: &Curve3<f64>, on: &Surface<f64>) -> super::ProjectedImage<f64> {
    let read = super::chart_pcurve_over(net, 0.0, 1.0, on, band());
    let Ok(Pcurve::Projected(image)) = read else {
        panic!("a net images as a projected one: {read:?}")
    };
    *image
}

fn envelope(
    image: &super::ProjectedImage<f64>,
    net: &Curve3<f64>,
    on: &Surface<f64>,
) -> Result<f64, super::PcurveCertifyError> {
    let lane = Some(crate::FittedLane::<f64>::certified());
    super::PcurveCache::certify_projected(image.clone(), 0.0, 1.0, net, on, band(), lane)
        .map(|held| held.certificate().envelope)
}

/// **A projected image's chart box holds the image** from each hold.
#[test]
fn a_projected_images_box_holds_it_wherever_the_cone_is_held() {
    for k in [0.25, 1e-3] {
        let net = quarter(k, 1.0, 0.5);
        for (cone, _) in held(k, 1.0) {
            let image = Pcurve::Projected(Box::new(projected(&net, &Surface::Cone(cone))));
            let boxed = image.chart_box(0.0, 1.0);
            for i in 0..=16 {
                let p = image.eval(f64::from(i) / 16.0);
                assert!(
                    boxed.v_min - 1e-9 <= p.y && p.y <= boxed.v_max + 1e-9,
                    "k = {k}, {:?}: {} outside [{}, {}]",
                    cone.hold(),
                    p.y,
                    boxed.v_min,
                    boxed.v_max
                );
            }
        }
    }
}

/// **A carrier off a projected image is charged by the slant from the
/// apex**: moved along the axis by `2·10⁻¹⁰`, as much from a circle as from
/// the apex.
#[test]
fn a_projected_images_carrier_is_charged_alike_wherever_the_cone_is_held() {
    let k = 0.25;
    let net = quarter(k, 1.0, 0.5);
    let Curve3::Nurbs(stored) = &net else {
        unreachable!("a net")
    };
    let moved: Vec<_> = stored
        .control()
        .iter()
        .map(|p| *p + Vec3::unit_z() * 2e-10)
        .collect();
    let moved =
        geom::NurbsCurve3::new(stored.knots_f64_interim().clone(), moved, stored.weights().to_vec()).unwrap();
    let moved = Curve3::Nurbs(std::sync::Arc::new(moved));
    let [a, b, apex] = held(k, 1.0).map(|(cone, _)| {
        let on = Surface::Cone(cone);
        envelope(&projected(&net, &on), &moved, &on).unwrap()
    });
    for from in [a, b] {
        assert!(from >= apex * (1.0 - 1e-3), "{from:e} from a circle, {apex:e}");
    }
}

/// **A ruling whose origin is the apex takes one image from each hold**: its
/// nappe is its direction's, and its foot the held circle's.
#[test]
fn a_ruling_from_the_apex_takes_one_image_wherever_the_cone_is_held() {
    let k = 0.25;
    for (cone, rim) in held(k, 1.0) {
        let (sin, cos) = cone.slope().sin_cos();
        let ruling = Curve3::line(
            Point3::new(0.0, 0.0, -1.0 / k),
            geom::stated_direction(Vec3::new(sin, 0.0, cos)),
        );
        let on = Surface::Cone(cone);
        let image = super::chart_pcurve_over(&ruling, 0.5, 2.0, &on, band()).unwrap();
        assert!(matches!(image, Pcurve::Harmonic { .. }), "{image:?}");
        let off = image.eval(1.0).y - (rim + 1.0 - 1.0 / sin);
        assert!(off.abs() <= 1e-14, "{:?}: {off:e}", cone.hold());
        let read = super::PcurveCache::certify(image, 0.5, 2.0, &ruling, &on, band());
        let envelope = read.map(|c| c.certificate().envelope);
        assert!(matches!(envelope, Ok(e) if e <= 1e-13), "{envelope:?}");
    }
}

/// **A slender wall's projected image is refused, or stands within its
/// envelope and the band.** Red at `e9af05e0360`: on a wall whose axis is a
/// coordinate axis the far apex is rounded along the axis alone, which no
/// term of the envelope reads.
#[test]
fn a_slender_walls_projected_image_is_not_answered_past_the_band() {
    let mut wrong = Vec::new();
    for (k, r) in [(1.2e-7, 0.33), (1.1920928955078125e-7, 0.7), (2.3e-7, 0.7)] {
        let net = quarter(k, r, 0.5);
        let on = Surface::Cone(held(k, r)[0].0);
        let image = projected(&net, &on);
        let Ok(envelope) = envelope(&image, &net, &on) else {
            continue;
        };
        for i in 0..=40 {
            let t = f64::from(i) / 40.0;
            let uv = image.eval(t);
            let off = on.eval(uv.x, uv.y).distance(net.eval(t));
            if off > band().zero() {
                wrong.push(format!(
                    "k = {k:e}, r = {r}, t = {t}: {off:e} off, bounded at {envelope:e}"
                ));
                break;
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
```

### topo, never compiled

For `moved_radius_rows` in `replace_face.rs`, which has to import `ReplaceFaceError` and `replace_faces_offset`.

```rust
    /// **The apex window's gate reads one slide wherever the wall's cone is
    /// held**, on either nappe: a band of a 45° cone between the radii 1 and
    /// 2, moved in by 0.05, is not refused by the window, and moved in by 3
    /// it is.
    #[test]
    fn the_apex_window_reads_one_slide_wherever_the_cone_is_held() {
        let tol = geom_core::Tol::witness();
        let slope = geom::ConeSlope::fixture(1.0);
        let up = Vec3::unit_z();
        for axis in [up, -up] {
            let frame = |h: f64| geom::Frame::new(Point3::origin() + axis * h, axis, Vec3::unit_x());
            let circle = |h: f64| {
                geom::Cone::at_circle(frame(h), geom::Radius::fixture(h, tol), slope)
            };
            for cone in [
                geom::Cone::at_apex(frame(0.0), slope),
                circle(1.0),
                circle(1.5),
            ] {
                let (mut body, face) =
                    crate::test_support_fixtures::seamless_cone_band(1.0, 2.0, tol);
                let key = body.faces.get(face).unwrap().surface;
                *body.surfaces.get_mut(key).unwrap() =
                    crate::SurfaceSlot::plain(Surface::Cone(cone));
                // The door's distance is along the face's own normal, which is
                // out from the axis on either nappe.
                let refused = |d: f64| {
                    let mut moved = body.clone();
                    let one = geom_core::WorkAllowance::ONE;
                    let got = replace_faces_offset(&mut moved, &[face], d, tol, one);
                    (
                        matches!(got, Err(ReplaceFaceError::ApexWindow { .. })),
                        format!("axis {axis:?}, {:?}, d = {d}: {got:?}", cone.hold()),
                    )
                };
                for d in [-0.05, 0.05] {
                    let (window, what) = refused(d);
                    assert!(!window, "{what}");
                }
                let window = [-3.0, 3.0].map(refused);
                assert_eq!(
                    window.iter().filter(|(w, _)| *w).count(),
                    1,
                    "one way in: {window:?}"
                );
            }
        }
    }
```
