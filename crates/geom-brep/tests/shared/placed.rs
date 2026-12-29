//! The elementary surfaces the region-clearance suites build on a
//! [`Placed`] frame, and where their regions stand to a tangent locus
//! (`a_tangency_the_region_does_not_reach_is_no_verdict.rs`,
//! `a_tangent_circle_the_region_is_clear_of_is_not_listed.rs`).
//!
//! **Why one value.** Each builder is the frame `at` places (its origin
//! and its axis, with `u_ref` the axis's own orthonormal basis vector,
//! [`Vec3::orthonormal_basis`]) and the caller's radii: both suites
//! spelled exactly that, and a pose read at the identity and at
//! [`Placed::oblique`] has to be the same surface placed twice. [`Stand`]
//! is the one ladder of regions both suites stand against a locus.
//!
//! **What this module does NOT absorb.** `surf`'s surfaces are in the
//! canonical frame with no placement, and stay there; a suite whose
//! builder takes its own fixture's numbers rather than an origin, an
//! axis and radii keeps it.

use geom::Surface;
use geom_core::test_support::Placed;
use geom_core::{Point3, Vec3};

use super::tol::band;

/// The frame at `origin` about `axis`, both placed by `at`.
pub(crate) fn frame(at: Placed, origin: Point3<f64>, axis: Vec3<f64>) -> geom::Frame<f64> {
    let axis = at.vec(axis.normalize());
    geom::Frame::new(at.point(origin), axis, axis.orthonormal_basis().0)
}

/// The plane through `origin` normal to `normal`.
pub(crate) fn plane(at: Placed, origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: frame(at, origin, normal),
    }
}

/// The cylinder of radius `r` about the line through `origin` along
/// `axis`.
pub(crate) fn wall(at: Placed, origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(at, origin, axis),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The double cone of half-angle `alpha` with its apex at `apex`, about
/// `axis`.
pub(crate) fn cone(at: Placed, apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        frame(at, apex, axis),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

/// The sphere of radius `r` about `centre`.
pub(crate) fn sphere(at: Placed, centre: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(at, centre, Vec3::unit_z()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The ring torus about `centre` and `axis`, its core of radius `big_r`
/// and its tube of radius `r`.
pub(crate) fn torus(
    at: Placed,
    centre: Point3<f64>,
    axis: Vec3<f64>,
    big_r: f64,
    r: f64,
) -> Surface<f64> {
    Surface::Torus {
        frame: frame(at, centre, axis),
        ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
    }
}

/// **Where a region stands to a tangent locus**, or to the ball an arm
/// reads it in, `d` the distance from the region's centre to its nearest
/// point.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Stand {
    /// Radius `d / 2`: clear by half the distance.
    Clear,
    /// Radius `d − 8·escalate`: clear by a few times the band.
    JustClear,
    /// Radius `d`: its boundary on it, inside the band.
    OnIt,
}

impl Stand {
    /// The region's radius at `d`.
    pub(crate) fn radius(self, d: f64) -> f64 {
        match self {
            Self::Clear => d / 2.0,
            Self::JustClear => d - 8.0 * band().escalate(),
            Self::OnIt => d,
        }
    }
}
