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
//! their tangent planes share, or, where the two are tangent at the point,
//! one of the two lines along which their gap is zero to second order. The
//! spline is asked only which way it runs, by a place on it and not by a
//! slope. The argument, with what the error returned here bounds, is
//! `crates/topo/src/link/README.md`'s ("A spline edge's direction").

use geom_core::{Band, Decide, Lever, Point3, Real, Sign, UnitVec3, Vec3, structure_ascends};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::link::metric::{self, Reading};
use crate::link::{CurvedUnread, Error, LinkRead, TouchUnread};

/// A spline edge's direction at a point of it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grounded<T: Real> {
    /// The unit direction the edge runs along, the way asked.
    pub(super) dir: UnitVec3<T>,
    /// How far it can stand from the true edge's.
    pub(super) error: Error<T>,
}

/// What a face's surface is near the point, as the direction reads it.
struct Sheet<'a, T: Real> {
    surface: &'a geom::Surface<T>,
    /// Its unit normal at the point's foot, either way.
    normal: Vec3<T>,
}

/// How often the stretch the sense is read over is halved before the edge
/// is left undecided.
// work-bound: cap — the edge has no direction, and the touch is left open as `CurvedUnread::Unreadable`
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
/// `2(κ₁ + κ₂)·ρ/|c|` of `c/|c|`, and the faces' own normals there within
/// `(κ₁ + κ₂)·ρ` of these.
///
/// Where the two planes read as one, [`along_tangency`] says.
///
/// # Errors
///
/// [`CurvedUnread::Unreadable`] where the faces do not say: their
/// tangent planes are decided neither apart nor one at the edge's extent, or
/// are one and the faces do not cross there, one of the two is a spline or
/// has no normal at the point, or no stretch of the spline tells which way it runs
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
        .ok()
        .map(|d| d.sign)
    };
    let apart = match (stands(normals[1]), stands(normals[1].reversed())) {
        (Some(Sign::Zero), _) | (_, Some(Sign::Zero)) => Some(Sign::Zero),
        (Some(_), Some(_)) => Some(Sign::Positive),
        _ => None,
    };
    match apart {
        Some(Sign::Positive | Sign::Negative) => {}
        Some(Sign::Zero) => return along_tangency(&sheets, carrier, p, (t, far), (extent, band)),
        None => return None,
    }
    let line = UnitVec3::squared(cross);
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
        let lean = (a + b) * here;
        let turn = if crate::link::mutant(1) {
            lean * T::from_f64(2.0)
        } else {
            lean * T::from_f64(2.0) / sin
        };
        let lean = if crate::link::mutant(19) {
            T::zero()
        } else {
            lean
        };
        return Some(Grounded {
            dir,
            error: Error::Across { turn, lean },
        });
    }
    None
}

/// **[`along_faces`] where the two faces have one tangent plane at the
/// point, as the band reads it over the edge's extent**: the edge runs along
/// one of the two lines of the plane on which the gap between the faces is
/// zero to second order, the one that the spline's place a stretch on lies
/// by. `None` where the gap is not decided to take both signs over the
/// extent, so that the faces do not cross there to second order.
///
/// `Δ` is the gap's form, `λ` its lesser bulge (the least of its two
/// extremes over the unit directions, which are of opposite sign), `Λ` its
/// slope across either line, `r` the point's distances off the faces and
/// `τ` the sine between their planes. The true edge stands, a stretch `L`
/// on, within `2(r/L + τ)/Λ` of the line. The argument, and what the stretch
/// has to satisfy, are `crates/topo/src/link/README.md`'s ("Two faces tangent at the
/// point").
fn along_tangency<T: Decide>(
    sheets: &[Sheet<'_, T>; 2],
    carrier: &geom::Curve3<T>,
    p: Point3<T>,
    (t, far): (T, T),
    (extent, band): (Lever<T>, Band),
) -> Option<Grounded<T>> {
    let m = sheets[0].normal;
    let tilt = m.cross(sheets[1].normal).norm();
    let (half, two) = (T::from_f64(0.5), T::from_f64(2.0));
    // The second face past the first along `m`, per arc length squared.
    let jets = [0, 1].map(|i: usize| {
        let surface = sheets[i].surface;
        (
            geom_brep::implicit_gradient(surface, p),
            geom_brep::implicit_hessian(surface, p),
        )
    });
    let gap = |u: Vec3<T>, w: Vec3<T>| {
        let [first, second] = jets.map(|(g, h)| geom_brep::graph_acceleration(u.dot(h * w), g, m));
        second - first
    };
    let here = sheets[0].off(p) + sheets[1].off(p);
    // What the spline can stand off its two faces by all along the stretch.
    let strays = band.zero_width().at::<T>() * T::from_f64(3.0);
    let start = (carrier.eval(t) - p).norm();
    let mut to = far;
    let mut read = None;
    for _ in 0..HALVINGS {
        let q = carrier.eval(to);
        let on = q - p;
        let on = on - m * m.dot(on);
        let run = on.norm();
        let stretch = geom::carrier_speed::length_hi(carrier, t, to) + start;
        to = geom_core::bracket_mid((t, to));
        let along = UnitVec3::squared(on).get();
        let across = m.cross(along);
        let (a, b, c) = (gap(along, along), gap(along, across), gap(across, across));
        let mean = (a + c) * half;
        let bulge = (((a - c) * half).powi(2) + b.powi(2)).sqrt() - mean.abs();
        let turning = [0, 1].map(|i: usize| sheets[i].turning(p, stretch * two));
        // What the gap can read past its form anywhere on the way to `q`.
        let holds = if let [Some(x), Some(y)] = turning {
            let third = (x.powi(2) + y.powi(2)) * stretch.powi(3) * half;
            let past = if crate::link::mutant(20) {
                T::zero()
            } else {
                here + strays + tilt * stretch * two + third
            };
            structure_ascends(past * two, bulge * run.powi(2) * half)
                && structure_ascends(a.abs() * two, bulge)
                && structure_ascends(stretch, run * two)
        } else {
            false
        };
        if holds {
            read = Some((along, across, (a, b, c), bulge));
            if crate::link::mutant(8) {
                break;
            }
        } else if read.is_some() {
            // The shortest stretch that says, and so the edge's own way out.
            break;
        }
    }
    let (along, across, (a, b, c), bulge) = read?;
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
    if crosses.ok().map(|d| d.sign) != Some(Sign::Positive) {
        return None;
    }
    // The root of `a + 2b·s + c·s²` nearest zero: the zero line by `along`.
    let slope = (b.powi(2) - a * c).sqrt();
    let reach = if structure_ascends(T::zero(), b) {
        b + slope
    } else if structure_ascends(b, T::zero()) {
        b - slope
    } else {
        return None;
    };
    Some(Grounded {
        dir: UnitVec3::squared(along - across * (a / reach)),
        error: Error::Within {
            area: if crate::link::mutant(11) {
                T::zero()
            } else {
                here * two / slope
            },
            length: tilt * two / slope,
        },
    })
}

#[cfg(test)]
#[path = "ground_review_a.rs"]
mod review_a;
#[cfg(test)]
#[path = "ground_rows.rs"]
mod rows;
