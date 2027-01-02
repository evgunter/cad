//! **What geom-brep reads of an elliptic cylinder's wall**, each against a
//! closed form: its chart images, its edges' certificates, a line's
//! crossings of it and what a plane cuts from it; and the doors that
//! refuse it as not built.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use core::f64::consts::{PI, TAU};
use geom::{Curve3, CurveKind, SectionAxes, Surface, SurfaceKind};
use geom_brep::curve_face::{MeetingKind, cross};
use geom_brep::{
    AnalyticRung3Refusal, DihedralClass, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec,
    OffsetError, PcurveCache, PcurveCertifyError, PlaneEllipticSection, Reach, ReachBounds,
    SurfacePair, chart_pcurve_over, plane_elliptic_section,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Decide, NOT_YET_ENDING, Point3, Real, Sign, Tol, Vec3};

/// `(a, b)`: each axis the longer, one far from round, and one past the
/// band of round by as little as the door stores.
fn sections() -> [(f64, f64); 4] {
    [
        (2.0, 1.25),
        (0.75, 2.0),
        (3.0, 0.25),
        (1.5, 1.5 + 12.0 * eps()),
    ]
}

/// The exactly orthonormal frame over thirds.
fn frame<T: Real>() -> geom::Frame<T> {
    let v = |x: f64, y: f64, z: f64| {
        let third = |k: f64| T::from_f64(k) / T::from_f64(3.0);
        Vec3::new(third(x), third(y), third(z))
    };
    geom::Frame::new(
        Point3::new(T::from_f64(-0.5), T::from_f64(4.0), T::from_f64(1.25)),
        v(2.0, 2.0, 1.0),
        v(1.0, -2.0, 2.0),
    )
}

fn wall<T: Real>(a: f64, b: f64) -> Surface<T> {
    Surface::EllipticCylinder {
        frame: frame(),
        section: SectionAxes::fixture_at(a, b, Tol::witness()),
    }
}

/// The plane through the wall's axis at the height `h`, its normal at the
/// angle `lean` from the axis, toward the direction `turn` round it.
fn plane(h: f64, lean: f64, turn: f64) -> Surface<f64> {
    let f = frame::<f64>();
    let out = f.u_ref() * turn.cos() + f.v_ref() * turn.sin();
    let across = f.v_ref() * turn.cos() - f.u_ref() * turn.sin();
    Surface::Plane {
        frame: geom::Frame::new(
            f.origin() + f.axis() * h,
            f.axis() * lean.cos() + out * lean.sin(),
            across,
        ),
    }
}

fn cut(plane: &Surface<f64>, wall: &Surface<f64>) -> PlaneEllipticSection<f64> {
    plane_elliptic_section(plane, wall, &Reach::fixture(frame().origin(), 5.0), band())
        .expect("a section away from the band")
}

/// The section's conic, whichever kind.
fn conic(section: PlaneEllipticSection<f64>) -> Curve3<f64> {
    match section {
        PlaneEllipticSection::Ellipse(c) | PlaneEllipticSection::Circle(c) => c,
        other => panic!("a tilted plane cuts a closed section, got {other:?}"),
    }
}

fn ruling(s: &Surface<f64>, u: f64) -> Curve3<f64> {
    Curve3::line(s.eval(u, 0.3), frame().axis_unit())
}

/// How far `p` is from the wall and the plane, by their own forms.
fn off(p: Point3<f64>, on: [&Surface<f64>; 2]) -> f64 {
    on.map(|s| geom_brep::implicit_residual(s, p).abs())
        .into_iter()
        .fold(0.0, f64::max)
}

/// **A tilted plane cuts one closed conic, on both surfaces all round and
/// with the section's area**: the wall's area `πab` over the cosine of
/// the lean, which no wrong pair of semi-axes on the locus keeps. A square
/// cut is the wall's own section.
///
/// Mutants: the conjugate pair stored as the principal one; the lean's
/// cosine dropped from either semi-axis.
#[test]
fn a_tilted_plane_cuts_the_section_ellipse() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        for (lean, turn) in [
            (0.0, 0.0),
            (0.3, 0.0),
            (0.7, 1.1),
            (1.2, PI / 2.0),
            (0.4, -2.0),
        ] {
            let p = plane(0.8, lean, turn);
            let c = conic(cut(&p, &w));
            let far = (0..32)
                .map(|i| off(c.eval(f64::from(i) * TAU / 32.0), [&p, &w]))
                .fold(0.0, f64::max);
            // A nearly round section may be stood in for by a circle.
            assert!(
                far <= 0.5 * eps() + 1e-12,
                "({a}, {b}) at ({lean}, {turn}): off {far:e}"
            );
            let (x, y) = c.conic().expect("a conic").semi_axes();
            let want = a * b / lean.cos();
            assert!(
                (x * y / want - 1.0).abs() < 1e-8,
                "{} against {want}",
                x * y
            );
        }
    }
}

/// **A section stands on the plane and the wall to rounding wherever the
/// plane leans**: beside a body, where the plane runs nearly along the wall
/// and the section is up to 10 km long, and all round where it is nearly
/// round, a few bands to either side of it, so that each semi-axis in turn
/// is the longer.
///
/// Mutants, each of which stores a small difference of two long vectors at
/// one of the poses: the section's first direction always formed from the
/// conjugate pair; the first direction always read square to the second.
#[test]
fn a_section_stands_on_its_surfaces_to_rounding_at_any_lean() {
    let mut worst = Vec::new();
    for (a, b) in [(2.0, 1.25), (0.75, 2.0), (1.0, 1.00001)] {
        let w = wall::<f64>(a, b);
        // Facing the wall's first axis, its second, and between.
        for turn in [0.0, PI / 2.0, 0.7, -2.3, 3.0, 1.56] {
            for c in [2e-4, -2e-4, 1e-3, 0.03, 0.3] {
                let p = plane(0.8, f64::acos(c), turn);
                let section = conic(cut(&p, &w));
                let (x, y) = section.conic().expect("a conic").semi_axes();
                let far = (-20..=20)
                    .map(|i| f64::from(i) * 0.1 / x.max(y))
                    .map(|t| off(section.eval(t), [&p, &w]))
                    .fold(0.0, f64::max);
                worst.push((far, format!("({a}, {b}) at c {c}, turned {turn}")));
            }
        }
    }
    // The plane leaned by `acos(b/a)` toward the wall's longer axis cuts a circle.
    for (a, b, turn) in [(2.0, 1.25, PI / 2.0), (0.75, 2.0, 0.0)] {
        let w = wall::<f64>(a, b);
        let even = f64::acos(a.min(b) / a.max(b));
        for bands in [-400.0, -40.0, 40.0, 400.0] {
            let p = plane(0.8, even + bands * eps(), turn);
            let PlaneEllipticSection::Ellipse(section) = cut(&p, &w) else {
                panic!("({a}, {b}), {bands} bands from round: not an ellipse");
            };
            let far = (0..32)
                .map(|i| off(section.eval(f64::from(i) * TAU / 32.0), [&p, &w]))
                .fold(0.0, f64::max);
            worst.push((far, format!("({a}, {b}), {bands} bands from round")));
        }
    }
    for (far, what) in worst {
        assert!(far <= 6e-15, "{what}: {far:e} off");
    }
}

/// **A lean that rounds the section cuts a circle**: on a wall of
/// semi-axes `r` and `r·cos θ`, the plane leaned by `θ` the way the
/// shorter one runs cuts the circle of radius `r`. That is the outline a
/// slanted extrusion of a circular arc sweeps its wall from.
#[test]
fn the_outline_a_slanted_extrusion_sweeps_is_a_circle() {
    let (r, lean) = (2.0, 0.6_f64);
    let w = wall::<f64>(r, r * lean.cos());
    let PlaneEllipticSection::Circle(Curve3::Circle(c)) = cut(&plane(0.8, lean, PI / 2.0), &w)
    else {
        panic!("a circular section")
    };
    assert!((c.radius() - r).abs() < 1e-14);
    // Leaned a hair further it is an ellipse, and nothing refuses between.
    for more in [1.0, 3.0, 30.0, 1e6] {
        let p = plane(0.8, lean + more * eps(), PI / 2.0);
        let c = conic(cut(&p, &w));
        assert!(off(c.eval(0.7), [&p, &w]) <= 0.5 * eps() + 1e-12);
    }
}

/// **A plane along the axis cuts two rulings, touches along one or
/// misses**, by its distance from the axis against the section's support:
/// `x·n` on the section is at most `√(a²n_u² + b²n_v²)`.
///
/// Mutant: either semi-axis for the support.
#[test]
fn a_plane_along_the_axis_cuts_rulings_by_the_support() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        for turn in [0.0, 0.5, 2.2_f64] {
            let f = frame::<f64>();
            let n = f.u_ref() * turn.cos() + f.v_ref() * turn.sin();
            let support = (a * turn.cos()).hypot(b * turn.sin());
            let at = |d: f64| Surface::Plane {
                frame: geom::Frame::new(f.origin() + n * d, n, f.axis()),
            };
            for d in [0.0, 0.6 * support, -0.9 * support] {
                let p = at(d);
                let PlaneEllipticSection::ParallelLines { l1, l2 } = cut(&p, &w) else {
                    panic!("two rulings at {d}")
                };
                for l in [&l1, &l2] {
                    for t in [-3.0, 0.0, 2.0] {
                        assert!(off(l.eval(t), [&p, &w]) < 1e-11, "({a}, {b}) at {d}");
                    }
                }
                assert!(l1.eval(0.0).distance(l2.eval(0.0)) > 0.1 * a.min(b));
            }
            for side in [1.0, -1.0] {
                let p = at(side * support);
                let PlaneEllipticSection::TangentLine(l) = cut(&p, &w) else {
                    panic!("a touch at the support")
                };
                assert!(off(l.eval(1.0), [&p, &w]) < 1e-11);
                assert!(matches!(
                    cut(&at(side * (support + 1e-3)), &w),
                    PlaneEllipticSection::Empty
                ));
            }
        }
    }
}

/// **A ruling and a planar section certify with their chart images**, at
/// every deciding scalar: the ruling at one `u`, the section at one turn
/// of it. The images' points are the carriers'.
fn images_certify<T: Decide + geom_core::Bounds>() {
    let lift = |c: &Curve3<f64>| c.fixture_at(geom_core::lift::Embed);
    for (a, b) in sections() {
        let (w, s) = (wall::<f64>(a, b), wall::<T>(a, b));
        for (carrier, span) in [
            (ruling(&w, 0.4), (-1.0, 2.0)),
            (ruling(&w, 2.9), (0.0, 1.0)),
            (conic(cut(&plane(0.8, 0.0, 0.0), &w)), (0.0, TAU)),
            (conic(cut(&plane(0.8, 0.5, 0.9), &w)), (0.2, 3.0)),
            (conic(cut(&plane(0.8, 2.6, 0.9), &w)), (0.2, 3.0)),
        ] {
            let c = lift(&carrier);
            let (t0, t1) = (T::from_f64(span.0), T::from_f64(span.1));
            let image = chart_pcurve_over(&c, t0, t1, &s, band())
                .unwrap_or_else(|e| panic!("{}: no image: {e}", T::NAME));
            let t = T::from_f64(0.3 * span.0 + 0.7 * span.1);
            let uv = image.eval(t);
            let gap = s.eval(uv.x, uv.y) - c.eval(t);
            for x in [gap.x, gap.y, gap.z] {
                let ends = x.ends().expect("a bracket");
                assert!(ends.lo().abs().max(ends.hi().abs()) <= eps(), "{}", T::NAME);
            }
            PcurveCache::certify(image, t0, t1, &c, &s, band())
                .unwrap_or_else(|e| panic!("{}: ({a}, {b}) {carrier:?}: {e}", T::NAME));
        }
    }
}

#[test]
fn a_ruling_and_a_planar_section_certify_at_every_scalar() {
    use geom_core::{Dual, Interval, Sym};
    images_certify::<f64>();
    images_certify::<Interval>();
    images_certify::<Dual<f64>>();
    images_certify::<Sym<f64>>();
}

/// **What is off the wall, or off its image, refuses**: a ruling moved off
/// the wall reads off its chart whichever way it is moved, a line leaning
/// from the rulings has no closed form, and a true image a whole turn off
/// is no row.
#[test]
fn an_image_off_the_wall_or_off_its_turn_refuses() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        for u in [0.0, 0.8, PI / 2.0] {
            let n = w.normal(u, 0.0);
            for d in [30.0 * eps(), -30.0 * eps(), 0.1] {
                let moved = Curve3::line(w.eval(u, 0.0) + n * d, frame().axis_unit());
                let got = chart_pcurve_over(&moved, 0.0, 1.0, &w, band());
                assert!(
                    matches!(got, Err(PcurveCertifyError::Incidence(_))),
                    "({a}, {b}) at {u} by {d:e}: {got:?}"
                );
            }
            let good = ruling(&w, u);
            let image = chart_pcurve_over(&good, 0.0, 1.0, &w, band()).unwrap();
            let lifted = image.translate(TAU, 0.0).expect("a shift");
            assert!(PcurveCache::certify(lifted, 0.0, 1.0, &good, &w, band()).is_err());
        }
    }
}

/// Certifies `description` on the pair, both surfaces stored.
fn certified(
    (s1, s2): (&Surface<f64>, &Surface<f64>),
    carrier: Curve3<f64>,
    (t0, t1): (f64, f64),
    tangent: bool,
) -> Result<EdgeCurve<f64>, geom_brep::CertifyError> {
    let (k1, k2, map) = crate::shared::surf::arena2(s1.clone(), s2.clone());
    let pair = SurfacePair::new(k1, k2);
    let witness = carrier.eval(f64::midpoint(t0, t1));
    let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
    EdgeCurve::certify(
        EdgeCurveSpec {
            description: if tangent {
                EdgeDescriptionSpec::TangentIntersection { pair, witness }
            } else {
                EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: geom_brep::CurveSelector::Witness(witness),
                }
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        },
        p0,
        p1,
        |k| map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
}

/// **The wall's edges certify as edges**: a rim where a plane cuts it, a
/// ruling where a plane along its axis does, and the ruling a flat wall
/// joins it along smoothly. A smooth joint is no crossing and a crossing
/// is no smooth joint.
#[test]
fn a_rim_a_ruling_and_a_smooth_joint_certify() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        let cap = plane(0.8, 0.5, 0.9);
        let rim = conic(cut(&cap, &w));
        certified((&cap, &w), rim.clone(), (0.2, 3.0), false)
            .unwrap_or_else(|e| panic!("({a}, {b}): the rim: {e}"));
        assert!(certified((&cap, &w), rim, (0.2, 3.0), true).is_err());
        let along = Surface::Plane {
            frame: geom::Frame::new(frame().origin(), frame().u_ref(), frame().axis()),
        };
        let PlaneEllipticSection::ParallelLines { l1, .. } = cut(&along, &w) else {
            panic!("two rulings")
        };
        certified((&along, &w), l1, (0.0, 1.0), false)
            .unwrap_or_else(|e| panic!("({a}, {b}): the ruling: {e}"));
        for u in [0.0, 0.7, PI / 2.0, 2.4] {
            let flat = Surface::Plane {
                frame: geom::Frame::new(w.eval(u, 0.0), w.normal(u, 0.0), frame().axis()),
            };
            certified((&flat, &w), ruling(&w, u), (0.0, 1.0), true)
                .unwrap_or_else(|e| panic!("({a}, {b}) at {u}: the joint: {e}"));
            assert!(certified((&flat, &w), ruling(&w, u), (0.0, 1.0), false).is_err());
        }
    }
}

/// **At the edge of the round range the stored wall's edges are the
/// section's**: a wall whose semi-axes differ by just under half of ε is
/// stored as the circular cylinder of their mean, and one just under ε as
/// the elliptic one. On both the rim the section was swept from
/// certifies, and a flat wall tangent to the exact one, as each long side
/// of an obround is, joins it smoothly at every place round the turn.
///
/// Mutants: a stand-in of either semi-axis; one taken up to all of ε,
/// whose joint a rounding puts in the band.
#[test]
fn the_stand_in_keeps_every_rim_and_every_smooth_joint() {
    let radii = [0.01, 1.0, 50.0];
    let edges = [
        (0.5 * eps(), SurfaceKind::Cylinder),
        (eps(), SurfaceKind::EllipticCylinder),
    ];
    for (r, (gap, kind)) in radii.into_iter().flat_map(|r| edges.map(|e| (r, e))) {
        // The last float whose gap from `r` is under `gap`.
        let mut a: f64 = r + gap;
        while a - r >= gap {
            a = a.next_down();
        }
        let b = r;
        let round = Surface::over_ellipse(frame(), a, b, geom_core::SizeRole::Given, band())
            .expect("a wall");
        assert_eq!(round.kind(), kind, "r = {r}, {gap:e} apart");
        let exact = wall::<f64>(a, b);
        let cap = plane(0.0, 0.0, 0.0);
        let Surface::EllipticCylinder { frame: f, section } = exact else {
            unreachable!("the wall")
        };
        let rim = Curve3::Ellipse(section.ellipse(&f));
        certified((&cap, &round), rim.clone(), (0.0, PI), false)
            .unwrap_or_else(|e| panic!("r = {r}: the rim: {e}"));
        let image = chart_pcurve_over(&rim, 0.0, PI, &round, band()).expect("the rim's image");
        PcurveCache::certify(image, 0.0, PI, &rim, &round, band()).expect("the rim's row");
        for i in 0..16 {
            let u = f64::from(i) * TAU / 16.0;
            let (p, n) = (exact.eval(u, 0.0), exact.normal(u, 0.0));
            let flat = Surface::Plane {
                frame: geom::Frame::new(p, n, f.axis()),
            };
            let joint = geom_brep::classify_dihedral(
                &flat,
                &round,
                p,
                ReachBounds::exact(fixture_lever(10.0 * r)),
                band(),
            )
            .unwrap_or_else(|e| panic!("r = {r} at {u}: {e:?}"));
            assert_eq!(joint.class(), DihedralClass::Smooth, "r = {r} at {u}");
        }
    }
}

/// **A line crosses the wall where its quadratic does**: the two crossings
/// of a chord are the chart points it was drawn through, a line past the
/// support misses, a ruling inside misses, a ruling on the wall lies, and
/// a tangent touches once.
///
/// Mutants: the circular wall of either semi-axis; the support dropped
/// from the depth, which reads a chord near an end of a `12 : 1` section
/// as a graze.
#[test]
fn a_line_meets_the_wall_where_its_quadratic_does() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        for (u0, u1, v) in [
            (0.1, 2.0, 0.5),
            (0.0, PI, 0.0),
            (-1.0, 0.9, 3.0),
            (1.4, 1.7, 0.0),
        ] {
            let (p, q) = (w.eval(u0, -v), w.eval(u1, v));
            let along = (q - p).norm();
            let line = Curve3::line(p, geom::stated_direction((q - p) / along));
            let span = geom_brep::curve_pair::Span::new(&line, (-1.0, along + 1.0));
            let got = cross(&span, &w, band()).expect("a chord").meetings;
            let at: Vec<f64> = got
                .iter()
                .map(|m| {
                    assert!(matches!(m.kind, MeetingKind::Cross));
                    m.place.point().distance(p)
                })
                .collect();
            assert_eq!(at.len(), 2, "({a}, {b}) through {u0}, {u1}: {got:?}");
            assert!(at[0] < 1e-11 && (at[1] - along).abs() < 1e-11, "{at:?}");
        }
        let (o, axis) = (frame::<f64>().origin(), frame().axis_unit());
        for u in [0.3, 1.5, 4.0] {
            let (p, n) = (w.eval(u, 0.0), w.normal(u, 0.0));
            let along = geom::stated_direction(w.deriv_u(u, 0.0).normalize());
            let reach = (-2.0, 2.0);
            let meets =
                |c: &Curve3<f64>| cross(&geom_brep::curve_pair::Span::new(c, reach), &w, band());
            let past = Curve3::line(p + n * 1e-3, along);
            assert!(meets(&past).expect("a miss").meetings.is_empty());
            let touch = meets(&Curve3::line(p, along)).expect("a touch").meetings;
            assert!(
                matches!(&touch[..], [m] if matches!(m.kind, MeetingKind::Touch { .. })),
                "({a}, {b}) at {u}: {touch:?}"
            );
            let inside = Curve3::line(o + (p - o) * 0.5, axis);
            assert!(meets(&inside).expect("inside").meetings.is_empty());
        }
    }
}

/// **The doors with no reading of the kind say so**: both route tables but
/// a line's row and a conic's, and the offset.
#[test]
fn the_unbuilt_doors_refuse_the_kind() {
    for other in SurfaceKind::ALL {
        for (x, y) in [
            (SurfaceKind::EllipticCylinder, other),
            (other, SurfaceKind::EllipticCylinder),
        ] {
            assert_eq!(
                geom_brep::route(x, y).implemented,
                matches!(
                    other,
                    SurfaceKind::Plane
                        | SurfaceKind::Cylinder
                        | SurfaceKind::EllipticCylinder
                        | SurfaceKind::Cone
                        | SurfaceKind::Sphere
                        | SurfaceKind::Torus
                ),
                "{x:?} × {y:?}"
            );
        }
    }
    for curve in CurveKind::ALL {
        let route = geom_brep::curve_face::route(curve, SurfaceKind::EllipticCylinder);
        let read = matches!(
            curve,
            CurveKind::Line | CurveKind::Circle | CurveKind::Ellipse
        );
        assert_eq!(route.implemented, read, "{curve:?}");
    }
    let w = wall::<f64>(2.0, 1.25);
    for d in [0.1, -0.1] {
        let got = geom_brep::offset_surface(&w, d, band());
        let Err(refused @ OffsetError::EllipticCylinder) = got else {
            panic!("offset by {d}: {got:?}");
        };
        assert!(refused.to_string().ends_with(NOT_YET_ENDING), "{refused}");
    }
}

/// **The edge certificate reads a spline against the wall**: a ruling
/// written as one certifies, its tube with it, which says that the pair meets
/// nowhere else beside it; pushed out along the wall's normal by a thousandth it
/// is a measured miss of the wall.
///
/// Mutant: the wall left off the enclosures' roster, where the ruling refuses.
#[test]
fn the_edge_certificate_reads_a_spline_against_the_wall() {
    let w = wall::<f64>(2.0, 1.25);
    let (p, q) = (w.eval(0.4, 0.0), w.eval(0.4, 1.0));
    // The plane that holds the ruling and the wall's normal along it.
    let out = w.normal(0.4, 0.0);
    let along = Surface::Plane {
        frame: geom::Frame::new(p, frame().axis().cross(out), out),
    };
    let limbs = |push: f64| {
        let net = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![p + out * push, q + out * push],
                vec![1.0, 1.0],
            )
            .expect("a segment"),
        ));
        geom_brep::analytic_edge_limbs(&net, (0.0, 1.0), &w, &along, band())
    };
    let on = limbs(0.0);
    assert!(on.is_ok(), "{on:?}");
    for push in [1e-3, -1e-3] {
        let got = limbs(push);
        assert!(
            matches!(
                got,
                Err(AnalyticRung3Refusal::Limb {
                    operand: SurfaceKind::EllipticCylinder,
                    ..
                })
            ),
            "{got:?}"
        );
    }
}

/// A wall of semi-axes `(a, b)` on the axis through `at`, its first axis
/// along `u`.
fn beside(at: Point3<f64>, u: Vec3<f64>, (a, b): (f64, f64)) -> Surface<f64> {
    Surface::EllipticCylinder {
        frame: geom::Frame::new(at, frame().axis(), u),
        section: SectionAxes::fixture(a, b, Tol::witness()),
    }
}

/// The circular one.
fn round_beside(at: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(at, frame().axis(), frame().u_ref()),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

/// What stands against the wall at its point `p` of outward normal `n`,
/// moved `off` away from the touch: a plane, and a circular and an elliptic
/// wall outside it; and, bent tighter than the section anywhere, one of
/// each inside.
fn standing_against(
    (p, n): (Point3<f64>, Vec3<f64>),
    (a, b): (f64, f64),
    off: f64,
) -> [(&'static str, Surface<f64>); 5] {
    let tight = 0.5 * a.min(b).powi(2) / a.max(b);
    let out = |d: f64| p + n * (d + off);
    let within = |d: f64| p - n * (d + off);
    [
        (
            "a plane",
            Surface::Plane {
                frame: geom::Frame::new(out(0.0), n, frame().axis()),
            },
        ),
        ("a circle outside", round_beside(out(0.3), 0.3)),
        ("an ellipse outside", beside(out(0.4), n, (0.4, 0.1))),
        ("a circle inside", round_beside(within(tight), tight)),
        (
            "an ellipse inside",
            beside(within(0.5 * tight), n, (0.5 * tight, 0.7 * tight)),
        ),
    ]
}

/// **A wall's touch with a plane or another wall is the ruling through the
/// touch point**, at every deciding scalar and in either order; a hair
/// apart it is undecided, and clear or crossing it is none.
///
/// Mutants: a kind's arm dropped (`Unsupported`); either semi-axis for the
/// support; the touching point on the axis's plane and not the wall.
fn touches_are_rulings<T: geom::StoresFoot + geom_core::Bounds>(
    sections: &[(f64, f64)],
    turns: &[f64],
) {
    use geom_brep::{TangentLocus, TangentLocusError, tangent_locus};
    let lift = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Embed);
    // At the least ε an enclosure at `Interval` of a place on a flat oval can
    // be as wide as the band's zero, so a touch or a crossing of the 12 : 1
    // section may be left undecided there, on few poses and never misread.
    // At every other ε, scalar and section each is decided
    // (`work/lathe/a-foot-on-a-flat-ellipse-is-bounded-wide-at-interval.md`).
    let wide = |(a, b): (f64, f64)| {
        T::NAME == <geom_core::Interval as geom_core::Real>::NAME
            && eps() < 1e-11
            && a.max(b) > 10.0 * a.min(b)
    };
    let mut undecided = Vec::new();
    let o = frame::<T>().origin();
    let reach = || geom_brep::ExtentBall::fixture(o, T::from_f64(4.0));
    let locus = |x: &Surface<f64>, y: &Surface<f64>| {
        let (x, y) = (lift(x), lift(y));
        let (one, two) = (
            tangent_locus::<T>(&x, &y, reach(), band()),
            tangent_locus::<T>(&y, &x, reach(), band()),
        );
        assert_eq!(one.is_ok(), two.is_ok(), "{one:?}, {two:?}");
        one
    };
    for &(a, b) in sections {
        let w = wall::<f64>(a, b);
        for &u in turns {
            let at = (w.eval(u, 0.0), w.normal(u, 0.0));
            let what = |name| format!("{}: ({a}, {b}) at {u}, {name}", T::NAME);
            for (name, other) in standing_against(at, (a, b), 0.0) {
                match locus(&w, &other) {
                    Ok(TangentLocus::Line { line, .. }) => {
                        for t in [-1.0, 2.0] {
                            let q = line.origin + line.dir.get() * T::from_f64(t);
                            for s in [&w, &other] {
                                let miss = geom_brep::implicit_residual(&lift(s), q).abs();
                                let hi = miss.ends().expect("a bracket").hi();
                                assert!(hi < 0.5 * eps(), "{}: off by {hi:e}", what(name));
                            }
                        }
                    }
                    Err(TangentLocusError::Escalated(_)) if wide((a, b)) => {
                        undecided.push(what(name));
                    }
                    Err(e) => panic!("{}: {e:?}", what(name)),
                }
            }
            for (name, other) in standing_against(at, (a, b), 3.0 * eps()) {
                let got = locus(&w, &other);
                assert!(
                    matches!(got, Err(TangentLocusError::Escalated(_))),
                    "{} 3 ε clear: {got:?}",
                    what(name)
                );
            }
            for off in [0.02, -0.02] {
                for (name, other) in standing_against(at, (a, b), off) {
                    let got = locus(&w, &other);
                    if wide((a, b)) && matches!(got, Err(TangentLocusError::Escalated(_))) {
                        undecided.push(format!("{} by {off}", what(name)));
                        continue;
                    }
                    assert!(
                        matches!(
                            got,
                            Err(TangentLocusError::NotTangent { .. } | TangentLocusError::NoMeeting)
                        ),
                        "{} by {off}: {got:?}",
                        what(name)
                    );
                }
            }
        }
        // The circle of either semi-axis about the centre touches along two
        // rulings, and the reader states one.
        for r in [a, b] {
            let got = locus(&w, &round_beside(frame().origin(), r));
            assert!(
                matches!(got, Err(TangentLocusError::Unread { .. })),
                "{}: {got:?}",
                T::NAME
            );
        }
    }
    assert!(undecided.len() <= 3, "{undecided:?}");
}

#[test]
fn a_walls_touch_is_a_ruling() {
    touches_are_rulings::<f64>(&[(3.0, 0.25)], &[0.6]);
}

#[test]
fn a_walls_touch_is_a_ruling_all_round_at_every_scalar() {
    let sections = [(2.0, 1.25), (0.75, 2.0), (3.0, 0.25)];
    let turns = [0.0, 0.6, PI / 2.0, 2.5, 4.0];
    touches_are_rulings::<f64>(&sections, &turns);
    touches_are_rulings::<geom_core::Interval>(&sections, &turns);
    touches_are_rulings::<geom_core::Dual<f64>>(&sections, &turns);
}

/// **Two walls that touch along one ruling and cross along others are read
/// as neither**: the lane states a line only where each wall is on one side
/// of the other. The section `x²/4 + y² = 1` touches the unit circle about
/// `(1, 0)` at `(2, 0)` and crosses it at `x = 2/3`; the circle of radius
/// `1/4` there touches it alone.
///
/// Mutant: the crossings dropped beside a touch.
#[test]
fn walls_that_touch_and_cross_are_not_a_tangency() {
    use geom_brep::{TangentLocus, TangentLocusError, tangent_locus};
    let o = frame::<f64>().origin();
    let reach = || geom_brep::ExtentBall::fixture(o, 4.0);
    let oval = wall::<f64>(2.0, 1.0);
    for (r, crosses) in [(1.0, true), (0.25, false)] {
        let round = round_beside(o + frame().u_ref() * (2.0 - r), r);
        for (x, y) in [(&oval, &round), (&round, &oval)] {
            let got = tangent_locus::<f64>(x, y, reach(), band());
            if crosses {
                assert!(
                    matches!(got, Err(TangentLocusError::Unread { .. })),
                    "{got:?}"
                );
            } else {
                assert!(matches!(got, Ok(TangentLocus::Line { .. })), "{got:?}");
            }
        }
    }
}

/// **A point's foot on the wall is the wall point that it stands off, and
/// its distance is how far**, outside and inside to within half of the
/// sharpest radius, all round.
///
/// Mutants: one move of the wall point, and none.
#[test]
fn a_points_foot_is_the_wall_point_it_stands_off() {
    use geom_brep::curve_face::carrier_distance::{distance, foot};
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        let sharpest = a.min(b).powi(2) / a.max(b);
        for i in 0..48 {
            let u = f64::from(i) * TAU / 48.0;
            let (p, n) = (w.eval(u, 0.7), w.normal(u, 0.7));
            for k in [0.0, 1e-3, 0.49, -1e-3, -0.25, -0.49] {
                let d = k * sharpest;
                let q = p + n * d;
                let what = format!("({a}, {b}) at {u}, {d} off");
                assert!(
                    distance(&w, q).is_none(),
                    "{what}: a distance in closed form"
                );
                let near = foot(&w, q).expect("a foot");
                let (dist, at, normal) = (near.least, near.foot, near.normal);
                assert!((near.most - d.abs()).abs() < 1e-10, "{what}: {near:?}");
                assert!((dist - d).abs() < 1e-10, "{what}: {dist}");
                assert!(at.distance(p) < 1e-9, "{what}: {}", at.distance(p));
                assert!((normal - n).norm() < 1e-8, "{what}: {normal:?}");
            }
        }
    }
}

/// **At `Interval` a point's distance from the wall is enclosed wherever it
/// is**, past the wall's reach and on its axis too, by an enclosure that a
/// decision can be made on; and so is that of every point of a box that
/// holds the axis and is well inside the wall. The oracle is the least of a
/// dense sampling of the section.
///
/// Mutants: the wall point's own ray taken where the enclosure holds the
/// axis; the residual's division by its gradient there.
#[test]
fn an_enclosure_holds_the_distance_from_the_wall_anywhere() {
    use geom_brep::curve_face::carrier_distance::foot;
    use geom_core::spline::SpanLocate as _;
    use geom_core::{Bounds as _, Interval};
    let (f, g) = (frame::<f64>(), frame::<Interval>());
    let steps = 20_000;
    let turn = TAU / f64::from(steps);
    for (a, b) in [(2.0, 1.25), (0.75, 2.0), (3.0, 0.25)] {
        let (w, wide) = (wall::<f64>(a, b), wall::<Interval>(a, b));
        // Half a step along the section, whose square the sampling misses by.
        let half = 0.5 * a.max(b) * turn;
        let least = a.min(b);
        let points = [
            (0.0, 0.0),
            (1e-3, 0.0),
            (0.0, -1e-3),
            (0.3, 0.05),
            (-0.6, 0.2),
            (0.5, 1.9),
            (5.0, -4.0),
        ];
        // The corner away from the axis of a box that holds it.
        let boxes = [(0.1 * least, 0.05 * least), (-0.05 * least, 0.1 * least)];
        let points = points.map(|p| (p, p)).into_iter();
        for ((x, y), from) in points.chain(boxes.map(|p| (p, (0.0, 0.0)))) {
            let q = f.origin() + f.u_ref() * x + f.v_ref() * y;
            let near = (0..steps)
                .map(|i| w.eval(f64::from(i) * turn, 0.0).distance(q))
                .fold(f64::INFINITY, f64::min);
            let out = (x / a).powi(2) + (y / b).powi(2) > 1.0;
            let slack = half.powi(2) / (2.0 * near) + 1e-9;
            let truth = if out { near } else { -near };
            let span =
                |lo: f64, c: f64| Interval::from_f64(lo).enclosure_hull(Interval::from_f64(c));
            let boxed = g.origin() + g.u_ref() * span(from.0, x) + g.v_ref() * span(from.1, y);
            let got = foot(&wide, boxed).expect("a foot").least;
            let held = got.ends().expect("a bracket");
            let what = format!("({a}, {b}), {from:?} to ({x}, {y}): {truth} in {held:?}");
            assert!(
                held.lo() - slack <= truth && truth <= held.hi() + slack,
                "{what}"
            );
            let sign = got.sign_within(band()).expect(&what).sign;
            let side = if out { Sign::Positive } else { Sign::Negative };
            assert_eq!(sign, side, "{what}");
            let residual = geom_brep::implicit_residual(&wide, boxed);
            let sign = residual.sign_within(band()).expect(&what).sign;
            assert_eq!(sign, side, "{what}: the residual");
        }
    }
}

/// **Past the wall's reach a reader gets no distance: a length under it and one
/// over it, by their names**, the first on the point's own side, though the
/// normal of the wall point found there may face away from it. The oracle is
/// the least to a dense sampling of the section.
///
/// Mutants: the length along the found point's normal for `least`, whose side
/// is wrong at some; the greater length for it, which is over the distance.
#[test]
fn past_the_reach_the_two_lengths_hold_the_distance_between_them() {
    use geom_brep::curve_face::carrier_distance::foot;
    let f = frame::<f64>();
    let (mut facing, mut parted) = (0, 0);
    for (a, b) in [(1.5, 1.0), (5.76, 1.0), (20.0, 1.0), (0.05, 1.0)] {
        let w = wall::<f64>(a, b);
        for i in 0..60 {
            for j in 0..60 {
                let (x, y) = (
                    0.1 * a.max(b) * (f64::from(i) - 29.5),
                    0.1 * a.max(b) * (f64::from(j) - 29.5),
                );
                let q = f.origin() + f.u_ref() * x + f.v_ref() * y;
                let nearest = foot(&w, q).expect("a foot");
                let out = (x / a).powi(2) + (y / b).powi(2) > 1.0;
                let near = (0..720)
                    .map(|k| w.eval(f64::from(k) * TAU / 720.0, 0.0).distance(q))
                    .fold(f64::INFINITY, f64::min);
                // The sampling misses the nearest by less than its step.
                let step = a.max(b) * TAU / 720.0;
                let what = format!("{a} : {b} at ({x}, {y}): {nearest:?}, {near}");
                assert_eq!(nearest.least > 0.0, out, "{what}");
                assert!(nearest.least.abs() <= near + 1e-12, "{what}");
                assert!(nearest.most >= near - step, "{what}");
                parted += usize::from(nearest.most > 1.5 * nearest.least.abs());
                facing += usize::from(((q - nearest.foot).dot(nearest.normal) > 0.0) != out);
            }
        }
    }
    assert!(facing > 50, "{facing} found points whose normal faces away");
    assert!(parted > 50, "{parted} points whose two lengths part");
}

/// **A piece of a line that crosses the wall is not read as clear of it**, from
/// its middle deep inside, where the greater length that `foot` answers is up
/// to the ratio of the semi-axes over the distance.
///
/// Mutant: the greater length for the lesser.
#[test]
fn a_piece_across_the_wall_has_no_floor_over_it() {
    use geom_brep::curve_face::carrier_distance::{
        foot, piece_curl, piece_range, reach, slope_along,
    };
    let f = frame::<f64>();
    let mut over = 0;
    for (a, b) in [(1.5, 1.0), (5.76, 1.0), (20.0, 1.0)] {
        let w = wall::<f64>(a, b);
        let rho = reach(&w).expect("a reach");
        for x in [0.0135 * a, 0.02 * a, 0.2 * a, 0.5 * a] {
            let mid = f.origin() + f.u_ref() * x + f.v_ref() * 1e-4;
            let at = foot(&w, mid).expect("a foot");
            let (floor, most) = (at.least.abs(), at.most);
            let near = (0..100_000)
                .map(|i| w.eval(f64::from(i) * TAU / 1e5, 0.0).distance(mid))
                .fold(f64::INFINITY, f64::min);
            let what = format!("{a} : {b} at {x}: {floor}, {near} and {most}");
            assert!(0.0 < floor && floor <= near, "{what}");
            assert!(most >= near - 1e-6, "{what}");
            // The line along the shorter axis leaves the wall both ways.
            let ell = 1.5 * b;
            let curl = piece_curl(rho, 0.0, most, ell, |gap| gap > band().escalate());
            let (lo, hi) = piece_range(
                &at,
                slope_along(
                    geom_core::UnitVec3::along(at.normal),
                    geom_core::UnitVec3::along(f.v_ref()),
                ),
                ell,
                curl,
            );
            assert!(lo <= 0.0 && hi >= near, "{what}: {lo} to {hi}");
            over += usize::from(most > ell);
        }
    }
    assert!(
        over > 2,
        "{over} poses whose found distance is past the piece"
    );
}

/// **The lever about a wall point is under every bend it speaks for, and is
/// longer than the sharpest where the wall is flat**: a wall point within
/// half of it across the tangent plane bends no tighter.
///
/// Mutant: the radius at the point alone.
#[test]
fn no_wall_point_within_half_the_lever_bends_tighter() {
    let f = frame::<f64>();
    for (a, b) in [(2.0, 1.25), (0.75, 2.0), (3.0, 0.25), (20.0, 1.0)] {
        let (w, section) = (
            wall::<f64>(a, b),
            SectionAxes::fixture(a, b, Tol::witness()),
        );
        let radius = |u: f64| {
            let (s, c) = u.sin_cos();
            ((a * s).powi(2) + (b * c).powi(2)).powf(1.5) / (a * b)
        };
        let (sharpest, flattest) = (
            radius(0.0).min(radius(PI / 2.0)),
            radius(0.0).max(radius(PI / 2.0)),
        );
        for i in 0..24 {
            let u = f64::from(i) * TAU / 24.0;
            let (p, n) = (w.eval(u, 0.0), w.normal(u, 0.0));
            let lever = geom_brep::bend_radius_about(&f, section, p);
            assert!(
                lever >= sharpest * (1.0 - 1e-12),
                "({a}, {b}) at {u}: {lever}"
            );
            assert!(
                lever <= radius(u) * (1.0 + 1e-12),
                "({a}, {b}) at {u}: {lever}"
            );
            // The sheet through `p` alone: walked both ways until it is out.
            for way in [1.0, -1.0] {
                for k in 1..4000 {
                    let v = u + way * f64::from(k) * 1e-3 * PI / 4.0;
                    let r = w.eval(v, 0.0) - p;
                    if (r - n * r.dot(n)).norm() > 0.5 * lever {
                        break;
                    }
                    assert!(
                        radius(v) >= lever * (1.0 - 1e-9),
                        "({a}, {b}) at {u}, {v}: {lever}"
                    );
                }
            }
        }
        let flat = if a > b { PI / 2.0 } else { 0.0 };
        let there = geom_brep::bend_radius_about(&f, section, w.eval(flat, 0.0));
        let k = a.max(b) / a.min(b) - a.min(b) / a.max(b);
        assert!(
            (there * (1.0 + k * PI / 4.0) - flattest).abs() < 1e-9 * flattest,
            "({a}, {b}): {there}"
        );
    }
}

/// **The point a length round the section is on the wall, that way round and
/// about that far**, for a length up to half the sharpest radius.
///
/// Mutant: the tangent's sense dropped.
#[test]
fn the_point_a_length_round_the_section_is_on_the_wall() {
    let f = frame::<f64>();
    for (a, b) in sections() {
        let (w, section) = (
            wall::<f64>(a, b),
            SectionAxes::fixture(a, b, Tol::witness()),
        );
        let sharpest = a.min(b).powi(2) / a.max(b);
        for i in 0..24 {
            let u = f64::from(i) * TAU / 24.0;
            let (p, along) = (w.eval(u, 0.4), w.deriv_u(u, 0.4).normalize());
            for toward in [along, -along] {
                for length in [1e-6 * sharpest, 0.1 * sharpest, 0.5 * sharpest] {
                    let q = geom_brep::round_section(&f, section, p, (toward, length));
                    let what = format!("({a}, {b}) at {u}, {length} on");
                    let off = geom_brep::implicit_residual(&w, q).abs();
                    assert!(off < 1e-12, "{what}: {off} off the wall");
                    let gone = (q - p).dot(toward);
                    assert!(gone > 0.7 * length, "{what}: {gone} the way it runs");
                    assert!((q - p).norm() <= 1.125 * length, "{what}: too far");
                }
            }
        }
    }
}

/// **No distance grows on the wall's shrunk image, and incidence is kept**:
/// a wall point's image is on the image cylinder, whose radius is the
/// shorter semi-axis.
///
/// Mutant: the image at the longer semi-axis.
#[test]
fn no_distance_grows_on_the_shrunk_image() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        let image = geom_brep::RoundWall::shrunk(&w).expect("an image");
        let round = image.cylinder();
        assert!(matches!(round, Surface::Cylinder { radius, .. } if radius.get() == a.min(b)));
        let points: Vec<_> = (0..12)
            .map(|i| w.eval(f64::from(i) * TAU / 12.0, 0.3 * f64::from(i)))
            .collect();
        for p in &points {
            let off = geom_brep::implicit_residual(&round, image.point(*p)).abs();
            assert!(off < 1e-12, "({a}, {b}): {off} off the image");
            for q in &points {
                let (own, there) = (p.distance(*q), image.point(*p).distance(image.point(*q)));
                assert!(
                    there <= own * (1.0 + 1e-12) + 1e-12,
                    "({a}, {b}): {own}, {there}"
                );
            }
        }
    }
}

/// **A miss on the image, times the hull's share, is over the miss on the
/// wall, and near it**: at points a little off the image, all round the turn,
/// the share of the point and of a short stretch about it against the
/// distance between the point's own place and its ray foot's.
///
/// Mutants: the factors exchanged, or a stretch across an axis read at its
/// ends alone, fall under the miss; a share of one is far over it.
#[test]
fn a_miss_on_the_image_is_carried_back_by_its_hulls_share() {
    for (a, b) in [
        (2.0, 1.25),
        (0.75, 2.0),
        (3.0, 0.25),
        (1.0, 50.0),
        (1.5, 1.5),
    ] {
        let w = wall::<f64>(a, b);
        let image = geom_brep::RoundWall::of(&w).expect("an image");
        let radius = a.max(b);
        let at = |u: f64, r: f64| Vec3::new(r * u.cos(), r * u.sin(), 0.7);
        for i in 0..96 {
            let u = f64::from(i) * TAU / 96.0;
            for half in [0.0, 0.01, 0.3] {
                for off in [1e-3, -1e-3] {
                    let point = at(u, radius * (1.0 + off));
                    let foot = at(u, radius);
                    let own = |v: Vec3<f64>| image.preimage(Point3::origin() + v);
                    let miss = own(point).distance(own(foot));
                    let share = image.own_share([
                        at(u - half, radius * (1.0 + off)),
                        point,
                        at(u + half, radius * (1.0 + off)),
                    ]);
                    let read = share * (point - foot).norm();
                    let what = format!("({a}, {b}) at {u} about {half}, {off}");
                    assert!(read >= miss * (1.0 - 1e-9), "{what}: {read}, {miss}");
                    if half < 0.1 {
                        let slack = 1.02 + 0.03 * radius / a.min(b);
                        assert!(read <= miss * slack, "{what}: {read}, {miss}");
                    }
                }
            }
        }
    }
}

/// **A spline goes to the spline of its controls' images**, point for point
/// at its own parameter.
#[test]
fn a_spline_and_its_image_agree_at_every_parameter() {
    let (a, b) = (3.0, 0.25);
    let w = wall::<f64>(a, b);
    let image = geom_brep::RoundWall::of(&w).expect("an image");
    let points: Vec<_> = (0..7)
        .map(|i| w.eval(0.3 * f64::from(i), 0.1 * f64::from(i * i)))
        .collect();
    let net = geom::NurbsCurve3::interpolate(&points, 3).expect("a spline");
    let (lo, hi) = net.domain();
    let curve = Curve3::Nurbs(std::sync::Arc::new(net));
    let mapped = image.curve(&curve, band()).expect("a spline's image");
    for i in 0..=40 {
        let t = lo + (hi - lo) * f64::from(i) / 40.0;
        let gap = image.point(curve.eval(t)).distance(mapped.eval(t));
        assert!(gap < 1e-12, "{gap} at {t}");
    }
}

/// **An edge within ε of the wall is on it, however far from round the
/// section**: a rim whose semi-axes are each `0.9 ε` long, and a ruling
/// `0.9 ε` off along the normal, inside or out, anywhere round the turn;
/// and one `3 ε` off is told its true distance.
///
/// Mutant: the miss read on the round image, longer by up to the ratio of
/// the semi-axes.
#[test]
fn an_edge_within_the_tolerance_is_on_the_wall_at_any_aspect() {
    for (a, b) in [(1.5, 1.25), (3.0, 1.0), (1.0, 30.0), (1.0, 0.001)] {
        let w = wall::<f64>(a, b);
        for d in [0.9 * eps(), -0.9 * eps()] {
            let grown = SectionAxes::fixture(a + d, b + d, Tol::witness());
            let rim = Curve3::Ellipse(grown.ellipse(&frame()));
            let image = chart_pcurve_over(&rim, 0.0, TAU, &w, band())
                .unwrap_or_else(|e| panic!("({a}, {b}) a rim {d:e} off: {e}"));
            PcurveCache::certify(image, 0.0, TAU, &rim, &w, band())
                .unwrap_or_else(|e| panic!("({a}, {b}) a rim {d:e} off: {e}"));
        }
        for i in 0..24 {
            let u = f64::from(i) * TAU / 24.0;
            let moved =
                |d: f64| Curve3::line(w.eval(u, 0.0) + w.normal(u, 0.0) * d, frame().axis_unit());
            for d in [0.9 * eps(), -0.9 * eps()] {
                let line = moved(d);
                let image = chart_pcurve_over(&line, 0.0, 1.0, &w, band())
                    .unwrap_or_else(|e| panic!("({a}, {b}) at {u}, {d:e} off: {e}"));
                PcurveCache::certify(image, 0.0, 1.0, &line, &w, band())
                    .unwrap_or_else(|e| panic!("({a}, {b}) at {u}, {d:e} off: {e}"));
            }
            let Err(PcurveCertifyError::Incidence(_)) =
                chart_pcurve_over(&moved(3.0 * eps()), 0.0, 1.0, &w, band())
            else {
                panic!("({a}, {b}) at {u}: 3 ε off reads on or unnamed")
            };
        }
    }
}

/// **And it certifies as an edge there**: a rim, a ruling two planes and
/// the wall share, and the joint a flat wall makes with it, each `0.9 ε`
/// off; `3 ε` off none does.
///
/// Mutant: the ray's step from the axis taken for the distance
/// (`Wall::distances` alone), longer by up to the ratio of the semi-axes.
#[test]
fn an_edge_within_the_tolerance_certifies_at_any_aspect() {
    for (a, b) in [
        (1.5, 1.25),
        (3.0, 1.0),
        (1.0, 30.0),
        (1.0, 0.03),
        (1.0, 0.001),
    ] {
        let w = wall::<f64>(a, b);
        let cap = plane(0.0, 0.0, 0.0);
        let rim = |d: f64| {
            let grown = SectionAxes::fixture(a + d, b + d, Tol::witness());
            certified(
                (&cap, &w),
                Curve3::Ellipse(grown.ellipse(&frame())),
                (0.2, 3.0),
                false,
            )
        };
        for d in [0.9 * eps(), -0.9 * eps()] {
            rim(d).unwrap_or_else(|e| panic!("({a}, {b}) a rim {d:e} off: {e}"));
        }
        assert!(rim(3.0 * eps()).is_err(), "({a}, {b}) a rim 3 ε off");
        for i in 0..9 {
            let u = f64::from(i) * TAU / 9.0;
            let (at, n) = (w.eval(u, 0.0), w.normal(u, 0.0));
            let line = |d: f64| Curve3::line(at + n * d, frame().axis_unit());
            // Square to the wall, holding every line off it along `n`.
            let across = Surface::Plane {
                frame: geom::Frame::new(at, frame().axis().cross(n), frame().axis()),
            };
            let ruled = |d| certified((&across, &w), line(d), (0.0, 1.0), false);
            for d in [0.9 * eps(), -0.9 * eps()] {
                ruled(d).unwrap_or_else(|e| panic!("({a}, {b}) at {u}, {d:e} off: {e}"));
                // The wall that touches it along the line.
                let flat = Surface::Plane {
                    frame: geom::Frame::new(at + n * d, n, frame().axis()),
                };
                certified((&flat, &w), line(d), (0.0, 1.0), true)
                    .unwrap_or_else(|e| panic!("({a}, {b}) at {u}, a joint {d:e} off: {e}"));
            }
            assert!(ruled(3.0 * eps()).is_err(), "({a}, {b}) at {u}: 3 ε off");
        }
    }
}

/// **A line that dips inside the wall between two points of it is off it**:
/// the read takes the depth where it is greatest, not at the ends alone.
///
/// Mutant: the deepest place not read, on which both ends say on.
#[test]
fn a_chord_whose_ends_are_on_the_wall_is_off_it() {
    for (a, b) in sections() {
        let w = wall::<f64>(a, b);
        for u in [0.0, 0.9, PI / 2.0] {
            for half in [1e-3, 0.1] {
                let (p, q) = (w.eval(u - half, 0.0), w.eval(u + half, 0.0));
                let long = (q - p).norm();
                let chord = Curve3::line(p, geom::stated_direction((q - p) / long));
                let got = geom_brep::read_incidence(&chord, 0.0, long, &w, band());
                // The section's height over the chord, `(1 - cos half)` of
                // its support.
                let depth = (1.0 - half.cos()) * a.min(b);
                if depth > 20.0 * eps() {
                    assert!(
                        got.is_err(),
                        "({a}, {b}) at {u}, {half}: {depth:e} deep reads on"
                    );
                }
            }
        }
    }
}
