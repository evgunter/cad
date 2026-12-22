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
    /// **A bound on the rounding of this image's point `at`**, as
    /// [`LiftedImage::eval`] read it: zero for a placed image, whose
    /// point is the stored one's; for a fit read beside,
    /// [`LiftedImage::beside_rounding`]. A reader deciding against a point
    /// read beside charges it with the fit's allowance.
    #[must_use]
    pub fn sum_rounding(&self, at: Point2<T>) -> T {
        match self {
            Self::Placed(_) => T::zero(),
            Self::Beside { .. } => Self::beside_rounding(at),
        }
    }

    /// **A bound on the rounding of a point a fit's sum `stored + by`
    /// read as `at`**: each coordinate rounds once, by at most half a unit
    /// in the last place of the coordinate it reads, so the two together
    /// by at most `ε·(|at.x| + |at.y|)` at `f64`. An enclosing scalar's sum
    /// does not round, and the bound over-charges it.
    #[must_use]
    pub fn beside_rounding(at: Point2<T>) -> T {
        // bare-rounding: re-pose — a hand charge of the beside sum's one rounding, owed a re-posing.
        (at.x.abs() + at.y.abs()) * T::lit(geom_core::lit!(f64::EPSILON))
    }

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

    /// **The stored row's form**: the placed image, or, for a fit read
    /// beside its deck element, the row on the sheet it is stored on. A
    /// reader takes its kind and its parameters from it; its points are
    /// the stored sheet's, so a point on the lift's sheet is read through
    /// [`LiftedImage::eval`].
    #[must_use]
    pub fn stored_form(&self) -> &Pcurve<T> {
        match self {
            Self::Placed(image) | Self::Beside { stored: image, .. } => image,
        }
    }
}

impl<T: geom_core::spline::SpanLocate> LiftedImage<T> {
    /// **`image` on the sheet `u` and `v` name**, each a whole count of
    /// its channel's period (`None` for a channel the sheet does not
    /// move): the one place a fit is read beside its deck element. An
    /// image a map takes is moved there as data ([`Pcurve::shift_branch`],
    /// [`Pcurve::shift_branch_v`]); one a map refuses (a fit: nothing maps
    /// it, DL5.3) is read beside the translation the counts name, or placed
    /// as stored where they name none.
    #[must_use]
    pub fn shifted(
        image: &Pcurve<T>,
        u: Option<(i32, crate::Period<T>)>,
        v: Option<(i32, crate::Period<T>)>,
    ) -> Self {
        let moved = [(crate::ssi::ChartAxis::U, u), (crate::ssi::ChartAxis::V, v)]
            .into_iter()
            .try_fold(image.clone(), |image, (axis, by)| match by {
                None => Some(image),
                Some((k, period)) => image.shift_along(axis, k, period),
            });
        match moved {
            Some(placed) => Self::Placed(placed),
            None if [u, v].iter().flatten().all(|&(k, _)| k == 0) => Self::Placed(image.clone()),
            None => {
                let along = |by: Option<(i32, crate::Period<T>)>| {
                    by.map_or(T::zero(), |(k, period)| period.times(k))
                };
                #[cfg(test)]
                if super::mutants::beside_placed_as_stated()
                    && let Some(net) = image.net()
                {
                    let (du, dv) = (along(u), along(v));
                    return Self::Placed(Pcurve::General(std::sync::Arc::new(
                        net.map_points(|p| Point2::new(p.x + du, p.y + dv)),
                    )));
                }
                Self::Beside {
                    stored: image.clone(),
                    by: geom_core::Vec2::new(along(u), along(v)),
                }
            }
        }
    }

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
