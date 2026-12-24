//! **A blend is the one that its edge grows into**: whether the ball or
//! the flat that a blend rolls along the edge of two surfaces can be grown
//! from nothing to the size asked for, and what it is there.
//!
//! **The reading.** At an edge the two supports cross. A ball of radius
//! `ρ` that rests on both has its centre at the distance `ρ` from each,
//! and as `ρ` grows from zero the centres move off the edge. The blend of
//! radius `r` is the one this growth ends on. It exists where, over the
//! whole growth, each support's offset stays regular and the two offsets
//! cross at an angle clear of zero: the edge's path is then carried to one
//! path at every radius, once round. Of the blend itself, at `r` alone,
//! two lengths are read: the least distance between the two contacts, and
//! the room the band has before it folds over itself. A chamfer grows the
//! same way in its setback, each foot moving out along its support in the
//! plane square to the edge.
//!
//! **Why the whole growth.** A radius read alone can pass every reading
//! and still be no blend of the edge. A hole of radius 3 across a shaft of
//! radius 10 has balls of radius 4 that rest on both walls along a smooth
//! path, but that path is no longer the edge's: at 3.5 the two rims'
//! paths met.
//!
//! **Every answer is a proof over (station, size)**, in certification
//! arithmetic, and no sample decides one: floating point proposes centres,
//! steps and critical points, and the enclosures here accept or refuse
//! them. What neither holds nor is disproved within the work allowed is
//! [`GrowthRefusal::Undecided`], a limit of this reading and no fact about
//! the edge.
//!
//! **Why a stop is reached** ([`stop`]). Let `G` be the locus where the
//! two distances agree. Where the growth succeeds, the edge's part of `G`
//! between the sizes `0` and `r` is open and closed in all of `G` there,
//! and every point of it is regular. So a singular point of `G` that a
//! path in `G`, inside those sizes, joins to a centre the growth reached
//! refutes it.

mod flat;
mod read;
mod stop;
mod support;
mod tube;

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Band, Bounds, CertifiedBounds, Interval, Point3, Vec3};

use crate::SurfaceSide;
use support::Support;
use tube::{Pair, Track};

type V3 = Vec3<Interval>;

/// How many cells one growth may try. A plain edge takes a few hundred.
const WORK: u32 = 60_000;
/// The first layer is this share of the size asked for.
const FIRST_LAYER: f64 = 1.0 / 8.0;
/// A layer that passed is followed by one this much thicker.
const THICKER: f64 = 1.5;
/// A layer thinner than this share of the size is not tried.
const THINNEST: f64 = 1.0 / (1u64 << 18) as f64;
/// Past a support's own radius the growth stops whatever else it does, so
/// a nearer stop is looked for only until the layers are this share of the
/// size.
const NEAR_THE_BORE: f64 = 1.0 / 1024.0;

/// What is grown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grown {
    /// A ball, by its radius: a fillet.
    Ball,
    /// A flat, by its setback, the straight distance from the edge to each
    /// foot in the plane square to it: a chamfer.
    Flat,
}

/// **The stretch of the supports' crossing that the edge is.**
#[derive(Clone, Copy, Debug)]
pub struct Stretch<T: geom_core::Real> {
    /// Where it starts: an open edge's vertex, any point of a closed one.
    pub from: Point3<T>,
    /// The way along it there.
    pub toward: Vec3<T>,
    /// Where it ends, `None` for a closed edge, which goes once round.
    pub to: Option<Point3<T>>,
}

/// Which end of the growth a [`Stop`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopKind {
    /// The ball is caught between the two supports, its contacts opposite
    /// each other: a larger one does not fit between them.
    Pinched,
    /// The two contacts run together, the supports resting on the ball at
    /// one point.
    ContactsMeet,
    /// The ball's centre reaches a centre of curvature of this support
    /// (its place in the caller's order), past which it does not rest on
    /// it.
    Headroom(usize),
    /// The foot on this support is as far from the edge as the support
    /// goes in the plane square to it.
    FootRunsOut(usize),
}

/// **The growth is proved not to go on past a size.**
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    /// Why.
    pub kind: StopKind,
    /// The largest size the growth can have reached, enclosed.
    pub size: Interval,
    /// The ball's centre there, or the station of the edge.
    pub at: Point3<f64>,
}

impl Stop {
    /// The stop's size less the size asked for, in metres.
    #[must_use]
    pub fn margin(&self, asked: Interval) -> Interval {
        self.size - asked
    }
}

/// Why no growth is handed on.
#[derive(Clone, Copy, Debug)]
pub enum GrowthRefusal {
    /// A support has no distance in closed form: a spindle sheet, a spline
    /// or a fit.
    NoDistance,
    /// The supports are not shown to cross at an angle clear of zero at
    /// this end of the edge, or the edge's stated end is not on both.
    EndNotCrossed(Point3<f64>),
    /// The growth stops.
    Stops(Stop),
    /// The growth is neither proved nor refuted within the work allowed.
    Undecided {
        /// The size up to which it is proved.
        grown: f64,
        /// The centre, or the station, where the proof stood.
        at: Point3<f64>,
    },
}

/// A length read over every station of the blend at its final size.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// The least there is along the edge, enclosed, in metres.
    pub least: Interval,
    /// Beside the station it was found at: the ball's centre, or the point
    /// of the edge.
    pub at: Point3<f64>,
}

/// **A piece of the blend at its final size**, over a range of stations:
/// each box holds its point at every one of them.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// The ball's centre, or for a flat the point of the edge.
    pub center: Point3<Interval>,
    /// The contacts, or the feet, in the supports' order.
    pub contacts: [Point3<Interval>; 2],
}

/// **A piece of the region a growth swept**: a run of stations over a range
/// of sizes ([`Growth::swept`]).
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    /// A box about every section of the blend it covers.
    pub bounds: Point3<Interval>,
    /// The sizes it covers.
    pub sizes: Interval,
    /// Its place along the edge among the pieces of its own sizes, from
    /// nought at the edge's start. A place in one range of sizes says
    /// nothing of the same place in another, which is cut up afresh.
    pub place: usize,
    /// Whether it may hold the section at the edge's start, and at its
    /// end, at any of its sizes. The blend's region at each end is within
    /// the pieces so marked; both are `false` all round a closed edge. A
    /// marked piece may run a little past the end it holds.
    pub ends: [bool; 2],
}

/// **A blend that its edge grows into**, minted by [`grow`] alone.
#[derive(Clone, Debug)]
pub struct Growth {
    grown: Grown,
    size: Interval,
    chord: Reading,
    fold: Reading,
    sections: Vec<Section>,
    swept: Vec<Piece>,
}

impl Growth {
    /// What was grown.
    #[must_use]
    pub fn grown(&self) -> Grown {
        self.grown
    }

    /// The size it was grown to. The growth is proved past it by the
    /// band's escalation half-width.
    #[must_use]
    pub fn size(&self) -> Interval {
        self.size
    }

    /// The least distance between the two contacts.
    #[must_use]
    pub fn chord(&self) -> Reading {
        self.chord
    }

    /// The least room before the band folds over itself: the size, times
    /// how far the band's section still advances at the slowest point of
    /// its arc for each unit the centre does. Negative where it folds.
    #[must_use]
    pub fn fold(&self) -> Reading {
        self.fold
    }

    /// **The branch witness**: the blend at its final size in order along
    /// the edge, every station in some section, each section's path running
    /// into the next. A centre that rests on both supports is this blend's
    /// where it is on the path through one of them, and any one of them
    /// says which path that is. The first and the last may run a little past
    /// an open edge's ends.
    #[must_use]
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// **The region the growth swept**, in pieces: every point that lies in
    /// the blend's section at any size from nothing to the final one, at any
    /// station of the edge, is in a piece whose sizes hold that size, so
    /// what the blend takes off or fills is in their union.
    ///
    /// Pieces of one range of sizes stand together, the smallest sizes
    /// first, and among them in order along the edge from its start, as
    /// [`Self::sections`] is ordered: the growth never carries one station
    /// past another.
    #[must_use]
    pub fn swept(&self) -> &[Piece] {
        &self.swept
    }
}

/// The cells a growth may still try.
struct Work(u32);

impl Work {
    fn spend(&mut self) -> bool {
        let some = self.0 > 0;
        self.0 = self.0.saturating_sub(1);
        some
    }
}

fn lift(v: Vec3<f64>) -> V3 {
    Vec3::new(
        Interval::point(v.x),
        Interval::point(v.y),
        Interval::point(v.z),
    )
}

fn middle(v: V3) -> Vec3<f64> {
    Vec3::new(middle_of(v.x), middle_of(v.y), middle_of(v.z))
}

fn point_at(v: Vec3<f64>) -> Point3<f64> {
    Point3::new(v.x, v.y, v.z)
}

fn boxed(v: V3) -> Point3<Interval> {
    Point3::new(v.x, v.y, v.z)
}

/// The largest length in the box, from above; infinite for a refusal.
fn spread(v: V3) -> f64 {
    let n = support::length(v);
    match n.ends() {
        Some(e) if n.is_certified() => e.hi(),
        _ => f64::INFINITY,
    }
}

/// Whether `x` is certified and lies strictly within `±r`.
fn within(x: Interval, r: f64) -> bool {
    Certification::mag(x) < r
}

/// `x`'s least, or `-∞` for a refusal.
fn least(x: Interval) -> f64 {
    match x.ends() {
        Some(e) if x.is_certified() => e.lo(),
        _ => f64::NEG_INFINITY,
    }
}

/// `x`'s greatest, or `∞` for a refusal.
fn greatest(x: Interval) -> f64 {
    match x.ends() {
        Some(e) if x.is_certified() => e.hi(),
        _ => f64::INFINITY,
    }
}

/// **Grow a blend of `size` from an edge of two supports**, the ball or
/// the flat on `sides` of them, `extent` about the edge's length (a
/// proposal for the first steps, and no more).
///
/// # Errors
///
/// [`GrowthRefusal`].
// bounds: growth — PR 10289 (2026-12-23), a blend is the one that its edge grows into: crosses the
// supports into certification arithmetic, where every reading is taken
pub fn grow<T: CertifiedBounds>(
    supports: [&Surface<T>; 2],
    sides: [SurfaceSide; 2],
    edge: Stretch<T>,
    extent: f64,
    (grown, size): (Grown, T),
    band: Band,
) -> Result<Growth, GrowthRefusal> {
    let from = support::position(edge.from);
    let of = |i: usize| Support::of(supports[i], sides[i], from).ok_or(GrowthRefusal::NoDistance);
    let pair: Pair = [of(0)?, of(1)?];
    let size = Interval::from_certified(size);
    let mut work = Work(WORK);

    let at = tube::jets(&pair, from);
    let along = at[0].m.cross(at[1].m).dot(support::vector(edge.toward));
    let turn = if middle_of(along) >= 0.0 { 1.0 } else { -1.0 };
    let foot = |x: Point3<T>| {
        let x = support::position(x);
        tube::on_the_edge(&pair, x, turn, (extent, band.escalate()))
            .ok_or_else(|| GrowthRefusal::EndNotCrossed(point_at(middle(x))))
    };
    let track = Track {
        start: foot(edge.from)?,
        end: edge.to.map(foot).transpose()?,
    };
    let run = Run {
        pair,
        turn,
        extent,
        size,
        band,
    };
    match grown {
        Grown::Ball => run.ball(track, &mut work),
        Grown::Flat => run.flat(track, &mut work),
    }
}

/// One growth's fixed data.
struct Run {
    pair: Pair,
    turn: f64,
    extent: f64,
    size: Interval,
    band: Band,
}

impl Run {
    /// The longest cell tried.
    fn longest(&self) -> f64 {
        0.125 * self.extent
    }

    /// The chain at one radius, `None` where it is not shown.
    fn chain_at(&self, track: &Track, rho: f64, work: &mut Work) -> Result<tube::Layer, V3> {
        let scale = greatest(self.size);
        let longest = self.longest();
        tube::layer(
            &self.pair,
            track,
            self.turn,
            (rho, rho),
            (longest, scale.min(self.extent)),
            work,
        )
        .map_err(lift)
    }

    fn ball(&self, mut track: Track, work: &mut Work) -> Result<Growth, GrowthRefusal> {
        let asked = greatest(self.size);
        let undecided = |grown: f64, at: V3| GrowthRefusal::Undecided {
            grown,
            at: point_at(middle(at)),
        };
        if !(asked.is_finite() && asked > 0.0 && least(self.size) > 0.0) {
            return Err(undecided(0.0, track.start.place()));
        }
        let goal = (asked + self.band.escalate()).next_up();
        let mut swept = Vec::new();
        let mut thick = FIRST_LAYER * asked;
        let mut reached = 0.0;
        // The chain at the size asked for, taken as the layers pass it.
        let mut last = None;
        // The layer under the one being tried, which a stop is joined to.
        let mut under: Option<tube::Layer> = None;
        while reached < goal {
            let until = if reached < asked { asked } else { goal };
            let to = if until - reached < 1.25 * thick {
                until
            } else {
                reached + thick
            };
            let tried = tube::layer(
                &self.pair,
                &track,
                self.turn,
                (reached, to),
                (self.longest(), asked.min(self.extent)),
                work,
            );
            match tried {
                Ok(layer) => {
                    for (place, cell) in layer.cells.iter().enumerate() {
                        let x = cell.over(&self.pair, cell.stations(), cell.radii());
                        swept.push(Piece {
                            bounds: boxed(padded(x, to)),
                            sizes: Interval::from_bounds(reached, to),
                            place,
                            ends: layer.beside_the_ends(place, cell.stations()),
                        });
                    }
                    reached = to;
                    track = layer.top.clone();
                    thick *= THICKER;
                    if reached >= asked && last.is_none() {
                        last = Some(
                            self.chain_at(&track, asked, work)
                                .map_err(|at| undecided(reached, at))?,
                        );
                    }
                    under = Some(layer);
                }
                Err(at) => {
                    if let Some(under) = &under
                        && let Some(stop) = stop::beside(self, under, at, work)
                    {
                        return Err(GrowthRefusal::Stops(stop));
                    }
                    thick = 0.5 * (to - reached);
                    if thick < NEAR_THE_BORE * asked
                        && let Some(stop) = self.bore()
                    {
                        return Err(GrowthRefusal::Stops(stop(point_at(at))));
                    }
                    if thick < THINNEST * asked || work.0 == 0 {
                        return Err(undecided(reached, lift(at)));
                    }
                }
            }
        }
        let Some(last) = last else {
            return Err(undecided(reached, track.start.place()));
        };
        let (chord, fold) = read::ball(self, &last, work);
        let sections = last
            .cells
            .iter()
            .map(|cell| {
                let x = cell.over(&self.pair, cell.stations(), Interval::zero());
                let m = tube::jets(&self.pair, x);
                Section {
                    center: boxed(x),
                    contacts: m.map(|j| boxed(x - j.m * self.size)),
                }
            })
            .collect();
        Ok(Growth {
            grown: Grown::Ball,
            size: self.size,
            chord,
            fold,
            sections,
            swept,
        })
    }

    /// The stop a support's own radius is, where the size asked for is
    /// past it: no growth goes further, whatever the edge.
    fn bore(&self) -> Option<impl FnOnce(Point3<f64>) -> Stop + use<>> {
        let (support, size) = [0, 1]
            .into_iter()
            .filter_map(|i| Some((i, self.pair[i].bore()?)))
            .min_by(|a, b| greatest(a.1).total_cmp(&greatest(b.1)))?;
        (greatest(size) < least(self.size)).then_some(move |at| Stop {
            kind: StopKind::Headroom(support),
            size,
            at,
        })
    }
}

/// The box `x` grown by `r` every way.
fn padded(x: V3, r: f64) -> V3 {
    let r = Interval::from_bounds(-r, r);
    Vec3::new(x.x + r, x.y + r, x.z + r)
}
