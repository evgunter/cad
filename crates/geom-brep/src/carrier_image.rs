//! **The image of a carrier on a spline wall** (C2): one function of the
//! carrier, the wall and the band, which reads nothing about the edge's
//! other surface. The trace's certificate, the pcurve mint and the
//! at-rest certificate all call [`carrier_image`], so the same carrier on
//! the same wall has the same image wherever it is asked for, and a
//! stored pcurve is that value remembered.
//!
//! The image is the wall's **foot path** of the carrier, interpolated on
//! the carrier's own knots:
//!
//! - **The chain.** A spline carrier's knot vector, its node grading
//!   included, at the carrier's degree and no lower than
//!   [`IMAGE_DEGREE`]; a knot of a lower-degree carrier keeps its
//!   continuity; a periodic spline's knots are its clamped view's over
//!   the span, the net the edge certificate reads. A closed form (a
//!   line, a conic, a spiric) has no knots, and its chain is
//!   [`CLOSED_FORM_SPANS`] uniform spans of its interval.
//! - **The feet.** One at each Greville abscissa of the chain, so the
//!   interpolant is on the chain's knots exactly. They are the points
//!   of one path, and nothing is stored or passed in to pick it.
//! - **The entry.** The path is entered at one point of the carrier,
//!   a function of the carrier alone and never of the wall's other
//!   sheets, the edge's other surface or anything stored ([`ENTRY`]):
//!   the middle of a spline's knot domain, the middle of a periodic
//!   spline's period, and, for a closed form, which has no domain of its
//!   own, the middle of the interval asked for. There the path's foot is
//!   the wall's one chart point within the band of the carrier, by
//!   `geom`'s all-answers inversion (`NurbsSurface::invert_within`),
//!   which discards a cell of the wall only where its control hull is
//!   farther than the band. No point refuses as the carrier off the wall
//!   there ([`ImageRefusal::OffWall`]); several farther apart than the
//!   band refuse as an ambiguous branch
//!   ([`ImageRefusal::AmbiguousBranch`]). The two chart points of one
//!   point of a seam are one foot, not two.
//!
//!   **What the entry's reading establishes.** One sheet at the entry
//!   makes an `Ok` image sound, since every foot of the path is then held
//!   to the band of the carrier. It does not establish that the wall has
//!   one sheet within the band along the rest of the span: two sheets
//!   that come within the band of each other away from the entry are not
//!   read as ambiguous, and the image follows the one it entered on
//!   (`work/sectarms/a-wall-image-reads-its-branch-as-unique-only-at-its-entry.md`).
//! - **Continuation.** From the entry the path is followed both ways,
//!   each foot the projection's from the last ([`follow`],
//!   `NurbsSurface::project_from_seed`), never the wall's nearest point
//!   found afresh. Every foot stands within the band of the carrier,
//!   decided as limb 1 decides a foot
//!   ([`crate::ssi::certify::off_wall`]), or the step halves. So the
//!   path stays on the sheet of a folded wall it was entered on, and
//!   reaches a closed wall's seam from the side it came by. A path that
//!   still leaves the band is read once more by the inversion, which
//!   answers for every sheet: with no point of the wall within the band
//!   the carrier is off the wall there ([`ImageRefusal::OffWall`], at
//!   the wall's nearest foot's distance, not the lost path's); with one,
//!   the path has lost a wall that is still there
//!   ([`ImageRefusal::Foot`]), or the carrier has passed a seam.
//! - **A side.** The projection is clamped to the wall's rectangle, so
//!   where the carrier runs past a side the path is pressed against it,
//!   and is accepted while the carrier is within the band beyond it.
//!   Where the path lands on the side it has a corner. An image that
//!   rounds the corner within its share of the band stands; one whose
//!   path lands on a side and still misses once the first build's rounds
//!   or knots are spent ([`UNBROKEN_ROUNDS`], [`UNBROKEN_KNOTS`]) is built
//!   again, once, with a break at each landing ([`landing`]), as at a knot
//!   line of the wall. An image that misses there with no landing is
//!   refused as built.
//! - **A seam.** A side the wall closes across is no side of the wall.
//!   A carrier that passes one by more than the band's zero is followed on in the
//!   chart's cover, lap by lap ([`Laps`]): a foot pressed against the seam
//!   is sought again from the seam's other side, in the next lap
//!   ([`settle`]). The image is one curve running on past the seam, and
//!   **breaks where the path crosses it**, with its foot on the seam line,
//!   whether or not the unbroken image misses there: the wall on the two
//!   sides of a seam is two boundary rows, a closure gap apart. The spans
//!   beside a seam may miss by that gap on top of their share, since the
//!   path steps across it; the certificate charges both. Within the zero a
//!   path is pressed against a seam as against any side, so an arc that
//!   ends on a seam, or starts on one, or runs along one, is imaged from
//!   the side it runs on, one image; and in the cover a stretch that stands
//!   past a seam by no more than the image's own share of the band is put
//!   on the seam line ([`settled_on_seams`]).
//! - **The placed copy.** An image in the cover is moved whole laps, so its
//!   point at the middle of the edge's interval lies in the wall's knot
//!   domain: C4's principal window ([`crate::chart_cover`]).
//! - **The miss.** Midway between each pair of feet the image is read
//!   against the path: the distance on the wall between the image's
//!   point and the path's own foot there, continued from the foot
//!   before it ([`miss`]), never a foot searched for from the image.
//!   The carrier's own standoff from the wall is no part of it. A chain
//!   whose every reading is within [`IMAGE_MISS`] of the band's zero is
//!   the image. Otherwise each
//!   knot span holding a larger one takes a knot at its middle, or,
//!   where the path crosses a knot line of the wall there across which
//!   the wall is less smooth than the image, a break at the crossing,
//!   whose foot is put on the line so each span beside it lies in one
//!   cell of the wall ([`crossing`]). The break is the knot at the
//!   image's degree (C⁰), whatever the wall's continuity across the
//!   line: only a knot of full multiplicity has a control point at the
//!   knot, which is what puts the image's point there on the line to
//!   the bit. The feet are followed again, at most [`UNBROKEN_ROUNDS`]
//!   times, and [`IMAGE_ROUNDS`] in a second build. A last build that
//!   still misses refuses, by which of two ends it met ([`Stuck`]). Where
//!   no span can take a knot, more work reads nothing new, and it refuses
//!   on the last round's reading in limb 2's words
//!   ([`ImageRefusal::Miss`]): a sampled reading, not a bound. Where its
//!   rounds or its knots ran out, it says that ([`ImageRefusal::Spent`]),
//!   since what the finer image would miss by was not read.
//!
//! Everything here is the `f64` structure lane (C6): the feet, the
//! knots and the miss are read at the middles of the caller's scalar's
//! brackets. The image is evidence, and what makes it sound is that its
//! consumer bounds `sup_t |S(P(t)) − C(t)|` over the whole span.
//!
//! - **At one wall** (a point scalar, or brackets no wider than rounding)
//!   the carrier and the wall are evaluated at the caller's scalar, so the
//!   image is one per scalar: at `f64` and at `Interval` the middles differ
//!   in the last places, and an image can take a knot at one that it does
//!   not at the other.
//! - **Over a box of width** ([`Boxed`]) the whole search runs at `f64`, on
//!   the carrier and the wall at their numbers' middles. A distance that is
//!   zero at every member is read over the box as `[0, w]`, whose middle
//!   passes no miss below `w/2`, so a search that evaluates over the box
//!   refines an image that fits until its knots run out. The certificate
//!   still reads the image over the box, and it is what holds at every
//!   member.
//!
//!   Whether the wall closes is asked of the box's own wall, before the
//!   search and not at its middles, since it decides on which lap the image
//!   lies.
//!
//!   The middles are no member: two numbers moved by one parameter through
//!   a square of it have middles that belong to no value of it, and a
//!   carrier on its wall at every member may be off it there by the square
//!   of the width. So **a refusal at the middles is not the box's**. The
//!   place where the search stopped is read once over the box, and off the
//!   wall or on two sheets is refused as such only where it is decided
//!   there ([`Boxed::refusal`]). Otherwise the foot path is said not to have
//!   been followed ([`ImageRefusal::Foot`]), which a narrower box may mend.

use geom::{Curve3, NurbsCurve2, NurbsSurface};
use geom_core::scalar_map::{Reads, numbers};
use geom_core::spline::{KnotVector, SpanLocate};
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use geom_core::{Band, Bounds, Decide, Interval, Point2, Point3};

use crate::carrier_net::{CarrierSpan, SpanParam};
use crate::chart_cover::laps::{Laps, NetClosure, laps_of_closed};
use crate::edge_nurbs::CarrierDomainRefusal;
use crate::ssi::ChartAxis;

geom_core::decisions! {
    /// A point's foot on a wall, where its search stopped: whether it is
    /// stationary.
    pub enum WallFoot {
        /// For an edge's point against its chart.
        Chart,
        /// For the carrier image's own reads of the wall.
        Image,
    }
}

/// The image's least degree. A carrier of a higher degree is imaged at
/// its own.
// work-bound: unspendable — no loop: a degree
pub(crate) const IMAGE_DEGREE: usize = 3;

/// The spans of a carrier that has no knots (a line, a conic, a spiric):
/// its chain before any miss asks for more (D9).
// work-bound: unspendable — no loop: the spans that a chain starts with, and the image turns on how many
pub(crate) const CLOSED_FORM_SPANS: usize = 8;

/// The share of `band.zero()` a chain's miss of the foot path, read
/// midway between its feet, must fall within: the certificate's hull
/// reads the miss between those midpoints too, and over-reads it.
pub(crate) const IMAGE_MISS: f64 = 1.0 / 16.0;

/// What an image's rounds are counted in, whichever build spends them.
const ROUNDS: Counted = Counted {
    name: "image_rounds",
    unit: "rounds of knot insertion in the wall's image",
};

/// What an image's knots are counted in, whichever build adds them.
const KNOTS: Counted = Counted {
    name: "image_knots",
    unit: "knots added to the wall's image",
};

/// The most rounds of knot insertion (D9) in the first build, which takes
/// no break where the path lands on a side. Each halves the spans that
/// miss, so the last round's are `2⁻²⁴` of the chain's.
///
/// **What spending it does is the path's to say**, and
/// [`UNBROKEN_KNOTS`]'s alike (`docs/DESIGN.md` `[failure]`):
///
/// - Where the path lands on a side, it picks the image that breaks
///   at its landings, built under [`IMAGE_ROUNDS`]. That one waits because a
///   break at every landing makes edges refuse that certify: limb 3 links no
///   tube along a side of the wall
///   (`work/sectarms/a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12.md`).
/// - Where the path lands nowhere, there is no second build, and it ends
///   as [`IMAGE_ROUNDS`] does.
// work-bound: construction — the image that breaks at the path's landings is built in this one's place; where the path lands nowhere it refuses
pub(crate) const UNBROKEN_ROUNDS: Cap = Cap::new(&ROUNDS, 24);

/// The most knots the first build adds to its chain's (D9): spending
/// it does what spending [`UNBROKEN_ROUNDS`] does.
// work-bound: construction — as `UNBROKEN_ROUNDS`: the image that breaks at the landings, or a refusal where there are none
pub(crate) const UNBROKEN_KNOTS: Cap = Cap::new(&KNOTS, 4096);

/// The most rounds of knot insertion (D9) in the second build, which
/// breaks at the path's landings. Each halves the spans that miss, so the
/// last round's are `2⁻²⁴` of the chain's.
///
/// Spending it refuses the image. Where the carrier was a candidate for a
/// section's branch between known ends, the branch is then marched and that
/// carrier is stored (`ssi::ends`), so the count can pick the carrier.
// work-bound: construction — a branch between known ends is marched in place of the carrier that has no image (`ssi::ends`), and everywhere else it refuses as `WallImageStop::Spent`
pub(crate) const IMAGE_ROUNDS: Cap = Cap::new(&ROUNDS, 24);

/// The most knots the second build adds to its chain's (D9): spending
/// it does what spending [`IMAGE_ROUNDS`] does.
// work-bound: construction — as `IMAGE_ROUNDS`: the marched branch in the carrier's place, or a refusal as `WallImageStop::Spent`
pub(crate) const IMAGE_KNOTS: Cap = Cap::new(&KNOTS, 4096);

/// The unit fraction of the carrier's own extent the foot path is
/// entered at (D9), its middle ([`entry_fraction`]): of a spline's knot
/// domain, which is the span its image is on; of a periodic spline's
/// period, whichever interval of it an edge spans; and of the interval
/// asked for where the carrier is a closed form (a line, a conic, a
/// spiric), which has no domain of its own, so two edges on one such
/// carrier enter at different points of it.
const ENTRY: f64 = 0.5;

/// How deep a step of the foot path is halved ([`follow`], D9) where the
/// foot the projection reaches from the last is off the carrier past
/// the band, which is what keeps the path on its own sheet where a
/// whole step would land on another, or where the projection does not
/// settle.
///
/// Spent short of a break ([`crossing`], [`landing`]), it leaves the span
/// its middle knot in the break's place, and spent on the path itself the
/// refusal can be one that a trace answers with a finer fit
/// (`ssi::certify::located_image_refusal`).
// work-bound: construction — a span takes its middle knot in the place of a break not found; spent on the path itself, it refuses
const FOLLOW_HALVINGS: u32 = 16;

/// How many halvings place a path's crossing of a wall's knot line
/// ([`crossing`]), or its landing on a side ([`landing`]), and so the
/// resolution a break is placed to: `2⁻⁶⁰` of the span between the two
/// feet, or adjacent floats where those come first (D9).
///
/// The count is that resolution, and the end reached is the break.
// work-bound: construction — the end reached is the break
const CROSSING_HALVINGS: u32 = 60;

/// How near a chain's knot, on the unit interval, a break of the path
/// is that knot's ([`crossing`]).
const CREASE_SNAP: f64 = 1e-13;

/// **Where and why a wall's image of a carrier stopped**, as every
/// lane's refusal carries it: the carrier's parameter and the length
/// the reading turned on, or the bound on its work that ran out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WallImageStop {
    /// The carrier stands off the wall past the tolerance band: no point
    /// of the wall is within the band of it, or, where `every_sheet` is
    /// false, none the wall's search read, which left a stretch of the
    /// wall within the band unsettled.
    OffWall {
        /// The carrier's parameter there.
        t: f64,
        /// The wall's distance from the carrier there, in metres
        /// ([`ImageRefusal::OffWall`]'s).
        distance: f64,
        /// What limb 1's classifier saw of that distance.
        margin: geom_core::MarginDiag,
        /// Whether the wall's search read every sheet there
        /// ([`ImageRefusal::OffWall`]'s).
        every_sheet: bool,
    },
    /// Several points of the wall lie within the band's far edge of the
    /// carrier, farther apart than the band's zero: sheets of the wall
    /// farther apart than the tolerance and within its band's reach.
    AmbiguousBranch {
        /// The carrier's parameter there.
        t: f64,
        /// The largest distance between two of them, in metres.
        apart: f64,
    },
    /// The image was still being refined when its rounds or its knots ran
    /// out: a limit of the kernel's, and no reading of where the carrier
    /// lies ([`geom_core::ladder::Refusal::Unsettled`]).
    Spent(RanOut),
}

impl core::fmt::Display for WallImageStop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OffWall {
                t,
                distance,
                every_sheet: true,
                ..
            } => write!(
                f,
                "at its parameter {t:e} the carrier stands {distance:e} m off the wall, past the \
                 tolerance band, so it has no image on it"
            ),
            Self::OffWall {
                t,
                distance,
                every_sheet: false,
                ..
            } => write!(
                f,
                "at its parameter {t:e} the carrier stands {distance:e} m off the foot its path \
                 followed on the wall, past the tolerance band, and the wall's search within the \
                 band read no other point of it but left a stretch unsettled, so it has no image \
                 the wall is read to hold"
            ),
            Self::AmbiguousBranch { t, apart } => write!(
                f,
                "at its parameter {t:e} the wall has several points within the tolerance band \
                 of the carrier, {apart:e} m apart (sheets of the wall farther apart than the \
                 tolerance and nearer than its band's far edge reaches), so the carrier has no \
                 one image on it"
            ),
            Self::Spent(out) => write!(
                f,
                "the image was still being refined towards the carrier's path on the wall when {out}"
            ),
        }
    }
}

/// How a refusal for an ambiguous branch ends
/// ([`crate::ssi::SsiError::ending`]): in the tolerance's own lever. The
/// refusal is read where a second sheet of the wall is within the band's
/// far edge of the carrier and farther from the first than the band's
/// zero, so a tolerance merely finer than the sheets' distance does not
/// end it: the band's far edge has to fall below that distance.
pub const AMBIGUOUS_BRANCH_ENDING: &str = "Recourse: name a tolerance whose band's far edge is \
     below the distance between the wall's sheets, or move the sheets apart";

/// Why a carrier has no image on a wall.
#[derive(Debug)]
pub(crate) enum ImageRefusal {
    /// The carrier's interval is not one the knot door accepts.
    CarrierDomain(CarrierDomainRefusal),
    /// The foot path could not be read at the carrier's parameter `t`.
    /// Along the path, the projection did not settle there from the last
    /// foot at any halving of the step, or it settled off the carrier
    /// past the band while the wall has a point within the band there:
    /// the path lost a wall that is still under the carrier (round a
    /// fold tighter than a halved step, or beside another sheet). At the
    /// entry, the inversion did not answer: it was refused (its cell
    /// budget, or a coordinate that is not finite), or it left unsettled
    /// a stretch of the wall within the band that it read no foot in,
    /// where a sheet of the wall may stand unread (a crease of the wall
    /// is one,
    /// `work/sectarms/a-wall-image-refuses-a-carrier-along-a-crease-of-its-wall.md`).
    /// Over a box of width, the search at its middles found no image, and
    /// where it stopped the box decides nothing ([`Boxed::refusal`]).
    Foot {
        /// The parameter the path stopped short of.
        t: f64,
        /// The chain's foot it stopped short of: at the entry, the first
        /// at or past it.
        node: u32,
        /// `|S − P|` at the last iterate (NaN when poisoned or never
        /// read).
        last_distance: f64,
    },
    /// The carrier stands off the wall past the band at the parameter
    /// `t`: no point of the wall, on any sheet, is within the band of it
    /// there, by the all-answers inversion; or, where `every_sheet` is
    /// false, the path's own foot stands off past the band and the
    /// inversion read no other foot within the band but left a stretch
    /// of the wall there unsettled ([`stopped`]).
    OffWall {
        /// The parameter nearest the entry where the path left the band.
        t: f64,
        /// The distance there, as limb 1 decides it
        /// ([`crate::ssi::certify::off_wall`]).
        read: Box<crate::ssi::SsiError>,
        /// The wall's distance from the carrier at `t`, in metres: its
        /// nearest foot's, over every sheet ([`standoff`]), never the
        /// distance of a foot the lost path happened to land on. Where
        /// that is not read, the band's far edge, which the wall is
        /// proved farther than.
        distance: f64,
        /// Every parameter the path was read at where no point of the
        /// wall is within the band of the carrier, `t` among them: where
        /// a caller that can refine the carrier refines it.
        all: Vec<f64>,
        /// Whether the inversion read every sheet at `t`: false where it
        /// left a stretch unsettled.
        every_sheet: bool,
    },
    /// Several points of the wall lie within the band of the carrier at
    /// the parameter `t`, farther apart than the band: sheets of the
    /// wall the band does not tell apart, and no one path. Read at the
    /// entry alone (module docs).
    AmbiguousBranch {
        /// The parameter.
        t: f64,
        /// The largest distance between two of them, in metres.
        apart: f64,
    },
    /// The interpolation through the feet refused.
    Fit,
    /// The image still missed the carrier's foot path where no span of it
    /// could take a knot. The refusal is in limb 2's words
    /// ([`crate::ssi::certify::image_miss`]) and carries the largest
    /// miss the last round sampled midway between its feet: a sampled
    /// reading, not a bound on the image's miss, and not a verdict of
    /// the certificate's limb 2, which was never run.
    Miss(crate::ssi::SsiError),
    /// The image still missed the carrier's foot path, and had spans to
    /// refine, when the last build's rounds or knots ran out.
    Spent(RanOut),
}

/// **A lane's vocabulary for an image's refusal**: the words every
/// reader of the image states, each handed all the refusal carries.
/// [`ImageRefusal::into_lane`] is the one conversion; a lane that drops
/// a datum does so here, where its word is written.
pub(crate) trait ImageLane: Sized {
    /// The carrier's interval is not one the knot door accepts.
    fn carrier_domain(refusal: CarrierDomainRefusal) -> Self;
    /// The foot path stopped short of the carrier's parameter `t`, at
    /// the chain's foot `node`.
    fn foot(t: f64, node: u32, last_distance: f64) -> Self;
    /// The image stopped where and why `stop` says: off the wall, at an
    /// ambiguous branch, or with its work run out.
    fn stop(stop: WallImageStop) -> Self;
    /// The carrier's distance from the wall could not be read (poison):
    /// limb 1's refusal of the reading.
    fn unread(read: crate::ssi::SsiError) -> Self;
    /// The interpolation through the feet refused.
    fn fit() -> Self;
    /// The image missed where it could be refined no further: the sampled
    /// reading, in limb 2's words.
    fn miss(read: crate::ssi::SsiError) -> Self;
}

impl ImageRefusal {
    /// This refusal in a lane's vocabulary ([`ImageLane`]): the trace's,
    /// the mint's and rest's are all read through this one match. (The
    /// trace locates a carrier off its wall first, at every parameter of
    /// `all`: `ssi::certify::located_image_refusal`.)
    pub(crate) fn into_lane<E: ImageLane>(self) -> E {
        match self {
            Self::CarrierDomain(refusal) => E::carrier_domain(refusal),
            Self::Foot {
                t,
                node,
                last_distance,
            } => E::foot(t, node, last_distance),
            Self::OffWall {
                t,
                read,
                distance,
                every_sheet,
                ..
            } => match *read {
                crate::ssi::SsiError::CertificateLimb { margin, .. } => {
                    E::stop(WallImageStop::OffWall {
                        t,
                        distance,
                        margin,
                        every_sheet,
                    })
                }
                read => E::unread(read),
            },
            Self::AmbiguousBranch { t, apart } => {
                E::stop(WallImageStop::AmbiguousBranch { t, apart })
            }
            Self::Fit => E::fit(),
            Self::Miss(read) => E::miss(read),
            Self::Spent(out) => E::stop(WallImageStop::Spent(out)),
        }
    }
}

/// A carrier read for its image, over its certificate's span
/// ([`crate::carrier_net::carrier_span`]): its point at a station, and what
/// of it the image is built on.
struct Read<'a, T: geom_core::Real> {
    station: &'a dyn Fn(Station) -> Point3<T>,
    domain: (f64, f64),
    degree: usize,
    /// The chain before any miss asks for more ([`chain`]).
    chain: Option<Vec<f64>>,
    /// Where the path is entered ([`entry_fraction`]).
    enter: f64,
    /// Whether the wall closes in a channel ([`crate::spline_net_closes`]):
    /// at one wall it is asked where the path comes to a side, and over a box
    /// it is the caller's wall's answer, never the middles'.
    closes: &'a dyn Fn(ChartAxis) -> bool,
}

/// A station of a carrier's span: one of its ends, or a parameter between.
#[derive(Clone, Copy)]
enum Station {
    Start,
    Stop,
    At(f64),
}

/// `carrier`'s point at a station of `span`.
fn station_on<T: SpanLocate<Value = T>>(
    carrier: &Curve3<T>,
    span: CarrierSpan<T>,
    at: Station,
) -> Point3<T> {
    let [start, stop] = span.ends;
    match at {
        Station::Start => start,
        Station::Stop => stop,
        Station::At(t) => SpanParam::Place(t),
    }
    .on(carrier)
}

impl<T: geom_core::Real> Read<'_, T> {
    /// The carrier's point at the unit fraction `at` of its span: at the
    /// span's own ends, and elsewhere at the place `at` names (a foot
    /// path's fraction, a Greville station, a halving iterate of a
    /// crossing or a landing). A fraction past the span (a periodic
    /// carrier's entry, [`entry_fraction`]) is read where it is.
    fn point(&self, at: f64) -> Point3<T> {
        (self.station)(if at == 0.0 {
            Station::Start
        } else if at == 1.0 {
            Station::Stop
        } else {
            Station::At(self.param(at))
        })
    }

    /// The carrier's parameter at the unit fraction `at` of its span.
    fn param(&self, at: f64) -> f64 {
        let (t0, t1) = self.domain;
        t0 + (t1 - t0) * at
    }
}

/// A wall as the path reads it: its net, and the laps of the channels the
/// path is followed past the seams of ([`Laps`]), none of which a path that
/// passes no seam asks for. The path's chart points are in the cover along
/// those channels and in the knot domain along the others.
struct Wall<'a, T: geom_core::Real> {
    net: &'a NurbsSurface<T>,
    laps: [Option<Laps>; 2],
}

// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// wall as the foot path reads it, lap by lap past a seam, at carrier_image's bound; decides nothing
impl<'a, T: Decide + Bounds> Wall<'a, T> {
    /// The wall on its knot rectangle alone.
    fn on_rectangle(net: &'a NurbsSurface<T>) -> Self {
        Self {
            net,
            laps: [None; 2],
        }
    }

    /// The wall with every channel it `closes` in read in the cover.
    fn in_cover(net: &'a NurbsSurface<T>, closes: &dyn Fn(ChartAxis) -> bool) -> Self {
        Self {
            net,
            laps: [ChartAxis::U, ChartAxis::V]
                .map(|axis| closes(axis).then(|| laps_of_closed(net, axis)).flatten()),
        }
    }

    /// The chart point's lap in each channel, zero where it has none.
    fn lap(&self, uv: [f64; 2]) -> [i32; 2] {
        core::array::from_fn(|k| self.laps[k].map_or(0, |l| l.lap(uv[k])))
    }

    /// The chart point of the laps `n` in the knot domain.
    fn base(&self, uv: [f64; 2], n: [i32; 2]) -> [f64; 2] {
        core::array::from_fn(|k| self.laps[k].map_or(uv[k], |l| l.base(uv[k], n[k])))
    }

    /// The knot domain's chart point in the laps `n`.
    fn lifted(&self, uv: [f64; 2], n: [i32; 2]) -> [f64; 2] {
        core::array::from_fn(|k| self.laps[k].map_or(uv[k], |l| l.lifted(uv[k], n[k])))
    }

    /// The wall's point at a chart point of the path, a foot or a foot put
    /// on a seam's line: read for how far apart two such points stand, in
    /// `f64`, to place the image its certificate then decides.
    fn point(&self, uv: Point2<f64>) -> Point3<T>
    where
        T: geom_core::CertifiedEnclosure,
    {
        let uv = [uv.x, uv.y];
        let [u, v] = self.base(uv, self.lap(uv));
        self.net.eval_at(u, v)
    }

    /// The sides the path is held to: the wall's rectangle, less the sides
    /// it is followed across.
    fn sides(&self) -> [(f64, f64); 2] {
        let sides = rectangle(self.net);
        core::array::from_fn(|k| match self.laps[k] {
            Some(_) => (f64::NEG_INFINITY, f64::INFINITY),
            None => sides[k],
        })
    }

    /// The seam line of the channel `axis` strictly between two feet, the
    /// one nearest the first.
    fn seam_between(&self, axis: usize, a: &Foot, b: &Foot) -> Option<f64> {
        let laps = self.laps[axis]?;
        let (x, y) = (a.along(axis), b.along(axis));
        let line = if x < y {
            laps.line(laps.lap(x) + 1)
        } else {
            let n = laps.lap(x);
            laps.line(if laps.line(n) == x { n - 1 } else { n })
        };
        ((x < line && line < y) || (y < line && line < x)).then_some(line)
    }

    /// The feet at which the path crosses a seam: on the line, with the path
    /// to either side of it on either side of the line (the unit fraction,
    /// the channel and the line). A path that runs along the line between
    /// its two sides crosses where it comes to it and where it leaves.
    fn crossed_at(&self, feet: &[Foot]) -> Vec<(f64, usize, f64)> {
        let mut out = Vec::new();
        for axis in 0..2 {
            let Some(laps) = self.laps[axis] else {
                continue;
            };
            let side = |f: &Foot, line: f64| f.along(axis).partial_cmp(&line);
            let mut i = 0;
            while i < feet.len() {
                let x = feet[i].along(axis);
                let line = laps.line(laps.lap(x));
                let run = feet[i..].iter().take_while(|f| f.along(axis) == x).count();
                let next = i + run;
                if x == line
                    && i > 0
                    && next < feet.len()
                    && side(&feet[i - 1], line) != side(&feet[next], line)
                {
                    out.push((feet[i].at, axis, line));
                    if run > 1 {
                        out.push((feet[next - 1].at, axis, line));
                    }
                }
                i = next;
            }
        }
        out
    }

    /// The closure gap a span beside the feet may miss by, in metres: that
    /// of each channel one of them stands on a seam of.
    fn gap(&self, feet: [&Foot; 2]) -> f64 {
        (0..2)
            .filter_map(|axis| {
                let laps = self.laps[axis]?;
                feet.iter()
                    .any(|f| {
                        let x = f.along(axis);
                        laps.line(laps.lap(x)) == x
                    })
                    .then_some(laps.gap)
            })
            .sum()
    }
}

/// A foot of the path: the unit fraction of the carrier's span, the
/// wall's chart point there, and the carrier's distance from it.
#[derive(Clone, Copy, Debug)]
struct Foot {
    at: f64,
    uv: Point2<f64>,
    standoff: f64,
}

impl Foot {
    /// Its chart coordinate along the channel `axis` (`0` for `u`).
    fn along(&self, axis: usize) -> f64 {
        if axis == 0 { self.uv.x } else { self.uv.y }
    }

    /// The foot put on the line `k` of the channel `axis`.
    fn on_line(self, axis: usize, k: f64) -> Self {
        let uv = if axis == 0 {
            Point2::new(k, self.uv.y)
        } else {
            Point2::new(self.uv.x, k)
        };
        Self { uv, ..self }
    }
}

/// How many ulps of a wall point's largest coordinate a length there is
/// resolved to ([`resolution`]): a miss under it asks no knot
/// ([`miss`]), since the two wall points it is read between are each
/// evaluated no finer. A rounding charge, owed a re-posing
/// (`work/sectarms/the-wall-images-foot-resolution-counts-ulps-at-the-walls-point.md`).
const RESOLUTION_ULPS: f64 = 64.0;

/// The length `f64` resolves at the wall point `p`
/// ([`RESOLUTION_ULPS`]).
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// length f64 resolves at a wall point, read off its coordinates' middles, at carrier_image's bound;
// decides nothing
fn resolution<T: Decide + Bounds>(p: Point3<T>) -> f64 {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    RESOLUTION_ULPS * f64::EPSILON * mid(p.x).abs().max(mid(p.y).abs()).max(mid(p.z).abs())
}

/// **The wall's foot of the carrier's point at `at`, from the seed `uv`**:
/// Newton's run in the seed's lap, carried past the seams the wall closes at
/// into the next one ([`NurbsSurface::project_across`]), its best iterate
/// read as a foot at the band ([`wall_foot`]). A carrier on the seam is as
/// near from both sides, and keeps the seam line it was reached at.
///
/// # Errors
///
/// The best iterate's distance (NaN where the run held none), where it
/// does not read as a foot.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: one
// foot of the path, the wall evaluated at the caller's scalar and its distance's middle read, at
// carrier_image's bound; decides on no bracket
fn settle<T>(
    read: &Read<'_, T>,
    wall: &Wall<'_, T>,
    band: Band,
    at: f64,
    seed: Point2<f64>,
) -> Result<Foot, f64>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let mut lap = wall.lap([seed.x, seed.y]);
    let [u, v] = wall.base([seed.x, seed.y], lap);
    let closed = wall.laps.map(|laps| laps.is_some());
    let (run, carried) = wall.net.project_across(read.point(at), (u, v), closed);
    for (lap, carried) in lap.iter_mut().zip(carried) {
        *lap += carried;
    }
    let reached = run.best.map_or(f64::NAN, |best| mid(best.distance));
    let foot = wall_foot(band, WallFoot::Image)(run).ok_or(reached)?;
    let [u, v] = wall.lifted([foot.u, foot.v], lap);
    Ok(Foot {
        at,
        uv: Point2::new(u, v),
        standoff: mid(foot.distance),
    })
}

/// **A Newton run on the wall read as a foot at `band`**: the one reading
/// of the wall's inversion and projection runs, which the path's feet,
/// the all-answers inversion's cells and the chart foot
/// ([`crate::edge_nurbs::chart_foot`]) take, under `row`. A foot where
/// the reading door reads one ([`crate::stopped_foot::foot`]), and a best
/// iterate pressed against a side of the wall's rectangle whose free
/// residual decides zero and whose fall decides nothing into the
/// rectangle ([`crate::stopped_foot::foot_pressed`]): a foot on the side
/// whose distance falls out of the rectangle by less than the band's
/// escalation, which the door leaves unread (a fall of `−1.5e-9` m at the
/// default band, between its zero and its escalation). A best iterate on
/// a side whose distance falls into the rectangle, or whose free residual
/// is not zero, is no foot.
pub(crate) fn wall_foot<N: geom_core::decision::Names, T: Decide>(
    band: Band,
    row: N,
) -> impl Fn(geom::SurfaceProjectionRun<T>) -> Option<geom::SurfaceProjection<T>> {
    move |run| {
        crate::stopped_foot::foot_pressed(run, band, row)
            .ok()
            .map(crate::stopped_foot::Foot::into_iterate)
    }
}

/// A bracket's middle, the `f64` structure every helper here reads;
/// decides nothing. NaN where there is none.
fn mid<T: Decide>(x: T) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// **An image proposed, sealed with the readings that placed it**: the feet
/// that a search came to on the wall ([`WallFoot::Image`]), and whether the
/// wall closes where its path came to a side. How many it reads is its route,
/// and differs between a box and a member, so by ERROR-DESIGN E6 ("a reader
/// that tries several sufficient readings owns its attempts") they leave
/// nothing where the image's certificate holds (ledger row F100 has the
/// argument). That the wall closes decides on which lap the image lies, and
/// the certificate asks it of both channels at every member
/// (`chart_cover::laps::NetClosure`), so it stands on the record whatever the
/// search asked. Where the certificate refuses, all of it stands. A search that
/// proposes no image has left it already ([`Self::of`]), being all that its
/// refusal rests on.
///
/// **The image comes out by [`Self::settle`]**, with its certificate, or by
/// [`Self::uncertified`], what placed it on the record. Dropped with neither,
/// that stands too, as `geom_core::k_stats::OpenRuns` does; it is not that
/// holder, whose runs that are passed leave their verdicts.
#[must_use = "an image and what placed it reach no caller until its certificate settles them"]
#[derive(Debug)]
pub(crate) struct Proposed<I> {
    image: I,
    placed: Placed,
}

/// The run that placed an image, `None` once it is settled. Dropped before
/// that, it stands, as `k_stats::OpenRuns` does.
#[derive(Debug)]
struct Placed(Option<geom_core::k_stats::Sealed<()>>);

impl Placed {
    /// The image's certificate holds at every member: what placed it leaves.
    fn left(mut self) {
        if let Some(run) = self.0.take() {
            run.dropped_under("F100");
        }
    }
}

impl Drop for Placed {
    fn drop(&mut self) {
        if let Some(run) = self.0.take() {
            run.splice();
        }
    }
}

impl<I> Proposed<I> {
    /// The image that `search` finds, sealed with what the search read.
    ///
    /// # Errors
    ///
    /// `search`'s refusal, its readings on the record.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door: a refused search's readings are spliced whole, and a found image's leave with its certificate (`Proposed::settle`)"
    )]
    fn of(search: impl FnOnce() -> Result<I, ImageRefusal>) -> Result<Self, ImageRefusal> {
        let mut found = None;
        let placed = geom_core::k_stats::sealed(|| found = Some(search()));
        match found {
            Some(Ok(image)) => Ok(Self {
                image,
                placed: Placed(Some(placed)),
            }),
            Some(Err(refusal)) => {
                placed.splice();
                Err(refusal)
            }
            None => unreachable!("a sealed run has run"),
        }
    }

    /// An image that no search placed, or none at all: it has no readings.
    pub(crate) fn unsearched(image: I) -> Self {
        Self {
            image,
            placed: Placed(None),
        }
    }

    /// The image in another form, with the readings that placed it.
    pub(crate) fn map<J>(self, f: impl FnOnce(I) -> J) -> Proposed<J> {
        Proposed {
            image: f(self.image),
            placed: self.placed,
        }
    }

    /// The image alone, for a door that hands it on with no certificate:
    /// what placed it is on the record.
    pub(crate) fn uncertified(self) -> I {
        self.image
    }

    /// **The image with the certificate that `certify` gives it**, what
    /// placed it dropped where that holds (ledger row F100) and on the record,
    /// ahead of what the certificate read, where it refuses.
    ///
    /// # Errors
    ///
    /// `certify`'s refusal.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door: the certificate's run, held until what placed the image has gone before it or left, and spliced whole"
    )]
    pub(crate) fn settle<R, E>(
        self,
        certify: impl FnOnce(&I) -> Result<R, E>,
    ) -> Result<(I, R), E> {
        let Self { image, placed } = self;
        let certified = geom_core::k_stats::sealed(|| certify(&image));
        let holds = certified.look().is_ok();
        #[cfg(test)]
        let holds = crate::pcurve_cache::mutants::feet_leave(holds);
        if holds {
            placed.left();
        } else {
            drop(placed);
        }
        certified.splice().map(|r| (image, r))
    }
}

/// The images alone, for rows that read their structure and certify nothing.
#[cfg(test)]
pub(crate) mod alone {
    use super::{Band, Curve3, ImageRefusal, Images, NurbsCurve2, NurbsSurface, Proposed};

    /// [`super::carrier_image`]'s image.
    pub(crate) fn carrier_image(
        carrier: &Curve3<f64>,
        params: (f64, f64),
        wall: &NurbsSurface<f64>,
        band: Band,
    ) -> Result<NurbsCurve2<f64>, ImageRefusal> {
        super::carrier_image(carrier, params, wall, band).map(image)
    }

    /// [`super::carrier_images`]' images.
    pub(crate) fn carrier_images(
        carrier: &Curve3<f64>,
        params: (f64, f64),
        walls: (&NurbsSurface<f64>, &NurbsSurface<f64>),
        band: Band,
    ) -> Result<Images, ImageRefusal> {
        super::carrier_images(carrier, params, walls, band).map(image)
    }

    /// The image of a proposal, its readings on the record.
    pub(crate) fn image<I>(proposed: Proposed<I>) -> I {
        proposed.image
    }
}

/// **The image of `carrier` on `wall`** (module docs), on the carrier's
/// certificate span ([`crate::carrier_net::carrier_span`]). It is `f64`:
/// a proposal, which its consumer enters at its own scalar through the
/// net entry ([`geom_core::solved::admit_net`]) under the certificate
/// that admits it.
///
/// # Errors
///
/// [`ImageRefusal`].
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// image of every carrier on a spline chart, which the trace, the pcurve mint and the edge
// certificate read, at chart_image's bound; necessity in geom-core real.rs
pub(crate) fn carrier_image<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<Proposed<NurbsCurve2<f64>>, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    Proposed::of(|| {
        let (image, (t0, t1)) = on_unit(carrier, params, wall, band)?;
        image
            .on_domain(t0, t1)
            .map_err(|e| domain_refusal(t0, t1, &e))
    })
}

/// A curve's images on two walls, in the walls' order.
type Images = (NurbsCurve2<f64>, NurbsCurve2<f64>);

/// **The images of `carrier` on two walls**, each [`carrier_image`]'s
/// and then written on the union of the two's knots (evaluation-invariant
/// in ℝ), so the two-chart tube reads them span for span.
///
/// # Errors
///
/// [`ImageRefusal`], the first wall's first.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// spline pair's two images on the union of their knots, at carrier_image's bound; reads no bracket
// of its own
pub(crate) fn carrier_images<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    (a, b): (&NurbsSurface<T>, &NurbsSurface<T>),
    band: Band,
) -> Result<Proposed<Images>, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    Proposed::of(|| {
        let (pa, (t0, t1)) = on_unit(carrier, params, a, band)?;
        let (pb, _) = on_unit(carrier, params, b, band)?;
        let both = NurbsCurve2::refine_to_union([&pa, &pb]).map_err(|_| ImageRefusal::Fit)?;
        let [pa, pb] = <[_; 2]>::try_from(both).map_err(|_| ImageRefusal::Fit)?;
        let lift =
            |p: NurbsCurve2<f64>| p.on_domain(t0, t1).map_err(|e| domain_refusal(t0, t1, &e));
        Ok((lift(pa)?, lift(pb)?))
    })
}

fn domain_refusal(t0: f64, t1: f64, e: &geom_core::spline::SplineError) -> ImageRefusal {
    ImageRefusal::CarrierDomain(CarrierDomainRefusal::of(t0, t1, e))
}

/// The image on the unit interval, in `f64`, and the carrier's span it
/// is re-expressed on: built on the wall's knot rectangle, and in its
/// cover where the path passes a seam (module docs), placed by its point
/// at the middle of `params`.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// helper of carrier_image's one body, at its bound; reads the carrier's span through its middles
// and decides nothing
fn on_unit<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<(NurbsCurve2<f64>, (f64, f64)), ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let span = crate::carrier_net::carrier_span(carrier, params);
    let domain = span.domain;
    let (t0, t1) = domain;
    // The domain door, asked before any foot: a width that overflows
    // would otherwise reach the path as NaN parameters and refuse as a
    // foot, hiding the carrier's own fault behind the projection's.
    KnotVector::unit_segment(core::num::NonZeroUsize::MIN)
        .on_domain(t0, t1)
        .map_err(|e| domain_refusal(t0, t1, &e))?;
    let (degree, enter) = (chain_degree(carrier), entry_fraction(carrier, domain));
    let chain = chain(carrier, params, domain);
    let middle = (geom::mid_param(mid(params.0), mid(params.1)) - t0) / (t1 - t0);
    let middle = middle.clamp(0.0, 1.0);
    let Some(boxed) = Boxed::of(carrier, params, wall, t0 + (t1 - t0) * enter) else {
        let read = Read {
            station: &|at| station_on(carrier, span, at),
            domain,
            degree,
            chain,
            enter,
            closes: &|axis| crate::spline_net_closes(wall, axis, band),
        };
        return Ok((searched(&read, wall, middle, band)?, domain));
    };
    let closure = NetClosure::of(wall, band);
    let read = Read {
        station: &|at| boxed.middle(at),
        domain,
        degree,
        chain,
        enter,
        closes: &|axis| closure.along(axis),
    };
    match aside(|| searched(&read, &boxed.flat, middle, band)) {
        Ok(image) => Ok((image, domain)),
        Err(refusal) => Err(boxed.refusal(refusal, band)),
    }
}

/// The image on the unit interval of the carrier `read` on `wall`: on the
/// wall's rectangle, and in its cover where the path passes a seam.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// helper of carrier_image's one body, at its bound; decides nothing
fn searched<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    middle: f64,
    band: Band,
) -> Result<NurbsCurve2<f64>, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let refused = |halt| match halt {
        Halt::Refused(refusal) => refusal,
        // In the cover no seam is a side, so no path halts at one.
        Halt::Seam => unreachable!("a path in the cover passes its wall's seams"),
    };
    match build(read, &Wall::on_rectangle(wall), band) {
        Ok(image) => Ok(image),
        Err(Halt::Seam) => {
            let cover = Wall::in_cover(wall, read.closes);
            let image = build(read, &cover, band).map_err(refused)?;
            Ok(placed(&image, &cover, middle))
        }
        Err(halt) => Err(refused(halt)),
    }
}

/// The answer of a search that places an image over a box, without what it
/// read: a foot at the box's middles is a verdict about a carrier and a wall
/// that no member need have, so it speaks for none, whatever the search or
/// the image's certificate comes to. (A member's own feet stand where it
/// refuses, since that refusal rests on them.)
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F100): what a search over a box read to place an image, which no answer rests on"
)]
fn dropped<R>(search: geom_core::k_stats::Sealed<R>) -> R {
    search.dropped_under("F100")
}

/// `search`, run at a box's middles and [`dropped`].
fn aside<R>(search: impl FnOnce() -> R) -> R {
    dropped(geom_core::k_stats::sealed(search))
}

/// **A carrier and its wall over a box of width**, and the middles the image
/// is searched for at (module docs, "Over a box").
struct Boxed {
    carrier: Curve3<Interval>,
    params: (Interval, Interval),
    wall: NurbsSurface<Interval>,
    /// The spline carrier's net and the wall's, at their brackets' middles.
    net: Option<Curve3<f64>>,
    flat: NurbsSurface<f64>,
    /// The parameter the path is entered at.
    enter: f64,
}

impl Boxed {
    /// The two as brackets, where one of their numbers is wider than
    /// rounding leaves a member's ([`RESOLUTION_ULPS`]); `None` at a point
    /// scalar, and where none is.
    ///
    /// Which of the two searches runs is the route, and no answer rests on
    /// it: the image is judged by its certificate either way.
    // bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
    // width of the box an image is searched for over, at carrier_image's bound; picks where the search
    // reads and decides nothing
    fn of<T>(
        carrier: &Curve3<T>,
        params: (T, T),
        wall: &NurbsSurface<T>,
        enter: f64,
    ) -> Option<Self>
    where
        T: Decide + Bounds + geom_core::CertifiedEnclosure,
    {
        if T::WITNESS == geom_core::Witness::Inexact {
            return None;
        }
        let ends = (params.0.bracket_read(), params.1.bracket_read());
        let (carrier, wall) = (carrier.read_brackets(), wall.read_brackets());
        let wide = |numbers: Vec<Interval>| {
            let ends = || numbers.iter().filter_map(|x| x.ends());
            let most = ends().map(|e| e.mag()).fold(0.0, f64::max);
            ends().any(|e| e.hi() - e.lo() > RESOLUTION_ULPS * f64::EPSILON * most)
        };
        if !(wide(numbers(&carrier)) || wide(numbers(&wall)) || wide(vec![ends.0, ends.1])) {
            return None;
        }
        let net = match &carrier {
            Curve3::Nurbs(net) => Some(Curve3::Nurbs(net.bracket_middles())),
            _ => None,
        };
        let flat = wall.bracket_middles();
        Some(Self {
            carrier,
            params: ends,
            wall,
            net,
            flat,
            enter,
        })
    }

    /// The carrier's point over the box.
    fn point(&self, at: Station) -> Point3<Interval> {
        let span = crate::carrier_net::carrier_span(&self.carrier, self.params);
        station_on(&self.carrier, span, at)
    }

    /// The carrier's point at the box's middles: a spline's off its net's, and
    /// the middle of any other's point, whose direction has none.
    fn middle(&self, at: Station) -> Point3<f64> {
        match &self.net {
            Some(net) => {
                let span = crate::carrier_net::carrier_span(net, (0.0, 1.0));
                station_on(net, span, at)
            }
            None => {
                let p = self.point(at);
                Point3::new(mid(p.x), mid(p.y), mid(p.z))
            }
        }
    }

    /// **What a refusal read at the middles says of the box**: where the
    /// search stopped is read once over the box, and the refusal stands where
    /// it is decided there. Otherwise it is open whether the carrier has an
    /// image ([`ImageRefusal::Foot`]), and a narrower box may have one.
    fn refusal(&self, refusal: ImageRefusal, band: Band) -> ImageRefusal {
        #[cfg(test)]
        if crate::pcurve_cache::mutants::middles_refuse_the_box() {
            return refusal;
        }
        let station = |t| {
            let (t0, t1) = crate::carrier_net::carrier_span(&self.carrier, self.params).domain;
            if t == t0 {
                Station::Start
            } else if t == t1 {
                Station::Stop
            } else {
                Station::At(t)
            }
        };
        let decided = match &refusal {
            // The chain's own domain is the carrier's, read over the box.
            ImageRefusal::CarrierDomain(_) => return refusal,
            ImageRefusal::OffWall { t, .. } => self.off(*t, station(*t), band),
            ImageRefusal::AmbiguousBranch { t, .. } => self.branches(*t, station(*t), band),
            ImageRefusal::Foot { .. }
            | ImageRefusal::Fit
            | ImageRefusal::Miss(_)
            | ImageRefusal::Spent(_) => None,
        };
        let at = match refusal {
            ImageRefusal::OffWall { t, .. }
            | ImageRefusal::AmbiguousBranch { t, .. }
            | ImageRefusal::Foot { t, .. } => t,
            _ => self.enter,
        };
        decided.unwrap_or(ImageRefusal::Foot {
            t: at,
            node: 0,
            last_distance: f64::NAN,
        })
    }

    /// The carrier off the wall at `t`, at every member: no point of the wall
    /// over the box is within the band's far edge of the carrier's there, by
    /// the inversion, which discards a cell of the wall only by its hull.
    ///
    /// It is asked only where the foot nearest at the middles is that far at
    /// every member too. Where it is not, some member may stand on it, and a
    /// box wide beside the band would have the inversion keep every cell.
    ///
    /// What the inversion read stands on the record where the refusal does.
    fn off(&self, t: f64, at: Station, band: Band) -> Option<ImageRefusal> {
        let p = self.point(at);
        let nearest = self.flat.project(self.middle(at)).best?;
        let [least, _] = self.reach(&nearest, p)?;
        if least <= band.escalate() {
            return None;
        }
        let near = geom_core::k_stats::sealed(|| {
            self.wall
                .invert_within(p, band.escalate(), wall_foot(band, WallFoot::Image))
        });
        let none = |found: &geom::SurfaceInversion<Interval>| {
            found.feet.is_empty() && found.unsettled.is_empty()
        };
        if !near.look().as_ref().is_ok_and(none) {
            let _ = dropped(near);
            return None;
        }
        let _ = near.splice();
        crate::ssi::certify::off_wall(nearest.distance, band).map(|limb| ImageRefusal::OffWall {
            t,
            read: Box::new(limb),
            distance: nearest.distance,
            all: vec![t],
            every_sheet: true,
        })
    }

    /// Two sheets of the wall by the carrier at `t`, at every member: two of
    /// the feet at the middles, each within the band's far edge of the
    /// carrier over the box, and farther apart there than the band's zero.
    fn branches(&self, t: f64, at: Station, band: Band) -> Option<ImageRefusal> {
        let p = self.point(at);
        let found = aside(|| {
            self.flat.invert_within(
                self.middle(at),
                band.escalate(),
                wall_foot(band, WallFoot::Image),
            )
        })
        .ok()?;
        let feet: Vec<_> = found
            .feet
            .iter()
            .filter(|foot| {
                self.reach(foot, p)
                    .is_some_and(|[_, most]| most <= band.escalate())
            })
            .map(|foot| self.wall.eval_at(foot.u, foot.v))
            .collect();
        let apart = feet
            .iter()
            .enumerate()
            .flat_map(|(i, a)| feet[..i].iter().map(move |b| (*a - *b).norm()))
            .filter_map(|d| d.ends())
            .max_by(|a, b| a.lo().total_cmp(&b.lo()))?;
        (apart.lo() > band.zero()).then(|| ImageRefusal::AmbiguousBranch {
            t,
            apart: 0.5 * (apart.lo() + apart.hi()),
        })
    }

    /// The least and the most that the wall's point at the middles' `foot`
    /// stands from `p` over the box.
    fn reach(&self, foot: &geom::SurfaceProjection<f64>, p: Point3<Interval>) -> Option<[f64; 2]> {
        let far = (self.wall.eval_at(foot.u, foot.v) - p).norm().ends()?;
        Some([far.lo(), far.hi()])
    }
}

/// `image` moved whole laps until its point at the unit fraction `middle`
/// is in the wall's knot domain, a seam line to a seam line. A point on the
/// domain's own end stays.
// bounds: edge-lane — the M7-8 / C2 precedent, retroactive Ev review: the lap an image is stored in, off the
// f64 image and the wall's f64 laps; reads no bracket and decides nothing
fn placed<T: Decide + Bounds>(
    image: &NurbsCurve2<f64>,
    wall: &Wall<'_, T>,
    middle: f64,
) -> NurbsCurve2<f64> {
    let at = image.eval(middle);
    let moves: [Option<(Laps, i32)>; 2] = core::array::from_fn(|k| {
        let laps = wall.laps[k]?;
        let x = if k == 0 { at.x } else { at.y };
        let n = if x == laps.line(1) { 0 } else { laps.lap(x) };
        (n != 0).then_some((laps, -n))
    });
    let along = |x: f64, by: Option<(Laps, i32)>| by.map_or(x, |(laps, n)| laps.moved(x, n));
    image.map_points(|p| Point2::new(along(p.x, moves[0]), along(p.y, moves[1])))
}

/// Why an image's build stopped.
enum Halt {
    /// The path, held to the knot rectangle, passed a side the wall closes
    /// across by more than the band's zero: it is followed on in the cover.
    Seam,
    /// The carrier has no image on the wall.
    Refused(ImageRefusal),
}

impl From<ImageRefusal> for Halt {
    fn from(refusal: ImageRefusal) -> Self {
        Self::Refused(refusal)
    }
}

/// The image on the unit interval, on the wall as `wall` reads it.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review:
// carrier_image's one body, at its bound; reads middles and decides nothing
fn build<T>(read: &Read<'_, T>, wall: &Wall<'_, T>, band: Band) -> Result<NurbsCurve2<f64>, Halt>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let (t0, t1) = read.domain;
    let degree = read.degree;
    let spans = read.chain.clone().ok_or(ImageRefusal::Fit)?;
    let tol = IMAGE_MISS * band.zero();
    let lines = knot_lines(wall.net, degree);
    let enter = read.enter;
    // The path's entry: the wall's one point within the band of the
    // carrier at its own middle, read once the span has passed the
    // domain door below.
    let mut first: Option<Foot> = None;
    // The crossings of the wall's knot lines the chain holds a knot at:
    // the unit fraction, the line's axis and its value.
    let mut on_line: Vec<(f64, usize, f64)> = Vec::new();
    // The chain is first refined by its spans' middles and the wall's
    // knot lines alone, which holds a path that rounds its landing on a
    // side within the image's share; one that still misses once that
    // build's bounds are spent is imaged again with a break at each
    // landing.
    let mut refused = ImageRefusal::Fit;
    // Whether the first build's path landed on a side of the rectangle:
    // only then has the second a break to take.
    let mut landed = false;
    for pressed in [false, true] {
        if pressed && !landed {
            break;
        }
        let (rounds, most) = if pressed {
            (IMAGE_ROUNDS, IMAGE_KNOTS)
        } else {
            (UNBROKEN_ROUNDS, UNBROKEN_KNOTS)
        };
        let mut work = Work::new(rounds, most);
        let mut chain = spans.clone();
        on_line.clear();
        // The last round's largest miss. A chain refined until its
        // collocation no longer solves (knots a rounding apart, at a
        // tight tolerance) is at the floor as one that no knot halves is:
        // the `f64` grid ends it, and no bound buys it a round. So it is
        // refused as one that still misses there, not as a fit that failed.
        let mut missed: Option<f64> = None;
        let stalled =
            |missed: Option<f64>| missed.map_or(ImageRefusal::Fit, |worst| at_floor(worst, band));
        loop {
            let knots = KnotVector::clamped(chain.clone(), degree).map_err(|_| stalled(missed))?;
            // The chain on the carrier's own span, before any foot is read
            // at its parameters: knots that collide there are the span's
            // fault, not the path's.
            let n = knots.control_count();
            NurbsCurve2::new(knots.clone(), vec![Point2::new(0.0, 0.0); n], vec![1.0; n])
                .and_then(|flat| flat.on_domain(t0, t1))
                .map_err(|e| domain_refusal(t0, t1, &e))?;
            let nodes = greville(&chain, degree);
            let first = match first {
                Some(first) => first,
                // question-mark: not-a-search — the entry is read once, at the carrier's own point; a
                //   carrier off the wall or on two sheets there is the image's refusal at every round.
                None => *first.insert(entry(read, wall.net, band, enter, &nodes)?),
            };
            // question-mark: not-a-search — each round's foot path is the premise of its interpolant;
            //   a path that cannot be followed is the image's refusal at every round.
            let mut feet = path(read, wall, &nodes, first, band)?;
            settled_on_seams(wall, &mut feet, tol);
            landed |= feet
                .windows(2)
                .any(|pair| lands(wall.sides(), &pair[0], &pair[1]).is_some());
            // A foot at a crossing of a wall's knot line lies on the line:
            // the spans either side of it each end in their own cell.
            for foot in &mut feet {
                if let Some(&(_, axis, k)) = on_line.iter().find(|(at, ..)| *at == foot.at) {
                    *foot = foot.on_line(axis, k);
                }
            }
            let collocation = geom::Collocation::on(&nodes, knots).map_err(|_| stalled(missed))?;
            let uv: Vec<Point2<f64>> = feet.iter().map(|f| f.uv).collect();
            let image = NurbsCurve2::<f64>::interpolate_on(&uv, &collocation)
                .map_err(|_| stalled(missed))?;
            // The image lies in the wall's rectangle: a control point the
            // interpolation puts past a side is put on it. Its feet lie
            // inside, so where its net does it is inside whole, and what the
            // move costs is read with the rest of its miss below. In the cover
            // a path whose every foot has one value of a channel, as one along
            // a seam has, is held to that.
            let mut sides = wall.sides();
            for (axis, side) in sides.iter_mut().enumerate() {
                let line = feet[0].along(axis);
                if wall.laps[axis].is_some() && feet.iter().all(|f| f.along(axis) == line) {
                    *side = (line, line);
                }
            }
            let [ud, vd] = sides;
            let image =
                image.map_points(|p| Point2::new(p.x.clamp(ud.0, ud.1), p.y.clamp(vd.0, vd.1)));
            // The spans that miss, by the knot each takes (at its middle, or
            // on a line of the wall the path crosses in it), and the largest
            // miss read.
            let (mut add, mut creases, mut worst) = (Vec::new(), Vec::new(), 0.0_f64);
            // Whether a seam line was found this round to stand at a knot the
            // chain already holds whole.
            let mut named = false;
            for (k, axis, line) in wall.crossed_at(&feet) {
                if !on_line.contains(&(k, axis, line)) {
                    creases.push(((k, degree, axis, line), k));
                }
            }
            for (i, pair) in feet.windows(2).enumerate() {
                let at = 0.5 * (pair[0].at + pair[1].at);
                #[allow(clippy::cast_possible_truncation)]
                let miss = miss(
                    read,
                    wall,
                    band,
                    (pair[0], at, i as u32 + 1),
                    image.eval(at),
                )?;
                // A seam between two feet is broken at whatever the miss.
                let seam = (0..2).find_map(|axis| {
                    let line = wall.seam_between(axis, &pair[0], &pair[1])?;
                    Some([(axis, line, degree)])
                });
                if seam.is_none() && miss <= tol + wall.gap([&pair[0], &pair[1]]) {
                    continue;
                }
                worst = worst.max(miss);
                let lines = seam.as_ref().map_or(lines.as_slice(), |seam| seam);
                match crossing(read, wall, lines, (pair[0], pair[1]), band).or_else(|| {
                    (pressed && seam.is_none())
                        .then(|| landing(read, wall, (pair[0], pair[1]), band, degree))
                        .flatten()
                }) {
                    Some(crease) => creases.push((crease, at)),
                    None => add.extend(span_middle(&chain, at)),
                }
            }
            if creases.is_empty() && add.is_empty() && worst == 0.0 {
                return Ok(image);
            }
            missed = Some(worst);
            add.sort_by(f64::total_cmp);
            add.dedup();
            // A crease's knot at the image's degree, a C⁰ break whatever the
            // wall's continuity across the line (`KnotLine`): the knot's own
            // control point is what stands on the line. Less what the chain
            // holds of it.
            for ((k, multiplicity, axis, line), at) in creases {
                // A break found again beside the knot it already has is that
                // knot's: two knots a rounding apart solve no collocation.
                let k = chain
                    .iter()
                    .copied()
                    .find(|x| (x - k).abs() <= CREASE_SNAP)
                    .unwrap_or(k);
                // A span that misses beside a break the chain already holds
                // whole, or an end of the span, is not that break's to mend:
                // it takes its middle.
                let whole = chain.iter().filter(|x| **x == k).count() >= multiplicity;
                let inside = k > 0.0 && k < 1.0;
                let seam = wall.laps[axis].is_some_and(|l| l.line(l.lap(line)) == line);
                if whole && inside && seam && !on_line.contains(&(k, axis, line)) {
                    on_line.push((k, axis, line));
                    named = true;
                    continue;
                }
                if whole || !inside {
                    add.extend(span_middle(&chain, at).filter(|m| !add.contains(m)));
                    continue;
                }
                add.retain(|x| (x - k).abs() > CREASE_SNAP);
                if !on_line.contains(&(k, axis, line)) {
                    on_line.push((k, axis, line));
                }
                let held = chain.iter().filter(|x| **x == k).count()
                    + add.iter().filter(|x| **x == k).count();
                add.extend(core::iter::repeat_n(k, multiplicity.saturating_sub(held)));
            }
            if let Some(stuck) = work.stuck(add.len() + usize::from(named)) {
                refused = match stuck {
                    Stuck::Floor => at_floor(worst, band),
                    Stuck::Spent(out) => ImageRefusal::Spent(out),
                };
                break;
            }
            work.spend(add.len());
            chain.extend(add);
            chain.sort_by(f64::total_cmp);
        }
    }
    Err(refused.into())
}

/// **The stretches of the path past a seam by no more than `within`, in
/// metres, put on the seam line** (module docs): each run of feet on one
/// side of a line the path meets, where the whole run stands that near it.
/// An arc that ends on a seam runs past it by its rounding, and has no
/// crossing there to break at.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// path's stretches within the image's share of a seam, the wall read at middles, at carrier_image's
// bound; decides on no bracket
fn settled_on_seams<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    wall: &Wall<'_, T>,
    feet: &mut [Foot],
    within: f64,
) {
    for axis in 0..2 {
        let Some(laps) = wall.laps[axis] else {
            continue;
        };
        let (lo, hi) = feet
            .iter()
            .map(|f| laps.lap(f.along(axis)))
            .fold((i32::MAX, i32::MIN), |(lo, hi), n| (lo.min(n), hi.max(n)));
        for n in lo..=hi.saturating_add(1) {
            let line = laps.line(n);
            let side = |f: &Foot| f.along(axis).partial_cmp(&line);
            let near = |f: &Foot| {
                let on = wall.point(f.on_line(axis, line).uv);
                mid((wall.point(f.uv) - on).norm()) <= within + laps.gap
            };
            for run in feet.chunk_by_mut(|a, b| side(a) == side(b)) {
                if run.iter().all(near) {
                    for foot in run {
                        *foot = foot.on_line(axis, line);
                    }
                }
            }
        }
    }
}

/// **Why a build that still misses has no next round.**
#[derive(Clone, Copy, Debug)]
pub(crate) enum Stuck {
    /// No span can take a knot: the image is as fine as its parameters
    /// are, and more work reads nothing new.
    Floor,
    /// Spans can take one, and the build's rounds or its knots ran out.
    Spent(RanOut),
}

/// What one build may spend: its rounds, and the knots they add.
pub(crate) struct Work {
    rounds: Counter,
    knots: Counter,
}

impl Work {
    /// A build of at most `rounds` rounds that add at most `knots` knots.
    pub(crate) const fn new(rounds: Cap, knots: Cap) -> Self {
        Self {
            rounds: Counter::new(Allowed::fixed(rounds)),
            knots: Counter::new(Allowed::fixed(knots)),
        }
    }

    /// Why a round that still misses and asks for `asked` knots is the
    /// build's last, `None` where another follows. The floor is asked
    /// first: a build that ends at both could answer at no other bound.
    pub(crate) const fn stuck(&self, asked: usize) -> Option<Stuck> {
        if asked == 0 {
            Some(Stuck::Floor)
        } else if !self.rounds.admits(1) {
            Some(Stuck::Spent(self.rounds.ran_out()))
        } else if !self.knots.admits(asked) {
            Some(Stuck::Spent(self.knots.ran_out()))
        } else {
            None
        }
    }

    /// Another round, which adds `knots`.
    pub(crate) const fn spend(&mut self, knots: usize) {
        self.rounds.spend(1);
        self.knots.spend(knots);
    }
}

/// **The refusal of an image that can be refined no further**, whatever
/// the miss reads: a chain that still misses its path by more than
/// [`IMAGE_MISS`] of the band's zero is no image, though the miss be
/// inside the band. In limb 2's words, on the last round's sampled miss.
pub(crate) fn at_floor(worst: f64, band: Band) -> ImageRefusal {
    ImageRefusal::Miss(crate::ssi::certify::image_miss(worst, band))
}

/// A line of the wall's chart across which the wall is less smooth than
/// the image: the chart axis it is constant on (`0` for `u`), its value,
/// and the multiplicity a knot of the image takes there, its degree: a
/// break, so a foot of the path stands on the line itself and each span
/// beside it lies in one cell of the wall.
type KnotLine = (usize, f64, usize);

/// The wall's interior knot lines whose continuity, `C^(p−m)` at a knot
/// of multiplicity `m` in a degree-`p` direction, is below the image's
/// `C^(degree−1)`: the foot path is only as smooth as the wall across
/// one, and an image smoother than that misses it by its kink.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// wall's knot lines a degree-p image cannot follow across, read off the held runs' middles, at
// carrier_image's bound; decides nothing
fn knot_lines<T: Decide + Bounds>(wall: &NurbsSurface<T>, degree: usize) -> Vec<KnotLine> {
    [wall.knot_values_u(), wall.knot_values_v()]
        .into_iter()
        .enumerate()
        .flat_map(|(axis, knots)| {
            let p = knots.degree();
            interior(knots).into_iter().filter_map(move |(k, m)| {
                let continuity = p.saturating_sub(m);
                (continuity + 1 < degree).then_some((axis, k, degree))
            })
        })
        .collect()
}

/// A held knot vector's interior runs, each value at its bracket's
/// middle with its multiplicity: structure the image's chain and breaks
/// are placed by.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// knot vector's interior runs, read at their middles, at carrier_image's bound; decides nothing
fn interior<T: Decide + Bounds>(knots: &geom_core::spline::Knots<T>) -> Vec<(f64, usize)> {
    let runs: Vec<(f64, usize)> = knots.runs().map(|(k, m)| (mid(k), m)).collect();
    runs.get(1..runs.len().saturating_sub(1))
        .unwrap_or(&[])
        .to_vec()
}

/// The wall's knot rectangle, `u`'s interval first, each end at its
/// bracket's middle.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// wall's knot rectangle, read at its bracket's middles, at carrier_image's bound; decides nothing
fn rectangle<T: Decide + Bounds>(wall: &NurbsSurface<T>) -> [(f64, f64); 2] {
    [wall.knot_values_u(), wall.knot_values_v()].map(|knots| {
        let (lo, hi) = knots.domain();
        (mid(lo), mid(hi))
    })
}

/// **Where the path crosses a line of the wall between two feet**: the
/// unit fraction of the crossing, found by halving the way between the
/// feet [`CROSSING_HALVINGS`] times with the path followed to each
/// middle, with the line's multiplicity, axis and value. `None` where the feet lie on
/// one side of every line, or a middle's foot is not reached. A foot on
/// a line, its neighbour off it, is the crossing itself. Of two lines
/// crossed, the first listed.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// break where the path crosses a wall knot line, by halving between two feet, at carrier_image's
// bound; reads middles and decides on no bracket
fn crossing<T>(
    read: &Read<'_, T>,
    wall: &Wall<'_, T>,
    lines: &[KnotLine],
    (a, b): (Foot, Foot),
    band: Band,
) -> Option<(f64, usize, usize, f64)>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let along = Foot::along;
    // A line the two feet lie on either side of, or one of them lies on
    // and the other does not: the path's kink is then at that foot.
    let between = |axis: usize, k: f64| {
        let (da, db) = (along(&a, axis) - k, along(&b, axis) - k);
        da * db < 0.0 || ((da == 0.0) != (db == 0.0))
    };
    let (axis, k, multiplicity) = lines.iter().find_map(|&(axis, k, multiplicity)| {
        // A line of the wall is one in every lap the feet are in.
        let copies = wall.laps[axis].map_or(vec![k], |l| {
            let (n, m) = (l.lap(along(&a, axis)), l.lap(along(&b, axis)));
            (n.min(m)..=n.max(m)).map(|n| l.moved(k, n)).collect()
        });
        let k = copies.into_iter().find(|k| between(axis, *k))?;
        Some((axis, k, multiplicity))
    })?;
    for foot in [&a, &b] {
        if along(foot, axis) == k {
            return Some((foot.at, multiplicity, axis, k));
        }
    }
    let start = along(&a, axis) > k;
    let (mut near, mut far) = (a, b);
    for _ in 0..CROSSING_HALVINGS {
        let at = 0.5 * (near.at + far.at);
        if !(near.at < at && at < far.at) {
            break;
        }
        // question-mark: not-a-search — the halving follows the path between two feet it already
        //   holds; a foot reached is the next halving's premise.
        let foot = follow(read, wall, near, at, band, FOLLOW_HALVINGS).ok()?;
        if (along(&foot, axis) > k) == start {
            near = foot;
        } else {
            far = foot;
        }
    }
    Some((far.at, multiplicity, axis, k))
}

/// **Where the path lands on a side of the wall's rectangle between two
/// feet**, one of them on the side and the other off it: the path is
/// pressed against the side from there on (module docs), and has a
/// corner where it lands. The unit fraction of the landing, found by
/// halving as [`crossing`] finds a knot line's, with the image's degree
/// as the break's multiplicity, the side's axis and its value. `None`
/// where the two feet are on the same sides, where the path is on the
/// side at the one foot and nowhere short of it, or where a middle's
/// foot is not reached.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// break where the path lands on a side of the rectangle, by halving between two feet, at
// carrier_image's bound; reads middles and decides on no bracket
fn landing<T>(
    read: &Read<'_, T>,
    wall: &Wall<'_, T>,
    (a, b): (Foot, Foot),
    band: Band,
    degree: usize,
) -> Option<(f64, usize, usize, f64)>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let along = Foot::along;
    let (axis, side) = lands(wall.sides(), &a, &b)?;
    // `off` is the foot off the side, `on` the one pressed against it.
    let (mut off, mut on) = if along(&a, axis) == side {
        (b, a)
    } else {
        (a, b)
    };
    let pressed = on.at;
    for _ in 0..CROSSING_HALVINGS {
        let at = 0.5 * (off.at + on.at);
        if !((off.at < at && at < on.at) || (on.at < at && at < off.at)) {
            break;
        }
        // question-mark: not-a-search — the halving follows the path between two feet it already
        //   holds; a foot reached is the next halving's premise.
        let foot = follow(read, wall, off, at, band, FOLLOW_HALVINGS).ok()?;
        if along(&foot, axis) == side {
            on = foot;
        } else {
            off = foot;
        }
    }
    // A path on the side at that foot alone has no stretch pressed
    // against it between the two: it leaves the side there, or touches
    // it, and has no corner short of the foot.
    (on.at != pressed).then_some((on.at, degree, axis, side))
}

/// The side of the wall's rectangle one of two feet is on and the other
/// is not, as its chart axis and value: between them the path lands on
/// the side or leaves it.
fn lands(rectangle: [(f64, f64); 2], a: &Foot, b: &Foot) -> Option<(usize, f64)> {
    let along = Foot::along;
    rectangle
        .into_iter()
        .enumerate()
        .flat_map(|(axis, (lo, hi))| [(axis, lo), (axis, hi)])
        .find(|(axis, side)| (along(a, *axis) == *side) != (along(b, *axis) == *side))
}

/// The degree a carrier is imaged at.
fn chain_degree<T: geom_core::Real>(carrier: &Curve3<T>) -> usize {
    match carrier {
        Curve3::Nurbs(net) => net.degree().max(IMAGE_DEGREE),
        // A periodic carrier is a cubic, as its clamped view is.
        _ => IMAGE_DEGREE,
    }
}

/// The chain's clamped knots on the unit interval: a spline's own (a
/// periodic spline's clamped view's over the span), each interior knot
/// at the multiplicity that keeps its continuity at the image's degree,
/// and a closed form's uniform spans. `None` where a spline's domain has
/// no width or a periodic one has no view over the span.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// image's knot chain, the carrier's own knots read at their middles, at carrier_image's bound;
// decides nothing
fn chain<T>(carrier: &Curve3<T>, params: (T, T), (t0, t1): (f64, f64)) -> Option<Vec<f64>>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let degree = chain_degree(carrier);
    let mut knots = vec![0.0; degree + 1];
    // A spline's net over the span: a clamped spline's own, a periodic
    // one's clamped view, which the edge certificate reads too.
    match carrier.clamped_net(params) {
        Some(net) => {
            let net = net.ok()?;
            let width = t1 - t0;
            if width.is_nan() || width <= 0.0 {
                return None;
            }
            let raise = degree.checked_sub(net.degree())?;
            for (k, m) in interior(net.knot_values()) {
                let at = (k - t0) / width;
                if at > 0.0 && at < 1.0 {
                    knots.extend(core::iter::repeat_n(at, (m + raise).min(degree)));
                }
            }
        }
        None => {
            #[allow(clippy::cast_precision_loss)]
            knots.extend((1..CLOSED_FORM_SPANS).map(|i| i as f64 / CLOSED_FORM_SPANS as f64));
        }
    }
    knots.extend(core::iter::repeat_n(1.0, degree + 1));
    Some(knots)
}

/// The Greville abscissae of a clamped knot list: one per control point,
/// the first and last the domain's ends exactly, and a knot of full
/// multiplicity exactly itself.
fn greville(knots: &[f64], degree: usize) -> Vec<f64> {
    let n = knots.len() - degree - 1;
    (0..n)
        .map(|j| {
            if j == 0 {
                return 0.0;
            }
            if j == n - 1 {
                return 1.0;
            }
            let window = &knots[j + 1..=j + degree];
            // A knot of full multiplicity is its own abscissa, to the
            // bit: the mean of equal doubles need not be that double.
            if window.iter().all(|k| *k == window[0]) {
                return window[0];
            }
            #[allow(clippy::cast_precision_loss)]
            let at = window.iter().sum::<f64>() / degree as f64;
            at
        })
        .collect()
}

/// The middle of the chain's knot span holding `at`, where that span is
/// wide enough to hold a knot strictly inside it.
fn span_middle(knots: &[f64], at: f64) -> Option<f64> {
    let hi = knots.partition_point(|k| *k <= at).min(knots.len() - 1);
    let (a, b) = (knots[hi.checked_sub(1)?], knots[hi]);
    let k = 0.5 * (a + b);
    (a < k && k < b).then_some(k)
}

/// **The image's miss of the foot path** at the unit fraction `at`,
/// short of the chain's foot `node`, where the image reads the chart
/// point `p`: the distance on the wall between the wall's point at `p`
/// and the path's own foot there, continued from the path's foot `near`
/// ([`follow`]), never a foot searched for from the image's point. Zero
/// where that is under [`resolution`]. Poison reads `+∞`.
///
/// # Errors
///
/// The path's refusal where it is not followed to `at` ([`stopped`]).
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// image's measured miss of the foot path, the carrier evaluated at the caller's scalar and middles
// read, at carrier_image's bound; decides on no bracket
fn miss<T>(
    read: &Read<'_, T>,
    wall: &Wall<'_, T>,
    band: Band,
    (near, at, node): (Foot, f64, u32),
    p: Point2<f64>,
) -> Result<f64, Halt>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let foot = follow(read, wall, near, at, band, FOLLOW_HALVINGS)
        .map_err(|stop| stopped(read, wall, band, &stop, node))?;
    let here = wall.point(p);
    let d = mid((here - wall.point(foot.uv)).norm());
    if d.is_nan() {
        return Ok(f64::INFINITY);
    }
    // A miss the wall's own evaluation does not resolve is none.
    Ok(if d <= resolution(here) { 0.0 } else { d })
}

/// The unit fraction of the span the path is entered at ([`ENTRY`]):
/// the span's middle, but for a periodic carrier, whose own extent is
/// its period. There it is the period's middle, at the turn of it
/// nearest the span's middle, and so may lie outside the span.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review:
// where the path is entered, a function of the carrier's span alone read at its middles, at
// carrier_image's bound; decides nothing
fn entry_fraction<T>(carrier: &Curve3<T>, (t0, t1): (f64, f64)) -> f64
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let Curve3::Periodic(closed) = carrier else {
        return ENTRY;
    };
    let (period, width) = (mid(closed.period()), t1 - t0);
    let own = ENTRY * period;
    let turns = ((t0 + ENTRY * width - own) / period).round();
    let at = (own + turns * period - t0) / width;
    if at.is_finite() { at } else { ENTRY }
}

/// **The path's entry**: the wall's one point within the band of the
/// carrier at the unit fraction `at` of its span ([`entry_fraction`]),
/// by the all-answers inversion (`NurbsSurface::invert_within`, within
/// the band's far edge), so the sheet is the carrier's own whatever the
/// wall's other sheets and however its chart is cut. `nodes` are the
/// chain's, which a refusal names its foot among.
///
/// # Errors
///
/// [`ImageRefusal::OffWall`] where no point of the wall is that near;
/// [`ImageRefusal::AmbiguousBranch`] where several are, farther apart
/// than the band, that are not one point's two sides of a seam;
/// [`ImageRefusal::Foot`] where the inversion is refused, or leaves
/// unsettled a stretch of the wall it read no foot in.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// path's entry, the wall's inversion at the caller's scalar, its feet's middles read, at
// carrier_image's bound; decides on no bracket
fn entry<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    band: Band,
    at: f64,
    nodes: &[f64],
) -> Result<Foot, ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let p = read.point(at);
    let t = read.param(at);
    #[allow(clippy::cast_possible_truncation)]
    let node = nodes
        .partition_point(|n| *n < at)
        .min(nodes.len().saturating_sub(1)) as u32;
    let unsettled = |last_distance| ImageRefusal::Foot {
        t,
        node,
        last_distance,
    };
    let found = wall
        .invert_within(p, band.escalate(), wall_foot(band, WallFoot::Image))
        .map_err(|_| unsettled(f64::NAN))?;
    // A stretch of the wall within the band that the inversion read no
    // foot in: the feet it answered may not be all of them.
    if !found.unsettled.is_empty() {
        return Err(unsettled(f64::NAN));
    }
    let foot = |f: &geom::SurfaceProjection<T>| Foot {
        at,
        uv: Point2::new(f.u, f.v),
        standoff: mid(f.distance),
    };
    let feet = one_a_seam(read, wall, band, at, &found.feet);
    match feet.as_slice() {
        [] => {
            // Nothing of the wall is within the band. The distance the
            // refusal carries is the wall's nearest foot's, searched
            // within the distance of the foot the seed grid reaches.
            // The best iterate's distance bounds the wall's above, and
            // nothing tighter.
            let reached = wall
                .project(p)
                .best
                .map(|best| mid(best.distance))
                .ok_or_else(|| unsettled(f64::NAN))?;
            let d = standoff(wall, p, reached, band);
            match crate::ssi::certify::off_wall(d, band) {
                Some(read) => Err(ImageRefusal::OffWall {
                    t,
                    read: Box::new(read),
                    distance: d,
                    all: vec![t],
                    every_sheet: true,
                }),
                None => Err(unsettled(d)),
            }
        }
        [one] => Ok(foot(one)),
        many => {
            let apart = many
                .iter()
                .flat_map(|a| many.iter().map(move |b| mid((a.foot - b.foot).norm())))
                .fold(0.0, f64::max);
            if apart > band.zero() {
                return Err(ImageRefusal::AmbiguousBranch { t, apart });
            }
            // One point of the wall read from neighbouring cells of a
            // wall too small for the chart to tell its feet apart: the
            // first stands.
            Ok(foot(many[0]))
        }
    }
}

/// **The feet of one point, a seam's two sides counted once.** A foot
/// on a side the wall closes across has a copy at the same point of the
/// far side. Where the projection from that copy reaches another of the
/// feet, the two are one stretch of the wall read from both sides of its
/// seam, and the one pressed against the side is dropped: the path is
/// the other's, on the side the carrier is on. A point on the seam
/// itself has its two chart points and no other, and keeps one.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: a
// seam's two chart points counted once, Newton from the far copy read at the band, at
// carrier_image's bound; decides on no bracket
fn one_a_seam<'a, T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    band: Band,
    at: f64,
    feet: &'a [geom::SurfaceProjection<T>],
) -> Vec<&'a geom::SurfaceProjection<T>>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let [(u0, u1), (v0, v1)] = rectangle(wall);
    let same = |a: (f64, f64), b: (f64, f64)| {
        (a.0 - b.0).abs() <= geom::INVERT_SAME_FOOT * (u1 - u0)
            && (a.1 - b.1).abs() <= geom::INVERT_SAME_FOOT * (v1 - v0)
    };
    let mut dropped = vec![false; feet.len()];
    for (i, f) in feet.iter().enumerate() {
        let Some(across) = across_seam(read, wall, Point2::new(f.u, f.v)) else {
            continue;
        };
        let Some(reached) = wall_foot(band, WallFoot::Image)(wall.project_from_seed(
            read.point(at),
            across.x,
            across.y,
        )) else {
            continue;
        };
        dropped[i] = feet.iter().enumerate().any(|(j, other)| {
            j != i && !dropped[j] && same((other.u, other.v), (reached.u, reached.v))
        });
    }
    feet.iter()
        .zip(&dropped)
        .filter_map(|(f, dropped)| (!dropped).then_some(f))
        .collect()
}

/// **The wall's distance from the point `p`**, which is farther than the
/// band from it and has a foot `reached` away: the nearest foot's, over
/// every sheet, by the all-answers inversion within `reached`. Where
/// that inversion does not answer, the band's far edge, which the wall
/// is proved farther than: a bound that understates, never the distance
/// of whichever foot was reached.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// wall's distance from a point, the inversion's feet's middles read, at carrier_image's bound;
// decides on no bracket
fn standoff<T>(wall: &NurbsSurface<T>, p: Point3<T>, reached: f64, band: Band) -> f64
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let proved = band.escalate();
    if !(reached.is_finite() && reached > proved) {
        return reached;
    }
    // The foot reached is folded in below whether or not the search at
    // its own distance holds it.
    match wall.invert_within(p, reached, wall_foot(band, WallFoot::Image)) {
        Ok(found) if found.unsettled.is_empty() => found
            .feet
            .iter()
            .map(|f| mid(f.distance))
            .fold(reached, f64::min)
            .max(proved),
        _ => proved,
    }
}

/// Whether no point of the wall is within the band of the carrier at
/// the unit fraction `at`, on any sheet: the all-answers inversion reads
/// no foot there and leaves nothing unsettled. A node the path reached
/// and lost is read by [`stopped`] instead, where the path's own foot
/// stands beside a stretch left unsettled; a node past it has no foot
/// of its own, so only every sheet read puts it off the wall.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review:
// whether no sheet of the wall is within the band, by the inversion at the caller's scalar, at
// carrier_image's bound; decides on no bracket
fn off_every_sheet<T>(read: &Read<'_, T>, wall: &NurbsSurface<T>, band: Band, at: f64) -> bool
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    wall.invert_within(
        read.point(at),
        band.escalate(),
        wall_foot(band, WallFoot::Image),
    )
    .is_ok_and(|found| found.feet.is_empty() && found.unsettled.is_empty())
}

/// The foot path at `nodes`, by continuation from its entry, forward to
/// the nodes past it and backward to those before. An entry outside the
/// span (a periodic carrier's, [`entry_fraction`]) is walked to the
/// span's near end first, a node's spacing at a step.
///
/// Where the path is lost on one side of the entry no foot is followed
/// past it: a path continued from a foot off its carrier lands on
/// whichever sheet is nearest. The nodes past it are each still asked
/// whether the wall is within the band there ([`off_every_sheet`]), so a
/// carrier off its wall is refused as that
/// ([`ImageRefusal::OffWall`]) naming every node it stands off at,
/// whatever else stopped the path; any other refusal is the first read.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// foot path by continuation, its feet read at their middles, at carrier_image's bound; decides on
// no bracket
fn path<T>(
    read: &Read<'_, T>,
    wall: &Wall<'_, T>,
    nodes: &[f64],
    entry: Foot,
    band: Band,
) -> Result<Vec<Foot>, Halt>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    if nodes.is_empty() {
        return Err(ImageRefusal::Fit.into());
    }
    #[allow(clippy::cast_possible_truncation)]
    let node = |i: usize| i as u32;
    let split = nodes.partition_point(|at| *at < entry.at);
    // The entry, walked to the span where it lies outside it.
    #[allow(clippy::cast_precision_loss)]
    let stride = 1.0 / nodes.len() as f64;
    let mut start = entry;
    while start.at > 1.0 || start.at < 0.0 {
        let (next, short) = if start.at > 1.0 {
            ((start.at - stride).max(1.0), nodes.len() - 1)
        } else {
            ((start.at + stride).min(0.0), 0)
        };
        start = follow(read, wall, start, next, band, FOLLOW_HALVINGS)
            .map_err(|stop| stopped(read, wall, band, &stop, node(short)))?;
    }
    let mut feet = vec![start; nodes.len()];
    // The carrier off the wall where the path left it, any other
    // refusal, and the nodes past a lost foot with no wall in the band.
    let (mut off, mut other, mut bare) = (None, None, Vec::new());
    let forward: Vec<usize> = (split..nodes.len()).collect();
    let backward: Vec<usize> = (0..split).rev().collect();
    for order in [forward, backward] {
        let mut last = Some(start);
        for i in order {
            if let Some(from) = last {
                match follow(read, wall, from, nodes[i], band, FOLLOW_HALVINGS) {
                    Ok(foot) => {
                        feet[i] = foot;
                        last = Some(foot);
                        continue;
                    }
                    Err(stop) => {
                        last = None;
                        match (&mut off, stopped(read, wall, band, &stop, node(i))) {
                            (
                                Some(ImageRefusal::OffWall { all, .. }),
                                Halt::Refused(ImageRefusal::OffWall { all: more, .. }),
                            ) => all.extend(more),
                            (None, Halt::Refused(refusal @ ImageRefusal::OffWall { .. })) => {
                                off = Some(refusal);
                            }
                            (_, halt) => {
                                other.get_or_insert(halt);
                            }
                        }
                    }
                }
            }
            if off_every_sheet(read, wall.net, band, nodes[i]) {
                bare.push(nodes[i]);
            }
        }
    }
    // A carrier off its wall at a node, though the path was lost
    // otherwise before it: the refusal is read at the first such node.
    if off.is_none()
        && let Some(at) = bare.first()
    {
        off = off_at(read, wall.net, band, *at);
    }
    match (off, other) {
        (
            Some(ImageRefusal::OffWall {
                t,
                read: limb,
                distance,
                mut all,
                every_sheet,
            }),
            _,
        ) => {
            for here in bare.into_iter().map(|at| read.param(at)) {
                if !all.contains(&here) {
                    all.push(here);
                }
            }
            Err(ImageRefusal::OffWall {
                t,
                read: limb,
                distance,
                all,
                every_sheet,
            }
            .into())
        }
        (Some(refusal), _) => Err(refusal.into()),
        (None, Some(halt)) => Err(halt),
        (None, None) => Ok(feet),
    }
}

/// The carrier off the wall at the unit fraction `at`, where no point
/// of the wall is within the band of it ([`off_every_sheet`]): the
/// refusal at the wall's distance there ([`standoff`], within the foot
/// the seed grid reaches). `None` where that distance is not decided
/// past the band.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// carrier off the wall at a fraction, the wall's distance read at its middle, at carrier_image's
// bound; decides on no bracket
fn off_at<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    band: Band,
    at: f64,
) -> Option<ImageRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let p = read.point(at);
    let reached = wall
        .project(p)
        .best
        .map_or(band.escalate(), |best| mid(best.distance));
    let distance = standoff(wall, p, reached, band);
    let t = read.param(at);
    crate::ssi::certify::off_wall(distance, band).map(|limb| ImageRefusal::OffWall {
        t,
        read: Box::new(limb),
        distance,
        all: vec![t],
        every_sheet: true,
    })
}

/// The chart point across the seam from `uv`, where `uv` lies on a side
/// of the wall's rectangle that the wall closes across: the same point
/// of the far side. Whether a wall closes is the one rule every reader
/// of a spline chart's closure shares ([`crate::spline_net_closes`]).
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// chart point across a seam, read through the wall's closure rule at the bracket's middles, at
// carrier_image's bound; decides nothing
fn across_seam<T>(
    read: &Read<'_, T>,
    wall: &NurbsSurface<T>,
    uv: Point2<f64>,
) -> Option<Point2<f64>>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let [(u0, u1), (v0, v1)] = rectangle(wall);
    let far = |here: f64, (lo, hi): (f64, f64)| {
        if here == lo {
            Some(hi)
        } else if here == hi {
            Some(lo)
        } else {
            None
        }
    };
    if let Some(u) = far(uv.x, (u0, u1))
        && (read.closes)(ChartAxis::U)
    {
        return Some(Point2::new(u, uv.y));
    }
    if let Some(v) = far(uv.y, (v0, v1))
        && (read.closes)(ChartAxis::V)
    {
        return Some(Point2::new(uv.x, v));
    }
    None
}

/// Why a step of the path reached no foot ([`follow`]).
enum Stop {
    /// The projection did not settle: the last distance it read.
    Unsettled(f64),
    /// The foot it settled at stands off the carrier past the band:
    /// limb 1's reading of it, its chart point and its distance.
    Off(crate::ssi::SsiError, Point2<f64>, f64),
    /// The foot is pressed against a seam, on the path held to the
    /// rectangle, with the carrier past the band's zero from it.
    Seam,
}

/// Where the path stopped: the unit fraction it did not reach, and why.
struct Stopped {
    at: f64,
    why: Stop,
}

/// **A stopped path's refusal.** A projection that did not settle is
/// [`ImageRefusal::Foot`]. A foot off the carrier past the band is read
/// once more by the all-answers inversion, which answers for every
/// sheet and both sides of a seam:
///
/// - a foot within the band, and the path's foot pressed against a side
///   the wall closes across: the wall goes on past the seam and the
///   carrier with it ([`Halt::Seam`]);
/// - a foot within the band anywhere else: the path lost a wall that is
///   still under the carrier ([`ImageRefusal::Foot`]);
/// - no foot within the band: the carrier is off the wall there
///   ([`ImageRefusal::OffWall`]), at the nearest foot's distance
///   ([`standoff`]). Where the inversion reads no foot but leaves a
///   stretch unsettled, as it does of a foot standing at the band's far
///   edge itself, the path's reading of its own foot stands, as limb 1
///   reads one, so a caller that refines the carrier where it is off the
///   wall is told where; the refusal says the other sheets went unread
///   (`every_sheet: false`).
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: why
// the path stopped, the inversion at the caller's scalar read at its feet's middles, at
// carrier_image's bound; decides on no bracket
fn stopped<T>(read: &Read<'_, T>, wall: &Wall<'_, T>, band: Band, stop: &Stopped, node: u32) -> Halt
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let t = read.param(stop.at);
    let lost = |last_distance: f64| ImageRefusal::Foot {
        t,
        node,
        last_distance,
    };
    match &stop.why {
        Stop::Unsettled(last_distance) => lost(*last_distance).into(),
        Stop::Seam => Halt::Seam,
        Stop::Off(limb, uv, reached) => {
            // Lost to another sheet: the inversion reads a foot within
            // the band's far edge (or cannot be asked).
            let found = wall.net.invert_within(
                read.point(stop.at),
                band.escalate(),
                wall_foot(band, WallFoot::Image),
            );
            let lost_to_a_sheet = found.as_ref().map_or(true, |found| !found.feet.is_empty());
            let every_sheet = found.is_ok_and(|found| found.unsettled.is_empty());
            if lost_to_a_sheet {
                // In the cover a seam is no side, and the path went on past it.
                let held = wall.laps.iter().all(Option::is_none);
                return if held && across_seam(read, wall.net, *uv).is_some() {
                    Halt::Seam
                } else {
                    lost(*reached).into()
                };
            }
            let distance = standoff(wall.net, read.point(stop.at), *reached, band);
            let read =
                crate::ssi::certify::off_wall(distance, band).unwrap_or_else(|| limb.clone());
            ImageRefusal::OffWall {
                t,
                read: Box::new(read),
                distance,
                all: vec![t],
                every_sheet,
            }
            .into()
        }
    }
}

/// **The next foot of the path**, at the unit fraction `at` on either
/// side of the last: the projection's from the last foot's chart point,
/// so it is the last one's own sheet's and side's, not the wall's
/// nearest point found afresh, and it is a foot only where the carrier
/// stands within the band of it, decided as limb 1 decides a foot
/// ([`crate::ssi::certify::off_wall`]). Where the projection does not
/// settle (a carrier point near a focal line of the wall) or the foot is
/// off the carrier past the band (a step long enough to land on another
/// sheet), the path is followed through the halfway parameter instead,
/// `halvings` deep.
///
/// # Errors
///
/// Where no halving reaches a foot within the band: the fraction
/// nearest the last foot it stopped short of, and why.
// bounds: edge-lane — PR 6532 and PR 7032 under the M7-8 / C2 precedent, retroactive Ev review: the
// next foot of the path, Newton from the last read at the band and halved, at carrier_image's
// bound; decides on no bracket
fn follow<T>(
    read: &Read<'_, T>,
    wall: &Wall<'_, T>,
    last: Foot,
    at: f64,
    band: Band,
    halvings: u32,
) -> Result<Foot, Stopped>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let why = match settle(read, wall, band, at, last.uv) {
        Ok(foot) => match crate::ssi::certify::off_wall(foot.standoff, band) {
            // Pressed on a seam past the zero, the certificate would not
            // decide the foot the wall holds on the seam's other side.
            None if foot.standoff > band.zero()
                && wall.laps.iter().all(Option::is_none)
                && across_seam(read, wall.net, foot.uv).is_some() =>
            {
                return Err(Stopped {
                    at,
                    why: Stop::Seam,
                });
            }
            None => return Ok(foot),
            Some(read) => Stop::Off(read, foot.uv, foot.standoff),
        },
        Err(last_distance) => Stop::Unsettled(last_distance),
    };
    let half = 0.5 * (last.at + at);
    let between = (last.at < half && half < at) || (at < half && half < last.at);
    if halvings == 0 || !between {
        return Err(Stopped { at, why });
    }
    let through = follow(read, wall, last, half, band, halvings - 1)?;
    follow(read, wall, through, at, band, halvings - 1)
}
