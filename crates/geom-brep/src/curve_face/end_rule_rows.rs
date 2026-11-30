//! PROBE (temporary): what the readers do today near a span end.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stderr)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, Vec3};

use super::cross;
use crate::curve_pair::Span;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn plane_z() -> Surface<f64> {
    Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A line starting `s·sin` zero bands above `z = 0`, crossing it `s`
/// zero bands along.
fn dipping(s: f64, sin: f64) -> Curve3<f64> {
    let cos = (1.0 - sin * sin).sqrt();
    Curve3::line(
        Point3::new(0.0, 0.0, s * ZERO * sin),
        geom_core::UnitVec3::squared(Vec3::new(cos, 0.0, -sin)),
    )
}

#[test]
fn probe() {
    for (label, s, sin, from) in [
        ("A end 9.5 off, root 9.5 along", 9.5, 1.0, 0.0),
        ("B end 0.5 off, root 5 along", 5.0, 0.1, 0.0),
        ("C end 3 off, root 3 along", 3.0, 1.0, 0.0),
        ("D end 0.5 off, root 50 along", 50.0, 0.01, 0.0),
        ("E end 1.5 off, root 3 along", 3.0, 0.5, 0.0),
        ("F end 0.9 off, root 0.9 along", 0.9, 1.0, 0.0),
        ("G root 5 PAST the start, start 0.5 off", 5.0, 0.1, 10.0),
        ("H root 3 PAST the start, start 3 off", 3.0, 1.0, 6.0),
        ("I root 50 PAST the start, start .5 off", 50.0, 0.01, 100.0),
    ] {
        let c = dipping(s, sin);
        let span = Span::new(&c, (from * ZERO, 1.0));
        let got = cross(&span, &plane_z(), band());
        let line = match &got {
            Ok(x) => format!(
                "Ok pose={:?} meetings={:?}",
                core::mem::discriminant(&x.pose),
                x.meetings.iter().map(|m| m.on_span).collect::<Vec<_>>()
            ),
            Err(r) => format!(
                "REFUSED found={:?} windows={:?}",
                r.found.iter().map(|m| m.on_span).collect::<Vec<_>>(),
                r.windows
            ),
        };
        eprintln!("{label}: {line}");
        eprintln!("    place_param: {:?}", span.place_param(s * ZERO, band()));
    }
    // A stated root with slack: the end 10.5 off, the root 9.5 along.
    let c = Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
    );
    let span = Span::new(&c, (0.0, 1.0));
    let placed = super::cross::place(&span, &[9.5 * ZERO], &|_| false, band());
    eprintln!(
        "J stated root 9.5 along: meetings={:?} refused={:?}",
        placed.meetings, placed.refused
    );
}
