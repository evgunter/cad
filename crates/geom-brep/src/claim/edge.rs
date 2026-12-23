//! **Which side of one edge another leaves their common point on**
//! (`crates/geom-core/README.md`, "*Two edges out of one point*").
//!
//! One edge lies on the side of the other, about the normal of the face
//! they are read in, on which it first stands clear of it, going out over
//! the part where both run: as far as the lesser of their two far
//! distances from the point. [`edge_side`] proves it on a part of that,
//! from the point out to a point known on the shorter edge: the point is
//! [`SomeNonzero`] off the other edge, and the part up to it
//! [`AllOnSideOrZero`] on that side ([`Clear`]). It reads the two
//! [`Together`] only where every point of the whole common part is within
//! the band's zero. Any other pair refuses ([`EdgeSideRefusal`]), and no
//! refusal is answered from the tangents.
//!
//! **The means, by the pair of carriers.**
//!
//! - *Tangents 60° or more apart*: [`EdgeSide::Apart`]. Neither runs along
//!   the other, so the order of the two directions is the order of the
//!   edges once both are shown clear of the point.
//! - *Two edges in one plane square to the normal*: a walk
//!   out along the shorter edge, each piece's range of the signed distance
//!   from the other edge bounded by its value and slope at the middle and
//!   the two edges' curvature over the piece.
//! - *One of the two a line or a circle*, on a curved face or where the
//!   walk spends its budget: the other's departure from its wall
//!   ([`crate::curve_face::carrier_distance::wall`]), the surface through
//!   it squarer to the face, and exactly square to a plane one. Its
//!   crossings with the wall are found, so no point is stepped over.
//!
//! **Where the walk ends.** Each piece is accepted where its range proves
//! it on a side still open, and halved where it does not. The walk refuses
//! [`Unread::Unsettled`] after [`PIECE_BUDGET`] pieces, or where a piece
//! no longer than the band's zero is still not proved (a crease or cusp,
//! whose curvature nothing bounds). A piece is some `√(zero/κ)` long where
//! the two stand near the zero, so on edges of a metre's radius at
//! `1e-9` the budget reaches a known point about a tenth of a metre out,
//! and two that need longer to part refuse, but for a line or a circle,
//! which then has its wall. It refuses in band where a point stands off
//! each way in the band, or stands clear past one that stood off the
//! other way.

use std::sync::Arc;

use geom::cover::ParamWindow;
use geom::{Curve3, StoresFoot};
use geom_core::bisect::PIECE_BUDGET;
use geom_core::k_stats::{decide, decide_reported};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, NonzeroSign, Point3, Real, Sign, UnitVec3,
    Vec3,
};

use super::{AllOnSideOrZero, SomeNonzero, at_least};
use crate::curve_face::carrier_distance::{
    Departed, DepartureRefusal, bend_over, departed, distance, half_length, most_the_other_way,
    off_the_other_way, signed_range, speeds_over, wall,
};
use crate::curve_pair::{Span, SpanEnd};
use crate::extent::Reach;

/// **An edge as it leaves a point**: its carrier over its span, and the
/// end of the span at the point.
#[derive(Clone, Debug)]
pub struct EdgeRun<T: Real> {
    /// The edge's carrier.
    pub carrier: Curve3<T>,
    /// Its span, ascending.
    pub params: (T, T),
    /// The end at the point.
    pub from: SpanEnd,
}

/// The parameters of a run are read at whole numbers of this many equal
/// shares of its span, counted from the point.
const SHARES: u64 = 1 << 40;

impl<T: Decide> EdgeRun<T> {
    /// **A direction with no edge behind it**, as an edge: the straight
    /// run out of `at` along `dir`, `length` long.
    #[must_use]
    pub fn along(at: Point3<T>, dir: UnitVec3<T>, length: T) -> Self {
        Self {
            carrier: Curve3::line(at, dir),
            params: (T::zero(), length),
            from: SpanEnd::Start,
        }
    }

    /// **The edge's two halves at the parameter `t`** inside its span:
    /// each as it leaves there, toward the span's stop, then toward its
    /// start.
    #[must_use]
    pub fn halves(carrier: &Curve3<T>, t: T, (t0, t1): (T, T)) -> [Self; 2] {
        let half = |params, from| Self {
            carrier: carrier.clone(),
            params,
            from,
        };
        [half((t, t1), SpanEnd::Start), half((t0, t), SpanEnd::Stop)]
    }

    /// How far the edge gets from its own start: its far end's distance, or
    /// for one that curls back the farthest of its stations' settled between
    /// its neighbours. Each distance is a point's of the edge, so it is
    /// reached.
    #[must_use]
    pub fn reach(&self) -> T {
        let start = self.start();
        let gap = |share| (self.carrier.eval(self.param(share)) - start).norm();
        if self.carrier.as_line().is_some() {
            return gap(SHARES);
        }
        let step = SHARES / STATIONS;
        let mut best = STATIONS;
        for k in 1..STATIONS {
            if !at_least(gap(best * step), gap(k * step)) {
                best = k;
            }
        }
        if best == STATIONS {
            return gap(SHARES);
        }
        let (mut lo, mut hi) = ((best - 1) * step, (best + 1) * step);
        while hi - lo > 2 {
            let third = (hi - lo) / 3;
            if at_least(gap(hi - third), gap(lo + third)) {
                lo += third;
            } else {
                hi -= third;
            }
        }
        gap(lo + 1)
    }

    /// The span's parameters from the point outward.
    pub(super) fn outward(&self) -> (T, T) {
        match self.from {
            SpanEnd::Start => self.params,
            SpanEnd::Stop => (self.params.1, self.params.0),
        }
    }

    /// The parameter `share` of [`SHARES`] out from the point.
    fn param(&self, share: u64) -> T {
        let (near, far) = self.outward();
        T::station(near, far, share, SHARES)
    }

    /// The edge cut `share` of [`SHARES`] out from the point.
    fn cut(&self, share: u64) -> Self {
        let end = self.param(share);
        let params = match self.from {
            SpanEnd::Start => (self.params.0, end),
            SpanEnd::Stop => (end, self.params.1),
        };
        Self {
            carrier: self.carrier.clone(),
            params,
            from: self.from,
        }
    }

    /// The point the edge leaves, where it stands.
    pub(super) fn start(&self) -> Point3<T> {
        self.carrier.eval(self.outward().0)
    }

    /// The unit tangent at `t`, pointing away from the point.
    pub(super) fn heading(&self, t: T) -> Vec3<T> {
        let along = self.carrier.deriv(t).normalize();
        match self.from {
            SpanEnd::Start => along,
            SpanEnd::Stop => -along,
        }
    }

    /// Whether the edge is on a line or a circle, which has a wall.
    fn has_a_wall(&self) -> bool {
        self.carrier.as_line().is_some() || self.carrier.as_circle().is_some()
    }

    /// The edge on the value channel.
    pub(super) fn value(&self) -> EdgeRun<T::Value> {
        EdgeRun {
            carrier: Curve3::clone(&self.carrier.value_view()),
            params: (
                self.params.0.without_tangent(),
                self.params.1.without_tangent(),
            ),
            from: self.from,
        }
    }
}

/// **A side proved**: a point known on one edge stands clear of the
/// other, and every point of that edge from their common point out to it
/// is on the same side or within the band's zero. The edge read is the
/// shorter, or against a wall the one off the line or circle, as far as
/// both run.
#[derive(Clone, Debug)]
pub struct Clear<T: Real> {
    side: NonzeroSign,
    part: AllOnSideOrZero<T, EdgeRun<T>>,
    known: SomeNonzero<T, EdgeRun<T>>,
}

impl<T: Real> Clear<T> {
    /// Which side of the second edge the first leaves on, about the
    /// normal they were read about: positive on its left as it leaves the
    /// point.
    #[must_use]
    pub fn side(&self) -> NonzeroSign {
        self.side
    }

    /// The part the side was read over: of the edge read, against the
    /// other, on that edge's own side of it.
    #[must_use]
    pub fn part(&self) -> &AllOnSideOrZero<T, EdgeRun<T>> {
        &self.part
    }

    /// The point known on the edge read at the part's far end, clear of
    /// the other.
    #[must_use]
    pub fn known(&self) -> &SomeNonzero<T, EdgeRun<T>> {
        &self.known
    }
}

/// **Two edges run together**: every point of the edge read ([`Clear`]) in
/// the whole part where both run is within the band's zero of the other.
#[derive(Clone, Debug)]
pub struct Together<T: Real> {
    part: Arc<Reach<T>>,
    against: EdgeRun<T>,
    band: Band,
}

impl<T: Real> Together<T> {
    /// The whole common part, of the edge read.
    #[must_use]
    pub fn part(&self) -> &Arc<Reach<T>> {
        &self.part
    }

    /// The other edge.
    #[must_use]
    pub fn against(&self) -> &EdgeRun<T> {
        &self.against
    }

    /// The band it was decided at.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }
}

/// What [`edge_side`] proved of two edges out of one point.
#[derive(Clone, Debug)]
pub enum EdgeSide<T: Real> {
    /// The first stands clear of the second, on one side.
    Clear(Clear<T>),
    /// The two run together over the whole part where both run.
    Together(Together<T>),
    /// The two leave 60° or more apart and stand clear of each other from
    /// the point on: their directions order them.
    Apart,
}

/// Why [`edge_side`] read nothing where no number lies in the band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unread {
    /// An edge has no direction at the point (a cusp there).
    Direction,
    /// The edge read against has no wall: its frame or its radius is not
    /// decided, or the wall does not cut the face squarely.
    Wall,
    /// Neither edge is a line or a circle, and the two lie in no one plane
    /// square to the normal.
    NoCommonPlane,
    /// The edge's crossings with the other's wall were not read.
    Crossings(crate::curve_face::CrossWhy),
    /// The part was not proved within its budget (module docs).
    Unsettled,
    /// The edge read has no cover over its part.
    NoRegion,
    /// A corner's two bounds run together, so it is a whole turn or
    /// nothing.
    OneBound,
}

/// Why [`edge_side`] answered no side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EdgeSideRefusal {
    /// A number the side rests on lies in the band.
    InBand(Indeterminate),
    /// What the side needs was not read.
    Unread(Unread),
}

impl From<Unread> for EdgeSideRefusal {
    fn from(why: Unread) -> Self {
        Self::Unread(why)
    }
}

/// **Which side of `second` the edge `first` leaves their common point
/// on**, about the unit normal `n` of the face they are read in (module
/// docs). The two edges' own ends at the point may stand up to the band's
/// zero apart; each is read where it stands.
///
/// Antisymmetric: the second against the first answers the other side,
/// from the same part.
///
/// # Errors
///
/// [`EdgeSideRefusal`].
pub fn edge_side<T: crate::ScalarLanes>(
    first: &EdgeRun<T>,
    second: &EdgeRun<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<EdgeSide<T::Value>, EdgeSideRefusal> {
    let values = [first.value(), second.value()];
    let normal = n.map(Real::without_tangent).normalize();
    let cosine = {
        let [a, b] = values.each_ref().map(|e| e.heading(e.outward().0));
        a.dot(b)
    };
    if !geom_core::is_finite_length(cosine) {
        return Err(Unread::Direction.into());
    }
    if at_least(half(), cosine) {
        return apart(&values, band);
    }
    let edges = [first, second];
    let far = values.each_ref().map(EdgeRun::reach);
    let shorter = usize::from(!at_least(far[1], far[0]));
    let walls = values.each_ref().map(EdgeRun::has_a_wall);
    let level = (values[1 - shorter].start() - Point3::origin()).dot(normal);
    let off_plane =
        off_plane(&values[0], normal, level)?.max(off_plane(&values[1], normal, level)?);
    let planar = at_least(band.zero_width().at(), off_plane);
    let walked = if planar || walls == [false; 2] {
        match decide("edge_side_plane", Margin::of(off_plane), band)
            .map_err(EdgeSideRefusal::InBand)?
        {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => return Err(Unread::NoCommonPlane.into()),
        }
        walk(&Pair {
            part: &values[shorter],
            against: &values[1 - shorter],
            n: normal,
            band,
        })?
    } else {
        Walked::Spent(None)
    };
    let (read, part, found) = match walked {
        Walked::Read(found) => (shorter, values[shorter].clone(), found),
        Walked::Spent(stood) if walls == [false; 2] => return unsettled(stood, band),
        // Nothing was decided on the way: a wall reads the pair afresh,
        // the edge off it cut where it leaves the other's reach.
        Walked::Spent(_) => {
            let read = match walls {
                [true, false] => 1,
                [false, true] => 0,
                _ => shorter,
            };
            let against = 1 - read;
            let share = if read == shorter {
                SHARES
            } else {
                first_out(&values[read], values[against].start(), far[against])
            };
            let cut = edges[read].cut(share);
            let found = against_wall(&cut, edges[against], n.normalize(), band)?;
            (read, values[read].cut(share), found)
        }
    };
    let reach = |params| {
        #[expect(
            clippy::disallowed_methods,
            reason = "known-point: the edge's own carrier over a part of its own span"
        )]
        Reach::of_span(&part.carrier, params)
            .map(Arc::new)
            .map_err(|_| EdgeSideRefusal::from(Unread::NoRegion))
    };
    let against = values[1 - read].clone();
    let Some(Found {
        side,
        at,
        floor,
        margin,
    }) = found
    else {
        return Ok(EdgeSide::Together(Together {
            part: reach(part.params)?,
            against,
            band,
        }));
    };
    let (near, _) = part.outward();
    let reach = reach(match part.from {
        SpanEnd::Start => (near, at),
        SpanEnd::Stop => (at, near),
    })?;
    let point = match part.from {
        SpanEnd::Start => reach.known().last(),
        SpanEnd::Stop => reach.known().first(),
    };
    let Some(&point) = point else {
        return Err(Unread::NoRegion.into());
    };
    Ok(EdgeSide::Clear(Clear {
        side: if read == 0 { side } else { flipped(side) },
        part: AllOnSideOrZero {
            reach,
            against: against.clone(),
            band,
            side,
        },
        known: SomeNonzero {
            point,
            against,
            band,
            side: Some(side),
            floor,
            margin,
        },
    }))
}

/// A point of the edge read, clear of the other: its side, its parameter
/// and its distance, and the margin that was decided at.
#[derive(Clone, Copy, Debug)]
struct Found<V> {
    side: NonzeroSign,
    at: V,
    floor: V,
    margin: MarginDiag,
}

fn half<T: Real>() -> T {
    T::one() / T::integer(2)
}

fn flipped(side: NonzeroSign) -> NonzeroSign {
    match side {
        NonzeroSign::Positive => NonzeroSign::Negative,
        NonzeroSign::Negative => NonzeroSign::Positive,
    }
}

/// The shares of an edge its farthest point is first looked for at.
const STATIONS: u64 = 64;

/// The share of `edge` at which it first gets `far` from `from`, none of
/// it before that farther (as its stations read it); the whole edge where
/// it gets no farther.
fn first_out<T: Decide>(edge: &EdgeRun<T>, from: Point3<T>, far: T) -> u64 {
    let within = |share| at_least(far, (edge.carrier.eval(edge.param(share)) - from).norm());
    let step = SHARES / STATIONS;
    let Some(k) = (1..=STATIONS).find(|&k| !within(k * step)) else {
        return SHARES;
    };
    let (mut lo, mut hi) = ((k - 1) * step, k * step);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if within(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    // An edge no longer than one share stays whole.
    lo.max(1)
}

/// **Two edges leaving 60° or more apart, shown clear of the point.** Over
/// a run of `s` metres on which its curvature is at most `κ ≤ 1/(8s)`, an
/// edge's points lie within `κs` of its tangent there, an angle. So where
/// the tangents stand `θ` apart, the end of each run stands at least
/// `s·(sin θ − κs − κ′s)` off the other's run, `sin θ` read as 1 past a
/// right angle. The run is halved until that is decided past the band.
fn apart<V: Decide>(edges: &[EdgeRun<V>; 2], band: Band) -> Result<EdgeSide<V>, EdgeSideRefusal> {
    const HALVINGS: u32 = 32;
    let straight_for = |edge: &EdgeRun<V>, share: u64| {
        let end = edge.param(share);
        let chord = (edge.carrier.eval(end) - edge.start()).norm();
        let bend = bend_over(&edge.carrier, edge.cut(share).params);
        // `min(chord, 1/(8·bend))`, with no quotient by a zero bend.
        (chord / V::one().max(V::integer(8) * bend * chord), bend)
    };
    let [a, b] = edges.each_ref().map(|e| e.heading(e.outward().0));
    let sine = if at_least(V::zero(), a.dot(b)) {
        V::one()
    } else {
        a.cross(b).norm()
    };
    let past = band.escalate_width().at::<V>();
    let mut most = None;
    for halving in 0..HALVINGS {
        let [(a, bend), (b, other)] = edges.each_ref().map(|e| straight_for(e, SHARES >> halving));
        let run = a.min(b);
        let clear = run * (sine - (bend + other) * run);
        if !geom_core::is_finite_length(clear) {
            continue;
        }
        if most.is_none_or(|most| at_least(clear, most)) {
            most = Some(clear);
        }
        if at_least(clear, past) {
            break;
        }
    }
    let most = most.ok_or(Unread::Unsettled)?;
    match decide("edge_side_apart", Margin::of(most), band).map_err(EdgeSideRefusal::InBand)? {
        Sign::Positive => Ok(EdgeSide::Apart),
        Sign::Zero | Sign::Negative => Err(Unread::Unsettled.into()),
    }
}

/// **The edge `part` against the wall of `against`**, a line's or a
/// circle's: its departure from the wall, whose crossings with it are
/// found. `None` where the whole part is on the wall.
fn against_wall<T: crate::ScalarLanes>(
    part: &EdgeRun<T>,
    against: &EdgeRun<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<Option<Found<T::Value>>, EdgeSideRefusal> {
    let at = against.start();
    let surface = wall(&against.carrier, n, at, band).ok_or(Unread::Wall)?;
    let values = surface.value_view();
    let left = n.cross(against.heading(against.outward().0));
    let (_, _, up) = distance(&surface, at).ok_or(Unread::Wall)?;
    let square = up.dot(left).without_tangent();
    let above_is_left = if at_least(square, half()) {
        true
    } else if at_least(-square, half()) {
        false
    } else {
        return Err(Unread::Wall.into());
    };
    // The whole part on the wall first: the crossings are read against the
    // whole carrier, and refuse where it leaves the wall past the part.
    let on = part.value();
    let most = |side| most_the_other_way(&values, &on.carrier, on.params, side, band);
    if let (Ok(below), Ok(above)) = (most(NonzeroSign::Positive), most(NonzeroSign::Negative))
        && at_least(band.zero_width().at(), below.max(above))
    {
        return together(below.max(above), band);
    }
    let span = Span::new(&part.carrier, part.params);
    let found = departed(&span, part.from, &surface, band).map_err(|why| match why {
        DepartureRefusal::InBand(Some(diag)) => EdgeSideRefusal::InBand(diag),
        DepartureRefusal::InBand(None) => Unread::Unsettled.into(),
        DepartureRefusal::Cross(why) => Unread::Crossings(why).into(),
        DepartureRefusal::Unread => Unread::Wall.into(),
    })?;
    match found {
        Departed::On { whole: true } => Ok(None),
        Departed::On { whole: false } => Err(Unread::Unsettled.into()),
        Departed::Off { side, at, margin } => {
            let stands = distance(&values, part.carrier.value_view().eval(at));
            Ok(Some(Found {
                side: if above_is_left { side } else { flipped(side) },
                at,
                floor: stands.ok_or(Unread::Wall)?.0.abs(),
                margin,
            }))
        }
    }
}

/// Every point of the part is within `most` of what it is read against,
/// decided Zero.
fn together<V: Decide>(most: V, band: Band) -> Result<Option<Found<V>>, EdgeSideRefusal> {
    match decide("edge_side_together", Margin::of(most), band).map_err(EdgeSideRefusal::InBand)? {
        Sign::Zero => Ok(None),
        Sign::Positive | Sign::Negative => Err(Unread::Unsettled.into()),
    }
}

/// The most a point of the edge stands off the plane square to `n` at
/// height `level`, by its cover.
fn off_plane<V: Decide>(edge: &EdgeRun<V>, n: Vec3<V>, level: V) -> Result<V, Unread> {
    let (lo, hi) = edge
        .carrier
        .cover_over(ParamWindow::new(edge.params.0, edge.params.1))
        .map_err(|_| Unread::NoRegion)?
        .range_along(n);
    Ok((lo - level).abs().max((hi - level).abs()))
}

/// **How far the part can stand from an edge stated as it is, by their
/// data.** Two conics' points at `s` radians out are
/// `P₀ + sin s·P₀′ + (1 − cos s)·P₀″`, `P₀′` as the edge leaves, so they
/// part by a harmonic in `s`, read at stations and moving between them by
/// at most the gaps of the `P₀′` and the `P₀″`. Two others stated by one
/// content and left from one parameter the same way do not part. `None`
/// for any other pair.
fn stated_apart<V: Decide>(part: &EdgeRun<V>, against: &EdgeRun<V>) -> Option<V> {
    let (ta, tb) = (part.outward().0, against.outward().0);
    if part.carrier.conic().is_some() && against.carrier.conic().is_some() {
        let away = |e: &EdgeRun<V>, t| match e.from {
            SpanEnd::Start => e.carrier.deriv(t),
            SpanEnd::Stop => -e.carrier.deriv(t),
        };
        let ends = part.start() - against.start();
        let rates = away(part, ta) - away(against, tb);
        let bends = part.carrier.deriv2(ta) - against.carrier.deriv2(tb);
        let turn = (part.params.1 - part.params.0).abs();
        let at = |k| {
            let s = V::station(V::zero(), turn, k, STATIONS);
            (ends + rates * s.sin() + bends * (V::one() - s.cos())).norm()
        };
        let most = (0..=STATIONS).map(at).fold(V::zero(), V::max);
        let between = turn / V::integer(2 * STATIONS as i32);
        return Some(most + between * (rates.norm() + bends.norm()));
    }
    let one = part.from == against.from
        && ta.same_value(tb)
        && part.carrier.same_content(&against.carrier);
    one.then(V::zero)
}

/// Two edges in one plane, the first read against the second.
struct Pair<'a, V: Real> {
    part: &'a EdgeRun<V>,
    against: &'a EdgeRun<V>,
    n: Vec3<V>,
    band: Band,
}

/// A point of the edge read, against the other.
#[derive(Clone, Copy, Debug)]
struct Stands<V: Real> {
    /// The parameter read near the point's foot on the other edge, and the
    /// point there.
    foot: (V, Point3<V>),
    /// The point's signed distance from the other edge's tangent line at
    /// that foot, positive on its left.
    off: V,
    /// How far along that line the point lies from the foot: zero at a
    /// true foot.
    along: V,
    /// The sine the edge read crosses that tangent at.
    slope: V,
}

impl<V: StoresFoot<Value = V>> Pair<'_, V> {
    /// The point `share` out on the edge read, its foot looked for from
    /// `near`.
    fn stands(&self, share: u64, near: V) -> Stands<V> {
        let t = self.part.param(share);
        let q = self.part.carrier.eval(t);
        let foot = self
            .against
            .carrier
            .foot_within(q, self.against.params, near, self.band)
            .seed();
        let at = self.against.carrier.eval(foot);
        let heading = self.against.heading(foot);
        let left = self.n.cross(heading).normalize();
        Stands {
            foot: (foot, at),
            off: (q - at).dot(left),
            along: (q - at).dot(heading).abs(),
            slope: self.part.heading(t).dot(left).abs(),
        }
    }

    /// **The range of the signed distance over the piece from `lo` to
    /// `hi`**, read at its middle `mid`; `None` where the piece is too
    /// long to bound it. With `ℓ` the most metres a point of the piece
    /// lies from its middle, `κ` a bound on the other edge's curvature
    /// near the foot and `d` on the distance, `κ·d ≤ ½` keeps the piece
    /// within the other edge's own neighbourhood, where each point has one
    /// foot there and the foot moves at most twice as fast as the point.
    /// The distance's second derivative along the piece is
    /// `κ₁·cos ψ − κ₂·cos² ψ / (1 − κ₂·d)`, `ψ` the angle the two run at:
    /// at most `κ₁ + 2·κ₂` in magnitude.
    fn range(&self, mid: &Stands<V>, (lo, hi): (u64, u64), from: Point3<V>) -> Option<(V, V)> {
        let two = V::integer(2);
        let run = (self.part.param(lo), self.part.param(hi));
        let run = (run.0.min(run.1), run.0.max(run.1));
        let ell = half_length(&self.part.carrier, run);
        // The foot may not have moved further than the piece allows.
        let slack = two * (ell + mid.along) + self.band.escalate_width().at::<V>();
        if !at_least(slack, (mid.foot.1 - from).norm()) {
            return None;
        }
        // The foot's neighbourhood on the other edge, widened until its
        // own least speed covers the metres the foot may move.
        let window = {
            let by = two * (ell + mid.along);
            let about = |w: V| (mid.foot.0 - w, mid.foot.0 + w);
            let here = self.against.carrier.deriv(mid.foot.0).norm();
            let window = about(two * by / here);
            let slowest = speeds_over(&self.against.carrier, window).0;
            if !at_least(two * slowest, here) {
                return None;
            }
            window
        };
        let bends = [
            bend_over(&self.part.carrier, run),
            bend_over(&self.against.carrier, window),
        ];
        let deep = mid.off.abs() + mid.along + ell;
        if !at_least(half(), bends[1] * deep) {
            return None;
        }
        let curl = bends[0] + two * bends[1];
        // The foot read is within `along` of the true one, and the tangent
        // line there within `κ·along²` of the edge.
        let astray = bends[1] * mid.along.powi(2);
        let (lo, hi) = signed_range(
            mid.off,
            mid.slope + bends[1] * mid.along * two,
            ell,
            Some(curl),
        );
        Some((lo - astray, hi + astray))
    }

    /// **Whether nothing of the other edge beyond the foot's own
    /// neighbourhood is nearer the point than the band**: along a curve of
    /// curvature at most `κ` no point less than `π/κ` from the foot is
    /// nearer than the foot, and the rest is read piece by piece.
    fn nothing_nearer(&self, share: u64, stands: &Stands<V>) -> Result<(), EdgeSideRefusal> {
        let q = self.part.carrier.eval(self.part.param(share));
        let (a, b) = self.against.params;
        let speed = geom::carrier_speed::speed_between(&self.against.carrier, a, b).1;
        let past = self.band.escalate_width().at::<V>();
        let mut nearest = None;
        let walked = self.against.carrier.point_walk(q, (a, b), speed, |piece| {
            let (lo, hi) = piece.span;
            let hull = (lo.min(stands.foot.0), hi.max(stands.foot.0));
            let length = V::integer(2) * half_length(&self.against.carrier, hull);
            if at_least(
                V::integer(3),
                bend_over(&self.against.carrier, hull) * length,
            ) {
                return geom::PieceStep::Settled;
            }
            let clear = piece.gap - piece.reach;
            if at_least(clear, past) {
                nearest = Some(nearest.map_or(clear, |near: V| near.min(clear)));
                geom::PieceStep::Settled
            } else if at_least(self.band.zero_width().at::<V>(), piece.reach) {
                geom::PieceStep::Stop(())
            } else {
                geom::PieceStep::Halve
            }
        });
        if !matches!(walked, Ok(None)) {
            return Err(Unread::Unsettled.into());
        }
        let Some(nearest) = nearest else {
            return Ok(());
        };
        match decide("edge_side_rest", Margin::of(nearest), self.band)
            .map_err(EdgeSideRefusal::InBand)?
        {
            Sign::Positive => Ok(()),
            Sign::Zero | Sign::Negative => Err(Unread::Unsettled.into()),
        }
    }
}

/// What a walk came to.
enum Walked<V> {
    /// A point clear of the other edge, or none over the whole part.
    Read(Option<Found<V>>),
    /// Its budget, with nothing decided: how far the last point that stood
    /// off a side's other way past the zero stood.
    Spent(Option<V>),
}

/// The refusal of a walk that settled nothing: a point standing off a
/// side's other way in the band is its reading; one clear is not.
fn unsettled<V: Decide, R>(stood: Option<V>, band: Band) -> Result<R, EdgeSideRefusal> {
    if let Some(stood) = stood {
        decide("edge_side_one_sided", Margin::of(-stood), band).map_err(EdgeSideRefusal::InBand)?;
    }
    Err(Unread::Unsettled.into())
}

/// **The walk out along the edge read** (module docs). A side is open
/// until an accepted piece's middle stands off its other way by more than
/// the band's zero. A piece is accepted where its range proves it on a
/// side still open, and each other open side is proved too or closes at
/// its middle. The first point of an accepted piece, its middle or its
/// far end, past the band off the other edge is the answer where its side
/// is still open.
///
/// The pieces are steered by their bounds and decide nothing; what
/// decides is the answer's own readings, or the refusal's. A walk that
/// spends its budget has decided nothing.
fn walk<V: StoresFoot<Value = V>>(pair: &Pair<'_, V>) -> Result<Walked<V>, EdgeSideRefusal> {
    const SIDES: [NonzeroSign; 2] = [NonzeroSign::Positive, NonzeroSign::Negative];
    let band = pair.band;
    let (zero, past) = (band.zero_width().at::<V>(), band.escalate_width().at::<V>());
    if let Some(most) = stated_apart(pair.part, pair.against)
        && at_least(zero, most)
    {
        return together(most, band).map(Walked::Read);
    }
    let other_way = |side, range: (V, V)| -off_the_other_way(side, range);
    let mut open = [true; 2];
    // The last point past the zero off a side's other way, and how far.
    let mut stood = None;
    // The most each side was read off its other way: over the pieces
    // proved on it, and where it closed.
    let mut most = [V::zero(); 2];
    let mut last = pair.stands(0, pair.against.outward().0);
    let (mut at, mut step) = (0, SHARES);
    for _ in 0..PIECE_BUDGET {
        if at == SHARES {
            // A side closed on the way is in the band here.
            return together(most[0].max(most[1]), band).map(Walked::Read);
        }
        step = step.min(SHARES - at);
        let share = at + step / 2;
        let mid = pair.stands(share, last.foot.0);
        let (mut accepted, mut undecided) = (false, false);
        let (mut still, mut reached) = (open, most);
        if let Some(range) = pair.range(&mid, (at, at + step), last.foot.1) {
            for (k, side) in SIDES.into_iter().enumerate() {
                if !still[k] {
                    continue;
                }
                let (here, piece) = (other_way(side, (mid.off, mid.off)), other_way(side, range));
                if at_least(zero, piece) {
                    accepted = true;
                    reached[k] = reached[k].max(piece);
                } else if at_least(zero, here) {
                    undecided = true;
                } else {
                    still[k] = false;
                    reached[k] = reached[k].max(here);
                    stood = Some(here);
                }
            }
        }
        if !accepted || undecided {
            let run = (pair.part.param(at), pair.part.param(at + step));
            step /= 2;
            if step < 2 || at_least(zero, half_length(&pair.part.carrier, run)) {
                return unsettled(stood, band);
            }
            continue;
        }
        (open, most) = (still, reached);
        let end = pair.stands(at + step, mid.foot.0);
        if let Some((share, stands)) = [(share, mid), (at + step, end)]
            .into_iter()
            .find(|(_, stands)| at_least(stands.off.abs(), past))
        {
            return clear(pair, (share, stands), most);
        }
        at += step;
        step = step.saturating_mul(2);
        last = end;
    }
    Ok(Walked::Spent(stood))
}

/// The walk's answer at a point past the band: its side, decided, where
/// the part up to it is decided on it, by the most it was read off the
/// other way.
fn clear<V: StoresFoot<Value = V>>(
    pair: &Pair<'_, V>,
    (share, stands): (u64, Stands<V>),
    most: [V; 2],
) -> Result<Walked<V>, EdgeSideRefusal> {
    let stood = decide_reported("edge_side_stands_clear", Margin::of(stands.off), pair.band)
        .map_err(EdgeSideRefusal::InBand)?;
    let (k, side) = match stood.sign {
        Sign::Positive => (0, NonzeroSign::Positive),
        Sign::Negative => (1, NonzeroSign::Negative),
        Sign::Zero => return Err(Unread::Unsettled.into()),
    };
    match decide("edge_side_one_sided", Margin::of(-most[k]), pair.band)
        .map_err(EdgeSideRefusal::InBand)?
    {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => return Err(Unread::Unsettled.into()),
    }
    pair.nothing_nearer(share, &stands)?;
    Ok(Walked::Read(Some(Found {
        side,
        at: pair.part.param(share),
        floor: stands.off.abs(),
        margin: stood.margin,
    })))
}

#[cfg(test)]
pub(super) mod rows;
