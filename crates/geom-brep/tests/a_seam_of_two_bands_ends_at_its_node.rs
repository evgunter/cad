//! **The seam of two rolled bands is certified up to its node** (C2's node
//! end at a torus): two bands of one radius `r` along two rims of one
//! plane face, a cylinder along a line and a torus along an arc, or two
//! tori, touch where their trims cross on the face, and the section
//! crosses itself there. A carrier fitted through the seam's own closed
//! form, starting at that point, certifies; the same surfaces read along
//! anything that is not one arc from the node refuse.
//!
//! The points are the oracle: at the ball's angle `θ` from the face both
//! bands stand `w = r·sin θ` out from their spines at the depth
//! `r(1 − cos θ)`, so the seam is where the two offset spines cross.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/ssi/",
    "crates/geom-brep/tests/shared/"
];

use core::f64::consts::FRAC_PI_2;

use crate::shared::tol::band;
use geom::{NurbsCurve3, Surface};
use geom_brep::{AnalyticRung3Refusal, analytic_rung3};
use geom_core::{Interval, Point3, Real as _, Tol, Vec3};

/// The seam's frame: the face's plane directions, its outward normal and
/// the arc's centre at the spines' height.
#[derive(Clone, Copy)]
struct Place {
    c: Point3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    n: Vec3<f64>,
}

impl Place {
    fn flat() -> Self {
        Self {
            c: Point3::origin(),
            u: Vec3::unit_x(),
            v: Vec3::unit_y(),
            n: Vec3::unit_z(),
        }
    }

    fn turned() -> Self {
        let n = Vec3::new(1.0, -2.0, 0.5).normalize();
        let (u, v) = n.orthonormal_basis();
        Self {
            c: Point3::new(3.0, -0.2, 0.7),
            u,
            v,
            n,
        }
    }

    fn at(self, x: f64, y: f64, z: f64) -> Point3<f64> {
        self.c + self.u * x + self.v * y + self.n * z
    }
}

/// The other rim: the line `y = −h`, material above it, or the arc of
/// radius `r2` about `(d, 0)`.
#[derive(Clone, Copy, Debug)]
enum Rim {
    Line { h: f64 },
    Arc { d: f64, r2: f64 },
}

/// A pair of bands and their seam: the arc rim of radius `big` about the
/// frame's centre and `rim`, rounded at `r`.
#[derive(Clone, Copy)]
struct Seam {
    place: Place,
    big: f64,
    r: f64,
    rim: Rim,
}

impl Seam {
    fn bands(&self) -> [Surface<f64>; 2] {
        let Self { place, big, r, rim } = *self;
        let ring = |c, major| Surface::Torus {
            frame: geom::Frame::new(c, place.n, place.u),
            ring: geom::RingTorus::fixture(major, r, Tol::witness()),
        };
        let other = match rim {
            Rim::Line { h } => Surface::Cylinder {
                frame: geom::Frame::new(place.at(0.0, r - h, 0.0), place.u, place.v),
                radius: geom::Radius::fixture(r, Tol::witness()),
            },
            Rim::Arc { d, r2 } => ring(place.at(d, 0.0, 0.0), r2 - r),
        };
        [ring(place.c, big - r), other]
    }

    /// The seam's point at the ball's angle `θ`, run on through the node
    /// where `θ < 0`.
    fn point(&self, theta: f64) -> Point3<f64> {
        let Self { place, big, r, rim } = *self;
        let w = r * theta.sin();
        let rho = big - r + w;
        let (x, y) = match rim {
            Rim::Line { h } => {
                let y = r - h - w;
                (((rho - y) * (rho + y)).sqrt(), y)
            }
            Rim::Arc { d, r2 } => {
                let rho2 = r2 - r + w;
                let x = (rho * rho - rho2 * rho2 + d * d) / (2.0 * d);
                (x, ((rho - x) * (rho + x)).sqrt())
            }
        };
        place.at(x, y, r * theta.cos())
    }

    /// The seam over `θ ∈ [lo, hi]`, fitted and graded toward `lo`. The
    /// points crowd toward `lo`, where a seam whose bands nearly come apart
    /// bends within a short stretch.
    fn carrier(&self, lo: f64, hi: f64) -> NurbsCurve3<f64> {
        fitted(
            |t| self.point(lo + (hi - lo) * t * (4.0 * t + 1.0) / 5.0),
            &grades(),
        )
    }

    fn certify(&self, c: &NurbsCurve3<f64>) -> Result<(), AnalyticRung3Refusal> {
        let [a, b] = self.bands();
        let there = analytic_rung3(c, c.domain(), &a, &b, band());
        let back = analytic_rung3(c, c.domain(), &b, &a, band());
        assert_eq!(there.is_ok(), back.is_ok(), "{there:?} against {back:?}");
        there
    }
}

/// Knots halving toward the start.
fn grades() -> Vec<f64> {
    (1..60).map(|k| 0.75_f64.powi(k)).rev().collect()
}

fn fitted(at: impl Fn(f64) -> Point3<f64>, add: &[f64]) -> NurbsCurve3<f64> {
    const POINTS: u32 = 192;
    let params: Vec<f64> = (0..POINTS)
        .map(|i| f64::from(i) / f64::from(POINTS - 1))
        .collect();
    let points: Vec<_> = params.iter().map(|&t| at(t)).collect();
    NurbsCurve3::interpolate_with_params(&points, 5, &params)
        .unwrap()
        .refine_knots(add)
        .unwrap()
}

fn seams() -> Vec<(&'static str, Seam)> {
    let mut out = Vec::new();
    for place in [Place::flat(), Place::turned()] {
        for (what, big, r, rim) in [
            ("half disc", 1.0, 0.1, Rim::Line { h: 0.0 }),
            ("half disc, a big ball", 1.0, 0.4, Rim::Line { h: 0.0 }),
            ("less than half", 1.0, 0.1, Rim::Line { h: -0.5 }),
            ("more than half", 1.0, 0.1, Rim::Line { h: 0.5 }),
            ("a wide arc", 5.0, 0.2, Rim::Line { h: 2.0 }),
            ("a lens", 1.0, 0.1, Rim::Arc { d: 1.0, r2: 1.0 }),
            ("an uneven lens", 1.0, 0.05, Rim::Arc { d: 1.2, r2: 0.7 }),
        ] {
            out.push((what, Seam { place, big, r, rim }));
        }
    }
    out
}

/// **A seam certifies from its node to its foot**, in both orders of the
/// operands, and at the interval scalar. Red without the torus's node end
/// (the tube refuses in every pose).
#[test]
fn a_seam_certifies_up_to_its_node() {
    for (what, seam) in seams() {
        let c = seam.carrier(0.0, FRAC_PI_2);
        if let Err(e) = seam.certify(&c) {
            panic!("{what}, r {}: {e}", seam.r);
        }
    }
    let (_, seam) = seams().swap_remove(0);
    let c = geom_core::scalar_map::Included::included::<Interval>(&seam.carrier(0.0, FRAC_PI_2));
    let [a, b] = seam
        .bands()
        .map(|s| geom_core::scalar_map::Included::included::<Interval>(&s));
    let ends = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    analytic_rung3(&c, ends, &a, &b, band()).unwrap();
}

/// **A carrier that runs on through the node refuses**: it lies on both
/// surfaces all along, so only the tube can refuse it, the section holding
/// two arcs in its box at the node. Red under a node's cube that stands
/// anywhere but at the chain's end.
#[test]
fn a_carrier_through_the_node_refuses() {
    const REACH: f64 = 0.1;
    for (what, seam) in seams() {
        let c = fitted(|t| seam.point(REACH * (2.0 * t - 1.0)), &[]);
        let bands = seam.bands();
        let onto = (0..=64_u32)
            .map(|i| c.eval(f64::from(i) / 64.0))
            .all(|p| bands.iter().all(|s| distance(s, p) < 0.5 * band().zero()));
        assert!(onto, "FIXTURE: {what}'s carrier lies on both bands");
        assert!(seam.certify(&c).is_err(), "{what}");
    }
}

/// The exact distance of `p` from a cylinder or a torus.
fn distance(s: &Surface<f64>, p: Point3<f64>) -> f64 {
    let from = |frame: &geom::Frame<f64>| {
        let w = p - frame.origin();
        let h = w.dot(frame.axis());
        ((w - frame.axis() * h).norm(), h)
    };
    match s {
        Surface::Cylinder { frame, radius, .. } => (from(frame).0 - radius.get()).abs(),
        Surface::Torus { frame, ring, .. } => {
            let (rho, h) = from(frame);
            ((rho - ring.major_radius()).hypot(h) - ring.minor_radius()).abs()
        }
        _ => unreachable!("a band is a cylinder or a torus"),
    }
}

/// **A seam ends at its node only within ε of it**: run on past the node
/// or cut short of it by more than ε, up to the reach that a node is
/// looked for in, it is no node's end, and refuses; within ε it certifies.
/// Red under the seed reach read as the distance.
#[test]
fn a_seam_ends_at_its_node_only_within_eps() {
    let eps = band().zero();
    for (what, seam) in [seams().swap_remove(0), seams().swap_remove(12)] {
        for (off, holds) in [
            (-20.0, false),
            (-1.5, false),
            (-0.5, true),
            (0.5, true),
            (1.5, false),
            (20.0, false),
        ] {
            // The seam leaves the node along the bisector of the two trims,
            // at `dw = r·dθ` across each.
            let near = seam.point(1e-4).distance(seam.point(0.0)) / 1e-4;
            let c = seam.carrier(off * eps / near, FRAC_PI_2);
            assert_eq!(
                seam.certify(&c).is_ok(),
                holds,
                "{what}, r {}: {off} eps from the node: {:?}",
                seam.r,
                seam.certify(&c).map_err(|e| e.to_string())
            );
        }
    }
}
