//! **A cone read from STEP splits along a parabola and a hyperbola**, each
//! half holding its volume, and holding it again where its cut face is
//! moved on (`topo::replace_face_offset`). A parabola's halves read back: the arc is
//! written as the spline it is stored as, and imported on the two faces it
//! parts. *Not yet* a hyperbola's, whose import refuses at the apex pass
//! (`work/importgate/the-singularity-pass-refuses-boundary-carriers-its-meeting-reader-reads.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Band, Point2, Point3, UnitVec3, Vec2, Vec3, WorkAllowance};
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
        let past_at = |at: Point3<f64>| past(|y| at.x + (at.y - y) * phi.cos() / phi.sin());
        let above = past_at(at);
        let on = 0.05;
        let further = past_at(at + normal * on);
        for (side, half, want, moved_want) in [
            ("above", &halves.above, above, further),
            ("below", &halves.below, whole - above, whole - further),
        ] {
            let SplitPart::Body(half) = half else {
                panic!("{name}, {side}: no material");
            };
            let name = format!("{name}, {side}");
            let mut moved = topo::Body::clone(half);
            let (face, along) = moved
                .faces()
                .find_map(|(key, _)| match moved.face_surface(key) {
                    Ok(geom::Surface::Plane { frame, .. }) => {
                        let along = frame.axis().dot(normal);
                        (along.abs() > 1.0 - 1e-9).then_some((key, along.signum()))
                    }
                    _ => None,
                })
                .unwrap();
            topo::replace_face_offset(&mut moved, face, along * on, tol(), WorkAllowance::ONE)
                .unwrap_or_else(|e| {
                    panic!("{name}: {}", e.render(geom_brep::recourse::Reading::Build))
                });
            let moved = topo::test_support::finished("the moved half", moved, tol());
            holds(&format!("{name}, moved on"), &moved, moved_want);
            if comes_back {
                round_trip(&name, half, want);
            } else {
                holds(&name, half, want);
            }
        }
    }
}
