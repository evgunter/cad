//! Where an implicit face ends, in the lane's scalar: what a caller states
//! of the partner's face, and [`super`] reads at `f64`. `topo`'s cover is
//! what states it of a body's face (`topo::cover::face_ends`).

use geom_core::Real;

/// **Where a face on an implicit surface ends, along the surface's own
/// coordinates**: the range of each that holds the face, from its frame.
#[derive(Clone, Copy, Debug)]
pub enum FaceEnds<T: Real> {
    /// A plane's face, along the frame's two directions in the plane.
    Plane([(T, T); 2]),
    /// A cylinder's, cone's or sphere's face, by its heights along the
    /// axis.
    Axial((T, T)),
    /// A torus's face, by its angles.
    Ring {
        /// The angles its edges' images span. An edge stands within the
        /// band's zero of its image.
        edges: RingAngles<T>,
        /// Angles that hold the face: the images', and no more past them
        /// than the edges may sit off, or the reading declines.
        holds: RingAngles<T>,
    },
}

impl FaceEnds<f64> {
    /// Whether every range stated is two finite ends in order.
    pub(super) fn reads(&self) -> bool {
        let reads = |(lo, hi): (f64, f64)| lo.is_finite() && hi.is_finite() && lo <= hi;
        match *self {
            Self::Plane(sides) => sides.into_iter().all(reads),
            Self::Axial(heights) => reads(heights),
            Self::Ring { edges, holds } => [edges, holds]
                .into_iter()
                .all(|a| reads(a.turn) && reads(a.tube)),
        }
    }
}

/// A range of a torus's two angles.
#[derive(Clone, Copy, Debug)]
pub struct RingAngles<T: Real> {
    /// About the axis.
    pub turn: (T, T),
    /// Round the tube.
    pub tube: (T, T),
}
