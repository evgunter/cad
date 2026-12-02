//! **The one door a proposed crossing is stored through**
//! ([`StoresCrossing`]; DUAL-DESIGN DL5.2, DL5.3).
//!
//! A searched meeting is a proposal and holds no `T`
//! ([`super::Proposal`]). A reader that stores a crossing (a parameter an
//! edge is split at, an end an edge is re-anchored to) gets its `T` here,
//! by the scalar's own side of the door:
//!
//! - **where the scalar certifies**, the candidate is admitted by its
//!   check: the carrier's point there reads ON the surface within the
//!   band's zero (`geom_core::solved::decide_admit`). At an enclosure
//!   scalar the admitted value is one number for the whole family.
//! - **at a dual**, the base build made that finding, so no check runs.
//!   The value's bits are kept, and the tangent is the one the equation
//!   the root solves determines: with `F(t, p)` the surface's residual
//!   along the carrier, `dt/dp = −(∂F/∂p)/F′(t)`. `∂F/∂p` is the tangent
//!   of `F` read at the dual carrier and surface with the candidate held
//!   fixed; `F′` is the residual's gradient against the carrier's
//!   derivative, on the value channel. The searched door proved the slope
//!   one-signed where it found the root.
//! - a side that is not built refuses, typed
//!   ([`StoreRefusal::NotBuilt`]): a line against a spline chart at a
//!   dual, whose tangent is `−J⁻¹·∂R/∂p` over the chart's cell.

use geom::Surface;
use geom_core::solved::{Unadmitted, decide_admit};
use geom_core::{Band, CertifiedBounds, Certifies, Decide, Dual, Interval, Margin, Point3, Sym};

use super::{Door, Place, Proposal};
use crate::curve_pair::Span;

/// Why the door stored nothing.
#[derive(Clone, Copy, Debug)]
pub enum StoreRefusal {
    /// The candidate's check refused it (DL5.2): its point does not read
    /// ON, or reads in the band's gap.
    Unadmitted(Unadmitted),
    /// The candidate's point has no foot on the chart to be checked at.
    NoFoot,
    /// This scalar's side of the door is not built for the searched door
    /// that proposed the root.
    NotBuilt {
        /// The searched door.
        door: Door,
        /// The scalar.
        scalar: &'static str,
    },
    /// A proposal handed to the door with a span or a surface its searched
    /// door does not read: a kernel fault.
    Desync,
}

impl StoreRefusal {
    /// What the door could not do, completing "the crossing could not be
    /// kept:".
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Unadmitted(Unadmitted::Off { .. }) => {
                "the point found does not lie on the face".to_owned()
            }
            Self::Unadmitted(Unadmitted::Undecided(_)) => {
                "the point found lies neither on the face nor off it at this tolerance".to_owned()
            }
            Self::NoFoot => "the point found has no foot on the face to be checked at".to_owned(),
            Self::NotBuilt { door, scalar } => format!(
                "keeping a crossing that {door:?} finds is not built at the scalar {scalar}"
            ),
            Self::Desync => "the crossing was read against another edge or face".to_owned(),
        }
    }
}

mod sealed {
    pub trait Sealed {}
}

/// **A scalar's side of the storing door** (module docs): implemented
/// once per deciding scalar, and by nothing else.
pub trait StoresCrossing: Decide + sealed::Sealed {
    /// The stored parameter of `found`, a root `span`'s searched door
    /// proposed against `surface`.
    ///
    /// # Errors
    ///
    /// [`StoreRefusal`], as its variants say.
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<Self, StoreRefusal>;
}

impl<T: StoresCrossing> Place<T> {
    /// **The place as a body stores it**: a solved root as it is, and a
    /// proposal through the door ([`StoresCrossing::store`]), with the
    /// carrier's point at the stored parameter.
    ///
    /// # Errors
    ///
    /// The door's.
    pub fn stored(
        &self,
        span: &Span<'_, T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Result<(T, Point3<T>), StoreRefusal> {
        match self {
            Self::Solved { t, point } => Ok((*t, *point)),
            Self::Proposed(found) => {
                let t = T::store(found, span, surface, band)?;
                Ok((t, span.carrier().eval(t)))
            }
        }
    }
}

/// The admitting side: the candidate entered in `T` and its check run
/// there.
fn admit<T: Certifies + CertifiedBounds>(
    found: &Proposal<T>,
    span: &Span<'_, T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<T, StoreRefusal> {
    let iterate = found.iterate();
    let candidate = geom::bracket_mid((iterate.lo(), iterate.hi()));
    let carrier = span.carrier();
    let on_residual = |row| {
        decide_admit(row, candidate, band, |at: T| {
            (
                Margin::of(crate::implicit_residual(surface, carrier.eval(at))),
                (),
            )
        })
        .map(|(t, ())| t)
        .map_err(StoreRefusal::Unadmitted)
    };
    match found.door() {
        // The composite's own row for its root's point; a conic's bisected
        // root has the table's.
        Door::SplineComposite => on_residual("spline_composite_root_on"),
        Door::ConicQuadric | Door::ConicTorus => on_residual("curve_face_stored_root_on"),
        Door::SplineFace => {
            let chart = surface.spline_chart().ok_or(StoreRefusal::Desync)?;
            let lane = crate::NurbsLane::<T>::certified();
            let row = "curve_face_stored_chart_root_on";
            let (t, foot) = decide_admit(row, candidate, band, |at: T| {
                match lane.surface_foot(chart, carrier.eval(at)) {
                    Ok(foot) => (Margin::of(foot.distance), true),
                    Err(_) => (Margin::of(T::zero()), false),
                }
            })
            .map_err(StoreRefusal::Unadmitted)?;
            foot.then_some(t).ok_or(StoreRefusal::NoFoot)
        }
        Door::PlaneCrossing | Door::LineRoots | Door::SpiricPlane | Door::Spiric | Door::Sheet => {
            Err(StoreRefusal::Desync)
        }
    }
}

macro_rules! admits {
    ($($scalar:ty),*) => {$(
        impl sealed::Sealed for $scalar {}
        impl StoresCrossing for $scalar {
            fn store(
                found: &Proposal<Self>,
                span: &Span<'_, Self>,
                surface: &Surface<Self>,
                band: Band,
            ) -> Result<Self, StoreRefusal> {
                admit(found, span, surface, band)
            }
        }
    )*};
}

admits!(f64, Interval);
#[cfg(feature = "probe")]
admits!(geom_core::Probe);

impl<T> sealed::Sealed for Sym<T> {}

impl<T> StoresCrossing for Sym<T>
where
    Self: Certifies + CertifiedBounds,
{
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<Self, StoreRefusal> {
        admit(found, span, surface, band)
    }
}

impl<B> sealed::Sealed for Dual<B> {}

impl<B: Decide> StoresCrossing for Dual<B>
where
    Self: Decide<Value = B>,
{
    /// The lift (module docs): the base value's bits, and the tangent of
    /// the equation the root solves. No check runs.
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        _band: Band,
    ) -> Result<Self, StoreRefusal> {
        let value: B = found.candidate();
        let carrier = span.carrier();
        match found.door() {
            Door::SplineComposite | Door::ConicQuadric | Door::ConicTorus => {
                // `F` at the candidate held fixed: its tangent is `∂F/∂p`.
                let held = crate::implicit_residual(surface, carrier.eval(Self::constant(value)));
                let (on_surface, on_carrier) = (surface.value_view(), carrier.value_view());
                let slope = crate::implicit_gradient(&on_surface, on_carrier.eval(value))
                    .dot(on_carrier.deriv(value));
                Ok(Self::new(value, -(held.deriv / slope)))
            }
            door @ Door::SplineFace => Err(StoreRefusal::NotBuilt {
                door,
                scalar: core::any::type_name::<Self>(),
            }),
            Door::PlaneCrossing
            | Door::LineRoots
            | Door::SpiricPlane
            | Door::Spiric
            | Door::Sheet => Err(StoreRefusal::Desync),
        }
    }
}
