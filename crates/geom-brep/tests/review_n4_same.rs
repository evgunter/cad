//! Review probe: what the plane's sections and a line's crossings of every
//! kind but a spheroid answer, printed whole, to compare two trees.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Frame, Line, Surface};
use geom_brep::curve_face::cross;
use geom_brep::curve_pair::Span;
use geom_core::{NoLane, Point3, Tol, Vec3};
use std::fmt::Write as _;

#[test]
fn n4_same() {
    let Ok(path) = std::env::var("N4_SAME") else { return };
    let mut s = 0x9e37_79b9_7f4a_7c15_u64;
    let mut r = move |lo: f64, hi: f64| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        lo + (hi - lo) * ((s >> 11) as f64 / (1u64 << 53) as f64)
    };
    let tol = Tol::witness();
    let mut o = String::new();
    for _ in 0..4000 {
        let mut v = |k: f64| Vec3::new(r(-k, k), r(-k, k), r(-k, k));
        let (at, axis, across) = (Point3::origin() + v(2.0), v(1.0), v(1.0));
        let frame = Frame::new(at, axis, across.cross(axis));
        let (n, d, side) = (v(1.0).normalize(), v(1.0).normalize(), v(1.0));
        let (big, small) = (r(0.5, 3.0), r(0.05, 0.4));
        let near = [0.0, tol.eps() * r(-15.0, 15.0), r(-1.0, 1.0)][(r(0.0, 3.0)) as usize];
        let sphere = Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(big, tol),
        };
        let cylinder = Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(big, tol),
        };
        let torus = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(big, small, tol),
        };
        let plane = Surface::Plane {
            frame: Frame::new(at + n * (big + near), n, side.cross(n)),
        };
        let along = d.cross(n).normalize();
        let line = Curve3::Line(Line {
            origin: at + n * (big + near) - along * 9.0,
            dir: geom::stated_direction(along),
        });
        for x in [&sphere, &cylinder, &torus] {
            let sec = geom_brep::pair_section(&plane, x, None, None::<NoLane>, band());
            writeln!(o, "{sec:?}").unwrap();
            let got = cross(&Span::new(&line, (0.0, 20.0)), x, band());
            writeln!(o, "{got:?}").unwrap();
        }
    }
    std::fs::write(path, o).unwrap();
}
