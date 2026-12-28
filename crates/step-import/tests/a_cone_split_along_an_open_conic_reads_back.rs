//! **A cone read from STEP splits along a parabola and a hyperbola**, each
//! half holding its volume. A parabola's halves read back: the arc is
//! written as the spline it is stored as, and imported on the two faces it
//! parts. *Not yet* a hyperbola's, whose import refuses at the apex pass
//! (`work/importgate/the-singularity-pass-refuses-boundary-carriers-its-meeting-reader-reads.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Band, Point2, Point3, UnitVec3, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::splitting::{SplitPart, SplitPlane, split};

use crate::a_bent_pipe_round_trips::{holds, round_trip, tol};

/// The volume past `x = d(y)` of the frustum whose radius is `(1 + y)/2`
/// over `y ∈ [0, 1]`, slice by slice.
fn past(d: impl Fn(f64) -> f64) -> f64 {
    let slice = |y: f64| {
        let r = 0.5 + y / 2.0;
        let t = (d(y) / r).clamp(-1.0, 1.0);
        r * r * (t.acos() - t * (1.0 - t * t).sqrt())
    };
    let n = 200_000;
    let h = 1.0 / f64::from(n);
    (0..n)
        .map(|k| f64::from(k) * h)
        .map(|y| h / 6.0 * (slice(y) + 4.0 * slice(y + h / 2.0) + slice(y + h)))
        .sum()
}

#[test]
fn a_read_cone_splits_along_an_open_conic() {
    let corners = [(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let outline = ProfileLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)));
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let frustum = revolve(&profile, axis, Revolution::Full, tol())
        .unwrap()
        .body;
    let whole = 7.0 * PI / 12.0;
    let read = round_trip("the frustum", &frustum, whole);
    for (name, at, phi, comes_back) in [
        (
            "parabola",
            Point3::new(0.0, 0.5, 0.0),
            FRAC_PI_2 - 0.5f64.atan(),
            true,
        ),
        ("hyperbola", Point3::new(0.3, 0.0, 0.0), FRAC_PI_2, false),
    ] {
        let normal = Vec3::new(phi.sin(), phi.cos(), 0.0);
        let band = Band::linear(tol()).unwrap();
        let cut = SplitPlane {
            origin: at,
            normal: UnitVec3::new(normal, topo::PoseQueryRead::UnitNorm, band).unwrap(),
        };
        let halves = split(&read, &cut, tol()).unwrap_or_else(|e| {
            panic!("{name}: {}", e.render(geom_brep::recourse::Reading::Build))
        });
        let above = past(|y| at.x + (at.y - y) * phi.cos() / phi.sin());
        for (side, half, want) in [
            ("above", &halves.above, above),
            ("below", &halves.below, whole - above),
        ] {
            let SplitPart::Body(half) = half else {
                panic!("{name}, {side}: no material");
            };
            let name = format!("{name}, {side}");
            if comes_back {
                round_trip(&name, half, want);
            } else {
                holds(&name, half, want);
            }
        }
    }
}
