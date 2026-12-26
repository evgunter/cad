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
type Said<T> = Result<Option<Heading<T>>, Unsaid>;

/// Why a spline edge has no direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unsaid {
    /// Its faces are of kinds that say it, and the edge is too short for them
    /// to: over its extent they part by nothing past the band, or it is no
    /// longer than its ends stand off them. One that its faces are tangent all
    /// along, and that is not described so, reads the same.
    Short,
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
            Self::Short | Self::Undecided => TouchUnread::Curved(CurvedUnread::EdgeDirection),
            Self::NoCurve => TouchUnread::Curved(CurvedUnread::Unreadable),
            Self::Corrupt => TouchUnread::Corrupt,
            Self::Pending => TouchUnread::PendingFace,
        }
    }
}

/// What a face's surface is near the point, as the direction reads it.
struct Sheet<'a, T: Real> {
    surface: &'a geom::Surface<T>,
    /// Its unit normal at the point's foot, either way.
    normal: Vec3<T>,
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
            surface,
            normal: geom_brep::implicit_gradient(surface, p).normalize(),
        }
    }

    /// An upper bound on `q`'s distance from the surface. The implicit
    /// residual is the distance `δ` to first order, and no less than half
    /// of it wherever `q` is no farther inside than the radius.
    fn off(&self, q: Point3<T>) -> T {
        geom_brep::implicit_residual(self.surface, q).abs() * T::from_f64(2.0)
    }

    /// An upper bound on how fast the normal turns per metre anywhere in
    /// the ball of radius `ball` about `p`, over the surface's parallels
    /// there too; `None` where the ball reaches a centre of curvature.
    fn turning(&self, p: Point3<T>, ball: T) -> Option<T> {
        let radius = geom_brep::one_sheet_radius(self.surface, p, ball);
        structure_ascends(ball, radius).then(|| T::one() / (radius - ball))
    }
}

/// **The direction edge `e` runs in at `p`, the point of its carrier at
/// `t`, toward the carrier's parameter `far`**, where its carrier is a
/// spline and its two faces can say it. `Ok(None)` where the carrier's own
/// tangent stands: a line's or a conic's is the edge's, and a spline's is
/// taken between faces of a kind that cannot say (one surface, a spline's, an
/// apex, or two that the edge is described as tangent along), with no error
/// (*not yet* bounded:
/// `work/censusread/a-wedge-beside-a-spline-face-is-read-by-its-edges-fitted-slope.md`).
/// The one place where that is decided.
///
/// The two faces are the surfaces that the edge is described as the meeting
/// of, which its certificate holds it to. An edge described otherwise takes
/// the two that it bounds.
///
/// # Errors
///
/// Where the faces can say and the reading does not decide: [`Unsaid::Short`]
/// where their tangent planes, or the gap between two that are one, part by
/// nothing past the band over the edge's extent, or it is no longer than its
/// ends stand off its faces; else [`Unsaid::Undecided`], no stretch of the
/// spline telling which way it runs.
pub(crate) fn edge_direction<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    (t, far): (T, T),
    band: Band,
) -> Said<T> {
    let edge = body.edge(e).ok_or(Unsaid::Corrupt)?;
    let curve = edge.certified().ok_or(Unsaid::NoCurve)?;
    let carrier = curve.carrier();
    if !is_fitted(carrier) {
        return Ok(None);
    }
    let [(f, first), (g, second)] = match curve.description() {
        EdgeDescription::Intersection { pair, .. } => {
            let [f, g] = pair.keys();
            [(f, surface(body, f)?), (g, surface(body, g)?)]
        }
        // One along which its faces are tangent, or whose join they leave open.
        EdgeDescription::TangentIntersection { .. } | EdgeDescription::OnPair { .. } => {
            return Ok(None);
        }
        EdgeDescription::Chart(_) | EdgeDescription::Scaffold(_) => beside(body, e)?,
    };
    let faces = [first, second];
    if f == g || faces.iter().any(|s| s.spline_chart().is_some()) || at_an_apex(faces, p, band)? {
        return Ok(None);
    }
    let (t0, t1) = curve.params();
    let extent = geom_brep::edge_extent_inf(carrier, t0, t1);
    along_faces(faces, carrier, p, (t, far), (extent, band))
}

/// [`edge_direction`] at a point inside the edge, along its plus half:
/// read toward the edge's end, or, where that does not tell, away from its
/// start.
///
/// # Errors
///
/// As [`edge_direction`].
pub(crate) fn edge_direction_inside<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    t: T,
    band: Band,
) -> Said<T> {
    let edge = body.edge(e).ok_or(Unsaid::Corrupt)?;
    let (t0, t1) = edge.certified().ok_or(Unsaid::NoCurve)?.params();
    match edge_direction(body, e, p, (t, t1), band) {
        Err(_) => Ok(edge_direction(body, e, p, (t, t0), band)?.map(Heading::reversed)),
        ahead => ahead,
    }
}

/// **The unit direction edge `e`'s plus half runs in at `p`, a point of it at
/// `t`**, for a reader that takes a direction alone and reads its signs over
/// the length `arm` gives: [`edge_direction_inside`]'s where the faces say one, as
/// [`sure_over`] holds it, else the carrier's own tangent.
///
/// # Errors
///
/// As [`edge_direction`], and [`Unsaid::Undecided`] where the error is more.
pub(crate) fn course<T: Decide>(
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

/// The surfaces of `e`'s two faces, each with its key.
fn beside<T: Real>(
    body: &Body<T>,
    e: EdgeKey,
) -> Result<[(crate::SurfaceKey, &geom::Surface<T>); 2], Unsaid> {
    let (f, g) = crate::readback::edge_sides(body, e)
        .map_err(|_| Unsaid::Corrupt)?
        .faces();
    let of = |f: FaceKey| {
        let key = body.face(f).ok_or(Unsaid::Corrupt)?.record().surface;
        Ok((key, surface(body, key)?))
    };
    Ok([of(f)?, of(g)?])
}

/// Whether `carrier` is a spline, whose place alone is certified: neither its
/// slope nor its bend is evidence of the edge's.
pub(crate) fn is_fitted<T: Real>(carrier: &geom::Curve3<T>) -> bool {
    matches!(carrier, geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_))
}

/// Whether a face beside `e` is a spline's, whose normal has no bound here on
/// how it turns.
pub(crate) fn beside_a_spline<T: Real>(body: &Body<T>, e: EdgeKey) -> Result<bool, Unsaid> {
    let sides = beside(body, e)?;
    Ok(sides.into_iter().any(|(_, s)| s.spline_chart().is_some()))
}

/// Whether `p` is the apex of one of two analytic faces, where that face has
/// no tangent plane.
fn at_an_apex<T: Decide>(
    faces: [&geom::Surface<T>; 2],
    p: Point3<T>,
    band: Band,
) -> Result<bool, Unsaid> {
    for surface in faces {
        let axis = match surface {
            geom::Surface::Cone { frame, .. } => geom::Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            },
            _ => continue,
        };
        match cone_point(axis, p, band) {
            Ok(ConePoint::OffAxis) => {}
            Ok(ConePoint::Apex) => return Ok(true),
            Ok(ConePoint::NearAxis) | Err(_) => return Err(Unsaid::Undecided),
        }
    }
    Ok(false)
}

/// [`edge_direction`] of a spline `carrier` between two analytic `faces`: the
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
    faces: [&geom::Surface<T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (extent, band): (Lever<T>, Band),
) -> Said<T> {
    let sheets = faces.map(|surface| Sheet::at(surface, p));
    let cross = sheets[0].normal.cross(sheets[1].normal);
    let sin = cross.norm();
    // Whether the two tangent planes cross, decided before anything divides by
    // the sine they cross at: how far apart the normals stand over the edge's
    // extent, taken either way, which is that sine where it is small.
    let normals = sheets.each_ref().map(|s| UnitVec3::squared(s.normal));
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
            return along_tangency(&sheets, carrier, p, (t, far), (extent, band));
        }
        (Ok(_), Ok(_)) => {}
        (Err(_), _) | (_, Err(_)) => return Err(Unsaid::Short),
    }
    let line = UnitVec3::squared(cross);
    let near = |q: Point3<T>| (sheets[0].off(q) + sheets[1].off(q)) * T::from_f64(8.0).sqrt() / sin;
    let here = near(p);
    let start = (carrier.eval(t) - p).norm();
    // Whether the whole of it is no longer than its two ends stand off the
    // faces' edge, by the premise below: no stretch of it is, then.
    let whole = geom::carrier_speed::length_hi(carrier, t, far) + start;
    let stands_off = (here + near(carrier.eval(far))) * T::from_f64(4.0);
    let short = structure_ascends(whole, stands_off);
    let mut to = far;
    for _ in 0..HALVINGS {
        let q = carrier.eval(to);
        let there = near(q);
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
    Err(if short {
        Unsaid::Short
    } else {
        Unsaid::Undecided
    })
}

/// **The gap between two faces that have one tangent plane at the point**,
/// to second order: how far the second stands past the first along their
/// normal `m`, per arc length squared, as a form on that plane.
struct Gap<T: Real> {
    m: Vec3<T>,
    /// Each face's gradient and Hessian there.
    jets: [(Vec3<T>, geom_core::Mat3<T>); 2],
}

/// A [`Gap`] along a unit of the plane, across it, and between the two.
struct Form<T> {
    along: T,
    between: T,
    across: T,
}

impl<T: Decide> Gap<T> {
    fn of(sheets: &[Sheet<'_, T>; 2], p: Point3<T>) -> Self {
        let jet = |s: &Sheet<'_, T>| {
            (
                geom_brep::implicit_gradient(s.surface, p),
                geom_brep::implicit_hessian(s.surface, p),
            )
        };
        Self {
            m: sheets[0].normal,
            jets: sheets.each_ref().map(jet),
        }
    }

    /// The form in the frame of `u`, a unit of the plane.
    fn along(&self, u: Vec3<T>) -> Form<T> {
        let w = self.m.cross(u);
        let gap = |a: Vec3<T>, b: Vec3<T>| {
            let bend = |&(g, h): &(Vec3<T>, geom_core::Mat3<T>)| {
                geom_brep::graph_acceleration(a.dot(h * b), g, self.m)
            };
            bend(&self.jets[1]) - bend(&self.jets[0])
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
/// [`Unsaid::Short`] where the gap is not decided to take both signs over the
/// extent: an edge too short to tell, or one that two faces are tangent along
/// and that is not described so ([`edge_direction`]). So is one over the whole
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
) -> Said<T> {
    let gap = Gap::of(sheets, p);
    let m = gap.m;
    let bulge = gap.along(m.orthonormal_basis().0).lesser_bulge();
    let (first, second) = (
        UnitVec3::squared(m),
        UnitVec3::squared(sheets[1].normal.turned_toward(m)),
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
    let here = sheets[0].off(p) + sheets[1].off(p);
    let tilt = m.cross(sheets[1].normal).norm();
    let read = (bulge, here, tilt, band);
    let by = arm_by(sheets, carrier, p, reach, read).ok_or_else(|| {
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
    Ok(Some(Heading {
        dir: UnitVec3::squared(by + m.cross(by) * across),
        error: Some(DirError::Within {
            area: here * two / slope,
            length: tilt * two / slope,
        }),
    }))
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
    sheets: &[Sheet<'_, T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (bulge, here, tilt, band): (T, T, T, Band),
) -> Option<Vec3<T>> {
    let (gap, m) = (Gap::of(sheets, p), sheets[0].normal);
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
        let [Some(x), Some(y)] = [0, 1].map(|i: usize| sheets[i].turning(p, stretch * two)) else {
            continue;
        };
        // What the gap can read past its form anywhere on the way to `q`. At
        // the shortest stretch that passes, `here`, the planes' part and
        // `third` are each no more than about `strays`: the argument needs
        // them, and no row can tell one from it.
        let third = (x.powi(2) + y.powi(2)) * stretch.powi(3) * half;
        let past = here + strays + tilt * stretch * two + third;
        let unit = UnitVec3::squared(on).get();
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
