//! **Which side of one edge another leaves their common point on**
//! (`crates/geom-core/README.md`, "*Two edges out of one point*").
//!
//! One edge lies on the side of the other, about the normal of the face
//! they are read in, on which it first stands clear of it, going out over
//! the part where both run. That part ends where the first of the two
//! edges ends: at the edge read's own end, or where a point's foot on the
//! other edge reaches that one's end. [`edge_side`] proves the side from
//! the point out to a point known on the edge read: the point is
//! [`SomeNonzero`] off the other edge, and the part up to it
//! [`AllOnSideOrZero`] on that side ([`Clear`]). It reads the two
//! [`Together`] only where every point of the whole common part is within
//! the band's zero. Any other pair refuses ([`EdgeSideRefusal`]), and no
//! refusal is answered from the tangents.
//!
//! **Nothing answered lies past the end of either edge.** The edge read
//! runs within a right angle of the other over every piece accepted, so
//! the foot moves out along the other edge and never back, and it is short
//! of that edge's end at the end of the part.
//!
//! **The means, by the pair of carriers.**
//!
//! - *Two conics, or two edges of one content, whose data put them within
//!   the band's zero of each other at each parameter*: together, on any
//!   face.
//! - *Tangents 60° or more apart*: [`EdgeSide::Apart`].
//! - *Two straight edges in one plane square to the normal*: the end of the
//!   part, since the gap between them changes at one rate.
//! - *A line or a circle and another, in one plane square to the normal, out
//!   of a point that a parameter moves*: in closed form about that point, by
//!   their directions and their bends.
//! - *Any other two edges in one plane square to the normal*: a walk
//!   out along the shorter edge, each piece's range of the signed distance
//!   from the other edge bounded by its value and slope at the middle and
//!   the two edges' curvature over the piece. What each edge stands off
//!   the plane counts in a distance that has to be Zero.
//! - *Two edges that both keep to the face's own carrier*: one's departure
//!   from the other's wall ([`crate::curve_face::carrier_distance::wall`]),
//!   the surface through it squarer to the face, an ellipse's the plane it
//!   lies in. Its crossings with the wall are found, so no point is stepped
//!   over. A side is read only where the wall is shown to meet the face at
//!   30° or more over the whole part ([`Unread::Wall`]). A distance that has
//!   to be Zero is read from the edge itself, since a point on the face
//!   within the zero of a wall that meets it at `θ` stands up to `1/sin θ`
//!   times that off the edge.
//! - *Two edges in one plane other than the face's*: a gap `g` in it shows
//!   along the face as `g·sin θ`, `θ` the angle the plane leans off the
//!   face's normal at, so a side is read at a point far enough out to show
//!   there past the band, while the face turns through less than `θ`. With
//!   no lean the edge leaves over the other: [`EdgeSide::Over`], read about
//!   where the two first stand clear, since farther out the face has turned.
//!   A plane face turns nowhere, so there the gap shows nothing past the
//!   zero as far as the edge runs, and one that shows in the band refuses.
//! - *Any other two*: a walk that reads how far one stands beside the other
//!   along the face, by itself (`edge/along_face.rs`). What such a pair stands apart
//!   along the face's normal would show on a wall or a leaning plane as
//!   distance beside.
//!
//! **Two edges that end before they stand clear** of each other along the
//! face's normal are neither together nor one over the other where the gap
//! they come to is in the band. To no side is known of them all the same,
//! and is answered ([`EdgeSide::Level`]).
//!
//! **One closed edge's two ends.** A loop that leaves a point and comes back
//! to it at less than 60° is read as its two halves, each as an edge of its
//! own.
//!
//! **An edge that comes back.** The other edge's points beyond the foot's
//! own neighbourhood are read against the whole part: none is nearer to a
//! point of it than the foot is, but where that point is Zero already. So
//! the side is the side of the whole other edge, and the known point's
//! distance is its distance from all of it. Where one is nearer, the point
//! nearest the common point that is past the band is known instead, and
//! where that will not do either the reading refuses. Against a wall the
//! distance needs no such reading, since the whole other edge lies on its
//! wall. The side does: a gap as long as the face's least turning radius
//! can stand off the wall one way and beside the edge the other, so the
//! known point is brought in until no gap up to it is.
//!
//! **Where the walk ends.** Each piece is accepted where its range proves
//! it on a side still open, and halved where it does not. The walk refuses
//! [`Unread::Budget`] after [`PIECE_BUDGET`] pieces, and [`Unread::Crease`]
//! where a piece no longer than the band's zero is still not proved, since
//! nothing bounds the bend there. A piece is some `√(zero/κ)` long where
//! the two stand near the zero, so on edges of a metre's radius the budget
//! reaches a known point about a tenth of a metre out at `1e-9`, and about
//! 4 mm out at `1e-12`. Two that need longer to part refuse, but on
//! one face, where the wall of one reads the other. The walk refuses in band
//! where a point stands off each way in the band, or stands clear past one
//! that stood off the other way.

use std::sync::Arc;

use geom::cover::ParamWindow;
use geom::{Curve3, StoresFoot, Surface};
use geom_core::bisect::{Budget, PIECE_BUDGET, Step, bisect, bisect_within};
use geom_core::k_stats::{decide, decide_reported};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, NonzeroSign, Point3, Real, Sign, UnitVec3,
    Vec3,
};

use super::{AllOnSideOrZero, SomeNonzero, at_least};
use crate::curve_face::carrier_distance::{
    Departed, DepartureNames, DepartureRefusal, bend_over, departed, distance, half_length,
    most_off_both, off_the_other_way, piece_curl, reach, signed_range, speeds_over, walls,
};
use crate::curve_face::composite::off_conic;
use crate::curve_pair::{Span, SpanEnd};
use crate::extent::Reach;
use crate::implicit::implicit_outward_normal;

mod along_face;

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

/// **The face two edges are read in**, at their common point.
#[derive(Clone, Copy, Debug)]
pub struct FaceAt<'a, T: Real> {
    /// The face's carrier.
    pub surface: &'a Surface<T>,
    /// The normal the sides are told about, along the carrier's at the
    /// point or against it.
    pub normal: Vec3<T>,
}

/// The parameters of a run are read at whole numbers of this many equal
/// shares of its span, counted from the point: a metre's share is far
/// under any band.
const SHARES: u64 = 1 << 50;

/// The pieces a known point is first given to be shown beside the other
/// edge with ([`by_wall`]).
const FIRST_PIECES: usize = 256;

/// The most times a known point, or the run a wide corner is read over,
/// is drawn in by half.
const HALVINGS: u32 = 32;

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

    /// The edge's length, by the chords between its stations: the shorter of
    /// two edges is the one read, and nothing decided rests on which.
    #[must_use]
    pub fn length(&self) -> T {
        let point = |k| self.carrier.eval(self.param(k * (SHARES / STATIONS)));
        (0..STATIONS)
            .map(|k| (point(k + 1) - point(k)).norm())
            .fold(T::zero(), |sum, chord| sum + chord)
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
    /// The two stand clear of each other along the face's normal, and to
    /// neither side: the point known on one of them is past the band off the
    /// other, straight over its foot within the band's zero. Two edges that
    /// bound no common face can, where their faces touch and part.
    ///
    /// On a face that turns this says nothing past that point: what stands
    /// along the normal there lies partly beside the edge once the face has
    /// turned, so the two may come to lie beside each other farther out. On a
    /// plane it holds as far as the part runs.
    Over(SomeNonzero<T, EdgeRun<T>>),
    /// The first is to neither side of the second over the whole part where
    /// both run, each point of it beside the other within the band's zero.
    /// How far the two stand apart along the normal is in the band, so they
    /// are not told from edges that run together: the number that lies there.
    Level(Indeterminate),
    /// The two leave 60° or more apart and stand clear of each other over
    /// a run from the point. It says nothing past that run, and it holds no
    /// side: near a straight angle the order of the two directions turns on
    /// their last bits, and is no reading of the edges.
    Apart,
}

/// Why [`edge_side`] read nothing where no number lies in the band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unread {
    /// An edge has no direction at the point, a cusp there, or one known no
    /// closer than an enclosure that orders nothing.
    Direction,
    /// Two edges that bound one face leave the point one over the other,
    /// along its normal: one of them leaves the face.
    OffFace,
    /// The face's own surface was not read.
    Face,
    /// The edge read against has no wall: its frame or its radius is not
    /// decided, or the wall is not shown to cut the face squarely over the
    /// part (module docs).
    Wall,
    /// Neither edge is a line or a circle, and the two lie in no one plane
    /// square to the normal.
    NoCommonPlane,
    /// The edge's crossings with the other's wall were not read.
    Crossings(crate::curve_face::CrossWhy),
    /// The work the reading may spend was spent (module docs).
    Budget,
    /// The part stands off the other edge past the band's zero each way, or
    /// its known point does not stand clear.
    BothWays,
    /// The part holds a crease or a cusp, whose bend nothing bounds.
    Crease,
    /// The other edge comes back nearer to the part than its foot there,
    /// and no point known short of that is clear of it.
    ComesBack,
    /// Two edges at a wide angle are shown clear of each other over no run
    /// past the band's zero: one is no longer than that, or bends as
    /// tightly.
    NoRun,
    /// The edge read has no cover over its part.
    NoRegion,
    /// A corner's two bounds run together, so it is a whole turn or
    /// nothing.
    OneBound,
}

geom_core::decisions! {
    /// What the side of one edge against another decides ([`edge_side`]).
    pub enum EdgeSideRead {
        /// Two edges with no wall between them lie in one plane.
        Plane,
        /// Two edges at a wide angle stand clear of each other past the
        /// band over some run.
        Apart,
        /// The point the side is read at stands past the band off the
        /// other edge.
        StandsClear,
        /// Where the two edges' own ends stand apart, the edge read passes
        /// over the other's end and not beside it.
        Over,
        /// The part keeps to the side read before that point, or Zero.
        OneSided,
        /// The whole part is within the band's zero of the other edge.
        Together,
        /// The other edge comes back nearer to the part than its foot.
        Rest,
        /// Which side of its wall the edge leaves to.
        Leaves,
        /// The edge keeps to that side of the wall before it stands clear,
        /// or Zero.
        LeavesOneSided,
    }
}

/// What the edge's departure from the other's wall asks.
const LEAVES: DepartureNames<EdgeSideRead> = DepartureNames {
    side: EdgeSideRead::Leaves,
    one_sided: EdgeSideRead::LeavesOneSided,
};

/// Why a wall gave no reading of the side.
type Unwalled = DepartureRefusal<geom_core::Escalation<EdgeSideRead>>;

/// An undecided reading of the side, as its refusal.
fn in_band(why: geom_core::Escalation<EdgeSideRead>) -> EdgeSideRefusal {
    EdgeSideRefusal::InBand(why.erased())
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

/// **Whether two edges leave a point 60° or more apart**: the pairs whose
/// directions order them ([`EdgeSide::Apart`]). Both cosines are read from
/// unit directions, on the value channel.
pub fn leave_apart<T: Decide>(a: Vec3<T>, b: Vec3<T>) -> bool {
    wide(a.dot(b).without_tangent())
}

/// Whether directions at this cosine are 60° or more apart.
fn wide<V: Decide>(cosine: V) -> bool {
    at_least(half(), cosine)
}

/// **Which side of `second` the edge `first` leaves their common point
/// on**, about the normal of the `face` they are read in (module docs).
/// The two edges' own ends at the point may stand up to the band's zero
/// apart; each is read where it stands.
///
/// Antisymmetric: the second against the first answers the other side. The
/// edge read is the shorter whichever is named first, so the part is the
/// same one, but for two edges of one length, of which the first is read.
///
/// # Errors
///
/// [`EdgeSideRefusal`].
pub fn edge_side<T: crate::ScalarLanes>(
    first: &EdgeRun<T>,
    second: &EdgeRun<T>,
    face: FaceAt<'_, T>,
    band: Band,
) -> Result<EdgeSide<T::Value>, EdgeSideRefusal> {
    let values = [first.value(), second.value()];
    let normal = face.normal.map(Real::without_tangent).normalize();
    let cosine = {
        let [a, b] = values.each_ref().map(|e| e.heading(e.outward().0));
        a.dot(b)
    };
    if !geom_core::is_finite_length(cosine) {
        return Err(Unread::Direction.into());
    }
    if wide(cosine) {
        return apart(&values, band);
    }
    let halved = one_edges_ends(&values).then(|| [first, second].map(|e| e.cut(SHARES / 2)));
    let [first, second] = halved.as_ref().map_or([first, second], |[a, b]| [a, b]);
    let values = [first.value(), second.value()];
    let longer = {
        let [a, b] = values.each_ref().map(EdgeRun::length);
        usize::from(at_least(b, a))
    };
    let at = values[longer].start();
    let lifts = [
        off_plane(&values[0], normal, at)?,
        off_plane(&values[1], normal, at)?,
    ];
    let most_off = lifts[0].max(lifts[1]);
    let planar = at_least(band.zero_width().at(), most_off);
    // The edges with a wall. An ellipse's plane bounds a side, and a distance
    // only point by point, so a line or a circle is preferred, and an ellipse
    // in the face's own plane has none.
    let firm = values.each_ref().map(EdgeRun::has_a_wall);
    let walls = match firm {
        [false, false] if !planar => values
            .each_ref()
            .map(|e| matches!(e.carrier, Curve3::Ellipse(_))),
        firm => firm,
    };
    // The edge read, and the one it is read against.
    let mut roles = (1 - longer, longer);
    // The side of the edge read that the first edge named is left of the
    // second on.
    let told = |(read, _): (usize, usize)| match read {
        0 => NonzeroSign::Positive,
        _ => NonzeroSign::Negative,
    };
    // Two edges stated alike are read by their data, whatever the face: no
    // subdivision proves two curves that coincide over more than a budget's
    // worth of pieces.
    let stated = stated_apart(&values[roles.0], &values[roles.1], band)
        .filter(|&(_, most)| at_least(band.zero_width().at(), most));
    let stated = stated.or_else(|| {
        let (traced, held) = off_its_conic(&values, face, band)?;
        roles = traced;
        Some(held)
    });
    // A plane that holds both and is not the face's is read by itself: it is
    // an ellipse's one wall, which the other then keeps to, and a spline's
    // crossings with a plane it lies in are not read.
    let coplanar = if stated.is_none() && !planar {
        common_plane(&values, at, band)
    } else {
        None
    };
    let coplanar = coplanar.map(|n| {
        let (part, against) = (&values[roles.0], &values[roles.1]);
        in_one_plane((part, against, told(roles)), n, face, band)
    });
    let shorter_first = roles;
    let lines = planar && values.iter().all(|e| e.carrier.as_line().is_some());
    // Two with a wall, out of a point that a parameter moves: no point
    // scalar comes to this.
    let moved = planar && !lines && firm == [true; 2] && met_unseen(&values, band);
    // Asked where `planar` holds, which it decides.
    let one_plane = || match decide(EdgeSideRead::Plane, Margin::of(most_off), band) {
        Ok(Sign::Zero) => Ok(()),
        Ok(Sign::Positive | Sign::Negative) => Err(Unread::NoCommonPlane.into()),
        Err(why) => Err(in_band(why)),
    };
    let by_the_wall = |(read, held): (usize, usize)| {
        let edges = [first, second];
        against_wall((edges[read], edges[held]), told((read, held)), face, band)
    };
    let whole = || -> Result<Walked<T::Value>, EdgeSideRefusal> {
        let walked = if lines {
            one_plane()?;
            two_lines(&Pair {
                part: &values[roles.0],
                against: &values[roles.1],
                n: normal,
                lift: lift_between(values.each_ref(), (normal, at), lifts)?,
                told: told(roles),
                clears: band.escalate_width().at(),
                band,
            })?
        } else if let Some((upto, most)) = stated {
            let found = together(most, band)?;
            Walked::Read { upto, found }
        } else if moved {
            one_plane()?;
            by_their_bends(&Pair {
                part: &values[roles.0],
                against: &values[roles.1],
                n: normal,
                lift: lift_between(values.each_ref(), (normal, at), lifts)?,
                told: told(roles),
                clears: band.escalate_width().at(),
                band,
            })?
        } else if let Some(read) = coplanar
            && (firm == [false; 2] || matches!(read, Ok(Walked::Read { .. })))
        {
            // A line or a circle has its wall where this comes to nothing.
            read?
        } else if planar {
            one_plane()?;
            walk(&Pair {
                part: &values[roles.0],
                against: &values[roles.1],
                n: normal,
                lift: lift_between(values.each_ref(), (normal, at), lifts)?,
                told: told(roles),
                clears: band.escalate_width().at(),
                band,
            })?
        } else {
            Walked::Spent
        };
        // Nothing was decided on the way: a wall reads the pair afresh.
        let walked = if matches!(walked, Walked::Spent) && !planar {
            let (part, against) = (&values[roles.0], &values[roles.1]);
            let on_the_face = values.each_ref().map(|edge| keeps_to(edge, face, band)) == [true; 2];
            // On one face what stands off a wall stands beside its edge, so
            // the wall tells the side, however little the two part.
            let either = [(1 - longer, longer), (longer, 1 - longer)];
            let on_wall = either
                .into_iter()
                .filter(|&(_, held)| on_the_face && walls[held])
                .find_map(|pair| {
                    let read = by_the_wall(pair).ok();
                    let read = read.filter(|walked| matches!(walked, Walked::Read { .. }));
                    read.map(|walked| (pair, walked))
                });
            if let Some((pair, walked)) = on_wall {
                roles = pair;
                walked
            } else {
                along_face::along_the_face((part, against, told(roles)), face, band)?
            }
        } else if matches!(walked, Walked::Spent) && walls != [false; 2] {
            match walls {
                [true, false] => roles = (1, 0),
                [false, true] => roles = (0, 1),
                _ => {}
            }
            by_the_wall(roles)?
        } else {
            walked
        };
        Ok(walked)
    };
    let walked = match whole() {
        // Nothing reads the pair so far. A plane that holds both has no reach
        // to keep them in, which a wall has, and about the point the edges'
        // own directions may tell.
        unread @ (Ok(Walked::Spent) | Err(EdgeSideRefusal::Unread(_))) => {
            let pair = (&values[shorter_first.0], &values[shorter_first.1]);
            let told = told(shorter_first);
            let in_plane = || {
                let n = if planar {
                    None
                } else {
                    common_plane(&values, at, band)
                }?;
                in_one_plane((pair.0, pair.1, told), n, face, band)
                    .ok()
                    .filter(|walked| matches!(walked, Walked::Read { .. }))
            };
            match in_plane() {
                Some(read) => {
                    roles = shorter_first;
                    read
                }
                None => unread?,
            }
        }
        // What lies in the band may be how far one stands over the other.
        Err(EdgeSideRefusal::InBand(why)) => {
            let pair = (&values[shorter_first.0], &values[shorter_first.1]);
            return along_face::level(pair, face, band)
                .then_some(EdgeSide::Level(why))
                .ok_or(EdgeSideRefusal::InBand(why));
        }
        walked => walked?,
    };
    let Walked::Read { upto, found } = walked else {
        return Err(Unread::Budget.into());
    };
    let (read, against) = roles;
    let part = values[read].cut(upto);
    let against = values[against].clone();
    let reach = |params| {
        #[expect(
            clippy::disallowed_methods,
            reason = "known-point: the edge's own carrier over a part of its own span"
        )]
        Reach::of_span(&part.carrier, params)
            .map(Arc::new)
            .map_err(|_| EdgeSideRefusal::from(Unread::NoRegion))
    };
    let Some(Found {
        stands,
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
    let Stood::Beside(side) = stands else {
        return Ok(EdgeSide::Over(SomeNonzero {
            point,
            against,
            band,
            side: None,
            floor,
            margin,
        }));
    };
    Ok(EdgeSide::Clear(Clear {
        side: if read == 0 { side } else { side.flip() },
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
/// and a bound from below on its distance from all of it, and the margin
/// that was decided at.
#[derive(Clone, Copy, Debug)]
struct Found<V> {
    stands: Stood,
    at: V,
    floor: V,
    margin: MarginDiag,
}

/// Where a known point stands clear of the other edge.
#[derive(Clone, Copy, Debug)]
enum Stood {
    /// To one side of it.
    Beside(NonzeroSign),
    /// Along the face's normal, to neither side.
    Over,
}

/// Whether the two are one closed edge as it leaves the point by each of its
/// ends. Every point of the one is then on the other, the far way round, so
/// each is read as its own half of the edge.
fn one_edges_ends<V: Decide>([a, b]: &[EdgeRun<V>; 2]) -> bool {
    a.from != b.from
        && a.params.0.same_value(b.params.0)
        && a.params.1.same_value(b.params.1)
        && a.carrier.same_content(&b.carrier)
}

/// Whether an enclosure leaves open how far apart the two edges start. The
/// caller has decided that they start at one point, and so that holds.
fn met_unseen<V: Decide>([a, b]: &[EdgeRun<V>; 2], band: Band) -> bool {
    let apart = (a.start() - b.start()).norm();
    let zero = band.zero_width().at::<V>();
    !at_least(zero, apart) && !at_least(apart, zero)
}

fn half<T: Real>() -> T {
    T::one() / T::integer(2)
}

/// The shares of an edge its length, its end beside another edge, and a
/// harmonic between two conics are first read at.
const STATIONS: u64 = 64;

/// The last share between `lo`, where `holds`, and `hi`, where it does
/// not, that `holds` still does at.
fn last_share((mut lo, mut hi): (u64, u64), holds: impl Fn(u64) -> bool) -> u64 {
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if holds(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// A point's foot on an edge.
#[derive(Clone, Copy, Debug)]
struct Foot<V: Real> {
    /// Its parameter, held to the edge's span.
    t: V,
    /// The edge's point there.
    at: Point3<V>,
    /// The edge's heading there.
    heading: Vec3<V>,
    /// How far along that heading the point lies from the foot: zero at a
    /// true foot inside the span.
    along: V,
    /// Whether the point is past the edge's far end, or not certainly
    /// short of it.
    past: bool,
}

/// The foot of `q` on `edge`, looked for from `near`.
fn foot_on<V: StoresFoot<Value = V>>(
    edge: &EdgeRun<V>,
    q: Point3<V>,
    near: V,
    band: Band,
) -> Foot<V> {
    let (lo, hi) = edge.params;
    let t = edge.carrier.foot_within(q, edge.params, near, band).seed();
    // A closed edge's ends are one point: the copy beside `near`.
    let t = edge.carrier.period().map_or(t, |p| p.near(t, near));
    let t = t.max(lo).min(hi);
    let (at, heading) = (edge.carrier.eval(t), edge.heading(t));
    let along = (q - at).dot(heading);
    let short = match edge.from {
        SpanEnd::Start => at_least(hi, t) && !at_least(t, hi),
        SpanEnd::Stop => at_least(t, lo) && !at_least(lo, t),
    };
    Foot {
        t,
        at,
        heading,
        along,
        past: !short && !at_least(-along, V::zero()),
    }
}

/// **Two edges leaving 60° or more apart, shown clear of the point.** Over a
/// run of `s` metres, under a half turn at its greatest curvature `κ`, an
/// edge's chords from the point lie within `κs/2` of its tangent there, an
/// angle, and the chord to its end is at least a circle's of that curvature,
/// so `s·(1 − (κs)²/24)` long. So where the tangents stand `θ` apart and
/// `x = (κ + κ′)s/2`, the end of each run stands at least `s·sin(θ − x)` off
/// the other's run, or `s` where `θ − x` is past a right angle, less
/// `(κs)²/24` of that. A run is a radius long at the most, or half as long
/// again, whichever shows more: square to a line that is a circle's radius,
/// to a hundredth. It is halved until that is decided past the band: each
/// edge from its whole length, and where that does not do, from where the
/// longer is no longer than twice the shorter. A closed edge's whole chord is
/// nothing, and halved with it a short edge is cut for no reason of its own.
/// Neither edge is read past its run, where it may come back.
fn apart<V: Decide>(edges: &[EdgeRun<V>; 2], band: Band) -> Result<EdgeSide<V>, EdgeSideRefusal> {
    let chord_to = |edge: &EdgeRun<V>, share: u64| {
        let end = edge.param(share);
        let chord = (edge.carrier.eval(end) - edge.start()).norm();
        let bend = bend_over(&edge.carrier, edge.cut(share).params);
        (chord, bend)
    };
    let [a, b] = edges.each_ref().map(|e| e.heading(e.outward().0));
    let cosine = a.dot(b);
    let sine = a.cross(b).norm();
    let past = band.escalate_width().at::<V>();
    let mut most = None;
    let mut halve = |whole: [u64; 2]| {
        for halving in 0..HALVINGS {
            let [(a, bend), (b, other)] =
                [0, 1].map(|k| chord_to(&edges[k], (whole[k] >> halving).max(1)));
            for radii in [V::one(), V::one() + half()] {
                // `min(chord, radii/bend)`, with no quotient by a zero bend.
                let short = |chord: V, bend: V| radii * chord / radii.max(bend * chord);
                let run = short(a, bend).min(short(b, other));
                let x = (bend + other) * run * half();
                let square = at_least(V::zero(), cosine * x.cos() + sine * x.sin());
                let clear = if square {
                    run
                } else {
                    run * (sine * x.cos() - cosine * x.sin())
                };
                let bent = (bend.max(other) * run).powi(2) / V::integer(24);
                let clear = clear - clear * bent;
                if !geom_core::is_finite_length(clear) {
                    continue;
                }
                if most.is_none_or(|most| at_least(clear, most)) {
                    most = Some(clear);
                }
            }
            if most.is_some_and(|most| at_least(most, past)) {
                return true;
            }
        }
        false
    };
    if !halve([SHARES; 2]) {
        let [first, second] = edges.each_ref().map(EdgeRun::length);
        let twice = V::integer(2) * first.min(second);
        halve(edges.each_ref().map(|edge| {
            let mut share = SHARES;
            while share > STATIONS && !at_least(twice, edge.cut(share).length()) {
                share /= 2;
            }
            share
        }));
    }
    let most = most.ok_or(Unread::NoRun)?;
    match decide(EdgeSideRead::Apart, Margin::of(most), band).map_err(in_band)? {
        Sign::Positive => Ok(EdgeSide::Apart),
        Sign::Zero | Sign::Negative => Err(Unread::NoRun.into()),
    }
}

/// **How a face's normal turns from the point**, on the value channel.
struct Normals<V: Real> {
    surface: Surface<V>,
    /// The face's unit normal at the point, as the caller tells it.
    normal: Vec3<V>,
    /// Whether that is along the carrier's own.
    along: bool,
    /// Metres of a spline face its normal turns by at most a radian over,
    /// from the point, and the most of it that was read over.
    arm: Option<V>,
}

impl<V: Real> Normals<V> {
    /// Whether the face has one normal.
    fn flat(&self) -> bool {
        matches!(self.surface, Surface::Plane { .. })
    }
}

impl<V: Decide<Value = V>> Normals<V> {
    /// `None` where the normal told is not the carrier's either way, or a
    /// spline's bend is not bounded over `reach`.
    fn of<T: crate::ScalarLanes<Value = V>>(
        face: FaceAt<'_, T>,
        at: Point3<V>,
        reach: V,
    ) -> Option<Self> {
        let surface = Surface::clone(&face.surface.value_view());
        let normal = face.normal.map(Real::without_tangent).normalize();
        if let Some(chart) = surface.spline_chart() {
            let arm = T::chart_arm(chart, at, reach).ok()?;
            return Some(Self {
                normal,
                along: true,
                arm: Some(arm),
                surface,
            });
        }
        let own = implicit_outward_normal(&surface, crate::FaceSense::ALONG, at)
            .vec()
            .dot(normal);
        let along = at_least(own, half());
        (along || at_least(-own, half())).then_some(Self {
            surface,
            normal,
            along,
            arm: None,
        })
    }

    /// The face's normal at `q`, a point of it on an edge `length` long.
    fn at(&self, q: Point3<V>, length: V) -> Option<Vec3<V>> {
        let there = self.over(q, V::zero(), V::integer(2) * length)?;
        Some(there.normal)
    }

    /// **The least sine a plane shows a gap along the face by**, signed, at
    /// the feet of `part`'s points over `run`; zero where it is not shown to
    /// keep one sign. `sine` gives it at one of those points, and the foot
    /// there. The plane holds both edges' headings, so the sine moves with
    /// the face's normal alone: it is read at the middle of each of
    /// [`STATIONS`] pieces, less what the face turns over that piece. Over
    /// the whole run the face may turn by more than the sine, and add to it.
    fn least_lean(
        &self,
        (near, far): (V, V),
        part: &EdgeRun<V>,
        sine: impl Fn(V) -> Option<(V, Point3<V>)>,
    ) -> V {
        let shown = |k| {
            let [a, b] = [k, k + 1].map(|k| V::station(near, far, k, STATIONS));
            let (sine, foot) = sine(geom::mid_param(a, b))?;
            // A foot moves no farther than twice what its own point does.
            let ell = V::integer(2) * half_length(&part.carrier, ascending((a, b)));
            let run = V::integer(4) * half_length(&part.carrier, ascending((near, b)));
            let left = sine.abs() - self.over(foot, ell, run)?.turn;
            Some((at_least(sine, V::zero()), left))
        };
        let Some((positive, mut least)) = shown(0) else {
            return V::zero();
        };
        for k in 1..STATIONS {
            match shown(k) {
                Some((sign, left)) if sign == positive => least = least.min(left),
                _ => return V::zero(),
            }
        }
        let least = least.max(V::zero());
        if positive { least } else { -least }
    }

    /// How far `q`, of an edge `length` long, stands to the left of its
    /// `foot` on another, along the face there.
    fn beside(&self, q: Point3<V>, foot: &Foot<V>, length: V) -> Option<V> {
        let there = self.at(foot.at, length)?;
        Some((q - foot.at).dot(there.cross(foot.heading)))
    }

    /// The face about `q`, a point of it `run` metres along it from the
    /// common point at the farthest, within `ell` of `q`.
    fn over(&self, q: Point3<V>, ell: V, run: V) -> Option<Turning<V>> {
        if let Some(arm) = self.arm {
            // Over the arm the normal turns by at most a radian, so a chord
            // is no shorter than half the way along the face, and leaves
            // the tangent plane as if the face turned at a quarter of it.
            return at_least(arm, run).then(|| Turning {
                normal: self.normal,
                turn: run / arm,
                radius: Some(arm / V::integer(4)),
            });
        }
        // The least distance over which a level set of the carrier turns
        // by a radian, at `q`.
        let radius = match &self.surface {
            Surface::Plane { .. } => {
                return Some(Turning {
                    normal: self.normal,
                    turn: V::zero(),
                    radius: None,
                });
            }
            Surface::Sphere { frame, .. } => (q - frame.origin()).norm(),
            Surface::Cylinder { frame, .. } | Surface::Cone { frame, .. } => off_axis(frame, q),
            Surface::Torus { frame, ring } => {
                let rho = off_axis(frame, q);
                let up = (q - frame.origin()).dot(frame.axis_unit().get());
                let tube = ((rho - ring.major_radius()).powi(2) + up.powi(2)).sqrt();
                tube.min(rho)
            }
            Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => return None,
        };
        let left = radius - ell;
        // No quotient unless the ball holds no centre of the turning.
        if !at_least(left, half::<V>() * radius) {
            return None;
        }
        let own = implicit_outward_normal(&self.surface, crate::FaceSense::ALONG, q).vec();
        Some(Turning {
            normal: if self.along { own } else { -own },
            turn: ell / left,
            radius: Some(left),
        })
    }
}

/// What a face does within some distance of a point of it
/// ([`Normals::over`]).
struct Turning<V: Real> {
    /// Its normal at the point.
    normal: Vec3<V>,
    /// The most its normal differs from that by, a unit vector's chord.
    turn: V,
    /// The least radius it turns at: a point of the face `g` from another
    /// is within `g²/2ρ` of the tangent plane there. `None` on a plane.
    radius: Option<V>,
}

/// How far `q` is from the frame's axis.
fn off_axis<V: Real>(frame: &geom::Frame<V>, q: Point3<V>) -> V {
    (q - frame.origin()).cross(frame.axis_unit().get()).norm()
}

/// **An edge read against the wall of a line or a circle**, on the value
/// channel, up to where the first of the two ends.
struct Walled<'a, V: Real> {
    part: &'a EdgeRun<V>,
    against: &'a EdgeRun<V>,
    wall: &'a Surface<V>,
    normals: Normals<V>,
    band: Band,
}

impl<V: StoresFoot<Value = V>> Walled<'_, V> {
    /// The foot of `q` on the other edge, its parameter on the copy about
    /// the middle of that edge.
    fn foot(&self, q: Point3<V>) -> Foot<V> {
        let (a, b) = self.against.params;
        foot_on(self.against, q, geom::mid_param(a, b), self.band)
    }

    /// The sine the wall meets the face at, at the `foot` of the point `q`
    /// of the edge read, with the face's normal there: the wall's normal,
    /// the same at the two, along the
    /// face's direction square to the other edge, positive where the
    /// wall's positive side is on that edge's left.
    fn sine(&self, q: Point3<V>, foot: &Foot<V>, normal: Vec3<V>) -> Option<V> {
        let (_, _, up) = distance(self.wall, q)?;
        Some(up.dot(normal.cross(foot.heading)))
    }

    /// **Whether the edge read runs beside the other up to `t`**: within a
    /// right angle of it all the way, so its feet only move out. With
    /// `sided`, the sign the sine has at the point, a point off the wall is
    /// also shown to stand on that side of its foot all the way
    /// ([`Self::square`]).
    fn beside_to(&self, t: V, sided: Option<NonzeroSign>, budget: usize) -> Result<(), Unread> {
        let (near, _) = self.part.outward();
        let two = V::integer(2);
        let round = bend_over(&self.against.carrier, self.against.params);
        let piece = |(a, b): (V, V)| {
            let mid = geom::mid_param(a, b);
            let q = self.part.carrier.eval(mid);
            let ell = half_length(&self.part.carrier, ascending((a, b)));
            let foot = self.foot(q);
            let ahead = self.part.heading(mid).dot(foot.heading);
            // At the middle itself: no halving mends it.
            if !at_least(ahead, V::zero()) {
                return Step::Stop(Unread::ComesBack);
            }
            // While the point keeps to the foot's neighbourhood the foot
            // moves at most twice as fast as it does, and the foot's heading
            // as fast as that times the bend. Outside it the foot may jump.
            let kept = at_least(half(), round * ((q - foot.at).norm() + ell));
            let bend = bend_over(&self.part.carrier, ascending((a, b)));
            let runs_out = kept && at_least(ahead, ell * (bend + two * round));
            let square = match sided {
                None => Ok(true),
                Some(sided) => self.square(sided, (near, b), (q, &foot), ell, two * round),
            };
            match square {
                Err(why) => Step::Stop(why),
                Ok(true) if runs_out => Step::Settled,
                Ok(_) => Step::Halve([(a, mid), (mid, b)]),
            }
        };
        match bisect_within([(near, t)], &mut Budget::new(budget), piece) {
            Ok(None) => Ok(()),
            Ok(Some(why)) => Err(why),
            Err(_) => Err(Unread::Budget),
        }
    }

    /// **The most the `run` stands off the other edge**, whatever its kind:
    /// of the points that stand off the wall the other way of `side`, where
    /// one is given. Over every piece where each is proved at most the
    /// band's zero, else at the first middle found past it, as
    /// [`most_off_both`].
    ///
    /// Within `ℓ` of a point `g` from its foot, the two running at `ψ` there
    /// and bending by `κ₁` and `κ₂`, the two edges walked alongside part by
    /// at most `g + ℓ·sin ψ + (κ₁ + κ₂)·ℓ²/2`: no other point of the edge
    /// need be known to be a foot.
    fn most_off(&self, run: (V, V), side: Option<NonzeroSign>) -> Result<V, Unwalled> {
        let zero = self.band.zero_width().at::<V>();
        let round = bend_over(&self.against.carrier, self.against.params);
        let mut most = V::zero();
        let piece = |(a, b): (V, V)| {
            let mid = geom::mid_param(a, b);
            let q = self.part.carrier.eval(mid);
            let ell = half_length(&self.part.carrier, (a, b));
            let (foot, heading) = (self.foot(q), self.part.heading(mid));
            let bend = bend_over(&self.part.carrier, (a, b));
            let gap = (q - foot.at).norm();
            let Some((off, _, up)) = distance(self.wall, q) else {
                return Step::Stop(Err(DepartureRefusal::Unread));
            };
            // Whether a stretch this far off the wall is all on `side`.
            let clear = |range| {
                side.is_some_and(|side| at_least(V::zero(), -off_the_other_way(side, range)))
            };
            if !at_least(zero, gap) && !clear((off, off)) {
                return Step::Stop(Ok(gap));
            }
            // An ellipse's wall is a plane, which adds no bend of its own.
            let slope = heading.dot(up).abs();
            if clear(signed_range(off, slope, ell, Some(bend))) {
                return Step::Settled;
            }
            let sine = heading.cross(foot.heading).norm();
            let reaches = gap + ell * sine + (bend + round) * ell.powi(2) * half();
            if at_least(zero, reaches) {
                most = most.max(reaches);
                Step::Settled
            } else {
                Step::Halve([(a, mid), (mid, b)])
            }
        };
        match bisect([ascending(run)], piece) {
            Ok(None) => Ok(most),
            Ok(Some(stopped)) => stopped,
            Err(_) => Err(DepartureRefusal::Unproved),
        }
    }

    /// **Whether a point off the wall is shown to stand on the side of its
    /// foot that the wall's side is**, within `ell` of `q`, a point of the
    /// edge read over `run` from the common point, the other edge's heading
    /// turning by at most `turning` a metre. Two tests at the foot, over all
    /// the feet of the piece:
    ///
    /// - the wall meets the face there at a sine of ½ or more;
    /// - the point is no farther from its foot than the least radius `ρ` the
    ///   face turns at. A gap `g` leaves the face's tangent plane at the
    ///   foot by at most `g²/2ρ`, so its part along that plane is at least
    ///   `g·√(1 − g²/4ρ²)`. The wall's normal and the gap are both square to
    ///   the edge's heading, so to stand off the wall one way and beside the
    ///   edge the other the first would have to outweigh the second by
    ///   `tan 30°`, which takes `g ≥ ρ`.
    fn square(
        &self,
        sided: NonzeroSign,
        run: (V, V),
        (q, foot): (Point3<V>, &Foot<V>),
        ell: V,
        turning: V,
    ) -> Result<bool, Unread> {
        // A foot has moved at most twice as far as its point.
        let two = V::integer(2);
        let run = V::integer(4) * half_length(&self.part.carrier, ascending(run));
        let gap = (q - foot.at).norm();
        let within = |radius: Option<V>, gap| radius.is_none_or(|radius| at_least(radius, gap));
        // At the middle itself: no halving mends it.
        let here = self
            .normals
            .over(foot.at, V::zero(), run)
            .ok_or(Unread::Wall)?;
        let sine = self.sine(q, foot, here.normal).ok_or(Unread::Wall)? * sided.unit::<V>();
        if !at_least(sine - here.turn, half()) || !within(here.radius, gap) {
            return Err(Unread::Wall);
        }
        let Some(about) = self.normals.over(foot.at, two * ell, run) else {
            return Ok(false);
        };
        let (off, _, _) = distance(self.wall, q).ok_or(Unread::Wall)?;
        let medial = reach(self.wall).ok_or(Unread::Wall)?;
        // What the sine can lose within the piece: by the wall's turn, the
        // heading's and the face's. The middle alone says nothing of the
        // piece's ends, and nothing else asks for a piece to be halved until
        // it does.
        let wall = piece_curl(medial, V::zero(), off, ell, |gap| at_least(gap, ell));
        Ok(within(about.radius, gap + ell)
            && wall
                .is_some_and(|wall| at_least(sine - about.turn - ell * (wall + turning), half())))
    }
}

/// The parameters of a run, ascending.
fn ascending<V: Decide>((a, b): (V, V)) -> (V, V) {
    (a.min(b), a.max(b))
}

/// The share of `part` its points' feet on `against` reach that edge's end
/// at, its whole where they do not. The edge is followed from station to
/// station; what shows none of it past that end is
/// [`Walled::beside_to`], which proves the feet only move out.
fn beside<V: StoresFoot<Value = V>>(part: &EdgeRun<V>, against: &EdgeRun<V>, band: Band) -> u64 {
    let foot = |share, near| foot_on(against, part.carrier.eval(part.param(share)), near, band);
    let mut near = against.outward().0;
    let step = SHARES / STATIONS;
    for k in 1..=STATIONS {
        let there = foot(k * step, near);
        if there.past {
            return last_share(((k - 1) * step, k * step), |share| !foot(share, near).past);
        }
        near = there.t;
    }
    SHARES
}

/// Whether a line or a conic is shown to keep to the face's own carrier,
/// within a sixty-fourth of the band's zero: what two such edges stand apart
/// along the face's normal, beyond the face's own turning, shows on no wall.
fn keeps_to<T: crate::ScalarLanes>(
    edge: &EdgeRun<T::Value>,
    face: FaceAt<'_, T>,
    band: Band,
) -> bool {
    let sliver = band.zero_width().at::<T::Value>() / T::Value::integer(64);
    let surface = face.surface.value_view();
    if edge.carrier.as_line().is_some() {
        // A quadric's form is a parabola along a line, no farther from zero
        // between three even stations than 5/4 the most it is at them.
        let quadric = matches!(
            face.surface,
            Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::Cone { .. }
                | Surface::Sphere { .. }
        );
        let (a, b) = edge.params;
        let stations = [a, geom::mid_param(a, b), b];
        return quadric
            && stations.into_iter().all(|t| {
                distance(&surface, edge.carrier.eval(t))
                    .is_some_and(|(off, _, _)| at_least(sliver, off.abs()))
            });
    }
    let span = Span::new(&edge.carrier, edge.params);
    crate::curve_face::pose::conic_quadric_most(&span, &surface)
        .is_some_and(|most| at_least(sliver, most))
}

/// **The edge `part` against the walls of `against`** ([`walls`]): its
/// departure from the one squarer to the face, whose crossings with it are
/// found, over the part up to where the first of the two ends. For two edges
/// that keep to the face ([`keeps_to`]): what stands off a wall is beside its
/// edge only there.
fn against_wall<T: crate::ScalarLanes>(
    (part, against): (&EdgeRun<T>, &EdgeRun<T>),
    told: NonzeroSign,
    face: FaceAt<'_, T>,
    band: Band,
) -> Result<Walked<T::Value>, EdgeSideRefusal> {
    let at = against.start();
    let (own, across) = walls(&against.carrier, face.normal, at, band).ok_or(Unread::Wall)?;
    by_wall((part, against, told), (&own, across.as_ref()), face, band)?
        .ok_or(Unread::Budget.into())
}

/// The unit normal of a plane one of two edges lies in and the other keeps
/// to within the band's zero, if one does: a conic's own, or a spline's by
/// the station farthest off its tangent.
fn common_plane<V: Decide>(edges: &[EdgeRun<V>; 2], at: Point3<V>, band: Band) -> Option<Vec3<V>> {
    let normal = |edge: &EdgeRun<V>| {
        if edge.carrier.as_line().is_some() {
            return None;
        }
        let (near, far) = edge.outward();
        if edge.carrier.conic().is_some() {
            return Some(edge.carrier.deriv(near).cross(edge.carrier.deriv2(near)));
        }
        let heading = edge.heading(near);
        (1..=STATIONS)
            .map(|k| edge.carrier.eval(V::station(near, far, k, STATIONS)) - edge.start())
            .map(|chord| heading.cross(chord))
            .reduce(|a, b| if at_least(b.norm(), a.norm()) { b } else { a })
    };
    let zero = band.zero_width().at::<V>();
    edges.iter().filter_map(normal).find_map(|n| {
        let n = n.normalize();
        let keeps = |edge| off_plane(edge, n, at).is_ok_and(|off| at_least(zero, off));
        edges.iter().all(keeps).then_some(n)
    })
}

/// **Two edges in one plane other than the face's**, `n` its unit normal:
/// read by the walk ([`walk`]) about `n`, which holds the whole of the
/// distance between them. Along the face a gap in that plane shows by the
/// sine the plane leans off the face's normal at ([`Normals::least_lean`]), so a
/// side is read at a point far enough out to show there past the band. With
/// no lean the two part along the face's normal, to neither side
/// ([`Stood::Over`]), where the point that first stands clear
/// ([`first_past`]) stands over its foot.
fn in_one_plane<T: crate::ScalarLanes>(
    (part, against, told): (&EdgeRun<T::Value>, &EdgeRun<T::Value>, NonzeroSign),
    n: Vec3<T::Value>,
    face: FaceAt<'_, T>,
    band: Band,
) -> Result<Walked<T::Value>, EdgeSideRefusal> {
    let start = against.start();
    let lifts = [off_plane(part, n, start)?, off_plane(against, n, start)?];
    match decide(
        EdgeSideRead::Plane,
        Margin::of(lifts[0].max(lifts[1])),
        band,
    )
    .map_err(in_band)?
    {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => return Err(Unread::NoCommonPlane.into()),
    }
    let lift = lift_between([part, against], (n, start), lifts)?;
    let length = T::Value::integer(2) * half_length(&part.carrier, part.params);
    let normals = Normals::of(face, start, length).ok_or(Unread::Wall)?;
    let past = band.escalate_width().at::<T::Value>();
    let near = part.outward().0;
    let pair = |clears| Pair {
        part,
        against,
        n,
        lift,
        told,
        clears,
        band,
    };
    // Half the lean at the point, which the face may turn through the rest
    // of. Nothing stands farther off than the part is long.
    let lean = normals.normal.dot(n);
    let least = lean.abs() * half();
    if at_least(least * length, past)
        && let Ok(Walked::Read {
            upto,
            found: Some(found),
        }) = walk(&pair(past / least))
        && let Stood::Beside(side) = found.stands
        && let shown = normals.least_lean((near, found.at), part, |t| {
            let middle = geom::mid_param(against.params.0, against.params.1);
            let foot = foot_on(against, part.carrier.eval(t), middle, band);
            Some((normals.at(foot.at, length)?.dot(n), foot.at))
        })
        && at_least(found.floor * shown.abs(), past)
    {
        let beside = side.unit::<T::Value>() * found.floor * shown;
        let (side, margin) = stands_clear(beside, told, band)?;
        return Ok(Walked::Read {
            upto,
            found: Some(Found {
                stands: Stood::Beside(side),
                margin,
                ..found
            }),
        });
    }
    let Walked::Read { upto, found } = walk(&pair(past))? else {
        return Ok(Walked::Spent);
    };
    let Some(found) = found else {
        return Ok(Walked::Read { upto, found });
    };
    let off_at = |t| {
        let q = part.carrier.eval(t);
        let foot = foot_on(against, q, against.outward().0, band);
        (
            q,
            foot,
            (q - foot.at).dot(n.cross(foot.heading).normalize()),
        )
    };
    let at = first_past((near, found.at), |t| Some(off_at(t).2), band);
    let (q, foot, off) = off_at(at);
    let (_, margin) = stands_clear(off, told, band)?;
    let beside = normals.beside(q, &foot, length).ok_or(Unread::Wall)?;
    over(beside, band)?;
    over_to_the_end(&normals, lean, part, |t| Some(off_at(t).2), band)?;
    Ok(Walked::Read {
        upto,
        found: Some(Found {
            stands: Stood::Over,
            at,
            floor: off.abs() - foot.along.abs(),
            margin,
        }),
    })
}

/// A known point that stands `beside` its foot along the face, decided
/// Zero.
fn over<V: Decide>(beside: V, band: Band) -> Result<(), EdgeSideRefusal> {
    match decide(EdgeSideRead::Over, Margin::of(beside), band).map_err(in_band)? {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(Unread::Wall.into()),
    }
}

/// **On a plane face an edge over another is over it as far as it runs**:
/// the gap `off` shows along the face by the one sine `lean` everywhere, so
/// it is decided Zero where the gap is widest, over all of `part`. A gap that
/// shows there in the band is neither over the edge nor beside it.
///
/// On any other face that says nothing: the face turns, and the reading is
/// of where the two first stand clear ([`first_past`]).
fn over_to_the_end<V: Decide>(
    normals: &Normals<V>,
    lean: V,
    part: &EdgeRun<V>,
    off: impl Fn(V) -> Option<V>,
    band: Band,
) -> Result<(), EdgeSideRefusal> {
    if !normals.flat() {
        return Ok(());
    }
    let (near, far) = part.outward();
    let end = |k| V::station(near, far, k, STATIONS);
    let mut widest = V::zero();
    for k in 0..STATIONS {
        let (a, b) = (end(k), end(k + 1));
        let mid = off(geom::mid_param(a, b)).ok_or(Unread::Wall)?;
        // A point is no farther off than its distance from another adds.
        widest = widest.max(mid.abs() + half_length(&part.carrier, ascending((a, b))));
    }
    over(widest * lean, band)
}

/// **About where an edge first stands clear**: the known point `at` drawn in
/// toward `start` by half, while it is still a sixteenth past the band by
/// `off`, so that what is found is decided. Whether a point stands over its
/// foot or beside it is asked here and no farther out: the face goes on
/// turning, so a gap that opens along its normal comes to lie beside the
/// edge as well.
fn first_past<V: Decide>((start, mut at): (V, V), off: impl Fn(V) -> Option<V>, band: Band) -> V {
    let past = band.escalate_width().at::<V>();
    let past = past + past / V::integer(16);
    for _ in 0..HALVINGS {
        let nearer = geom::mid_param(start, at);
        if !off(nearer).is_some_and(|off| at_least(off.abs(), past)) {
            break;
        }
        at = nearer;
    }
    at
}

/// A wall's reading that came to nothing, as the edge's.
fn unread(why: Unwalled) -> EdgeSideRefusal {
    match why {
        DepartureRefusal::InBand(why) => in_band(why),
        DepartureRefusal::Unproved => Unread::Budget.into(),
        DepartureRefusal::Cross(why) => Unread::Crossings(why).into(),
        DepartureRefusal::Unread => Unread::Wall.into(),
    }
}

/// The edge against one wall of the other, `across` the one square to it:
/// the share of it read, and the known point, none where the whole part is
/// Zero. `None` where it keeps to the wall and not to the edge.
fn by_wall<T: crate::ScalarLanes>(
    (part, against, told): (&EdgeRun<T>, &EdgeRun<T>, NonzeroSign),
    (surface, across): (&Surface<T>, Option<&Surface<T>>),
    face: FaceAt<'_, T>,
    band: Band,
) -> Result<Option<Walked<T::Value>>, EdgeSideRefusal> {
    let values = surface.value_view();
    let across = across.map(Surface::value_view);
    let (whole, against) = (part.value(), against.value());
    let upto = beside(&whole, &against, band);
    let on = whole.cut(upto);
    let length = T::Value::integer(2) * half_length(&on.carrier, on.params);
    let read = Walled {
        part: &on,
        against: &against,
        wall: &values,
        normals: Normals::of(face, against.start(), length).ok_or(Unread::Wall)?,
        band,
    };
    // The side of the edge that the wall's positive side is on.
    let sine = read
        .sine(on.start(), &read.foot(on.start()), read.normals.normal)
        .ok_or(Unread::Wall)?;
    let sided = if at_least(sine, half()) {
        NonzeroSign::Positive
    } else if at_least(-sine, half()) {
        NonzeroSign::Negative
    } else {
        return Err(Unread::Wall.into());
    };
    let (near, far) = on.outward();
    let from_edge = |run, side| match &across {
        Some(across) => most_off_both([&values, across], &on.carrier, run, side, band),
        None => read.most_off(run, side),
    };
    // The whole part beside the edge first: the crossings are read against
    // the whole carrier, and refuse where it leaves the wall past the part.
    let all = from_edge(on.params, None);
    if let Ok(most) = all
        && at_least(band.zero_width().at(), most)
    {
        // The part is cut where a station of it is past the other's end, and
        // stations are points: this shows it goes no further between two.
        read.beside_to(far, None, PIECE_BUDGET)?;
        let found = together(most, band)?;
        return Ok(Some(Walked::Read { upto, found }));
    }
    let cut = part.cut(upto);
    let span = Span::new(&cut.carrier, cut.params);
    let found = departed(LEAVES, &span, cut.from, surface, band).map_err(unread)?;
    let Departed::Off { at, start, .. } = found else {
        return Ok(None);
    };
    let off = |t| distance(&values, on.carrier.eval(t)).map(|(off, _, _)| off);
    // The stretch from `start` stands on one side throughout, so any point
    // of it past the band is known: the first, halving, the wall is square
    // up to. `start` may be past the band itself, so the halvings are
    // counted. A nearer point is proved with less, so a farther one is not
    // given the whole budget unless none nearer tells.
    let clears = band.escalate_width().at::<T::Value>();
    let past = |t| off(t).is_some_and(|off| at_least(off.abs(), clears));
    let known = |budget| {
        let (mut at, mut halvings) = (at, 0);
        loop {
            match read.beside_to(at, Some(sided), budget) {
                Ok(()) => return Ok(at),
                Err(why) if halvings >= HALVINGS => return Err(why),
                Err(why) => {
                    at = geom::mid_param(start, at);
                    halvings += 1;
                    if !past(at) {
                        return Err(why);
                    }
                }
            }
        }
    };
    let at = known(FIRST_PIECES).or_else(|_| known(PIECE_BUDGET))?;
    let off = off(at).ok_or(Unread::Wall)?;
    // The first edge named is on the wall's side `told` turned by the side of
    // the edge that the wall's positive side is on.
    let turned = |side: NonzeroSign| match sided {
        NonzeroSign::Positive => side,
        NonzeroSign::Negative => side.flip(),
    };
    let (above, margin) = stands_clear(off, turned(told), band)?;
    // What stands off the edge the other way before the stretch.
    if !start.same_value(near) {
        let run = ascending((near, start));
        one_sided(from_edge(run, Some(above)).map_err(unread)?, band)?;
    }
    Ok(Some(Walked::Read {
        upto,
        found: Some(Found {
            stands: Stood::Beside(turned(above)),
            at,
            floor: off.abs(),
            margin,
        }),
    }))
}

/// The side a known point stands `off` on, decided. What is logged is the
/// side of the first edge named: it turns over with `told`, so it is one
/// sign whichever of the two is read.
fn stands_clear<V: Decide>(
    off: V,
    told: NonzeroSign,
    band: Band,
) -> Result<(NonzeroSign, MarginDiag), EdgeSideRefusal> {
    let margin = Margin::of(off * told.unit::<V>());
    let stood = decide_reported(EdgeSideRead::StandsClear, margin, band).map_err(in_band)?;
    let side = match stood.sign {
        Sign::Positive => told,
        Sign::Negative => told.flip(),
        Sign::Zero => return Err(Unread::BothWays.into()),
    };
    Ok((side, stood.margin))
}

/// No point of the part stands off its side's other way by more than
/// `most`, decided Zero.
fn one_sided<V: Decide>(most: V, band: Band) -> Result<(), EdgeSideRefusal> {
    match decide(EdgeSideRead::OneSided, Margin::of(-most), band).map_err(in_band)? {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(Unread::BothWays.into()),
    }
}

/// Every point of the part is within `most` of what it is read against,
/// decided Zero.
fn together<V: Decide>(most: V, band: Band) -> Result<Option<Found<V>>, EdgeSideRefusal> {
    match decide(EdgeSideRead::Together, Margin::of(most), band).map_err(in_band)? {
        Sign::Zero => Ok(None),
        Sign::Positive | Sign::Negative => Err(Unread::BothWays.into()),
    }
}

/// The most a point of the edge stands off the plane through `at` square to
/// the unit `n`. A line's and a conic's is measured from `at`, a conic's by
/// the harmonic it leaves its start by ([`stated_apart`]): measured from the
/// origin, an enclosed normal would blur it by the point's coordinates. The
/// lesser of that and of what the edge's cover holds, which is any other's.
fn off_plane<V: Decide>(edge: &EdgeRun<V>, n: Vec3<V>, at: Point3<V>) -> Result<V, Unread> {
    let along = |v: Vec3<V>| v.dot(n).abs();
    let start = along(edge.start() - at);
    let (near, far) = edge.outward();
    if edge.carrier.as_line().is_some() {
        return Ok(start.max(along(edge.carrier.eval(far) - at)));
    }
    let (lo, hi) = edge
        .carrier
        .cover_over(ParamWindow::new(edge.params.0, edge.params.1))
        .map_err(|_| Unread::NoRegion)?
        .range_along(at, n);
    let held = lo.abs().max(hi.abs());
    if edge.carrier.conic().is_none() {
        return Ok(held);
    }
    let turn = (far - near).abs();
    let (rate, bend) = (edge.carrier.deriv(near), edge.carrier.deriv2(near));
    let sagitta = (turn.powi(2) * half()).min(V::integer(2));
    Ok(held.min(start + along(rate) * turn.min(V::one()) + along(bend) * sagitta))
}

/// The most a point of one edge stands over a point of the other along `n`,
/// off the plane through `at` by no more than `off` each: two that stand off
/// a plane alike are not both heights apart.
fn lift_between<V: Decide>(
    edges: [&EdgeRun<V>; 2],
    (n, at): (Vec3<V>, Point3<V>),
    off: [V; 2],
) -> Result<V, Unread> {
    let heights = |edge: &EdgeRun<V>| {
        let (near, far) = edge.outward();
        if edge.carrier.as_line().is_some() {
            let [a, b] = [near, far].map(|t| (edge.carrier.eval(t) - at).dot(n));
            return Ok((a.min(b), a.max(b)));
        }
        edge.carrier
            .cover_over(ParamWindow::new(edge.params.0, edge.params.1))
            .map_err(|_| Unread::NoRegion)
            .map(|cover| cover.range_along(at, n))
    };
    let [a, b] = [heights(edges[0])?, heights(edges[1])?];
    let apart = (a.1 - b.0).abs().max((b.1 - a.0).abs());
    Ok(apart.min(off[0] + off[1]))
}

/// **How far the part can stand from an edge stated as it is, by their
/// data.** Two conics' points at `s` radians out are
/// `P₀ + sin s·P₀′ + (1 − cos s)·P₀″`, `P₀′` as the edge leaves, so they
/// part by a harmonic in `s`, read at stations and moving between them by
/// at most the gaps of the `P₀′` and the `P₀″`. Two others stated by one
/// content and left from one parameter the same way do not part. Points
/// at one parameter are compared, so the share read ends where the other
/// edge's parameters do. `None` for any other pair.
///
/// Each edge is read from the common point where an enclosure does not show
/// how far apart they start ([`met_unseen`]).
fn stated_apart<V: Decide>(
    part: &EdgeRun<V>,
    against: &EdgeRun<V>,
    band: Band,
) -> Option<(u64, V)> {
    let runs = |e: &EdgeRun<V>| e.params.1 - e.params.0;
    let upto = if at_least(runs(against), runs(part)) {
        SHARES
    } else {
        last_share((0, SHARES), |share| {
            let turn = (part.param(share) - part.outward().0).abs();
            at_least(runs(against), turn)
        })
    };
    let part = &part.cut(upto);
    let (ta, tb) = (part.outward().0, against.outward().0);
    if part.carrier.conic().is_some() && against.carrier.conic().is_some() {
        let away = |e: &EdgeRun<V>, t| match e.from {
            SpanEnd::Start => e.carrier.deriv(t),
            SpanEnd::Stop => -e.carrier.deriv(t),
        };
        let ends = if met_unseen(&[part.clone(), against.clone()], band) {
            Vec3::new(V::zero(), V::zero(), V::zero())
        } else {
            part.start() - against.start()
        };
        let rates = away(part, ta) - away(against, tb);
        let bends = part.carrier.deriv2(ta) - against.carrier.deriv2(tb);
        let turn = (part.params.1 - part.params.0).abs();
        let at = |k| {
            let s = V::station(V::zero(), turn, k, STATIONS);
            (ends + rates * s.sin() + bends * (V::one() - s.cos())).norm()
        };
        let most = (0..=STATIONS).map(at).fold(V::zero(), V::max);
        // Stations are points: between two the harmonic moves this much.
        let between = turn / V::integer(2 * STATIONS as i32);
        return Some((upto, most + between * (rates.norm() + bends.norm())));
    }
    let one = part.from == against.from
        && ta.same_value(tb)
        && part.carrier.same_content(&against.carrier);
    one.then(|| (upto, V::zero()))
}

/// [`off_its_conic`]'s answer: which edge is read and which it is read
/// against, and the share of the first beside the other with the most it
/// stands off.
type AlongConic<V> = ((usize, usize), (u64, V));

/// **A spline that runs along a conic**: the pair to read, the spline
/// first, and the share of it beside the conic with the most it stands off
/// ([`off_conic`]). `None` for any other pair, and where that is past the
/// band's zero or the spline is not shown to run on along the conic
/// ([`Walled::beside_to`]).
fn off_its_conic<T: crate::ScalarLanes>(
    edges: &[EdgeRun<T::Value>; 2],
    face: FaceAt<'_, T>,
    band: Band,
) -> Option<AlongConic<T::Value>> {
    let (roles, net, conic) = [(0, 1), (1, 0)].into_iter().find_map(|(read, on)| {
        let Curve3::Nurbs(net) = &edges[read].carrier else {
            return None;
        };
        edges[on].carrier.conic()?;
        Some(((read, on), net, &edges[on].carrier))
    })?;
    let (spline, against) = (&edges[roles.0], &edges[roles.1]);
    let upto = beside(spline, against, band);
    let part = spline.cut(upto);
    let most = off_conic(net, ascending(part.params), conic)?;
    if !at_least(band.zero_width().at(), most) {
        return None;
    }
    let length = T::Value::integer(2) * half_length(&part.carrier, part.params);
    let along = Walled {
        part: &part,
        against,
        // Read for a side alone, and none is asked.
        wall: &face.surface.value_view(),
        normals: Normals::of(face, against.start(), length)?,
        band,
    };
    along.beside_to(part.outward().1, None, PIECE_BUDGET).ok()?;
    Some((roles, (upto, most)))
}

/// Two edges in one plane, the first read against the second.
struct Pair<'a, V: Real> {
    part: &'a EdgeRun<V>,
    against: &'a EdgeRun<V>,
    n: Vec3<V>,
    /// The most a point of one stands off the other along `n`.
    lift: V,
    /// The side of the edge read that the first edge named is left of the
    /// second on.
    told: NonzeroSign,
    /// How far off the other a point has to stand to be known.
    clears: V,
    band: Band,
}

/// A point of the edge read, against the other.
#[derive(Clone, Copy, Debug)]
struct Stands<V: Real> {
    /// Its foot on the other edge.
    foot: Foot<V>,
    /// Its signed distance from the other edge's tangent line at that
    /// foot, positive on its left.
    off: V,
    /// The sine the edge read crosses that tangent at.
    slope: V,
    /// The cosine.
    ahead: V,
}

/// A piece of the edge read that the walk accepted, by its shares, and the
/// parameter of the foot its nearer end has.
type Accepted<V> = (u64, u64, V);

/// Why the other edge is not shown to keep off the part.
enum Returns<V> {
    /// A point beyond the foot's neighbourhood is this near, and no
    /// farther than the foot.
    Near(V),
    /// The budget was spent.
    Spent,
}

impl<V: StoresFoot<Value = V>> Pair<'_, V> {
    /// The point `share` out on the edge read, its foot looked for from
    /// `near`.
    fn stands(&self, share: u64, near: V) -> Stands<V> {
        let t = self.part.param(share);
        let q = self.part.carrier.eval(t);
        let foot = foot_on(self.against, q, near, self.band);
        let left = self.n.cross(foot.heading).normalize();
        let heading = self.part.heading(t);
        Stands {
            foot,
            off: (q - foot.at).dot(left),
            slope: heading.dot(left).abs(),
            ahead: heading.dot(foot.heading),
        }
    }

    /// How far off the other edge a point is that stands `off` its side's
    /// other way in the plane: nothing where it does not.
    fn other_way(&self, off: V) -> V {
        if at_least(V::zero(), off) {
            V::zero()
        } else {
            (off.powi(2) + self.lift.powi(2)).sqrt()
        }
    }

    /// **The range of the signed distance over the piece from `lo` to
    /// `hi`**, read at its middle `mid`; `None` where the piece is too
    /// long to bound it. `from` is the foot of a point of the piece.
    ///
    /// With `ℓ` the most metres a point of the piece lies from the point
    /// `mid`'s foot is the true foot of, `κ` a bound on the other edge's
    /// curvature near that foot and `d` on the distance, `κ·d ≤ ½` keeps
    /// the piece within the other edge's own neighbourhood, where each
    /// point has one foot there and the foot moves at most twice as fast
    /// as the point. The distance's second derivative along the piece is
    /// `κ₁·cos ψ − κ₂·cos² ψ / (1 − κ₂·d)`, `ψ` the angle the two run at:
    /// at most `κ₁ + 2·κ₂` in magnitude, which also bounds how fast `ψ`
    /// turns.
    ///
    /// The range bounds every point of the piece, whatever is known of its
    /// ends. `ℓ` counts how far along the heading `mid` stands from its
    /// foot, which is zero but where the foot is held to an end of the edge:
    /// the line through that end is then read, from the foot on it.
    fn range(&self, mid: &Stands<V>, (lo, hi): (u64, u64), from: Point3<V>) -> Option<(V, V)> {
        let two = V::integer(2);
        let run = ascending((self.part.param(lo), self.part.param(hi)));
        let ell = half_length(&self.part.carrier, run) + mid.foot.along.abs();
        // The foot found is the one the walk has followed, and not another
        // branch's: the distance from another says nothing of the points
        // between.
        let slack = two * ell + self.band.escalate_width().at::<V>();
        if !at_least(slack, (mid.foot.at - from).norm()) {
            return None;
        }
        // The foot's neighbourhood on the other edge, its own least speed
        // covering the metres the foot may move: a window narrower than
        // that would miss some of the bend.
        let window = {
            let about = |w: V| (mid.foot.t - w, mid.foot.t + w);
            let here = self.against.carrier.deriv(mid.foot.t).norm();
            let window = about(two * (two * ell) / here);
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
        // The bound on the second derivative rests on this: nearer the
        // other edge's centre of bend the distance curls without bound.
        if !at_least(half(), bends[1] * (mid.off.abs() + ell)) {
            return None;
        }
        let curl = bends[0] + two * bends[1];
        // The foot only moves out over the piece, so where the part ends is
        // read at its two ends. A piece that turned back could reach farther
        // between them. An edge that does stands off the other by about the
        // radius it turns at, so only one that turns within the band comes to
        // this with no known point yet.
        if !at_least(mid.ahead, curl * ell) {
            return None;
        }
        Some(signed_range(mid.off, mid.slope, ell, Some(curl)))
    }

    /// **Whether no point of the other edge beyond the foot's own
    /// neighbourhood is nearer to the part than the foot**, over the
    /// accepted pieces out to `upto`, but where the part is Zero.
    ///
    /// Along a curve of curvature at most `κ` no point less than `π/κ`
    /// from the foot is nearer than the foot, and the rest is read piece by
    /// piece, against each piece of the part.
    fn keeps_off(&self, accepted: &[Accepted<V>], upto: u64) -> Result<(), Returns<V>> {
        let (three, zero) = (V::integer(3), self.band.zero_width().at::<V>());
        let other = &self.against.carrier;
        let (a, b) = self.against.params;
        let beside_foot = |span: (V, V), moved: V| {
            let length = V::integer(2) * (half_length(other, span) + moved);
            at_least(three, bend_over(other, span) * length)
        };
        if beside_foot((a, b), V::zero()) {
            return Ok(());
        }
        let speed = geom::carrier_speed::speed_sup_between(other, a, b);
        let pieces = accepted
            .iter()
            .filter(|&&(lo, _, _)| lo < upto)
            .map(|&(lo, hi, near)| (lo, hi.min(upto), near));
        let visit = |(lo, hi, near): Accepted<V>| {
            let first = self.stands(lo, near);
            let share = lo + (hi - lo) / 2;
            let mid = self.stands(share, first.foot.t);
            let run = ascending((self.part.param(lo), self.part.param(hi)));
            let ell = half_length(&self.part.carrier, run);
            let halves = Step::Halve([(lo, share, near), (share, hi, mid.foot.t)]);
            // The other edge may come back to the common point itself, as a
            // closed one does. The part is past the band's zero off it while
            // it is some zeros from the point, and the two gaps differ there
            // by a share of that: a piece is read a good deal shorter.
            let least = hi - lo < 2 || at_least(zero, V::integer(64) * ell);
            let Some((low, high)) = self.range(&mid, (lo, hi), first.foot.at) else {
                return if least {
                    Step::Stop(Returns::Spent)
                } else {
                    halves
                };
            };
            let far = low.abs().max(high.abs());
            if at_least(zero, far) {
                return Step::Settled;
            }
            let q = self.part.carrier.eval(self.part.param(share));
            let walked = other.point_walk(q, (a, b), speed, |piece| {
                let (lo, hi) = piece.span;
                let hull = (lo.min(mid.foot.t), hi.max(mid.foot.t));
                if beside_foot(hull, ell + mid.foot.along.abs())
                    || at_least(piece.gap - piece.reach - ell, far)
                {
                    geom::PieceStep::Settled
                } else if at_least(ell, piece.reach) {
                    geom::PieceStep::Stop(piece.gap)
                } else {
                    geom::PieceStep::Halve
                }
            });
            match walked {
                Ok(None) => Step::Settled,
                Ok(Some(gap)) if least => Step::Stop(Returns::Near(gap)),
                Ok(Some(_)) => halves,
                Err(_) => Step::Stop(Returns::Spent),
            }
        };
        match bisect(pieces, visit) {
            Ok(None) => Ok(()),
            Ok(Some(why)) => Err(why),
            Err(_) => Err(Returns::Spent),
        }
    }
}

/// What a walk came to.
enum Walked<V> {
    /// A point clear of the other edge, or none over the whole part, and
    /// the share of the edge read the part ends at.
    Read { upto: u64, found: Option<Found<V>> },
    /// Its budget, with nothing decided.
    Spent,
}

/// **Two straight edges in one plane** (`crates/geom-core/README.md`,
/// "*Two edges out of one point*"): the gap between them changes at one rate
/// from their common point out, so the end of the part shows its side, and
/// the part up to it is on that side or as far off the other way as the
/// common point's own two places stand apart. Nothing is cut into pieces: an
/// enclosure of the common point wider than the band would stop a walk at
/// the point itself, where the caller has decided the two are one, and so no
/// farther than the zero apart. The gap is the rate times the length, and not
/// a difference of two places: where a parameter moves the point or a length,
/// the rate is known as closely as the directions are.
fn two_lines<V: StoresFoot<Value = V>>(pair: &Pair<'_, V>) -> Result<Walked<V>, EdgeSideRefusal> {
    let (part, against, band) = (pair.part, pair.against, pair.band);
    let (from, (near, far)) = (against.start(), against.outward());
    let along = against.heading(near);
    let length = (far - near) * against.carrier.deriv(near).dot(along);
    let zero = band.zero_width().at::<V>();
    // How far apart the two stand at the point: as they are read, or, by an
    // enclosure that does not show it, as the caller decided.
    let met = |by: V| {
        if at_least(zero, by.abs()) || at_least(by.abs(), zero) {
            by
        } else {
            by.max(-zero).min(zero)
        }
    };
    let (own, out) = (part.start() - from, part.outward().0);
    let rate = part.carrier.deriv(out);
    let (ahead, run) = (met(own.dot(along)), rate.dot(along));
    let runs = |share| at_least(length, ahead + (part.param(share) - out) * run);
    let upto = if runs(SHARES) {
        SHARES
    } else {
        last_share((0, SHARES), runs)
    };
    if upto == 0 {
        return Err(Unread::NoRun.into());
    }
    let start = met(pair.n.dot(along.cross(own)));
    let end = start + (part.param(upto) - out) * pair.n.dot(along.cross(rate));
    let margin = Margin::of(end * pair.told.unit::<V>());
    let stood = decide_reported(EdgeSideRead::StandsClear, margin, band).map_err(in_band)?;
    let Some(stands) = stood.sign.nonzero() else {
        let most = start.abs().max(end.abs()).max(pair.lift);
        let found = together(most, band)?;
        return Ok(Walked::Read { upto, found });
    };
    let side = match pair.told {
        NonzeroSign::Positive => stands,
        NonzeroSign::Negative => stands.flip(),
    };
    // An enclosure that reaches from its side to past the zero the other way
    // shows nothing of the common point but what the caller decided of it.
    let other_way = pair.other_way(-start * side.unit::<V>());
    if !at_least(start * side.unit::<V>(), V::zero())
        && at_least(V::zero(), start * side.unit::<V>())
    {
        one_sided(other_way, band)?;
    }
    Ok(Walked::Read {
        upto,
        found: Some(Found {
            stands: Stood::Beside(side),
            at: part.param(upto),
            floor: end.abs(),
            margin: stood.margin,
        }),
    })
}

/// **A line or a circle as it leaves the common point**, by what does not
/// move with the point: the walk reads places, and where a parameter moves
/// the point, an enclosure of a place is as wide as the point's own.
struct Leaves<V: Real> {
    heading: Vec3<V>,
    /// A circle's radius and which way it bends about the normal, and `None`
    /// for a line.
    bend: Option<(V, NonzeroSign)>,
    /// The span, in radians on a circle and in metres on a line.
    span: V,
}

impl<V: Decide> Leaves<V> {
    /// `None` for any other carrier, and where its bend shows no one way
    /// about `n`.
    fn of(edge: &EdgeRun<V>, n: Vec3<V>) -> Option<Self> {
        let (near, far) = edge.outward();
        let heading = edge.heading(near);
        let turn = (far - near).abs();
        let Some(circle) = edge.carrier.as_circle() else {
            edge.carrier.as_line()?;
            return Some(Self {
                heading,
                bend: None,
                span: turn * edge.carrier.deriv(near).norm(),
            });
        };
        let way = n.dot(heading.cross(edge.carrier.deriv2(near)));
        let way = if at_least(way, V::zero()) {
            NonzeroSign::Positive
        } else if at_least(V::zero(), way) {
            NonzeroSign::Negative
        } else {
            return None;
        };
        Some(Self {
            heading,
            bend: Some((circle.radius(), way)),
            span: turn,
        })
    }

    /// The curvature, positive to the left.
    fn curvature(&self) -> V {
        self.bend
            .map_or(V::zero(), |(radius, way)| way.unit::<V>() / radius)
    }
}

/// **A line or a circle against another out of one point that is not known
/// where**, in one plane. An edge of curvature `κ` is `s` metres out at
/// `w(s)`, and the function `g = w·l′ − κ′·|w|²/2`, `l′` the left of the
/// other's tangent and `κ′` its curvature, is positive to its left. With the
/// two tangents `ψ` apart and `m = tan(κs/2)/κ`,
///
/// `g = (sin κs / κ)·(sin ψ + m·(κ·cos ψ − κ′))`,
///
/// whose second factor moves one way with `m`. So its two ends show the
/// whole part's side, and where the tangents may stand `δ` the other way, no
/// point stands off that way by more than `δ²/2(κ·cos ψ − κ′)`. The distance
/// from the whole of the other's line or circle is `2g/(1 + √(1 − 2κ′g))`.
///
/// The part is read while the two turn by no more than half a radian
/// together, in which the foot moves out along the other edge, and from the
/// whole of it in by halves until its end is past the band and the part
/// before it on that side.
fn by_their_bends<V: StoresFoot<Value = V>>(
    pair: &Pair<'_, V>,
) -> Result<Walked<V>, EdgeSideRefusal> {
    let (zero, band) = (V::zero(), pair.band);
    let edges = [pair.part, pair.against].map(|edge| Leaves::of(edge, pair.n));
    let [Some(part), Some(against)] = edges else {
        return Ok(Walked::Spent);
    };
    let sine = pair.n.dot(against.heading.cross(part.heading));
    let cosine = against.heading.dot(part.heading);
    let other = against.curvature();
    // The factor's rate in `m`.
    let rate = part.curvature() * cosine - other;
    let end = |share| {
        let out = part.span * V::station(zero, V::one(), share, SHARES);
        // Metres along the tangent and to the left, the metres run, and `m`.
        let (along, left, run, m) = match part.bend {
            None => (out, zero, out, out * half()),
            Some((radius, way)) => (
                radius * out.sin(),
                radius * (V::one() - out.cos()) * way.unit(),
                radius * out,
                radius * (out * half()).tan(),
            ),
        };
        let gap = along * (sine + m * rate);
        let root = (V::one() - V::integer(2) * other * gap).max(zero).sqrt();
        let off = V::integer(2) * gap / (V::one() + root);
        let ahead = along * cosine - left * sine;
        let beside = along * sine + left * cosine;
        // The foot is well under a radian round a circle, by `turns` below.
        let last = match against.bend {
            None => against.span,
            Some((radius, way)) => {
                (radius - beside * way.unit()) * against.span.min(V::one()).tan()
            }
        };
        let turns = (part.curvature().abs() + V::integer(2) * other.abs()) * run;
        (off, run, at_least(half(), turns) && at_least(last, ahead))
    };
    let whole = end(SHARES);
    // No point of the part stands farther off the other than this.
    let most = whole.1 * sine.abs() + whole.1.powi(2) * half() * rate.abs();
    let root = (V::one() - V::integer(2) * other.abs() * most)
        .max(zero)
        .sqrt();
    let most = V::integer(2) * most / (V::one() + root);
    let most = (most.powi(2) + pair.lift.powi(2)).sqrt();
    if whole.2 && at_least(band.zero_width().at(), most) {
        let found = together(most, band)?;
        return Ok(Walked::Read {
            upto: SHARES,
            found,
        });
    }
    // The most the part up to a share stands off the side its end stands on.
    let other_way = |side: NonzeroSign| {
        let (first, rate) = (sine * side.unit::<V>(), rate * side.unit::<V>());
        if at_least(first, zero) {
            return zero;
        }
        let back = (-first).max(zero);
        pair.other_way(back.powi(2) * half() / rate)
    };
    let known = (0..HALVINGS).map(|k| SHARES >> k).find_map(|share| {
        let (off, _, held) = end(share);
        let side = if at_least(off, pair.clears) {
            NonzeroSign::Positive
        } else if at_least(-off, pair.clears) {
            NonzeroSign::Negative
        } else {
            return None;
        };
        let most = other_way(side);
        (held && at_least(band.zero_width().at(), most)).then_some((share, off, most))
    });
    let Some((share, off, most)) = known else {
        return Ok(Walked::Spent);
    };
    let (side, margin) = stands_clear(off, pair.told, band)?;
    one_sided(most, band)?;
    Ok(Walked::Read {
        upto: share,
        found: Some(Found {
            stands: Stood::Beside(side),
            at: pair.part.param(share),
            // The edges' own points at the common one stand within the zero.
            floor: off.abs() - band.zero_width().at(),
            margin,
        }),
    })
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
    let (zero, past) = (band.zero_width().at::<V>(), pair.clears);
    let other_way = |side, range: (V, V)| pair.other_way(-off_the_other_way(side, range));
    let mut open = [true; 2];
    // The most each side was read off its other way: over the pieces
    // proved on it, and where it closed.
    let mut most = [V::zero(); 2];
    let mut last = pair.stands(0, pair.against.outward().0);
    let mut accepted = Vec::new();
    // Where the part ends, brought in once the feet reach the other edge's
    // end.
    let (mut at, mut step, mut stop) = (0, SHARES, SHARES);
    for _ in 0..PIECE_BUDGET {
        if at == stop {
            // A side closed on the way is in the band here. Each counts the
            // offset along the normal but where it is exactly nothing.
            let most = most[0].max(most[1]).max(pair.lift);
            // question-mark: not-a-search — the walk is over, and this is its
            // one reading.
            let found = together(most, band)?;
            return Ok(Walked::Read { upto: stop, found });
        }
        step = step.min(stop - at);
        let share = at + step / 2;
        let mid = pair.stands(share, last.foot.t);
        let (mut proved, mut undecided) = (false, false);
        let (mut still, mut reached) = (open, most);
        if let Some(range) = pair.range(&mid, (at, at + step), last.foot.at) {
            for (k, side) in SIDES.into_iter().enumerate() {
                if !still[k] {
                    continue;
                }
                let (here, piece) = (other_way(side, (mid.off, mid.off)), other_way(side, range));
                if at_least(zero, piece) {
                    proved = true;
                    reached[k] = reached[k].max(piece);
                } else if at_least(zero, here) {
                    undecided = true;
                } else {
                    still[k] = false;
                    reached[k] = reached[k].max(here);
                }
            }
        }
        if !proved || undecided {
            let run = (pair.part.param(at), pair.part.param(at + step));
            step /= 2;
            if step < 2 || at_least(zero, half_length(&pair.part.carrier, run)) {
                // With a side closed, it was at a reading in the band, and the
                // other closes about here. With none, the two may stand that
                // far apart along the normal, which counts on every piece;
                // else nothing bounds the piece.
                let closed = [0, 1].into_iter().filter(|&k| !still[k]);
                let lifted = Some(pair.lift).filter(|&lift| !at_least(zero, lift));
                if let Some(stood) = closed.map(|k| reached[k]).chain(lifted).reduce(V::max) {
                    // question-mark: not-a-search — the walk goes no further,
                    // and this says why.
                    one_sided(stood, band)?;
                }
                return Err(Unread::Crease.into());
            }
            continue;
        }
        let end = pair.stands(at + step, mid.foot.t);
        if mid.foot.past || end.foot.past {
            // The other edge ends within the piece.
            stop = last_share((at, at + step), |share| {
                !pair.stands(share, last.foot.t).foot.past
            });
            continue;
        }
        (open, most) = (still, reached);
        accepted.push((at, at + step, last.foot.t));
        if let Some(known) = [(share, mid), (at + step, end)]
            .into_iter()
            .find(|(_, stands)| at_least(stands.off.abs(), past))
        {
            let found = Some(clear(pair, known, most, &accepted)?);
            return Ok(Walked::Read { upto: stop, found });
        }
        at += step;
        step = step.saturating_mul(2);
        last = end;
    }
    Ok(Walked::Spent)
}

/// The walk's answer at a point past the band, on its last accepted piece:
/// its side, decided, where the part up to it is decided on it, by the most
/// it was read off the other way, and the other edge keeps off that part.
/// Where it does not, the nearest point past the band is known instead:
/// parts nest, so no other known point has less to keep off.
fn clear<V: StoresFoot<Value = V>>(
    pair: &Pair<'_, V>,
    (mut share, mut stands): (u64, Stands<V>),
    most: [V; 2],
    accepted: &[Accepted<V>],
) -> Result<Found<V>, EdgeSideRefusal> {
    if pair.keeps_off(accepted, share).is_err() {
        let &(lo, _, near) = accepted.last().ok_or(Unread::Budget)?;
        // A sixteenth past it, so what is found is decided and not in band.
        let past = pair.clears + pair.clears / V::integer(16);
        let short = |share| !at_least(pair.stands(share, near).off.abs(), past);
        if !short(share) {
            share = last_share((lo, share), short) + 1;
            stands = pair.stands(share, near);
        }
        match pair.keeps_off(accepted, share) {
            Ok(()) => {}
            Err(Returns::Spent) => return Err(Unread::Budget.into()),
            Err(Returns::Near(gap)) => {
                decide(EdgeSideRead::Rest, Margin::of(gap), pair.band).map_err(in_band)?;
                return Err(Unread::ComesBack.into());
            }
        }
    }
    let (side, margin) = stands_clear(stands.off, pair.told, pair.band)?;
    let k = match side {
        NonzeroSign::Positive => 0,
        NonzeroSign::Negative => 1,
    };
    // Within the zero by how the walk accepts a piece: the answer rests on
    // this decision of it, and not on the bounds that steered.
    one_sided(most[k], pair.band)?;
    Ok(Found {
        stands: Stood::Beside(side),
        at: pair.part.param(share),
        // The point beside it whose true foot this is stands `off`.
        floor: stands.off.abs() - stands.foot.along.abs(),
        margin,
    })
}

#[cfg(test)]
pub(super) mod rows;
