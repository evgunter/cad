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
//! **What the proof says of an edge.** Take the locus `G` where the two
//! distances agree, a surface where the supports' slopes differ, and on it
//! the size `ρ`. Growing, a centre moves in `G` along [`tube`]'s rate, square
//! to the path of its size, so the centres that set out from the edge fill a
//! strip of `G`: at each size the edge's own path, and for an open edge
//! bounded on either side by the line its end is carried along. Success to
//! `r` says that every point of the strip up to `r` is regular ([`tube`]
//! proves it). What decides of the blend is read on that strip and nowhere
//! past an end's line, except by the width that the line is enclosed to.
//!
//! **Why a stop is one** ([`stop`]). Suppose the growth went on to a size
//! `r`. The strip up to `r` is then closed in the part of `G` with sizes
//! from nothing to `r`, and the only way out of it there is across an end's
//! line: at the edge itself the size is nothing, and round a closed edge
//! there is no line at all. So a path in `G`, of sizes between nothing and
//! `r`, that sets out in the strip and meets neither end's line at any size
//! it takes stays in it, and a singular point of `G` on it refutes `r`. A
//! path may dip under the size it set out at, or rise over its singular
//! point's: the ends' lines are cleared from the edge up to the path's
//! largest size, and it is that size that is refuted.
//!
//! **What a stop states** ([`Stop`]). The growth is proved to one size, and
//! refuted past another. Where the two agree to [`AGREE`] the stop is the
//! first, and there it is. Otherwise all that is known is that no larger
//! blend grows, and the growth may stop sooner: a support's own radius is
//! such a ceiling on every ball inside it, and so is a singular point that
//! lies past the first.
//!
//! **A stop just past the size asked for.** The growth goes on past that
//! size by the band's escalation half-width, ten times the tolerance today,
//! and no farther. A stop within that much is handed on with its margin,
//! which the caller classifies as it does any length. A stop past that is
//! not reported, and the layers go on in ordinary steps, so that the size
//! asked for is not reached for in one with what lies past it.
//!
//! **A sound blend near its stop may be left *undecided***, since the layers
//! thin towards a stop, and give out short of it. How near depends on the
//! edge, as reviewers' samples had it at 1e-9:
//!
//! - *A ball at a rim that is square or leans gently* is decided to within
//!   a few thousandths of its stop. At a tolerance of 1e-6 it is a
//!   hundredth.
//! - *A ball at a hole that leans 45 degrees or more* may be undecided from
//!   1 % away at 45, 5 % at 50 and 11 % at 55.
//! - *A ball in a rod that a plane cuts aslant* is undecided from 0.8 % away
//!   at 45 degrees from square, from 12 to 14 % at 60, and from 41 to 46 %
//!   at 70.
//! - *A flat* may be undecided from 2 to 4 % away, at a square rim as
//!   well.
//! - *An arc that ends beside its rim's thin place* may be undecided well
//!   before any stop.
//! - *A ball at a round hole some thirty times narrower* or more: over most of
//!   the sizes the band is then within a thirtieth of folding, and that it
//!   does not is read at every size on the way, up to a cap of cuts
//!   ([`apart`]). Undecided at 1e-9 past a ball of 28 times the hole's radius
//!   in a shaft of a thousand times it, and past 42 times in a ball of a
//!   hundred times it. *Not yet*
//!   (`work/canal/a-ball-far-larger-than-its-hole-is-undecided.md`).
//!
//! `work/canal/a-slanted-holes-growth-is-mostly-undecided.md` has the poses.
//!
//! **Past an open edge's end** the fold is read as far as the end's line is
//! enclosed to. Near a saddle of the size that is a little past it: in one
//! pose the least room was told 3 % of the size too small. So
//! [`Growth::fold`] may say less there than the edge has, and never more.
//!
//! **A closed edge's band is shown to keep clear of itself** ([`apart`]): it
//! folds at no size on the way, and no two stations far apart along the edge
//! have their arcs meet. That they do not touch is what is shown, and not that
//! they stand apart by the tolerance's band. No pair of supports is known where a band that does
//! not fold meets itself, so what is not shown is undecided, and is told so
//! only once nothing else stops the growth.
//!
//! **A flat** fills the same strip by its setback, station by station, with
//! its two feet for the ball's two contacts. It stops where a support
//! reaches no farther from the edge, and where the two feet meet: a larger
//! setback carries them through each other, and its flat, though it can be
//! drawn, is not one that the edge grows into ([`flat`]).

mod apart;
mod ask;
mod flat;
mod moved;
mod read;
mod region;
mod stop;
mod support;
mod tube;

pub use region::{Piece, Region};

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Band, Bounds, CertifiedBounds, Interval, Point3, Vec3};

use crate::SurfaceSide;
pub use ask::{Grown, Stretch};
use support::Support;
use tube::{Layer, Pair, Track};

type V3 = Vec3<Interval>;

/// How many cells a ball's growth may try, its readings at the last size
/// among them. A plain edge takes a few hundred. What is read of the band on
/// the way has a cap of its own ([`apart::CUTS`]).
// work-bound: cap — the growth is told undecided, or its stop as a ceiling and not the first
const BALL_WORK: u32 = 60_000;
/// How many brackets a flat's feet may take, its readings among them.
// work-bound: cap — as `BALL_WORK`
const FLAT_WORK: u32 = 200_000;
/// The first layer is this share of the size asked for, or of the edge's
/// length where that is less ([`Run::scale`]).
const FIRST_LAYER: f64 = 1.0 / 8.0;
/// A layer that passed is followed by one this much thicker.
const THICKER: f64 = 1.5;
/// A layer thinner than this share of the same is not tried.
const THINNEST: f64 = 1.0 / (1u64 << 18) as f64;
/// With a size known to be refuted, a layer thinner than this share is not
/// tried, of the size reached or of what is left to the refuted one,
/// whichever is less: the first stop is not to be had, and the refusal says
/// so.
const THIN_UNDER_A_CEILING: f64 = 1.0 / 256.0;
/// The size a growth is proved to and the one it is refuted past are one
/// where they differ by no more than this share.
pub(super) const AGREE: f64 = 1.0 / 256.0;
/// A step that would leave less than this share of itself to its goal takes
/// it too.
const REMNANT: f64 = 0.25;
/// The longest cell tried, as a share of the edge.
const LONGEST: f64 = 1.0 / 8.0;

/// Which end of the growth a [`Stop`] is, `F` what names a support: its
/// place in the caller's order, or a caller's own name for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrowthEnd<F = usize> {
    /// The ball is caught between the two supports, its contacts opposite
    /// each other: a larger one does not fit between them.
    BallDoesNotFit,
    /// The two feet of a flat meet, and a larger setback carries them
    /// through each other.
    ContactsMeet,
    /// The ball fills a support's own bend: its centre reaches a centre of
    /// curvature of the support.
    Headroom {
        /// The support.
        support: F,
    },
    /// The foot on a support is as far from the edge as the support goes in
    /// the plane square to it.
    FootRunsOut {
        /// The support.
        support: F,
    },
}

impl<F> GrowthEnd<F> {
    /// The same end, its support named by `name`.
    pub fn named<G>(self, name: impl FnOnce(F) -> G) -> GrowthEnd<G> {
        match self {
            Self::BallDoesNotFit => GrowthEnd::BallDoesNotFit,
            Self::ContactsMeet => GrowthEnd::ContactsMeet,
            Self::Headroom { support } => GrowthEnd::Headroom {
                support: name(support),
            },
            Self::FootRunsOut { support } => GrowthEnd::FootRunsOut {
                support: name(support),
            },
        }
    }
}

/// **The growth is proved not to go on past a size.**
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    /// Why it does not go past [`Self::limit`].
    pub kind: GrowthEnd,
    /// The size the growth is proved to.
    pub grown: f64,
    /// No larger blend grows from the edge.
    pub limit: f64,
    /// The ball's centre, or the station of the edge, at the limit. Where
    /// the limit is a support's own radius and not [`Self::is_first`], a
    /// place where the proof stood.
    pub at: Point3<f64>,
}

impl Stop {
    /// **Whether this is where the growth stops**, and not only a size that
    /// it does not go past: it is proved up to within [`AGREE`] of there.
    #[must_use]
    pub fn is_first(&self) -> bool {
        self.limit - self.grown <= AGREE * self.limit
    }

    /// The limit less the size asked for, in metres.
    #[must_use]
    pub fn margin(&self, asked: Interval) -> Interval {
        Interval::point(self.limit) - asked
    }
}

/// A size the growth is refuted past, before it is known how near to it the
/// growth comes.
#[derive(Clone, Copy, Debug)]
struct Ceiling {
    kind: GrowthEnd,
    limit: f64,
    at: Point3<f64>,
}

impl Ceiling {
    /// The stop it is to a growth proved to `grown`.
    fn stop(self, grown: f64) -> Stop {
        Stop {
            kind: self.kind,
            grown,
            limit: self.limit,
            at: self.at,
        }
    }
}

/// Why no growth is handed on.
#[derive(Clone, Copy, Debug)]
pub enum GrowthRefusal {
    /// A support has no distance in closed form: an elliptic cylinder, a
    /// spheroid, a spindle sheet, a spline or a fit.
    NoDistance,
    /// The supports are not shown to cross at an angle clear of zero at
    /// this end of the edge, or to cross along the way it is said to run, or
    /// the edge's stated end is not on both.
    EndNotCrossed(Point3<f64>),
    /// The growth stops.
    Stops(Stop),
    /// The growth is neither proved nor refuted within the work allowed, or
    /// the band it carries is not shown to keep clear of itself.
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

impl Reading {
    /// Whether the least is clear of nought past `band`, as a classifier
    /// that passes a positive length has it.
    fn is_clear(&self, band: Band) -> bool {
        least(self.least) >= band.escalate()
    }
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

/// **A blend that its edge grows into**, minted by [`grow`] alone.
#[derive(Clone, Debug)]
pub struct Growth {
    chord: Reading,
    fold: Reading,
    sections: Vec<Section>,
    region: Option<Region>,
}

impl Growth {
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
    /// the edge, every station of the edge in some section, each section's
    /// path running into the next. A centre that rests on both supports is
    /// this blend's where it is on the path through one of them, and any one
    /// of them says which path that is. An open edge's first section starts
    /// at the edge's start and its last ends at its end, each to the width
    /// that the end is enclosed to.
    #[must_use]
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// **The region the growth swept**: what the blend takes off or fills.
    /// A closed edge's runs into no part of itself; of an open edge's nothing
    /// says so. `None` for a closed edge's where [`Self::chord`] or
    /// [`Self::fold`] is not clear of nought past the band, since that is
    /// then not read, and for a flat, whose feet are not kept at the sizes
    /// on the way, and whose region meets its supports by an argument of its
    /// own.
    #[must_use]
    pub fn region(&self) -> Option<&Region> {
        self.region.as_ref()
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

/// **Where a step of `step` from `at` toward `goal` ends**: at the goal
/// itself where it would leave less than [`REMNANT`] of a step.
fn step_end(at: f64, goal: f64, step: f64) -> f64 {
    if goal - at < (1.0 + REMNANT) * step {
        goal
    } else {
        at + step
    }
}

/// Whether `x` is certified and lies strictly within `±r`.
fn within(x: Interval, r: f64) -> bool {
    Certification::mag(x) < r
}

/// The two halves of `x`, `None` where no number lies between its ends.
fn halves(x: Interval) -> Option<[Interval; 2]> {
    let (e, mid) = (x.ends()?, middle_of(x));
    (e.lo() < mid && mid < e.hi()).then(|| {
        [
            Interval::from_bounds(e.lo(), mid),
            Interval::from_bounds(mid, e.hi()),
        ]
    })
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

    let at = tube::jets(&pair, from);
    let along = at[0].m.cross(at[1].m).dot(support::vector(edge.toward));
    let turn = if least(along) > 0.0 {
        1.0
    } else if greatest(along) < 0.0 {
        -1.0
    } else {
        return Err(GrowthRefusal::EndNotCrossed(point_at(middle(from))));
    };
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
        along: region::Along {
            from,
            toward: support::vector(edge.toward),
            to: edge.to.map(support::position),
        },
    };
    match grown {
        Grown::Ball => run.ball(track, &mut Work(BALL_WORK)),
        Grown::Flat => run.flat(&track, &mut Work(FLAT_WORK)),
    }
}

/// One growth's fixed data.
struct Run {
    pair: Pair,
    turn: f64,
    extent: f64,
    size: Interval,
    band: Band,
    along: region::Along,
}

impl Run {
    /// The largest size that is grown to where nothing stops it: past the
    /// one asked for by the band's escalation half-width.
    fn furthest(&self) -> f64 {
        (greatest(self.size) + self.band.escalate()).next_up()
    }

    /// The length that a step toward `goal` is a share of: the edge's own
    /// where the goal is longer, since what stops a blend is about as far off
    /// as the edge is long, however large a size is asked for.
    fn scale(&self, goal: f64) -> f64 {
        goal.min(self.extent)
    }

    /// Whether the size asked for is one.
    fn asks_a_size(&self) -> bool {
        least(self.size) > 0.0 && greatest(self.size).is_finite()
    }

    fn undecided(grown: f64, at: V3) -> GrowthRefusal {
        GrowthRefusal::Undecided {
            grown,
            at: point_at(middle(at)),
        }
    }

    /// The layer over the radii `from` to `to`, `track` at the first.
    fn layer(&self, track: &Track, radii: (f64, f64), work: &mut Work) -> Result<Layer, Vec3<f64>> {
        let cell = (LONGEST * self.extent, greatest(self.size).min(self.extent));
        tube::layer(&self.pair, track, self.turn, radii, cell, work)
    }

    fn ball(&self, mut track: Track, work: &mut Work) -> Result<Growth, GrowthRefusal> {
        if !self.asks_a_size() {
            return Err(Self::undecided(0.0, track.start.place()));
        }
        let (low, size, goal) = (least(self.size), greatest(self.size), self.furthest());
        // The edge's path at the least size asked for, once a layer that
        // covers every one of them has passed.
        let mut asked: Option<Track> = None;
        let scale = self.scale(size);
        let mut thick = FIRST_LAYER * scale;
        let mut reached = 0.0;
        // The layer under the one being tried, and everywhere the ends have
        // been taken: what a stop is joined to.
        let mut under: Option<Layer> = None;
        let mut trail: Vec<V3> = Vec::new();
        // The layers that the blend asked for grew through.
        let mut swept: Vec<region::Swept> = Vec::new();
        // A size refuted already, and the critical point that refutes it
        // where it is not a support's own radius.
        let mut ceiling = self.bore(track.start.place());
        let mut critical: Option<stop::Critical> = None;
        loop {
            // Half way to a ceiling, so that the growth comes to it.
            let until = ceiling.map_or(goal, |c| 0.5 * (reached + c.limit));
            let to = step_end(reached, until, thick);
            // No layer ends among the sizes asked for.
            let to = if low <= to && to < size { size } else { to };
            match self.layer(&track, (reached, to), work) {
                Ok(layer) => {
                    if reached < low && to >= size {
                        asked = self.path_at(low, (&track, reached), &layer, work);
                    }
                    swept.extend(region::Swept::of(&layer, size));
                    if ceiling.is_none() && to >= goal {
                        return match &asked {
                            Some(there) => self.grown_ball(there, swept, work),
                            None => Err(Self::undecided(reached, track.start.place())),
                        };
                    }
                    reached = to;
                    track = layer.top.clone();
                    thick *= THICKER;
                    trail.extend(&layer.trail);
                    let layer = under.insert(layer);
                    let from = stop::Reached {
                        layer,
                        trail: &trail,
                    };
                    // Joined from nearer by, the path rises less over it.
                    if let (Some(known), Some(critical)) = (&mut ceiling, &critical)
                        && let Some(nearer) = stop::refuted(self, &from, critical, work)
                        && nearer.limit < known.limit
                    {
                        *known = nearer;
                    }
                }
                Err(at) => {
                    if let Some(layer) = &under
                        && let Some((found, nearer)) = stop::beside(
                            self,
                            &stop::Reached {
                                layer,
                                trail: &trail,
                            },
                            at,
                            work,
                        )
                        && ceiling.is_none_or(|known| nearer.limit < known.limit)
                    {
                        ceiling = Some(nearer);
                        critical = Some(found);
                    }
                    thick = 0.5 * thick.min(to - reached);
                    let floor = match ceiling {
                        Some(known) => {
                            let left = known.limit - reached;
                            (THIN_UNDER_A_CEILING * left.min(reached)).max(THINNEST * scale)
                        }
                        None => THINNEST * scale,
                    };
                    if thick < floor || work.0 == 0 {
                        return Err(match ceiling {
                            Some(known) => GrowthRefusal::Stops(known.stop(reached)),
                            None => Self::undecided(reached, lift(at)),
                        });
                    }
                }
            }
            if let Some(stop) = ceiling.map(|known| known.stop(reached))
                && stop.is_first()
            {
                return Err(GrowthRefusal::Stops(stop));
            }
        }
    }

    /// The edge's path at the size `low`, which `layer` covers, from its path
    /// at the size `from` where the layer starts: an open edge's two ends, or
    /// a point of a closed one's.
    fn path_at(
        &self,
        low: f64,
        (track, from): (&Track, f64),
        layer: &Layer,
        work: &mut Work,
    ) -> Option<Track> {
        let Some(end) = &track.end else {
            return Some(Track {
                start: layer.cells.first()?.top(&self.pair, low),
                end: None,
            });
        };
        let mut up = |x: &tube::Spot| {
            tube::carry(&self.pair, x.clone(), self.turn, (from, low), work).map(|(_, x)| x)
        };
        Some(Track {
            start: up(&track.start)?,
            end: Some(up(end)?),
        })
    }

    /// The blend itself, over the edge's path `there` at the least size
    /// asked for, and grown through the layers `swept`.
    fn grown_ball(
        &self,
        there: &Track,
        swept: Vec<region::Swept>,
        work: &mut Work,
    ) -> Result<Growth, GrowthRefusal> {
        let (low, high) = (least(self.size), greatest(self.size));
        let last = self
            .layer(there, (low, high), work)
            .map_err(|at| Self::undecided(low, lift(at)))?;
        let (chord, fold) = read::ball(self, &last, work);
        // A band whose contacts meet or that folds is no blend, whatever its
        // far parts do, and is told as that. An open edge's are not read.
        let closed = self.along.to.is_none();
        let stands = chord.is_clear(self.band) && fold.is_clear(self.band);
        if closed && stands {
            apart::of_itself(&self.pair, &swept, &mut Work(apart::CUTS))
                .map_err(|(shown, at)| Self::undecided(shown, at))?;
        }
        let sections = last
            .cells
            .iter()
            .zip(&last.spans)
            .filter_map(|(cell, span)| {
                let (a, b) = span.outer()?;
                let stations = Interval::from_bounds(a, b);
                let x = cell.over(&self.pair, stations, cell.offsets(last.radii));
                let m = tube::jets(&self.pair, x);
                Some(Section {
                    center: boxed(x),
                    contacts: m.map(|j| boxed(x - j.m * self.size)),
                })
            })
            .collect();
        Ok(Growth {
            chord,
            fold,
            sections,
            region: (stands || !closed).then(|| Region {
                pair: self.pair,
                parts: swept.into_iter().flat_map(|layer| layer.parts).collect(),
                size: self.size,
                along: self.along,
                slender: self.extent / greatest(self.size),
            }),
        })
    }

    /// The ceiling a support's own radius is to every ball inside it, where
    /// the growth is asked to go past it. It is still followed as far as it
    /// goes, since most stop sooner.
    fn bore(&self, at: V3) -> Option<Ceiling> {
        let (support, limit) = [0, 1]
            .into_iter()
            .filter_map(|i| Some((i, greatest(self.pair[i].bore()?))))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        (limit <= self.furthest()).then(|| Ceiling {
            kind: GrowthEnd::Headroom { support },
            limit,
            at: point_at(middle(at)),
        })
    }
}
