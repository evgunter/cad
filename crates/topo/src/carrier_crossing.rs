//! **Where a surface crosses a carrier, by the curve × face table**
//! ([`geom_brep::curve_face::cross()`]): the certified reading that a moved
//! corner on a spline edge ([`crate::offset_derive`]) and a vertex that an
//! import builds ([`crossing_along`]) share.

// census-origin: crates/topo/src/offset_derive.rs (the curve × face table's
// reading, which the import's vertices share)

use geom::{Curve3, Surface};
use geom_brep::curve_face::{CrossWhy, Undecided};
use geom_brep::curve_pair::MeetFault;
use geom_core::{Band, Indeterminate, Point3};

use crate::offset_derive::CornerVerdict;

/// **What the curve × face table reads of a surface along a carrier's span**:
/// the crossings it proposes, and the stretches it leaves unread.
///
/// The table's windows are read by what they are:
///
/// - a fault, of the table or the door, is [`CornerVerdict::Fault`];
/// - a reading in the band escalates (the outer `Err`);
/// - a carrier the pose reads lying in the surface has no root along it
///   ([`CornerVerdict::Unsupported`]);
/// - a window over the whole span that the composite reads as unsettled
///   tangency is a carrier within the band of the surface everywhere, or one
///   with no least speed that touches it somewhere: no root is told apart
///   along it ([`CornerVerdict::Unsupported`], in words that do not say it
///   lies there);
/// - any other unread stretch away from the ends is
///   [`CornerVerdict::Unread`];
/// - a window at an end that the end rule left over one root a search
///   found and closed carries that root
///   ([`geom_brep::curve_face::BesideEnd`]), stored through the door
///   like any found meeting: the end rule asks whether the meeting is
///   the end's, and a corner asks for the root;
/// - a window at an end that carries nothing is the end's own reading.
pub(crate) struct Crossings {
    found: Vec<geom_brep::curve_face::Meeting<f64>>,
    windows: Vec<Undecided<f64, CrossWhy>>,
    beside: Vec<geom_brep::curve_face::BesideEnd<f64>>,
    domain: (f64, f64),
}

/// An answer of a reading of the table: a verdict, or a reading in the band.
type Read<R> = Result<Result<R, CornerVerdict<f64>>, Indeterminate>;

/// Why a window was not read, as the verdict it is.
pub(crate) fn unread<R>(why: CrossWhy) -> Read<R> {
    match (why.fault(), why.diag()) {
        (Some(what), _) => Ok(Err(CornerVerdict::Fault { what })),
        (None, Some(diag)) => Err(diag),
        (None, None) => Ok(Err(CornerVerdict::Unread { why })),
    }
}

impl Crossings {
    /// The reading of `surface` along `span`.
    ///
    /// # Errors
    ///
    /// A reading in the band.
    pub(crate) fn read(
        span: &geom_brep::curve_pair::Span<'_, f64>,
        surface: &Surface<f64>,
        band: Band,
    ) -> Read<Self> {
        use geom_brep::curve_face::{Pose, cross};
        let (found, windows, beside) = match cross(span, surface, band) {
            Ok(read) => match read.pose {
                Pose::Apart | Pose::Isolated(_) => (read.meetings, Vec::new(), Vec::new()),
                Pose::Lies(_) => {
                    return Ok(Err(CornerVerdict::Unsupported {
                        what: "the edge lies within the band of the moved surface along its whole \
                               carrier",
                    }));
                }
                Pose::Tangent(_) | Pose::Through(_)
                    if !matches!(span.carrier(), Curve3::Nurbs(_)) =>
                {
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
        let read = Self {
            found,
            windows,
            beside,
            domain: span.params(),
        };
        if let Some(fault) = read.windows.iter().find(|w| w.why.fault().is_some()) {
            return unread(fault.why);
        }
        if let Some(whole) = read.windows.iter().find(|w| read.ends(w) == [true, true]) {
            return match whole.why {
                CrossWhy::Method {
                    fault: MeetFault::Unsettled(geom_brep::roots::Unsettled::Tangency),
                    ..
                } => Ok(Err(CornerVerdict::Unsupported {
                    what: "the edge is not told apart from the moved surface along its whole \
                           carrier",
                })),
                why => unread(why),
            };
        }
        Ok(Ok(read))
    }

    /// Which ends of the span `w` reaches.
    fn ends(&self, w: &Undecided<f64, CrossWhy>) -> [bool; 2] {
        [w.window.0 <= self.domain.0, w.window.1 >= self.domain.1]
    }

    /// Why a stretch away from the ends was not read, of those whose window
    /// is `among`.
    pub(crate) fn unread_inside(&self, among: impl Fn(&(f64, f64)) -> bool) -> Option<CrossWhy> {
        let mut windows = self.windows.iter().filter(|w| among(&w.window));
        windows
            .find(|w| self.ends(w) == [false, false])
            .map(|w| w.why)
    }

    /// Why a stretch at an end that carries no root was not read, of those
    /// whose window is `among`.
    pub(crate) fn unread_at_an_end(&self, among: impl Fn(&(f64, f64)) -> bool) -> Option<CrossWhy> {
        let carries = |w: &Undecided<f64, CrossWhy>| {
            self.beside.iter().any(|b| {
                let (lo, hi) = b.window();
                lo.to_bits() == w.window.0.to_bits() && hi.to_bits() == w.window.1.to_bits()
            })
        };
        let mut windows = self.windows.iter().filter(|w| among(&w.window));
        windows
            .find(|w| self.ends(w) != [false, false] && !carries(w))
            .map(|w| w.why)
    }

    /// The roots read, the found meetings and the carried ones, each by its
    /// parameter and the index [`Self::stored`] takes it by.
    pub(crate) fn roots(&self) -> impl Iterator<Item = (f64, usize)> {
        self.found
            .iter()
            .map(|m| m.place.value())
            .chain(
                self.beside
                    .iter()
                    .map(geom_brep::curve_face::BesideEnd::value),
            )
            .enumerate()
            .map(|(k, v)| (v, k))
    }

    /// Root `k` through the storing door
    /// (`geom_brep::curve_face::StoresCrossing`).
    ///
    /// # Errors
    ///
    /// The door's reading in the band.
    pub(crate) fn stored(
        &self,
        k: usize,
        span: &geom_brep::curve_pair::Span<'_, f64>,
        surface: &Surface<f64>,
        band: Band,
    ) -> Read<geom_brep::curve_face::Stored<f64>> {
        let stored = match self.found.get(k) {
            Some(m) => m.place.stored(span, surface, band),
            None => self.beside[k - self.found.len()].stored(span, surface, band),
        };
        match stored {
            Ok(stored) => Ok(Ok(stored)),
            Err(why) => match (why.fault(), why.diag()) {
                (Some(what), _) => Ok(Err(CornerVerdict::Fault { what })),
                (None, Some(diag)) => Err(diag),
                (None, None) => Ok(Err(CornerVerdict::Unstored { why })),
            },
        }
    }
}

/// The parameter of the crossing nearest a seed, and those of the others.
/// `None` where the carrier meets the surface nowhere it reads.
type Nearest = Option<(f64, Vec<f64>)>;

/// **The crossing of `surface` and `carrier` over `domain` nearest `seed`**,
/// by the table ([`Crossings`]), and the others. Beside a crossing read, an
/// unread end leaves which is nearest unread.
///
/// # Errors
///
/// A reading in the band, the table's or the storing door's.
fn crossing_by_the_table(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    domain: (f64, f64),
    seed: f64,
    band: Band,
) -> Read<Nearest> {
    let span = geom_brep::curve_pair::Span::new(carrier, domain);
    let read = match Crossings::read(&span, surface, band)? {
        Ok(read) => read,
        Err(verdict) => return Ok(Err(verdict)),
    };
    let every = |_: &(f64, f64)| true;
    if let Some(why) = read.unread_inside(every) {
        return unread(why);
    }
    let mut roots: Vec<_> = read.roots().collect();
    roots.sort_by(|a, b| (a.0 - seed).abs().total_cmp(&(b.0 - seed).abs()));
    let Some((&(_, nearest), others)) = roots.split_first() else {
        return Ok(Ok(None));
    };
    if let Some(why) = read.unread_at_an_end(every) {
        return unread(why);
    }
    Ok(read.stored(nearest, &span, surface, band)?.map(|stored| {
        let (t, _, _) = stored.into_parts();
        Some((t, others.iter().map(|r| r.0).collect()))
    }))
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
fn crossing_on_a_wall(
    wall: &geom::NurbsSurface<f64>,
    carrier: &Curve3<f64>,
    domain: (f64, f64),
    seed: f64,
    band: Band,
) -> Read<Nearest> {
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
) -> Read<Crossing> {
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
            crossing_on_a_wall(wall, carrier, domain, seed, band)?
        }
        _ => crossing_by_the_table(surface, carrier, domain, seed, band)?,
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
