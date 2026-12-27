//! **A face's rings in its outer loop's sheet** ([`crate::Body::face_lift`]).
//!
//! Each loop's lift starts on one of its own rows ([`Lift`]: where the
//! chain starts is gauge), so on a chart closed in a channel a ring can
//! be stored whole periods from the region its outer loop's lift bounds.
//! A ring is moved by the one deck translation — a whole number of
//! periods per closed channel — that puts its reference point in that
//! region, decided against the outer loop alone, in the chart's cover
//! ([`place_ring`]). One point decides the whole ring: two loops of a
//! face do not cross, though they may touch, so the ring's lift lies on
//! one side of the outer loop's, and a point decided clear of the outer
//! loop is on that side. Where a face's loops do cross, points of one
//! ring may be placed by different shifts, each on the record as the
//! same side (`Body::curved_outline_ring`, in `crate::merge_faces`, says
//! who checks that they do not).
//! The point is no vertex but one of the points inside the ring's rows,
//! the one farthest from a chart singularity by the azimuth's lever
//! ([`reference_point`]): a vertex may sit on a singularity (a sphere's
//! pole), where the lever is zero and no window round the point has arms
//! to read it by.
//!
//! The rule is one, and so is the ray parity that reads a point against
//! the outer loop ([`ray_parity_as`]); each chart family supplies its
//! pieces' boxes and the window's arms. A spline chart's are its trim's
//! ([`crate::spline_trim`], `Trim::ring_shift`): the rows' Bézier
//! pieces, metered by the chart's cells, which the spline trim places
//! its own rings by too. An analytic chart's are [`Outer::side`]'s: the
//! lifted rows' chart boxes ([`geom_brep::Pcurve::chart_box`]), every clearance
//! decided in metres through the chart's inf-side arms, so a point
//! within the band of the outer loop, along the chart, is undecided
//! rather than read on a side.
//! The work bounds below are the one home of both readers' bounds, but
//! for the parity's own ([`crate::chain_parity::PIECE_DEPTH`]).
//!
//! **Every row's box tightens.** Halving a piece clears it of a point
//! only where the piece's box over the half shrinks with the half: every
//! image form's [`geom_brep::Pcurve::chart_box`] is read over the span asked
//! (a projected image per piece clipped to the span, an `IsoArc` by its
//! two ends' images, a `Fitted` or `General` image by its restriction's
//! Bézier controls, a `Spiric` by `f` and `sin t` over the span). A box
//! read over the whole row instead never clears a point inside it, and
//! the reading would spend [`PIECE_VISITS`] and answer `Near`
//! (`work/lathe/an-analytic-outer-loops-whole-span-boxes-never-tighten-under-the-ring-reader.md`).
//! A point within the band of the outer loop, or a ring whose every
//! point lies at a chart singularity's lever (a cone ring at its apex),
//! is still undecided: that is the reading, not a box.

use geom::Surface;
use geom_brep::{ChartWindow, LiftedImage};
use geom_core::k_stats::{OpenRuns, gate_measured};
use geom_core::predicate::Band;
use geom_core::scalar_map::MapScalar;
use geom_core::{Decide, Indeterminate, InfSpeed, Margin, Point2, Real, Sign, SpanLocate};

use super::{ChartPeriods, Lift, LiftGap, polar_arm_inf};
use crate::body::Body;
use crate::chain_parity::{
    ChainPiece, ChainSideStop, ChainSideUnread, Gap, PieceBox, RayQuery, Side, ray_parity_as,
    read_side, stops,
};
use crate::entity::{FaceKey, LoopKey};
use crate::joint::{Deck, Winding};
use crate::validate::decide;

geom_core::decisions! {
    /// Where a ring lies against the outline of its face.
    pub enum RingPlaceRead {
        /// The point is clear of an analytic face's outer loop, along the
        /// chart.
        Clear,
        /// Which side of an analytic outer loop a ring's point is on,
        /// asked once per shift: inside `Negative`, outside `Positive`.
        Side,
        /// The ring is clear of its outer loop, asked where the reading
        /// stopped before it showed a clearance ([`ChainSideStop`]): its
        /// escalation holds no margin.
        Unread,
        /// An analytic chart has a lever over a window.
        Arm,
        /// The loop in a slot of a merged sphere or spindle face is the
        /// face's outline ([`Body::curved_outline_ring`]).
        Outline,
    }
}

/// No fact about the face, and read on two different counts:
/// the shifts one closed channel may try in [`place_ring`], where a
/// channel past it answers [`RingMiss::Copies`]; and the product of a
/// query's copies over both channels that the spline trim reads
/// (`crate::spline_trim`'s `Trim::copies`, which reads it as `COPIES`),
/// where a product past it stops as [`ChainSideStop::Work`]. Raising it
/// moves both.
// work-bound: construction — a spline face reads its point at the foot of another cell; a ring refuses as `RingMiss::Copies`
pub(crate) const SHIFTS: usize = 9;
/// The piece visits one reading may make. Past them it reads `Near`.
// work-bound: construction — a spline face reads its point at the foot of another cell; a ring refuses, with the token of the visits
pub(crate) const PIECE_VISITS: usize = 1 << 14;
/// How many windows round a point are tried, each half the next wider.
/// Where none has arms that gate positive and a way out past the band, the
/// point reads `Near`.
// work-bound: construction — a spline face reads its point at the foot of another cell; a ring refuses as `ChainSideStop::NoWindow`
pub(crate) const HALVINGS: u32 = 6;
/// The widest window round a point is this share of the reach in each
/// channel.
pub(crate) const WINDOW_SHARE: f64 = 16.0;

/// **A face's loops in one sheet** ([`crate::Body::face_lift`]): its
/// outer loop's lift as read, and each ring's moved into the region the
/// outer loop's bounds.
#[derive(Clone, Debug)]
pub struct FaceLift<T: Real> {
    outer: Lift<T>,
    rings: Vec<PlacedRing<T>>,
}

impl<T: Real> FaceLift<T> {
    /// The outer loop's lift, as [`crate::Body::loop_lift`] reads it.
    #[must_use]
    pub fn outer(&self) -> &Lift<T> {
        &self.outer
    }

    /// The rings, in the face's loop order after its outer loop.
    #[must_use]
    pub fn rings(&self) -> &[PlacedRing<T>] {
        &self.rings
    }
}

/// One ring of a [`FaceLift`]: a placement the door decided, so it is
/// built by the door alone.
#[derive(Clone, Debug)]
pub struct PlacedRing<T: Real> {
    r#loop: LoopKey,
    by: Deck,
    lift: Lift<T>,
}

impl<T: Real> PlacedRing<T> {
    /// The ring.
    #[must_use]
    pub fn ring(&self) -> LoopKey {
        self.r#loop
    }

    /// The deck translation that moved the ring's lift
    /// ([`crate::Body::loop_lift`]) into its outer loop's region.
    #[must_use]
    pub fn by(&self) -> Deck {
        self.by
    }

    /// The moved lift: each row's lift is [`Self::by`] composed after
    /// the one [`crate::Body::loop_lift`] reads, and each image moved
    /// by that sum from the stored row ([`Lift::read_from`]), so it is
    /// rounded afresh, not the read image plus `k·p` bit for bit.
    #[must_use]
    pub fn lift(&self) -> &Lift<T> {
        &self.lift
    }
}

/// Why a face's rings have no place in its outer loop's sheet
/// ([`crate::Body::face_lift`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RingPlacementError {
    /// A loop has no lift to read.
    Gap(LiftGap),
    /// The outer loop does not close in its chart (a seamless band):
    /// its lift bounds no region to place a ring in.
    OuterOpen {
        /// How far it winds.
        winding: Winding,
    },
    /// A ring does not close in its chart. A guard no body reaches: an
    /// outer loop that winds zero bounds a disc with holes in the lifted
    /// sheet, so every ring inside it winds zero too. A ring that winds
    /// needs an outer loop that winds, and the door answers
    /// [`Self::OuterOpen`] first.
    RingOpen {
        /// The ring.
        ring: LoopKey,
        /// How far it winds.
        winding: Winding,
    },
    /// The outer loop is one point: the face has no outline
    /// ([`crate::NoOutline`]), so no region to lift. A loop that holds a
    /// self-loop whose curve has not arrived leaves it none either, and
    /// is a [`Self::Gap`] naming that half-edge.
    OuterEmpty,
    /// A ring is one vertex (`LoopBoundary::Empty`): it has no edge, so
    /// no lift and no place in the chart, and it bounds no region of the
    /// face. Tier 2 refuses one at rest (`ScaffoldingEmptyLoop`).
    RingEmpty {
        /// The ring.
        ring: LoopKey,
    },
    /// No whole-period shift puts the ring's reference point in the
    /// outer loop's region.
    NoShift {
        /// The ring.
        ring: LoopKey,
    },
    /// More than one does.
    Shifts {
        /// The ring.
        ring: LoopKey,
    },
    /// The outer loop's reach spans more shifts of a channel than the
    /// rule tries ([`SHIFTS`], a work bound), or a shift's count of
    /// periods has no `i32`.
    Copies {
        /// The ring.
        ring: LoopKey,
    },
    /// A shift's point is within the band of the outer loop along the
    /// chart, or its reading ran past its work bounds (a row whose box
    /// does not tighten, module docs), or no window round it has arms
    /// (a sphere ring stored on the twin sheet, past the pole rows).
    Undecided {
        /// The ring.
        ring: LoopKey,
        /// Why. The open frame's log holds one escalation for it at every
        /// scalar: the side's own question, on the margin of the decision
        /// in band that stopped it ([`ChainSideUnread::InBand`] carries
        /// it), or [`RingPlaceRead::Unread`], with no margin, where the reading
        /// stopped on none.
        cause: ChainSideUnread,
    },
    /// The face's chart is a spline and its trim is not read there
    /// ([`SplineTrimGap`]): the outer loop's (`ring` is `None`), or a
    /// ring's chain.
    SplineTrimUnread {
        /// The ring whose chain is not read; `None` for the outer loop's
        /// trim or the chart.
        ring: Option<LoopKey>,
        /// Why.
        cause: SplineTrimGap,
    },
}

impl RingPlacementError {
    /// The cause as a sortable word.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Gap(_) => "gap",
            Self::OuterOpen { .. } => "outer_open",
            Self::RingOpen { .. } => "ring_open",
            Self::OuterEmpty => "outer_empty",
            Self::RingEmpty { .. } => "ring_empty",
            Self::NoShift { .. } => "no_shift",
            Self::Shifts { .. } => "shifts",
            Self::Copies { .. } => "copies",
            Self::Undecided { .. } => "undecided",
            Self::SplineTrimUnread { .. } => "spline_trim_unread",
        }
    }
}

/// Why a spline face's trim is not read
/// ([`RingPlacementError::SplineTrimUnread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplineTrimGap {
    /// The face has no surface yet, mid-operation.
    Pending,
    /// The chart has no Bézier cells: a degree of zero, a knot past its
    /// degree's multiplicity or with no value, a weight not shown
    /// positive, or an insertion plan that refuses.
    NoCells,
    /// A channel the chart is decided closed in states no period, or
    /// another one.
    Periods,
    /// A loop's lift bounds no region: it is empty, lacks a joint
    /// element, or winds.
    NoClosedLift,
    /// A row is moved by a period on a channel the chart states but does
    /// not decide closed, or onto the twin sheet.
    Moved,
    /// A row's image is of a kind the trim reads no pieces of, or its
    /// Bézier decomposition does not run.
    NoPieces,
    /// A piece's box has no value.
    NoBox,
}

/// Why [`place_ring`] placed no ring: the rule's answer, before a ring
/// key names it, since the spline trim reads the rule with no door to
/// answer through ([`placed`] is the door's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RingMiss {
    /// No shift places it.
    NoShift,
    /// Two do.
    Shifts,
    /// Too many shifts to try, or a count with no `i32`.
    Copies,
    /// A shift's reading is undecided.
    Undecided(ChainSideUnread),
}

/// **A place nothing read, on the record**: no reading showed a
/// clearance, and that unread clearance is refused ([`RingPlaceRead::Unread`]),
/// an escalation with no margin.
///
/// # Errors
///
/// That escalation, always: a clearance nothing read is poison.
pub(crate) fn unread<T: Decide>(band: Band) -> Result<T, Indeterminate> {
    gate_measured(RingPlaceRead::Unread, T::from_f64(f64::NAN), band)
}

/// **The rule's answer, one it did not reach on the record** ([`unread`]):
/// a reading that stopped on no decision, or shifts past the count it
/// tries. One stopped in band left its own escalation.
///
/// # Errors
///
/// The miss, as read.
pub(crate) fn recorded<T: Decide>(
    read: Result<Shift, RingMiss>,
    band: Band,
) -> Result<Shift, RingMiss> {
    if let Err(miss @ (RingMiss::Undecided(ChainSideUnread::Stopped(_)) | RingMiss::Copies)) = read
    {
        unread::<T>(band).map_err(|_| miss)?;
    }
    read
}

/// **The door's answer from the rule's**, for `ring`: its deck, or the
/// miss in the door's words, an undecided one on the record
/// ([`recorded`]).
///
/// # Errors
///
/// The miss.
pub(crate) fn placed<T: Decide>(
    read: Result<Shift, RingMiss>,
    ring: LoopKey,
    band: Band,
) -> Result<Deck, RingPlacementError> {
    recorded::<T>(read, band)
        .map(|shift| shift.deck)
        .map_err(|miss| match miss {
            RingMiss::NoShift => RingPlacementError::NoShift { ring },
            RingMiss::Shifts => RingPlacementError::Shifts { ring },
            RingMiss::Copies => RingPlacementError::Copies { ring },
            RingMiss::Undecided(cause) => RingPlacementError::Undecided { ring, cause },
        })
}

/// One candidate move of a ring: its deck translation, and the chart
/// offset it is in `f64`, `k·p` per closed channel at the period's
/// middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shift {
    /// Whole periods per channel.
    pub(crate) deck: Deck,
    /// `(k_u·p_u, k_v·p_v)`.
    pub(crate) offset: [f64; 2],
}

/// **The ring rule**: the one shift that places a ring whose reference
/// point ([`reference_point`]) is in `at`, against an outer loop whose
/// chart hull is `reach`, on a chart whose closed channels have `periods`:
/// each a bracket, which is its value at a point scalar. On each closed
/// channel the candidates are the whole numbers of periods that bring
/// `at` within `reach` at some member of the brackets; each candidate is
/// read by `side`, in order, and the first reading that is neither a
/// first `In` nor an `Out` ends the rule.
///
/// # Errors
///
/// [`RingMiss`]: no candidate reads in, a second one does, one is
/// undecided or a closed channel's bracket has no finite ends, or a
/// channel has more than [`SHIFTS`] candidates or a count of periods past
/// `i32`.
pub(crate) fn place_ring(
    periods: [Option<(f64, f64)>; 2],
    reach: [(f64, f64); 2],
    at: [(f64, f64); 2],
    mut side: impl FnMut(Shift) -> Side,
) -> Result<Shift, RingMiss> {
    let shifts = |k: usize| -> Result<Vec<(i32, f64)>, RingMiss> {
        let Some((p0, p1)) = periods[k] else {
            return Ok(vec![(0, 0.0)]);
        };
        let (least, most) = (reach[k].0 - at[k].1, reach[k].1 - at[k].0);
        if !(p0 > 0.0 && [p1, least, most].iter().all(|x| x.is_finite())) {
            return Err(RingMiss::Undecided(ChainSideUnread::Stopped(
                ChainSideStop::NoBracket,
            )));
        }
        let lo = (least / p0).min(least / p1).floor();
        let hi = (most / p0).max(most / p1).ceil();
        let p = geom_core::bracket_mid((p0, p1));
        let n = (hi - lo).max(0.0);
        if n > SHIFTS as f64 {
            return Err(RingMiss::Copies);
        }
        (0..=n as usize)
            .map(|i| {
                let m = lo + i as f64;
                Ok((whole(m).ok_or(RingMiss::Copies)?, m * p))
            })
            .collect()
    };
    let (us, vs) = (shifts(0)?, shifts(1)?);
    let mut found = None;
    for &(ku, du) in &us {
        for &(kv, dv) in &vs {
            let shift = Shift {
                deck: Deck {
                    u: ku,
                    v: kv,
                    twin: false,
                },
                offset: [du, dv],
            };
            match side(shift) {
                Side::In if found.is_none() => found = Some(shift),
                Side::Out => {}
                Side::In => return Err(RingMiss::Shifts),
                Side::Near(cause) => return Err(RingMiss::Undecided(cause)),
            }
        }
    }
    found.ok_or(RingMiss::NoShift)
}

/// `m`, a whole number, as an `i32`, where it has one.
fn whole(m: f64) -> Option<i32> {
    // `i32::MIN` and `i32::MAX + 1` are exact in `f64`.
    #[allow(clippy::cast_possible_truncation)] // in range, and whole
    (m >= f64::from(i32::MIN) && m < -f64::from(i32::MIN)).then_some(m as i32)
}

/// **The door** ([`crate::Body::face_lift`]).
#[track_caller]
pub(crate) fn face_lift<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<FaceLift<T>, RingPlacementError> {
    // A point ring bounds no area, so it has no lift and no place; a
    // face with no outline has no region to lift.
    let area = body
        .proven_face(face)
        .area_loops()
        .map_err(|no| match no.undescribed {
            Some(half_edge) => RingPlacementError::Gap(LiftGap { half_edge }),
            None => RingPlacementError::OuterEmpty,
        })?;
    let outer_loop = area.outer().key();
    let rings: Vec<LoopKey> = area.rings().map(|(_, ring)| ring.key()).collect();
    face_lift_as(body, face, outer_loop, rings, band)
}

/// [`face_lift`] with the roles given rather than read off the face's
/// area: `outer_loop` in the outline's role and `rings` in the rings',
/// each a loop of `face`. The output merge asks which of a merged face's
/// loops is its outline this way, each in that role in turn
/// (`crate::merge_faces`, the curved role pass), before it sets the
/// record's roles. A loop given here may be one vertex, which no area
/// reading would hand over, so each is read for it.
pub(crate) fn face_lift_as<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    outer_loop: LoopKey,
    rings: Vec<LoopKey>,
    band: Band,
) -> Result<FaceLift<T>, RingPlacementError> {
    let view = body.proven_face(face);
    let outer = Lift::read(body, outer_loop).map_err(RingPlacementError::Gap)?;
    if outer.is_empty() && !rings.is_empty() {
        return Err(RingPlacementError::OuterEmpty);
    }
    let winding = outer
        .winding()
        .unwrap_or_else(|| unreachable!("a read lift is a whole loop"));
    if !winding.is_zero() {
        return Err(RingPlacementError::OuterOpen { winding });
    }
    let mut read = Vec::with_capacity(rings.len());
    for &ring in &rings {
        let lift = Lift::read(body, ring).map_err(RingPlacementError::Gap)?;
        if lift.is_empty() {
            return Err(RingPlacementError::RingEmpty { ring });
        }
        let winding = lift
            .winding()
            .unwrap_or_else(|| unreachable!("a read lift is a whole loop"));
        if !winding.is_zero() {
            return Err(RingPlacementError::RingOpen { ring, winding });
        }
        read.push(lift);
    }
    if rings.is_empty() {
        return Ok(FaceLift {
            outer,
            rings: Vec::new(),
        });
    }
    // A pending face takes the spline arm, whose reader refuses it.
    let decks = if let Ok(surface) = view.surface()
        && surface.spline_chart().is_none()
    {
        let surface = &*surface.value_view();
        let periods = ChartPeriods::of(surface, band);
        let reader = Outer::of(&outer, surface, periods.v());
        let mut decks = Vec::with_capacity(rings.len());
        for (&ring, lift) in rings.iter().zip(&read) {
            let at = reference_point(lift, &reader, band);
            let read = reader.place(at, [periods.u(), periods.v()], band);
            decks.push(placed::<T>(read, ring, band)?);
        }
        decks
    } else {
        let rings: Vec<(LoopKey, &Lift<T>)> = rings.iter().copied().zip(&read).collect();
        crate::spline_trim::ring_decks(body, face, &outer, &rings, band)?
    };
    // A ring that stays is the lift already read; a moved one is read
    // again in its new gauge, from the stored rows.
    let rings = rings
        .into_iter()
        .zip(read)
        .zip(decks)
        .map(|((ring, lift), by)| {
            let lift = if by == Deck::IDENTITY {
                lift
            } else {
                Lift::read_from(body, ring, by).map_err(RingPlacementError::Gap)?
            };
            Ok(PlacedRing {
                r#loop: ring,
                by,
                lift,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(FaceLift { outer, rings })
}

/// How many points of each row [`reference_point`] ranks: the middles
/// of that many equal parts of the row's span, none of them its ends.
/// Eight puts a sample within `π/8` of a whole-circle ring's far side
/// from a pole, so the pick reaches at least `cos(π/8)` of the ring's
/// width past its centre (`reference_point`'s rows pin it).
// work-bound: unspendable — every sample is ranked, and which point is the reference turns on how many
const REFERENCE_SAMPLES: usize = 8;

/// **The point a ring is placed by**: of its rows' images at the middles
/// of [`REFERENCE_SAMPLES`] equal parts of each row's span, the one where
/// the chart's azimuth lever reads greatest ([`Outer::lever`], the
/// lever's certified lower end, so the ranking is one at every scalar).
/// No such point is a vertex of the loop, so none lies on a chart
/// singularity a vertex may sit on (a sphere's pole), and of them the
/// one farthest from a singularity is the one whose window round it
/// gates arms soonest ([`Outer::side`]); a ring beside a pole is read
/// where it is widest of it, a ring of one row (a whole circle)
/// included. Every point of the ring is placed by the same shift, so the
/// choice decides only whether the reading settles, never what it
/// answers (module docs). It is read outside the log (ledger row F59): a
/// lever in band ranks lowest and decides nothing.
///
/// **Ties** keep the first in row order, the first sample of the first
/// row among them. On a chart whose lever is one number everywhere (a
/// cylinder's, a torus's, a plane's) every point ties, and any is as
/// good: the window round each gates the same arms.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, F59: a choice of which point of a ring to ask, which no answer rests on"
)]
fn reference_point<T: Decide>(
    lift: &Lift<T>,
    reader: &Outer<'_, T>,
    band: Band,
) -> Point2<T::Value> {
    geom_core::k_stats::unlogged("F59", || {
        pick_reference(
            lift.rows().iter().map(|row| (&row.image, row.entry_exit())),
            |q| reader.lever(q, band),
        )
    })
}

/// [`reference_point`]'s rule over `rows`, each a pcurve and its span in
/// the loop's order, ranked by `lever`.
fn pick_reference<'a, T: Decide + 'a>(
    rows: impl IntoIterator<Item = (&'a LiftedImage<T>, (T, T))>,
    lever: impl Fn(Point2<T::Value>) -> f64,
) -> Point2<T::Value> {
    let mut best: Option<(f64, Point2<T::Value>)> = None;
    for (pcurve, (entry, exit)) in rows {
        for j in 0..REFERENCE_SAMPLES {
            let at = value_at(
                pcurve,
                T::station(entry, exit, 2 * j + 1, 2 * REFERENCE_SAMPLES),
            );
            let lever = lever(at);
            if best.as_ref().is_none_or(|(b, _)| lever > *b) {
                best = Some((lever, at));
            }
        }
    }
    let Some((_, at)) = best else {
        unreachable!("a ring's loop holds a half-edge")
    };
    at
}

/// `pcurve`'s point at `t`, without its tangent: what a chain's reading
/// takes from an image.
fn value_at<T: Decide>(pcurve: &LiftedImage<T>, t: T) -> Point2<T::Value> {
    pcurve.eval(t).map(Real::without_tangent)
}

/// One piece of an outer loop's chain: a span of a lifted row's image,
/// or the straight joint between two rows' ends (a joint that closes
/// within the band, or a run along a pole or apex row). Every point and
/// box read off it is on the value channel.
#[derive(Clone)]
enum Piece<'a, T: Real> {
    Image {
        pcurve: &'a LiftedImage<T>,
        span: (T, T),
        /// The image at the span's two ends, read once: a node the piece
        /// shares with its neighbour is this value in both.
        ends: (Point2<T::Value>, Point2<T::Value>),
    },
    Segment(Point2<T::Value>, Point2<T::Value>),
}

/// The number `p` is placed at: its bracket's middle in each channel, NaN
/// where it has none.
fn place<T: Decide>(p: Point2<T>) -> [f64; 2] {
    [p.x, p.y].map(|x| x.middle().unwrap_or(f64::NAN))
}

/// `x`'s ends, the whole line where it has none.
fn held<T: Decide>(x: T) -> (f64, f64) {
    x.structure_ends()
        .map(geom_core::Ends::pair)
        .unwrap_or((f64::NEG_INFINITY, f64::INFINITY))
}

impl<'a, T: Decide> Piece<'a, T> {
    /// The image of `span` under `pcurve`, its ends read here.
    fn image(pcurve: &'a LiftedImage<T>, span: (T, T)) -> Self {
        let ends = (value_at(pcurve, span.0), value_at(pcurve, span.1));
        Piece::Image { pcurve, span, ends }
    }

    /// The piece's two ends, in the order its span runs.
    fn nodes(&self) -> (Point2<T::Value>, Point2<T::Value>) {
        match self {
            Piece::Image { ends, .. } => *ends,
            Piece::Segment(a, b) => (*a, *b),
        }
    }

    /// A box holding every point of the piece.
    fn bbox(&self) -> ChartWindow<T::Value> {
        match self {
            Piece::Image { pcurve, span, .. } => pcurve.chart_box(span.0, span.1).projected(),
            Piece::Segment(a, b) => ChartWindow {
                u_min: a.x.min(b.x),
                u_max: a.x.max(b.x),
                v_min: a.y.min(b.y),
                v_max: a.y.max(b.y),
            },
        }
    }
}

impl<T: Decide> ChainPiece<T::Value> for Piece<'_, T> {
    type Query = Point2<T::Value>;

    /// A point: its rectangle is its bracket, of size zero at a point
    /// scalar, and its ray leaves from the bracket's middle.
    fn ray(q: Point2<T::Value>) -> RayQuery {
        RayQuery {
            centre: place(q),
            rect: [held(q.x), held(q.y)],
        }
    }

    fn boxed(&self, q: Point2<T::Value>) -> Option<PieceBox<T::Value>> {
        let b = self.bbox();
        Some(PieceBox {
            gap: [
                Gap::Read((b.u_min - q.x).max(q.x - b.u_max).max(Real::zero())),
                Gap::Read((b.v_min - q.y).max(q.y - b.v_max).max(Real::zero())),
            ],
            extent: outer_ends(&b),
        })
    }

    /// A shared node is one value: a joint's segment copies the two row
    /// ends its rows' images hold ([`Outer::of`]), and the halves of a
    /// piece hold the one midpoint read for both.
    fn ends(&self) -> ([f64; 2], [f64; 2]) {
        let (a, b) = self.nodes();
        (place(a), place(b))
    }

    /// The parameter and a segment's middle are the convex step
    /// ([`geom_core::SpanLocate::homogeneous_step`]), whose enclosure
    /// does not outgrow the ends'.
    fn halves(&self) -> (Self, Self) {
        fn step<S: Decide>(x: S, y: S) -> S {
            S::homogeneous_step(x, y, S::from_f64(0.5))
        }
        match self {
            Piece::Image { pcurve, span, ends } => {
                let mid = step(span.0, span.1);
                let at = value_at(pcurve, mid);
                let part = |span, ends| Piece::Image { pcurve, span, ends };
                (
                    part((span.0, mid), (ends.0, at)),
                    part((mid, span.1), (at, ends.1)),
                )
            }
            Piece::Segment(a, b) => {
                let m = Point2::new(step(a.x, b.x), step(a.y, b.y));
                (Piece::Segment(*a, m), Piece::Segment(m, *b))
            }
        }
    }

    /// An image's ends as it reads them, and not its box over a span of no
    /// length, which can be the whole row's ([`geom_brep::Pcurve::chart_box`]).
    fn tips(&self) -> [Self; 2] {
        let (a, b) = self.nodes();
        [Piece::Segment(a, a), Piece::Segment(b, b)]
    }
}

/// A box's outer ends, `[u, v]`: it holds the box at every member. `None`
/// in a channel an end has no bracket in.
fn outer_ends<T: Decide>(b: &ChartWindow<T>) -> [Option<(f64, f64)>; 2] {
    let outer = |lo: T, hi: T| Some((lo.structure_ends()?.lo(), hi.structure_ends()?.hi()));
    [outer(b.u_min, b.u_max), outer(b.v_min, b.v_max)]
}

/// **The step to the half height of the `v` window** the chart's arms are
/// read over, at a scalar that carries no tangent: a share of the chain's
/// own extent, one number at every member. Any window whose arms gate
/// lower-bounds the same distances, so another height can leave a point
/// unread, and never on another side.
fn window_half<V: Real<Value = V>>(room: f64) -> V {
    V::from_place(room)
}

/// A chart's two inf-side arms, the azimuth's and the second channel's
/// ([`Outer::arms`]).
type Arms<V> = (InfSpeed<V>, InfSpeed<V>);

/// **An analytic face's outer loop as the ring rule reads it**: its
/// lift's rows and the joints between them, closed. No row of it is a
/// fit's, since a fit is certified on a spline chart alone
/// ([`geom_brep::PcurveCache::admit_fit`]), so its readings carry no
/// allowance; a spline trim's do ([`crate::spline_trim::Trim`]).
///
/// The reading is on the value channel, whatever the lift's scalar: what
/// leaves it is which copy of a ring lies inside, whole periods counted,
/// and the window it is read through is a place (DL5.2).
struct Outer<'a, T: Real> {
    pieces: Vec<Piece<'a, T>>,
    surface: &'a Surface<T::Value>,
    /// The second channel's period, where the chart is closed in it.
    v_period: Option<geom_brep::Period<T::Value>>,
    /// The hull of the pieces' boxes at every member, `[u, v]`; the whole
    /// line in a channel where a box has no bracket.
    reach: [(f64, f64); 2],
}

impl<'a, T: Decide> Outer<'a, T> {
    fn of(
        lift: &'a Lift<T>,
        surface: &'a Surface<T::Value>,
        v_period: Option<geom_brep::Period<T::Value>>,
    ) -> Self {
        let mut pieces = Vec::with_capacity(2 * lift.rows().len());
        let images: Vec<Piece<'a, T>> = lift
            .rows()
            .iter()
            .map(|row| Piece::image(&row.image, row.params()))
            .collect();
        // Each row's ends in the loop's order: its image runs its edge's.
        let walked = |i: usize| {
            let (a, b) = images[i].nodes();
            if lift.rows()[i].plus { (a, b) } else { (b, a) }
        };
        for (i, image) in images.iter().enumerate() {
            pieces.push(image.clone());
            let next = walked((i + 1) % images.len()).0;
            pieces.push(Piece::Segment(walked(i).1, next));
        }
        Self::from_pieces(pieces, surface, v_period)
    }

    /// The reader of the closed chain `pieces`.
    fn from_pieces(
        pieces: Vec<Piece<'a, T>>,
        surface: &'a Surface<T::Value>,
        v_period: Option<geom_brep::Period<T::Value>>,
    ) -> Self {
        let mut reach = [(f64::INFINITY, f64::NEG_INFINITY); 2];
        for piece in &pieces {
            for (hull, ends) in reach.iter_mut().zip(outer_ends(&piece.bbox())) {
                let (lo, hi) = ends.unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
                *hull = (hull.0.min(lo), hull.1.max(hi));
            }
        }
        Self {
            pieces,
            surface,
            v_period,
            reach,
        }
    }

    /// **The deck that puts a ring's point `at` in the chain's region**, by
    /// the ring rule ([`place_ring`]), each candidate moved and read
    /// by [`Self::side`].
    fn place(
        &self,
        at: Point2<T::Value>,
        periods: [Option<geom_brep::Period<T::Value>>; 2],
        band: Band,
    ) -> Result<Shift, RingMiss> {
        place_ring(
            periods.map(|p| p.map(|p| held(p.length()))),
            self.reach,
            [held(at.x), held(at.y)],
            |shift| {
                let moved = |k: i32, p: Option<geom_brep::Period<T::Value>>| {
                    p.map_or_else(Real::zero, |p| p.times(k))
                };
                let q = Point2::new(
                    at.x + moved(shift.deck.u, periods[0]),
                    at.y + moved(shift.deck.v, periods[1]),
                );
                read_side(RingPlaceRead::Side, || self.side(q, band))
            },
        )
    }

    /// **Where `q` lies against the chain, in the cover**: `In` or `Out`
    /// only where every piece is decided clear of it along the chart past
    /// the band. A window round `q` is taken whose chart arms gate
    /// definitely positive, halved until they do; every way out of it is
    /// decided past the band, so a piece's gap inside it, metered by the
    /// window's arms, lower-bounds the way to the piece. The widest window is
    /// tried first (`spline_trim`'s `Trim::windows` says why). The arms are
    /// read at `q`'s copy within half a `v` period of 0: a deck
    /// translation is an isometry of the chart.
    fn side(&self, q: Point2<T::Value>, band: Band) -> Side {
        let size = self.reach.map(|(lo, hi)| hi - lo);
        let Some(v) = self.sheet_v(q) else {
            return Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoBracket));
        };
        let mut pending = OpenRuns::default();
        for halving in 0..HALVINGS {
            let scale = WINDOW_SHARE * f64::from(1u32 << halving);
            let room = [size[0] / scale, size[1] / scale];
            let rv = window_half::<T::Value>(room[1]);
            let arms = pending.hold_on(
                || self.arms(v - rv, v + rv, band),
                |arms| arms.as_ref().err().copied().flatten(),
            );
            let Ok(arms) = arms else { continue };
            for (room, arm) in [(room[0], arms.0), (room[1], arms.1)] {
                match decide(RingPlaceRead::Clear, Margin::metered_bound(room, arm), band) {
                    Ok(Sign::Positive) => {}
                    // A wider window's arm in band may have left the room.
                    Ok(_) => return stops(pending, ChainSideStop::NoWindow),
                    Err(diag) => {
                        pending.passed("the side is undecided on this window's room");
                        return Side::Near(ChainSideUnread::InBand(diag.erased()));
                    }
                }
            }
            // This window's arms are decided, so no wider one's is asked.
            pending.passed("this window's arms are decided");
            return ray_parity_as(
                RingPlaceRead::Clear,
                &self.pieces,
                q,
                arms,
                PIECE_VISITS,
                band,
            );
        }
        stops(pending, ChainSideStop::NoWindow)
    }

    /// `q`'s second coordinate at its copy within half a `v` period of 0,
    /// where the chart is closed in `v` (a deck translation is an
    /// isometry of the chart). The copy is counted from the middle of
    /// `v`'s bracket, which every scalar has: which copy is read is
    /// gauge, not a decision. `None` where the count of periods has no
    /// `i32` or `v` has no bracket.
    fn sheet_v(&self, q: Point2<T::Value>) -> Option<T::Value> {
        Some(match self.v_period {
            None => q.y,
            Some(p) => {
                let (v, length) = (q.y.middle()?, p.length().middle()?);
                q.y - p.times(whole((v / length + 0.5).floor())?)
            }
        })
    }

    /// The azimuth's lever at `q`, as a number to rank points by: the
    /// arm [`Self::arms`] reads at `q`'s copy ([`Self::sheet_v`]) and that
    /// one latitude, by its certified lower end, which every scalar has
    /// (an `f64`'s is itself, an interval's its lower bound); a point
    /// whose arm does not gate positive ranks lowest. Not a decision: a
    /// point that ranks highest is read as any other is.
    fn lever(&self, q: Point2<T::Value>, band: Band) -> f64 {
        self.sheet_v(q)
            .and_then(|v| self.arms(v, v, band).ok())
            .and_then(|(u, _)| u.get().structure_ends().map(geom_core::Ends::pair))
            .map_or(f64::NEG_INFINITY, |(lo, _)| lo)
    }

    /// The chart's inf-side arms over the `v` window `[v_lo, v_hi]`, each
    /// gated definitely positive: the azimuth's least lever there
    /// ([`geom_brep::azimuth_lever_inf`]) and the second channel's least
    /// rate ([`polar_arm_inf`] where `v` is an angle, 1 where it is a
    /// length); a plane's coordinates are metres.
    fn arms(
        &self,
        v_lo: T::Value,
        v_hi: T::Value,
        band: Band,
    ) -> Result<Arms<T::Value>, Option<Indeterminate>> {
        let (u, v) = match *self.surface {
            Surface::Plane { .. } => (Real::one(), Real::one()),
            Surface::Nurbs(_) | Surface::Approx(_) => {
                unreachable!("a spline chart's rings are placed by its trim")
            }
            _ => (
                geom_brep::azimuth_lever_inf(self.surface, v_lo, v_hi).get(),
                polar_arm_inf(self.surface).unwrap_or_else(Real::one),
            ),
        };
        let floor = |x: T::Value| {
            x.structure_ends()
                .map(geom_core::Ends::pair)
                .map_or(f64::NAN, |(lo, _)| lo)
        };
        let gate = |arm: T::Value| {
            crate::chart_region::gate_arm_as(RingPlaceRead::Arm, arm, floor(arm), band).map_err(
                |gate| match gate {
                    crate::chart_region::ArmGate::Unbounded => None,
                    crate::chart_region::ArmGate::Escalated(diag) => Some(diag),
                },
            )
        };
        Ok((InfSpeed::new(gate(u)?), InfSpeed::new(gate(v)?)))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use core::f64::consts::{FRAC_PI_2, PI, TAU};

    use geom::Surface;
    use geom_brep::Period;
    use geom_core::predicate::Band;
    use geom_core::{Point2, Point3, Tol, Vec3};

    use super::{
        ChainSideStop, ChainSideUnread, Outer, Piece, REFERENCE_SAMPLES, RingMiss, Shift, Side,
        pick_reference, whole,
    };
    use crate::chain_parity::ChainPiece;
    use crate::entity::LoopKey;
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Interval, Sym};

    const NO_WINDOW: ChainSideUnread = ChainSideUnread::Stopped(ChainSideStop::NoWindow);
    const NO_BRACKET: ChainSideUnread = ChainSideUnread::Stopped(ChainSideStop::NoBracket);

    /// The rule on point brackets.
    fn place_ring(
        periods: [Option<f64>; 2],
        reach: [(f64, f64); 2],
        at: [f64; 2],
        side: impl FnMut(Shift) -> Side,
    ) -> Result<Shift, RingMiss> {
        let point = |x: f64| (x, x);
        super::place_ring(periods.map(|p| p.map(point)), reach, at.map(point), side)
    }

    /// The rule over a scripted reading: the shifts it tries and what it
    /// answers.
    fn run(
        periods: [Option<f64>; 2],
        reach: [(f64, f64); 2],
        at: [f64; 2],
        read: impl Fn([i32; 2]) -> Side,
    ) -> (Result<[i32; 2], RingMiss>, Vec<[i32; 2]>) {
        let mut tried = Vec::new();
        let out = place_ring(periods, reach, at, |s: Shift| {
            let k = [s.deck.u, s.deck.v];
            tried.push(k);
            read(k)
        })
        .map(|s| [s.deck.u, s.deck.v]);
        (out, tried)
    }

    #[test]
    fn one_shift_in_places_the_ring_and_its_offset_is_whole_periods() {
        let (out, tried) = run(
            [Some(TAU), None],
            [(3.1, 6.3), (0.0, 1.0)],
            [-1.5, 0.5],
            |k| if k == [1, 0] { Side::In } else { Side::Out },
        );
        assert_eq!(out, Ok([1, 0]), "the one move in; tried {tried:?}");
        assert!(
            tried.contains(&[0, 0]) && tried.iter().all(|k| k[1] == 0),
            "{tried:?}"
        );
        let offset = place_ring(
            [Some(TAU), None],
            [(3.1, 6.3), (0.0, 1.0)],
            [-1.5, 0.5],
            |s| {
                if s.deck.u == 1 { Side::In } else { Side::Out }
            },
        )
        .map(|s| s.offset);
        assert_eq!(
            offset,
            Ok([TAU, 0.0]),
            "the offset is k periods, and none on an open channel"
        );
    }

    /// The second `In` is scripted: no outer loop the readers read gives
    /// two copies of one point inside it, so a rule that took the first
    /// `In` and went on is red here alone.
    #[test]
    fn no_shift_two_shifts_and_an_undecided_one_answer_typed() {
        let reach = [(0.0, TAU), (0.0, TAU)];
        let periods = [Some(TAU), Some(TAU)];
        let (none, _) = run(periods, reach, [1.0, 1.0], |_| Side::Out);
        assert_eq!(none, Err(RingMiss::NoShift), "no move places it");
        let (two, _) = run(periods, reach, [1.0, 1.0], |k| {
            if k[1] == 0 { Side::In } else { Side::Out }
        });
        assert_eq!(two, Err(RingMiss::Shifts), "two moves place it");
        let (near, _) = run(periods, reach, [1.0, 1.0], |k| {
            if k == [0, 0] {
                Side::In
            } else {
                Side::Near(NO_WINDOW)
            }
        });
        assert_eq!(
            near,
            Err(RingMiss::Undecided(NO_WINDOW)),
            "a move undecided"
        );
        let (wide, tried) = run(
            [Some(0.1), None],
            [(0.0, 5.0), (0.0, 1.0)],
            [0.0, 0.0],
            |_| Side::In,
        );
        assert_eq!(
            (wide, tried.len()),
            (Err(RingMiss::Copies), 0),
            "more shifts than the rule tries"
        );
    }

    /// The rectangle `u ∈ [π, 2π]`, `v ∈ [−1.2, 1.2]` on the unit
    /// sphere's chart, closed in both channels, as straight pieces.
    fn sphere_half_band(surface: &Surface<f64>) -> Outer<'_, f64> {
        let corners = [(PI, -1.2), (TAU, -1.2), (TAU, 1.2), (PI, 1.2)];
        chain(surface, &corners, Some(TAU))
    }

    #[test]
    fn an_analytic_outer_loop_reads_a_point_in_out_or_near_and_a_copy_past_the_pole() {
        let eps = Tol::witness().eps();
        let sphere = unit_sphere();
        let outer = sphere_half_band(&sphere);
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |u: f64, v: f64| match outer.side(Point2::new(u, v), band) {
            Side::In => "in",
            Side::Out => "out",
            Side::Near(_) => "near",
        };
        assert_eq!(
            [
                read(4.5, 0.3),
                read(1.0, 0.3),
                read(4.5 + TAU, 0.3),
                read(4.5, 0.3 + TAU),
                read(PI + 1e-3 * eps, 0.3),
            ],
            ["in", "out", "out", "out", "near"],
            "inside; a u period off; past the outer loop's reach; a v period off, its window \
             read between the pole rows; within the band of the outer loop"
        );
        let placed = place_ring([Some(TAU), Some(TAU)], outer.reach, [4.5 - TAU, 0.3], |s| {
            let [du, dv] = s.offset;
            outer.side(Point2::new(4.5 - TAU + du, 0.3 + dv), band)
        })
        .map(|s| [s.deck.u, s.deck.v]);
        assert_eq!(
            placed,
            Ok([1, 0]),
            "a ring stored a u period below is moved up one"
        );
    }

    /// The closed chain through `corners` on `surface`'s chart, as
    /// straight pieces, closed in `v` by `v_period` where given.
    fn chain<'a>(
        surface: &'a Surface<f64>,
        corners: &[(f64, f64)],
        v_period: Option<f64>,
    ) -> Outer<'a, f64> {
        let corners: Vec<_> = corners.iter().map(|&p| at(p)).collect();
        segments(surface, &corners, v_period.map(Period::new))
    }

    fn word(side: Side) -> &'static str {
        match side {
            Side::In => "in",
            Side::Out => "out",
            Side::Near(_) => "near",
        }
    }

    fn unit_sphere() -> Surface<f64> {
        sphere_at()
    }

    /// **The analytic reader against chains a bug in its clearance or its
    /// parity would misread.** A clearance that counts any positive chart
    /// gap as clear reads the points a thousandth of `ε` off an edge, on
    /// an edge, and in the sliver thinner than the band as a side; each
    /// must be near. The offsets are in the run's `ε`, so the rows read
    /// the same at every eps row.
    /// A parity that counts a grazing ray or a vertex twice misreads the
    /// notch's iso row and the diamond's vertices.
    ///
    /// Two near readings are the reader being conservative, not the
    /// geometry being in band: a point `1e-4` below a sphere's pole row,
    /// and one `1e-3` above a cone's apex row. The window must hold a
    /// positive azimuth arm, and no window it halves to (the reach over
    /// `16·2⁵`) stays off the pole or the apex there.
    #[test]
    fn the_analytic_reader_reads_notches_vertices_slivers_poles_and_apexes() {
        let band = Band::linear(Tol::witness()).unwrap();
        // Offsets in the run's ε, which the eps rows sweep: well past the
        // band on the clear side, well inside it on the other.
        let eps = Tol::witness().eps();
        let (clear, inside) = (1e3 * eps, 1e-3 * eps);
        let sphere = unit_sphere();
        let read = |o: &Outer<'_, f64>, u: f64, v: f64| word(o.side(Point2::new(u, v), band));
        let notch = chain(
            &sphere,
            &[
                (PI, -1.2),
                (TAU, -1.2),
                (TAU, 0.3),
                (5.5, 0.3),
                (5.5, 0.8),
                (TAU, 0.8),
                (TAU, 1.2),
                (PI, 1.2),
            ],
            Some(TAU),
        );
        assert_eq!(
            [
                read(&notch, 4.0, 0.3),
                read(&notch, 6.0, 0.5),
                read(&notch, 4.0, 0.8),
                read(&notch, 6.0, 0.29),
                read(&notch, 6.0, 0.81),
                read(&notch, 4.0, 1.2),
                read(&notch, 4.0, 1.2 - clear),
                read(&notch, 4.0, 1.2 - inside),
            ],
            ["in", "out", "in", "in", "in", "near", "in", "near"],
            "the notch: its iso rows' rays, its mouth, under and over it, on the top edge, \
             a thousand ε and a thousandth of ε inside it"
        );
        let diamond = chain(
            &sphere,
            &[(4.5, -0.5), (5.5, 0.3), (4.5, 1.0), (3.5, 0.3)],
            Some(TAU),
        );
        assert_eq!(
            [
                read(&diamond, 4.5, 0.3),
                read(&diamond, 3.0, 0.3),
                read(&diamond, 5.0, 1.0),
                read(&diamond, 4.5, -0.5 + clear),
                read(&diamond, 4.5, -0.5 - clear),
            ],
            ["in", "out", "out", "in", "out"],
            "the diamond: the ray through two vertices, outside it, and either side of its \
             lowest vertex"
        );
        let cap = chain(
            &sphere,
            &[(0.0, 1.0), (TAU, 1.0), (TAU, FRAC_PI_2), (0.0, FRAC_PI_2)],
            Some(TAU),
        );
        assert_eq!(
            [
                read(&cap, 1.0, 1.3),
                read(&cap, 1.0, 1.55),
                read(&cap, 1.0, FRAC_PI_2 - 1e-4),
                read(&cap, 1.0, 0.9),
                read(&cap, 1.0, 1.3 + TAU),
                read(&cap, 1.0 + TAU, 1.3),
            ],
            ["in", "in", "near", "out", "out", "out"],
            "the polar cap: inside, near the pole row, 1e-4 under it, under the cap, and a \
             period off in either channel"
        );
        let sliver = chain(
            &sphere,
            &[(4.0, 0.0), (5.0, 0.0), (5.0, inside), (4.0, inside)],
            Some(TAU),
        );
        assert_eq!(
            read(&sliver, 4.5, 0.5 * inside),
            "near",
            "a sliver thinner than the band"
        );
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(0.4),
        ));
        let wedge = chain(
            &cone,
            &[(0.0, 0.0), (TAU, 0.0), (TAU, 1.0), (0.0, 1.0)],
            None,
        );
        assert_eq!(
            [
                read(&wedge, 1.0, 0.5),
                read(&wedge, 1.0, 1e-3),
                read(&wedge, 1.0, inside),
                read(&wedge, 1.0 + TAU, 0.5),
            ],
            ["in", "near", "near", "out"],
            "the cone from its apex row: inside, 1e-3 and a thousandth of ε above the apex, a \
             period off"
        );
    }

    /// **A sphere ring stored on the twin sheet answers undecided.** Its
    /// point `(u + π, π − v)` names the same point of the sphere as one
    /// inside the half band, but no translation reaches it, and its window
    /// lies past the pole rows, where the azimuth arm is zero
    /// (`azimuth_lever_inf` holds `|v|` at `π/2`).
    #[test]
    fn a_sphere_ring_on_the_twin_sheet_answers_undecided() {
        let band = Band::linear(Tol::witness()).unwrap();
        let sphere = unit_sphere();
        let half = chain(
            &sphere,
            &[(PI, -1.2), (TAU, -1.2), (TAU, 1.2), (PI, 1.2)],
            Some(TAU),
        );
        let at = [4.5 - PI, PI - 0.3];
        let placed = place_ring([Some(TAU), Some(TAU)], half.reach, at, |s| {
            half.side(Point2::new(at[0] + s.offset[0], at[1] + s.offset[1]), band)
        })
        .map(|s| s.deck);
        assert_eq!(
            placed,
            Err(RingMiss::Undecided(NO_WINDOW)),
            "the twin sheet's ring"
        );
    }

    /// **A torus places a ring by a move in both channels**, and an outer
    /// loop nearly a whole `v` period tall still holds one copy.
    #[test]
    fn a_torus_places_a_ring_in_both_channels() {
        let band = Band::linear(Tol::witness()).unwrap();
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let square = chain(
            &torus,
            &[(0.5, 0.5), (1.5, 0.5), (1.5, 1.5), (0.5, 1.5)],
            Some(TAU),
        );
        let place = |o: &Outer<'_, f64>, at: [f64; 2]| {
            place_ring([Some(TAU), Some(TAU)], o.reach, at, |s| {
                o.side(Point2::new(at[0] + s.offset[0], at[1] + s.offset[1]), band)
            })
            .map(|s| [s.deck.u, s.deck.v])
        };
        assert_eq!(
            place(&square, [1.0 - TAU, 1.0 + TAU]),
            Ok([1, -1]),
            "stored a period off in each channel"
        );
        let tall = chain(
            &torus,
            &[(0.5, -3.0), (1.5, -3.0), (1.5, 3.0), (0.5, 3.0)],
            Some(TAU),
        );
        assert_eq!(place(&tall, [1.0, 0.0]), Ok([0, 0]), "a loop 6 rad tall");
    }

    /// **A count of periods with no `i32` answers typed, never
    /// saturated**: past `i32`, NaN and ±∞ have no whole, so the rule
    /// answers `Copies` for a ring point stored that far, undecided for
    /// one with no finite place, and the reader
    /// answers `Near` for a point whose latitude copy it cannot count.
    #[test]
    fn a_count_past_i32_answers_copies_and_near() {
        assert_eq!(
            [
                whole(3.0),
                whole(-2_147_483_648.0),
                whole(2_147_483_648.0),
                whole(-2_147_483_649.0),
                whole(f64::NAN),
                whole(f64::INFINITY),
                whole(f64::NEG_INFINITY),
            ],
            [Some(3), Some(i32::MIN), None, None, None, None, None],
            "a whole in range, the least i32, one past each end, NaN, ±∞"
        );
        let reach = [(0.0, TAU), (0.0, 1.0)];
        for (at, miss) in [
            (1e12, RingMiss::Copies),
            (f64::NAN, RingMiss::Undecided(NO_BRACKET)),
            (f64::INFINITY, RingMiss::Undecided(NO_BRACKET)),
        ] {
            assert_eq!(
                place_ring([Some(TAU), None], reach, [at, 0.5], |_| Side::In).map(|s| s.deck.u),
                Err(miss),
                "a ring point stored at u = {at}"
            );
        }
        let band = Band::linear(Tol::witness()).unwrap();
        let sphere = unit_sphere();
        let half = chain(
            &sphere,
            &[(PI, -1.2), (TAU, -1.2), (TAU, 1.2), (PI, 1.2)],
            Some(TAU),
        );
        for v in [1e12, f64::NAN] {
            assert!(
                matches!(half.side(Point2::new(4.5, v), band), Side::Near(NO_BRACKET)),
                "a point at v = {v} has no latitude copy to read its arms at"
            );
        }
    }

    #[test]
    fn a_chart_with_no_closed_channel_reads_the_ring_where_it_is() {
        let (out, tried) = run([None, None], [(0.0, 1.0), (0.0, 1.0)], [9.0, 9.0], |_| {
            Side::In
        });
        assert_eq!(
            (out, tried),
            (Ok([0, 0]), vec![[0, 0]]),
            "one candidate, read"
        );
    }

    /// A unit sphere poled on `z` at the scalar `T`.
    fn sphere_at<T: geom_core::Decide<Value = T>>() -> Surface<T> {
        let x = |v: f64| T::from_f64(v);
        Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(x(0.0), x(0.0), x(0.0)),
                Vec3::new(x(0.0), x(0.0), x(1.0)),
                Vec3::new(x(1.0), x(0.0), x(0.0)),
            ),
            radius: geom::Radius::fixture(x(1.0), geom_core::Tol::witness()),
        }
    }

    /// The chart circle about `(cu, cv)` of radius `r`, over `t ∈ [0, 2π]`,
    /// its start `t = 0` at `(cu, cv + r)`.
    fn chart_circle<T: geom_core::Decide>(cu: f64, cv: f64, r: f64) -> geom_brep::Pcurve<T> {
        let x = |v: f64| T::from_f64(v);
        let free = |c: f64, a: f64, b: f64| geom_brep::Channel::Free {
            c: x(c),
            a: x(a),
            b: x(b),
            l: x(0.0),
        };
        geom_brep::Pcurve::Harmonic {
            u: free(cu, 0.0, r),
            v: free(cv, r, 0.0),
        }
    }

    /// The chart segment `p → q` over `t ∈ [0, 1]`.
    fn chart_segment<T: geom_core::Decide<Value = T>>(
        p: (f64, f64),
        q: (f64, f64),
    ) -> geom_brep::Pcurve<T> {
        let x = |v: f64| T::from_f64(v);
        let line = |c: f64, l: f64| geom_brep::Channel::Free {
            c: x(c),
            a: x(0.0),
            b: x(0.0),
            l: x(l),
        };
        geom_brep::Pcurve::Harmonic {
            u: line(p.0, q.0 - p.0),
            v: line(p.1, q.1 - p.1),
        }
    }

    /// The point a ring of the rows `rows` (each over `span`) is placed
    /// by on the unit sphere's chart at the scalar `T`, as `(u, v)`.
    fn picked_on_sphere<T: geom_core::Decide<Value = T>>(
        rows: &[geom_brep::Pcurve<T>],
        span: (f64, f64),
    ) -> (f64, f64) {
        let sphere = sphere_at::<T>();
        let reader = Outer::<T>::from_pieces(
            Vec::new(),
            &sphere,
            Some(Period::new(T::pi() * T::from_f64(2.0))),
        );
        let placed: Vec<_> = rows
            .iter()
            .cloned()
            .map(geom_brep::LiftedImage::Placed)
            .collect();
        let at = pick_reference(
            placed
                .iter()
                .map(|p| (p, (T::from_f64(span.0), T::from_f64(span.1)))),
            |q| reader.lever(q, Band::linear(Tol::witness()).unwrap()),
        );
        let mid = |x: T| x.middle().unwrap_or(f64::NAN);
        (mid(at.x), mid(at.y))
    }

    /// **A one-row ring beside a pole is placed by its far side.** The
    /// chart circle of radius `0.01` whose nearest point is `10⁻³` from
    /// the pole `v = π/2`, starting there: its row's middle is that
    /// nearest point. The pick reaches at least 95% of the ring's
    /// greatest lever `sin 0.021`, which eight samples meet
    /// (`cos(π/8)` of the radius past the centre) and two, four or six
    /// do not; at the interval scalar the pick is the same point, not
    /// the row's first sample.
    #[test]
    fn a_one_row_ring_beside_a_pole_is_placed_by_its_far_side() {
        let (cu, cv, r) = (1.0, FRAC_PI_2 - 0.011, 0.01);
        let far = 0.021f64.sin();
        let (u, v) = picked_on_sphere::<f64>(&[chart_circle(cu, cv, r)], (0.0, TAU));
        assert!(
            v.cos() >= 0.95 * far,
            "the pick ({u}, {v}) reads lever {} against the ring's {far}",
            v.cos()
        );
        let at = picked_on_sphere::<geom_core::Interval>(&[chart_circle(cu, cv, r)], (0.0, TAU));
        assert!(
            (at.0 - u).abs() <= 1e-12 && (at.1 - v).abs() <= 1e-12,
            "the interval scalar picks ({}, {}) where f64 picks ({u}, {v})",
            at.0,
            at.1
        );
        let first = (cu + r * (TAU / 16.0).sin(), cv + r * (TAU / 16.0).cos());
        assert!(
            (at.1 - first.1).abs() > 1e-6,
            "the interval scalar picked the row's first sample {first:?}"
        );
    }

    /// **A ring whose first row hugs a pole is placed by a later row.**
    /// The chart rectangle `u ∈ [0.5, 1.5]`, `v ∈ [π/2 − 0.2, π/2 − 10⁻⁴]`,
    /// its first row the side `10⁻⁴` from the pole: the pick lies on the
    /// far side, at both scalars.
    #[test]
    fn a_ring_whose_first_row_hugs_a_pole_is_placed_by_a_later_row() {
        let (top, bottom) = (FRAC_PI_2 - 1e-4, FRAC_PI_2 - 0.2);
        let corners = [(0.5, top), (1.5, top), (1.5, bottom), (0.5, bottom)];
        fn rows<T: geom_core::Decide<Value = T>>(c: &[(f64, f64); 4]) -> Vec<geom_brep::Pcurve<T>> {
            (0..4)
                .map(|i| chart_segment(c[i], c[(i + 1) % 4]))
                .collect()
        }
        let (_, v) = picked_on_sphere::<f64>(&rows(&corners), (0.0, 1.0));
        let (_, vi) = picked_on_sphere::<geom_core::Interval>(&rows(&corners), (0.0, 1.0));
        for (what, v) in [("f64", v), ("interval", vi)] {
            assert!(
                (v - bottom).abs() <= 1e-12,
                "{what}: the pick's v {v} is not the far side's {bottom}"
            );
        }
    }

    /// **On a chart whose lever is one number every point ties**, and the
    /// first sample of the first row is the pick: a torus's azimuth lever
    /// is `R − r` at every latitude, so the window round any point gates
    /// the same arms.
    #[test]
    fn on_a_torus_every_point_ties_and_the_first_sample_is_picked() {
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let reader = Outer::<f64>::from_pieces(Vec::new(), &torus, Some(Period::new(TAU)));
        let ring = chart_circle::<f64>(1.0, 0.3, 0.1);
        let band = Band::linear(Tol::witness()).unwrap();
        let placed = geom_brep::LiftedImage::Placed(ring.clone());
        let at = pick_reference([(&placed, (0.0, TAU))], |q| reader.lever(q, band));
        #[allow(clippy::cast_precision_loss)] // a handful of samples
        let first = ring.eval(TAU / (2.0 * REFERENCE_SAMPLES as f64));
        assert_eq!(
            (at.x, at.y),
            (first.x, first.y),
            "the first sample of the first row"
        );
    }

    // ---- Over a box ----

    /// What a reading answers and what it leaves on the log: the side,
    /// and how many escalations.
    fn read_at<T: geom_core::Decide<Value = T>>(
        outer: &Outer<'_, T>,
        q: Point2<T>,
    ) -> (&'static str, usize) {
        let bracket = geom_core::k_stats::Bracket::open();
        let side = outer.side(q, Band::linear(Tol::witness()).unwrap());
        (word(side), bracket.finish().escalations.len())
    }

    fn plane_at<T: geom_core::Decide<Value = T>>() -> Surface<T> {
        let x = |v: f64| T::from_f64(v);
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(x(0.0), x(0.0), x(0.0)),
                Vec3::new(x(0.0), x(0.0), x(1.0)),
                Vec3::new(x(1.0), x(0.0), x(0.0)),
            ),
        }
    }

    /// **At a dual the reader answers as at its base, whatever the
    /// tangents**: a chart circle's chain on a sphere, whose arms are read
    /// over the window, every number of the images and of the sphere
    /// carrying a tangent of its own. The pick is the base's bit for bit
    /// and carries no tangent (its type is `f64`'s), and each query reads
    /// its base side. Red if the reading takes any channel but the value.
    #[test]
    fn at_a_dual_a_ring_is_placed_as_at_its_base() {
        use geom_core::Dual64;
        let seeded = |x: f64| Dual64::new(x, 1e3 * (0.37 - x) * (0.9 + x));
        let free = |c: f64, a: f64, b: f64| geom_brep::Channel::Free {
            c: seeded(c),
            a: seeded(a),
            b: seeded(b),
            l: Dual64::constant(0.0),
        };
        let plain = geom_brep::LiftedImage::Placed(chart_circle::<f64>(1.0, 0.2, 0.5));
        let dual = geom_brep::LiftedImage::Placed(geom_brep::Pcurve::Harmonic {
            u: free(1.0, 0.0, 0.5),
            v: free(0.2, 0.5, 0.0),
        });
        let sphere = sphere_at::<f64>();
        let span = (Dual64::constant(0.0), seeded(TAU));
        let base = Outer::from_pieces(vec![Piece::image(&plain, (0.0, TAU))], &sphere, None);
        let read = Outer::from_pieces(vec![Piece::image(&dual, span)], &sphere, None);
        let band = Band::linear(Tol::witness()).unwrap();
        let at_base = pick_reference([(&plain, (0.0, TAU))], |q| base.lever(q, band));
        let at_dual: Point2<f64> = pick_reference([(&dual, span)], |q| read.lever(q, band));
        assert_eq!(
            [at_dual.x, at_dual.y].map(f64::to_bits),
            [at_base.x, at_base.y].map(f64::to_bits)
        );
        let sides = [(1.0, 0.2), (1.3, 0.4), (2.0, 0.2), (1.0, -0.6)].map(|(u, v)| {
            let q = Point2::new(u, v);
            (word(base.side(q, band)), word(read.side(q, band)))
        });
        assert_eq!(
            sides,
            [("in", "in"), ("in", "in"), ("out", "out"), ("out", "out")]
        );
    }

    /// The closed chain of segments through `corners`.
    fn segments<'a, T: geom_core::Decide<Value = T>>(
        surface: &'a Surface<T>,
        corners: &[Point2<T>],
        v_period: Option<Period<T>>,
    ) -> Outer<'a, T> {
        let n = corners.len();
        let pieces = (0..n)
            .map(|i| Piece::Segment(corners[i], corners[(i + 1) % n]))
            .collect();
        Outer::from_pieces(pieces, surface, v_period)
    }

    fn at<T: geom_core::Decide<Value = T>>((u, v): (f64, f64)) -> Point2<T> {
        Point2::new(T::from_f64(u), T::from_f64(v))
    }

    /// `f` at `Sym<Interval>`, handed the parameter over `[lo, hi]`.
    fn symbolic<R>((lo, hi): (f64, f64), f: impl FnOnce(Sym<Interval>) -> R) -> R {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let h = || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("h"));
            Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
        };
        with_session(budget, || f(h())).0
    }

    /// What the outline `(0, 0), (10, 0), (10, h), (0, 5)` answers for
    /// each of `queries`.
    fn slanted<T: geom_core::Decide<Value = T>>(
        h: T,
        queries: &[(f64, f64)],
    ) -> Vec<(&'static str, usize)> {
        let plane = plane_at::<T>();
        let corners = [
            at((0.0, 0.0)),
            at((10.0, 0.0)),
            Point2::new(T::from_f64(10.0), h),
            at((0.0, 5.0)),
        ];
        let outer = segments(&plane, &corners, None);
        queries.iter().map(|&q| read_at(&outer, at(q))).collect()
    }

    /// **An end with width is read on its own side of the ray.** The
    /// slanted outline, its corner `h` over a box: a point inside at every
    /// member reads in, one left of it and one right of it out, with
    /// nothing undecided, at every scalar. A corner exactly on the ray's
    /// level reads the same.
    #[test]
    fn an_outline_corner_with_width_keeps_every_side_at_every_scalar() {
        let queries = [(3.0, 2.0), (-1.0, 2.0), (12.0, 2.0)];
        let want = vec![("in", 0), ("out", 0), ("out", 0)];
        for (lo, hi) in [(6.0, 7.0), (6.0, 6.0 + 1e-12), (2.0, 2.0)] {
            for h in [lo, hi] {
                assert_eq!(slanted::<f64>(h, &queries), want, "f64, h = {h}");
            }
            assert_eq!(
                slanted(Interval::from_bounds(lo, hi), &queries),
                want,
                "Interval, h in [{lo}, {hi}]"
            );
            assert_eq!(
                symbolic((lo, hi), |h| slanted(h, &queries)),
                want,
                "Sym<Interval>, h in [{lo}, {hi}]"
            );
        }
    }

    /// **An outline that reaches the point at some member reads no side,
    /// and says so**: the corner `h` over `[0, 7]` sweeps the slanted edge
    /// across `(9, 2)`.
    #[test]
    fn an_outline_swept_across_the_point_is_undecided_on_the_record() {
        let q = [(9.0, 2.0)];
        assert_eq!(slanted::<f64>(0.0, &q)[0].0, "out");
        assert_eq!(slanted::<f64>(7.0, &q)[0].0, "in");
        for (what, (side, escalations)) in [
            ("Interval", slanted(Interval::from_bounds(0.0, 7.0), &q)[0]),
            ("Sym<Interval>", symbolic((0.0, 7.0), |h| slanted(h, &q))[0]),
        ] {
            assert_eq!(side, "near", "{what}");
            assert!(escalations > 0, "{what}: nothing on the record");
        }
    }

    /// Every pair of neighbours of the closed chain `pieces` holds its
    /// shared node at one place, bit for bit, through `depth` halvings.
    fn assert_nodes_are_placed_once<T: geom_core::Decide<Value = T>>(
        what: &str,
        mut pieces: Vec<Piece<'_, T>>,
        depth: usize,
    ) {
        for halving in 0..=depth {
            let bits = |p: [f64; 2]| p.map(f64::to_bits);
            for i in 0..pieces.len() {
                let (_, end) = pieces[i].ends();
                let (start, _) = pieces[(i + 1) % pieces.len()].ends();
                assert_eq!(
                    bits(end),
                    bits(start),
                    "{what}, {halving} halvings: piece {i} ends at {end:?}, its neighbour \
                     starts at {start:?}"
                );
            }
            pieces = pieces
                .iter()
                .flat_map(|p| {
                    let (a, b) = p.halves();
                    [a, b]
                })
                .collect();
        }
    }

    /// The chart circle of radius 1 about `(3, 2)` as two half-turn rows,
    /// closed by the joints between them as [`Outer::of`] makes them. The
    /// second row is stored a `u` period on: its joint elements move it
    /// back, by a period with width at a box scalar, and the loop closes
    /// through it.
    fn wrapped_circle<T: geom_core::Decide<Value = T>>() -> crate::pcurves::Lift<T> {
        let x = |v: f64| T::from_f64(v);
        let row = |c: T, span: (T, T)| {
            let free = |c: T, a: f64, b: f64| geom_brep::Channel::Free {
                c,
                a: x(a),
                b: x(b),
                l: x(0.0),
            };
            crate::pcurves::LiftedRow::stated_for_tests(
                geom_brep::Pcurve::Harmonic {
                    u: free(c, 0.0, 1.0),
                    v: free(x(2.0), 1.0, 0.0),
                },
                span,
                true,
            )
        };
        let stored = x(3.0) + T::tau();
        crate::pcurves::Lift::stated_for_tests(
            vec![
                row(x(3.0), (T::zero(), T::pi())),
                row(stored - T::tau(), (T::pi(), T::tau())),
            ],
            Some(crate::joint::Winding::of([])),
        )
    }

    /// **A node two pieces share is one value, placed once**, the node a
    /// loop closes on through a period included, down through the
    /// halving, at every scalar.
    #[test]
    fn a_shared_node_is_placed_once_through_the_halving_and_the_wrap() {
        fn row<T: geom_core::Decide<Value = T>>(what: &str) {
            let (plane, lift) = (plane_at::<T>(), wrapped_circle::<T>());
            assert_nodes_are_placed_once(what, Outer::of(&lift, &plane, None).pieces, 6);
        }
        row::<f64>("f64");
        row::<Interval>("Interval");
        symbolic((0.0, 0.0), |_| row::<Sym<Interval>>("Sym<Interval>"));
    }

    /// **A ray between a node's two readings counts it once.** The circle
    /// asked from inside and outside it, at its nodes' levels and at forty
    /// levels between them. Red at a halving whose two parts read their
    /// shared middle apart (one off the image, one off its chord): a ray
    /// that passes between the two places counts a crossing too many.
    #[test]
    fn an_outline_asked_at_and_between_its_nodes_levels_keeps_every_side() {
        fn row<T: geom_core::Decide<Value = T>>(what: &str) {
            let (plane, lift) = (plane_at::<T>(), wrapped_circle::<T>());
            let outer = Outer::of(&lift, &plane, None);
            let read = |q: (f64, f64), want: &str| {
                assert_eq!(read_at(&outer, at(q)).0, want, "{what} at {q:?}");
            };
            for k in 0..40 {
                let v = 1.025 + 0.05 * f64::from(k);
                let half = (1.0 - (v - 2.0f64).powi(2)).sqrt();
                read((3.0 - 0.5 * half, v), "in");
                read((3.0 - half - 0.1, v), "out");
            }
            // The circle's top and bottom, and the rows' quarter points.
            read((1.0, 1.0), "out");
            read((1.0, 3.0), "out");
            read((3.0, 2.0), "in");
            read((1.0, 2.0), "out");
        }
        row::<f64>("f64");
        row::<Interval>("Interval");
        symbolic((0.0, 0.0), |_| row::<Sym<Interval>>("Sym<Interval>"));
    }

    /// The unit sphere's outline `u ∈ [π, 2π]`, `v ∈ [−1.2, 1.2 + h]` at
    /// `T`, asked where a ring starting at each of `rings` goes, by the
    /// door's own rule: the `u` shift, or the miss's word.
    fn ring_shifts<T: geom_core::Decide<Value = T>>(
        h: T,
        rings: &[(f64, f64)],
    ) -> Vec<Result<i32, &'static str>> {
        let sphere = sphere_at::<T>();
        let x = |v: f64| T::from_f64(v);
        let top = x(1.2) + h;
        let corners = [
            Point2::new(T::pi(), x(-1.2)),
            Point2::new(T::tau(), x(-1.2)),
            Point2::new(T::tau(), top),
            Point2::new(T::pi(), top),
        ];
        let period = Period::new(T::tau());
        let outer = segments(&sphere, &corners, Some(period));
        let band = Band::linear(Tol::witness()).unwrap();
        rings
            .iter()
            .map(|&ring| {
                let read = outer.place(at(ring), [Some(period), Some(period)], band);
                super::placed::<T>(read, LoopKey::default(), band)
                    .map(|deck| deck.u)
                    .map_err(|miss| miss.name())
            })
            .collect()
    }

    /// **The rule tries every shift some member needs.** The outline's top
    /// over a box a tenth wide: a ring inside it stays, one stored a
    /// period below moves up one, one stored a period above moves down
    /// one, and one whose every copy lies outside has no place, alike at
    /// every scalar.
    #[test]
    fn a_ring_is_moved_alike_at_every_scalar_over_a_box_of_real_width() {
        let rings = [
            (4.5, 0.3),
            (4.5 - TAU, 0.3),
            (4.5 + TAU, 0.3),
            (1.0, 0.3),
            (4.5, 1.4),
        ];
        let want = vec![Ok(0), Ok(1), Ok(-1), Err("no_shift"), Err("no_shift")];
        for h in [0.0, 0.1] {
            assert_eq!(ring_shifts::<f64>(h, &rings), want, "f64, h = {h}");
        }
        assert_eq!(
            ring_shifts(Interval::from_bounds(0.0, 0.1), &rings),
            want,
            "Interval"
        );
        assert_eq!(
            symbolic((0.0, 0.1), |h| ring_shifts(h, &rings)),
            want,
            "Sym<Interval>"
        );
    }

    /// **A bracket's candidates are its members' candidates together**: a
    /// point at `[0.9, 1.1]` against a reach ending at `2`, period 1, needs
    /// the shift `+2` at its low end alone (one candidate past the edge at
    /// each side, as a point's has).
    #[test]
    fn the_rules_candidates_cover_every_member_of_a_bracket() {
        let tried = |at: (f64, f64)| {
            let mut tried = Vec::new();
            let _ = super::place_ring(
                [Some((1.0, 1.0)), None],
                [(0.0, 2.0), (0.0, 1.0)],
                [at, (0.5, 0.5)],
                |s| {
                    tried.push(s.deck.u);
                    Side::Out
                },
            );
            tried
        };
        assert_eq!(tried((0.9, 0.9)), [-1, 0, 1, 2]);
        assert_eq!(tried((1.1, 1.1)), [-2, -1, 0, 1]);
        assert_eq!(tried((0.9, 1.1)), [-2, -1, 0, 1, 2]);
    }

    /// **An undecided ring leaves an escalation at every scalar**, though
    /// its reading stopped on no margin: the sphere ring on the twin
    /// sheet, whose window has no arms.
    #[test]
    fn an_undecided_ring_is_on_the_record_at_every_scalar() {
        fn row<T: geom_core::Decide<Value = T>>(what: &str, zero: T) {
            let bracket = geom_core::k_stats::Bracket::open();
            assert_eq!(
                ring_shifts(zero, &[(4.5 - PI, PI - 0.3)]),
                [Err("undecided")],
                "{what}"
            );
            let log = bracket.finish();
            assert!(!log.escalations.is_empty(), "{what}: nothing on the record");
        }
        row("f64", 0.0);
        row("Interval", Interval::from_bounds(0.0, 0.0));
        symbolic((0.0, 0.0), |h| row("Sym<Interval>", h));
    }

    /// **A ring's record is its side, once per shift**, however far the
    /// reading halved: the slanted outline asked as the door asks it. At
    /// `f64` the corner at 1 and at 3 halve to different depths; over the
    /// box between them a point right of the outline is cleared in one
    /// channel with the other in band.
    #[test]
    fn a_rings_record_holds_its_side_and_nothing_of_the_reading() {
        fn row<T: geom_core::Decide<Value = T>>(
            what: &str,
            h: T,
            q: (f64, f64),
            want: Result<[i32; 2], RingMiss>,
        ) {
            let plane = plane_at::<T>();
            let corners = [
                at((0.0, 0.0)),
                at((10.0, 0.0)),
                Point2::new(T::from_f64(10.0), h),
                at((0.0, 5.0)),
            ];
            let outer = segments(&plane, &corners, None);
            let band = Band::linear(Tol::witness()).unwrap();
            let bracket = geom_core::k_stats::Bracket::open();
            let placed = outer
                .place(at(q), [None, None], band)
                .map(|shift| [shift.deck.u, shift.deck.v]);
            let log = bracket.finish();
            assert_eq!(placed, want, "{what} at {q:?}");
            let sign = if want.is_ok() {
                geom_core::Sign::Negative
            } else {
                geom_core::Sign::Positive
            };
            let held: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            assert_eq!(
                held,
                [(super::RingPlaceRead::Side.erased(), sign)],
                "{what} at {q:?}"
            );
            assert!(log.escalations.is_empty(), "{what} at {q:?}");
        }
        let stays = Ok([0, 0]);
        row::<f64>("f64, corner at 1", 1.0, (3.0, 2.0), stays);
        row::<f64>("f64, corner at 3", 3.0, (3.0, 2.0), stays);
        let right = (12.0, 2.0);
        row::<f64>("f64", 2.0, right, Err(RingMiss::NoShift));
        row(
            "Interval",
            Interval::from_bounds(1.0, 3.0),
            right,
            Err(RingMiss::NoShift),
        );
        symbolic((1.0, 3.0), |h| {
            row("Sym<Interval>", h, right, Err(RingMiss::NoShift));
        });
    }

    /// **A window's arm in band leaves the record where a narrower window's
    /// is decided**: on a sphere, a point whose first window reaches half a
    /// band from the pole, where the azimuth's lever is in band.
    #[test]
    fn an_arm_in_band_is_decided_past_by_a_narrower_window() {
        let band = Band::linear(Tol::witness()).unwrap();
        let sphere = unit_sphere();
        let outer = segments(
            &sphere,
            &[(0.5, 0.55), (2.5, 0.55), (2.5, 1.55), (0.5, 1.55)].map(at),
            None,
        );
        let room = (outer.reach[1].1 - outer.reach[1].0) / super::WINDOW_SHARE;
        let v = FRAC_PI_2 - room - 0.5 * band.escalate();
        assert!(
            matches!(outer.arms(v - room, v + room, band), Err(Some(_))),
            "the first window's arm is in band"
        );
        let bracket = geom_core::k_stats::Bracket::open();
        let side = super::read_side(super::RingPlaceRead::Side, || {
            outer.side(Point2::new(1.5, v), band)
        });
        let log = bracket.finish();
        assert!(matches!(side, Side::In), "{side:?}");
        assert_eq!((log.verdicts.len(), log.escalations.len()), (1, 0));
    }

    /// **A window's arms are no more than the chart's speeds on it**, on a
    /// stretched spheroid, whose latitude's rate runs between the radii:
    /// the arm that gates a ring's window is the lesser, whichever that is.
    ///
    /// Mutant: the second arm the pcurve pass's greater one
    /// (`pcurves::mint::polar_arm`), ten times over at 10:1.
    #[test]
    fn a_stretched_spheroids_arms_are_under_its_charts_speeds() {
        let band = Band::linear(Tol::witness()).unwrap();
        for (a, c) in [(1.0, 0.1), (0.1, 1.0)] {
            let spheroid = Surface::Spheroid {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radii: geom::SpheroidRadii::fixture(a, c, Tol::witness()),
            };
            let outer: Outer<'_, f64> =
                Outer::from_pieces(Vec::new(), &spheroid, Some(Period::new(TAU)));
            let (lo, hi) = (-1.2, 0.9);
            let (u, v) = outer.arms(lo, hi, band).expect("both arms gate");
            for i in 0..=16 {
                let at = lo + (hi - lo) * f64::from(i) / 16.0;
                let speeds = [spheroid.deriv_u(0.3, at), spheroid.deriv_v(0.3, at)];
                for (arm, speed) in [u.get(), v.get()].into_iter().zip(speeds) {
                    assert!(
                        arm <= speed.norm() * (1.0 + 1e-14),
                        "({a}, {c}) at {at}: {arm} over {speed:?}"
                    );
                }
            }
        }
    }

    /// **Picking the point a ring is placed by leaves nothing on the
    /// log**: a circle `5·ε` round a sphere's pole, whose every lever is in
    /// band.
    #[test]
    fn picking_a_rings_point_leaves_nothing_on_the_log() {
        let band = Band::linear(Tol::witness()).unwrap();
        let sphere = unit_sphere();
        let row = crate::pcurves::LiftedRow::stated_for_tests(
            chart_circle::<f64>(
                1.0,
                FRAC_PI_2 - 0.5 * band.escalate(),
                0.1 * band.escalate(),
            ),
            (0.0, TAU),
            true,
        );
        let winding = crate::joint::Winding::of([]);
        let lift = crate::pcurves::Lift::stated_for_tests(vec![row], Some(winding));
        let reader = Outer::from_pieces(Vec::new(), &sphere, Some(Period::new(TAU)));
        let bracket = geom_core::k_stats::Bracket::open();
        assert!(
            reader
                .arms(FRAC_PI_2 - 0.5 * band.escalate(), FRAC_PI_2, band)
                .is_err(),
            "the ring's levers do not gate"
        );
        let direct = bracket.finish();
        assert!(!direct.escalations.is_empty() || !direct.verdicts.is_empty());
        let bracket = geom_core::k_stats::Bracket::open();
        let _ = super::reference_point(&lift, &reader, band);
        let log = bracket.finish();
        assert_eq!((log.verdicts.len(), log.escalations.len()), (0, 0));
    }
}

#[cfg(test)]
#[path = "pcurves_rings_box_rows.rs"]
mod box_rows;

#[cfg(test)]
#[path = "pcurves_rings_record_rows.rs"]
mod record_rows;
