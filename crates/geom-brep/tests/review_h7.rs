//! Review probes (h7): dumps the section's and the line's readings for an
//! oracle at 50 digits (`review/oracle_*.py`). `RH7_OUT` is the directory
//! written; without it the probes do nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::shared::tol::{band, eps};
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Frame, Line, SpheroidRadii, Surface};
use geom_brep::ScalarLanes;
use geom_brep::curve_face::{Pose, cross};
use geom_brep::curve_pair::Span;
use geom_brep::intersect::{PlaneSpheroidSection, plane_spheroid_section_read};
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, Real, Tol, Vec3};
use std::io::Write;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.u()
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.u() * of.len() as f64) as usize]
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if v.norm() > 0.1 && v.norm() < 1.0 {
                return v.normalize();
            }
        }
    }
}

fn out(name: &str) -> Option<std::io::BufWriter<std::fs::File>> {
    let dir = std::env::var("RH7_OUT").ok()?;
    Some(std::io::BufWriter::new(
        std::fs::File::create(format!("{dir}/{name}")).unwrap(),
    ))
}

fn radii(g: &mut Rng) -> (f64, f64) {
    let size = 10f64.powf(g.r(-3.0, 3.0));
    let ratio = match g.pick(&[0, 1, 2, 3]) {
        0 => 100.0,
        1 => 0.01,
        2 => 1.0 + g.pick(&[-1.0, 1.0]) * 10f64.powf(g.r(-7.0, -0.5)),
        _ => 10f64.powf(g.r(-2.0, 2.0)),
    };
    // The lesser is `size`, held to a metre and more at the ends.
    if ratio >= 1.0 {
        (size, size * ratio)
    } else {
        (size / ratio, size)
    }
}

fn frame(g: &mut Rng) -> Frame<f64> {
    let far = g.pick(&[0.0, 1.0, 100.0]);
    let axis = if g.u() < 0.2 { Vec3::unit_z() } else { g.unit() };
    let across = axis.cross(g.unit()).normalize();
    Frame::new(Point3::origin() + g.unit() * far, axis, across)
}

fn p3(p: Point3<f64>) -> String {
    format!("{:?} {:?} {:?}", p.x, p.y, p.z)
}
fn v3(p: Vec3<f64>) -> String {
    format!("{:?} {:?} {:?}", p.x, p.y, p.z)
}

#[test]
fn dump_sections() {
    let Some(mut w) = out("sections.txt") else { return };
    let mut g = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..6000 {
        let (a, c) = radii(&mut g);
        let f = frame(&mut g);
        let ball = Surface::Spheroid {
            frame: f,
            radii: SpheroidRadii::fixture(a, c, Tol::witness()),
        };
        let part = match g.pick(&[0, 1, 2]) {
            0 => 0.0,
            1 => g.r(-1.0, 1.0),
            _ => g.pick(&[-1.0, 1.0]) * (1.0 - 10f64.powf(g.r(-6.0, -1.0))),
        };
        let reach = a * (1.0 - part * part).sqrt();
        let tilt: f64 = match g.pick(&[0, 1, 2, 3]) {
            0 => 0.0,
            1 => (10f64.powf(g.r(-1.5, 4.0)) * eps() / reach).min(1.5),
            2 => FRAC_PI_2 - g.pick(&[0.0, 1e-9, 1e-4]),
            _ => g.r(0.0, PI),
        };
        let flip = g.pick(&[1.0, -1.0]);
        let n = (f.axis() * tilt.cos() + f.u_ref() * tilt.sin()).normalize() * flip;
        let h = (a * tilt.sin()).hypot(c * tilt.cos());
        let d = if g.u() < 0.5 {
            h * part
        } else {
            g.pick(&[1.0, -1.0]) * (h - g.r(-20.0, 20.0) * eps())
        };
        let level = n.cross(g.unit()).normalize();
        let cut = Surface::Plane {
            frame: Frame::new(f.origin() + n * d + level * g.pick(&[0.0, 0.3, 10.0]), n, level),
        };
        let Surface::Plane { frame: pf } = cut else { unreachable!() };
        let head = format!(
            "{a:?} {c:?} {} {} {} {}",
            p3(f.origin()),
            v3(f.axis()),
            p3(pf.origin()),
            v3(pf.axis())
        );
        let tail = match plane_spheroid_section_read(&cut, &ball, band()) {
            Err(e) => format!("Err {}", format!("{e:?}").replace(' ', "").chars().take(60).collect::<String>()),
            Ok((s, (_, gap))) => {
                let pts = |k: &Curve3<f64>| {
                    (0..8).map(|i| p3(k.eval(TAU * f64::from(i) / 8.0))).collect::<Vec<_>>().join(" ")
                };
                let kind = |k: &Curve3<f64>| match k {
                    Curve3::Circle(_) => "C",
                    Curve3::Ellipse(_) => "E",
                    _ => "?",
                };
                let m = format!("{:?}", gap.sign);
                match &s {
                    PlaneSpheroidSection::Parallel(k) => format!("Par {m} {} {}", kind(k), pts(k)),
                    PlaneSpheroidSection::Aslant(k) => format!("Asl {m} {} {}", kind(k), pts(k)),
                    PlaneSpheroidSection::TangentPoint(p) => format!("Tan {m} P {}", p3(*p)),
                    PlaneSpheroidSection::Empty => format!("Emp {m}"),
                }
            }
        };
        writeln!(w, "{head} {tail}").unwrap();
    }
}

fn read<T: ScalarLanes + RawEnds>(line: Line<f64>, span: (f64, f64), s: &Surface<f64>) -> String {
    let at = |x: f64| T::from_f64(x);
    let carrier = Curve3::Line(line).fixture_at(Stated(&at));
    let surface = s.fixture_at(Stated(&at));
    let found = match cross(&Span::new(&carrier, (at(span.0), at(span.1))), &surface, band()) {
        Ok(f) => f,
        Err(e) => {
            return format!(
                "Ref {}",
                format!("{e:?}").replace(' ', "").chars().take(160).collect::<String>()
            );
        }
    };
    let tangent = if matches!(found.pose, Pose::Tangent(_)) { "T" } else { "X" };
    let ms: Vec<String> = found
        .meetings
        .iter()
        .map(|m| match m.place.solved() {
            Some(t) => format!("{:?} {:?} {}", t.0.lo(), t.0.hi(), format!("{:?}", m.on_span).chars().take(3).collect::<String>()),
            None => "nan nan -".into(),
        })
        .collect();
    format!("{tangent} {} {}", ms.len(), ms.join(" "))
}

#[test]
fn dump_lines() {
    let Some(mut w) = out("lines.txt") else { return };
    let mut g = Rng(0xD1B5_4A32_D192_ED03);
    for i in 0..12000 {
        let (a, c) = radii(&mut g);
        let f = frame(&mut g);
        let s = Surface::Spheroid {
            frame: f,
            radii: SpheroidRadii::fixture(a, c, Tol::witness()),
        };
        let v = match g.pick(&[0, 1, 2, 3]) {
            0 => g.r(-FRAC_PI_2, FRAC_PI_2),
            1 => FRAC_PI_2 - 10f64.powf(g.r(-5.0, 0.0)),
            2 => 10f64.powf(g.r(-5.0, 0.0)) - 1e-5,
            // The point where the curve turns fastest on the way to the pole or the equator.
            _ => (a / c).atan(),
        };
        let u = g.r(0.0, TAU);
        let (p, n) = (s.eval(u, v), s.normal(u, v));
        let east = f.axis().cross(n).normalize();
        let head = g.pick(&[0.0, FRAC_PI_2, 0.3, 1.1]);
        let way = east * f64::cos(head) + n.cross(east) * f64::sin(head);
        let k = if i % 4 == 3 {
            // Deep, up to past the centre.
            -g.r(0.0, 2.0) * (p - f.origin()).dot(n) / eps()
        } else {
            g.r(-20.0, 20.0)
        };
        let back = if g.u() < 0.7 {
            3.0 * a.max(c)
        } else {
            a.min(c) * 10f64.powf(g.r(-2.0, 1.0))
        };
        let line = Line {
            origin: p + n * (k * eps()) - way * back,
            dir: geom::stated_direction(way),
        };
        let span = (0.0, 2.2 * back);
        let boxed = if i % 8 == 0 { read::<Interval>(line, span, &s) } else { "-".into() };
        writeln!(
            w,
            "{a:?} {c:?} {} {} {} {} {:?} {k:?} | {} | {boxed}",
            p3(f.origin()),
            v3(f.axis()),
            p3(line.origin),
            v3(line.dir.get()),
            span.1,
            read::<f64>(line, span, &s),
        )
        .unwrap();
    }
}

fn wide(x: f64, w: f64) -> Interval {
    Interval::from_bounds(x - w, x + w)
}

/// Boxes with a width: the box's verdict is every member's, and its carrier
/// and roots hold every member's.
#[test]
fn a_box_answers_for_every_member() {
    if std::env::var("RH7_OUT").is_err() {
        return;
    }
    let mut g = Rng(0xABCD_EF01_2345_6789);
    let (mut read_, mut refused, mut lines, mut lref) = (0, 0, 0, 0);
    let mut classes = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..4000 {
        let (a, c) = radii(&mut g);
        let f = frame(&mut g);
        let small = a.min(c);
        let w = small * 10f64.powf(g.r(-9.0, -2.0));
        let square = g.u() < 0.4;
        let tilt = if square { 0.0 } else { g.r(0.0, PI) };
        let n = (f.axis() * tilt.cos() + f.u_ref() * tilt.sin()).normalize();
        let h = (a * tilt.sin()).hypot(c * tilt.cos());
        let d = h * g.r(-1.02, 1.02);
        let level = n.cross(g.unit()).normalize();
        let foot = f.origin() + n * d;
        let k = |x: f64| Interval::from_f64(x);
        let kv = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let kp = |v: Point3<f64>| Point3::new(k(v.x), k(v.y), k(v.z));
        let bf = Frame::new(kp(f.origin()), kv(f.axis()), kv(f.u_ref()));
        let ball = Surface::Spheroid {
            frame: bf,
            radii: SpheroidRadii::fixture(wide(a, w), wide(c, w), Tol::witness()),
        };
        let slide = kv(n) * wide(0.0, w);
        let cut = Surface::Plane {
            frame: Frame::new(kp(foot) + slide, kv(n), kv(level)),
        };
        let got = plane_spheroid_section_read(&cut, &ball, band());
        let members: Vec<_> = (0..12)
            .map(|i| {
                let e = |g: &mut Rng| if i < 8 { g.pick(&[-1.0, 1.0]) } else { g.r(-1.0, 1.0) };
                let (da, dc, dd) = (e(&mut g) * w, e(&mut g) * w, e(&mut g) * w);
                (a + da, c + dc, dd)
            })
            .collect();
        match got {
            Err(_) => refused += 1,
            Ok((section, _)) => {
                read_ += 1;
                for &(ma, mc, md) in &members {
                    let ms = Surface::Spheroid {
                        frame: f,
                        radii: SpheroidRadii::fixture(ma, mc, Tol::witness()),
                    };
                    let mp = Surface::Plane {
                        frame: Frame::new(foot + n * md, n, level),
                    };
                    let m = plane_spheroid_section_read(&mp, &ms, band()).map(|x| x.0);
                    let (bk, mk) = match (&section, &m) {
                        (PlaneSpheroidSection::Parallel(b), Ok(PlaneSpheroidSection::Parallel(m)))
                        | (PlaneSpheroidSection::Aslant(b), Ok(PlaneSpheroidSection::Aslant(m))) => (b, m),
                        (PlaneSpheroidSection::Empty, Ok(PlaneSpheroidSection::Empty))
                        | (PlaneSpheroidSection::TangentPoint(_), Ok(PlaneSpheroidSection::TangentPoint(_))) => {
                            *classes.entry("other".into()).or_default() += 1;
                            continue;
                        }
                        other => panic!("({a},{c}) w {w} tilt {tilt} d {d}: {other:?}"),
                    };
                    *classes.entry(if matches!(section, PlaneSpheroidSection::Parallel(_)) { "par" } else { "asl" }.into()).or_default() += 1;
                    for i in 0..6 {
                        let t = TAU * f64::from(i) / 6.0;
                        let (p, q) = (mk.eval(t), bk.eval(Interval::from_f64(t)));
                        let slack = 1e-14 * (a.max(c) + 100.0);
                        for (x, y) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                            assert!(y.lo() - slack <= x && x <= y.hi() + slack, "({a},{c}) w {w} tilt {tilt} d {d} t {t}: {x} not in {y:?}");
                        }
                    }
                }
            }
        }
        // A line, its origin slid across it.
        let (u, v) = (g.r(0.0, TAU), g.r(-1.5, 1.5));
        let s0 = Surface::Spheroid { frame: f, radii: SpheroidRadii::fixture(a, c, Tol::witness()) };
        let (p, nn) = (s0.eval(u, v), s0.normal(u, v));
        let way = nn.cross(g.unit()).normalize();
        let deep = -small * 10f64.powf(g.r(-6.0, 0.0)) * g.pick(&[1.0, 1.0, -1.0]);
        let back = 3.0 * a.max(c);
        let o = p + nn * deep - way * back;
        let dir = geom::stated_direction(way);
        let bl = Curve3::Line(Line { origin: kp(o) + kv(nn) * wide(0.0, w), dir: geom_core::UnitVec3::along(kv(way)) });
        let span = (0.0, 2.2 * back);
        match cross(&Span::new(&bl, (k(span.0), k(span.1))), &ball, band()) {
            Err(_) => lref += 1,
            Ok(found) => {
                lines += 1;
                for &(ma, mc, md) in &members {
                    let ms = Surface::Spheroid { frame: f, radii: SpheroidRadii::fixture(ma, mc, Tol::witness()) };
                    let ml = Curve3::Line(Line { origin: o + nn * md, dir });
                    let m = cross(&Span::new(&ml, span), &ms, band()).unwrap_or_else(|e| panic!("member refuses: {e:?}"));
                    assert_eq!(m.meetings.len(), found.meetings.len(), "({a},{c}) w {w} deep {deep}");
                    assert_eq!(matches!(m.pose, Pose::Tangent(_)), matches!(found.pose, Pose::Tangent(_)));
                    for (x, y) in m.meetings.iter().zip(&found.meetings) {
                        if matches!(m.pose, Pose::Tangent(_)) { continue; }
                        let (x, y) = (x.place.solved().unwrap().0, y.place.solved().unwrap().0);
                        assert!(y.lo() - 1e-13 * back <= x && x <= y.hi() + 1e-13 * back, "({a},{c}) w {w} deep {deep}: {x} not in {y:?}");
                    }
                }
            }
        }
    }
    println!("sections {read_} read, {refused} refused; lines {lines} read, {lref} refused; {classes:?}");
}

/// A touch's arc and reach: the points at their ends, for the oracle to
/// measure. `Touch` says that they hold every parameter within `ε` and `Kε`.
#[test]
fn dump_touches() {
    let Some(mut w) = out("touches.txt") else { return };
    let mut g = Rng(0x5555_1234_9876_0F0F);
    for i in 0..6000 {
        let (a, c) = if i % 2 == 0 {
            radii(&mut g)
        } else {
            // Thin: the least radius of curvature some `ε`.
            let least = (g.r(1.0, 40.0) * eps()).sqrt();
            g.pick(&[(1.0, least), (least, 1.0)])
        };
        let f = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let s = Surface::Spheroid { frame: f, radii: SpheroidRadii::fixture(a, c, Tol::witness()) };
        let v = match g.pick(&[0, 1, 2]) {
            0 => g.pick(&[0.0, FRAC_PI_2 - 1e-6]),
            1 => (a / c).atan(),
            _ => g.r(-1.5, 1.5),
        };
        let u = g.r(0.0, TAU);
        let (p, n) = (s.eval(u, v), s.normal(u, v));
        let east = f.axis().cross(n).normalize();
        let head = g.pick(&[0.0, FRAC_PI_2, 0.7]);
        let way = east * f64::cos(head) + n.cross(east) * f64::sin(head);
        let off = g.r(-1.0, 10.0) * eps();
        let back = 3.0 * a.max(c);
        let line = Line { origin: p + n * off - way * back, dir: geom::stated_direction(way) };
        let k = Curve3::Line(line);
        let ends = match cross(&Span::new(&k, (0.0, 2.2 * back)), &s, band()) {
            Ok(found) => match found.pose {
                Pose::Tangent(t) => vec![("arc", t.arc), ("reach", t.reach)],
                _ => continue,
            },
            Err(e) => e.windows.iter().map(|w| ("window", w.window)).collect(),
        };
        for (what, (lo, hi)) in ends {
            writeln!(w, "{what} {a:?} {c:?} {:?} {} {}", off / eps(), p3(k.eval(lo)), p3(k.eval(hi))).unwrap();
        }
    }
}
