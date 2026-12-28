//! **What a part beside a spline face reads, hull against hull**
//! ([`super::super::piece_off_cell`], through the whole reading
//! [`read_to_face`]): patches that are a plane or a cylinder exactly, or two
//! sheets of one net, so that each part's distance to the face is known in
//! closed form.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, RunEdge};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, RigidMotion, Tol, Vec3};
use test_utils::fuzz::Rng;

use super::rows::on_body;
use super::{PartAt, Read, STALL_CUTS, read_to_face};
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::spline_region::rows::{rect, ruled, sheet, square_tube, twisted};
use crate::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A clamped knot vector of `degree` over `[0, 1]`.
fn knots(degree: usize) -> KnotVector {
    let ends = [0.0, 1.0].map(|x| vec![x; degree + 1]);
    KnotVector::clamped(ends.concat(), degree).unwrap()
}

/// The chart ruled along `v` between two rows of points and weights.
fn between(rows: [Vec<Point3<f64>>; 2], weights: &[f64]) -> NurbsSurface<f64> {
    let [low, high] = rows;
    let n = low.len();
    let control = low
        .into_iter()
        .zip(high)
        .flat_map(|(a, b)| [a, b])
        .collect();
    let weights = weights.iter().flat_map(|w| [*w, *w]).collect();
    NurbsSurface::new(knots(n - 1), knots(1), control, weights).unwrap()
}

/// The face of `chart`, one [`between`] made, inside `poly`, a polygon of
/// the chart whose sides run along its axes: each edge the chart's own
/// curve.
fn inside(chart: &NurbsSurface<f64>, poly: &[(f64, f64)]) -> (Body<f64>, FaceKey) {
    let n = chart.control().len() / 2;
    let at = |(u, v): (f64, f64)| chart.eval(u, v);
    let curve = |points: Vec<Point3<f64>>, weights: Vec<f64>| {
        let knots = knots(points.len() - 1);
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, points, weights).unwrap()))
    };
    // The row at `v`, run back where `back`.
    let row = |v: f64, back: bool| {
        let (mut points, mut weights): (Vec<_>, Vec<_>) = (0..n)
            .map(|i| {
                let [a, b] = [0, 1].map(|k| chart.control()[2 * i + k]);
                (a + (b - a) * v, chart.weights()[2 * i])
            })
            .unzip();
        if back {
            points.reverse();
            weights.reverse();
        }
        curve(points, weights)
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(poly[0]), FaceSense::ALONG).unwrap();
    let surface = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(chart.clone())),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    #[allow(clippy::float_cmp)]
    let side = |a: (f64, f64), b: (f64, f64)| {
        let along_u = a.1 == b.1;
        let (from, to) = if along_u { (a.0, b.0) } else { (a.1, b.1) };
        let back = to < from;
        // The side's curve runs over the whole of its axis, from its far
        // end where the side runs back.
        let (start, rate) = if back { (1.0, -1.0) } else { (0.0, 1.0) };
        let (carrier, image) = if along_u {
            (row(a.1, back), ([start, a.1], [rate, 0.0]))
        } else {
            let ends = [start, 1.0 - start].map(|v| at((a.0, v)));
            (
                curve(ends.to_vec(), vec![1.0; 2]),
                ([a.0, start], [0.0, rate]),
            )
        };
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(
                surface,
                Pcurve::iso_line_for_tests(image.0, image.1).unwrap(),
            ),
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: (from - start).abs(),
            param_end: (to - start).abs(),
        }
    };
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(poly[1]),
            side(poly[0], poly[1]),
            tol(),
        )
        .unwrap();
    let mut last = first;
    for to in poly.windows(2).skip(1) {
        last = body
            .mev(
                MevSite::Fan {
                    he1: last.he_minus,
                    he2: last.he_minus,
                },
                at(to[1]),
                side(to[0], to[1]),
                tol(),
            )
            .unwrap();
    }
    let closed = body
        .mef(
            MefSite::Chords {
                he1: last.he_minus,
                he2: first.he_plus,
            },
            side(poly[poly.len() - 1], poly[0]),
            FaceSurface::Shared {
                key: surface,
                sense: FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    (body, closed.face)
}

/// The whole of a chart [`between`] made.
fn whole(chart: &NurbsSurface<f64>) -> (Body<f64>, FaceKey) {
    inside(chart, &rect((0.0, 1.0), (0.0, 1.0)))
}

/// The unit square of `z = 0` on a cubic net that runs unevenly along `x`.
fn square() -> NurbsSurface<f64> {
    let x = [0.0, 0.1, 0.7, 1.0];
    between(
        [0.0, 1.0].map(|y| x.map(|x| p(x, y, 0.0)).to_vec()),
        &[1.0; 4],
    )
}

/// The quarter of the unit cylinder about `z`, from `x` to `y`, one high.
fn quarter() -> NurbsSurface<f64> {
    let arc = |z: f64| vec![p(1.0, 0.0, z), p(1.0, 1.0, z), p(0.0, 1.0, z)];
    between(
        [arc(0.0), arc(1.0)],
        &[1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
    )
}

fn poses() -> [(&'static str, RigidMotion<f64>); 2] {
    let turned = RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .unwrap();
    [("at rest", RigidMotion::identity()), ("turned", turned)]
}

/// A part's points, moved by a pose.
enum Part {
    Line(Point3<f64>, Point3<f64>),
    /// A circle of this centre, axis, start direction and radius, over a
    /// span.
    Arc(Point3<f64>, Vec3<f64>, Vec3<f64>, f64, (f64, f64)),
    /// A clamped quadratic by its control points.
    Curve([Point3<f64>; 3]),
}

/// A chart, and the face a row makes of it.
type Face<'a> = (
    &'a NurbsSurface<f64>,
    &'a dyn Fn(&NurbsSurface<f64>) -> (Body<f64>, FaceKey),
);

/// `part` read against the face made of `chart`, both moved by
/// `pose`.
fn read((chart, face_of): Face<'_>, part: &Part, pose: &RigidMotion<f64>) -> Read {
    let (body, face) = face_of(&chart.map_points(|q| pose.transform_point(q)));
    let p = |q: &Point3<f64>| pose.transform_point(*q);
    let (carrier, (a, b)) = match part {
        Part::Line(a, b) => {
            let (dir, length) = geom_core::UnitVec3::chord(p(b) - p(a));
            (Curve3::line(p(a), dir), (0.0, length))
        }
        Part::Arc(centre, axis, start, r, span) => (
            Curve3::circle(
                p(centre),
                pose.transform_vec(*axis),
                geom_core::Size::fixture(*r),
                pose.transform_vec(*start),
            ),
            *span,
        ),
        Part::Curve(control) => {
            let net =
                NurbsCurve3::new(knots(2), control.iter().map(p).collect(), vec![1.0; 3]).unwrap();
            (Curve3::Nurbs(Arc::new(net)), (0.0, 1.0))
        }
    };
    let carrier: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&carrier);
    let iv = |x: f64| Interval::from_bounds(x, x);
    on_body(&body, face, None, band(), |w, keyed, regions| {
        let edge = RunEdge::new(carrier, (iv(a), iv(b)));
        let at = PartAt::Edge(&edge);
        read_to_face(&at, w, keyed, regions, band(), STALL_CUTS)
    })
}

/// Each part against `face`, in each pose: its distance to the face in
/// closed form, in bands. Past one it clears, and within one it refuses
/// inside the band.
fn every_row(face: Face<'_>, rows: &[(&str, Part, f64)]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (pose, motion) in &poses() {
        for (what, part, bands) in rows {
            let start = std::time::Instant::now();
            let got = read(face, part, motion);
            println!("{what}, {pose}: {got:?} {:?}", start.elapsed());
            let right = match got {
                Read::Clear => *bands > 1.0,
                Read::InBand(_) => *bands <= 1.0,
                Read::Undecided(..) | Read::AtBand(_) => false,
            };
            if !right {
                wrong.push(format!("{what}, {pose}: {got:?} at {bands} bands"));
            }
        }
    }
    wrong
}

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

/// **Beside a plane that is a spline**: a line that leaves a corner by a
/// slope, in the face's plane or up from it, begun just past the band; and
/// one that runs over the face at nine and at eleven tenths of the band.
///
/// The start of each that leaves stands `1.1` bands off the face, as a rest
/// does where its head ends.
#[test]
fn a_line_beside_a_plane_spline_is_read_to_its_distance() {
    let b = 1.1 * band().escalate();
    // From the corner (0, 0), leaving at slope `s` over a unit.
    let up = |s: f64| Part::Line(p(b / s, b / s, b), p(1.0, 1.0, s));
    let flat = |s: f64| Part::Line(p(b / s, -b, 0.0), p(1.0, -s, 0.0));
    let over = |h: f64| {
        let h = h * band().escalate();
        Part::Line(p(0.2, 0.3, h), p(0.8, 0.6, h))
    };
    // Nine tenths of the band over the face at one end, a tenth up at the
    // other: every cut but one side of each leads away from it.
    let one_end = |last: bool| {
        let low = p(0.7, 0.6, 0.9 * band().escalate());
        let high = p(0.2, 0.3, 0.1);
        if last {
            Part::Line(high, low)
        } else {
            Part::Line(low, high)
        }
    };
    // Lowest at its middle, a tenth up at its ends.
    let dip = |h: f64| {
        let h = h * band().escalate();
        Part::Curve([
            p(0.2, 0.3, 0.1),
            p(0.5, 0.4, 2.0 * h - 0.1),
            p(0.8, 0.6, 0.1),
        ])
    };
    let wrong = every_row(
        (&square(), &whole),
        &[
            ("up from the corner, steep", up(1.0), 1.1),
            ("up from the corner, by a tenth", up(0.1), 1.1),
            ("up from the corner, by a thousandth", up(1e-3), 1.1),
            ("in the plane, steep", flat(1.0), 1.1),
            ("in the plane, by a tenth", flat(0.1), 1.1),
            ("in the plane, by a thousandth", flat(1e-3), 1.1),
            ("a spline that dips to nine eps", dip(0.9), 0.9),
            ("a spline that dips to eleven eps", dip(1.1), 1.1),
            ("a line in the band at its start alone", one_end(false), 0.9),
            ("a line in the band at its end alone", one_end(true), 0.9),
            ("over the face at nine eps", over(0.9), 0.9),
            ("over the face at eleven eps", over(1.1), 1.1),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Beside a cylinder that is a spline**: the tangent plane's own lines
/// and arcs at a corner, a ruling at nine and at eleven tenths of the band
/// outside it and inside it, and the rim's circle run on past the corner.
#[test]
fn a_part_beside_a_cylinder_spline_is_read_to_its_distance() {
    let k = band().escalate();
    let b = 1.1 * k;
    let ruling = |r: f64| {
        let (s, c) = (0.5_f64).sin_cos();
        Part::Line(p(r * c, r * s, 0.1), p(r * c, r * s, 0.9))
    };
    let z = Vec3::unit_z();
    let x = Vec3::unit_x();
    // The tangent at the corner (1, 0, 0) stands `sqrt(1 + t²) − 1` out at
    // `t`, so it is past the band from `t = sqrt(2b)`.
    let t = (2.0 * b).sqrt();
    let wrong = every_row(
        (&quarter(), &whole),
        &[
            (
                "the tangent at the corner",
                Part::Line(p(1.0, t, 0.0), p(1.0, 1.0, 0.0)),
                1.1,
            ),
            ("a ruling at eleven eps outside", ruling(1.0 + b), 1.1),
            ("a ruling at eleven eps inside", ruling(1.0 - b), 1.1),
            ("a ruling at nine eps outside", ruling(1.0 + 0.9 * k), 0.9),
            ("a ruling at nine eps inside", ruling(1.0 - 0.9 * k), 0.9),
            (
                "the rim's circle past the corner",
                Part::Arc(Point3::origin(), z, x, 1.0, (-2.0, -b)),
                1.1,
            ),
            (
                "a circle in the cap's plane, tangent to the rim's inside",
                Part::Arc(p(0.5, 0.0, 0.0), z, x, 0.5, (2.0 * t, 3.0)),
                1.1,
            ),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **On the carrier, and off the face by its trim alone**: the quarter
/// cylinder less its upper corner past half its turn, and an arc of the
/// cylinder itself in the part cut away, a tenth from either side of the
/// cut.
///
/// Red where the cells there are cut by how they bend, which parts nothing
/// that lies on the carrier.
#[test]
fn a_part_on_the_carrier_past_an_inner_trim_clears() {
    let cut = |c: &NurbsSurface<f64>| {
        let round = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 0.5),
            (0.5, 0.5),
            (0.5, 1.0),
            (0.0, 1.0),
        ];
        inside(c, &round)
    };
    // The chart's middle is an eighth of a turn round.
    let from = core::f64::consts::FRAC_PI_4 + 0.1;
    let arc = |r: f64| {
        Part::Arc(
            p(0.0, 0.0, 0.6),
            Vec3::unit_z(),
            Vec3::unit_x(),
            r,
            (from, 1.5),
        )
    };
    let bands = 2.0 * 0.05_f64.sin() / band().escalate();
    let wrong = every_row(
        (&quarter(), &cut),
        &[
            ("on the carrier", arc(1.0), bands),
            (
                "half a band over it",
                arc(1.0 + 0.5 * band().escalate()),
                bands,
            ),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Beside a crease, a trim that parts, and a second sheet.** The chart
/// folded at its middle: two unit runs of `y`, the second `1/2` over the
/// first at its end, and the face on the first or on both.
///
/// Red where a crease's two sides are read as one, where a cell off the
/// face is kept, and where the sheet nearest the part is taken for the
/// only one.
#[test]
fn a_part_beside_a_folded_spline_is_read_against_every_sheet() {
    let k = band().escalate();
    let b = 1.1 * k;
    // `(y, z)` rows, ruled along `x`.
    let ridge = ruled(&[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0)]);
    let fold = ruled(&[(1.0, 0.0), (0.0, 0.0), (1.0, 0.5)]);
    // The crease parts each side across it into two straight edges.
    let round = [
        (0.0, 0.0),
        (0.95, 0.0),
        (0.95, 0.5),
        (0.95, 1.0),
        (0.0, 1.0),
        (0.0, 0.5),
    ];
    let both = |c: &NurbsSurface<f64>| sheet(c, &round);
    let first = |c: &NurbsSurface<f64>| sheet(c, &rect((0.0, 0.95), (0.0, 0.4)));
    let along = |y: f64, z: f64| Part::Line(p(-0.5, y, z), p(0.5, y, z));
    let mut wrong = every_row(
        (&ridge, &both),
        &[
            ("over the crease at eleven eps", along(1.0, 1.0 + b), 1.1),
            (
                "over the crease at nine eps",
                along(1.0, 1.0 + 0.9 * k),
                0.9,
            ),
            // Under a right-angled ridge the two sides are nearest alike.
            (
                "under the crease at eleven eps",
                along(1.0, 1.0 - b * 2.0_f64.sqrt()),
                1.1,
            ),
            (
                "under the crease at nine eps",
                along(1.0, 1.0 - 0.9 * k * 2.0_f64.sqrt()),
                0.9,
            ),
            (
                "over the crease, across it",
                Part::Line(p(0.0, 0.2, 1.0 + b), p(0.0, 1.8, 1.0 + b)),
                1.1,
            ),
        ],
    );
    // Beside the upper sheet at its middle, `y = 1/2`, `z = 1/4`.
    let normal = 1.0 / 1.25_f64.sqrt();
    let under = |h: f64| along(0.5 + 0.5 * h * normal, 0.25 - h * normal);
    wrong.extend(every_row(
        (&fold, &both),
        &[
            (
                "between the sheets, at eleven eps of the upper",
                under(b),
                1.1,
            ),
            (
                "between the sheets, at nine eps of the upper",
                under(0.9 * k),
                0.9,
            ),
        ],
    ));
    // The same parts, and one on the upper sheet, beside the lower alone.
    wrong.extend(every_row(
        (&fold, &first),
        &[
            ("the face the lower sheet", under(0.9 * k), 0.25 / k),
            ("on the sheet the face is not", under(0.0), 0.25 / k),
        ],
    ));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Beside a closed chart's seam**: the face of a square tube across the
/// seam on its side `x = 1`, and parts that run across the seam, in the
/// band and past it, and one past the face's far side.
///
/// Red where the cells on the seam's two sides are not both kept.
#[test]
fn a_part_across_a_closed_splines_seam_is_read_on_both_its_sides() {
    let k = band().escalate();
    let tube = square_tube();
    let across = |c: &NurbsSurface<f64>| {
        let side = [
            (0.9, 0.2),
            (1.0, 0.2),
            (1.1, 0.2),
            (1.1, 0.8),
            (1.0, 0.8),
            (0.9, 0.8),
        ];
        sheet(c, &side)
    };
    // From `y = −1/2` to `1/2`, the seam at `0`, off the side by `a` bands
    // at its start and `b` at its end.
    let over = |a: f64, b: f64| Part::Line(p(1.0 + a * k, -0.5, 0.4), p(1.0 + b * k, 0.5, 0.6));
    let wrong = every_row(
        (&tube, &across),
        &[
            ("across the seam at eleven eps", over(1.1, 1.1), 1.1),
            ("across the seam at nine eps", over(0.9, 0.9), 0.9),
            ("in the band before the seam alone", over(0.9, 1e6), 0.9),
            ("in the band after the seam alone", over(1e6, 0.9), 0.9),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Beside a saddle**, `z = c·x·y`: lines lifted off its tangent plane at
/// its middle. Along the diagonal it falls away on, a line's distance is its
/// lift. Along the one it rises on, it comes up through the line `√(lift/c)`
/// from the middle. Along a line of the saddle itself, that line's lift less
/// what the normal turns off it, under a hundredth here.
#[test]
fn a_line_over_a_saddles_middle_is_read_to_its_distance() {
    let c = 0.6;
    let chart = twisted(c);
    let face = |s: &NurbsSurface<f64>| sheet(s, &rect((0.1, 0.9), (0.1, 0.9)));
    let k = band().escalate();
    let n = Vec3::new(-c * 0.5, -c * 0.5, 1.0).normalize();
    let mid = chart.eval(0.5, 0.5);
    let line = |bands: f64, d: Vec3<f64>, half: f64| {
        let (at, d) = (mid + n * (bands * k), d.normalize() * half);
        Part::Line(at - d, at + d)
    };
    let falls = Vec3::new(1.0, -1.0, 0.0);
    let rises = Vec3::new(1.0, 1.0, c);
    let iso = Vec3::new(0.0, 1.0, c * 0.5);
    let wrong = every_row(
        (&chart, &face),
        &[
            ("falling away, eleven eps", line(1.1, falls, 0.25), 1.1),
            ("falling away, nine eps", line(0.9, falls, 0.25), 0.9),
            (
                "falling away under it, eleven eps",
                line(-1.1, rises, 0.25),
                1.1,
            ),
            ("rising through it, eleven eps", line(1.1, rises, 0.25), 0.0),
            (
                "rising through it, a hundred bands",
                line(100.0, rises, 0.25),
                0.0,
            ),
            ("along the saddle, twelve eps", line(1.2, iso, 0.05), 1.19),
            ("along the saddle, nine eps", line(0.9, iso, 0.05), 0.9),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **An arc in the tangent plane of a gently twisted patch**, near and far:
/// a quarter turn that leaves the patch's middle over the side it falls away
/// on, so its distance is its lift. The arc bends across the direction it
/// stands off in, which takes nothing from the gap.
///
/// Red where the arc is cut for that bend: the patch, which is what blocks,
/// is then never cut.
#[test]
fn an_arc_in_a_twisted_patchs_tangent_plane_clears() {
    let k = band().escalate();
    // Twisted by a hundred bands from corner to corner.
    let twist = |x: f64, y: f64| p(x, y, 100.0 * k * (x - 0.5) * (y - 0.5));
    let chart = between(
        [0.0, 1.0].map(|y| [0.0, 1.0].map(|x| twist(x, y)).to_vec()),
        &[1.0; 2],
    );
    let arc = |bands: f64| {
        let r = 0.4;
        Part::Arc(
            p(0.5, 0.5 - r, bands * k),
            -Vec3::unit_z(),
            Vec3::unit_y(),
            r,
            (0.0, 1.5),
        )
    };
    let wrong = every_row(
        (&chart, &whole),
        &[("near", arc(1.1), 1.1), ("far", arc(10.0), 10.0)],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The gap of a curve's piece over `t` and a chart's cell, hull against
/// hull.
fn gap_of(
    curve: &Curve3<f64>,
    t: (f64, f64),
    chart: &NurbsSurface<f64>,
    (u, v): ((f64, f64), (f64, f64)),
) -> f64 {
    let lifted = Surface::Nurbs(Arc::new(chart.clone())).fixture_at(geom_core::lift::Certified);
    let carrier: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(curve);
    let piece = super::piece_of(&carrier, t, &lifted);
    let cell = super::Cell {
        cuts: 0,
        u,
        v,
        enc: lifted.point_eval(u.0, v.0),
        capped: false,
    };
    super::super::piece_off_cell(&lifted, cell, piece.hull.as_ref().unwrap())
        .expect("a cell with a normal reads a gap")
        .gap
}

/// **The hulls' gap is no more than their distance to the last bit**: a
/// segment over a square of a plane, `lift` over it in exact `f64`, far
/// enough from the origin that a support's rounding is more than the last
/// bit of the gap.
///
/// Red where a support's rounding is taken back, and where the direction's
/// length is not divided out.
#[test]
fn the_gap_over_a_plane_is_its_height_from_below() {
    for at in [2.0, 3.7, 1.0e3] {
        for lift in [0.25, 1e-3, 1e-6] {
            let over = at + lift;
            let height = over - at;
            let chart = between(
                [0.0, 1.0].map(|y| [0.0, 1.0].map(|x| p(x, y, at)).to_vec()),
                &[1.0; 2],
            );
            let line = Curve3::line(
                p(0.25, 0.5, over),
                geom_core::UnitVec3::chord(Vec3::unit_x()).0,
            );
            let gap = gap_of(&line, (0.0, 0.5), &chart, ((0.0, 1.0), (0.0, 1.0)));
            assert!(
                0.999 * height < gap && gap <= height,
                "{gap:e} of {height:e} over a plane at {at}"
            );
        }
    }
}

/// A clamped knot vector over `[0, 1]` with up to two interior knots, each
/// of any multiplicity up to a crease's.
fn any_knots(rng: &mut Rng) -> KnotVector {
    let degree = 1 + rng.below(3);
    let mut inner: Vec<f64> = (0..rng.below(3))
        .map(|_| (rng.range(0.1, 0.9), 1 + rng.below(degree)))
        .flat_map(|(knot, times)| vec![knot; times])
        .collect();
    inner.sort_by(f64::total_cmp);
    let [start, end] = [0.0, 1.0].map(|x| vec![x; degree + 1]);
    KnotVector::clamped([start, inner, end].concat(), degree).unwrap()
}

/// `n` weights, alike or as far apart as a million million.
fn any_weights(rng: &mut Rng, n: usize) -> Vec<f64> {
    let least = [1.0, 0.25, 1e-6, 1e-12][rng.below(4)];
    (0..n).map(|_| rng.log_uniform(least, 1.0)).collect()
}

fn any_step(rng: &mut Rng, r: f64) -> Vec3<f64> {
    Vec3::new(rng.range(-r, r), rng.range(-r, r), rng.range(-r, r))
}

/// A patch of any degrees, knots and weights: near a flat grid of points, or
/// a third of the time so far off it that it folds, and a quarter of the
/// time with a side drawn into one point.
fn any_chart(rng: &mut Rng) -> NurbsSurface<f64> {
    let (ku, kv) = (any_knots(rng), any_knots(rng));
    let (nu, nv) = (ku.control_count(), kv.control_count());
    let off = if rng.below(3) == 0 { 2.5 } else { 0.4 };
    let drawn = rng.below(4) == 0;
    let mut net = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            #[allow(clippy::cast_precision_loss)]
            let at = p(i as f64, j as f64, 0.0);
            net.push(if drawn && i == 0 {
                Point3::origin()
            } else {
                at + any_step(rng, off)
            });
        }
    }
    let weights = any_weights(rng, nu * nv);
    NurbsSurface::new(ku, kv, net, weights).unwrap()
}

/// A line, a circle or a spline, and a span of it: a line's up to tens of
/// metres long, a circle's up to two turns.
fn any_piece(rng: &mut Rng) -> (Curve3<f64>, (f64, f64)) {
    let (d, e) = (any_step(rng, 1.0), any_step(rng, 1.0));
    let kind = rng.below(3);
    let mut span = |reach: f64| {
        let from = rng.range(-reach, reach);
        (from, from + rng.log_uniform(1e-4, reach))
    };
    match kind {
        0 => (
            Curve3::line(Point3::origin(), geom_core::UnitVec3::chord(d).0),
            span(50.0),
        ),
        1 => {
            let t = span(12.0);
            let r = geom_core::Size::fixture(rng.log_uniform(1e-3, 30.0));
            (Curve3::circle(Point3::origin(), d.cross(e), r, d), t)
        }
        _ => {
            let knots = any_knots(rng);
            let n = knots.control_count();
            let points = (0..n)
                .map(|_| Point3::origin() + any_step(rng, 1.0))
                .collect();
            let weights = any_weights(rng, n);
            let net = NurbsCurve3::new(knots, points, weights).unwrap();
            (Curve3::Nurbs(Arc::new(net)), any_window(rng))
        }
    }
}

/// A stretch of `[0, 1]`, of any length down to a thousandth.
fn any_window(rng: &mut Rng) -> (f64, f64) {
    let long = rng.log_uniform(1e-3, 1.0);
    let from = rng.range(0.0, 1.0 - long);
    (from, (from + long).min(1.0))
}

/// **The hulls' gap is a distance from below**: a random patch
/// ([`any_chart`]), a cell of it and a random piece ([`any_piece`]), placed
/// so that one of its points stands a known way off a point of the cell,
/// half the time a corner of it. The gap is never more than that distance,
/// nor than any sampled one.
///
/// Red where either hull is short of a point of its own, and where the gap
/// is read between the hulls' far sides.
#[test]
fn the_gap_of_a_piece_and_a_cell_is_never_more_than_their_distance() {
    let mut rng = test_utils::fuzz::start("the_gap_of_a_piece_and_a_cell");
    let replay = test_utils::fuzz::replay();
    for _ in 0..test_utils::fuzz::scaled(400) {
        let chart = any_chart(&mut rng);
        let (curve, t) = any_piece(&mut rng);
        let (u, v) = (any_window(&mut rng), any_window(&mut rng));
        let mut within = |(lo, hi): (f64, f64)| match rng.below(4) {
            0 => lo,
            1 => hi,
            _ => rng.range(lo, hi),
        };
        let (us, vs, ts) = (within(u), within(v), within(t));
        // The curve's point at `ts` stands `apart` from the cell's at
        // `(us, vs)`, by a straight move of the chart.
        let off = any_step(&mut rng, 1.0);
        let apart = off * (rng.log_uniform(1e-9, 0.3) / off.norm());
        let shift = (curve.eval(ts) + apart) - chart.eval(us, vs);
        let chart = chart.map_points(|q| q + shift);
        let gap = gap_of(&curve, t, &chart, (u, v));
        let mut least = apart.norm();
        let at = |(lo, hi): (f64, f64), k: u32| lo + (hi - lo) * f64::from(k) / 8.0;
        for i in 0..=8 {
            let c = curve.eval(at(t, i));
            for j in 0..=8 {
                for k in 0..=8 {
                    least = least.min((c - chart.eval(at(u, j), at(v, k))).norm());
                }
            }
        }
        // The samples' own rounding, at a size of tens of metres.
        assert!(
            gap <= least + 1e-12,
            "a gap of {gap:e} where they stand {least:e} apart: cell {u:?} × {v:?} of {chart:?}, \
             piece {t:?} of {curve:?}; {replay}"
        );
    }
}
