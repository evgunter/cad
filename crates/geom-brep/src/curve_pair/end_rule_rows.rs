//! PROBE (temporary): what the curve-pair readers do today near a span end.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stderr)]

use geom::Curve3;
use geom_core::{Band, Point3, Vec3};

use super::{Span, meet};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn line(origin: Point3<f64>, dir: Vec3<f64>) -> Curve3<f64> {
    Curve3::line(origin, geom_core::UnitVec3::squared(dir))
}

#[test]
fn probe() {
    let a = line(Point3::origin(), Vec3::unit_x());
    for (label, s, sin, from, to) in [
        ("A end 9.5 off, root 9.5 along", 9.5, 1.0, 0.0, 1.0),
        ("B end 0.5 off, root 5 along", 5.0, 0.1, 0.0, 1.0),
        ("C end 3 off, root 3 along", 3.0, 1.0, 0.0, 1.0),
        ("D end 0.5 off, root 50 along", 50.0, 0.01, 0.0, 1.0),
        ("E end 1.5 off, root 3 along", 3.0, 0.5, 0.0, 1.0),
        ("F end 0.9 off, root 0.9 along", 0.9, 1.0, 0.0, 1.0),
        ("G root 5 PAST the start, start 0.5 off", 5.0, 0.1, 10.0 * ZERO, 1.0),
        ("I root 50 PAST the start, start .5 off", 50.0, 0.01, 100.0 * ZERO, 1.0),
        ("K start 10.5 off, stop 9.5 along 1 off", 10.5, 1.0, 0.0, 9.5 * ZERO),
    ] {
        let cos = f64::sqrt(1.0 - sin * sin);
        // B crosses A's carrier `s` zero bands along it, at `sin`.
        let b = line(Point3::new(s * ZERO, 0.0, 0.0), Vec3::new(cos, sin, 0.0));
        let (sa, sb) = (Span::new(&a, (from, to)), Span::new(&b, (-1.0, 1.0)));
        let got = meet(&sa, &sb, band());
        let text = match &got {
            Ok(m) => format!(
                "Ok shared={:?} points={:?}",
                m.shared,
                m.points.iter().map(|p| (p.on_a, p.on_b)).collect::<Vec<_>>()
            ),
            Err(e) => format!("REFUSED {e:?}"),
        };
        eprintln!("{label}: {text}");
        let flipped = meet(&sb, &sa, band());
        let text = match &flipped {
            Ok(m) => format!(
                "Ok points={:?}",
                m.points.iter().map(|p| (p.on_a, p.on_b)).collect::<Vec<_>>()
            ),
            Err(e) => format!("REFUSED {e:?}"),
        };
        eprintln!("    flipped: {text}");
        eprintln!("    place_param(root): {:?}", sa.place_param(s * ZERO, band()));
    }
}
