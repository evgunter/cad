//! Where an implicit face ends, in the lane's scalar: what a caller states
//! of the partner's face, and [`super`] reads at `f64`.

use geom::Surface;
use geom::cover::Cover;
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
    /// A torus's face, by its angles about the axis and round the tube.
    Ring {
        /// The angles about the axis its edges' images span.
        turn: (T, T),
        /// The angles round the tube its edges' images span.
        tube: (T, T),
        /// How far, in metres, an edge may sit off its image.
        allowance: T,
    },
}

impl<T: Real> FaceEnds<T> {
    /// The ends of a face on `surface` that `cover` holds: `None` on a
    /// torus, whose face's angles its cover holds only to a slack wider
    /// than the band ([`FaceEnds::Ring`]), and on a surface with no
    /// implicit form.
    pub fn of_cover(surface: &Surface<T>, cover: &Cover<T>) -> Option<Self> {
        let along = |frame: &geom::Frame<T>, dir| {
            crate::extent::cover_range_from(cover, frame.origin(), dir)
        };
        match surface {
            Surface::Plane { frame } => Some(Self::Plane([
                along(frame, frame.u_ref()),
                along(frame, frame.v_ref()),
            ])),
            Surface::Cylinder { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Sphere { frame, .. } => Some(Self::Axial(along(frame, frame.axis()))),
            _ => None,
        }
    }
}
