//! **A spiric oval**: a [`geom::Curve3::Spiric`]'s data, its frame, ring
//! and offset, built only from a spiric carrier ([`SpiricOval::of`]) and
//! handing it back ([`SpiricOval::carrier`]). The splitting engine's
//! spiric arc and the ring lane's oval arc each hold one beside their own
//! span.

/// A spiric oval: [`geom::Curve3::Spiric`]'s data.
#[derive(Clone, Copy)]
pub(crate) struct SpiricOval<T: geom_core::Real> {
    /// The stored spiric's frame, carried.
    pub(crate) frame: geom::Frame<T>,
    /// The stored spiric's ring, its torus's.
    pub(crate) ring: geom::RingTorus<T>,
    pub(crate) offset: T,
}

impl<T: geom_core::Real> SpiricOval<T> {
    /// The oval a spiric carrier is; `None` on any other kind.
    pub(crate) fn of(carrier: &geom::Curve3<T>) -> Option<Self> {
        match *carrier {
            geom::Curve3::Spiric {
                frame,
                ring,
                offset,
            } => Some(Self {
                frame,
                ring,
                offset,
            }),
            _ => None,
        }
    }

    /// The oval's carrier.
    pub(crate) fn carrier(&self) -> geom::Curve3<T> {
        geom::Curve3::Spiric {
            frame: self.frame,
            ring: self.ring,
            offset: self.offset,
        }
    }
}
