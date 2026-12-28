//! **A spline edge's direction, read off its two faces**
//! ([`spline_direction`]).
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
//! their tangent planes share, and the spline is asked only which way
//! along that line it runs, by a place on it and not by a slope. The
//! argument, with what the error returned here bounds, is
//! `crates/topo/src/link/README.md`'s ("A spline edge's direction").

use geom_core::{Band, Decide, Lever, Point3, Real, Sign, UnitVec3, Vec3, structure_ascends};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::link::metric::{self, Reading};
use crate::link::{CurvedUnread, LinkRead, TouchUnread};

/// A spline edge's direction at a point of it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grounded<T: Real> {
    /// The unit direction the edge runs along, the way asked.
    pub(super) dir: UnitVec3<T>,
    /// How far it can stand from the true edge's, as a distance between
    /// unit vectors.
    pub(super) error: T,
}

/// What a face's surface is near the point, as the direction reads it.
///
/// A stretched quadric (a spheroid, an elliptic cylinder) has no parallels to
/// read a foot by: its normal here is the gradient of `G = (|x/semi-axes|² −
/// 1)/2` at the point itself. The two bounds below hold of it. With `m` the
/// shortest semi-axis and `M` the longest, `G`'s Hessian is at most `1/m²`, and
/// its gradient on the surface at least `1/M`, so within `ball` of it the
/// gradient's direction turns by at most `(1/m²)/(1/M − ball/m²)`, which is
/// `1/(R − ball)` of the least radius of curvature `R = m²/M`.
struct Sheet<'a, T: Real> {
    surface: &'a geom::Surface<T>,
    /// Its unit normal at the point's foot, either way.
    normal: Vec3<T>,
}

/// How often the stretch the sense is read over is halved before the edge
/// is left undecided.
// work-bound: cap — the edge's direction is not read: `CurvedUnread::Unreadable`, from `spline_direction`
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
/// spline: the unit along its two faces' tangent planes' line, turned
/// toward the spline's place a stretch on. `Ok(None)` where the carrier is
/// a line or a conic, whose own tangent is the edge's.
///
/// `n₁`, `n₂` are the faces' normals at the point, `c = n₁ × n₂`, `r₁`, `r₂`
/// the measured distances of the point off the two, `κ₁`, `κ₂` the most
/// their normals turn within the ball `B`. The true edge passes within
/// `ρ = 2√2·(r₁ + r₂)/|c|` of the point, and its direction there is within
/// `2(κ₁ + κ₂)·ρ/|c|` of `c/|c|`.
///
/// # Errors
///
/// [`CurvedUnread::Unreadable`] where the faces do not say: their
/// tangent planes are not decided apart at the edge's extent, one of them is a spline or has no
/// normal at the point, or no stretch of the spline tells which way it runs
/// (it leaves the ball its faces are read over, or it is no longer than the
/// point is off them).
pub(super) fn spline_direction<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    (t, far): (T, T),
    band: Band,
) -> Result<Option<Grounded<T>>, TouchUnread> {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let edge = body.edge(e).ok_or(TouchUnread::Corrupt)?;
    let curve = edge.certified().ok_or(unread)?;
    let carrier = curve.carrier();
    if !matches!(carrier, geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_)) {
        return Ok(None);
    }
    let (f, g) = crate::readback::edge_sides(body, e)
        .map_err(|_| TouchUnread::Corrupt)?
        .faces();
    let surface = |f: FaceKey| body.face(f).and_then(|f| f.surface().ok());
    let faces = [surface(f).ok_or(unread)?, surface(g).ok_or(unread)?];
    let (t0, t1) = curve.params();
    let extent = geom_brep::edge_extent_inf(carrier, t0, t1);
    along_faces(faces, carrier, p, (t, far), (extent, band))
        .map(Some)
        .ok_or(unread)
}

/// [`spline_direction`] at a point inside the edge, along its plus half:
/// read toward the edge's end, or, where that does not tell, away from its
/// start.
///
/// # Errors
///
/// As [`spline_direction`].
pub(super) fn spline_direction_inside<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    t: T,
    band: Band,
) -> Result<Option<Grounded<T>>, TouchUnread> {
    let edge = body.edge(e).ok_or(TouchUnread::Corrupt)?;
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let (t0, t1) = edge.certified().ok_or(unread)?.params();
    match spline_direction(body, e, p, (t, t1), band) {
        Err(_) => Ok(
            spline_direction(body, e, p, (t, t0), band)?.map(|back| Grounded {
                dir: back.dir.reversed(),
                error: back.error,
            }),
        ),
        ahead => ahead,
    }
}

/// [`spline_direction`] of a spline `carrier` between two `faces`; `None`
/// where they do not say.
fn along_faces<T: Decide>(
    faces: [&geom::Surface<T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (extent, band): (Lever<T>, Band),
) -> Option<Grounded<T>> {
    let sheets = faces.map(|surface| Sheet::at(surface, p));
    let cross = sheets[0].normal.cross(sheets[1].normal);
    let sin = cross.norm();
    let line = UnitVec3::along(cross);
    // The two tangent planes cross, decided before anything divides by the
    // sine they cross at: the point the edge's extent along the second face,
    // square to the line, against the first face's plane.
    let into = sheets[1].normal.cross(line.get());
    let apart = metric::rise_sign(
        (LinkRead::Plane, LinkRead::PlaneStraddle),
        geom_brep::LeverBounds::Exact(extent),
        (into, sheets[0].normal),
        Reading::plain(band),
    );
    if !matches!(apart, Some(Sign::Positive | Sign::Negative)) {
        return None;
    }
    let near = |q: Point3<T>| (sheets[0].off(q) + sheets[1].off(q)) * T::from_f64(8.0).sqrt() / sin;
    let here = near(p);
    let start = (carrier.eval(t) - p).norm();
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
        let error = (a + b) * here * T::from_f64(2.0) / sin;
        return Some(Grounded { dir, error });
    }
    None
}

#[cfg(test)]
#[path = "ground_rows.rs"]
mod rows;
