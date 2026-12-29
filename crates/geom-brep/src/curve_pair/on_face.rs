//! **An edge as part of the boundary of one face**: which way the face's
//! surface points at a point of it, and how fast that turns, which is what
//! says which way is across the edge within the face
//! ([`super::apart_past_ends`]).
//!
//! The normal is the surface's own and not the face's outward one. A side
//! needs a normal that does not jump along the edge, whichever way it
//! points.

use std::cell::OnceCell;

use geom::surfaces::screw_fit::ScrewNet;
use geom::{Curve3, NurbsSurface, Surface};
use geom_core::{Decide, Lever, Point3, Vec3};

use crate::{CellResolution, Pcurve, ScalarLanes};

/// **An edge of a face** (module docs): the surface that the face lies on,
/// the edge's curve and, on a spline, its image in the chart.
pub struct EdgeOnFace<'a, T: Decide>(Lies<'a, T>);

/// What an edge lies on.
enum Lies<'a, T: Decide> {
    /// A plane of this unit normal.
    Plane(Vec3<T>),
    Surface(OnSurface<'a, T>),
}

struct OnSurface<'a, T: Decide> {
    surface: &'a Surface<T>,
    edge: (&'a Curve3<T>, (T, T)),
    /// `None` on a spline whose edge has no image: no normal is read there.
    image: Option<&'a Pcurve<T>>,
    /// How a spline chart's least radius of curvature at any point of an
    /// edge is read, and what was read of this one, once and where it is
    /// asked.
    least: LeastOnChart<T>,
    read: OnceCell<Option<f64>>,
}

/// The least radius of curvature a spline chart has at any point of an edge,
/// `None` where no bound is read.
type LeastOnChart<T> = fn(&NurbsSurface<T>, Option<&ScrewNet>, (&Curve3<T>, (T, T))) -> Option<f64>;

/// [`LeastOnChart`] on the scalar's value channel: a screw's wall by its
/// net, which bounds how the whole wall bends, and any other chart by its
/// cells near the edge.
fn least_on_chart<T: ScalarLanes>(
    chart: &NurbsSurface<T>,
    screw: Option<&ScrewNet>,
    (carrier, run): (&Curve3<T>, (T, T)),
) -> Option<f64> {
    let (chart, carrier) = (chart.value_view(), carrier.value_view());
    let run = (run.0.without_tangent(), run.1.without_tangent());
    let cover = carrier.cover_over(geom::cover::ParamWindow::new(run.0, run.1));
    let read = (T::arm_reader(), CellResolution::Eighths);
    let reach = crate::ExtentBall::of_cover(&cover.ok()?).lever();
    if screw.is_some() {
        // The whole wall's, whichever point is asked.
        return T::chart_arm(&chart, screw, carrier.eval(run.0), reach.length()).ok();
    }
    let arm = crate::curvature_arm::chart_arm_over(read, &chart, &carrier, run, reach);
    arm.arm.map(Lever::length)
}

impl<'a, T: Decide> EdgeOnFace<'a, T> {
    /// The run `edge` of a carrier as an edge of a face on `surface`, `image`
    /// its image in the surface's chart at the carrier's own parameter. A
    /// surface that is no spline needs no image.
    #[must_use]
    pub fn new(
        surface: &'a Surface<T>,
        edge: (&'a Curve3<T>, (T, T)),
        image: Option<&'a Pcurve<T>>,
    ) -> Self
    where
        T: ScalarLanes,
    {
        Self(Lies::Surface(OnSurface {
            surface,
            edge,
            image,
            least: least_on_chart,
            read: OnceCell::new(),
        }))
    }

    /// Any edge of a face in a plane of the unit normal `up`.
    #[must_use]
    pub fn in_plane(up: Vec3<T>) -> Self {
        Self(Lies::Plane(up))
    }

    /// The surface's unit normal at the point `p` of the edge, whose
    /// parameter is `t`; `None` on a spline with no image of the edge. No
    /// number at a point where the surface has no normal, a cone's apex.
    pub(super) fn normal(&self, t: T, p: Point3<T>) -> Option<Vec3<T>> {
        let on = match &self.0 {
            Lies::Plane(up) => return Some(*up),
            Lies::Surface(on) => on,
        };
        let normal = if let Some(chart) = on.surface.spline_chart() {
            let at = on.image?.eval(t);
            let jet = chart.ders(at.x, at.y);
            jet.du.cross(jet.dv)
        } else {
            crate::implicit_gradient(on.surface, p)
        };
        Some(normal.normalize())
    }

    /// No more than the surface's least radius of curvature at any point
    /// within `reach` of the edge's point `p`: over a run that long the
    /// normal turns by no more than the run over it. Zero where none is
    /// known.
    pub(super) fn least_radius(&self, p: Point3<T>, reach: T) -> T {
        let on = match &self.0 {
            Lies::Plane(_) => return T::from_f64(f64::MAX),
            Lies::Surface(on) => on,
        };
        let Some(chart) = on.surface.spline_chart() else {
            return crate::implicit::one_sheet_radius(on.surface, p, reach);
        };
        let read = on.read.get_or_init(|| {
            let screw = on.surface.approx().and_then(|fitted| fitted.screw_net());
            (on.least)(chart, screw.as_deref(), on.edge)
        });
        // from_f64: owed(a-splines-proved-speed-enters-t-as-a-constant) — a bound: the
        // least radius of curvature that a chart has along the edge, certified
        read.map_or(T::zero(), T::from_f64)
    }
}

/// The plane `z = 0`.
#[cfg(test)]
pub(super) fn flat() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// [`super::apart_past_ends`] of two spans as edges of one face on an
/// analytic `surface`.
#[cfg(test)]
pub(super) fn past_on(
    surface: &Surface<f64>,
    (a, b): (&super::Span<'_, f64>, &super::Span<'_, f64>),
    ends: &[(super::SpanEnd, super::SpanEnd)],
    band: geom_core::Band,
) -> bool {
    let on = [a, b].map(|s| EdgeOnFace::new(surface, (s.carrier(), s.params()), None));
    super::apart_past_ends(a, b, ends, Some([&on[0], &on[1]]), band)
}
