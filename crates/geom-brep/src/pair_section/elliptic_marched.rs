//! **An elliptic cylinder and a sphere or a torus**: the pair the march
//! finds whole ([`Components::Marched`]), over the bounded side's ball.
//!
//! The wall's stretch to a round one takes a sphere to a spheroid and a
//! torus to no surface of the kernel's, so nothing of a round wall's poses
//! is read here: no pose is a coincidence, since an elliptic wall shares no
//! circle with either, and **none is decided a tangency**. The ℝ³ march
//! seeds and accounts for the whole ball, and a pair that touches, or comes
//! within the band of it, leaves cells it cannot account for and refuses as
//! the march's own reading.

use geom::Surface;
use geom_core::{Decide, Real};

use super::{Components, PairPose, PairSection, side_ball};
use crate::ExtentBall;

/// **An elliptic cylinder and a sphere or a torus**, in the order asked.
#[derive(Clone, Debug)]
pub struct EllipticMarchedPose<T: Real> {
    first: Surface<T>,
    second: Surface<T>,
    ball: ExtentBall<T>,
    /// The lesser of the two sides' curvature arms.
    lever: geom_core::Lever<T>,
}

impl<T: Decide> EllipticMarchedPose<T> {
    /// The pose of `a` and `b`, an elliptic cylinder and a sphere or a torus
    /// in either order; `None` for any other pair.
    #[must_use]
    pub fn of(a: &Surface<T>, b: &Surface<T>) -> Option<Self> {
        let (section, partner) = match (a, b) {
            (
                Surface::EllipticCylinder { section, .. },
                partner @ (Surface::Sphere { .. } | Surface::Torus { .. }),
            )
            | (
                partner @ (Surface::Sphere { .. } | Surface::Torus { .. }),
                Surface::EllipticCylinder { section, .. },
            ) => (section, partner),
            _ => return None,
        };
        Some(Self {
            first: a.clone(),
            second: b.clone(),
            ball: side_ball(partner),
            lever: crate::curvature_arm::section_arm(*section)
                .min(crate::uniform_curvature_arm(partner)),
        })
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        (&self.first, &self.second)
    }

    /// **A ball holding the whole section**: the sphere's or the torus's
    /// own.
    pub fn ball(&self) -> ExtentBall<T> {
        self.ball
    }
}

/// The pair's section: whatever the march finds.
pub(super) fn elliptic_marched<T: Decide>(pose: EllipticMarchedPose<T>) -> PairSection<T> {
    PairSection {
        lever: pose.lever,
        pose: PairPose::EllipticMarched(pose),
        decided: Vec::new(),
        components: Components::Marched,
        nodes: Vec::new(),
        node_sets: Vec::new(),
        joints: Vec::new(),
    }
}
