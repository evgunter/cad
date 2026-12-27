//! Review probe: reads cases from `$N4_IN`, writes what the doors answer to
//! `$N4_OUT`, for an oracle outside.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Frame, Line, SpheroidRadii, Surface};
use geom_brep::ScalarLanes;
use geom_brep::curve_face::{MeetingKind, OnSpan, Pose, cross};
use geom_brep::curve_pair::Span;
use geom_brep::intersect::{PlaneSpheroidSection, SectionError, plane_spheroid_section};
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, Tol, Vec3};
use std::fmt::Write as _;

fn v(x: &[f64]) -> Vec3<f64> {
    Vec3::new(x[0], x[1], x[2])
}
fn p(x: &[f64]) -> Point3<f64> {
    Point3::new(x[0], x[1], x[2])
}
fn s3<T: RawEnds>(o: &mut String, x: [T; 3]) {
    for c in x {
        write!(o, " {:e} {:e}", c.lo(), c.hi()).unwrap();
    }
}

fn section<T: ScalarLanes + RawEnds>(plane: &Surface<f64>, egg: &Surface<f64>) -> String {
    let at = |x: f64| T::from_f64(x);
    let (pl, sp) = (plane.fixture_at(Stated(&at)), egg.fixture_at(Stated(&at)));
    let mut o = String::new();
    let (tag, k) = match plane_spheroid_section(&pl, &sp, band()) {
        Ok(PlaneSpheroidSection::Parallel(k)) => ("P", k),
        Ok(PlaneSpheroidSection::Aslant(k)) => ("A", k),
        Ok(PlaneSpheroidSection::TangentPoint(q)) => {
            o.push('T');
            s3(&mut o, [q.x, q.y, q.z]);
            return o;
        }
        Ok(PlaneSpheroidSection::Empty) => return "E".into(),
        Err(SectionError::Escalated(e)) => {
            return format!("U {}", format!("{e:?}").replace(['\n', ' '], "_"));
        }
        Err(e) => return format!("X {}", format!("{e:?}").replace(['\n', ' '], "_")),
    };
    let (f, su, sv, kind) = match &k {
        Curve3::Circle(c) => (c.frame(), c.radius(), c.radius(), "C"),
        Curve3::Ellipse(e) => (e.frame(), e.semi_u(), e.semi_v(), "L"),
        other => panic!("{other:?}"),
    };
    write!(o, "{tag}{kind}").unwrap();
    let (c, u, w) = (f.origin(), f.u_ref(), f.v_ref());
    s3(&mut o, [c.x, c.y, c.z]);
    s3(&mut o, [u.x, u.y, u.z]);
    s3(&mut o, [w.x, w.y, w.z]);
    write!(o, " {:e} {:e} {:e} {:e}", su.lo(), su.hi(), sv.lo(), sv.hi()).unwrap();
    o
}

fn line<T: ScalarLanes + RawEnds>(l: Line<f64>, span: (f64, f64), s: &Surface<f64>) -> String {
    let at = |x: f64| T::from_f64(x);
    let carrier = Curve3::Line(l).fixture_at(Stated(&at));
    let surface = s.fixture_at(Stated(&at));
    let found = match cross(
        &Span::new(&carrier, (at(span.0), at(span.1))),
        &surface,
        band(),
    ) {
        Ok(f) => f,
        Err(e) => return format!("R {}", format!("{e:?}").replace(['\n', ' '], "_")),
    };
    let mut o = match found.pose {
        Pose::Tangent(_) => "T",
        Pose::Apart => "A",
        Pose::Isolated(_) => "I",
        _ => "?",
    }
    .to_string();
    for m in &found.meetings {
        let k = if matches!(m.kind, MeetingKind::Cross) { 'x' } else { 't' };
        let w = if matches!(m.on_span, OnSpan::Inside) { 'i' } else { 'e' };
        match m.place.solved() {
            Some((t, _)) => write!(o, " {k}{w} {:e} {:e}", t.lo(), t.hi()).unwrap(),
            None => write!(o, " {k}{w} nan nan").unwrap(),
        }
    }
    o
}

#[test]
fn n4_io() {
    let Ok(path) = std::env::var("N4_IN") else { return };
    let mut out = String::new();
    for row in std::fs::read_to_string(path).unwrap().lines() {
        let mut w = row.split_whitespace();
        let mode = w.next().unwrap();
        let x: Vec<f64> = w.map(|t| t.parse().unwrap()).collect();
        let f = Frame::new(p(&x[2..]), v(&x[5..]), v(&x[8..]));
        let egg = Surface::Spheroid {
            frame: f,
            radii: SpheroidRadii::fixture(x[0], x[1], Tol::witness()),
        };
        let ax = f.axis();
        write!(out, "{:e} {:e} {:e} ", ax.x, ax.y, ax.z).unwrap();
        let r = std::panic::catch_unwind(|| match mode {
            "S" | "SI" => {
                let pf = Frame::new(p(&x[11..]), v(&x[14..]), v(&x[17..]));
                let n = pf.axis();
                let plane = Surface::Plane { frame: pf };
                let got = if mode == "S" {
                    section::<f64>(&plane, &egg)
                } else {
                    section::<Interval>(&plane, &egg)
                };
                format!("{:e} {:e} {:e} {got}", n.x, n.y, n.z)
            }
            _ => {
                let l = Line {
                    origin: p(&x[11..]),
                    dir: geom::stated_direction(v(&x[14..])),
                };
                let d = l.dir.get();
                if mode == "Q" {
                    let radii = SpheroidRadii::fixture(x[0], x[1], Tol::witness());
                    return format!("{:e} {:e} {:e} {}", d.x, d.y, d.z, rays(l, f, radii));
                }
                let got = if mode == "L" {
                    line::<f64>(l, (x[17], x[18]), &egg)
                } else {
                    line::<Interval>(l, (x[17], x[18]), &egg)
                };
                format!("{:e} {:e} {:e} {got}", d.x, d.y, d.z)
            }
        });
        writeln!(out, "{}", r.unwrap_or_else(|_| "0 0 0 PANIC".into())).unwrap();
    }
    std::fs::write(std::env::var("N4_OUT").unwrap(), out).unwrap();
}

/// The ray's roots as this change reads them, and as the base read them (the
/// image taken in world coordinates, against a sphere about the origin).
fn rays(l: Line<f64>, f: Frame<f64>, radii: SpheroidRadii<f64>) -> String {
    use geom_brep::curve_face::line_quadric::{WallRoots, line_sphere_roots, line_spheroid_roots};
    let say = |r: Result<WallRoots<f64>, geom_core::Indeterminate>, speed: f64| match r {
        Ok(WallRoots::Miss) => "A".to_string(),
        Ok(WallRoots::Tangent) => "T".into(),
        Ok(WallRoots::Two(ts)) => {
            let ts: Vec<String> = ts.into_iter().map(|t| format!("{:e}", t / speed)).collect();
            format!("I {}", ts.join(" "))
        }
        Ok(_) => "?".into(),
        Err(_) => "R".into(),
    };
    let onto = geom::ToSphere::of(f, radii);
    let o = onto.offset(l.origin);
    let world = Line {
        origin: Point3::origin() + o,
        dir: geom_core::UnitVec3::along(onto.vector(l.dir.get())),
    };
    format!(
        "{} ; {}",
        say(line_spheroid_roots(l, (f, radii), band()), 1.0),
        say(line_sphere_roots(world, Point3::origin(), onto.radius(), band()), onto.vector(l.dir.get()).norm())
    )
}

/// A parallel, and a line's crossings, move with what they are read from.
#[test]
fn n4_tangents() {
    use geom_core::Dual64;
    let fixed = |x: f64| Dual64::constant(x);
    let radii = [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)];
    for (a, c) in radii {
        let f = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let egg = Surface::Spheroid {
            frame: f,
            radii: SpheroidRadii::fixture(a, c, Tol::witness()),
        }
        .fixture_at(Stated(&fixed));
        for t in [-0.9, -0.3, 0.0, 0.5, 0.99] {
            let z = Dual64::variable(t * c);
            let plane = Surface::Plane {
                frame: Frame::new(
                    Point3::new(fixed(0.2), fixed(0.1), z),
                    Vec3::new(fixed(0.0), fixed(0.0), fixed(1.0)),
                    Vec3::new(fixed(1.0), fixed(0.0), fixed(0.0)),
                ),
            };
            let Ok(PlaneSpheroidSection::Parallel(Curve3::Circle(k))) =
                plane_spheroid_section(&plane, &egg, band())
            else {
                panic!("({a}, {c}) at {t}");
            };
            let want = -a * t / (c * (1.0 - t * t).sqrt());
            println!("({a}, {c}) at {t}: dr {:e} want {want:e}, dz {:e}", k.radius().deriv, k.frame().origin().z.deriv);
            assert!((k.radius().deriv - want).abs() <= 1e-9 * (1.0 + want.abs()));
            assert!((k.frame().origin().z.deriv - 1.0).abs() < 1e-12);
            // A line across the axis at that height, its roots at ±r.
            let line = Curve3::Line(Line {
                origin: Point3::new(fixed(-3.0 * a), fixed(0.0), z),
                dir: geom_core::UnitVec3::exact_x(),
            });
            let got = cross(&Span::new(&line, (fixed(0.0), fixed(6.0 * a))), &egg, band()).unwrap();
            let ts: Vec<f64> = got.meetings.iter().map(|m| m.place.solved().unwrap().0.deriv).collect();
            println!("   roots move {ts:?}");
            assert!(ts.len() == 2 && (ts[0] + want).abs() <= 1e-9 * (1.0 + want.abs()) && (ts[1] - want).abs() <= 1e-9 * (1.0 + want.abs()));
        }
    }
}
