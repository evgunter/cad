//! **The distance from a part to a set of targets, as an enclosure**
//! ([`NearRun`]): the bracket the part reading beside two faces' shared
//! cell cuts until it decides (`topo::clearance`'s part distance), the
//! pieces it reads ([`Chord`]) and their readings off one another, off a
//! circle and off an ellipse ([`piece_below`]). Unlike the lever extent
//! around it, the bracket orders its pairs by their enclosures' ends.

use std::sync::Arc;

use super::*;

/// **The least length of `w0 + t·(w1 − w0)` over `t` in `[0, 1]`**:
/// the length at the foot of the perpendicular from the origin, clamped
/// to the segment. Exact for a point (`w0 = w1`) and a segment through
/// the origin alike, at any lean.
///
/// The foot's parameter is a quotient by the segment's length squared,
/// floored at the least positive number so that a divisor whose
/// enclosure holds zero (a segment shorter than its ends' enclosures
/// are wide) still reads an ordinary enclosure, and clamped to the
/// segment. The floor moves the foot only where the segment is shorter
/// than `1e-154`, and the length by no more than that.
fn least_norm<T: Real>(w0: Vec3<T>, w1: Vec3<T>) -> T {
    let d = w1 - w0;
    let dd = d.dot(d).max(T::from_f64(f64::MIN_POSITIVE));
    let t = ((T::zero() - w0.dot(d)) / dd).max(T::zero()).min(T::one());
    (w0 + d * t).norm()
}

/// **`low`, raised to `reading` where that is more**: two bounds from
/// below of one distance, of which the greater holds. A reading that is no
/// enclosure (poison, or empty) bounds nothing and is left out, so it
/// takes nothing from `low`: [`Real::max`] itself reads poison where
/// either operand is, on either side. `low` starts from zero or a bound
/// already read, so it is always an enclosure.
///
/// A clamped (`Trv`) reading is kept: each is a distance (a norm of a
/// difference of points, or a bound of one from below), whose true value
/// lies in the domain of every operation that computes it, so the bracket
/// of the defined values holds the true one. That is the exception
/// `geom::cover::low_end` states, and the reason; that no clamp hiding a
/// value under ε has been built is not.
fn raised<T: SpanLocate>(low: T, reading: T) -> T {
    if reading.structure_bracket().is_some() {
        low.max(reading)
    } else {
        low
    }
}

/// **Whether the piece of `carrier` over `(t0, t1)` runs one way along
/// `dir`**, its chord's direction: the curve's rate along `dir` is
/// certified positive over the WHOLE piece, its derivative read over the
/// hull of the two ends. The coordinate along `dir` then rises all along
/// the piece, from its value at the one end to its value at the other.
///
/// At a box scalar the ends and the direction are enclosures. The hull
/// holds every parameter between any two members' ends, and `dir` holds
/// each member's own chord's direction, so the sign holds for each
/// member's piece along that member's chord, and the feet lie between that
/// member's ends, which are in the enclosures of the two points.
///
/// `false` where the sign is not certified, and on every curved carrier
/// at a point scalar, whose hull of two parameters is poison
/// ([`SpanLocate::enclosure_hull`]): a sign read at the ends alone would
/// miss a piece that turns back between them. A line's derivative reads
/// no parameter, so its sign is certified at either.
///
/// **A clamped (`Trv`) rate's bracket is read**: it brackets the values
/// the computation defined, and the rate is one of them, wherever the
/// curve has one. A line, a circle and an ellipse have no partial
/// operation. A spiric's are the root of `ρ² − d²` and the quotient by
/// it: its tube reaches no nearer its axis than the plane stands, so the
/// radicand is never negative, and it is zero only where the oval touches
/// itself. A spline's are its quotients by differences of knots that
/// bound a nonempty span and by its weight, both positive. A direction's
/// is the quotient by its chord's length, positive for a member with a
/// direction. So a clamp here says only that an enclosure overestimates.
/// At the self-touch the curve has no rate but is continuous, and a
/// coordinate that rises on both sides of a station rises through it.
fn runs_along<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T), dir: UnitVec3<T>) -> bool {
    carrier
        .deriv(t0.enclosure_hull(t1))
        .dot(dir.get())
        .structure_positive()
}

/// **One piece of an edge read as a segment**: the chord between the
/// carrier's points at the piece's ends, run on to the piece's cover's
/// range along it where the piece may turn back ([`Chord::curved`]), with
/// the piece's bulge off the chord's line. Every point of the piece is
/// within `bulge` of the segment `a..b`: its foot on the chord's line lies
/// between them, and it stands no farther off the line than the cover
/// does.
#[derive(Clone, Debug)]
struct Chord<T: Real> {
    a: Point3<T>,
    b: Point3<T>,
    /// The direction of the chord's line. A straight piece's is its
    /// edge's own: a piece of an edge held as an enclosure can be
    /// shorter than its ends' enclosures are wide, and the direction
    /// between them is then no direction.
    dir: UnitVec3<T>,
    /// The cover's FAR distance from the chord's line; `None` for a piece
    /// with no cover, which is then read as no distance from anything.
    bulge: Option<T>,
}

impl<T: SpanLocate> Chord<T> {
    /// A straight piece: the segment itself, along `dir`.
    fn straight(a: Point3<T>, b: Point3<T>, dir: UnitVec3<T>) -> Self {
        Self {
            a,
            b,
            dir,
            bulge: Some(T::zero()),
        }
    }

    /// A vertex, as a piece of no length: it is read FROM other pieces'
    /// lines only, so its own direction is never read.
    fn vertex(p: Point3<T>) -> Self {
        Self::straight(p, p, UnitVec3::exact_x())
    }

    /// The chord's line from `a`, and the range the piece spans along
    /// it.
    fn line(&self) -> (Line<T>, (T, T)) {
        let line = Line {
            origin: self.a,
            dir: self.dir,
        };
        let along = (self.b - self.a).dot(self.dir.get());
        (line, (along.min(T::zero()), along.max(T::zero())))
    }

    /// A curved piece of `carrier` over `(t0, t1)` under `cover`.
    ///
    /// Where the piece runs one way along its chord ([`runs_along`]), its
    /// points' feet on the chord's line lie between its two ends', and the
    /// segment is the chord itself, run on by nothing. Elsewhere the chord
    /// is run on to the cover's range along it. That range is a
    /// difference of supports read from the world's origin, so its
    /// rounding is about the distance out times the direction's width,
    /// which grows as the piece shrinks: far out, a piece short enough to
    /// part two edges can be run on past the gap between them.
    fn curved(carrier: &Curve3<T>, (t0, t1): (T, T), cover: Option<Cover<T>>) -> Self {
        let (p, q) = (carrier.eval(t0), carrier.eval(t1));
        let dir = UnitVec3::chord(q - p).0;
        let Some(cover) = cover else {
            return Self {
                a: p,
                b: q,
                dir,
                bulge: None,
            };
        };
        let line = Line { origin: p, dir };
        let bulge = Some(cover.range_about(&Around::Line(line)).1);
        if runs_along(carrier, (t0, t1), dir) {
            return Self {
                a: p,
                b: q,
                dir,
                bulge,
            };
        }
        let u = line.dir.get();
        let base = (p - Point3::origin()).dot(u);
        let (lo, hi) = cover.range_along(u);
        Self {
            a: line.at((lo - base).min(T::zero())),
            b: line.at((hi - base).max((q - p).norm())),
            dir,
            bulge,
        }
    }

    /// A piece of a circle's arc of radius `radius` between the angles
    /// `t0` and `t1`: its chord and its sagitta, `r·(1 − cos(Δ/2))`, in
    /// closed form. An arc under a half turn lies between its chord's
    /// ends along the chord, so the chord is not run on, and no cover is
    /// built or read.
    fn of_circle(carrier: &Curve3<T>, (t0, t1): (T, T), radius: T) -> Self {
        let (p, q) = (carrier.eval(t0), carrier.eval(t1));
        let half = (t1 - t0) * T::from_f64(0.5);
        Self {
            a: p,
            b: q,
            dir: UnitVec3::chord(q - p).0,
            bulge: Some(radius.abs() * (T::one() - half.cos())),
        }
    }

    /// **The least distance between this piece and `other`, from
    /// below**: the greater of the two pieces' readings off their own
    /// chords' lines ([`Self::off_line`]). One alone reads nothing where
    /// the other piece crosses its line beyond its end and runs back
    /// over it (an edge passing just under the end of a slanted one):
    /// off the line the offsets change side, and along it the ranges
    /// overlap. The segment crossed is then wholly to one side of the
    /// other's line, and that reading holds.
    fn below(&self, other: &Self) -> T {
        raised(
            raised(T::zero(), self.off_line(other)),
            other.off_line(self),
        )
    }

    /// The least distance between this piece and `other`, from below,
    /// read off this chord's line, differences first. A point of
    /// `other`'s segment has an offset off the line that is affine along
    /// the segment, so its length is at least the least of that affine
    /// map's ([`least_norm`]); and its coordinate along the line stands
    /// outside this chord's own range by at least the gap between the
    /// two ranges. The two are square to one
    /// another. Each piece is within its bulge of its segment, so both
    /// bulges come off. Exact for a point and for a parallel segment.
    ///
    /// Nothing is read through a cover's own near distance: a segment's
    /// from a line parallel to it divides by an enclosure holding zero,
    /// and an arc's from a line in the arc's plane reads zero.
    fn off_line(&self, other: &Self) -> T {
        let (Some(mine), Some(theirs)) = (self.bulge, other.bulge) else {
            return T::zero();
        };
        let (line, (lo, hi)) = self.line();
        let u = line.dir.get();
        let perp = least_norm(line.offset(other.a), line.offset(other.b));
        let (c0, c1) = ((other.a - self.a).dot(u), (other.b - self.a).dot(u));
        let out = (c0.min(c1) - hi).max(lo - c0.max(c1)).max(T::zero());
        ((perp.powi(2) + out.powi(2)).sqrt() - mine - theirs).max(T::zero())
    }

    /// **The least distance between this piece and the circle `core`,
    /// from below**: its segment's, less its bulge. Off the circle's axis
    /// a point of the segment has an offset affine along it, at least the
    /// least of that affine map's ([`least_norm`]) and at most the longer
    /// end's; along the axis its height lies between the two ends'. The
    /// circle is `|ρ − r|` off radially and the height off axially, the
    /// two square to one another. Differences first, and no quotient by
    /// the segment's lean off the axis: a segment parallel to the axis
    /// has none.
    fn below_circle(&self, core: &Core<T>) -> T {
        let Some(bulge) = self.bulge else {
            return T::zero();
        };
        let axis = Line {
            origin: core.axis.origin,
            dir: UnitVec3::chord(core.axis.dir.get()).0,
        };
        let u = axis.dir.get();
        let (w0, w1) = (axis.offset(self.a), axis.offset(self.b));
        let inner = least_norm(w0, w1);
        let outer = w0.norm().max(w1.norm());
        let r = core.radius.abs();
        let radial = (inner - r).max(r - outer).max(T::zero());
        let (h0, h1) = ((self.a - axis.origin).dot(u), (self.b - axis.origin).dot(u));
        let height = h0.min(h1).max(T::zero() - h0.max(h1)).max(T::zero());
        ((radial.powi(2) + height.powi(2)).sqrt() - bulge).max(T::zero())
    }

    /// The least distance between this piece and the point `p`, from
    /// below: `p`'s distance from the segment, less the bulge.
    fn below_point(&self, p: Point3<T>) -> T {
        let Some(bulge) = self.bulge else {
            return T::zero();
        };
        let (line, span) = self.line();
        (line.distance_within(p, span) - bulge).max(T::zero())
    }
}

/// **Which points a near run is measured FROM** ([`NearRun`]): the shared
/// cell, given explicitly. An edge's own span (the arc between its two
/// vertices) or a vertex shared alone. Whether an edge's near run should
/// be read from its span or from its whole carrier is not settled; the
/// caller states which it reads, and nothing in the bracket depends on
/// it but the pieces it is handed.
#[derive(Clone, Copy, Debug)]
pub enum RunFrom<'c, T: Real> {
    /// The edge on this carrier over this span.
    Span(&'c Curve3<T>, (T, T)),
    /// An edge whose start is kept ([`RunStart`]).
    Kept(&'c RunStart<T>),
    /// A vertex.
    Point(Point3<T>),
}

/// **A part of a face's boundary that does not meet what the face shares
/// with another** (a stranger, [`NearRun`]): which parts those are is
/// the caller's, by key.
#[derive(Clone, Copy, Debug)]
pub enum RunPart<'c, T: Real> {
    /// An edge on this carrier over this span.
    Edge(&'c Curve3<T>, (T, T)),
    /// An edge whose start is kept ([`RunStart`]).
    Kept(&'c RunStart<T>),
    /// An edge with no readable geometry: it reads as no distance from
    /// anything, and is never cut, so a run beside it does not rise. The
    /// part reading's targets carry one for a boundary edge with no arc
    /// (`topo`'s `Keyed::all_parts`).
    Unread,
    /// A vertex.
    Vertex(Point3<T>),
}

/// How many times each curved edge's span is halved for a near run's
/// first state ([`NearRun::of`]): four pieces. A line is one exact
/// piece, a point is never cut. A structure constant: verdicts are
/// pinned unchanged at two, four and eight pieces.
pub(crate) const NEAR_RUN_START_HALVINGS: u32 = 2;

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static START_HALVINGS: core::cell::Cell<Option<u32>> = const { core::cell::Cell::new(None) };
}

/// **`f` with every near run on this thread starting at `halvings`**
/// halvings of each curved edge, in place of [`NEAR_RUN_START_HALVINGS`]:
/// the door a row pins a whole body's verdict at several starts by
/// (`topo`'s `near_run_bodies` row
/// `the_verdicts_are_the_same_from_two_four_and_eight_pieces`).
#[cfg(any(test, feature = "test-support"))]
pub fn with_near_run_start<R>(halvings: u32, f: impl FnOnce() -> R) -> R {
    let was = START_HALVINGS.with(|s| s.replace(Some(halvings)));
    let out = f();
    START_HALVINGS.with(|s| s.set(was));
    out
}

fn start_halvings() -> u32 {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(h) = START_HALVINGS.with(core::cell::Cell::get) {
        return h;
    }
    NEAR_RUN_START_HALVINGS
}

/// An edge or a point as a near run cuts it: its carrier, and what is
/// read about it whole.
#[derive(Clone, Debug)]
struct RunSide<T: Real> {
    /// `None` for a point, or a part with no readable geometry.
    carrier: Option<Curve3<T>>,
    /// The whole circle an arc of a circle lies on.
    round: Option<Core<T>>,
    /// An ellipse's gauge.
    gauge: Option<geom::cover::EllipseGauge<T>>,
    /// The edge's cover over its whole span, for a curved edge.
    whole: Option<Cover<T>>,
}

/// One piece of a side: its span (`None` for a point), its chord, and
/// points ON the curve (its ends and middle) for the high end.
#[derive(Clone, Debug)]
struct RunPiece<T: Real> {
    span: Option<(T, T)>,
    chord: Chord<T>,
    on: Vec<Point3<T>>,
}

/// **An edge as every near run starts it**: what is read about it whole,
/// and its first pieces. Both are read off the edge alone (its carrier and
/// its span) and never off what a run reads it against, so a caller that
/// runs to or from one edge many times keeps this beside the edge and hands
/// it in ([`RunFrom::Kept`], [`RunPart::Kept`]): the run is the one the edge
/// itself starts, and the edge is covered once. It is a part's dearest
/// share on a spline, whose cover reads every one of its spans.
#[derive(Clone, Debug)]
pub struct RunStart<T: Real> {
    side: Arc<RunSide<T>>,
    pieces: Vec<RunPiece<T>>,
    /// The halvings the pieces were cut at, which only a row varies.
    halvings: u32,
}

impl<T: SpanLocate> RunStart<T> {
    /// The start of the edge on `carrier` over `span`.
    #[must_use]
    pub fn of(carrier: &Curve3<T>, span: (T, T)) -> Self {
        let halvings = start_halvings() + u32::from(mutant("of-halvings"));
        let span = if mutant("of-span") {
            span
        } else {
            held_span(carrier, span)
        };
        let side = RunSide::of(Some(carrier), Some(span));
        let pieces = side.start(span, halvings + u32::from(mutant("of-pieces")));
        Self {
            side: Arc::new(side),
            pieces,
            halvings,
        }
    }

    /// The start of a point, or of nothing readable where there is none.
    fn of_point(p: Option<Point3<T>>) -> Self {
        Self {
            side: Arc::new(RunSide::of(None, None)),
            pieces: p.map(RunPiece::point).into_iter().collect(),
            halvings: start_halvings(),
        }
    }

    /// This start, handed to a run: cut as the run would cut it.
    fn handed(&self) -> Self {
        debug_assert_eq!(
            self.halvings,
            start_halvings(),
            "a kept start is handed to runs that start at the halvings it was cut at"
        );
        if mutant("handed-drop") {
            let mut s = self.clone();
            if s.pieces.len() > 1 {
                s.pieces.pop();
            }
            return s;
        }
        self.clone()
    }
}

/// PROBE: one line in `$STARTS` for each reading of an edge whole: the
/// site, the edge, and the time it took.
pub fn traced<T: Real, R>(site: &str, c: &Curve3<T>, span: (T, T), f: impl FnOnce() -> R) -> R {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    use std::io::Write as _;
    static TO: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> =
        std::sync::OnceLock::new();
    let to = TO.get_or_init(|| {
        let path = std::env::var("STARTS").ok()?;
        std::fs::File::create(path).ok().map(std::sync::Mutex::new)
    });
    let Some(to) = to else { return f() };
    let at = std::time::Instant::now();
    let out = f();
    let took = at.elapsed().as_nanos();
    let text = format!("{c:?}{span:?}");
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    let kind = text.split(['(', ' ', '{']).next().unwrap_or("?").to_owned();
    writeln!(to.lock().unwrap(), "{site} {kind} {:x} {took}", h.finish()).unwrap();
    out
}

/// PROBE: whether the mutant `name` is on (`MUT` in the environment).
pub fn mutant(name: &str) -> bool {
    static ON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("MUT").unwrap_or_default()) == name
}

/// A live pair: a piece of the shared cell against a piece of stranger
/// `of`, its distance from below and the least distance between their
/// points on the curves.
#[derive(Clone, Debug)]
struct RunPair<T: Real> {
    from: RunPiece<T>,
    of: usize,
    to: RunPiece<T>,
    low: T,
    /// An unread stranger's pair: it reads zero and is never cut.
    fixed: bool,
}

/// **The middle of a piece's span, as a cut**: where both ends are held
/// points, their middle taken in `f64` and entered as the constant it is,
/// so a cut of a span whose halvings round still has point ends (a
/// spline's piece over a window with a box end has no cover, and reads
/// nothing); otherwise the middle at the scalar.
fn cut_middle<T: SpanLocate>(t0: T, t1: T) -> T {
    match (t0.point_value(), t1.point_value()) {
        // from_f64: owed(the-near-runs-cutter-lifts-its-f64-parameters-to-the-runs-scalar) — a cut place read off the span's point ends
        (Some(a), Some(b)) => T::from_f64(geom::mid_param(a, b)),
        _ => geom::mid_param(t0, t1),
    }
}

/// **A span as a near run cuts it**: on a periodic spline, moved by whole
/// periods so it starts in the base turn, its ends entered as the
/// constants they are, where the carrier's own reading of a far turn
/// at a box scalar would give every piece box ends; any other span as
/// it is.
fn held_span<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> (T, T) {
    let Curve3::Periodic(spline) = carrier else {
        return (t0, t1);
    };
    let (Some(a), Some(b), Some(period), Some(lo)) = (
        t0.point_value(),
        t1.point_value(),
        spline.period().point_value(),
        spline.base_span_in().0.point_value(),
    ) else {
        return (t0, t1);
    };
    let turns = ((a - lo) / period).floor();
    if turns == 0.0 || !turns.is_finite() {
        return (t0, t1);
    }
    let shift = turns * period;
    // from_f64: owed(the-near-runs-cutter-lifts-its-f64-parameters-to-the-runs-scalar) — the cut's ends, shifted by whole turns at f64
    (T::from_f64(a - shift), T::from_f64(b - shift))
}

/// The low end of `x`'s bracket, for ordering; poison reads lowest. A
/// clamped bracket's end is read: every value read so is a distance
/// (`geom::cover::low_end` says when that is a reading).
fn key_lo<T: SpanLocate>(x: T) -> f64 {
    x.structure_bracket()
        .map_or(f64::NEG_INFINITY, |(lo, _)| lo)
}

/// The high end of `x`'s bracket, for ordering; poison reads highest.
fn key_hi<T: SpanLocate>(x: T) -> f64 {
    x.structure_bracket().map_or(f64::INFINITY, |(_, hi)| hi)
}

/// **The distance from a part (an edge's span, or a point) to a set of
/// targets (edges and points), as an enclosure** (`docs/DESIGN.md`
/// `[topology.tiers]`; the part reading beside two faces' shared cell
/// reads a part of one face's boundary against the other face's whole
/// boundary, and against its trim): a low end that is a distance from
/// below and a high end that is a distance between two points ON the
/// part and a target, refined by cutting the pair that holds the low end
/// until its caller's decision resolves (`[tolerance.measure]`).
///
/// - **The low end** is the least, over the live pairs (a piece of the
///   part against a piece of a target), of the pair's distance from
///   below, and never past the high end. A pair's reading is the
///   greatest of every bound that holds for it: the two chords' readings
///   off each other's lines ([`Chord::below`], [`Chord::below_point`]),
///   a straight piece or a point about a whole circle
///   ([`Chord::below_circle`]), a curved edge's whole cover about the
///   other's whole circle, an ellipse's gauge ([`piece_below`],
///   [`geom::cover::EllipseGauge::distance_below`]), and the low of the pair it was cut
///   from. A reading that is no enclosure is left out and the others
///   stand ([`raised`]), so a pair with none of them reads zero (it
///   under-reads and is kept), and no cut lowers the low end.
/// - **The high end** is the least distance found between the ends and
///   middles of two pieces, each on its curve, that certifies: a true
///   distance between a point of the part and a point of a target.
/// - **One step** cuts the pair that holds the least low (the first in
///   the live list where several do) through its longer piece's middle
///   parameter (the shared side's where they are as long; a point never),
///   and drops every pair whose low is at or past the high end: such a
///   pair holds no point nearer than the high end, and the low end is
///   taken no higher than it.
///
/// **The bracket is a memo of one deterministic sequence**: its state
/// after `n` cuts is a function of the shared cell, the strangers in the
/// order handed and the start ([`NEAR_RUN_START_HALVINGS`]) alone, never
/// of who asked for the cuts or why. The live list is ordered by
/// stranger, then the shared piece's parameter, then the stranger
/// piece's; a cut pair's two halves take its place, the lower parameter
/// first.
///
/// Nothing here decides a sign: orderings read each enclosure's ends,
/// and the caller decides what the two ends mean.
#[derive(Clone, Debug)]
pub struct NearRun<T: Real> {
    from: Arc<RunSide<T>>,
    strangers: Vec<(Arc<RunSide<T>>, T)>,
    live: Vec<RunPair<T>>,
    high: Option<(T, usize)>,
    cuts: u32,
}

impl<T: SpanLocate> RunSide<T> {
    fn of(carrier: Option<&Curve3<T>>, span: Option<(T, T)>) -> Self {
        let Some(carrier) = carrier else {
            return Self {
                carrier: None,
                round: None,
                gauge: None,
                whole: None,
            };
        };
        let round = carrier
            .as_circle()
            .zip(centre_line(carrier))
            .map(|(circle, axis)| Core {
                axis,
                radius: circle.radius(),
            });
        let whole = match (carrier.as_line(), span) {
            (None, Some((t0, t1))) => carrier.cover_over(ParamWindow::new(t0, t1)).ok(),
            _ => None,
        };
        Self {
            carrier: Some(carrier.clone()),
            round,
            gauge: carrier.as_ellipse().map(|e| e.gauge_at(T::zero())),
            whole,
        }
    }

    fn is_line(&self) -> bool {
        self.carrier.as_ref().is_some_and(|c| c.as_line().is_some())
    }

    /// The piece of this side over `span`.
    fn piece(&self, (t0, t1): (T, T)) -> Option<RunPiece<T>> {
        let carrier = self.carrier.as_ref()?;
        let mid = cut_middle(t0, t1);
        let chord = if let Some(line) = carrier.as_line() {
            Chord::straight(carrier.eval(t0), carrier.eval(t1), line.dir)
        } else if let Some(circle) = self
            .round
            .as_ref()
            .filter(|_| key_hi(t1 - t0) < core::f64::consts::PI)
        {
            // The closed form holds an arc under a half turn
            // ([`Chord::of_circle`]); a longer piece, which no start
            // under two halvings of a whole circle cuts, is read by its
            // cover.
            Chord::of_circle(carrier, (t0, t1), circle.radius)
        } else {
            Chord::curved(
                carrier,
                (t0, t1),
                carrier.cover_over(ParamWindow::new(t0, t1)).ok(),
            )
        };
        Some(RunPiece {
            span: Some((t0, t1)),
            chord,
            on: vec![carrier.eval(t0), carrier.eval(mid), carrier.eval(t1)],
        })
    }

    /// This side's first pieces: a line whole, a curve halved `halvings`
    /// times.
    fn start(&self, span: (T, T), halvings: u32) -> Vec<RunPiece<T>> {
        let halvings = if self.is_line() { 0 } else { halvings };
        halved(span, halvings, cut_middle)
            .into_iter()
            .filter_map(|s| self.piece(s))
            .collect()
    }
}

impl<T: SpanLocate> RunPiece<T> {
    fn point(p: Point3<T>) -> Self {
        Self {
            span: None,
            chord: Chord::vertex(p),
            on: vec![p],
        }
    }

    fn length(&self) -> f64 {
        key_lo((self.chord.b - self.chord.a).norm())
    }

    /// **This piece of `side` cut through its span's middle**, or `None`
    /// at the floor no cut goes past: the chord is not certainly longer
    /// than nothing, the span has no middle strictly inside it, or a half
    /// has no direction. The halves are asked, not foretold from the
    /// whole: a chord a little longer than its ends' rounding halves to
    /// one that is not.
    fn halves(&self, side: &RunSide<T>) -> Option<[Self; 2]> {
        let (t0, t1) = self.span?;
        let mid = cut_middle(t0, t1);
        let inside = key_hi(t0) < key_lo(mid) && key_hi(mid) < key_lo(t1);
        if !inside || self.length() <= 0.0 {
            return None;
        }
        let halves = [side.piece((t0, mid))?, side.piece((mid, t1))?];
        halves.iter().all(Self::has_direction).then_some(halves)
    }

    /// Whether the chord's direction is one: poison is what the chord
    /// between two ends no farther apart than their rounding reads.
    fn has_direction(&self) -> bool {
        let d = self.chord.dir.get();
        [d.x, d.y, d.z]
            .iter()
            .all(|c| c.structure_bracket().is_some())
    }
}

impl<T: SpanLocate> NearRun<T> {
    /// **The bracket of the run from `from` to `strangers`**, at its
    /// first state; `None` where there is no stranger (the face runs to
    /// its own far side, and has no high end).
    #[must_use]
    pub fn of(from: RunFrom<'_, T>, strangers: &[RunPart<'_, T>]) -> Option<Self> {
        if strangers.is_empty() {
            return None;
        }
        let start = match from {
            RunFrom::Span(carrier, span) => {
                traced("from", carrier, span, || RunStart::of(carrier, span))
            }
            RunFrom::Kept(start) => start.handed(),
            RunFrom::Point(p) => RunStart::of_point(Some(p)),
        };
        let from_pieces = start.pieces;
        let mut run = Self {
            from: start.side,
            strangers: Vec::with_capacity(strangers.len()),
            live: Vec::new(),
            high: None,
            cuts: 0,
        };
        for (of, part) in strangers.iter().enumerate() {
            let RunStart { side, pieces, .. } = match *part {
                RunPart::Edge(carrier, span) => {
                    traced("target", carrier, span, || RunStart::of(carrier, span))
                }
                RunPart::Kept(start) => start.handed(),
                RunPart::Unread => RunStart::of_point(None),
                RunPart::Vertex(p) => RunStart::of_point(Some(p)),
            };
            let whole = run.whole_reading(&side);
            run.strangers.push((side, whole));
            if matches!(part, RunPart::Unread) {
                // No distance from anything: a pair that reads zero and is
                // never cut.
                let point = from_pieces[0].clone();
                run.live.push(RunPair {
                    from: point.clone(),
                    of,
                    to: RunPiece {
                        span: None,
                        chord: point.chord,
                        on: Vec::new(),
                    },
                    low: T::zero(),
                    fixed: true,
                });
                continue;
            }
            for to in pieces {
                for from in &from_pieces {
                    let pair = run.pair(from.clone(), of, to.clone(), None);
                    run.live.push(pair);
                }
            }
        }
        run.prune();
        Some(run)
    }

    /// The low end: the least live pair's reading, never past the high
    /// end.
    #[must_use]
    pub fn low(&self) -> T {
        let least = self.live.iter().map(|p| p.low).reduce(T::min);
        let low = match (least, self.high) {
            (Some(l), Some((h, _))) => l.min(h),
            (Some(l), None) => l,
            (None, Some((h, _))) => h,
            (None, None) => T::zero(),
        };
        low.max(T::zero())
    }

    /// The high end: the least distance found between a point of the
    /// shared cell and a point of a stranger, and which stranger (its
    /// index in the list handed to [`Self::of`]). `None` where every
    /// stranger is unread.
    #[must_use]
    pub fn high(&self) -> Option<(T, usize)> {
        self.high
    }

    /// The cuts made so far.
    #[must_use]
    pub fn cuts(&self) -> u32 {
        self.cuts
    }

    /// **One cut**: the live pair holding the least low, through its
    /// longer piece, or the other where that one is at its floor
    /// ([`RunPiece::halves`]). `false` where neither can be cut (two
    /// points, an unread stranger, or two pieces at their floors), and
    /// nothing is cut or counted. The run ends there though another pair
    /// may still be cut: the low end is the least of the pairs' lows, and
    /// this pair's no longer rises, so no other cut raises it.
    pub fn step(&mut self) -> bool {
        let Some(at) = self.least() else {
            return false;
        };
        let pair = &self.live[at];
        if pair.fixed {
            return false;
        }
        let from = || Some((true, pair.from.halves(&self.from)?));
        let to = || Some((false, pair.to.halves(&self.strangers[pair.of].0)?));
        let cut = if pair.from.length() >= pair.to.length() {
            from().or_else(to)
        } else {
            to().or_else(from)
        };
        let Some((cut_from, halves)) = cut else {
            return false;
        };
        let pair = self.live.remove(at);
        let made = halves.map(|half| {
            let (from, to) = if cut_from {
                (half, pair.to.clone())
            } else {
                (pair.from.clone(), half)
            };
            self.pair(from, pair.of, to, Some(pair.low))
        });
        let [lower, upper] = made;
        self.live.splice(at..at, [lower, upper]);
        self.cuts += 1;
        self.prune();
        true
    }

    /// **The bracket's whole state, as numbers**: its cuts, the bracket
    /// of its low and high ends, and each live pair's stranger, its two
    /// pieces' parameter spans (`None` for a point) and its low's bracket.
    /// Two brackets in one state read equal.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn state(&self) -> NearRunState {
        let bracket = |x: T| x.structure_bracket().unwrap_or((f64::NAN, f64::NAN));
        let span = |p: &RunPiece<T>| p.span.map(|(a, b)| (bracket(a), bracket(b)));
        NearRunState {
            cuts: self.cuts,
            low: bracket(self.low()),
            high: self.high.map(|(h, of)| (bracket(h), of)),
            live: self
                .live
                .iter()
                .map(|p| (p.of, span(&p.from), span(&p.to), bracket(p.low)))
                .collect(),
        }
    }

    /// The live pair holding the least low, the first in the list where
    /// several do.
    fn least(&self) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (k, pair) in self.live.iter().enumerate() {
            let key = key_lo(pair.low);
            if best.is_none_or(|(_, b)| key < b) {
                best = Some((k, key));
            }
        }
        best.map(|(k, _)| k)
    }

    /// Drop every pair whose low is at or past the high end.
    fn prune(&mut self) {
        if let Some((high, _)) = self.high {
            let high = key_hi(high);
            self.live.retain(|p| key_lo(p.low) < high);
        }
    }

    /// A stranger's reading about the shared cell's whole circle, or the
    /// shared cell's about the stranger's: each bounds every piece of the
    /// stranger.
    fn whole_reading(&self, to: &RunSide<T>) -> T {
        let about = |cover: &Option<Cover<T>>, circle: &Option<Core<T>>| {
            Some(
                cover
                    .as_ref()?
                    .range_about(&Around::Circle(*circle.as_ref()?))
                    .0,
            )
        };
        [
            about(&self.from.whole, &to.round),
            about(&to.whole, &self.from.round),
        ]
        .into_iter()
        .flatten()
        .fold(T::zero(), raised)
    }

    /// The pair `from` against `to` of stranger `of`, read; `floor` the
    /// low of the pair it was cut from. The high end and the bracket's
    /// high are read too.
    fn pair(
        &mut self,
        from: RunPiece<T>,
        of: usize,
        to: RunPiece<T>,
        floor: Option<T>,
    ) -> RunPair<T> {
        let low = self.read(&from, of, &to, floor);
        let high = from
            .on
            .iter()
            .flat_map(|p| to.on.iter().map(move |q| (*p - *q).norm()))
            .filter(|h| h.structure_bracket().is_some())
            .reduce(|x, y| if key_hi(y) < key_hi(x) { y } else { x });
        if let Some(h) = high
            && self.high.is_none_or(|(best, _)| key_hi(h) < key_hi(best))
        {
            self.high = Some((h, of));
        }
        RunPair {
            from,
            of,
            to,
            low,
            fixed: false,
        }
    }

    /// The distance from below between `from` and `to` of stranger `of`:
    /// the greatest of every bound that holds for the two pieces and is
    /// an enclosure ([`raised`]), `floor` among them, the low of the
    /// pair they were cut from. What was proved of a pair so holds of
    /// both its halves, whatever a half reads.
    fn read(&self, from: &RunPiece<T>, of: usize, to: &RunPiece<T>, floor: Option<T>) -> T {
        let (stranger, whole) = &self.strangers[of];
        let low = floor.map_or(*whole, |floor| raised(*whole, floor));
        let (a, b) = (&from.chord, &to.chord);
        match (from.span.is_some(), to.span.is_some()) {
            (true, true) => {
                let mut d = raised(low, a.below(b));
                if let Some(circle) = &stranger.round {
                    d = raised(d, a.below_circle(circle));
                }
                if let Some(circle) = &self.from.round {
                    d = raised(d, b.below_circle(circle));
                }
                if let (Some(gauge), Some(bulge)) = (&self.from.gauge, b.bulge) {
                    d = raised(d, piece_below(gauge, b.a, b.b, bulge));
                }
                if let (Some(gauge), Some(bulge)) = (&stranger.gauge, a.bulge) {
                    d = raised(d, piece_below(gauge, a.a, a.b, bulge));
                }
                d
            }
            (true, false) => {
                // A vertex has no line of its own: it is read off the
                // shared piece's line, which is its distance from the
                // segment.
                let mut d = raised(low, a.off_line(b));
                if let Some(circle) = &self.from.round {
                    d = raised(d, b.below_circle(circle));
                }
                if let Some(gauge) = &self.from.gauge {
                    d = raised(d, gauge.distance_below(b.a));
                }
                d
            }
            (false, true) => {
                let mut d = raised(low, b.below_point(a.a));
                if let Some(circle) = &stranger.round {
                    d = raised(d, a.below_circle(circle));
                }
                if let Some(gauge) = &stranger.gauge {
                    d = raised(d, gauge.distance_below(a.a));
                }
                d
            }
            (false, false) => raised(low, (a.a - b.a).norm()),
        }
    }
}

/// A [`NearRun`]'s whole state, as numbers ([`NearRun::state`]).
#[cfg(test)]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NearRunState {
    /// The cuts made.
    pub cuts: u32,
    /// The low end's bracket.
    pub low: (f64, f64),
    /// The high end's bracket, and its stranger.
    pub high: Option<((f64, f64), usize)>,
    /// Each live pair: its stranger, the shared piece's span, the
    /// stranger piece's span, and its low's bracket.
    #[allow(clippy::type_complexity)]
    pub live: Vec<(
        usize,
        Option<SpanBrackets>,
        Option<SpanBrackets>,
        (f64, f64),
    )>,
}

/// A piece's parameter span, each end's bracket.
#[cfg(test)]
pub(crate) type SpanBrackets = ((f64, f64), (f64, f64));

/// **How far a piece stands from an ellipse, from below**: every point
/// of the piece within `bulge` of the segment `a..b` ([`Chord`]). Along
/// the segment the foot's coordinates ([`geom::cover::EllipseGauge::coords`])
/// run affinely, so its gauge `g` is at least their least norm
/// ([`least_norm`]) and at most the greater end's, and `|1 − g|` is at
/// least how far that range stands from one; its height is at least the
/// nearer end's where both ends are on one side of the plane, and zero
/// otherwise. With those two the point form
/// ([`geom::cover::EllipseGauge::distance_below`]) bounds each point of
/// the segment, and a point of the piece stands at most `bulge` nearer.
/// An ellipse whose least semi-axis is not positive reads zero.
fn piece_below<T: Real>(
    gauge: &geom::cover::EllipseGauge<T>,
    a: Point3<T>,
    b: Point3<T>,
    bulge: T,
) -> T {
    let zero = T::zero();
    let sigma = gauge.sigma();
    let ((s0, t0, h0), (s1, t1, h1)) = (gauge.coords(a), gauge.coords(b));
    let least = least_norm(Vec3::new(s0, t0, zero), Vec3::new(s1, t1, zero));
    let most = (s0.powi(2) + t0.powi(2))
        .sqrt()
        .max((s1.powi(2) + t1.powi(2)).sqrt());
    let off = (least - T::one()).max(T::one() - most).max(zero);
    let height = h0.min(h1).max((zero - h0).min(zero - h1)).max(zero);
    let across = sigma * off;
    let reading = ((height.powi(2) + across.powi(2)).sqrt() - bulge).max(zero);
    sigma.select_le_zero(zero, reading)
}

#[cfg(test)]
mod piece_fuzz;

/// **The near run's rows**: its readings against closed forms, at `f64`
/// and at a box scalar, and its pieces' forms.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::super::*;
    use super::*;

    fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
        Point3::new(x, y, z)
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    /// A circle of radius `r` about the origin in the `xy` plane.
    fn circle(r: f64) -> Curve3<f64> {
        Curve3::circle(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            v(1.0, 0.0, 0.0),
        )
    }

    /// The segment from `a` to `b`, over its length.
    fn segment(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
        let (dir, length) = geom_core::UnitVec3::chord(b - a);
        (Curve3::line(a, dir), (0.0, length))
    }

    /// `q` turned 0.7 rad about `(1, 2, 3)` and moved a hundred units
    /// out: a pose no coordinate of which is dyadic.
    fn posed(q: Point3<f64>) -> Point3<f64> {
        let k = v(1.0, 2.0, 3.0).normalize();
        let w = q - p(0.0, 0.0, 0.0);
        let (sin, cos) = 0.7_f64.sin_cos();
        let turned = w * cos + k.cross(w) * sin + k * (k.dot(w) * (1.0 - cos));
        p(100.0, -100.0, 100.0) + turned
    }

    /// A clamped planar cubic in the `xy` plane, 4 long, over `(0, 1)`,
    /// raised `z` off it.
    fn wave(z: f64) -> Curve3<f64> {
        let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap();
        let control = vec![
            p(0.0, 0.0, z),
            p(1.5, 0.4, z),
            p(2.5, -0.4, z),
            p(4.0, 0.0, z),
        ];
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// A clamped cubic 4 long over `(0, 1)`, of five even spans.
    fn knotted() -> Curve3<f64> {
        let mut knots = vec![0.0; 4];
        knots.extend([0.2, 0.4, 0.6, 0.8]);
        knots.extend([1.0; 4]);
        let control = (0..8)
            .map(|i| {
                let x = 4.0 * f64::from(i) / 7.0;
                p(x, 0.3 * (3.0 * x).sin(), 0.1 * (2.0 * x).cos())
            })
            .collect();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::KnotVector::clamped(knots, 3).unwrap(),
                control,
                vec![1.0; 8],
            )
            .unwrap(),
        ))
    }

    /// `run` cut until no cut is left or `most` are made, its low end
    /// after each cut no less than before it and every piece it cut with a
    /// direction: the last low end.
    pub(super) fn cut_to_the_floor<T: SpanLocate>(
        run: &mut NearRun<T>,
        most: u32,
        what: impl Fn() -> String,
    ) -> f64 {
        let mut last = key_lo(run.low());
        while run.cuts() < most && run.step() {
            let low = key_lo(run.low());
            assert!(
                low >= last,
                "{}: {last:e} falls to {low:e} at cut {}",
                what(),
                run.cuts()
            );
            assert!(
                run.live
                    .iter()
                    .all(|pair| pair.from.has_direction() && pair.to.has_direction()),
                "{}: cut {} makes a piece with no direction",
                what(),
                run.cuts()
            );
            last = low;
        }
        last
    }

    /// A closed periodic cubic through forty points of a unit circle in
    /// the plane `z`.
    fn hoop(z: f64) -> Curve3<f64> {
        let points: Vec<Point3<f64>> = (0..40)
            .map(|i| {
                let a = core::f64::consts::TAU * f64::from(i) / 40.0;
                p(a.cos(), a.sin(), z)
            })
            .collect();
        Curve3::Periodic(std::sync::Arc::new(
            geom::PeriodicNurbs3::interpolate(&points).unwrap(),
        ))
    }

    /// An ellipse of semi-axes `a` and `b` about `centre`, square to
    /// `axis`, its `a` along `u_ref`.
    fn ellipse_at(
        centre: Point3<f64>,
        axis: Vec3<f64>,
        (a, b): (f64, f64),
        u_ref: Vec3<f64>,
    ) -> Curve3<f64> {
        Curve3::ellipse(
            centre,
            axis,
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
            u_ref,
        )
        .unwrap()
    }

    fn boxed(q: Point3<f64>) -> Point3<geom_core::Interval> {
        q.map(geom_core::Interval::from_f64)
    }

    /// The bracket from `from` to these parts, unread ones last.
    fn bracket<T: SpanLocate>(
        from: RunFrom<'_, T>,
        edges: &[(Curve3<T>, (T, T))],
        vertices: &[Point3<T>],
        unread: usize,
    ) -> Option<NearRun<T>> {
        let parts: Vec<RunPart<'_, T>> = edges
            .iter()
            .map(|(c, s)| RunPart::Edge(c, *s))
            .chain(vertices.iter().map(|&v| RunPart::Vertex(v)))
            .chain((0..unread).map(|_| RunPart::Unread))
            .collect();
        NearRun::of(from, &parts)
    }

    /// `run` refined until its low end is within a millionth of its high
    /// end, nothing is left to cut, or 4096 cuts: its low end and cuts.
    fn settled<T: SpanLocate>(mut run: NearRun<T>) -> (T, u32) {
        loop {
            let low = run.low();
            let close = run
                .high()
                .is_some_and(|(h, _)| key_lo(low) >= key_hi(h) * (1.0 - 1e-6));
            if close || run.cuts() >= 4096 || !run.step() {
                return (run.low(), run.cuts());
            }
        }
    }

    /// The near run from the edge `shared` to these parts, in metres,
    /// settled.
    fn near(
        shared: &(Curve3<f64>, (f64, f64)),
        edges: &[(Curve3<f64>, (f64, f64))],
        vertices: &[Point3<f64>],
    ) -> Option<f64> {
        bracket(RunFrom::Span(&shared.0, shared.1), edges, vertices, 0).map(|r| settled(r).0)
    }

    /// `got` is a lower bound of `truth`, to a point scalar's rounding of
    /// the stated sizes, and within `slack` of it.
    fn below(got: Option<f64>, truth: f64, slack: f64, what: &str) {
        let got = got.unwrap_or_else(|| panic!("{what}: a near run"));
        assert!(
            got <= truth * (1.0 + 1e-9) && got >= truth - slack,
            "{what}: {got:e} for {truth:e}, slack {slack:e}"
        );
    }

    /// **The near run, settled ([`NearRun`]), is from below, and within
    /// its stated under-read,
    /// where the true one is known in closed form.**
    /// - a strip's far edge, parallel: its width, to a rounding, as built
    ///   and in a generic pose a hundred units out, down to a width of
    ///   two bands;
    /// - a triangle's apex whose foot is past its base's end: the slant
    ///   to that end, to a rounding;
    /// - a regular hexagon of side 1 from one side: 1, at the vertex next
    ///   to the side's end, within two percent (one piece of the stranger
    ///   edge reads 0.866: it is cut until it does not);
    /// - a washer `1e-5` wide from its outer rim, thinner than a piece's
    ///   bulge, and a radial edge that ends `1e-7` off a rim: the width
    ///   and the gap, by the whole circle;
    /// - an ellipse's arc against a circle's arc bulging toward it, a
    ///   metre apart at their vertices: a metre less the pieces' bulges
    ///   as their covers read them, within a percent;
    /// - a straight edge `0.05` off the convex side of an ellipse's arc
    ///   at its end of greatest curvature: `0.05`, within `5e-3`. Red
    ///   where a piece's bulge is its cover's near side off the chord
    ///   and not its far side (the chords then read past the truth);
    /// - a rim passing `5e-5` under the end of a ruling: `5e-5`, the
    ///   ruling read about the rim's whole circle;
    /// - an edge passing `5e-8` under the end of a slanted one and
    ///   running back over it: `5e-8`, off its own line, where off the
    ///   slanted edge's line it reads nothing;
    /// - a part with no readable geometry reads no distance, and a face
    ///   with no such part has no near run.
    ///
    /// Red if a piece's bulge is its cover's near distance from its chord
    /// (the two arcs then read past their metre), if the far edge is
    /// read by three stations (above), or
    /// if the distance is from the shared edge's whole line (the
    /// triangle then reads its height, 1).
    #[test]
    fn the_near_run_is_from_below_and_within_its_stated_under_read() {
        for (what, pose) in [
            ("as built", (|q| q) as fn(Point3<f64>) -> Point3<f64>),
            ("posed", posed),
        ] {
            for width in [0.05, 2e-8] {
                let c = [
                    p(0.0, 0.0, 0.0),
                    p(4.0, 0.0, 0.0),
                    p(4.0, width, 0.0),
                    p(0.0, width, 0.0),
                ]
                .map(pose);
                let strip = near(&segment(c[0], c[1]), &[segment(c[2], c[3])], &[c[2], c[3]]);
                below(
                    strip,
                    width,
                    width * 1e-5,
                    &format!("a strip {width} wide, {what}"),
                );
            }
            let apex = pose(p(3.0, 1.0, 0.0));
            let base = segment(pose(p(0.0, 0.0, 0.0)), pose(p(1.0, 0.0, 0.0)));
            below(
                near(&base, &[], &[apex]),
                5.0_f64.sqrt(),
                1e-9,
                &format!("a triangle, {what}"),
            );
            let h = 0.75_f64.sqrt();
            let hex = [
                p(0.0, 0.0, 0.0),
                p(1.0, 0.0, 0.0),
                p(1.5, h, 0.0),
                p(1.0, 2.0 * h, 0.0),
                p(0.0, 2.0 * h, 0.0),
                p(-0.5, h, 0.0),
            ]
            .map(pose);
            let far: Vec<_> = (2..5).map(|k| segment(hex[k], hex[k + 1])).collect();
            below(
                near(&segment(hex[0], hex[1]), &far, &hex[2..]),
                1.0,
                2e-2,
                &format!("a hexagon, {what}"),
            );
        }
        let quarter = (0.0, core::f64::consts::FRAC_PI_2);
        below(
            near(
                &(circle(2.0), quarter),
                &[(circle(2.0 - 1e-5), quarter)],
                &[],
            ),
            1e-5,
            1e-12,
            "a thin washer",
        );
        // A radial edge that ends `1e-7` outside the rim, a hair above
        // its plane, and runs away from it.
        let spoke = segment(p(2.0 + 1e-7, 0.0, 5e-12), p(3.0, 0.0, 5e-12));
        below(
            near(&(circle(2.0), quarter), &[spoke], &[]),
            1e-7,
            1e-12,
            "a spoke beside a rim",
        );
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(0.5),
        ));
        let facing = Curve3::circle(
            p(3.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            v(1.0, 0.0, 0.0),
        );
        let half = core::f64::consts::FRAC_PI_2;
        below(
            near(
                &(ellipse.clone(), (-half, half)),
                &[(facing, (half, 3.0 * half))],
                &[],
            ),
            1.0,
            1e-2,
            "an arc against an arc",
        );
        // A straight edge on the ellipse's convex side, `0.05` off its
        // end of greatest curvature: the arc's chords stand farther from
        // it than the arc does, by their sagittas, so the bulge has to
        // come off.
        let beside = segment(p(1.05, -1.0, 0.0), p(1.05, 1.0, 0.0));
        below(
            near(&(ellipse, (-half, half)), &[beside], &[]),
            0.05,
            5e-3,
            "a line beside an ellipse's bulge",
        );
        // A rim passing `5e-5` under the low end of a ruling of its own
        // cylinder, nearer than its pieces' bulge.
        let ruling = segment(p(2.0, 0.0, 5e-5), p(2.0, 0.0, 1.0));
        let rim = (circle(2.0), (-0.6, 0.6));
        below(
            near(&ruling, &[rim], &[]),
            5e-5,
            1e-12,
            "a rim under a ruling",
        );
        // A wall's foot passing five bands under the low end of a
        // slanted edge, and on past it.
        let slant = segment(p(0.0, 1e-3, 5e-8), p(0.0, 1.0, 1.0));
        let foot = segment(p(0.0, 1.0, 0.0), p(0.0, 0.0, 0.0));
        below(
            near(&slant, &[foot], &[]),
            5e-8,
            1e-14,
            "a foot under an end",
        );
        let base = segment(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        assert_eq!(near(&base, &[], &[]), None, "no part");
        let unread = bracket(RunFrom::Span(&base.0, base.1), &[], &[p(0.0, 5.0, 0.0)], 1)
            .map(|r| settled(r).0);
        assert_eq!(unread, Some(0.0), "a part with no geometry");
    }

    /// **The near run from a vertex** is the least distance to a part
    /// that does not hold it: a segment a metre off, whose ends stand
    /// `√2` away, reads the metre; nearer the vertex a lone vertex reads
    /// its own distance.
    #[test]
    fn the_near_run_from_a_vertex_is_to_the_nearest_part() {
        let wall = segment(p(1.0, -1.0, 0.0), p(1.0, 1.0, 0.0));
        let from = |vertices: Vec<Point3<f64>>| {
            let at = RunFrom::Point(p(0.0, 0.0, 0.0));
            bracket(at, std::slice::from_ref(&wall), &vertices, 0).map(|r| settled(r).0)
        };
        below(from(vec![p(1.0, 1.0, 0.0)]), 1.0, 1e-12, "the segment");
        below(
            from(vec![p(0.0, 0.25, 0.0)]),
            0.25,
            1e-12,
            "a nearer vertex",
        );
    }

    /// **At a box scalar the near run of a thin strip is certified and
    /// its width**: a wall two bands tall, in a generic pose a hundred
    /// units out, read as enclosures; and **of a box held as a family**
    /// (a metre tall, give or take a hundredth), whose edges' ends are
    /// enclosures and no points. Red where a straight
    /// piece's direction is read between its own two ends (an enclosure
    /// that holds zero, and no direction), where a segment's distance
    /// from a line parallel to it is read through a quotient (the
    /// enclosure of the divisor holds zero and the run crosses to no
    /// lane), or the gap is a difference of absolute supports (the run
    /// then reads a fraction of the width).
    #[test]
    fn a_thin_strips_near_run_is_certified_at_a_box_scalar() {
        use geom_core::{Bounds as _, Interval};
        let iv = Interval::from_f64;
        let lift = |q: Point3<f64>| Point3::new(iv(q.x), iv(q.y), iv(q.z));
        let edge = |a: Point3<f64>, b: Point3<f64>| {
            let (a, b) = (lift(a), lift(b));
            let (dir, length) = geom_core::UnitVec3::chord(b - a);
            (Curve3::line(a, dir), (iv(0.0), length))
        };
        let width = 2e-8;
        let c = [
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, width, 0.0),
            p(0.0, width, 0.0),
        ]
        .map(posed);
        let (shared, far) = (edge(c[0], c[1]), edge(c[2], c[3]));
        let from = RunFrom::Span(&shared.0, shared.1);
        let ends = [lift(c[2]), lift(c[3])];
        let run = settled(bracket(from, std::slice::from_ref(&far), &ends, 0).expect("a run")).0;
        assert!(run.is_certified(), "certified: {run:?}");
        assert!(
            run.lo() > width * 0.999 && run.lo() <= width * (1.0 + 1e-9),
            "the wall's height: {run:?}"
        );
        // A family of boxes a metre tall, give or take a hundredth: the
        // far edge's two ends are enclosures a fiftieth of it wide.
        let tall = Interval::from_bounds(0.99, 1.01);
        let at = |x: f64, z: Interval| Point3::new(iv(x), iv(0.0), z);
        let wide = |a: Point3<Interval>, b: Point3<Interval>| {
            let (dir, length) = geom_core::UnitVec3::chord(b - a);
            (Curve3::line(a, dir), (iv(0.0), length))
        };
        let (floor, side) = (
            wide(at(0.0, iv(0.0)), at(2.0, iv(0.0))),
            wide(at(2.0, iv(0.0)), at(2.0, tall)),
        );
        let top = wide(at(2.0, tall), at(0.0, tall));
        let from = RunFrom::Span(&floor.0, floor.1);
        let corner = [at(0.0, tall)];
        let across =
            settled(bracket(from, std::slice::from_ref(&top), &corner, 0).expect("a run")).0;
        assert!(
            across.is_certified() && across.lo() > 0.9 && across.lo() <= 0.99,
            "across a box of a family: {across:?}"
        );
        let from = RunFrom::Point(at(0.0, iv(0.0)));
        let along = settled(bracket(from, std::slice::from_ref(&side), &[], 0).expect("a run")).0;
        assert!(
            along.is_certified() && along.lo() > 1.9 && along.lo() <= 2.0,
            "to a wide edge in pieces: {along:?}"
        );
    }

    /// `c` at `Interval`, as stated.
    pub(super) fn lifted(c: &Curve3<f64>) -> Curve3<geom_core::Interval> {
        c.fixture_at(geom_core::lift::Stated(geom_core::Interval::from_f64))
    }

    /// `c` moved by `by`, a spline by its control points.
    pub(super) fn shifted(c: &Curve3<f64>, by: Vec3<f64>) -> Curve3<f64> {
        match c {
            Curve3::Nurbs(n) => Curve3::Nurbs(std::sync::Arc::new(n.map_points(|q| q + by))),
            Curve3::Periodic(n) => Curve3::Periodic(std::sync::Arc::new(n.map_points(|q| q + by))),
            _ => c.translated(by).expect("a carrier with a frame moves"),
        }
    }

    /// A parameter span at `Interval`, its ends points.
    pub(super) fn held((a, b): (f64, f64)) -> (geom_core::Interval, geom_core::Interval) {
        let iv = geom_core::Interval::from_f64;
        (iv(a), iv(b))
    }

    /// **An edge is parted from its own curve run on, however far out it
    /// stands**: a stretch of a curve that ends `1.1e-8` short of the next
    /// stretch of the same curve, at the world's origin and one, a hundred
    /// and ten thousand units out. The low end passes `1.02e-8` in under a
    /// hundred cuts and stays under the gap. A spline is read to a hundred
    /// units: its derivative over a span is read off its control points
    /// where they stand, and ten thousand out its sign is not certified.
    /// One spline is a single span and one has five: the sign certifies
    /// only on a piece well under a knot spacing, so a spline of more
    /// spans takes more cuts.
    ///
    /// Cut on to where no cut is left, the low end never falls: what a
    /// cut proved is kept where the pieces at the cutter's floor read
    /// nothing.
    ///
    /// Red where a piece that runs one way along its chord is run on by
    /// its cover's range all the same: that range's rounding grows with
    /// the distance out and as the piece shrinks, and at a hundred units
    /// the low end reads zero at the cutter's floor. Red where a cut
    /// pair's low is not passed to its halves, and where a cut makes a half
    /// with no direction.
    #[test]
    fn an_edge_is_parted_from_its_own_curve_run_on_however_far_out() {
        let ellipse = ellipse_at(
            p(0.0, 0.0, 0.0),
            v(0.0, 1.0, 1.0),
            (2.0_f64.sqrt(), 1.0),
            v(0.0, 1.0, -1.0),
        );
        let spiric = Curve3::spiric(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
            geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            0.3,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        )
        .unwrap();
        for (what, curve, at, reach, farthest) in [
            ("an ellipse", ellipse, 1.571, 1.5, 1e4),
            ("a spiric oval", spiric, 0.8, 1.0, 1e4),
            ("a spline", wave(0.0), 0.45, 0.3, 100.0),
            ("a knotted spline", knotted(), 0.45, 0.3, 100.0),
        ] {
            for out in [0.0, 1.0, 100.0, 1e4]
                .into_iter()
                .filter(|&x| x <= farthest)
            {
                let there = shifted(&curve, v(out, -out, out));
                let boxed = lifted(&there);
                let gap = 1.1e-8;
                let step = gap / curve.deriv(at).norm();
                let mut run = NearRun::of(
                    RunFrom::Span(&boxed, held((at - reach, at - step))),
                    &[RunPart::Edge(&boxed, held((at, at + reach)))],
                )
                .unwrap();
                while run.cuts() < 200 && key_lo(run.low()) < 1.02e-8 && run.step() {}
                let (low, cuts) = (key_lo(run.low()), run.cuts());
                assert!(
                    low >= 1.02e-8 && low <= gap * (1.0 + 1e-3) && cuts < 100,
                    "{what}, {out} out: {low:e} in {cuts} cuts"
                );
                let last = cut_to_the_floor(&mut run, 1024, || format!("{what}, {out} out"));
                assert!(
                    last <= gap * (1.0 + 1e-3) && !run.step(),
                    "{what}, {out} out: {last:e} at the floor, {} cuts",
                    run.cuts()
                );
            }
        }
    }

    /// A planar cubic whose coordinate along its chord runs from 0 out to
    /// 1.26, back to −0.26 and on to 1: its rate along the chord is
    /// positive at both ends.
    fn turning() -> Curve3<f64> {
        let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap();
        let control = [0.0, 4.0, -3.0, 1.0].map(|x| p(x, 0.0, 0.0)).to_vec();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// **A piece that turns back along its chord is run on past its
    /// ends**: a cubic ([`turning`]), and a flat ellipse over a turn and
    /// half a radian, whose chord is the short one across its overlap.
    /// Each one's rate along the chord is positive at both ends. A point
    /// `0.05` past the piece's farthest reach along the chord reads no
    /// more than `0.05` before any cut, and after eight.
    ///
    /// Red where the sign is not asked, or asked at the two ends alone:
    /// the piece is then its bare chord, and the point reads 0.3 off the
    /// cubic and 1.3 off the ellipse.
    #[test]
    fn a_piece_that_turns_back_along_its_chord_is_run_on_past_its_ends() {
        let (top, turn) = (core::f64::consts::FRAC_PI_2, core::f64::consts::TAU);
        let flat = ellipse_at(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            (2.0, 0.1),
            v(1.0, 0.0, 0.0),
        );
        for (what, carrier, (t0, t1)) in [
            ("a cubic", turning(), (0.0, 1.0)),
            ("an ellipse", flat, (top - 0.25, top + turn + 0.25)),
        ] {
            let along = (carrier.eval(t1) - carrier.eval(t0)).normalize();
            assert!(
                carrier.deriv(t0).dot(along) > 0.0 && carrier.deriv(t1).dot(along) > 0.0,
                "{what}: the rate along the chord is positive at both ends"
            );
            let far = (0..=1000)
                .map(|k| carrier.eval(t0 + (t1 - t0) * f64::from(k) / 1000.0))
                .reduce(|x, y| if (y - x).dot(along) > 0.0 { y } else { x })
                .unwrap();
            let past = boxed(far + along * 0.05);
            let curve = lifted(&carrier);
            with_near_run_start(0, || {
                let mut run = NearRun::of(
                    RunFrom::Span(&curve, held((t0, t1))),
                    &[RunPart::Vertex(past)],
                )
                .unwrap();
                for cut in 0..=8 {
                    let low = key_lo(run.low());
                    assert!(low <= 0.05, "{what}, after {cut} cuts: {low}");
                    run.step();
                }
            });
        }
    }

    /// **A piece with box ends is its bare chord only where every member
    /// runs one way.** A needle of an ellipse, 2 by 0.001, from the end
    /// of its short axis towards the end of its long one at 0, where it
    /// turns back. To `[-0.3, 0.2]` the member ending at the box's middle
    /// runs one way and the one ending at 0.2 turns back and leaves its
    /// own chord by more than the bulge: the piece is run on. To
    /// `[-0.3, -0.1]` every member runs one way, and the piece is its
    /// chord.
    ///
    /// Red where the sign is read over the hull of the ends' middles.
    #[test]
    fn a_piece_with_box_ends_is_its_chord_only_where_every_member_runs_one_way() {
        use geom_core::Interval;
        let needle = ellipse_at(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            (2.0, 0.001),
            v(1.0, 0.0, 0.0),
        );
        let curve = lifted(&needle);
        let start = -core::f64::consts::FRAC_PI_2;
        for (end, bare) in [((-0.3, 0.2), false), ((-0.3, -0.1), true)] {
            let span = (
                Interval::from_f64(start),
                Interval::from_bounds(end.0, end.1),
            );
            let chord = Chord::curved(
                &curve,
                span,
                curve.cover_over(ParamWindow::new(span.0, span.1)).ok(),
            );
            let bulge = key_hi(chord.bulge.expect("a cover over box ends"));
            let past = |t1: f64| {
                let reach = |k: u32| needle.eval(start + (t1 - start) * f64::from(k) / 1000.0).x;
                (0..=1000).map(reach).fold(0.0, f64::max) - needle.eval(t1).x
            };
            assert!(
                past(0.5 * (end.0 + end.1)) <= bulge && (past(end.1) <= bulge) == bare,
                "to {end:?}: the last member goes {} past its end, a bulge of {bulge}",
                past(end.1)
            );
            assert_eq!(is_bare(&chord, &curve, span), bare, "to {end:?}: {chord:?}");
        }
    }

    /// **A bound that is no enclosure takes nothing from the others.** A
    /// stretch of an ellipse one step of its parameter wide has no
    /// direction, so its chord's readings are poison, and it stands two
    /// over a quarter of a unit circle: its cover about the whole circle
    /// reads that, and the run keeps it at its first state and as the arc
    /// is cut.
    ///
    /// Red where a reading that is no enclosure is folded in with the
    /// rest: the low end is then zero.
    #[test]
    fn a_bound_that_is_no_enclosure_takes_nothing_from_the_others() {
        let over = ellipse_at(
            p(0.0, 0.0, 2.0),
            v(0.0, 0.0, 1.0),
            (2.0, 1.0),
            v(1.0, 0.0, 0.0),
        );
        let (over, rim) = (lifted(&over), lifted(&circle(1.0)));
        let step = held((0.7, 0.7_f64.next_up()));
        let mut run = NearRun::of(
            RunFrom::Span(&over, step),
            &[RunPart::Edge(
                &rim,
                held((0.0, core::f64::consts::FRAC_PI_2)),
            )],
        )
        .unwrap();
        assert!(
            run.live.iter().any(|pair| !pair.from.has_direction()),
            "the stretch has a piece with no direction"
        );
        for cut in 0..=8 {
            let low = key_lo(run.low());
            assert!(low > 1.9, "after {cut} cuts: {low}");
            assert!(run.step(), "the arc is cut");
        }
    }

    /// Whether `chord` is the bare chord of the piece of `carrier` over
    /// `(t0, t1)`: run on by nothing.
    pub(super) fn is_bare(
        chord: &Chord<geom_core::Interval>,
        carrier: &Curve3<geom_core::Interval>,
        (t0, t1): (geom_core::Interval, geom_core::Interval),
    ) -> bool {
        let same = |a: Point3<geom_core::Interval>, b: Point3<geom_core::Interval>| {
            [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
                .iter()
                .all(|(a, b)| a.structure_bracket() == b.structure_bracket())
        };
        same(chord.a, carrier.eval(t0)) && same(chord.b, carrier.eval(t1))
    }

    /// A straight piece from `a` to `b` at either scalar.
    fn segment_piece<T: SpanLocate>(a: Point3<T>, b: Point3<T>) -> Chord<T> {
        Chord::straight(a, b, UnitVec3::chord(b - a).0)
    }

    /// An arc of the circle of radius `r` about `centre`, square to `z`,
    /// from the angle `t0` to `t1` off `x`.
    fn arc_of(centre: Point3<f64>, r: f64, (t0, t1): (f64, f64)) -> (Curve3<f64>, (f64, f64)) {
        let circle = Curve3::circle(
            centre,
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            v(1.0, 0.0, 0.0),
        );
        (circle, (t0, t1))
    }

    /// A curve over a span.
    type Arc = (Curve3<f64>, (f64, f64));

    /// The rounded cylinder's shape: a line a metre long from the
    /// origin, and a quarter arc of radius one half that ends `1.08e-4`
    /// off the line's start and turns away. The arc's whole circle comes
    /// within `1.2e-8` of the line, so no reading about it carries the
    /// gap.
    fn cylinder_shape() -> (Arc, Arc) {
        let line = segment(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        let arc = arc_of(
            p(-0.5, 1.08e-4, 0.0),
            0.5,
            (0.0, core::f64::consts::FRAC_PI_2),
        );
        (line, arc)
    }

    /// `run` stepped until its low end is past `fraction` of its high
    /// end, or 4096 cuts: its cuts.
    fn rise_to<T: SpanLocate>(run: &mut NearRun<T>, fraction: f64) -> u32 {
        while run.cuts() < 4096 {
            let low = key_lo(run.low());
            let high = run.high().map_or(f64::INFINITY, |(h, _)| key_hi(h));
            if low >= fraction * high || !run.step() {
                break;
            }
        }
        run.cuts()
    }

    /// **A near run's cuts stay held points at a box scalar**: a spline
    /// stranger over a span whose halvings round (a wave's arc over
    /// `(0.1, 0.7)`, 0.12 from a segment in its plane) and a periodic
    /// one started off its base turn (a hoop's sixteenth from 5.25 and
    /// from −2.75 turns, read from a point 0.1 inside it), each settled
    /// at `f64` and at `Interval`: the box scalar's low end within half
    /// of the point scalar's and never zero. Red where a cut's middle is
    /// computed at the box scalar, so that every piece has box ends, its
    /// cover is refused, and the run reads nothing.
    #[test]
    fn a_near_runs_cuts_stay_held_points_at_a_box_scalar() {
        use geom_core::{Bounds as _, Interval};
        let lift = geom_core::lift::Stated(Interval::from_f64);
        let iv = |(a, b): (f64, f64)| (Interval::from_f64(a), Interval::from_f64(b));
        let wave = wave(0.0);
        let near = wave.eval(0.4);
        let (line, line_span) = segment(
            p(near.x - 0.5, near.y - 0.12, 0.0),
            p(near.x + 0.5, near.y - 0.12, 0.0),
        );
        let span = (0.1, 0.7);
        let f = settled(
            NearRun::of(
                RunFrom::Span(&line, line_span),
                &[RunPart::Edge(&wave, span)],
            )
            .unwrap(),
        )
        .0;
        let (bl, bw) = (line.fixture_at(lift), wave.fixture_at(lift));
        let b = settled(
            NearRun::of(
                RunFrom::Span(&bl, iv(line_span)),
                &[RunPart::Edge(&bw, iv(span))],
            )
            .unwrap(),
        )
        .0;
        assert!(
            f > 0.0 && b.lo() >= 0.5 * f && b.lo() <= f * (1.0 + 1e-9),
            "a wave's arc over (0.1, 0.7): f64 {f:e}, Interval {b:?}"
        );
        let Curve3::Periodic(built) = hoop(0.0) else {
            unreachable!("a hoop is periodic")
        };
        let turn = built.period();
        let hoop = Curve3::Periodic(built);
        let boxed = hoop.fixture_at(lift);
        let at = p(0.9, 0.0, 0.0);
        for start in [5.25, -2.75] {
            let span = (start * turn, start * turn + turn / 16.0);
            let f =
                settled(NearRun::of(RunFrom::Point(at), &[RunPart::Edge(&hoop, span)]).unwrap()).0;
            let b = settled(
                NearRun::of(
                    RunFrom::Point(boxed_point(at)),
                    &[RunPart::Edge(&boxed, iv(span))],
                )
                .unwrap(),
            )
            .0;
            assert!(
                f > 0.0 && b.lo() >= 0.5 * f && b.lo() <= f * (1.0 + 1e-9),
                "a hoop's sixteenth from {start} turns: f64 {f:e}, Interval {b:?}"
            );
        }
    }

    fn boxed_point(q: Point3<f64>) -> Point3<geom_core::Interval> {
        q.map(geom_core::Interval::from_f64)
    }

    /// **A near run beside a stranger nearer than any piece's bulge rises
    /// to it by cuts** (the rounded cylinder cut clear of its torus): the
    /// line and the arc ending `1.08e-4` off its start, at `f64` and at
    /// `Interval`. The high end is the gap, between the two ends; the low
    /// end passes half of it within 32 cuts from four pieces, and is
    /// certified at the box scalar. Red where the pair holding the low
    /// end is not the one cut (the low end never rises), or a half drops
    /// its parent's low.
    #[test]
    fn a_near_run_beside_an_arc_ending_off_a_lines_start_rises_to_the_gap() {
        use geom_core::{Bounds as _, Interval};
        let ((line, span), (arc, arc_span)) = cylinder_shape();
        let gap = 1.08e-4;
        let mut run =
            NearRun::of(RunFrom::Span(&line, span), &[RunPart::Edge(&arc, arc_span)]).unwrap();
        let (high, of) = run.high().expect("a high end");
        assert!(
            (high - gap).abs() <= 1e-15 && of == 0,
            "the high end: {high:e}"
        );
        let cuts = rise_to(&mut run, 0.5);
        let low = run.low();
        assert!(
            low >= 0.5 * gap && low <= gap && cuts <= 32,
            "the low end at {cuts} cuts: {low:e}"
        );
        let lift = geom_core::lift::Stated(Interval::from_f64);
        let (line, arc) = (line.fixture_at(lift), arc.fixture_at(lift));
        let at = |(a, b): (f64, f64)| (Interval::from_f64(a), Interval::from_f64(b));
        let mut boxed = NearRun::of(
            RunFrom::Span(&line, at(span)),
            &[RunPart::Edge(&arc, at(arc_span))],
        )
        .unwrap();
        let boxed_cuts = rise_to(&mut boxed, 0.5);
        let low = boxed.low();
        assert!(low.is_certified(), "certified: {low:?}");
        assert!(
            low.lo() >= 0.5 * gap && low.hi() <= gap * (1.0 + 1e-9) && boxed_cuts <= 32,
            "the low end at Interval at {boxed_cuts} cuts: {low:?}"
        );
    }

    /// **A near run's two ends move one way, and its state is one
    /// sequence**: over 300 cuts of the rounded cylinder's shape the low
    /// end never falls and the high end never rises, so a reading that
    /// passes at the low end stays a pass refined past where it stopped;
    /// and a bracket stepped 300 times reads the same state, pair for
    /// pair, as one stepped 120 times, read, and stepped 180 more; and no
    /// live pair ever holds a low at or past the high end (it is pruned).
    /// Red where a half does not inherit its parent's low, a step depends
    /// on what was read in between, or the prune is off.
    #[test]
    fn a_near_runs_ends_move_one_way_and_its_state_is_one_sequence() {
        let ((line, span), (arc, arc_span)) = cylinder_shape();
        let of =
            || NearRun::of(RunFrom::Span(&line, span), &[RunPart::Edge(&arc, arc_span)]).unwrap();
        let mut cold = of();
        let (mut low, mut high) = (0.0, f64::INFINITY);
        for k in 0..300 {
            if !cold.step() {
                break;
            }
            let (l, h) = (cold.low(), cold.high().unwrap().0);
            assert!(
                l >= low && h <= high,
                "cut {k}: [{l:e}, {h:e}] after [{low:e}, {high:e}]"
            );
            assert!(
                cold.state().live.iter().all(|(.., pair)| pair.0 < h),
                "cut {k}: no live pair holds a low at or past the high end {h:e}"
            );
            (low, high) = (l, h);
        }
        let mut asked = of();
        for _ in 0..120 {
            asked.step();
        }
        let _ = (asked.low(), asked.high());
        for _ in 120..cold.cuts() {
            asked.step();
        }
        assert_eq!(asked.state(), cold.state(), "one sequence");
    }

    /// **A run from or to a kept start is the run its edge starts**
    /// ([`RunStart`]): a line, an arc, an ellipse and two splines, each
    /// against each, read through [`RunFrom::Kept`] and [`RunPart::Kept`],
    /// hold the state of the run read through the edges themselves, at the
    /// first reading and at each of 40 cuts; and a start handed to one run
    /// is as it was for the next. Red where a kept start is cut at another
    /// span or another count of pieces than the edge's own.
    #[test]
    fn a_run_from_a_kept_start_is_the_one_its_edge_starts() {
        let ((line, line_span), (arc, arc_span)) = cylinder_shape();
        let edges = [
            (line, line_span),
            (arc, arc_span),
            (
                ellipse_at(
                    p(0.0, 1.0, 0.5),
                    v(0.0, 0.0, 1.0),
                    (2.0, 0.7),
                    v(1.0, 0.0, 0.0),
                ),
                (0.3, 2.4),
            ),
            (wave(0.25), (0.0, 1.0)),
            (knotted(), (0.1, 0.9)),
        ];
        let starts: Vec<_> = edges.iter().map(|(c, s)| RunStart::of(c, *s)).collect();
        for (i, (from, span)) in edges.iter().enumerate() {
            for (j, (to, to_span)) in edges.iter().enumerate() {
                let mut plain =
                    NearRun::of(RunFrom::Span(from, *span), &[RunPart::Edge(to, *to_span)])
                        .unwrap();
                let mut kept =
                    NearRun::of(RunFrom::Kept(&starts[i]), &[RunPart::Kept(&starts[j])]).unwrap();
                for cut in 0..40 {
                    assert_eq!(kept.state(), plain.state(), "edges {i} and {j}, cut {cut}");
                    assert_eq!(kept.step(), plain.step(), "edges {i} and {j}, cut {cut}");
                }
            }
        }
    }

    /// PROBE: `NearRun::of` as the base (`09db40675f`) made it, inline.
    fn base_of<T: SpanLocate>(from: (&Curve3<T>, (T, T)), to: (&Curve3<T>, (T, T))) -> NearRun<T> {
        let halvings = start_halvings();
        let start = |(carrier, span): (&Curve3<T>, (T, T))| {
            let span = held_span(carrier, span);
            let side = RunSide::of(Some(carrier), Some(span));
            let pieces = side.start(span, halvings);
            (side, pieces)
        };
        let (side, from_pieces) = start(from);
        let mut run = NearRun {
            from: std::sync::Arc::new(side),
            strangers: Vec::new(),
            live: Vec::new(),
            high: None,
            cuts: 0,
        };
        let (side, pieces) = start(to);
        let whole = run.whole_reading(&side);
        run.strangers.push((std::sync::Arc::new(side), whole));
        for to in pieces {
            for from in &from_pieces {
                let pair = run.pair(from.clone(), 0, to.clone(), None);
                run.live.push(pair);
            }
        }
        run.prune();
        run
    }

    fn against_base<T: SpanLocate>(edges: &[(Curve3<T>, (T, T))]) -> u32 {
        let starts: Vec<_> = edges.iter().map(|(c, s)| RunStart::of(c, *s)).collect();
        let mut cuts = 0;
        for (i, (from, span)) in edges.iter().enumerate() {
            for (j, (to, to_span)) in edges.iter().enumerate() {
                let mut plain = base_of((from, *span), (to, *to_span));
                let mut kept =
                    NearRun::of(RunFrom::Kept(&starts[i]), &[RunPart::Kept(&starts[j])]).unwrap();
                loop {
                    // Debug prints every field, a `NaN` alike.
                    assert_eq!(format!("{kept:?}"), format!("{plain:?}"), "{i} {j}");
                    if plain.cuts() >= 25 || !plain.step() {
                        break;
                    }
                    assert!(kept.step());
                    cuts += 1;
                }
            }
        }
        cuts
    }

    /// PROBE, claim 1: the kept run against the base's own start, whole
    /// state, over every carrier kind, at `f64` and at `Interval`, far
    /// turns of a periodic spline and box-ended spans among them.
    #[test]
    fn probe_kept_is_the_bases_run() {
        let ((line, ls), (arc, as_)) = cylinder_shape();
        let el = ellipse_at(
            p(0.0, 1.0, 0.5),
            v(0.0, 0.0, 1.0),
            (2.0, 0.7),
            v(1.0, 0.0, 0.0),
        );
        let edges = vec![
            (line, ls),
            (arc.clone(), as_),
            (arc, (0.0, core::f64::consts::TAU)),
            (el, (0.3, 2.4)),
            (wave(0.25), (0.0, 1.0)),
            (knotted(), (0.1, 0.9)),
            (hoop(0.5), (0.1, 0.9)),
            (hoop(0.7), (5.2, 5.6)),
        ];
        println!("f64 cuts {}", against_base(&edges));
        let mut boxed: Vec<_> = edges.iter().map(|(c, s)| (lifted(c), held(*s))).collect();
        let wide = |x: f64| geom_core::Interval::from_bounds(x - 1e-9, x + 1e-9);
        boxed.push((lifted(&edges[3].0), (wide(0.3), wide(2.4))));
        boxed.push((lifted(&edges[5].0), (wide(0.2), wide(0.7))));
        println!("Interval cuts {}", against_base(&boxed));
    }

    /// PROBE, claim 5: what a start and a hand-over cost, at `Interval`.
    #[test]
    fn probe_cost_of_a_handed_start() {
        for (what, c, s) in [
            ("line", cylinder_shape().0.0, (0.0, 1.0)),
            ("spline, 5 spans", knotted(), (0.0, 1.0)),
            ("hoop, 40 spans", hoop(0.5), (0.0, 1.0)),
        ] {
            let (c, s) = (lifted(&c), held(s));
            let at = std::time::Instant::now();
            let start = RunStart::of(&c, s);
            let made = at.elapsed();
            let at = std::time::Instant::now();
            for _ in 0..100 {
                std::hint::black_box(start.handed());
            }
            let handed = at.elapsed() / 100;
            let point = RunPart::Vertex(boxed(p(5.0, 5.0, 5.0)));
            let at = std::time::Instant::now();
            for _ in 0..100 {
                std::hint::black_box(NearRun::of(RunFrom::Kept(&start), &[point]));
            }
            println!(
                "{what}: made {made:?}, handed {handed:?}, a run to a point {:?}",
                at.elapsed() / 100
            );
        }
        println!(
            "sizes: RunStart {}, piece {}, side {}",
            size_of::<RunStart<geom_core::Interval>>(),
            size_of::<RunPiece<geom_core::Interval>>(),
            size_of::<RunSide<geom_core::Interval>>()
        );
    }

    /// PROBE, claim 2: a start kept at one count of halvings and handed to
    /// a run at another.
    #[test]
    #[should_panic(expected = "halvings it was cut at")]
    fn probe_a_start_kept_across_the_halvings_door() {
        let (_, (arc, span)) = cylinder_shape();
        let start = RunStart::of(&arc, span);
        with_near_run_start(3, || {
            NearRun::of(RunFrom::Kept(&start), &[RunPart::Vertex(p(5.0, 0.0, 0.0))])
        });
    }

    /// **A point is a shared cell too, and is never cut**: from a vertex
    /// a quarter arc of radius one half ends `1.08e-4` off, and every
    /// live pair's shared piece stays the point, the run rising to the
    /// gap by cutting the arc alone. A point against a point is read
    /// exact, with no cut.
    #[test]
    fn a_near_run_from_a_shared_point_cuts_only_its_strangers() {
        let (_, (arc, arc_span)) = cylinder_shape();
        let gap = 1.08e-4;
        let mut run = NearRun::of(
            RunFrom::Point(p(0.0, 0.0, 0.0)),
            &[RunPart::Edge(&arc, arc_span)],
        )
        .unwrap();
        rise_to(&mut run, 0.99);
        let low = run.low();
        assert!(low >= 0.99 * gap && low <= gap, "from the point: {low:e}");
        assert!(
            run.state()
                .live
                .iter()
                .all(|(_, from, _, _)| from.is_none()),
            "the point is never cut"
        );
        let mut points = NearRun::of(
            RunFrom::Point(p(0.0, 0.0, 0.0)),
            &[RunPart::Vertex(p(0.0, 3.0, 4.0))],
        )
        .unwrap();
        assert!(!points.step(), "two points: nothing to cut");
        assert_eq!(points.low(), 5.0, "a point against a point");
    }

    /// **Two concentric rims read their gap by the whole circle, with no
    /// cut**: quarter arcs of radius 1 and `1 + 5e-5` about one centre
    /// (the revolved notch's rims) read `5e-5` at both ends at the first
    /// state; their twin `5e-9` apart, inside the band, reads its gap at
    /// both ends too, so the high end alone is within the band. Red where
    /// a curved edge is not read about the other's whole circle (chords
    /// alone would need thousands of pieces at `5e-5`).
    #[test]
    fn concentric_rims_read_their_gap_with_no_cut() {
        let quarter = (0.0, core::f64::consts::FRAC_PI_2);
        let shared = arc_of(p(0.0, 0.0, 0.0), 1.0, quarter);
        for gap in [5e-5, 5e-9] {
            let rim = arc_of(p(0.0, 0.0, 0.0), 1.0 + gap, quarter);
            let run = NearRun::of(
                RunFrom::Span(&shared.0, shared.1),
                &[RunPart::Edge(&rim.0, rim.1)],
            )
            .unwrap();
            let (low, high) = (run.low(), run.high().unwrap().0);
            assert!(
                run.cuts() == 0
                    && (high - gap).abs() <= 1e-15
                    && low >= gap * (1.0 - 1e-6)
                    && low <= high,
                "rims {gap:e} apart: [{low:e}, {high:e}]"
            );
        }
    }

    /// **The start is a structure constant**: from two, four or eight
    /// pieces the rounded cylinder's shape settles to its gap, the low end
    /// within a millionth of it. Each start is one deterministic sequence
    /// of its own; what they share is where they settle.
    #[test]
    fn a_near_run_settles_alike_from_two_four_and_eight_pieces() {
        let ((line, span), (arc, arc_span)) = cylinder_shape();
        for halvings in [1, 2, 3] {
            let run = with_near_run_start(halvings, || {
                NearRun::of(RunFrom::Span(&line, span), &[RunPart::Edge(&arc, arc_span)])
            })
            .unwrap();
            let (low, cuts) = settled(run);
            assert!(
                (1.08e-4 * (1.0 - 1e-6)..=1.08e-4).contains(&low),
                "from {} pieces, {cuts} cuts: {low:e}",
                1 << halvings
            );
        }
    }

    /// **The clamped foot reads a segment at its nearest, and certifies
    /// at a box scalar** ([`least_norm`]). Two shapes the two ends'
    /// mean direction read zero on: a segment crossing over a line a
    /// half off it, its ends' offsets on either side (a long ruling past
    /// a stranger's end), and a segment beside a circle's axis whose
    /// centre is off the segment's middle (a hole a millimetre from a
    /// fillet strip). Each reads its true distance, 0.5 and 0.4, to a
    /// rounding. At `Interval`, in a generic pose a hundred units out, a
    /// segment parallel to a line and one parallel to a circle's axis
    /// (a divisor whose enclosure holds zero) read certified enclosures
    /// of their distances, 2e-8 and 0.5.
    ///
    /// Red where the foot is read by the mean direction (0 on the first
    /// two), where its quotient is not floored (no certified reading on
    /// the last two), or where the foot is not clamped to the segment
    /// (a reading past the distance).
    #[test]
    fn the_clamped_foot_reads_a_segment_at_its_nearest_at_either_scalar() {
        use geom_core::Bounds as _;
        let x_axis = segment_piece(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        let over = segment_piece(p(0.5, 0.5, -1.0), p(0.5, 0.5, 3.0));
        let crossed = x_axis.below(&over);
        assert!(
            (crossed - 0.5).abs() <= 1e-12,
            "a segment crossing over a line half a unit off it: {crossed}"
        );
        let z = Line {
            origin: p(0.0, 0.0, 0.0),
            dir: UnitVec3::exact_z(),
        };
        let core = Core {
            axis: z,
            radius: 0.1,
        };
        let beside = segment_piece(p(-1.0, 0.5, 0.0), p(3.0, 0.5, 0.0)).below_circle(&core);
        assert!(
            (beside - 0.4).abs() <= 1e-12,
            "a segment beside a circle whose centre is off its middle: {beside}"
        );
        let width = 2e-8;
        let floor = segment_piece(
            boxed(posed(p(0.0, 0.0, 0.0))),
            boxed(posed(p(1.0, 0.0, 0.0))),
        );
        let wall = segment_piece(
            boxed(posed(p(1.0, width, 0.0))),
            boxed(posed(p(0.0, width, 0.0))),
        );
        let strip = floor.below(&wall);
        assert!(strip.is_certified(), "certified: {strip:?}");
        assert!(
            strip.lo() > width * 0.999 && strip.hi() <= width * 1.001,
            "a strip 2e-8 wide: {strip:?}"
        );
        let posed_dir = posed(p(0.0, 0.0, 1.0)) - posed(p(0.0, 0.0, 0.0));
        let ring = Core {
            axis: Line {
                origin: boxed(posed(p(0.0, 0.0, 0.0))),
                dir: UnitVec3::chord(posed_dir.map(geom_core::Interval::from_f64)).0,
            },
            radius: geom_core::Interval::from_f64(1.0),
        };
        let post = segment_piece(
            boxed(posed(p(1.5, 0.0, -1.0))),
            boxed(posed(p(1.5, 0.0, 1.0))),
        )
        .below_circle(&ring);
        assert!(post.is_certified(), "certified: {post:?}");
        assert!(
            post.lo() > 0.5 - 1e-9 && post.hi() < 0.5 + 1e-9,
            "a segment parallel to a circle's axis, half a unit out: {post:?}"
        );
    }

    /// **The gauge reads a piece at its nearest, and certifies at a box
    /// scalar** ([`piece_below`]). On an ellipse of semi-axes 2
    /// and 1 in a generic pose: a piece six long across the minor
    /// vertex, 0.3 out in the plane and 0.2 off it, under a bulge of
    /// 0.01, reads `√(0.3² + 0.2²) − 0.01`, its distance less the bulge
    /// (the minor vertex is its nearest point); a piece over the centre,
    /// 0.5 off the plane, whose gauge runs over `[0, 0.25]`, reads
    /// `√(0.75² + 0.5²)`, short of its distance `√1.25`; a piece
    /// crossing the ellipse in its plane reads zero. At `Interval` the
    /// first two are certified enclosures of the same.
    ///
    /// Red where the gauge's least along the segment is read at its ends
    /// (the first reads 0.98 out, past its distance), where the height
    /// is read by an end where the ends straddle the plane, or where the
    /// bulge is not taken off.
    #[test]
    fn the_gauges_piece_form_reads_a_piece_at_its_nearest_at_either_scalar() {
        use geom_core::Bounds as _;
        let n = v(1.0, 2.0, 3.0).normalize();
        let u = n.cross(v(1.0, 0.0, 0.0)).normalize();
        let w = n.cross(u);
        let centre = p(100.0, -100.0, 100.0);
        let carrier = ellipse_at(centre, n, (2.0, 1.0), u);
        let at = |x: f64, y: f64, h: f64| centre + u * x + w * y + n * h;
        let cases = [
            (
                "across the minor vertex",
                at(-3.0, 1.3, 0.2),
                at(3.0, 1.3, 0.2),
                0.01,
                0.3_f64.hypot(0.2) - 0.01,
            ),
            (
                "over the centre",
                at(-0.3, -0.2, 0.5),
                at(0.3, 0.2, 0.5),
                0.0,
                0.75_f64.hypot(0.5),
            ),
            (
                "crossing the ellipse",
                at(1.5, 0.0, 0.0),
                at(2.5, 0.0, 0.0),
                0.0,
                0.0,
            ),
        ];
        let gauge = carrier
            .as_ellipse()
            .map(|e| e.gauge_at(0.0))
            .expect("an ellipse");
        let lifted = carrier.fixture_at(geom_core::lift::Stated(geom_core::Interval::from_f64));
        let boxed_gauge = lifted
            .as_ellipse()
            .map(|e| e.gauge_at(geom_core::Interval::from_f64(0.0)))
            .expect("an ellipse");
        for (what, a, b, bulge, want) in cases {
            let got = piece_below(&gauge, a, b, bulge);
            assert!((got - want).abs() <= 1e-9, "{what}: {got} against {want}");
            let enc = piece_below(
                &boxed_gauge,
                boxed(a),
                boxed(b),
                geom_core::Interval::from_f64(bulge),
            );
            if want > 0.0 {
                assert!(enc.is_certified(), "{what}: certified: {enc:?}");
            }
            assert!(
                enc.lo() >= want - 1e-9 && enc.lo() <= want + 1e-12,
                "{what}: {enc:?} against {want}"
            );
        }
    }
}
