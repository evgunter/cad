//! Review probe (h7): what the doors answer of every other kind, whole, for
//! a comparison with the base commit's. `RH7_SAME` names the file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use core::f64::consts::TAU;
use geom::{Curve3, Frame, Line, Radius, Surface};
use geom_brep::curve_face::cross;
use geom_brep::curve_pair::Span;
use geom_core::lift::Stated;
use geom_core::{Interval, Point3, Real, Tol, Vec3};
use std::io::Write;

#[test]
fn dump_other_kinds() {
    let Ok(name) = std::env::var("RH7_SAME") else { return };
    let mut w = std::io::BufWriter::new(std::fs::File::create(name).unwrap());
    let mut s = 0x1357_9BDF_0246_8ACEu64;
    let mut u = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..4000 {
        let mut unit = || {
            Vec3::new(u() - 0.5, u() - 0.5, u() - 0.5 + 1e-3).normalize()
        };
        let axis = unit();
        let f = Frame::new(Point3::origin() + unit() * 2.0, axis, axis.cross(unit()).normalize());
        let r = 10f64.powf(3.0 * u() - 1.5);
        let k = (u() * 40.0 - 20.0) * eps();
        let deep = if u() < 0.5 { k } else { -r * u() };
        let around = u() * TAU;
        let surfaces: Vec<Surface<f64>> = vec![
            Surface::Plane { frame: f },
            Surface::Sphere { frame: f, radius: Radius::fixture(r, Tol::witness()) },
            Surface::Cylinder { frame: f, radius: Radius::fixture(r, Tol::witness()) },
            Surface::Torus { frame: f, ring: geom::RingTorus::fixture(2.0 * r, 0.5 * r, Tol::witness()) },
        ];
        let v = 2.0 * u() - 1.0;
        let t = f.u_ref() * (u() - 0.5) + f.axis() * (u() - 0.5) + f.v_ref() * (u() - 0.5);
        for s in &surfaces {
            let (p, n) = (s.eval(around, v), s.normal(around, v));
            let way = (t - n * t.dot(n)).normalize();
            let line = Line { origin: p + n * deep - way * r, dir: geom::stated_direction(way) };
            let at = |x: f64| Interval::from_f64(x);
            let c = Curve3::Line(line);
            let read = cross(&Span::new(&c, (0.0, 9.0 * r)), s, band());
            writeln!(w, "{read:?}").unwrap();
            let (cb, sb) = (c.fixture_at(Stated(&at)), s.fixture_at(Stated(&at)));
            let read = cross(&Span::new(&cb, (at(0.0), at(9.0 * r))), &sb, band());
            writeln!(w, "{read:?}").unwrap();
            let cut = Surface::Plane { frame: Frame::new(p + n * deep, n, way) };
            let read = geom_brep::pair_section(&cut, s, None, None::<geom_core::NoLane>, band());
            writeln!(w, "{read:?}").unwrap();
        }
    }
}
