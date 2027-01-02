//! **A closed outline in one chart** ([`Outline`]): corners joined by
//! straight segments, or by arcs of circles and ellipses.
//!
//! The chart is an isometry's: a segment's length and an arc's shape are
//! the model's. An arc is held on its own carrier, charted
//! ([`crate::curve_pair::SketchSpan::charted`]) and so in the coordinates
//! `(x, y, 0)`, between two of its parameters.
//!
//! **An arc is never read as a polygon.** Its length, the area it cuts off
//! its chord ([`Outline::measures`]) and where it meets another edge
//! ([`meet`]) are read on its carrier. An outline of straight edges has no
//! arc to read, and its measures are the shoelace's.

use geom::{Curve3, StoresFoot};
use geom_core::{Band, Decide, Point2, Vec2};

use crate::curve_pair::{
    Hit, InOnePlane, MeetFault, MeetKind, MeetUnread, Meetings, PlanePairRefusal, SketchSpan, Span,
};

/// **An arc of a conic in the chart**, walked one way along its carrier.
#[derive(Clone, Debug)]
pub struct OutlineArc<T: Decide> {
    /// The circle or ellipse, in `(x, y, 0)`.
    carrier: Curve3<T>,
    /// The parameters the walk starts and stops at.
    from: T,
    to: T,
    /// Whether the walk's parameter increases.
    forward: bool,
}

impl<T: Decide> OutlineArc<T> {
    /// The arc that `span` is of, walked `forward` along it or back. `None`
    /// for a span on a line.
    #[must_use]
    pub fn of(span: &SketchSpan<T>, forward: bool) -> Option<Self> {
        let (t0, t1) = span.params();
        span.carrier().conic()?;
        let (from, to) = if forward { (t0, t1) } else { (t1, t0) };
        Some(Self {
            carrier: span.carrier().clone(),
            from,
            to,
            forward,
        })
    }

    /// The arc of the edge `edge`, charted on the plane of `frame`, walked
    /// `forward` along it or back; `None` for a line.
    ///
    /// # Errors
    ///
    /// [`PlanePairRefusal::NoArm`] for a carrier that is no line and no
    /// conic.
    pub fn charted(
        frame: geom::Frame<T>,
        edge: &Span<'_, T>,
        forward: bool,
    ) -> Result<Option<Self>, PlanePairRefusal> {
        Ok(Self::of(&SketchSpan::charted(frame, edge)?, forward))
    }

    fn reversed(self) -> Self {
        Self {
            carrier: self.carrier,
            from: self.to,
            to: self.from,
            forward: !self.forward,
        }
    }

    /// The parameter a fraction `s` of the walk is at.
    fn param(&self, s: T) -> T {
        self.from + (self.to - self.from) * s
    }

    /// The point a fraction `s` of the walk is at.
    #[must_use]
    pub fn at(&self, s: T) -> Point2<T> {
        flat(self.carrier.eval(self.param(s)))
    }

    /// The fraction of the walk that the carrier's parameter `t` is at.
    fn fraction(&self, t: T) -> T {
        (t - self.from) / (self.to - self.from)
    }

    /// The carrier, in `(x, y, 0)`, and the parameters the arc spans, in
    /// increasing order.
    #[must_use]
    pub fn on_carrier(&self) -> (&Curve3<T>, (T, T)) {
        let span = if self.forward {
            (self.from, self.to)
        } else {
            (self.to, self.from)
        };
        (&self.carrier, span)
    }

    fn conic(&self) -> &dyn geom::Conic<T> {
        self.carrier
            .conic()
            .unwrap_or_else(|| unreachable!("an outline's arc is on a conic"))
    }

    /// The conic's centre and its two conjugate radii at the walk's start,
    /// the second the way the walk leaves: the point a turn `x` on is
    /// `c + a·cos x + b·sin x`.
    fn rebased(&self) -> (Point2<T>, Vec2<T>, Vec2<T>) {
        let conic = self.conic();
        let (start, along) = conic.jet_at(self.from);
        let start = flat(start);
        let along = Vec2::new(along.x, along.y);
        let past = conic.second_derivative_at(self.from);
        let radius = Vec2::new(T::zero() - past.x, T::zero() - past.y);
        let along = if self.forward {
            along
        } else {
            Vec2::new(T::zero() - along.x, T::zero() - along.y)
        };
        (start - radius, radius, along)
    }

    /// The arc as `c + a·cos x + b·sin x`, `x` from zero up to the last: its
    /// conic's centre, two conjugate radii, and how far it turns.
    #[must_use]
    pub fn from_start(&self) -> (Point2<T>, Vec2<T>, Vec2<T>, T) {
        let (c, a, b) = self.rebased();
        (c, a, b, self.turn())
    }

    /// How far the walk turns along the carrier, in its parameter: positive.
    fn turn(&self) -> T {
        if self.forward {
            self.to - self.from
        } else {
            self.from - self.to
        }
    }

    /// **A bound on how far this arc's point a fraction `s` along is from
    /// `other`'s, at every `s`**, where their starts are `starts` apart.
    ///
    /// With both rebased on their starts, the point at `s` is
    /// `start − a(1 − cos x) + b·sin x`, `x` the turn times `s`. Two such
    /// points part by the starts, by the radii's differences times
    /// `1 − cos x ≤ min(2, x²/2)` and `sin x ≤ min(1, x)`, and by the
    /// second's greatest speed times what the two turns part by.
    #[must_use]
    pub fn parted_by(&self, other: &Self, starts: T) -> T {
        let ((_, a, b), (_, p, q)) = (self.rebased(), other.rebased());
        let (x, y) = (self.turn(), other.turn());
        let two = T::one() + T::one();
        let fallen = (x.powi(2) / two).min(two);
        let run = x.min(T::one());
        let fastest = geom::carrier_speed::speed_sup(&other.carrier);
        starts + (a - p).norm() * fallen + (b - q).norm() * run + fastest.to_meters((x - y).abs())
    }
}

/// A chart point `(x, y, 0)`.
fn flat<T: Decide>(p: geom_core::Point3<T>) -> Point2<T> {
    Point2::new(p.x, p.y)
}

/// **One edge of an outline**, walked with the outline.
#[derive(Clone, Debug)]
pub struct OutlineEdge<T: Decide> {
    /// The corner it starts at.
    pub from: Point2<T>,
    /// The corner it stops at.
    pub to: Point2<T>,
    /// The arc it runs along, or `None` for the straight segment.
    pub arc: Option<OutlineArc<T>>,
}

impl<T: Decide> OutlineEdge<T> {
    /// The point a fraction `s` of the walk is at.
    #[must_use]
    pub fn at(&self, s: T) -> Point2<T> {
        match &self.arc {
            None => self.from + (self.to - self.from) * s,
            Some(arc) => arc.at(s),
        }
    }

    /// The way the walk runs at a fraction `s` of it, at any length.
    #[must_use]
    pub fn along(&self, s: T) -> Vec2<T> {
        let Some(arc) = &self.arc else {
            return self.to - self.from;
        };
        let d = arc.conic().derivative_at(arc.param(s));
        if arc.forward {
            Vec2::new(d.x, d.y)
        } else {
            Vec2::new(T::zero() - d.x, T::zero() - d.y)
        }
    }

    /// A length the edge is no shorter than, exact for a segment and a
    /// circle's arc.
    #[must_use]
    pub fn length_lo(&self) -> T {
        match &self.arc {
            None => (self.to - self.from).norm(),
            Some(arc) => geom::carrier_speed::speed_inf_between(&arc.carrier, arc.from, arc.to)
                .to_meters(arc.turn()),
        }
    }

    /// The length of a walk of the whole edge at its greatest speed: no
    /// shorter than the edge, exact for a segment and a circle's arc, and a
    /// fraction `s` of the walk is at most `s` of it along. That last is why
    /// it is not [`geom::carrier_speed::length_hi`], a closer bound of the
    /// whole that says nothing of a fraction.
    #[must_use]
    pub fn at_top_speed(&self) -> T {
        match &self.arc {
            None => (self.to - self.from).norm(),
            Some(arc) => geom::carrier_speed::speed_sup_between(&arc.carrier, arc.from, arc.to)
                .to_meters(arc.turn()),
        }
    }

    /// The stretch of the edge between the fractions `s0` and `s1` of its
    /// walk, which are at `from` and `to`; `None` for its own end there.
    #[must_use]
    pub fn part(&self, start: Option<(T, Point2<T>)>, stop: Option<(T, Point2<T>)>) -> Self {
        Self {
            from: start.map_or(self.from, |(_, p)| p),
            to: stop.map_or(self.to, |(_, p)| p),
            arc: self.arc.as_ref().map(|arc| OutlineArc {
                carrier: arc.carrier.clone(),
                from: start.map_or(arc.from, |(s, _)| arc.param(s)),
                to: stop.map_or(arc.to, |(s, _)| arc.param(s)),
                forward: arc.forward,
            }),
        }
    }

    /// The fraction of the walk that a meeting is at, where `hit` names it
    /// on the span this edge is read as ([`Self::span`]).
    fn fraction_of(&self, hit: Hit<T>) -> Placed<T> {
        use crate::curve_pair::SpanEnd::{Start, Stop};
        let forward = self.arc.as_ref().is_none_or(|arc| arc.forward);
        match hit {
            Hit::On { t, .. } => Placed::On(match &self.arc {
                None => t / (self.to - self.from).norm(),
                Some(arc) => arc.fraction(t),
            }),
            Hit::End(Start) if forward => Placed::Start,
            Hit::End(Stop) if !forward => Placed::Start,
            Hit::End(_) => Placed::Stop,
        }
    }

    /// The edge as a span of the chart's plane, its ends the corners.
    fn span(&self) -> SketchSpan<T> {
        match &self.arc {
            None => SketchSpan::chord(self.from, self.to),
            Some(arc) => {
                let ends = if arc.forward {
                    [self.from, self.to]
                } else {
                    [self.to, self.from]
                };
                SketchSpan::on_chart(arc.carrier.clone(), arc.on_carrier().1, ends)
            }
        }
    }
}

/// Where a meeting is on an edge.
#[derive(Clone, Copy, Debug)]
pub enum Placed<T> {
    /// Within the band of the corner it starts at.
    Start,
    /// Clear of both its corners, at this fraction of its walk.
    On(T),
    /// Within the band of the corner it stops at.
    Stop,
}

/// **A closed outline**, edge `i` from corner `i` to corner `i + 1`.
#[derive(Clone, Debug)]
pub struct Outline<T: Decide> {
    corners: Vec<Point2<T>>,
    /// Each edge's arc, `None` for a straight one.
    arcs: Vec<Option<OutlineArc<T>>>,
}

impl<T: Decide> Outline<T> {
    /// The polygon through `corners`.
    #[must_use]
    pub fn straight(corners: Vec<Point2<T>>) -> Self {
        let arcs = corners.iter().map(|_| None).collect();
        Self { corners, arcs }
    }

    /// The outline through `corners`, edge `i` along `arcs[i]`, whose ends
    /// are the edge's corners.
    ///
    /// # Panics
    ///
    /// Where the two are not of one length.
    #[must_use]
    pub fn new(corners: Vec<Point2<T>>, arcs: Vec<Option<OutlineArc<T>>>) -> Self {
        assert_eq!(corners.len(), arcs.len(), "an edge starts at each corner");
        Self { corners, arcs }
    }

    /// The corners, in the walk's order.
    #[must_use]
    pub fn corners(&self) -> &[Point2<T>] {
        &self.corners
    }

    /// Whether every edge is a straight segment.
    #[must_use]
    pub fn is_straight(&self) -> bool {
        self.arcs.iter().all(Option::is_none)
    }

    /// The arc edge `i` runs along, `None` for a segment.
    #[must_use]
    pub fn arc(&self, i: usize) -> Option<&OutlineArc<T>> {
        self.arcs[i].as_ref()
    }

    /// Edge `i`.
    #[must_use]
    pub fn edge(&self, i: usize) -> OutlineEdge<T> {
        OutlineEdge {
            from: self.corners[i],
            to: self.corners[(i + 1) % self.corners.len()],
            arc: self.arcs[i].clone(),
        }
    }

    /// The edges, in the walk's order.
    pub fn edges(&self) -> impl Iterator<Item = OutlineEdge<T>> + '_ {
        (0..self.corners.len()).map(|i| self.edge(i))
    }

    /// The polygon with every corner moved by `map`.
    ///
    /// # Panics
    ///
    /// Where an edge is an arc, which `map` would leave where it was.
    #[must_use]
    pub fn with_corners(&self, map: impl FnMut(&Point2<T>) -> Point2<T>) -> Self {
        assert!(self.is_straight(), "a corner is moved and its arc is not");
        Self {
            corners: self.corners.iter().map(map).collect(),
            arcs: self.arcs.clone(),
        }
    }

    /// The outline walked the other way, from its last corner.
    #[must_use]
    pub fn reversed(mut self) -> Self {
        self.corners.reverse();
        // Edge `i` of the turned walk leaves the old corner `n − 1 − i` for
        // the one before it, so it is the old edge `n − 2 − i`, and the last
        // is the old last.
        self.arcs.reverse();
        self.arcs.rotate_left(1);
        for arc in &mut self.arcs {
            *arc = arc.take().map(OutlineArc::reversed);
        }
        self
    }

    /// **Twice the signed area it bounds, and its length** (an ellipse's
    /// arc no shorter than it is).
    ///
    /// The shoelace of the corners, taken about the first for its
    /// conditioning, and for each arc twice the area between it and its
    /// chord. On `c + a·cos t + b·sin t` over a turn `x` that is
    /// `(a × b)(x − sin x)`: the arc's own `∫ r × dr` about the centre is
    /// `(a × b)·x`, and its chord's `(a × b)·sin x`. The conjugate radii
    /// there are the ones the walk starts on, so its sign is the walk's.
    #[must_use]
    pub fn measures(&self) -> (T, T) {
        let n = self.corners.len();
        let o = self.corners[0];
        let mut twice_area = T::zero();
        let mut length = T::zero();
        for i in 0..n {
            let p = self.corners[i] - o;
            let q = self.corners[(i + 1) % n] - o;
            twice_area = twice_area + p.perp_dot(q);
            let Some(arc) = &self.arcs[i] else {
                length = length + (q - p).norm();
                continue;
            };
            let (_, a, b) = arc.rebased();
            twice_area = twice_area + a.perp_dot(b) * arc.turn().less_sin();
            let (carrier, (t0, t1)) = arc.on_carrier();
            length = length + geom::carrier_speed::length_hi(carrier, t0, t1);
        }
        (twice_area, length)
    }
}

/// Why no reading places a pair of edges, or a point against one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unplaced {
    /// A decision fell in the band's gap.
    Margin(geom_core::Indeterminate),
    /// Two arcs meet and it is not decided how: whether they cross there or
    /// touch.
    InBand,
    /// A reading of an arc did not run to an answer.
    Unread(MeetUnread),
}

impl Unplaced {
    /// What this refusal is to a ladder that met it.
    ///
    /// # Errors
    ///
    /// Where it is of the whole question ([`MeetUnread::refusal`]).
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::Refusal;
        match self {
            Self::Margin(diag) => Ok(Refusal::Margin(*diag)),
            Self::InBand => Ok(Refusal::InBand),
            Self::Unread(why) => why.refusal(),
        }
    }

    /// `fault` as this module's refusal.
    ///
    /// # Panics
    ///
    /// On a fault of the kernel's own, which no pose is.
    #[must_use]
    pub fn of(fault: MeetFault) -> Self {
        match fault.kind() {
            MeetKind::Escalated(diag) | MeetKind::Touch(diag) => Self::Margin(diag),
            MeetKind::Unread(why) => Self::Unread(why),
            MeetKind::Fault { what } => {
                unreachable!("a reading of two edges of an outline faulted: {what}")
            }
        }
    }
}

impl From<geom_core::Indeterminate> for Unplaced {
    fn from(diag: geom_core::Indeterminate) -> Self {
        Self::Margin(diag)
    }
}

/// **Where two edges of one chart meet, one of them an arc**, as
/// [`InOnePlane::meet`] reads them. Its verdicts are held off the node's log
/// and its escalations forwarded where it refuses (ledger row F54): its
/// route is the scalar's.
///
/// # Errors
///
/// [`Unplaced`], where the meeting refuses, or leaves open whether the two
/// meet beside a run they share.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F54): the meeting's route parts the lanes' vectors, so its verdicts stay off; where it leaves the question open its escalations are the node's cue, where it decides they were superseded by the decision"
)]
pub fn meet<T: StoresFoot>(
    a: &OutlineEdge<T>,
    b: &OutlineEdge<T>,
    band: Band,
) -> Result<Meetings<T>, Unplaced> {
    let pair = InOnePlane::in_sketch(a.span(), b.span());
    geom_core::k_stats::unlogged_but_escalations(
        "F54",
        || {
            let met = pair.meet(band).map_err(|refusal| refusal.fault)?;
            met.undecided.map_or(Ok(met), Err)
        },
        Result::is_err,
    )
    .map_err(Unplaced::of)
}

/// Where a meeting [`meet`] found is on `a` and on `b`.
#[must_use]
pub fn places<T: Decide>(
    (a, b): (&OutlineEdge<T>, &OutlineEdge<T>),
    (on_a, on_b): (Hit<T>, Hit<T>),
) -> (Placed<T>, Placed<T>) {
    (a.fraction_of(on_a), b.fraction_of(on_b))
}

/// Whether two edges that share a run ([`Meetings::shares_a_run`]) with
/// this sense of their carriers walk it the same way.
#[must_use]
pub fn walked_alike<T: Decide>(
    (a, b): (&OutlineEdge<T>, &OutlineEdge<T>),
    sense: crate::curve_pair::Sense,
) -> bool {
    let forward = |e: &OutlineEdge<T>| e.arc.as_ref().is_none_or(|arc| arc.forward);
    (sense == crate::curve_pair::Sense::Same) == (forward(a) == forward(b))
}

/// **Whether `q` is on the arc**, an end of it included, within the band.
///
/// # Errors
///
/// [`Unplaced`] where its distance is in the band's gap, or the reading ran
/// out.
pub fn on_arc<T: StoresFoot>(
    arc: &OutlineArc<T>,
    q: Point2<T>,
    band: Band,
) -> Result<bool, Unplaced> {
    use crate::curve_pair::Reading;
    let (carrier, (t0, t1)) = arc.on_carrier();
    let q = geom_core::Point3::new(q.x, q.y, T::zero());
    match Span::new(carrier, (t0, t1)).read(q, geom::mid_param(t0, t1), band) {
        Ok(Reading::Off) => Ok(false),
        Ok(Reading::On { .. } | Reading::End(_)) => Ok(true),
        Err(refusal) => Err(match refusal.refused() {
            geom::CarrierRefusal::Escalated(why) => Unplaced::Margin(why.diag()),
            geom::CarrierRefusal::Unwalked(why) => Unplaced::of(MeetFault::Unwalked(why)),
        }),
    }
}

#[cfg(test)]
#[path = "outline_rows.rs"]
mod outline_rows;
