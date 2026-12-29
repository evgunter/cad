//! **A spline on an elliptic wall is an edge like any other**: drawn from one
//! corner of a leaned pin's wall to the opposite one, it splits the wall into
//! two faces on one carrier, whose images, areas, and sides are read on the
//! round wall that the section stretches to.
//!
//! The curve lies on the wall exactly, being the base's arc carried along the
//! lean by a share that climbs along it, and in no plane. The oracle is the
//! arc itself: what it sweeps to a height, integrated point by point.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::spline::KnotVector;
use geom_core::{Arc2, Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::finished;
use sweep::{Extrusion, extrude};
use topo::construction::{Construct, FaceSurface, MefSite};
use topo::test_support::{mass_properties_with_face_areas, resolution, volume_at};
use topo::{AtRestBody, Body, ContactRecords, FaceKey, SolidContainment};

use crate::an_arc_extrudes_along_any_lean::{Bulges, OBROUND, profile};

fn tol() -> Tol {
    Tol::witness()
}

/// The unit half turn of the obround's right end, about `(1, 0)`, scaled to
/// its radius: `(1 + ½cos t, ½ sin t)` for `t` from `−π/2` to `π/2`.
fn base(t: f64) -> Point3<f64> {
    Point3::new(1.0 + 0.5 * t.cos(), 0.5 * t.sin(), 0.0)
}

/// **The curve on the wall**: the half turn as the one rational cubic it is,
/// each point carried by the share of `v` that its parameter is. The cubic's
/// homogeneous controls times the share's two are the quartic's five.
fn climbing(v: Vec3<f64>) -> NurbsCurve3<f64> {
    let (from, to) = (base(-PI / 2.0), base(PI / 2.0));
    let out = Vec3::new(1.0, 0.0, 0.0);
    let third = 1.0 / 3.0;
    let cubic = [
        (from, 1.0),
        (from + out, third),
        (to + out, third),
        (to, 1.0),
    ];
    // The Bernstein controls of `(1 − s)·a + s·b` times a cubic.
    let times = |[a, b]: [f64; 2], c: [f64; 4]| {
        [0, 1, 2, 3, 4].map(|k: u8| {
            let i = usize::from(k);
            let kept = if i < 4 {
                f64::from(4 - k) * a * c[i]
            } else {
                0.0
            };
            let raised = if i > 0 {
                f64::from(k) * b * c[i - 1]
            } else {
                0.0
            };
            (kept + raised) / 4.0
        })
    };
    let w = times([1.0, 1.0], cubic.map(|(_, w)| w));
    let x = times([1.0, 1.0], cubic.map(|(p, w)| p.x * w));
    let y = times([1.0, 1.0], cubic.map(|(p, w)| p.y * w));
    let h = times([0.0, 1.0], cubic.map(|(_, w)| w));
    let controls = (0..5)
        .map(|i| Point3::new(x[i] / w[i], y[i] / w[i], 0.0) + v * (h[i] / w[i]))
        .collect();
    let knots = KnotVector::bezier(4, (0.0, 1.0)).unwrap();
    NurbsCurve3::new(knots, controls, w.to_vec()).unwrap()
}

/// The obround along `v`, its right end's wall split by [`climbing`]: the
/// body, and the wall's face under the curve and the one over it. At rest it is
/// whole but for the two faces being one again, which is the row's own doing.
fn split(v: Vec3<f64>) -> (Body<f64>, [FaceKey; 2]) {
    let loops: [Bulges; 1] = [OBROUND];
    let built = extrude(
        &profile(SketchPlane::xy(), &loops),
        Extrusion::Vector(v),
        tol(),
    )
    .unwrap();
    let mut body = built.body.clone().into_body();
    let curve = climbing(v);
    let ends = [base(-PI / 2.0), base(PI / 2.0) + v];
    // The half-edge of the wall's loop that leaves each end.
    let near = |p: Point3<f64>, q: Point3<f64>| p.distance(q) < 1e-9;
    let (face, [low, high]) = built
        .walls
        .iter()
        .flatten()
        .filter(|w| {
            matches!(
                body.face_surface(w.face),
                Ok(Surface::EllipticCylinder { .. })
            )
        })
        .find_map(|w| {
            let hes = body.face(w.face)?.half_edges();
            let from = |p| {
                hes.iter().copied().find(|&h| {
                    let start = body.get_half_edge(h).unwrap().start;
                    let at = body.get_vertex(start).unwrap().point;
                    near(*body.get_point(at).unwrap(), p)
                })
            };
            Some((w.face, [from(ends[0])?, from(ends[1])?]))
        })
        .expect("the wall over the right end");
    let surface = body.get_face(face).unwrap().surface;
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart {
            surface,
            image: None,
            wrap: false,
            declared: None,
        },
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(curve))),
        param_start: 0.0,
        param_end: 1.0,
    };
    let made = body
        .mef(
            MefSite::Chords {
                he1: low,
                he2: high,
            },
            spec,
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    // Which of the two holds the base's middle.
    let foot = base(0.0);
    let holds = |f: FaceKey| {
        body.face(f).unwrap().half_edges().iter().any(|&h| {
            let edge = body.get_half_edge(h).unwrap().edge;
            let curve = body.edge(edge).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            near(curve.carrier().eval(0.5 * (t0 + t1)), foot)
        })
    };
    let pair = if holds(face) {
        [face, made.face]
    } else {
        [made.face, face]
    };
    topo::mint_pcurves(&mut body, tol()).unwrap();
    match topo::validate_pseudomanifold(&body, &ContactRecords::default(), tol()) {
        Err(findings) => assert!(
            matches!(
                &findings[..],
                [topo::ValidationError::MergeableFacesAtRest { edge, .. }] if *edge == made.edge
            ),
            "{findings:?}"
        ),
        Ok(_) => panic!("two faces of one wall merge"),
    }
    (body, pair)
}

/// The area under the curve and over it on the wall along `v`: `∫ h·|c′ × v|`
/// and `∫ (1 − h)·|c′ × v|` over the curve's own parameter, by Simpson's rule.
fn areas(v: Vec3<f64>) -> [f64; 2] {
    let curve = climbing(v);
    let n = 4000_u32;
    let mut sums = [0.0; 2];
    for i in 0..=n {
        let s = f64::from(i) / f64::from(n);
        // The base's point under the curve's, its turn read off it.
        let foot = curve.eval(s) - v * s;
        let step = 1e-6;
        let (lo, hi) = ((s - step).max(0.0), (s + step).min(1.0));
        let (p, q) = (curve.eval(lo) - v * lo, curve.eval(hi) - v * hi);
        let turn = |p: Point3<f64>| p.y.atan2(p.x - 1.0);
        let rate = (turn(q) - turn(p)) / (hi - lo);
        let along = Vec3::new(-foot.y, foot.x - 1.0, 0.0) * rate;
        let width = along.cross(v).norm();
        let share = match i {
            0 => 1.0,
            _ if i == n => 1.0,
            _ if i % 2 == 1 => 4.0,
            _ => 2.0,
        } / (3.0 * f64::from(n));
        sums[0] += share * s * width;
        sums[1] += share * (1.0 - s) * width;
    }
    sums
}

/// The leans asked: slight, a turn of the section's long side either way, and
/// one that makes a section 9 to 1.
const LEANS: [[f64; 3]; 4] = [
    [0.02, 0.0, 1.0],
    [0.7, -0.4, 1.2],
    [-1.5, 2.0, 0.8],
    [0.3, 4.0, 0.45],
];

/// **The two faces measure what the arc sweeps**, the body its base times its
/// rise, and the whole is embedded.
///
/// Mutants: a miss read as long as it is on the round image refuses nothing
/// here, the curve being exact; the section's two stretches exchanged leaves
/// no image; the share of a part's miss read off one control fails the
/// geom-brep rows.
#[test]
fn a_climbing_spline_splits_a_leaned_wall() {
    for lean in LEANS {
        let v = Vec3::new(lean[0], lean[1], lean[2]);
        let what = format!("along {lean:?}");
        let (body, pair) = split(v);
        let (measured, areas_read) =
            mass_properties_with_face_areas(&body, tol(), resolution(tol().eps().max(1e-9)))
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let measured = measured.met().unwrap_or_else(|e| panic!("{what}: {e}"));
        let base = 2.0 + PI / 4.0;
        assert!(
            (measured.volume - base * v.z).abs() < 1e-8 + measured.volume_pad,
            "{what}: volume {} for {}",
            measured.volume,
            base * v.z
        );
        for (face, want) in pair.into_iter().zip(areas(v)) {
            let of = |&&(f, ..): &&(FaceKey, f64, f64)| f == face;
            let &(_, got, pad) = areas_read.iter().find(of).unwrap();
            assert!(
                (got - want).abs() < 1e-7 * want + pad,
                "{what}: {got} for {want}"
            );
        }
    }
}

/// **A point's side is read across the split wall**, from every height by the
/// curve: just inside and just outside the wall, over the curve, on it and
/// under it.
#[test]
fn a_points_side_is_read_across_the_split_wall() {
    let band = Band::linear(tol()).unwrap();
    for lean in LEANS {
        let v = Vec3::new(lean[0], lean[1], lean[2]);
        let (body, _) = split(v);
        for i in (1..12).step_by(2) {
            let t = -PI / 2.0 + PI * f64::from(i) / 12.0;
            for j in [1, 3, 6] {
                let h = f64::from(j) / 8.0;
                let on = base(t) + v * h;
                let out = Vec3::new(t.cos(), t.sin(), 0.0);
                for (step, want) in [(-0.05, SolidContainment::In), (0.05, SolidContainment::Out)] {
                    let q = on + out * step;
                    let got = topo::point_in_solid(&body, q, band, tol());
                    assert_eq!(got.unwrap(), want, "{lean:?} at {t}, {h}, {step}");
                }
            }
        }
    }
}

/// The pin's radius.
const R: f64 = 0.5;

/// **A leaned pin whose seam is a spline**: a disc of radius [`R`] in
/// the `xy` plane swept along `v`, which rises, its one wall's seam no ruling
/// but a spline exactly on the wall, in no plane, that swings aside and back.
/// `swing` is four times the tangent of half the angle that it swings to. The
/// body is whole at rest, and the plain pin's in all but where its seam runs.
fn pin_with_a_spline_seam(v: Vec3<f64>, swing: f64, tol: Tol) -> AtRestBody<f64> {
    let centre = Point2::new(0.2, 0.1);
    let phase = 0.7_f64;
    let disc = RawLoop::new([(
        centre + Vec2::new(phase.cos(), phase.sin()) * R,
        Segment::Arc(Arc2 {
            centre,
            radius: R,
            sweep: 2.0 * PI,
        }),
    )]);
    let disc = Profile::new(SketchPlane::xy(), vec![disc])
        .validate(tol)
        .unwrap();
    let built = extrude(&disc, Extrusion::Vector(v), tol).unwrap();
    let wall = &built.walls[0][0];
    let mut body = built.body.clone().into_body();
    let surface = body.get_face(wall.face).unwrap().surface;
    let start = body.edge(wall.strut).unwrap().certified().unwrap();
    let from = start.carrier().eval(start.params().0);
    let up = from.z.abs() < 0.5 * v.z;
    // `tan(θ/2) = u = swing·s(1 − s)` and the height `s`, or `1 − s` down the
    // strut: the homogeneous coordinates are polynomials of degree five.
    let foot = if up { from } else { from - v };
    let c = Point3::new(centre.x, centre.y, 0.0);
    let (out, side) = (foot - c, Vec3::unit_z().cross(foot - c));
    let u = [0.0, swing, -swing, 0.0, 0.0, 0.0];
    let times = |a: [f64; 6], b: [f64; 6]| {
        let mut c = [0.0; 6];
        for i in 0..6 {
            for j in 0..6 - i {
                c[i + j] += a[i] * b[j];
            }
        }
        c
    };
    let square = times(u, u);
    let one = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let sum = |a: [f64; 6], b: [f64; 6], k: f64| core::array::from_fn(|i| a[i] + k * b[i]);
    let w: [f64; 6] = sum(one, square, 1.0);
    let x: [f64; 6] = sum(one, square, -1.0);
    let y: [f64; 6] = sum([0.0; 6], u, 2.0);
    let share = if up {
        [0.0, 1.0, 0.0, 0.0, 0.0, 0.0]
    } else {
        [1.0, -1.0, 0.0, 0.0, 0.0, 0.0]
    };
    let h = times(share, w);
    // The Bernstein coefficients of a quintic's powers.
    let choose = |n: u32, k: u32| (0..k).fold(1.0, |c, i| c * f64::from(n - i) / f64::from(i + 1));
    let bernstein = |a: [f64; 6]| -> [f64; 6] {
        core::array::from_fn(|i| {
            let i = u32::try_from(i).unwrap();
            (0..=i)
                .map(|j| choose(i, j) / choose(5, j) * a[j as usize])
                .sum()
        })
    };
    let [w, x, y, h] = [w, x, y, h].map(bernstein);
    let controls = (0..6)
        .map(|i| c + out * (x[i] / w[i]) + side * (y[i] / w[i]) + v * (h[i] / w[i]))
        .collect();
    let knots = KnotVector::bezier(5, (0.0, 1.0)).unwrap();
    let carrier = NurbsCurve3::new(knots, controls, w.to_vec()).unwrap();
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::wrap(surface),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(carrier))),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(wall.strut, spec, tol).unwrap();
    finished("the pin with a spline seam", body, tol)
}

/// **A pin whose seam is a spline is the pin**: whole at rest, of its base
/// times its rise and of the wall its rim sweeps, and its mesh closed, wound
/// and within its distance.
#[test]
fn a_pin_with_a_spline_seam_is_the_pin() {
    let delta = 5e-3;
    for lean in LEANS {
        let v = Vec3::new(lean[0], lean[1], lean[2]);
        for swing in [0.4, -3.0] {
            let what = format!("along {lean:?}, swung {swing}");
            let body = pin_with_a_spline_seam(v, swing, tol());
            let got = volume_at(&what, &body, tol(), tol().eps());
            let base = PI * R * R;
            assert!(
                (got.volume - base * v.z).abs() <= 1e-9 + got.volume_pad,
                "{what}: {got:?}"
            );
            let n = 4000;
            let around = (0..n)
                .map(|i| {
                    let t = 2.0 * PI * f64::from(i) / f64::from(n);
                    Vec3::new(-t.sin(), t.cos(), 0.0).cross(v).norm()
                })
                .sum::<f64>()
                * (2.0 * PI * R / f64::from(n));
            assert!(
                (got.surface_area - 2.0 * base - around).abs() <= 1e-9 * around + got.area_pad,
                "{what}: {got:?} for {}",
                2.0 * base + around
            );
            let mesh =
                mesh::tessellate(&body, delta, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            mesh::validate::check_volume(&mesh, got.volume, got.surface_area, delta)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        }
    }
}

/// **A plate cuts the pin across its spline seam** at the closed forms: the
/// cut's rims start on the seam, which is split there.
#[test]
fn a_plate_cuts_a_pin_across_its_spline_seam() {
    let plate = finished(
        "the plate",
        sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.5, 0.75), tol()),
        tol(),
    );
    let section = PI * R * R;
    for (lean, swing) in [([0.7, -0.4, 1.2], 0.4), ([-1.0, 0.8, 1.2], -3.0)] {
        let v = Vec3::new(lean[0], lean[1], lean[2]);
        let pin = pin_with_a_spline_seam(v, swing, tol());
        for (what, made, volume) in [
            (
                "union",
                topo::union(&plate, &pin, tol()),
                9.0 + (v.z - 0.25) * section,
            ),
            ("meet", topo::intersect(&plate, &pin, tol()), 0.25 * section),
            (
                "cut",
                topo::subtract(&plate, &pin, tol()),
                9.0 - 0.25 * section,
            ),
        ] {
            let what = format!("{what} along {lean:?}, swung {swing}");
            let topo::BooleanResult::Body(made) = made.unwrap_or_else(|e| panic!("{what}: {e}"))
            else {
                panic!("{what}: nothing");
            };
            let got = volume_at(&what, &made.body, tol(), tol().eps());
            assert!(
                (got.volume - volume).abs() <= got.volume_pad + 1e-9,
                "{what}: {} against {volume}",
                got.volume
            );
        }
    }
}
