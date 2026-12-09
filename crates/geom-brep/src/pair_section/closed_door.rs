//! **The pairs the section value reads elsewhere, each with its door**
//! ([`ClosedDoor`]): the value's answer where it does not build the
//! section ([`super::SectionRead::Elsewhere`]), naming the closed form that
//! reads the pair in this pose, or that none does. A reader of such a pair
//! reads it through [`ClosedDoor::read`] and matches on the typed section
//! it answers ([`ClosedSection`]), never on the kinds: which pose goes to
//! which closed form is decided once, where the value decides the pose.

use geom::Surface;
use geom_core::{Band, Decide, Lever, Point3, Real};

use super::{PairSide, PlaneTorusPose};
use crate::intersect::{
    ConeSphereSection, ConeTorusSection, PlaneConeSection, PlanePlaneSection, PlaneTorusSection,
    SectionError, cone_sphere_section, cone_torus_section, plane_cone_section, plane_plane_section,
};
use crate::{LeverBounds, Reach};

/// **The closed form a pair the value reads elsewhere is read by**, in
/// the pose the value decided: one variant per door, with the side its
/// first named surface stands on where the door is not symmetric.
#[derive(Clone, Debug)]
pub enum ClosedDoor<T: Real> {
    /// Two planes: their line, or none ([`plane_plane_section`]).
    PlanePlane,
    /// A plane and a cone, every pose ([`plane_cone_section`]).
    PlaneCone {
        /// Which of the two is the plane.
        plane: PairSide,
    },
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
    /// A plane against a torus in a pose the value reads closed: the pose,
    /// holding the closed form's reading ([`PlaneTorusPose::closed_form`]).
    PlaneTorusClosed(PlaneTorusPose<T>),
    /// No reading classifies the pair in this pose, for the reason given:
    /// two cones through one apex or of one aperture on parallel axes, and
    /// the kind pairs with no section lane.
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
    /// [`ClosedDoor::PlaneCone`]'s.
    PlaneCone(PlaneConeSection<T>),
    /// [`ClosedDoor::ConeSphereCoaxial`]'s.
    ConeSphere(ConeSphereSection<T>),
    /// [`ClosedDoor::ConeTorusCoaxial`]'s.
    ConeTorus(ConeTorusSection<T>),
    /// [`ClosedDoor::PlaneTorusClosed`]'s.
    PlaneTorus(PlaneTorusSection<T>),
}

/// **What a [`ClosedDoor`] reads its pose rows across.**
#[derive(Clone, Copy, Debug)]
pub enum DoorReach<'r, T: Real> {
    /// The operation's region: plane × plane levers its parallelism at the
    /// region's ball from its centre, the coaxial doors theirs at the
    /// region's far side from the farther of the two anchors.
    Region(&'r Reach<T>),
    /// An edge being re-stated, its cover `region`, its reach `lever` and
    /// its middle `at`: plane × plane levers at the reach from below and
    /// anchors its line at `at`, the coaxial doors read both bounds.
    Edge {
        /// The edge's cover.
        region: &'r Reach<T>,
        /// The edge's reach.
        lever: LeverBounds<T>,
        /// The edge's middle.
        at: Point3<T>,
    },
}

impl<'r, T: Real> DoorReach<'r, T> {
    fn region(self) -> &'r Reach<T> {
        match self {
            Self::Region(region) | Self::Edge { region, .. } => region,
        }
    }

    /// The coaxial doors' lever: the edge's, or the region's far side from
    /// the farther of the two anchors. A coaxial door's operands are a
    /// cone and a sphere or a torus, each placed at its anchor (the apex,
    /// the centre), so each one's frame origin is its anchor.
    fn about(self, a: &Surface<T>, b: &Surface<T>) -> LeverBounds<T> {
        match self {
            Self::Edge { lever, .. } => lever,
            Self::Region(reach) => {
                debug_assert!(
                    [a, b].iter().all(|s| matches!(
                        s,
                        Surface::Cone { .. } | Surface::Sphere { .. } | Surface::Torus { .. }
                    )),
                    "a coaxial door reads a cone and a sphere or a torus"
                );
                [a, b]
                    .into_iter()
                    .filter_map(Surface::frame)
                    .map(|frame| reach.lever_from(frame.origin()))
                    .reduce(Lever::max)
                    .unwrap_or_else(|| unreachable!("a coaxial door reads two placed surfaces"))
                    .into()
            }
        }
    }
}

impl<T: Decide> ClosedDoor<T> {
    /// **The section of `a` and `b`** (in the order the value was asked
    /// of) through this door, its pose rows read across `reach`.
    ///
    /// # Errors
    ///
    /// The door's own [`SectionError`]; [`SectionError::RoutesToGeneralRung`]
    /// naming why for [`Self::Unclassified`].
    pub fn read(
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
            &Self::PlaneCone { plane } => {
                let (plane, cone) = pair(plane);
                plane_cone_section(plane, cone, reach.region(), band).map(ClosedSection::PlaneCone)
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
            Self::PlaneTorusClosed(pose) => pose
                .closed_form()
                .map(|section| ClosedSection::PlaneTorus(section.clone())),
            &Self::Unclassified { which, why } => {
                Err(SectionError::RoutesToGeneralRung { pair: which, why })
            }
        }
    }
}
