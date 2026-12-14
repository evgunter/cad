//! **A pcurve on the sheet a lift names** ([`LiftedImage`]): a moved
//! image, or a fit read beside its deck element.

use geom_core::{Point2, Real};

use super::Pcurve;

/// **A half-edge's image on the sheet its lift names.** An image that
/// takes a map is moved there as data; a fit ([`Pcurve::Fitted`]), which
/// nothing maps (`geom-core` README, DL5.3), is read beside its deck
/// element: the stored row, and the chart translation the element names,
/// summed at every read and stored nowhere (C4: a lift's rows, `topo::pcurves::Lift`).
#[derive(Clone, Debug)]
pub enum LiftedImage<T: Real> {
    /// The image on the lift's sheet, as data: moved by the deck, or a
    /// fit on the sheet it is stored on.
    Placed(Pcurve<T>),
    /// A fit read off the sheet it is stored on: its point at `t` is the
    /// stored row's plus `by`.
    Beside {
        /// The stored row, a fit.
        stored: Pcurve<T>,
        /// The chart translation the deck element names.
        by: geom_core::Vec2<T>,
    },
}

impl<T: Real> LiftedImage<T> {
    /// The image as data where it is placed on the sheet; `None` for a
    /// fit read beside its deck element, which a reader reads through
    /// [`LiftedImage::eval`] and [`LiftedImage::beside`] or refuses.
    #[must_use]
    pub fn placed(&self) -> Option<&Pcurve<T>> {
        match self {
            Self::Placed(image) => Some(image),
            Self::Beside { .. } => None,
        }
    }

    /// The stored fit and the translation it is read beside; `None` for a
    /// placed image.
    #[must_use]
    pub fn beside(&self) -> Option<(&Pcurve<T>, geom_core::Vec2<T>)> {
        match self {
            Self::Placed(_) => None,
            Self::Beside { stored, by } => Some((stored, *by)),
        }
    }

    /// The image's form, a fit read beside its deck element included.
    #[must_use]
    pub fn form(&self) -> &Pcurve<T> {
        match self {
            Self::Placed(image) | Self::Beside { stored: image, .. } => image,
        }
    }
}

impl<T: geom_core::spline::SpanLocate> LiftedImage<T> {
    /// The chart point at the carrier parameter `t` on the lift's sheet.
    #[must_use]
    pub fn eval(&self, t: T) -> Point2<T> {
        match self {
            Self::Placed(image) => image.eval(t),
            Self::Beside { stored, by } => {
                let p = stored.eval(t);
                Point2::new(p.x + by.x, p.y + by.y)
            }
        }
    }

    /// A conservative chart box of the image over `[t0, t1]` on the
    /// lift's sheet ([`Pcurve::chart_box`]).
    #[must_use]
    pub fn chart_box(&self, t0: T, t1: T) -> super::ChartWindow<T> {
        match self {
            Self::Placed(image) => image.chart_box(t0, t1),
            Self::Beside { stored, by } => {
                let w = stored.chart_box(t0, t1);
                super::ChartWindow {
                    u_min: w.u_min + by.x,
                    u_max: w.u_max + by.x,
                    v_min: w.v_min + by.y,
                    v_max: w.v_max + by.y,
                }
            }
        }
    }
}

/// An image on the lift's sheet as data ([`LiftedImage::Placed`]).
impl<T: Real> From<Pcurve<T>> for LiftedImage<T> {
    fn from(image: Pcurve<T>) -> Self {
        Self::Placed(image)
    }
}
