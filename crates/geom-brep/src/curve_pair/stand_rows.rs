//! **A leg read across the plane of an edge off its torus**
//! ([`super::on_surface::OnSurface::meet`], "An edge off its surface"):
//! what the meeting's reach holds, against the edge's own crossing of the
//! leg.
//!
//! The truth is the edge's foot on the torus, read in the torus's chart:
//! a parallel leg at the minor angle `v` meets it where the edge's own
//! point has that minor angle, the root of a function of the edge's
//! parameter alone, bisected.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::on_surface::{Charted, MeetRefusal, Met, OnSurface, SurfaceCurve};
use crate::SurfaceKey;
use core::f64::consts::{PI, TAU};
use geom::Curve3;
use geom_core::{Band, Interval, Point2, Point3, Real, Vec3};

const ROW: &str = "test_stand_section";
const BIG: f64 = 2.0;
const SMALL: f64 = 0.5;
/// How far the edges stand off the torus, at most.
const STAND: f64 = 0.9e-9;

fn band() -> Band {
    Band::new(0.5e-9, 1e-9).unwrap()
}

fn key() -> SurfaceKey {
    slotmap::SlotMap::<SurfaceKey, ()>::with_key().insert(())
}

fn torus(minor: f64) -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(BIG, minor, geom_core::Tol::witness()),
    }
}

/// The minor angle of `p` about the core circle.
fn minor_angle(p: Point3<f64>) -> f64 {
    p.z.atan2(p.x.hypot(p.y) - BIG)
}

/// Where `edge` over a whole turn has the minor angle `v`: its points,
/// one per sign change of a fine scan, bisected.
fn crossings(edge: &Curve3<f64>, v: f64) -> Vec<Point3<f64>> {
    let gap = |t: f64| {
        let d = minor_angle(edge.eval(t)) - v;
        d - TAU * (d / TAU).round()
    };
    let n = 20_000;
    let at = |i: i32| f64::from(i) * TAU / f64::from(n) - PI + 1e-5;
    (0..n)
        .filter_map(|i| {
            let (mut lo, mut hi) = (at(i), at(i + 1));
            let below = gap(lo) < 0.0;
            if (gap(hi) < 0.0) == below || gap(lo).abs() > 1.0 {
                return None;
            }
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if (gap(mid) < 0.0) == below {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            Some(edge.eval(0.5 * (lo + hi)))
        })
        .collect()
}

/// A Villarceau circle of the torus `(BIG, SMALL)`: its centre, axis and
/// seam.
fn villarceau() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let (sin, cos) = (SMALL / BIG, (1.0 - (SMALL / BIG).powi(2)).sqrt());
    (
        Point3::new(0.0, SMALL, 0.0),
        Vec3::new(-sin, 0.0, cos),
        Vec3::new(cos, 0.0, sin),
    )
}

/// **Every meeting's reach holds the edge's own crossing, and none is
/// missed**: parallel legs of the torus `(2, 0.5 ± δ)` against a
/// Villarceau circle of `(2, 0.5)`, the ellipse `δ` off that circle
/// either way, and a spiric oval near the inner equator, at minor angles
/// all round the tube and `1e-4` to `1e-9` from where the leg touches the
/// edge's plane. A reading that answers has as many meetings as the edge
/// has crossings, each crossing within its own meeting's reach, at `f64`
/// and at `Interval`; most legs answer.
///
/// Mutants: the reach as the stand without the angle; as none; an
/// ellipse read as the whole of its plane's section.
#[test]
fn a_meetings_reach_holds_the_edges_own_crossing() {
    let (centre, axis, seam) = villarceau();
    let size = geom_core::Size::fixture;
    let ellipse =
        |by: f64| Curve3::ellipse(centre, axis, size(BIG + by), size(BIG - by), seam).unwrap();
    let oval = Curve3::spiric(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
        geom::RingTorus::fixture(BIG, SMALL, geom_core::Tol::witness()),
        1.49,
        Band::new(1e-9, 1e-8).unwrap(),
    )
    .unwrap();
    // The Villarceau circle's plane, through the centre at the sine
    // `r/R`, touches the parallel at the tube angle with `ρ·sin = r·|sin v|·cos`.
    let touch = (-SMALL / BIG).acos();
    let circle = Curve3::circle(centre, axis, size(BIG), seam);
    for (name, edge, moved) in [
        ("circle", circle.clone(), STAND),
        ("circle", circle, -STAND),
        ("ellipse", ellipse(STAND), 0.0),
        ("ellipse", ellipse(-STAND), 0.0),
        ("spiric", oval.clone(), STAND),
        ("spiric", oval, -STAND),
    ] {
        let mut vs: Vec<f64> = (0..24)
            .map(|i| 0.07 - PI + f64::from(i) * TAU / 24.0)
            .collect();
        for c in [touch, -touch] {
            for d in [1e-4, 1e-5, 1e-6, 1e-7, 1e-9] {
                vs.extend([c - d, c + d]);
            }
        }
        let surface = torus(SMALL + moved);
        let twin = surface.fixture_at(geom_core::lift::Embed);
        let lifted = edge.fixture_at(geom_core::lift::Embed);
        let (mut answered, asked) = (0, vs.len());
        for v in vs {
            let true_at = crossings(&edge, v);
            let at = Point2::new(0.3, v);
            let leg = SurfaceCurve::parallel(&Charted::record(key(), &surface), at, true).unwrap();
            let got = OnSurface::edge(key(), &edge, (-PI, PI)).meet(
                &leg,
                || ((0.0, TAU), true),
                ROW,
                band(),
            );
            let i = Interval::from_f64;
            let leg =
                SurfaceCurve::parallel(&Charted::record(key(), &twin), at.map(i), true).unwrap();
            let enclosed = OnSurface::edge(key(), &lifted, (i(-PI), i(PI))).meet(
                &leg,
                || ((i(0.0), Interval::tau()), true),
                ROW,
                band(),
            );
            for (scalar, met) in [("f64", held(got)), ("Interval", held(enclosed))] {
                let Some(met) = met else { continue };
                let what = format!("{name} moved {moved:e}, {scalar}, v {v}");
                answered += usize::from(scalar == "f64");
                assert_eq!(met.len(), true_at.len(), "{what}: {met:?}, {true_at:?}");
                for x in &true_at {
                    assert!(
                        met.iter()
                            .any(|(y, reach)| (*y - *x).norm() <= reach + STAND + 1e-12),
                        "{what}: {x:?} in no reach of {met:?}"
                    );
                }
            }
        }
        assert!(2 * answered > asked, "{name}: {answered} of {asked}");
    }
}

/// The meetings' points and reaches of a reading that answers, `None`
/// where it refuses.
fn held<T: Real<Value = V>, V: Real + geom_core::Bounds>(
    got: Result<Met<T>, MeetRefusal<T>>,
) -> Option<Vec<(Point3<f64>, f64)>> {
    let Ok(Met::Meets(met)) = got else {
        return None;
    };
    met.iter()
        .map(|m| {
            let (y, reach) = m.at.into_parts();
            m.sided
                .then(|| (y.map(|c| c.hi()), reach.map_or(0.0, |r| r.hi())))
        })
        .collect()
}
