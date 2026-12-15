//! **The distance from a part to a set of targets, as an enclosure**
//! ([`NearRun`]): the bracket the part reading beside two faces' shared
//! cell cuts until it decides (`topo::clearance`'s part distance), the
//! pieces it reads ([`Chord`]) and their readings off one another, off a
//! circle and off an ellipse ([`piece_below`]). Unlike the lever extent
//! around it, the bracket orders its pairs by their enclosures' ends.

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
pub(super) fn least_norm<T: Real>(w0: Vec3<T>, w1: Vec3<T>) -> T {
    let d = w1 - w0;
    let dd = d.dot(d).max(T::from_f64(f64::MIN_POSITIVE));
    let t = ((T::zero() - w0.dot(d)) / dd).max(T::zero()).min(T::one());
    (w0 + d * t).norm()
}

/// **One piece of an edge read as a segment**: the chord between the
/// carrier's points at the piece's ends, run on to the piece's cover's
/// range along it, with the piece's bulge off the chord's line. Every
/// point of the piece is within `bulge` of the segment `a..b`: its foot
/// on the chord's line lies in the cover's range along it, and it stands
/// no farther off the line than the cover does.
#[derive(Clone, Debug)]
pub(super) struct Chord<T: Real> {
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
    pub(super) fn straight(a: Point3<T>, b: Point3<T>, dir: UnitVec3<T>) -> Self {
        Self {
            a,
            b,
            dir,
            bulge: Some(T::zero()),
        }
    }

    /// A vertex, as a piece of no length: it is read FROM other pieces'
    /// lines only, so its own direction is never read.
    pub(super) fn vertex(p: Point3<T>) -> Self {
        Self::straight(p, p, UnitVec3::exact_x())
    }

    /// The chord's line from `a`, and the range the piece spans along
    /// it.
    pub(super) fn line(&self) -> (Line<T>, (T, T)) {
        let line = Line {
            origin: self.a,
            dir: self.dir,
        };
        let along = (self.b - self.a).dot(self.dir.get());
        (line, (along.min(T::zero()), along.max(T::zero())))
    }

    /// A curved piece of `carrier` over `(t0, t1)` under `cover`.
    pub(super) fn curved(carrier: &Curve3<T>, (t0, t1): (T, T), cover: Option<Cover<T>>) -> Self {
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
        let u = line.dir.get();
        let base = (p - Point3::origin()).dot(u);
        let (lo, hi) = cover.range_along(u);
        Self {
            a: line.at((lo - base).min(T::zero())),
            b: line.at((hi - base).max((q - p).norm())),
            dir,
            bulge: Some(cover.range_about(&Around::Line(line)).1),
        }
    }

    /// A piece of a circle's arc of radius `radius` between the angles
    /// `t0` and `t1`: its chord and its sagitta, `r·(1 − cos(Δ/2))`, in
    /// closed form. An arc under a half turn lies between its chord's
    /// ends along the chord, so the chord is not run on, and no cover is
    /// built or read.
    pub(super) fn of_circle(carrier: &Curve3<T>, (t0, t1): (T, T), radius: T) -> Self {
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
    pub(super) fn below(&self, other: &Self) -> T {
        self.off_line(other).max(other.off_line(self))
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
    pub(super) fn off_line(&self, other: &Self) -> T {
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
    pub(super) fn below_circle(&self, core: &Core<T>) -> T {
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
    pub(super) fn below_point(&self, p: Point3<T>) -> T {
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

pub(super) fn start_halvings() -> u32 {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(h) = START_HALVINGS.with(core::cell::Cell::get) {
        return h;
    }
    NEAR_RUN_START_HALVINGS
}

/// An edge or a point as a near run cuts it: its carrier, and what is
/// read about it whole.
#[derive(Clone, Debug)]
pub(super) struct RunSide<T: Real> {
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
pub(super) struct RunPiece<T: Real> {
    span: Option<(T, T)>,
    chord: Chord<T>,
    on: Vec<Point3<T>>,
}

/// A live pair: a piece of the shared cell against a piece of stranger
/// `of`, its distance from below and the least distance between their
/// points on the curves.
#[derive(Clone, Debug)]
pub(super) struct RunPair<T: Real> {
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
pub(super) fn cut_middle<T: SpanLocate>(t0: T, t1: T) -> T {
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
pub(super) fn held_span<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> (T, T) {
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
pub(super) fn key_lo<T: SpanLocate>(x: T) -> f64 {
    x.structure_bracket()
        .map_or(f64::NEG_INFINITY, |(lo, _)| lo)
}

/// The high end of `x`'s bracket, for ordering; poison reads highest.
pub(super) fn key_hi<T: SpanLocate>(x: T) -> f64 {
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
///   from. A reading that does not certify reads zero (the pair
///   under-reads and is kept), so the low end falls only to zero.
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
    from: RunSide<T>,
    strangers: Vec<(RunSide<T>, Option<T>)>,
    live: Vec<RunPair<T>>,
    high: Option<(T, usize)>,
    cuts: u32,
}

impl<T: SpanLocate> RunSide<T> {
    pub(super) fn of(carrier: Option<&Curve3<T>>, span: Option<(T, T)>) -> Self {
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

    pub(super) fn is_line(&self) -> bool {
        self.carrier.as_ref().is_some_and(|c| c.as_line().is_some())
    }

    /// The piece of this side over `span`.
    pub(super) fn piece(&self, (t0, t1): (T, T)) -> Option<RunPiece<T>> {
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
    pub(super) fn start(&self, span: (T, T), halvings: u32) -> Vec<RunPiece<T>> {
        let halvings = if self.is_line() { 0 } else { halvings };
        halved(span, halvings, cut_middle)
            .into_iter()
            .filter_map(|s| self.piece(s))
            .collect()
    }
}

impl<T: SpanLocate> RunPiece<T> {
    pub(super) fn point(p: Point3<T>) -> Self {
        Self {
            span: None,
            chord: Chord::vertex(p),
            on: vec![p],
        }
    }

    pub(super) fn length(&self) -> f64 {
        key_lo((self.chord.b - self.chord.a).norm())
    }

    /// Whether this piece can be cut: its span has a middle strictly
    /// inside it, and its chord is certainly longer than nothing. A piece
    /// shorter than its ends' rounding is at the floor no cut removes:
    /// its halves would have no direction and read nothing.
    pub(super) fn cuttable(&self) -> bool {
        self.length() > 0.0
            && self.span.is_some_and(|(t0, t1)| {
                let mid = key_lo(cut_middle(t0, t1));
                key_hi(t0) < mid && mid < key_lo(t1)
            })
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
        let halvings = start_halvings();
        let (side, from_pieces) = match from {
            RunFrom::Span(carrier, span) => {
                let span = held_span(carrier, span);
                let side = RunSide::of(Some(carrier), Some(span));
                let pieces = side.start(span, halvings);
                (side, pieces)
            }
            RunFrom::Point(p) => (RunSide::of(None, None), vec![RunPiece::point(p)]),
        };
        let mut run = Self {
            from: side,
            strangers: Vec::with_capacity(strangers.len()),
            live: Vec::new(),
            high: None,
            cuts: 0,
        };
        for (of, part) in strangers.iter().enumerate() {
            let (side, pieces) = match *part {
                RunPart::Edge(carrier, span) => {
                    let span = held_span(carrier, span);
                    let side = RunSide::of(Some(carrier), Some(span));
                    let pieces = side.start(span, halvings);
                    (side, pieces)
                }
                RunPart::Unread => (RunSide::of(None, None), Vec::new()),
                RunPart::Vertex(p) => (RunSide::of(None, None), vec![RunPiece::point(p)]),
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
    /// longer piece. `false` where that pair cannot be cut (two points,
    /// an unread stranger, or pieces at their rounding's floor), and
    /// nothing is cut or counted.
    pub fn step(&mut self) -> bool {
        let Some(at) = self.least() else {
            return false;
        };
        let pair = &self.live[at];
        if pair.fixed {
            return false;
        }
        let (a, b) = (pair.from.cuttable(), pair.to.cuttable());
        let cut_from = match (a, b) {
            (false, false) => return false,
            (true, false) => true,
            (false, true) => false,
            (true, true) => pair.from.length() >= pair.to.length(),
        };
        let pair = self.live.remove(at);
        let (side, piece) = if cut_from {
            (&self.from, &pair.from)
        } else {
            (&self.strangers[pair.of].0, &pair.to)
        };
        let Some((t0, t1)) = piece.span else {
            unreachable!("a cuttable piece has a span");
        };
        let mid = cut_middle(t0, t1);
        let halves = [(t0, mid), (mid, t1)].map(|s| side.piece(s));
        let [Some(lower), Some(upper)] = halves else {
            unreachable!("a piece with a span is of a side with a carrier");
        };
        let made = [lower, upper].map(|half| {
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
    pub(super) fn least(&self) -> Option<usize> {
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
    pub(super) fn prune(&mut self) {
        if let Some((high, _)) = self.high {
            let high = key_hi(high);
            self.live.retain(|p| key_lo(p.low) < high);
        }
    }

    /// A stranger's reading about the shared cell's whole circle, or the
    /// shared cell's about the stranger's: each bounds every piece of the
    /// stranger.
    pub(super) fn whole_reading(&self, to: &RunSide<T>) -> Option<T> {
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
        .reduce(T::max)
    }

    /// The pair `from` against `to` of stranger `of`, read; `floor` the
    /// low of the pair it was cut from. The high end and the bracket's
    /// high are read too.
    pub(super) fn pair(
        &mut self,
        from: RunPiece<T>,
        of: usize,
        to: RunPiece<T>,
        floor: Option<T>,
    ) -> RunPair<T> {
        // A reading that is no enclosure (poison, or empty) bounds nothing
        // from below, and the pair reads no distance: it under-reads, it
        // is never skipped. A clamped (`Trv`) one is kept, and its ends
        // are read ([`key_lo`], [`key_hi`]), not only a certified one's:
        // each reading here is a distance (a norm of a difference of
        // points, or a bound of one from below), whose true value lies in
        // the domain of every operation that computes it, so the bracket
        // of the defined values holds the true one. That is the exception
        // `geom::cover::low_end` states, and the reason; that no clamp
        // hiding a value under ε has been built is not.
        let low = self.read(&from, of, &to, floor);
        let low = if low.structure_bracket().is_some() {
            low
        } else {
            T::zero()
        };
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
    /// the greatest of every bound that holds for the two pieces, and of
    /// `floor`, the low of the pair they were cut from.
    pub(super) fn read(
        &self,
        from: &RunPiece<T>,
        of: usize,
        to: &RunPiece<T>,
        floor: Option<T>,
    ) -> T {
        let (stranger, whole) = &self.strangers[of];
        let low = [*whole, floor]
            .into_iter()
            .flatten()
            .fold(T::zero(), T::max);
        let (a, b) = (&from.chord, &to.chord);
        match (from.span.is_some(), to.span.is_some()) {
            (true, true) => {
                let mut d = low.max(a.below(b));
                if let Some(circle) = &stranger.round {
                    d = d.max(a.below_circle(circle));
                }
                if let Some(circle) = &self.from.round {
                    d = d.max(b.below_circle(circle));
                }
                if let (Some(gauge), Some(bulge)) = (&self.from.gauge, b.bulge) {
                    d = d.max(piece_below(gauge, b.a, b.b, bulge));
                }
                if let (Some(gauge), Some(bulge)) = (&stranger.gauge, a.bulge) {
                    d = d.max(piece_below(gauge, a.a, a.b, bulge));
                }
                d
            }
            (true, false) => {
                // A vertex has no line of its own: it is read off the
                // shared piece's line, which is its distance from the
                // segment.
                let mut d = low.max(a.off_line(b));
                if let Some(circle) = &self.from.round {
                    d = d.max(b.below_circle(circle));
                }
                if let Some(gauge) = &self.from.gauge {
                    d = d.max(gauge.distance_below(b.a));
                }
                d
            }
            (false, true) => {
                let mut d = low.max(b.below_point(a.a));
                if let Some(circle) = &stranger.round {
                    d = d.max(a.below_circle(circle));
                }
                if let Some(gauge) = &stranger.gauge {
                    d = d.max(gauge.distance_below(a.a));
                }
                d
            }
            (false, false) => low.max((a.a - b.a).norm()),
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
pub(super) fn piece_below<T: Real>(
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
