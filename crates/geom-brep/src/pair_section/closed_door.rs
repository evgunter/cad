//! **The pairs the section value reads elsewhere, each with its door**
//! ([`ClosedDoor`]): the value's answer where it does not build the
//! section ([`super::SectionRead::Elsewhere`]), naming the closed form that
//! reads the pair in this pose, or that none does. A reader of such a pair
//! reads it through [`ClosedDoor::read`] and matches on the typed section
//! it answers ([`ClosedSection`]), or, where it carries the pair's
//! components, through [`ClosedDoor::on_the_value`]
//! ([`super::door_value`]), never on the kinds: which pose goes to which
//! closed form is decided once, where the value decides the pose.

use geom::Surface;
use geom_core::{Band, Decide, Lever, Point3, Real};

use super::PairSide;
use crate::intersect::{
    ConeSphereSection, ConeTorusSection, PlanePlaneSection, SectionError, cone_sphere_section,
    cone_torus_section, plane_plane_section,
};
use crate::{LeverBounds, Reach};

/// **The closed form a pair the value reads elsewhere is read by**, in
/// the pose the value decided: one variant per door, with the side its
/// first named surface stands on where the door is not symmetric.
#[derive(Clone, Debug)]
pub enum ClosedDoor {
    /// Two planes: their line, or none ([`plane_plane_section`]).
    PlanePlane,
    /// A sphere centred on a cone's axis: circles about it
    /// ([`cone_sphere_section`]).
    ConeSphereCoaxial {
        /// Which of the two is the cone.
        cone: PairSide,
    },
    /// A torus sharing a cone's axis: circles about it
    /// ([`cone_torus_section`]).
    ConeTorusCoaxial {
        /// Which of the two is the cone.
        cone: PairSide,
    },
    /// Two cones of one aperture on parallel axes: the difference of their
    /// forms is linear, so they meet in one plane's conic on either
    /// ([`Self::on_the_value`]). No closed form restates an edge on it, so
    /// [`Self::read`] refuses it ([`super::cones::CONES_PARALLEL`]).
    ConeConeParallel,
    /// No reading classifies the pair in this pose, for the reason given:
    /// two cones through one apex, and the kind pairs with no section
    /// lane.
    Unclassified {
        /// Which pair, named.
        which: &'static str,
        /// Why.
        why: &'static str,
    },
}

/// **The section a [`ClosedDoor`] reads**, its own closed form's.
#[derive(Clone, Debug)]
pub enum ClosedSection<T: Real> {
    /// [`ClosedDoor::PlanePlane`]'s.
    PlanePlane(PlanePlaneSection<T>),
    /// [`ClosedDoor::ConeSphereCoaxial`]'s.
    ConeSphere(ConeSphereSection<T>),
    /// [`ClosedDoor::ConeTorusCoaxial`]'s.
    ConeTorus(ConeTorusSection<T>),
}

/// **What a [`ClosedDoor`] reads its pose rows across.**
#[derive(Clone, Copy, Debug)]
pub enum DoorReach<'r, T: Real> {
    /// The region the pair is read over: plane × plane levers its
    /// parallelism at the region's ball from its centre, the coaxial doors
    /// theirs at the region's far side from the farther of the two
    /// anchors.
    Region(&'r Reach<T>),
    /// An edge being re-stated, its reach `lever` and its middle `at`:
    /// plane × plane levers at the reach from below and anchors its line
    /// at `at`, the coaxial doors read both bounds.
    Edge {
        /// The edge's reach.
        lever: LeverBounds<T>,
        /// The edge's middle.
        at: Point3<T>,
    },
}

impl<'r, T: Real> DoorReach<'r, T> {
    /// The coaxial doors' lever: the edge's, or the region's far side from
    /// the farther of the two anchors. A coaxial door's operands are a
    /// cone and a sphere or a torus: a cone's anchor is its apex, wherever
    /// it is held, and the other's its frame's origin, its centre.
    fn about(self, a: &Surface<T>, b: &Surface<T>) -> LeverBounds<T> {
        match self {
            Self::Edge { lever, .. } => lever,
            Self::Region(reach) => {
                debug_assert!(
                    [a, b].iter().all(|s| matches!(
                        s,
                        Surface::Cone(_) | Surface::Sphere { .. } | Surface::Torus { .. }
                    )),
                    "a coaxial door reads a cone and a sphere or a torus"
                );
                [a, b]
                    .into_iter()
                    .filter_map(|s| {
                        s.cone()
                            .map(geom::Cone::apex)
                            .or_else(|| s.frame().map(|frame| frame.origin()))
                    })
                    .map(|anchor| reach.lever_from(anchor))
                    .reduce(Lever::max)
                    .unwrap_or_else(|| unreachable!("a coaxial door reads two placed surfaces"))
                    .into()
            }
        }
    }
}

impl ClosedDoor {
    /// **The section of `a` and `b`** (in the order the value was asked
    /// of) through this door, its pose rows read across `reach`.
    ///
    /// # Errors
    ///
    /// The door's own [`SectionError`]; [`SectionError::RoutesToGeneralRung`]
    /// naming why for [`Self::ConeConeParallel`] and [`Self::Unclassified`].
    pub fn read<T: Decide>(
        &self,
        a: &Surface<T>,
        b: &Surface<T>,
        reach: DoorReach<'_, T>,
        band: Band,
    ) -> Result<ClosedSection<T>, SectionError> {
        let pair = |side: PairSide| (side.of([a, b]), side.other().of([a, b]));
        match self {
            Self::PlanePlane => {
                let (lever, at) = match reach {
                    DoorReach::Region(region) => {
                        let ball = region.ball();
                        (ball.lever(), ball.center())
                    }
                    DoorReach::Edge { lever, at, .. } => (lever.below(), at),
                };
                plane_plane_section(a, b, lever, at, band).map(ClosedSection::PlanePlane)
            }
            &Self::ConeSphereCoaxial { cone } => {
                let (cone, sphere) = pair(cone);
                cone_sphere_section(cone, sphere, reach.about(a, b), band)
                    .map(ClosedSection::ConeSphere)
            }
            &Self::ConeTorusCoaxial { cone } => {
                let (cone, torus) = pair(cone);
                cone_torus_section(cone, torus, reach.about(a, b), band)
                    .map(ClosedSection::ConeTorus)
            }
            Self::ConeConeParallel => Err(SectionError::RoutesToGeneralRung {
                pair: "cone×cone",
                why: super::cones::CONES_PARALLEL,
            }),
            &Self::Unclassified { which, why } => {
                Err(SectionError::RoutesToGeneralRung { pair: which, why })
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom_core::{Tol, Vec3};

    use super::*;

    /// **A coaxial door levers its pose at the region's far side from the
    /// cone's apex, wherever the cone is held.** The wall is a unit round
    /// four meters up from its apex, and the region ends at that rim: a
    /// lever read from the held point is the rim's radius.
    #[test]
    fn a_coaxial_doors_lever_is_from_the_apex_wherever_the_cone_is_held() {
        let slope = geom::ConeSlope::fixture(0.25);
        let up =
            |z: f64| geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
        let round = |r: f64| geom::Radius::fixture(r, Tol::witness());
        let ball = Surface::Sphere {
            frame: up(4.0),
            radius: round(1.0),
        };
        let rim = Point3::new(1.0, 0.0, 4.0);
        let region =
            Reach::of_cover(geom::cover::Cover::segment(Point3::new(0.5, 0.0, 4.0), rim).unwrap());
        let far = region.lever_from(Point3::origin()).length();
        assert!(far >= 17.0_f64.sqrt(), "{far} m to a rim past it");
        for cone in [
            geom::Cone::at_apex(up(0.0), slope),
            geom::Cone::at_circle(up(4.0), round(1.0), slope),
            geom::Cone::at_circle(up(2.0), round(0.5), slope),
        ] {
            let cone = Surface::Cone(cone);
            for (a, b) in [(&cone, &ball), (&ball, &cone)] {
                let lever = DoorReach::Region(&region).about(a, b).above().length();
                assert!((lever - far).abs() < 1e-12, "{cone:?}: {lever} for {far}");
            }
        }
    }
}
