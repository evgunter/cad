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

use crate::offset_derive::{CornerVerdict, sine_between};

/// **What the curve × face table reads of a surface along a carrier's span**:
/// the crossings it proposes, and the stretches it leaves unread.
///
/// The table's windows are read by what they are:
///
/// - a fault, of the table or the door, is [`CornerVerdict::Fault`];
/// - a reading in the band escalates (the outer `Err`);
/// - a touch the table proved along a spline is no root, and is read after
///   the stretches it did not read: [`CornerVerdict::Graze`]. Against a
///   spline wall, which has no implicit form to read the sine in, it is one
///   of those. It holds no other root, so one farther from the seed than a
///   root read is passed over ([`Crossings::touch_beyond`]);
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
    /// The touches' arcs, each with its sine.
    grazed: Vec<((f64, f64), f64)>,
}

/// An answer of a reading of the table: a verdict, or a reading in the band.
type Read<R> = Result<Result<R, CornerVerdict<f64>>, Indeterminate>;

/// Why a window was not read, as the verdict it is.
fn unread<R>(why: CrossWhy) -> Read<R> {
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
        use geom_brep::curve_face::{Pose, cross, crossings_alone};
        let (mut found, mut windows, beside) = match cross(span, surface, band) {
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
        let carrier = span.carrier();
        let mut grazed = Vec::new();
        if matches!(carrier, Curve3::Nurbs(_)) {
            if !matches!(surface, Surface::Nurbs(_) | Surface::Approx(_)) {
                grazed.extend(found.iter().filter_map(|m| {
                    let (arc, t) = (m.touch()?, m.place.value());
                    let sine = sine_between(surface, carrier.eval(t), carrier.deriv(t));
                    Some((arc, sine))
                }));
            }
            let touches;
            (found, touches) = crossings_alone(found);
            windows.extend(touches);
        }
        let read = Self {
            found,
            windows,
            beside,
            domain: span.params(),
            grazed,
        };
        if let Some(fault) = read.windows.iter().find(|w| w.why.fault().is_some()) {
            return unread(fault.why);
        }
        if let Some(whole) = read.windows.iter().find(|w| read.ends(w) == [true, true]) {
            return match whole.why {
                CrossWhy::Method {
                    fault: MeetFault::Unsettled(geom_brep::roots::Unsettled::Tangency),
                    ..
                } if read.graze(whole).is_none() => Ok(Err(CornerVerdict::Unsupported {
                    what: "the edge is not told apart from the moved surface along its whole \
                           carrier",
                })),
                _ => read.unread(whole),
            };
        }
        Ok(Ok(read))
    }

    /// The sine of the touch that `w` is, where it is one.
    fn graze(&self, w: &Undecided<f64, CrossWhy>) -> Option<f64> {
        let mut grazed = self.grazed.iter();
        grazed
            .find(|(arc, _)| *arc == w.window)
            .map(|&(_, sine)| sine)
    }

    /// Whether the stretch over `window` is a touch farther from `seed` than
    /// the `root` read: it says nothing of which root is the seed's.
    pub(crate) fn touch_beyond(&self, window: &(f64, f64), seed: f64, root: Option<f64>) -> bool {
        let off = (window.0 - seed).max(seed - window.1);
        root.is_some_and(|root| (root - seed).abs() < off)
            && self.grazed.iter().any(|(arc, _)| arc == window)
    }

    /// Why window `w` carries no root, as the verdict it is.
    pub(crate) fn unread<R>(&self, w: &Undecided<f64, CrossWhy>) -> Read<R> {
        match self.graze(w) {
            Some(sine) => Ok(Err(CornerVerdict::Graze { sine })),
            None => unread(w.why),
        }
    }

    /// Which ends of the span `w` reaches.
    fn ends(&self, w: &Undecided<f64, CrossWhy>) -> [bool; 2] {
        [w.window.0 <= self.domain.0, w.window.1 >= self.domain.1]
    }

    /// A stretch away from the ends that was not read, of those whose window
    /// is `among`.
    pub(crate) fn unread_inside(
        &self,
        among: impl Fn(&(f64, f64)) -> bool,
    ) -> Option<&Undecided<f64, CrossWhy>> {
        let mut windows = self.windows.iter().filter(|w| among(&w.window));
        windows.find(|w| self.ends(w) == [false, false])
    }

    /// A stretch at an end that was not read and carries no root, of those
    /// whose window is `among`.
    pub(crate) fn unread_at_an_end(
        &self,
        among: impl Fn(&(f64, f64)) -> bool,
    ) -> Option<&Undecided<f64, CrossWhy>> {
        let carries = |w: &Undecided<f64, CrossWhy>| {
            self.beside.iter().any(|b| {
                let (lo, hi) = b.window();
                lo.to_bits() == w.window.0.to_bits() && hi.to_bits() == w.window.1.to_bits()
            })
        };
        let mut windows = self.windows.iter().filter(|w| among(&w.window));
        windows.find(|w| self.ends(w) != [false, false] && !carries(w))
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
    let mut roots: Vec<_> = read.roots().collect();
    roots.sort_by(|a, b| (a.0 - seed).abs().total_cmp(&(b.0 - seed).abs()));
    let first = roots.first().map(|r| r.0);
    let bears = |window: &(f64, f64)| !read.touch_beyond(window, seed, first);
    if let Some(stretch) = read.unread_inside(bears) {
        return read.unread(stretch);
    }
    let Some((&(_, nearest), others)) = roots.split_first() else {
        return Ok(Ok(None));
    };
    if let Some(stretch) = read.unread_at_an_end(bears) {
        return read.unread(stretch);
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
/// It is for the pairs [`crate::root_along`] solves no root of
/// ([`crate::solves_root`]).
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{Crossing, crossing_along};
    use crate::{CornerVerdict, root_along, solves_root};
    use geom::{Curve3, Surface};
    use geom_core::{Band, KnotVector, Point3, Tol, Vec3};

    /// The flat bilinear wall `y = 0` over `[-2, 2]²` of x and z.
    fn wall() -> Surface<f64> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = [(-2.0, -2.0), (-2.0, 2.0), (2.0, -2.0), (2.0, 2.0)];
        let net = net.map(|(x, z)| Point3::new(x, 0.0, z)).to_vec();
        let net = geom::NurbsSurface::new(k(), k(), net, vec![1.0; 4]);
        Surface::Nurbs(std::sync::Arc::new(net.unwrap()))
    }

    fn straight(a: Point3<f64>, b: Point3<f64>) -> Curve3<f64> {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let line = geom::NurbsCurve3::new(knots, vec![a, b], vec![1.0; 2]);
        Curve3::Nurbs(std::sync::Arc::new(line.unwrap()))
    }

    fn about(at: Point3<f64>, axis: Vec3<f64>) -> geom::Frame<f64> {
        geom::Frame::new(at, axis, Vec3::unit_y())
    }

    /// **[`solves_root`] says what [`root_along`] does**: no lane for the
    /// pairs it denies, and an answer that is one for those it grants.
    #[test]
    fn the_pairs_with_a_root_are_those_the_door_solves() {
        let band = Band::linear(Tol::witness()).unwrap();
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        // Each crosses the x axis square on, or near it, at 1.
        let surfaces = [
            Surface::Plane {
                frame: geom::Frame::new(Point3::new(1.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
            },
            Surface::Cylinder {
                frame: about(Point3::origin(), Vec3::unit_z()),
                radius,
            },
            Surface::Sphere {
                frame: about(Point3::origin(), Vec3::unit_z()),
                radius,
            },
            wall(),
        ];
        let (a, b) = (Point3::new(0.5, 0.0, 0.0), Point3::new(1.5, 0.0, 0.0));
        let carriers = [
            (Curve3::line(a, geom::stated_direction(Vec3::unit_x())), 0.5),
            (straight(a, b), 0.5),
        ];
        for surface in &surfaces {
            for (carrier, seed) in &carriers {
                let got = root_along(surface, carrier, *seed, (carrier, (0.0, 1.0)), band).unwrap();
                let unsolved = matches!(got, Err(CornerVerdict::Unsupported { .. }));
                assert_eq!(
                    solves_root(surface, carrier),
                    !unsolved,
                    "{surface:?}: {got:?}"
                );
            }
        }
    }

    /// **A crossing beside the start of a carrier that repeats is one
    /// crossing**, though the edge runs all the way round and the stretch read
    /// for it would pass the point twice.
    ///
    /// Mutant: the stretch not kept to one turn.
    #[test]
    fn a_crossing_of_a_whole_turn_is_read_once() {
        let band = Band::linear(Tol::witness()).unwrap();
        // A unit circle about the z axis from the y axis, crossing the wall at
        // a quarter turn and at three.
        let circle = Curve3::Circle(geom::Circle::new(
            about(Point3::origin(), Vec3::unit_z()),
            geom_core::Size::new(1.0).unwrap(),
        ));
        let quarter = core::f64::consts::FRAC_PI_2;
        let stated = (circle.eval(quarter), quarter, band.zero());
        let from = quarter - 0.05;
        let span = (from, from + core::f64::consts::TAU);
        let got = crossing_along(&wall(), &circle, stated, span, band).unwrap();
        let Ok(Crossing::At(t)) = got else {
            panic!("{got:?}")
        };
        assert!(circle.eval(t).distance(stated.0) <= band.zero());
    }

    /// **What the table leaves unread beside a crossing is not passed over**: a
    /// spline that crosses a cylinder near its start, and runs within the band
    /// of it at its middle or at its far end, answers no crossing.
    ///
    /// Mutants: a stretch unread inside the span passed over; one at an end.
    #[test]
    fn a_stretch_unread_beside_a_crossing_refuses() {
        let band = Band::linear(Tol::witness()).unwrap();
        let near = 3.0 * band.zero();
        let round = Surface::Cylinder {
            frame: about(Point3::origin(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        // In through the cylinder's side, out by it again, and then straight over
        // its top, `near` it at `x = 0`, to `x = to`.
        let over = |to: f64| {
            let knots = [vec![0.0; 3], vec![0.5; 2], vec![1.0; 3]].concat();
            let top = 1.0 + near;
            let net = [
                (-1.5, 0.2),
                (-0.5, 0.2),
                (-0.5, top),
                (0.5 * (to - 0.5), top),
                (to, top),
            ];
            let net = net.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
            let knots = KnotVector::clamped(knots, 2).unwrap();
            let curve = geom::NurbsCurve3::new(knots, net, vec![1.0; 5]).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(curve))
        };
        for carrier in [over(1.0), over(0.0)] {
            let seed = 0.2;
            let stated = (carrier.eval(seed), seed, band.zero());
            let got = crossing_along(&round, &carrier, stated, (0.0, 1.0), band);
            assert!(!matches!(got, Ok(Ok(Crossing::At(_)))), "{got:?}");
        }
    }

    /// **A touch hides no crossing nearer the stated point**: a spline that
    /// crosses a surface at the vertex and touches it elsewhere answers the
    /// crossing, against a cylinder and against a plane. Stated at the touch, it
    /// answers the touch.
    ///
    /// Mutants: every touch refuses; every touch beside a crossing is passed over.
    #[test]
    fn a_touch_hides_no_crossing_nearer_the_vertex() {
        let band = Band::linear(Tol::witness()).unwrap();
        let round = Surface::Cylinder {
            frame: about(Point3::origin(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        // In through the cylinder's side, out by it again, then along its top.
        let (half, top) = (vec![0.5; 2], 1.0);
        let knots = [vec![0.0; 3], half, vec![1.0; 3]].concat();
        let net = [
            (-1.5, 0.2),
            (-0.5, 0.2),
            (-0.5, top),
            (0.25, top),
            (1.0, top),
        ];
        let net = net.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let knots = KnotVector::clamped(knots, 2).unwrap();
        let over = geom::NurbsCurve3::new(knots, net, vec![1.0; 5]).unwrap();
        let over = Curve3::Nurbs(std::sync::Arc::new(over));
        let at = |seed: f64| {
            let stated = (over.eval(seed), seed, band.zero());
            crossing_along(&round, &over, stated, (0.0, 1.0), band).unwrap()
        };
        let Ok(Crossing::At(t)) = at(0.2) else {
            panic!("{:?}", at(0.2))
        };
        let met = over.eval(t);
        assert!((met.x.hypot(met.y) - 1.0).abs() <= band.zero());
        // x = -0.5 + 1.5 s over the second half, so the top is at s = 1/3.
        let touched = at(0.5 + 0.5 / 3.0);
        assert!(
            matches!(touched, Err(CornerVerdict::Graze { .. })),
            "{touched:?}"
        );

        // z = (x - 1)²(x + 1) from x = -1.5 to 2, a cubic's net its blossom's.
        let plane = Surface::Plane {
            frame: about(Point3::origin(), Vec3::unit_z()),
        };
        let (lo, hi) = (-1.5, 2.0);
        let z = |p: f64, q: f64, r: f64| {
            let one = |a: f64, b: f64, c: f64| (a - 1.0) * (b - 1.0) * (c + 1.0);
            (one(p, q, r) + one(p, r, q) + one(q, r, p)) / 3.0
        };
        let heights = [z(lo, lo, lo), z(lo, lo, hi), z(lo, hi, hi), z(hi, hi, hi)];
        let along = [lo, (2.0 * lo + hi) / 3.0, (lo + 2.0 * hi) / 3.0, hi];
        let net = along.iter().zip(heights);
        let net = net.map(|(&x, z)| Point3::new(x, 0.0, z)).collect();
        let knots = KnotVector::clamped([vec![0.0; 4], vec![1.0; 4]].concat(), 3).unwrap();
        let cubic = geom::NurbsCurve3::new(knots, net, vec![1.0; 4]).unwrap();
        let cubic = Curve3::Nurbs(std::sync::Arc::new(cubic));
        let at = |x: f64| {
            let t = (x - lo) / (hi - lo);
            root_along(&plane, &cubic, t, (&cubic, (0.0, 1.0)), band).unwrap()
        };
        let root = at(-1.0);
        assert!(
            root.as_ref()
                .is_ok_and(|&t| (cubic.eval(t).x + 1.0).abs() <= 1e-6),
            "{root:?}"
        );
        let touched = at(1.0);
        assert!(
            matches!(touched, Err(CornerVerdict::Graze { .. })),
            "{touched:?}"
        );
    }
}
