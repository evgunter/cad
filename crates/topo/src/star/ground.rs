//! **A spline edge's direction, read off its two faces**
//! ([`edge_direction`]): the one reading of it, which a departure from a
//! vertex carries ([`super::Departure`]) and the census takes at a point
//! inside an edge.
//!
//! Tier 3 certifies that a spline edge lies within ε of its two faces and
//! runs between its vertices. It says nothing of the spline's slope: one
//! that leaves its vertex at an extra slope `s` and is back on its curve a
//! length `h` on strays `4/27·s·h` at most, so any slope fits within ε over
//! a short enough stretch. A direction read off the spline's derivative is
//! no evidence of where the edge goes. A conic's or a line's shape has no
//! such freedom, and its tangent stands.
//!
//! The edge is where its two faces meet, so its direction is the line
//! their tangent planes share, or, where the two are tangent at the point,
//! one of the two lines along which their gap is zero to second order. Where
//! the edge is a row of a spline face's own net, that face ends at the row,
//! which is no fit, and the row says it. The spline is asked only which way it
//! runs, by a place on it and not by a slope. The argument, with what the error
//! returned here bounds, is
//! `crates/topo/src/link/README.md`'s ("A spline edge's direction").

use geom_brep::EdgeDescription;
use geom_core::{
    Band, Decide, Lever, Point2, Point3, Real, Sign, UnitVec3, Vec2, Vec3, structure_ascends,
};

use crate::body::Body;
use crate::entity::EdgeKey;
use crate::face_normal::{ConePoint, cone_point};
use crate::link::metric::{self, Reading};
use crate::link::{CurvedUnread, DirError, Heading, LinkRead, TouchUnread};

/// A direction, or `None` where the faces are of kinds that do not say one,
/// and the edge's own slope stands ([`edge_direction`]).
type Said<T> = Result<Option<Heading<T>>, Unsaid>;

/// Why a spline edge has no direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unsaid {
    /// Its faces are of kinds that say it, and the edge is too short for them
    /// to: over its extent they part by nothing past the band, or it is no
    /// longer than its ends stand off them. One that its faces are tangent all
    /// along, and that is not described so, reads the same.
    Short,
    /// One of its faces is a spline's, and what the chart says there does not
    /// decide: it has no one normal at the point (a pole, a crease) or bounds
    /// none about it, the other face has one tangent plane with it and the edge
    /// is a row of neither, or the body holds no image of the edge on it
    /// ([`sides`]).
    BesideASpline,
    /// Its faces are of kinds that say it, and the reading of them does not
    /// decide, for another cause.
    Undecided,
    /// It has no certified curve.
    NoCurve,
    /// A face beside it, or a surface it is described on, does not resolve.
    Corrupt,
    /// One has no surface yet.
    Pending,
}

impl Unsaid {
    /// What it is to a reading of a touch.
    pub(crate) fn touch(self) -> TouchUnread {
        match self {
            Self::Short | Self::BesideASpline | Self::Undecided => {
                TouchUnread::Curved(CurvedUnread::EdgeDirection)
            }
            Self::NoCurve => TouchUnread::Curved(CurvedUnread::Unreadable),
            Self::Corrupt => TouchUnread::Corrupt,
            Self::Pending => TouchUnread::PendingFace,
        }
    }
}

/// What a face is near the point, as the direction reads it.
///
/// **A stretched quadric's** (a spheroid's, an elliptic cylinder's) normal off
/// the surface is no foot's: its level sets are not its parallels. Let `m` be its
/// shortest semi-axis and `M` its longest, `G = (|x/semi-axes|² − 1)/2`, `g` its
/// gradient, and `δ` the point's distance from it, under `R = m²/M`, its least
/// radius of curvature. `G`'s Hessian is at most `1/m²` and `|g| ≥ 1/M` on the
/// surface, so:
///
/// - within `ball` of the point `g`'s direction turns by at most
///   `1/(R − ball)` per metre, the turning that is read;
/// - the residual `G/|g|` is `δ` to first order and at least half of it;
/// - the normal read, the residual's gradient, stands off `g`'s direction by
///   `δ/R` to first order. The distance read is twice the residual, so the edge
///   is taken to stand twice as far off as it does, and what is charged for the
///   normal's turning on the way to it holds this too.
struct Sheet<'a, T: Real> {
    on: On<'a, T>,
    /// Its unit normal, either way: an implicit surface's at the point's
    /// foot, a chart's at the edge's image.
    normal: Vec3<T>,
}

/// The surface a [`Sheet`] is of.
enum On<'a, T: Real> {
    /// One with an implicit form.
    Implicit(&'a geom::Surface<T>),
    /// A spline's chart.
    Chart {
        chart: &'a geom::NurbsSurface<T>,
        /// The edge's image on it, on the edge's own parameter.
        image: &'a geom_brep::Pcurve<T>,
        /// What names the point's image in the chart's knot domain, where it
        /// is past a seam: whole periods, added to every image. So the sheet
        /// is the net about the point, and past the net's end its extension.
        lap: Vec2<T>,
        /// A length no more than the chart's least radius of curvature
        /// anywhere within it of the point.
        arm: T,
    },
}

/// One of the two faces that an edge is the meeting of ([`sides`]).
struct Side<'a, T: Real> {
    key: crate::SurfaceKey,
    surface: &'a geom::Surface<T>,
    /// The edge's image on it, where the body holds one.
    image: Option<&'a geom_brep::Pcurve<T>>,
}

/// How often the stretch that the spline's way is read over is halved before
/// the edge is left undecided.
// work-bound: cap — the edge has no direction, and the touch is left open as `CurvedUnread::EdgeDirection`
const HALVINGS: i32 = 64;

impl<'a, T: Decide> Sheet<'a, T> {
    /// `surface` at `p`. One with no implicit form reads poison, which
    /// every premise below refuses.
    fn at(surface: &'a geom::Surface<T>, p: Point3<T>) -> Self {
        Self {
            on: On::Implicit(surface),
            normal: geom_brep::implicit_gradient(surface, p).normalize(),
        }
    }

    /// An upper bound on the distance from the surface of `q`, the point of
    /// the edge's carrier at `t`. The implicit residual is the distance `δ`
    /// to first order, and no less than half of it wherever `q` is no farther
    /// inside than the radius. A chart holds the edge's image, and `q` is no
    /// farther from the chart than from that.
    fn off(&self, q: Point3<T>, t: T) -> T {
        match &self.on {
            On::Implicit(surface) => {
                geom_brep::implicit_residual(surface, q).abs() * T::from_f64(2.0)
            }
            On::Chart {
                chart, image, lap, ..
            } => {
                let uv = image.eval(t) + *lap;
                (chart.eval(uv.x, uv.y) - q).norm()
            }
        }
    }

    /// An upper bound on how fast the normal turns per metre anywhere in
    /// the ball of radius `ball` about `p`, over the surface's parallels
    /// there too; `None` where the ball reaches a centre of curvature.
    fn turning(&self, p: Point3<T>, ball: T) -> Option<T> {
        let radius = match &self.on {
            On::Implicit(surface) => geom_brep::one_sheet_radius(surface, p, ball),
            On::Chart { arm, .. } => *arm,
        };
        structure_ascends(ball, radius).then(|| T::one() / (radius - ball))
    }
}

impl<'a, T: geom_brep::ScalarLanes> Sheet<'a, T> {
    /// The face `side` at `p`, the point of its edge's carrier at `t`.
    ///
    /// # Errors
    ///
    /// [`Unsaid::BesideASpline`] for a spline face [`Self::on_chart`] does not
    /// read, or that holds no image of the edge.
    fn of(side: &Side<'a, T>, (p, t): (Point3<T>, T), band: Band) -> Result<Self, Unsaid> {
        let Some(chart) = side.surface.spline_chart() else {
            return Ok(Self::at(side.surface, p));
        };
        side.image
            .and_then(|image| Self::on_chart(chart, image, (p, t), band))
            .ok_or(Unsaid::BesideASpline)
    }

    /// The sheet of `chart` at `p`, the point at `t` of the edge that `image`
    /// is of. `None` where the chart has no one normal at the image (a pole, a
    /// crease), or bounds none about the point ([`arm_short_of_creases`]).
    fn on_chart(
        chart: &'a geom::NurbsSurface<T>,
        image: &'a geom_brep::Pcurve<T>,
        (p, t): (Point3<T>, T),
        band: Band,
    ) -> Option<Self> {
        let on = image.eval(t);
        let uv = on_the_net(chart, on, band);
        let net = geom::cover::Cover::net(chart.control().to_vec());
        let reach = geom_brep::ExtentBall::of_cover_from(net.as_ref(), p).lever();
        let (normal, _) = geom_brep::chart_point_normal(
            chart,
            geom_brep::FaceSense::ALONG,
            (uv.x, uv.y),
            p,
            reach,
            crate::face_normal::FaceNormalRead::OnSpline,
            band,
        )
        .ok()?;
        let arm = arm_short_of_creases(chart, p, reach.length())?;
        Some(Self {
            normal: normal.vec(),
            on: On::Chart {
                chart,
                image,
                lap: uv - on,
                arm,
            },
        })
    }
}

/// **A length no more than `chart`'s least radius of curvature anywhere
/// within it of `p`**, off the certified bounds on the chart's cells
/// ([`geom_brep::ValueLanes::chart_arm_short_of_creases`]), over the `whole`
/// chart's reach, or as much of it as no crease lies within. `None` where the
/// cells at `p` bound none.
fn arm_short_of_creases<T: geom_brep::ScalarLanes>(
    chart: &geom::NurbsSurface<T>,
    p: Point3<T>,
    whole: T,
) -> Option<T> {
    let value = Real::without_tangent;
    let (chart, p) = (chart.value_view(), p.map(value));
    <T as geom_brep::ValueLanes>::chart_arm_short_of_creases(&chart, p, value(whole))
        .ok()
        // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a bound: the
        // chart's arm, a length read on the value channel, weighs an error at `T`.
        .map(T::from_f64)
}

/// **What says the direction of a spline edge at a point of it**, read once
/// for either way along it ([`Self::toward`]).
enum Says<'a, T: Real> {
    /// Its two faces, each ending at a row of its own net: the way its
    /// parameter runs, and what the two rows part by.
    Rows(Heading<T>),
    /// Its two faces where they meet, over its extent.
    Faces {
        sheets: [Sheet<'a, T>; 2],
        rows: Rows<T>,
        carrier: &'a geom::Curve3<T>,
        extent: Lever<T>,
    },
}

/// Along each of an edge's two faces, the unit the way the edge's parameter
/// runs where the edge is a row of that face's net, and what the row turns by
/// there ([`row_way`]).
type Rows<T> = [Option<(UnitVec3<T>, T)>; 2];

impl<'a, T: geom_brep::ScalarLanes> Says<'a, T> {
    /// What says it of edge `e` at `p`, the point of its carrier at `t`;
    /// `None` where the carrier's own tangent stands ([`edge_direction`]).
    ///
    /// # Errors
    ///
    /// As [`edge_direction`], but the way's.
    fn of(
        body: &'a Body<T>,
        e: EdgeKey,
        (p, t): (Point3<T>, T),
        band: Band,
    ) -> Result<Option<Self>, Unsaid> {
        let edge = body.edge(e).ok_or(Unsaid::Corrupt)?;
        let curve = edge.certified().ok_or(Unsaid::NoCurve)?;
        let carrier = curve.carrier();
        if !is_fitted(carrier) {
            return Ok(None);
        }
        let (t0, t1) = curve.params();
        let extent = geom_brep::edge_extent_inf(carrier, t0, t1);
        let [f, g] = &sides(body, e, curve.description())?;
        let rows = [f, g].map(|side| {
            row_way(
                side.surface.spline_chart()?,
                side.image?,
                (t, [t0, t1]),
                (extent, band),
            )
        });
        if let Some(along) = one_row(rows, extent, band) {
            return Ok(Some(Self::Rows(along)));
        }
        if f.key == g.key || kind_is_silent([f.surface, g.surface], curve.description(), p, band)? {
            return Ok(None);
        }
        let sheets = [Sheet::of(f, (p, t), band)?, Sheet::of(g, (p, t), band)?];
        Ok(Some(Self::Faces {
            sheets,
            rows,
            carrier,
            extent,
        }))
    }

    /// The direction from `p`, the point at `t`, toward the parameter `far`.
    fn toward(&self, p: Point3<T>, (t, far): (T, T), band: Band) -> Result<Heading<T>, Unsaid> {
        match self {
            Self::Rows(along) => Ok(turned_to(*along, (t, far))),
            Self::Faces {
                sheets,
                rows,
                carrier,
                extent,
            } => along_faces((sheets, *rows), carrier, p, (t, far), (*extent, band)),
        }
    }
}

/// `along`, a direction the way a parameter runs, from `t` toward `far`.
fn turned_to<T: Decide>(along: Heading<T>, (t, far): (T, T)) -> Heading<T> {
    if structure_ascends(far, t) {
        along.reversed()
    } else {
        along
    }
}

/// The chart point `at` by its copy in `chart`'s knot domain, where the chart
/// closes and an edge's image runs past its seam ([`geom_brep::named_in_domain`]).
/// The net's extension past its end is no part of the face.
fn on_the_net<T: Decide>(chart: &geom::NurbsSurface<T>, at: Point2<T>, band: Band) -> Point2<T> {
    let (u, v) = geom_brep::named_in_domain(chart, (at.x, at.y), band);
    Point2::new(u, v)
}

/// **The way that the edge of `image`, over the parameters `ends`, runs at
/// `t`, where the image is a row of `chart`**: the chart's own derivative along
/// the row, on the edge's parameter, and what it turns by at the point. A row
/// is a curve of the chart's net, and no fit to it, so its slope is the face's
/// as its place is. `None` for any other image, a row that does not move
/// there, or one within the band of a value where the chart along it is only
/// continuous, across which it has two.
///
/// At the seam of a chart that closes along the row, the row has the slope of
/// each end of the net on the side of `t` that the edge lies on. An edge that
/// passes the seam has both, and what they part by is what it turns by: `None`
/// where that is more than the band's zero over the edge's extent.
fn row_way<T: Decide>(
    chart: &geom::NurbsSurface<T>,
    image: &geom_brep::Pcurve<T>,
    (t, ends): (T, [T; 2]),
    (extent, band): (Lever<T>, Band),
) -> Option<(UnitVec3<T>, T)> {
    use geom_brep::ChartAxis;
    let geom_brep::HeldLine { line, .. } = image.held_line()?;
    let (_, rate) = image.iso_line_form()?;
    let at = on_the_net(chart, image.eval(t), band);
    let way = |at: Point2<T>| {
        let jet = chart.ders(at.x, at.y);
        let (way, _) = (jet.du * rate.x + jet.dv * rate.y)
            .checked_direction()
            .ok()?;
        Some(UnitVec3::along(way))
    };
    let jet = chart.ders(at.x, at.y);
    // The channel that the row runs along: the one it does not hold.
    let (runs, knots, x, rises, speed) = match line.axis {
        ChartAxis::V => (ChartAxis::U, chart.knot_values_u(), at.x, rate.x, jet.du),
        ChartAxis::U => (ChartAxis::V, chart.knot_values_v(), at.y, rate.y, jet.dv),
    };
    let clear = band.escalate_width().at::<T>();
    let speed = speed.norm();
    let off = |k: T| structure_ascends(clear, (x - k).abs() * speed);
    if !(knots.crease_values().iter()).all(|&k| off(k)) {
        return None;
    }
    let (lo, hi) = knots.domain();
    if (off(lo) && off(hi)) || !geom_brep::spline_net_closes(chart, runs, band) {
        return Some((way(at)?, T::zero()));
    }
    let on = |x: T| match runs {
        ChartAxis::U => way(Point2::new(x, at.y)),
        ChartAxis::V => way(Point2::new(at.x, x)),
    };
    // The end of the net that the edge lies by before `t`, and after it.
    let by = if structure_ascends(T::zero(), rises) {
        [hi, lo]
    } else {
        [lo, hi]
    };
    let [before, after] =
        ends.map(|end| structure_ascends(clear, ((t - end) * rises).abs() * speed));
    match (before, after) {
        (true, false) => Some((on(by[0])?, T::zero())),
        (false, true) => Some((on(by[1])?, T::zero())),
        (false, false) => None,
        (true, true) => {
            let [a, b] = [on(by[0])?, on(by[1])?];
            let part = (a.get() - b.get()).norm();
            structure_ascends(part * extent.length(), band.zero_width().at::<T>())
                .then_some((a, part))
        }
    }
}

/// **The one direction of an edge that is a row of both its faces' nets**:
/// each face ends at its own row, so an edge along both runs as the two do,
/// to within what they part by. `None` where either is no row, or the two
/// part by more than the band's zero over the edge's extent.
fn one_row<T: Decide>(rows: Rows<T>, extent: Lever<T>, band: Band) -> Option<Heading<T>> {
    let [Some((a, turns)), Some((b, bends))] = rows else {
        return None;
    };
    let part = (a.get() - b.get()).norm() + turns + bends;
    structure_ascends(part * extent.length(), band.zero_width().at::<T>()).then_some(Heading {
        dir: a,
        error: Some(DirError::Across {
            turn: part,
            lean: part,
        }),
    })
}

/// **The direction edge `e` runs in at `p`, the point of its carrier at
/// `t`, toward the carrier's parameter `far`**, where its carrier is a
/// spline and its two faces can say it. `Ok(None)` where the carrier's own
/// tangent stands: a line's or a conic's is the edge's, and a spline's is
/// taken beside faces of a kind that cannot say ([`kind_is_silent`]), with no
/// error (*not yet* bounded:
/// `work/censusread/three-kinds-of-edge-keep-a-splines-fitted-slope-with-no-error.md`).
/// The one place where that is decided.
///
/// The two faces are the surfaces that the edge is described as the meeting
/// of, which its certificate holds it to ([`sides`]).
///
/// # Errors
///
/// Where the faces can say and the reading does not decide: [`Unsaid::Short`]
/// where their tangent planes, or the gap between two that are one, part by
/// nothing past the band over the edge's extent, or it is no longer than its
/// ends stand off its faces; [`Unsaid::BesideASpline`] where a spline face is
/// why; else [`Unsaid::Undecided`], no stretch of the spline telling which way
/// it runs.
pub(crate) fn edge_direction<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    (t, far): (T, T),
    band: Band,
) -> Said<T> {
    Says::of(body, e, (p, t), band)?
        .map(|says| says.toward(p, (t, far), band))
        .transpose()
}

/// [`edge_direction`] at a point inside the edge, along its plus half:
/// read toward the edge's end, or, where that does not tell, away from its
/// start.
///
/// # Errors
///
/// As [`edge_direction`].
pub(crate) fn edge_direction_inside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    t: T,
    band: Band,
) -> Said<T> {
    let edge = body.edge(e).ok_or(Unsaid::Corrupt)?;
    let (t0, t1) = edge.certified().ok_or(Unsaid::NoCurve)?.params();
    let Some(says) = Says::of(body, e, (p, t), band)? else {
        return Ok(None);
    };
    says.toward(p, (t, t1), band)
        .or_else(|_| Ok(says.toward(p, (t, t0), band)?.reversed()))
        .map(Some)
}

/// **The unit direction edge `e`'s plus half runs in at `p`, a point of it at
/// `t`**, for a reader that takes a direction alone and reads its signs over
/// the length `arm` gives: [`edge_direction_inside`]'s where the faces say one, as
/// [`sure_over`] holds it, else the carrier's own tangent.
///
/// # Errors
///
/// As [`edge_direction`], and [`Unsaid::Undecided`] where the error is more.
pub(crate) fn course<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    (p, t): (Point3<T>, T),
    arm: impl FnOnce() -> Option<T>,
    band: Band,
) -> Result<Vec3<T>, Unsaid> {
    let Some(said) = edge_direction_inside(body, e, p, t, band)? else {
        let curve = body.edge(e).ok_or(Unsaid::Corrupt)?.certified();
        return Ok(curve.ok_or(Unsaid::NoCurve)?.carrier().deriv(t).normalize());
    };
    sure_over(said, arm, band)
}

/// **`said`'s unit, where no sign read of it over the length `arm` gives is
/// moved by its error past the band's zero**: a sign that the band decides is
/// then the true direction's. For a reader that charges no error of its own.
///
/// # Errors
///
/// [`Unsaid::Undecided`] where the error is more, or no length is given.
pub(crate) fn sure_over<T: Decide>(
    said: Heading<T>,
    arm: impl FnOnce() -> Option<T>,
    band: Band,
) -> Result<Vec3<T>, Unsaid> {
    let sure = said.error.is_none()
        || arm().is_some_and(|arm| {
            let moved = said.error_over(arm).amount() * arm;
            structure_ascends(moved, band.zero_width().at::<T>())
        });
    sure.then(|| said.dir.get()).ok_or(Unsaid::Undecided)
}

/// The surface under `key`.
fn surface<T: Real>(body: &Body<T>, key: crate::SurfaceKey) -> Result<&geom::Surface<T>, Unsaid> {
    body.get_surface(key).map_err(|miss| match miss {
        crate::SurfaceMiss::Stale => Unsaid::Corrupt,
        crate::SurfaceMiss::Pending => Unsaid::Pending,
    })
}

/// **The two faces that edge `e` is the meeting of**: the one place where they
/// are chosen, and the edge's image on each.
///
/// They are the surfaces that the edge is described on, which its certificate
/// holds it to. The faces that it bounds are the same two in a body at rest. In
/// one half cut they need not be: a copy of an edge may bound the cut's own face,
/// or none that has a surface yet, and it still runs as the edge does. An edge
/// described on no two surfaces takes the faces that it bounds.
///
/// **An image is the body's, and not the description's**: it is stored by the
/// half-edge that bounds the face. So a described surface whose face no longer
/// stands beside the edge has none here, and nor has one whose row a cut in
/// progress has dropped or not made yet. A spline's chart is not read there
/// ([`Unsaid::BesideASpline`]); a surface with an implicit form needs no image.
fn sides<'a, T: Real>(
    body: &'a Body<T>,
    e: EdgeKey,
    how: &EdgeDescription<T>,
) -> Result<[Side<'a, T>; 2], Unsaid> {
    let edge = body.get_edge(e).ok_or(Unsaid::Corrupt)?;
    let bounds = [edge.he_plus, edge.he_minus].map(|half| {
        let face = body.face(body.face_of_half_edge(half)?)?;
        Some((face.record().surface, half))
    });
    let keys = match how.pair() {
        Some(pair) => pair.keys(),
        None => {
            let key = |bound: Option<(_, _)>| bound.map(|(key, _)| key).ok_or(Unsaid::Corrupt);
            [key(bounds[0])?, key(bounds[1])?]
        }
    };
    let side = |i: usize| {
        let key = keys[i];
        // Where both are one surface, each half-edge's own.
        let bound = [bounds[i], bounds[1 - i]].into_iter().flatten();
        let half = bound
            .filter(|(of, _)| *of == key)
            .map(|(_, half)| half)
            .next();
        Ok(Side {
            key,
            surface: surface(body, key)?,
            image: half
                .and_then(|half| body.pcurve(half))
                .map(|row| row.pcurve()),
        })
    };
    Ok([side(0)?, side(1)?])
}

/// Whether `carrier` is a spline, whose place alone is certified: neither its
/// slope nor its bend is evidence of the edge's.
pub(crate) fn is_fitted<T: Real>(carrier: &geom::Curve3<T>) -> bool {
    matches!(carrier, geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_))
}

/// Whether a face that `e` is the meeting of is a spline's.
pub(crate) fn beside_a_spline<T: Real>(body: &Body<T>, e: EdgeKey) -> Result<bool, Unsaid> {
    let edge = body.edge(e).ok_or(Unsaid::Corrupt)?;
    let curve = edge.certified().ok_or(Unsaid::NoCurve)?;
    Ok(sides(body, e, curve.description())?
        .into_iter()
        .any(|side| side.surface.spline_chart().is_some()))
}

/// Whether two faces are of a kind that says no direction for an
/// edge between them, whatever is read of them: the edge is described as one
/// along which they are tangent, or whose join they leave open, or `p` is a
/// cone's apex, where the face has no tangent plane.
fn kind_is_silent<T: Decide>(
    faces: [&geom::Surface<T>; 2],
    how: &EdgeDescription<T>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, Unsaid> {
    if matches!(
        how,
        EdgeDescription::TangentIntersection { .. } | EdgeDescription::OnPair { .. }
    ) {
        return Ok(true);
    }
    for surface in faces {
        let geom::Surface::Cone(cone) = surface else {
            continue;
        };
        match cone_point(cone, p, band) {
            Ok(ConePoint::OffAxis) => {}
            Ok(ConePoint::Apex) => return Ok(true),
            Ok(ConePoint::NearAxis) | Err(_) => return Err(Unsaid::Undecided),
        }
    }
    Ok(false)
}

/// [`edge_direction`] of a spline `carrier` between two faces, `sheets`: the
/// unit along the line their tangent planes share, turned toward the spline's
/// place a stretch on; where the two planes read as one, `rows`' own
/// ([`tangent_row`]) or [`along_tangency`].
///
/// `n₁`, `n₂` are the faces' normals at the point, `c = n₁ × n₂`, `r₁`, `r₂`
/// the measured distances of the point off the two, `κ₁`, `κ₂` the most
/// their normals turn within the ball `B`. The true edge passes within
/// `ρ = 2√2·(r₁ + r₂)/|c|` of the point, and its direction there is within
/// `2(κ₁ + κ₂)·ρ/|c|` of `c/|c|`, and the faces' own normals there within
/// `(κ₁ + κ₂)·ρ` of these.
fn along_faces<T: Decide>(
    (sheets, rows): (&[Sheet<'_, T>; 2], Rows<T>),
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (extent, band): (Lever<T>, Band),
) -> Result<Heading<T>, Unsaid> {
    let cross = sheets[0].normal.cross(sheets[1].normal);
    let sin = cross.norm();
    // Whether the two tangent planes cross, decided before anything divides by
    // the sine they cross at: how far apart the normals stand over the edge's
    // extent, taken either way, which is that sine where it is small.
    let normals = sheets.each_ref().map(|s| UnitVec3::along(s.normal));
    let stands = |w: UnitVec3<T>| {
        metric::settle_at_arm(
            (LinkRead::Plane, LinkRead::PlaneStraddle),
            geom_brep::LeverBounds::Exact(extent),
            |l| metric::Distance::apart_at(normals[0], w, l),
            Reading::plain(band),
        )
        .map(|d| d.sign)
    };
    match (stands(normals[1]), stands(normals[1].reversed())) {
        (Ok(Sign::Zero), _) | (_, Ok(Sign::Zero)) => {
            if let Some(along) = tangent_row(sheets, rows) {
                return Ok(turned_to(along, (t, far)));
            }
            return along_tangency(sheets, carrier, p, (t, far), (extent, band));
        }
        (Ok(_), Ok(_)) => {}
        (Err(_), _) | (_, Err(_)) => return Err(Unsaid::Short),
    }
    let line = UnitVec3::along(cross);
    let near = |q: Point3<T>, t: T| {
        (sheets[0].off(q, t) + sheets[1].off(q, t)) * T::from_f64(8.0).sqrt() / sin
    };
    let here = near(p, t);
    let start = (carrier.eval(t) - p).norm();
    // Whether the whole of it is no longer than its two ends stand off the
    // faces' edge, by the premise below: no stretch of it is, then.
    let whole = geom::carrier_speed::length_hi(carrier, t, far) + start;
    let stands_off = (here + near(carrier.eval(far), far)) * T::from_f64(4.0);
    let short = structure_ascends(whole, stands_off);
    let mut to = far;
    for _ in 0..HALVINGS {
        let q = carrier.eval(to);
        let there = near(q, to);
        let stretch = geom::carrier_speed::length_hi(carrier, t, to) + start;
        let ball = stretch * T::from_f64(2.0);
        to = geom_core::bracket_mid((t, to));
        let [Some(a), Some(b)] = [0, 1].map(|i| sheets[i].turning(p, ball)) else {
            continue;
        };
        // Everywhere in the ball the two normals stand near enough to
        // these for the faces to meet there in one strand, whose direction
        // stays within a half of `line`.
        let turned = (a + b) * ball;
        if !structure_ascends(turned * T::from_f64(4.0), sin)
            || !structure_ascends((here + there) * T::from_f64(4.0), stretch)
        {
            continue;
        }
        // The strand's points nearest `p` and `q` stand apart along `line`
        // as `p` and `q` do.
        let along = (q - p).dot(line.get());
        let dir = if structure_ascends(here + there, along) {
            line
        } else if structure_ascends(along, -(here + there)) {
            line.reversed()
        } else {
            continue;
        };
        let lean = (a + b) * here;
        let turn = lean * T::from_f64(2.0) / sin;
        return Ok(Heading {
            dir,
            error: Some(DirError::Across { turn, lean }),
        });
    }
    Err(if short {
        Unsaid::Short
    } else if sheets.iter().any(|s| matches!(s.on, On::Chart { .. })) {
        Unsaid::BesideASpline
    } else {
        Unsaid::Undecided
    })
}

/// **The direction of an edge that is a row of one of two faces tangent at
/// the point**: that face ends at its row, and the other runs on from it in
/// the same plane, so the edge is the row. Its error is what the row leaves
/// the two planes by, and what two rows part by.
fn tangent_row<T: Decide>(sheets: &[Sheet<'_, T>; 2], rows: Rows<T>) -> Option<Heading<T>> {
    let [a, b] = rows;
    let (dir, _) = a.or(b)?;
    let turns = [a, b].map(|row| row.map_or(T::zero(), |(_, turns)| turns));
    let part = a
        .zip(b)
        .map_or(T::zero(), |((a, _), (b, _))| (a.get() - b.get()).norm())
        + turns[0]
        + turns[1];
    let lean = sheets
        .iter()
        .fold(part, |off, s| off + s.normal.dot(dir.get()).abs());
    Some(Heading {
        dir,
        error: Some(DirError::Across { turn: lean, lean }),
    })
}

/// **The gap between two faces that have one tangent plane at the point**,
/// to second order: how far the second stands past the first along their
/// normal `m`, per arc length squared, as a form on that plane.
struct Gap<'a, T: Real> {
    surfaces: [&'a geom::Surface<T>; 2],
    p: Point3<T>,
    m: Vec3<T>,
}

/// A [`Gap`] along a unit of the plane, across it, and between the two.
struct Form<T> {
    along: T,
    between: T,
    across: T,
}

impl<'a, T: Decide> Gap<'a, T> {
    /// `None` beside a chart, whose cells bound its curvature and not how
    /// fast that changes: nothing says how far off the point its form holds.
    fn of(sheets: &[Sheet<'a, T>; 2], p: Point3<T>) -> Option<Self> {
        let m = sheets[0].normal;
        let [On::Implicit(a), On::Implicit(b)] = sheets.each_ref().map(|s| &s.on) else {
            return None;
        };
        let surfaces = [*a, *b];
        Some(Self { surfaces, p, m })
    }

    /// The form in the frame of `u`, a unit of the plane.
    fn along(&self, u: Vec3<T>) -> Form<T> {
        let w = self.m.cross(u);
        let gap = |a: Vec3<T>, b: Vec3<T>| {
            // The second fundamental form of the surface as the graph it is
            // over the plane, along `m`.
            let bend = |i: usize| {
                let hessian = geom_brep::implicit_hessian(self.surfaces[i], self.p);
                let gradient = geom_brep::implicit_gradient(self.surfaces[i], self.p);
                geom_brep::graph_acceleration(a.dot(hessian * b), gradient, self.m)
            };
            bend(1) - bend(0)
        };
        Form {
            along: gap(u, u),
            between: gap(u, w),
            across: gap(w, w),
        }
    }
}

impl<T: Decide> Form<T> {
    /// The lesser of its two extremes over the units of the plane, positive
    /// where they are of opposite sign: one number in every frame.
    fn lesser_bulge(&self) -> T {
        let half = T::from_f64(0.5);
        let mean = (self.along + self.across) * half;
        let apart = (self.along - self.across) * half;
        (apart.powi(2) + self.between.powi(2)).sqrt() - mean.abs()
    }

    /// Its slope across either line on which it is zero.
    fn slope(&self) -> T {
        (self.between.powi(2) - self.along * self.across).sqrt()
    }

    /// The root of `along + 2·between·s + across·s²` nearest zero: how far
    /// across the frame's unit the zero line by it lies. `None` where neither
    /// line is nearer.
    fn zero_by(&self) -> Option<T> {
        let reach = if structure_ascends(T::zero(), self.between) {
            self.between + self.slope()
        } else if structure_ascends(self.between, T::zero()) {
            self.between - self.slope()
        } else {
            return None;
        };
        Some(-(self.along / reach))
    }
}

/// **[`along_faces`] where the two faces have one tangent plane at the
/// point, as the band reads it over the edge's extent**: the edge runs along
/// one of the two lines of the plane on which the [`Gap`] between the faces is
/// zero, the one that the spline's place a stretch on lies by ([`arm_by`]).
/// [`Unsaid::BesideASpline`] beside a spline face ([`Gap::of`]), and
/// [`Unsaid::Short`] where the gap is not decided to take both signs over the
/// extent: an edge too short to tell, or one that two faces are tangent along
/// and that is not described so ([`kind_is_silent`]). So is one over the whole
/// of which the gap is no more than [`arm_by`] charges it with, its cubic term
/// aside.
///
/// `λ` is the gap's lesser bulge, `Λ` its slope across either line, `r` the
/// point's distances off the faces and `τ` the sine between their planes. The
/// true edge stands, a stretch `L` on, within `2(r/L + τ)/Λ` of the line. The
/// argument is `crates/topo/src/link/README.md`'s ("Two faces tangent at the
/// point").
fn along_tangency<T: Decide>(
    sheets: &[Sheet<'_, T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    reach: (T, T),
    (extent, band): (Lever<T>, Band),
) -> Result<Heading<T>, Unsaid> {
    let gap = Gap::of(sheets, p).ok_or(Unsaid::BesideASpline)?;
    let m = gap.m;
    let bulge = gap.along(m.orthonormal_basis().0).lesser_bulge();
    let (first, second) = (
        UnitVec3::along(m),
        UnitVec3::along(sheets[1].normal.turned_toward(m)),
    );
    let crosses = metric::settle_charged_at_arm(
        (LinkRead::SecondOrder, LinkRead::SecondOrderStraddle),
        geom_brep::LeverBounds::Exact(extent),
        band,
        |l| {
            let bulges = metric::Distance::departure(metric::Departure::Parted(m * bulge), m, l);
            let parts = metric::Distance::apart_at(first, second, l);
            (bulges, Reading::plain(band).charged(parts))
        },
    );
    match crosses.map(|d| d.sign) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero) | Err(_) => return Err(Unsaid::Short),
        // The faces part to one side all round the point, so no edge of that
        // length lies on both.
        Ok(Sign::Negative) => return Err(Unsaid::Undecided),
    }
    let two = T::from_f64(2.0);
    let here = sheets[0].off(p, reach.0) + sheets[1].off(p, reach.0);
    let tilt = m.cross(sheets[1].normal).norm();
    let read = (bulge, here, tilt, band);
    let by = arm_by((sheets, &gap), carrier, reach, read).ok_or_else(|| {
        let (t, far) = reach;
        let whole = geom::carrier_speed::length_hi(carrier, t, far) + (carrier.eval(t) - p).norm();
        let charged = here + strays(band) + tilt * whole * two;
        let gap = bulge * whole.powi(2) * T::from_f64(0.5);
        if structure_ascends(gap, charged * two) {
            Unsaid::Short
        } else {
            Unsaid::Undecided
        }
    })?;
    let form = gap.along(by);
    let across = form.zero_by().ok_or(Unsaid::Undecided)?;
    let slope = form.slope();
    Ok(Heading {
        dir: UnitVec3::along(by + m.cross(by) * across),
        error: Some(DirError::Within {
            area: here * two / slope,
            length: tilt * two / slope,
        }),
    })
}

/// What two faces of one tangent plane can stand apart by along their normal at
/// a point wherever a spline between them is: it lies within the band's zero of
/// each, and [`arm_by`]'s `third` keeps the normals within a radian of that one,
/// whose secant is under two.
fn strays<T: Decide>(band: Band) -> T {
    band.zero_width().at::<T>() * T::from_f64(4.0)
}

/// **The unit of the common plane that the spline leaves `p` by**
/// ([`along_tangency`]): toward its place a stretch on, the shortest of the
/// halved stretches at which that place is decided to lie by one of the four
/// half-lines on which the gap is zero. All are tried: one that ends between
/// two of the four, or is too long to be read, ends nothing.
fn arm_by<T: Decide>(
    (sheets, gap): (&[Sheet<'_, T>; 2], &Gap<'_, T>),
    carrier: &geom::Curve3<T>,
    (t, far): (T, T),
    (bulge, here, tilt, band): (T, T, T, Band),
) -> Option<Vec3<T>> {
    let (p, m) = (gap.p, gap.m);
    let (half, two) = (T::from_f64(0.5), T::from_f64(2.0));
    let strays = strays(band);
    let start = (carrier.eval(t) - p).norm();
    let mut to = far;
    let mut by = None;
    for _ in 0..HALVINGS {
        let q = carrier.eval(to);
        let on = q - p;
        let on = on - m * m.dot(on);
        let run = on.norm();
        let stretch = geom::carrier_speed::length_hi(carrier, t, to) + start;
        to = geom_core::bracket_mid((t, to));
        // A quadric's or a torus's third order is no more than the square of
        // its curvature.
        let [Some(x), Some(y)] =
            [0, 1].map(|i: usize| Some(sheets[i].turning(p, stretch * two)?.powi(2)))
        else {
            continue;
        };
        // What the gap can read past its form anywhere on the way to `q`. At
        // the shortest stretch that passes, `here`, the planes' part and
        // `third` are each no more than about `strays`: the argument needs
        // them, and no row can tell one from it.
        let third = (x + y) * stretch.powi(3) * half;
        let past = here + strays + tilt * stretch * two + third;
        let unit = UnitVec3::along(on).get();
        if structure_ascends(past * two, bulge * run.powi(2) * half)
            && structure_ascends(gap.along(unit).along.abs() * two, bulge)
            && structure_ascends(stretch, run * two)
        {
            by = Some(unit);
        }
    }
    by
}

#[cfg(test)]
#[path = "ground_rows.rs"]
mod rows;

#[cfg(test)]
#[path = "ground_chart_rows.rs"]
mod chart_rows;
