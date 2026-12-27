//! **Where a surface crosses a carrier, by the curve × face table**
//! ([`geom_brep::curve_face::cross()`]): the certified reading that a moved
//! corner on a spline edge ([`crate::offset_derive`]) and a vertex that an
//! import builds ([`crossing_along`]) share.

use geom::{Curve3, Surface};
use geom_core::{Band, Indeterminate, Point3};

use crate::offset_derive::CornerVerdict;

/// The crossing [`nearest_crossing`] takes, and the parameters of the others.
type Nearest = (geom_brep::curve_face::Stored<f64>, Vec<f64>);

/// **The crossing of `surface` and `carrier` over `domain` nearest `seed`**:
/// one the curve × face table proposes ([`geom_brep::curve_face::cross()`]),
/// stored through the storing door (`geom_brep::curve_face::StoresCrossing`),
/// which admits it inside the bracket its walk proved and hands it on with
/// that bracket's reach, with the parameters of the others. `None` where the
/// carrier meets the surface nowhere it reads, or only within the band of an
/// end of `domain`.
///
/// The table's windows are read by what they are:
///
/// - a fault, of the table or the door, is [`CornerVerdict::Fault`];
/// - a reading in the band escalates (the outer `Err`);
/// - a carrier the pose reads lying in the surface has no root along it
///   ([`CornerVerdict::Unsupported`]);
/// - a window over the whole carrier that the composite reads as
///   unsettled tangency is a carrier within the band of the surface
///   everywhere, or one with no least speed that touches it somewhere: no
///   root is told apart along it ([`CornerVerdict::Unsupported`], in
///   words that do not say it lies there);
/// - any other unread stretch away from the ends is
///   [`CornerVerdict::Unread`];
/// - a window at an end that the end rule left over one root a search
///   found and closed carries that root
///   ([`geom_brep::curve_face::BesideEnd`]), stored through the door
///   like any found meeting: the end rule asks whether the meeting is
///   the end's, and the corner asks for the root;
/// - a window at an end that carries nothing is the end's own reading,
///   which the corner decides at ε as a short root, or, beside a root
///   read elsewhere, leaves which root the corner takes unread.
///
/// # Errors
///
/// A reading in the band, the table's or the door's.
pub(crate) fn nearest_crossing(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    domain: (f64, f64),
    seed: f64,
    band: Band,
) -> Result<Result<Option<Nearest>, CornerVerdict<f64>>, Indeterminate> {
    use geom_brep::curve_face::{CrossWhy, Pose, Undecided, cross};
    use geom_brep::curve_pair::MeetFault;
    let span = geom_brep::curve_pair::Span::new(carrier, domain);
    let in_the_surface = CornerVerdict::Unsupported {
        what: "the edge lies within the band of the moved surface along its whole carrier",
    };
    let (found, windows, beside) = match cross(&span, surface, band) {
        Ok(read) => match read.pose {
            Pose::Apart | Pose::Isolated(_) => (read.meetings, Vec::new(), Vec::new()),
            Pose::Lies(_) => return Ok(Err(in_the_surface)),
            Pose::Tangent(_) | Pose::Through(_) if !matches!(carrier, Curve3::Nurbs(_)) => {
                return Ok(Err(CornerVerdict::Unsupported {
                    what: "the carrier touches the surface where its root is sought",
                }));
            }
            Pose::Tangent(_) | Pose::Through(_) => {
                return Ok(Err(CornerVerdict::Fault {
                    what: "a spline carrier's pose was decided ahead of the composite's pieces",
                }));
            }
        },
        Err(refusal) => (refusal.found, refusal.windows, refusal.beside_ends),
    };
    // A window read by what it is, where nothing reads past it.
    let by_kind = |why: CrossWhy| match (why.fault(), why.diag()) {
        (Some(what), _) => Ok(Err(CornerVerdict::Fault { what })),
        (None, Some(diag)) => Err(diag),
        (None, None) => Ok(Err(CornerVerdict::Unread { why })),
    };
    if let Some(fault) = windows.iter().find(|w| w.why.fault().is_some()) {
        return by_kind(fault.why);
    }
    let at_start = |w: &Undecided<f64, CrossWhy>| w.window.0 <= domain.0;
    let at_end = |w: &Undecided<f64, CrossWhy>| w.window.1 >= domain.1;
    if let Some(whole) = windows.iter().find(|w| at_start(w) && at_end(w)) {
        return match whole.why {
            CrossWhy::Method {
                fault: MeetFault::Unsettled(geom_brep::roots::Unsettled::Tangency),
                ..
            } => Ok(Err(CornerVerdict::Unsupported {
                what: "the edge is not told apart from the moved surface along its whole carrier",
            })),
            why => by_kind(why),
        };
    }
    if let Some(inner) = windows.iter().find(|w| !at_start(w) && !at_end(w)) {
        return by_kind(inner.why);
    }
    // Every window left reaches one end. One the end rule left over a
    // root a search found and closed carries that root: whether the
    // meeting is the end's is not the corner's question, the root is.
    let carries = |w: &Undecided<f64, CrossWhy>| {
        beside.iter().any(|b| {
            let (lo, hi) = b.window();
            lo.to_bits() == w.window.0.to_bits() && hi.to_bits() == w.window.1.to_bits()
        })
    };
    let off = |v: f64| (seed - v).abs();
    // The roots read, each with where it lies: the found meetings and the
    // carried ones.
    let roots: Vec<(f64, usize)> = found
        .iter()
        .map(|m| m.place.value())
        .chain(beside.iter().map(geom_brep::curve_face::BesideEnd::value))
        .enumerate()
        .map(|(k, v)| (v, k))
        .collect();
    if let Some(end) = windows.iter().find(|w| !carries(w)) {
        // A root read beside an end the reading left open: which the
        // corner takes is not read.
        if !roots.is_empty() {
            return by_kind(end.why);
        }
    } else if let Some(&(_, k)) = roots.iter().min_by(|a, b| off(a.0).total_cmp(&off(b.0))) {
        let stored = match found.get(k) {
            Some(m) => m.place.stored(&span, surface, band),
            None => beside[k - found.len()].stored(&span, surface, band),
        };
        return Ok(match stored {
            Ok(stored) => Ok(Some((
                stored,
                roots.iter().filter(|r| r.1 != k).map(|r| r.0).collect(),
            ))),
            Err(why) => match (why.fault(), why.diag()) {
                (Some(what), _) => Err(CornerVerdict::Fault { what }),
                (None, Some(diag)) => return Err(diag),
                (None, None) => Err(CornerVerdict::Unstored { why }),
            },
        });
    }
    Ok(Ok(None))
}

/// **The crossing of a spline wall and a carrier over `domain` nearest
/// `seed`**, and the others, by the walk the Boolean reads an edge against a
/// spline face with ([`geom_brep::NurbsLane::chart_meetings`]): every meeting
/// inside `domain` is listed, or it refuses. It reads the carriers that the
/// table answers unbuilt against such a wall, every kind but a line.
///
/// # Errors
///
/// A reading in the band.
#[allow(clippy::type_complexity)]
fn nearest_on_a_wall(
    wall: &geom::NurbsSurface<f64>,
    carrier: &Curve3<f64>,
    domain: (f64, f64),
    seed: f64,
    band: Band,
) -> Result<Result<Option<(f64, Vec<f64>)>, CornerVerdict<f64>>, Indeterminate> {
    use geom_brep::curve_face::spline_face::SplineFaceRefusal;
    let read = geom_brep::NurbsLane::certified().chart_meetings(carrier, domain, wall, band);
    let mut at: Vec<f64> = match read {
        Ok(meetings) => meetings.into_iter().map(|m| m.t).collect(),
        Err(SplineFaceRefusal::Escalated(source)) => return Err(source),
        Err(SplineFaceRefusal::Fault(what)) => return Ok(Err(CornerVerdict::Fault { what })),
        Err(SplineFaceRefusal::Unread(what)) => {
            return Ok(Err(CornerVerdict::Unsupported { what }));
        }
        Err(SplineFaceRefusal::Unsettled(_)) => {
            return Ok(Err(CornerVerdict::Unsupported {
                what: "the edge's crossings of a spline wall were not settled",
            }));
        }
    };
    at.sort_by(|a, b| (a - seed).abs().total_cmp(&(b - seed).abs()));
    Ok(Ok(if at.is_empty() {
        None
    } else {
        let others = at.split_off(1);
        Some((at[0], others))
    }))
}

/// What [`crossing_along`] reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crossing {
    /// The crossing nearest the seed, by its parameter.
    At(f64),
    /// Another crossing stands within `precision` of the nearest or of the
    /// stated point, so the statement does not say which one it is.
    Ambiguous {
        /// The distance between the two crossings.
        apart: f64,
    },
}

/// **The crossing of `surface` and `carrier` that a point `stated` to
/// `precision` names**: the nearest to its foot `seed`, over the edge's span
/// `(t0, t1)` and an eighth of it past either end, so that a crossing at an
/// end of the edge stands inside what is read. The stretch is kept to a
/// spline's domain and to one turn of a carrier that repeats.
///
/// It is for the pairs [`crate::root_along`] solves no root of: a round
/// surface along a spline, and a spline wall along any carrier.
///
/// # Errors
///
/// A reading in the band, the table's or the storing door's.
pub fn crossing_along(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    (stated, seed, precision): (Point3<f64>, f64, f64),
    (t0, t1): (f64, f64),
    band: Band,
) -> Result<Result<Crossing, CornerVerdict<f64>>, Indeterminate> {
    let past = (t1 - t0) / 8.0;
    let (lo, hi) = (t0 - past, t1 + past);
    let domain = match carrier {
        Curve3::Nurbs(spline) => {
            let (from, to) = spline.knot_values().domain();
            (lo.max(from), hi.min(to))
        }
        _ => match carrier.period().map(geom_core::period::Period::length) {
            Some(turn) if hi - lo > turn => (seed - 0.5 * turn, seed + 0.5 * turn),
            _ => (lo, hi),
        },
    };
    // The foot is read on some turn of a carrier that repeats, and the span on
    // its own.
    let seed = carrier.period().map_or(seed, |period| {
        period.near(seed, geom::mid_param(domain.0, domain.1))
    });
    if !seed.is_finite() {
        return Ok(Err(CornerVerdict::Unsupported {
            what: "the point has no place on the edge's carrier",
        }));
    }
    let read = match (surface, carrier) {
        (Surface::Nurbs(wall), carrier) if !matches!(carrier, Curve3::Line(_)) => {
            nearest_on_a_wall(wall, carrier, domain, seed, band)?
        }
        _ => nearest_crossing(surface, carrier, domain, seed, band)?.map(|read| {
            read.map(|(stored, others)| {
                let (t, _, _) = stored.into_parts();
                (t, others)
            })
        }),
    };
    let (t, others) = match read {
        Ok(Some(read)) => read,
        Ok(None) => return Ok(Err(CornerVerdict::NoRoot)),
        Err(verdict) => return Ok(Err(verdict)),
    };
    let point = carrier.eval(t);
    let rival = others
        .into_iter()
        .map(|other| carrier.eval(other))
        .find(|p| p.distance(point).min(p.distance(stated)) <= precision);
    Ok(Ok(match rival {
        Some(other) => Crossing::Ambiguous {
            apart: other.distance(point),
        },
        None => Crossing::At(t),
    }))
}
