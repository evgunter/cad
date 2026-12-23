//! **What a part beside a spline face reads, hull against hull**
//! ([`super::super::piece_off_cell`], through the whole reading
//! [`read_to_face`]): patches that are a plane or a cylinder exactly, or two
//! sheets of one net, so that each part's distance to the face is known in
//! closed form.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, RigidMotion, Tol, Vec3};

use super::rows::on_body;
use super::{PartAt, Read, STALL_CUTS, read_to_face};
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A clamped knot vector of `degree` over `[0, 1]` with `inner` knots.
fn knots(degree: usize, inner: &[f64]) -> KnotVector {
    let mut all = vec![0.0; degree + 1];
    all.extend(inner);
    all.extend(vec![1.0; degree + 1]);
    KnotVector::clamped(all, degree).unwrap()
}

/// **A spline patch ruled between two rows of one net**, `(points,
/// weights)` each over the knots `ku`, linear across: a sheet of one face
/// bounded by the two rows and the two rulings at their ends.
struct Ruled {
    ku: KnotVector,
    rows: [Vec<Point3<f64>>; 2],
    weights: Vec<f64>,
}

impl Ruled {
    fn sheet(&self, pose: &RigidMotion<f64>) -> (Body<f64>, FaceKey) {
        let rows = self
            .rows
            .clone()
            .map(|row| row.iter().map(|p| pose.transform_point(*p)).collect::<Vec<_>>());
        let n = rows[0].len();
        let control = (0..n).flat_map(|i| [rows[0][i], rows[1][i]]).collect();
        let weights = self.weights.iter().flat_map(|w| [*w, *w]).collect();
        let net = NurbsSurface::new(self.ku.clone(), knots(1, &[]), control, weights).unwrap();
        let row = |k: usize| {
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(self.ku.clone(), rows[k].clone(), self.weights.clone()).unwrap(),
            ))
        };
        let ruling = |i: usize| {
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(knots(1, &[]), vec![rows[0][i], rows[1][i]], vec![1.0; 2])
                    .unwrap(),
            ))
        };
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(rows[0][0], FaceSense::ALONG).unwrap();
        let surface = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Nurbs(Arc::new(net)),
                    sense: FaceSense::ALONG,
                },
            )
            .unwrap();
        let edge = |carrier, at: [f64; 2], along: [f64; 2]| EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(
                surface,
                Pcurve::iso_line_for_tests(at, along).unwrap(),
            ),
            carrier,
            param_start: 0.0,
            param_end: 1.0,
        };
        // From the corner (0, 0): along the first row, and up the first
        // ruling; then the second row, and the last ruling closes it.
        let first = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                rows[0][n - 1],
                edge(row(0), [0.0, 0.0], [1.0, 0.0]),
                tol(),
            )
            .unwrap();
        let up = body
            .mev(
                MevSite::Fan {
                    he1: first.he_plus,
                    he2: first.he_plus,
                },
                rows[1][0],
                edge(ruling(0), [0.0, 0.0], [0.0, 1.0]),
                tol(),
            )
            .unwrap();
        let top = body
            .mev(
                MevSite::Fan {
                    he1: up.he_minus,
                    he2: up.he_minus,
                },
                rows[1][n - 1],
                edge(row(1), [0.0, 1.0], [1.0, 0.0]),
                tol(),
            )
            .unwrap();
        body.mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: top.he_minus,
            },
            edge(ruling(n - 1), [1.0, 0.0], [0.0, 1.0]),
            FaceSurface::Shared {
                key: surface,
                sense: FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
        (body, seed.face)
    }
}

/// The unit square of `z = 0` on a cubic net that runs unevenly along `x`.
fn square() -> Ruled {
    let x = [0.0, 0.1, 0.7, 1.0];
    Ruled {
        ku: knots(3, &[]),
        rows: [0.0, 1.0].map(|y| x.map(|x| Point3::new(x, y, 0.0)).to_vec()),
        weights: vec![1.0; 4],
    }
}

/// The quarter of the unit cylinder about `z`, from `x` to `y`, one high.
fn quarter() -> Ruled {
    Ruled {
        ku: knots(2, &[]),
        rows: [0.0, 1.0].map(|z| {
            vec![
                Point3::new(1.0, 0.0, z),
                Point3::new(1.0, 1.0, z),
                Point3::new(0.0, 1.0, z),
            ]
        }),
        weights: vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
    }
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

fn read(ruled: &Ruled, part: &Part, pose: &RigidMotion<f64>) -> Read {
    let (body, face) = ruled.sheet(pose);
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
            let net = NurbsCurve3::new(
                knots(2, &[]),
                control.iter().map(p).collect(),
                vec![1.0; 3],
            )
            .unwrap();
            (Curve3::Nurbs(Arc::new(net)), (0.0, 1.0))
        }
    };
    let carrier: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&carrier);
    let iv = |x: f64| Interval::from_bounds(x, x);
    on_body(&body, face, None, band(), |w, keyed, regions| {
        let at = PartAt::Edge(&carrier, (iv(a), iv(b)));
        read_to_face(&at, w, keyed, regions, band(), STALL_CUTS)
    })
}

/// Each part against `ruled`, in each pose: its distance to the face in
/// closed form, in bands. Past one it clears, and within one it refuses
/// inside the band.
fn every_row(ruled: &Ruled, rows: &[(&str, Part, f64)]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (pose, motion) in &poses() {
        for (what, part, bands) in rows {
            let start = std::time::Instant::now();
            let got = read(ruled, part, motion);
            println!("{what}, {pose}: {got:?} {:?}", start.elapsed());
            let right = match got {
                Read::Clear => *bands > 1.0,
                Read::InBand(_) => *bands <= 1.0,
                Read::Undecided(_) | Read::AtBand(_) => false,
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
    let wrong = every_row(
        &square(),
        &[
            ("up from the corner, steep", up(1.0), 1.1),
            ("up from the corner, by a tenth", up(0.1), 1.1),
            ("up from the corner, by a thousandth", up(1e-3), 1.1),
            ("in the plane, steep", flat(1.0), 1.1),
            ("in the plane, by a tenth", flat(0.1), 1.1),
            ("in the plane, by a thousandth", flat(1e-3), 1.1),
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
        &quarter(),
        &[
            ("the tangent at the corner", Part::Line(p(1.0, t, 0.0), p(1.0, 1.0, 0.0)), 1.1),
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
                2.0,
            ),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}
