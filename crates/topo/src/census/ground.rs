//! **A spline edge's direction, read off its two faces**
//! ([`edge_direction`]).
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
//! one of the two lines along which their gap is zero to second order. The
//! spline is asked only which way it runs, by a place on it and not by a
//! slope. The argument, with what the error returned here bounds, is
//! `crates/topo/src/link/README.md`'s ("A spline edge's direction").

use geom_brep::EdgeDescription;
use geom_core::{Band, Decide, Lever, Point3, Real, Sign, UnitVec3, Vec3, structure_ascends};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::face_normal::{ConePoint, cone_point};
use crate::link::metric::{self, Reading};
use crate::link::{CurvedUnread, DirError, Heading, LinkRead, TouchUnread};

/// A direction, or `None` where the faces are of kinds that do not say one,
/// and the edge's own slope stands ([`edge_direction`]).
type Said<T> = Result<Option<Heading<T>>, TouchUnread>;

/// The faces are of kinds that say the direction, and the reading of it does
/// not decide.
const UNDECIDED: TouchUnread = TouchUnread::Curved(CurvedUnread::EdgeDirection);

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
        /// Its jet at the point's image.
        jet: Box<geom::SurfaceJet<T>>,
        /// A length no more than the chart's least radius of curvature
        /// anywhere within it of the point.
        arm: T,
    },
}

/// A face beside the edge.
struct Beside<'a, T: Real> {
    key: crate::SurfaceKey,
    surface: &'a geom::Surface<T>,
    /// The half-edge that bounds it.
    half: crate::entity::HalfEdgeKey,
}

/// How often the stretch that the spline's way is read over is halved before
/// the edge is left undecided.
// work-bound: cap — the edge has no direction, and the touch is left open as `CurvedUnread::EdgeDirection`
const HALVINGS: i32 = 64;

/// How often the reach that a chart's arm is asked over is halved, to clear a
/// crease, before the chart is taken to have none at the point.
// work-bound: cap — the chart bounds no normal at the point, and the touch is left open as `CurvedUnread::EdgeDirection`
const REACHES: i32 = 64;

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
            On::Chart { chart, image, .. } => {
                let uv = image.eval(t);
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

    /// An upper bound on the surface's third order anywhere in that ball: a
    /// quadric's or a torus's is no more than the square of its curvature.
    /// `None` for a chart, whose cells bound its curvature and not how fast
    /// that changes.
    fn third_order(&self, p: Point3<T>, ball: T) -> Option<T> {
        match &self.on {
            On::Implicit(_) => self.turning(p, ball).map(|k| k.powi(2)),
            On::Chart { .. } => None,
        }
    }

    /// The surface's second fundamental form at the point on `a` and `b` of
    /// its tangent plane, as the graph it is there bends along the unit `m`.
    fn bend(&self, p: Point3<T>, m: Vec3<T>, (a, b): (Vec3<T>, Vec3<T>)) -> T {
        match &self.on {
            On::Implicit(surface) => {
                let hessian = geom_brep::implicit_hessian(surface, p);
                let gradient = geom_brep::implicit_gradient(surface, p);
                geom_brep::graph_acceleration(a.dot(hessian * b), gradient, m)
            }
            On::Chart { jet, .. } => {
                let across = jet.du.cross(jet.dv);
                let area = across.norm_squared();
                let of = |x: Vec3<T>| {
                    (
                        x.cross(jet.dv).dot(across) / area,
                        jet.du.cross(x).dot(across) / area,
                    )
                };
                let ((au, av), (bu, bv)) = (of(a), of(b));
                (jet.duu * (au * bu) + jet.duv * (au * bv + av * bu) + jet.dvv * (av * bv)).dot(m)
            }
        }
    }
}

impl<'a, T: geom_brep::ScalarLanes> Sheet<'a, T> {
    /// The face `side` at `p`, the point of its edge's carrier at `t`.
    ///
    /// # Errors
    ///
    /// [`UNDECIDED`] for a spline face [`Self::on_chart`] does not read, or
    /// that holds no image of the edge.
    fn beside(
        body: &'a Body<T>,
        side: &Beside<'a, T>,
        (p, t): (Point3<T>, T),
        band: Band,
    ) -> Result<Self, TouchUnread> {
        let Some(chart) = side.surface.spline_chart() else {
            return Ok(Self::at(side.surface, p));
        };
        let image = body.pcurve(side.half).ok_or(UNDECIDED)?.pcurve();
        Self::on_chart(chart, image, (p, t), band).ok_or(UNDECIDED)
    }

    /// The sheet of `chart` at `p`, the point at `t` of the edge that `image`
    /// is of. `None` where the chart has no one normal at the image (a pole, a
    /// crease), or bounds none about the point ([`chart_arm`]).
    fn on_chart(
        chart: &'a geom::NurbsSurface<T>,
        image: &'a geom_brep::Pcurve<T>,
        (p, t): (Point3<T>, T),
        band: Band,
    ) -> Option<Self> {
        let uv = image.eval(t);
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
        let jet = Box::new(chart.ders(uv.x, uv.y));
        let arm = chart_arm(chart, p, reach.length())?;
        Some(Self {
            normal: normal.vec(),
            on: On::Chart {
                chart,
                image,
                jet,
                arm,
            },
        })
    }
}

/// **A length no more than `chart`'s least radius of curvature anywhere
/// within it of `p`**, off the certified bounds on the chart's cells
/// ([`geom_brep::ValueLanes::chart_arm`]), over the longest reach, halved from
/// the `whole` chart's, that no crease of it lies within. `None` where the
/// cells at `p` bound none.
fn chart_arm<T: geom_brep::ScalarLanes>(
    chart: &geom::NurbsSurface<T>,
    p: Point3<T>,
    whole: T,
) -> Option<T> {
    let value = Real::without_tangent;
    let (chart, p) = (chart.value_view(), p.map(value));
    let mut reach = value(whole);
    for _ in 0..REACHES {
        match <T as geom_brep::ValueLanes>::chart_arm(&chart, None, p, reach) {
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a bound: the
            // chart's arm, a length read on the value channel, weighs an error at `T`.
            Ok(arm) => return Some(T::from_f64(arm)),
            Err(geom_brep::ChartArmRefusal::CreaseWithinReach) => {
                reach = reach * T::Value::from_f64(0.5);
            }
            Err(_) => return None,
        }
    }
    None
}

/// **The direction edge `e` runs in at `p`, the point of its carrier at
/// `t`, toward the carrier's parameter `far`**, where its carrier is a
/// spline and its two faces can say it. `Ok(None)` where the carrier's own
/// tangent stands: a line's or a conic's is the edge's, and a spline's is
/// taken beside faces of a kind that cannot say ([`kind_is_silent`]), with no
/// error. The one place where that is decided.
///
/// # Errors
///
/// [`CurvedUnread::EdgeDirection`] where the faces can say and the reading
/// does not decide: their tangent planes, or the gap between two that are
/// one, are in band over the edge's extent, a spline face's normal is not
/// bounded about the point, or no stretch of the spline tells which way it
/// runs (it is no longer than its ends stand off its faces).
pub(super) fn edge_direction<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    (t, far): (T, T),
    band: Band,
) -> Said<T> {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let edge = body.edge(e).ok_or(TouchUnread::Corrupt)?;
    let curve = edge.certified().ok_or(unread)?;
    let carrier = curve.carrier();
    if !is_fitted(carrier) {
        return Ok(None);
    }
    let sides = beside(body, e)?;
    let [f, g] = &sides;
    if f.key == g.key || kind_is_silent([f.surface, g.surface], curve.description(), p, band)? {
        return Ok(None);
    }
    let (t0, t1) = curve.params();
    let extent = geom_brep::edge_extent_inf(carrier, t0, t1);
    let sheets = [
        Sheet::beside(body, f, (p, t), band)?,
        Sheet::beside(body, g, (p, t), band)?,
    ];
    along_faces(&sheets, carrier, p, (t, far), (extent, band))
}

/// [`edge_direction`] at a point inside the edge, along its plus half:
/// read toward the edge's end, or, where that does not tell, away from its
/// start.
///
/// # Errors
///
/// As [`edge_direction`].
pub(super) fn edge_direction_inside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    t: T,
    band: Band,
) -> Said<T> {
    let edge = body.edge(e).ok_or(TouchUnread::Corrupt)?;
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let (t0, t1) = edge.certified().ok_or(unread)?.params();
    match edge_direction(body, e, p, (t, t1), band) {
        Err(_) => Ok(edge_direction(body, e, p, (t, t0), band)?.map(Heading::reversed)),
        ahead => ahead,
    }
}

/// `e`'s two faces, its plus half's first.
fn beside<T: Real>(body: &Body<T>, e: EdgeKey) -> Result<[Beside<'_, T>; 2], TouchUnread> {
    let (f, g) = crate::readback::edge_sides(body, e)
        .map_err(|_| TouchUnread::Corrupt)?
        .faces();
    let edge = body.get_edge(e).ok_or(TouchUnread::Corrupt)?;
    let side = |f: FaceKey, half| {
        let face = body.face(f).ok_or(TouchUnread::Corrupt)?;
        let surface = face.surface().map_err(|_| TouchUnread::PendingFace)?;
        Ok(Beside {
            key: face.record().surface,
            surface,
            half,
        })
    };
    Ok([side(f, edge.he_plus)?, side(g, edge.he_minus)?])
}

/// Whether `carrier` is a spline, whose place alone is certified: neither its
/// slope nor its bend is evidence of the edge's.
pub(super) fn is_fitted<T: Real>(carrier: &geom::Curve3<T>) -> bool {
    matches!(carrier, geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_))
}

/// Whether a face beside `e` is a spline's.
pub(super) fn beside_a_spline<T: Real>(body: &Body<T>, e: EdgeKey) -> Result<bool, TouchUnread> {
    let sides = beside(body, e)?;
    Ok(sides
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
) -> Result<bool, TouchUnread> {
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
            Ok(ConePoint::NearAxis) | Err(_) => return Err(UNDECIDED),
        }
    }
    Ok(false)
}

/// [`edge_direction`] of a spline `carrier` between two faces, `sheets`: the
/// unit along the line their tangent planes share, turned toward the spline's
/// place a stretch on; where the two planes read as one, [`along_tangency`].
///
/// `n₁`, `n₂` are the faces' normals at the point, `c = n₁ × n₂`, `r₁`, `r₂`
/// the measured distances of the point off the two, `κ₁`, `κ₂` the most
/// their normals turn within the ball `B`. The true edge passes within
/// `ρ = 2√2·(r₁ + r₂)/|c|` of the point, and its direction there is within
/// `2(κ₁ + κ₂)·ρ/|c|` of `c/|c|`, and the faces' own normals there within
/// `(κ₁ + κ₂)·ρ` of these.
fn along_faces<T: Decide>(
    sheets: &[Sheet<'_, T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (extent, band): (Lever<T>, Band),
) -> Said<T> {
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
            return along_tangency(sheets, carrier, p, (t, far), (extent, band));
        }
        (Ok(_), Ok(_)) => {}
        (Err(_), _) | (_, Err(_)) => return Err(UNDECIDED),
    }
    let line = UnitVec3::along(cross);
    let near = |q: Point3<T>, t: T| {
        (sheets[0].off(q, t) + sheets[1].off(q, t)) * T::from_f64(8.0).sqrt() / sin
    };
    let here = near(p, t);
    let start = (carrier.eval(t) - p).norm();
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
        return Ok(Some(Heading {
            dir,
            error: Some(DirError::Across { turn, lean }),
        }));
    }
    Err(UNDECIDED)
}

/// **The gap between two faces that have one tangent plane at the point**,
/// to second order: how far the second stands past the first along their
/// normal `m`, per arc length squared, as a form on that plane.
struct Gap<'s, 'a, T: Real> {
    sheets: &'s [Sheet<'a, T>; 2],
    p: Point3<T>,
    m: Vec3<T>,
}

/// A [`Gap`] along a unit of the plane, across it, and between the two.
struct Form<T> {
    along: T,
    between: T,
    across: T,
}

impl<'s, 'a, T: Decide> Gap<'s, 'a, T> {
    fn of(sheets: &'s [Sheet<'a, T>; 2], p: Point3<T>) -> Self {
        let m = sheets[0].normal;
        Self { sheets, p, m }
    }

    /// The form in the frame of `u`, a unit of the plane.
    fn along(&self, u: Vec3<T>) -> Form<T> {
        let w = self.m.cross(u);
        let gap = |a: Vec3<T>, b: Vec3<T>| {
            let bend = |i: usize| self.sheets[i].bend(self.p, self.m, (a, b));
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
/// Undecided where the gap is not decided to take both signs over the extent:
/// an edge too short to tell, or one that two faces are tangent along and that
/// is not described so ([`kind_is_silent`]).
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
) -> Said<T> {
    let gap = Gap::of(sheets, p);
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
        Ok(Sign::Zero | Sign::Negative) | Err(_) => return Err(UNDECIDED),
    }
    let two = T::from_f64(2.0);
    let here = sheets[0].off(p, reach.0) + sheets[1].off(p, reach.0);
    let tilt = m.cross(sheets[1].normal).norm();
    let by = arm_by(sheets, carrier, p, reach, (bulge, here, tilt, band)).ok_or(UNDECIDED)?;
    let form = gap.along(by);
    let across = form.zero_by().ok_or(UNDECIDED)?;
    let slope = form.slope();
    Ok(Some(Heading {
        dir: UnitVec3::along(by + m.cross(by) * across),
        error: Some(DirError::Within {
            area: here * two / slope,
            length: tilt * two / slope,
        }),
    }))
}

/// **The unit of the common plane that the spline leaves `p` by**
/// ([`along_tangency`]): toward its place a stretch on, the shortest of the
/// halved stretches at which that place is decided to lie by one of the four
/// half-lines on which the gap is zero. All are tried: one that ends between
/// two of the four, or is too long to be read, ends nothing.
fn arm_by<T: Decide>(
    sheets: &[Sheet<'_, T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (bulge, here, tilt, band): (T, T, T, Band),
) -> Option<Vec3<T>> {
    let (gap, m) = (Gap::of(sheets, p), sheets[0].normal);
    let (half, two) = (T::from_f64(0.5), T::from_f64(2.0));
    // What the faces can stand apart by along `m` wherever the spline is:
    // it lies within the band's zero of each, and `third` below keeps the
    // normals within a radian of `m`, whose secant is under two.
    let strays = band.zero_width().at::<T>() * T::from_f64(4.0);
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
        let [Some(x), Some(y)] = [0, 1].map(|i: usize| sheets[i].third_order(p, stretch * two))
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
