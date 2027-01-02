//! **One foot of a point on a carrier**: the one search, at `f64`, and
//! the one admission, at the scalar the body is built at (`geom-core`
//! README, DL5.2).
//!
//! A foot is a root of the along-residual `g(t) = C′(t)·(q − C(t))`, the
//! offset of `q` along the carrier's tangent: the derivative of
//! `−½|q − C(t)|²`, zero where the chord from the carrier to `q` is
//! orthogonal to it. It has no closed form on an ellipse, a spiric or a
//! spline, so it is proposed:
//!
//! - **the search** ([`search`]) runs on `f64` places read off the
//!   value channel: Gauss–Newton from the caller's seed, each step halved
//!   until the gap does not grow, held to an interval where the
//!   caller holds one. It then proves an enclosure of the residual's
//!   root about its last iterate: a bracket across which `g` is proved
//!   to change sign ([`geom_core::k_stats::prove`], `FootRead::Bracket`),
//!   of widths that double from a unit in the last place. It is the
//!   narrowest that a proof holds for, or a wider one that is proved to hold
//!   no root but that one's (`one_root`): the search starts at the width that
//!   the residual at that iterate asks for (`first_widening`). No foot is
//!   refused before every width is tried. The candidate is then bisected to the root inside it, on the residual's
//!   `f64` sign, and a bracket proved about it again where that is
//!   narrower.
//!   A held end the residual is proved not to point into is the foot's
//!   end ([`FootSearch::End`]): the interval's own end, held at `T`,
//!   with nothing to admit;
//! - **the admission** ([`StoresFoot::store_foot`]) enters the candidate
//!   through [`geom_core::solved::decide_admit`] on the residual in
//!   metres, `g / |C′|` (`FootRead::On`), with the bracket's length
//!   along the carrier as its reach: every candidate the bracket holds
//!   lies within that length of the admitted one, and the root does.
//!
//! **What reaches a node's verdict log** depends on what the caller asks
//! for, and the door it asks through says which (ledger row F55 in
//! `docs/predicate-dimension-audit.md`). Which decisions a search and its
//! admission take is the scalar's route: a proof at one scalar and a pose
//! at the other, and a point can admit a foot where a box holds an end.
//! - **A place to read on from** ([`crate::Foot`],
//!   [`crate::Curve3::seek_foot`]) leaves nothing: what is read there
//!   decides, on its own rows.
//! - **The foot as the answer** ([`crate::Curve3::settle_foot`]) is one
//!   question, `FootRead::Found`, whose record is that a foot was found.
//!
//! The bracket proves a root, not that it is the only one: a bracket
//! about a hairpin's two feet holds both, and a reader decides for every
//! candidate within the reach or refuses ([`geom_core::solved::Reach`]).
//!
//! **At a dual** the foot is the base scalar's, bit for bit: the base's
//! admission runs on the value channel, and the dual side adds the
//! tangent of the equation the root solves, `dt/dp = −(∂g/∂p)/g′(t)`
//! with `g′ = C″·(q − C) − |C′|²`, refusing where `g′` is not decided
//! nonzero (`FootRead::LiftSlope`). No tangent is set to zero.
//!
//! **A root of another equation is stored the same way**
//! ([`StoresFoot::found`]): a closest pair, a contact, a point read at one.
//! Its search ran on the value channel, its caller has decided what it
//! needs of it there, and the dual side adds the tangent of the equation
//! that the caller says it solves.

use geom_core::interval::certified_lo;
use geom_core::k_stats::{detached, prove, sealed, splice, splice_superseded};
use geom_core::solved::{CandidateBound, Checked, Unadmitted, decide_admit};
use geom_core::{Band, Decide, Dual, Indeterminate, Interval, Margin, Point3, Real, Sign, Vec3};

geom_core::decisions! {
    /// **What a foot's search and its check decide** (module docs).
    pub enum FootRead {
        /// Whether the residual changes sign across a bracket, and which
        /// way it falls through it.
        Bracket,
        /// Whether the residual at a held end points out of the interval.
        HeldEnd,
        /// Whether the residual at a bracket's end, read at the band, keeps
        /// its sign.
        BandEnd,
        /// Whether every candidate the enclosure holds is a foot.
        On,
        /// Whether a foot is found, the one question of
        /// [`crate::Curve3::settle_foot`].
        Found,
        /// Whether the residual's slope at an admitted foot is off zero, for
        /// a dual's tangent.
        LiftSlope,
        /// Which of two feet of one point is kept (ledger row F32).
        Nearer,
        /// Whether a clamped spline's two ends are one point (ledger row
        /// F32).
        Closes,
    }
}

/// The site `ONE_FOOT_MUTANT` names at compile time, which then takes
/// the reading the foot's rows hold it against ([`mutant`]).
/// `option_env!` because `scripts/gates/no-ambient-env.sh` forbids a
/// runtime read in `crates/*/src`.
const MUTANT: Option<&str> = option_env!("ONE_FOOT_MUTANT");

/// **The foot's guarantees read wrong again, one site at a time**: each
/// production site keeps a one-line hook that asks whether its site is
/// named, and answers nothing unless it is. The rows that each one reds
/// name it in their docs.
pub const MUTANT_SITES: [&str; 9] = [
    // `posed` reads every bracket and held end as steep: the bare
    // rounded sign.
    "unposed-sign",
    // A held end is claimed where the search stops at it, with no sign
    // read.
    "held-end-unproved",
    // `Foot::on_carrier` reads a seed no search admitted as admitted.
    "seed-admitted",
    // `Foot::on_carrier` decides the gap without its reach.
    "on-without-reach",
    // `pair_section`'s window without the admission's and the witness's
    // reach.
    "window-without-reach",
    // `pair_section::foot_along` without the reach.
    "foot-along-without-reach",
    // `pair_section::within_span` without the reach.
    "within-span-without-along",
    // `replace_face`'s corner within ε read with no reach.
    "gap-along-zero",
    // A steep bracket one float narrower on one side: the rows hold the
    // steep claim to the pose's rounding lever, not exact containment, so
    // they stay green under it.
    "steep-narrower",
];

/// **Whether `site` is the mutant this build names** ([`MUTANT_SITES`]):
/// always `false` in a build that names none.
#[doc(hidden)]
#[must_use]
pub fn mutant(site: &str) -> bool {
    MUTANT == Some(site)
}

/// The Gauss–Newton steps the search takes at most.
///
/// A search that spends them goes on from its last iterate, and the bracket
/// is widened about that. So a foot is the one that this many steps reach,
/// and a verdict at the edge of the band can turn on the number.
// work-bound: construction — the last iterate is what the bracket is widened about
const SEARCH_STEPS: usize = 32;

/// The bisections that move the candidate to the root inside its proved
/// bracket, and so the resolution it is placed to: `2⁻⁶⁴` of the bracket,
/// or adjacent floats where those come first, as they do but for a root
/// near a parameter of zero.
///
/// The count is that resolution, and the candidate reached is the foot.
// work-bound: construction — the candidate reached is the foot
const REFINE_STEPS: usize = 64;

/// The halvings a Gauss–Newton step is tried at before the search stops.
///
/// A step that spends them ends the search where it stands, which is where
/// the bracket is widened from.
// work-bound: construction — the search ends where it stands
const STEP_HALVINGS: usize = 16;

/// The widenings of the bracket the search has, each twice the last,
/// from a unit in the last place of `1 + |t|` to about a sixteenth of it. A
/// proof starts at the one that the residual asks for ([`first_widening`]).
///
/// A foot that spends them has no proved bracket, and some callers go on
/// with the parameter they had. They are all spent before a foot is refused,
/// but at a held end whose own sign is open.
// work-bound: construction — some callers go on with the parameter they had
const BRACKET_TRIES: usize = 48;

/// **A root of the along-residual and the enclosure its search proved**:
/// only [`search`] makes one, so a candidate stands beside a bracket a
/// proof read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enclosed {
    candidate: f64,
    bracket: (f64, f64),
    reach: f64,
    posed: Posed,
    lever: f64,
}

impl Enclosed {
    /// The candidate: the search's last iterate, inside the bracket.
    #[must_use]
    pub const fn candidate(&self) -> f64 {
        self.candidate
    }

    /// The parameters across which the residual was proved to change
    /// sign, `lo ≤ hi`.
    #[must_use]
    pub const fn bracket(&self) -> (f64, f64) {
        self.bracket
    }

    /// The bracket's length along the carrier, in metres: its width
    /// times the caller's bound on the carrier's speed over it.
    #[must_use]
    pub const fn reach(&self) -> f64 {
        self.reach
    }

    /// Which reading closed the bracket.
    #[must_use]
    pub const fn posed(&self) -> Posed {
        self.posed
    }

    /// **The pose's lever `L ÷ s`** at the bracket ([`steep`]), metres,
    /// where it was posed steep: the root's place is read as a real
    /// number to within a few units in the last place of it, which the
    /// band's headroom carries, not the reach. NaN where it was not posed
    /// steep.
    #[must_use]
    pub const fn lever(&self) -> f64 {
        self.lever
    }
}

/// **Which reading closed a foot's bracket** ([`Enclosed::posed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Posed {
    /// At a scalar whose comparisons are proofs (`Witness::Exact`): the
    /// residual's signs at the two ends, proved.
    Proved,
    /// At `f64`, posed steep (the lever `L ÷ s` within the session
    /// box): two adjacent floats whose `f64` residuals change sign, read
    /// as real numbers.
    Steep,
    /// At `f64`, posed shallow: two ends whose residuals in metres are
    /// decided past the band, on opposite sides.
    Shallow,
}

/// The door reads the bracket as the enclosure its search proved, and
/// its length along the carrier as how far another candidate's point
/// could lie ([`geom_core::solved::Encloses`]).
impl geom_core::solved::Encloses for Enclosed {
    fn over(&self) -> (f64, f64) {
        self.bracket
    }

    fn length(&self) -> Option<f64> {
        Some(self.reach)
    }
}

/// Which end of a held interval a foot stands at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldEnd {
    /// The interval's lower end.
    Lo,
    /// The interval's upper end.
    Hi,
}

/// **What the search found** ([`search`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootSearch {
    /// A root, with the enclosure the search proved.
    Root(Enclosed),
    /// An end of the held interval, where the residual was shown, by
    /// the same reading a bracket's ends take, not to point into it: the
    /// distance does not fall into the interval there, so the end is the
    /// interval's nearest point near the seed.
    End(HeldEnd),
    /// No enclosure was shown: the search's last iterate, a place.
    Unproved {
        /// The last iterate.
        last: f64,
    },
    /// The only root about the last iterate is a farthest point: the
    /// residual rises through it, so the distance has a maximum there,
    /// and it is no foot.
    Farthest {
        /// The last iterate.
        last: f64,
    },
}

/// The carrier's point and first derivative at an end of the held
/// interval ([`Reads::end`]).
pub type EndJet<'a, V> = &'a dyn Fn(HeldEnd) -> (Point3<V>, Vec3<V>);

/// **What the search reads of a carrier**, at places on the value
/// channel ([`search`]).
pub struct Reads<'a, V: Real> {
    /// The point and the first and second derivative at a place.
    pub jet: &'a dyn Fn(f64) -> (Point3<V>, Vec3<V>, Vec3<V>),
    /// A bound on the carrier's speed over every parameter between two
    /// places, NaN where there is none.
    pub speed_hi: &'a dyn Fn(f64, f64) -> f64,
    /// Bounds on the carrier's speed, and on its second and third derivative, over
    /// every parameter between two places: infinite or NaN where there is none. A
    /// proved bracket reads them, for whether it holds one root.
    pub rates_hi: &'a dyn Fn(f64, f64) -> [V; 3],
    /// The scale the rounding of the carrier's points is relative to
    /// between two places ([`steep`]): the largest coordinate magnitude
    /// of a region that holds the carrier there. A posed bracket reads
    /// it, a proved one does not.
    pub far: &'a dyn Fn(f64, f64) -> f64,
    /// The point and the first derivative at an end of the held interval,
    /// as the caller holds that end. An end is the model's own parameter
    /// and no place the search chose: over a box, a point the carrier's
    /// own end defines reads its residual there identically zero, which a
    /// place, an unknown of its own, never does. `None` where the caller
    /// holds its ends as places.
    pub end: Option<EndJet<'a, V>>,
}

/// **`f` handed the reads of `carrier`** ([`Reads`]), at places. The
/// scale ([`Reads::far`]) is the largest coordinate magnitude of the
/// carrier's cover over its whole domain or period, whatever the bracket.
/// A line has no domain, and its cover is the bracket's segment. It is infinite where the carrier has no cover. A
/// cover is read only where a bracket is posed: once per value of a
/// spline, which holds the scale, and once per call for a conic.
pub fn with_reads<V: Decide<Value = V>, R>(
    carrier: &crate::Curve3<V>,
    f: impl FnOnce(&Reads<'_, V>) -> R,
) -> R {
    let hi_of = |x: V| {
        x.structure_ends()
            .map(geom_core::Ends::pair)
            .map_or(f64::NAN, |(_, hi)| hi)
    };
    let speed_hi = |a: f64, b: f64| hi_of(carrier.speed_hi_between_at(a, b));
    let scale_over = |a: f64, b: f64| {
        carrier.cover_over_at(a, b).map_or(f64::INFINITY, |c| {
            let largest = crate::cover::box_reach(c.box_in(&crate::cover::BoxAxes::World));
            largest
                .structure_ends()
                .map_or(f64::INFINITY, geom_core::Ends::hi)
        })
    };
    let whole = || {
        let (lo, hi) = carrier.domain();
        scale_over(mid(lo), mid(hi))
    };
    let conic = core::cell::OnceCell::new();
    let far = |a: f64, b: f64| match carrier {
        crate::Curve3::Nurbs(n) => n.held_scale(whole),
        crate::Curve3::Periodic(p) => p.held_scale(whole),
        crate::Curve3::Circle(_) | crate::Curve3::Ellipse(_) | crate::Curve3::Spiric { .. } => {
            *conic.get_or_init(whole)
        }
        crate::Curve3::Line(_) => scale_over(a.min(b), a.max(b)),
    };
    let jet = |s: f64| carrier.jet_at(s);
    let rates_hi = |a: f64, b: f64| carrier.rates_hi_between_at(a, b);
    f(&Reads {
        jet: &jet,
        speed_hi: &speed_hi,
        rates_hi: &rates_hi,
        far: &far,
        end: None,
    })
}

/// **The equation of `q`'s foot at a place of a carrier**, `(c, d1, d2)`
/// the carrier's point and derivatives there: the along-residual
/// `g = C′·(q − C)`, and how fast it falls along the carrier,
/// `|C′|² − C″·(q − C)`, positive at a least distance.
fn foot_equation<T: Real>(q: Point3<T>, (c, d1, d2): (Point3<T>, Vec3<T>, Vec3<T>)) -> (T, T) {
    let off = q - c;
    (d1.dot(off), d1.dot(d1) - d2.dot(off))
}

/// **The Newton step of `q`'s foot from a place of a carrier**, `(c, d1,
/// d2)` the carrier's point and derivatives there: for
/// [`StoresFoot::found`], the step that gives a foot its tangent. Its
/// divisor is positive where the carrier's radius of curvature there is
/// past the gap; at a carrier's own centre of curvature there is no foot
/// to follow, and the step is not real.
#[must_use]
pub fn foot_step<T: Real>(q: Point3<T>, jet: (Point3<T>, Vec3<T>, Vec3<T>)) -> T {
    let (along, fall) = foot_equation(q, jet);
    along / fall
}

/// The along-residual `C′·(q − C)` and the speed `|C′|`, read at `T`.
fn along<T: Real>(q: Point3<T>, (c, d1): (Point3<T>, Vec3<T>)) -> (T, T) {
    (d1.dot(q - c), d1.norm())
}

/// The middle of a value's bracket: the `f64` the search reads, NaN for
/// poison.
fn mid<V: Decide>(x: V) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// **Whether a foot's residual is posed steep at `f64`** (the geom-core
/// README's "Float rounding", the re-posing paragraph, PR 6964;
/// `[simple.conditioned]`). The residual is `g(t) = C′(t)·(q − C(t))`,
/// and the place of its root is `g` over its slope. `q` is an exact
/// `f64` input, so `g`'s rounding comes from evaluating `C` and `C′`,
/// relative to the carrier's own coordinates, and from the difference
/// `q − C` and the product, relative to `|q − C|`: per unit of `|C′|`, a
/// few units in the last place of `L = ‖hull‖∞ + |q − C|`, the largest
/// coordinate magnitude of the carrier's cover (rounding is per
/// coordinate; [`Reads::far`]) and a bound on the gap over the bracket
/// (the larger end gap and the bracket's length along the carrier). `L`
/// leaves out `C′`'s own rounding against a gap much longer than the
/// carrier's features, which is more than those few units
/// (`work/scalar/a-foots-steep-lever-leaves-out-the-tangents-own-rounding`).
/// Dividing by the slope per unit speed,
/// `s = |g′| ÷ |C′|²` (the least at the bracket's two ends,
/// `g′ = C″·(q − C) − |C′|²`), the root's place moves by a few units in
/// the last place of `L ÷ s` along the carrier: the lever. Steep where
/// it is within `reach`, the run's rounding reach `R`
/// ([`geom_core::Tol::rounding_reach`], read by the caller through that
/// one door): there the rounding is the band's headroom's, and `f64`
/// residuals are read as real numbers. A caller that holds only a band
/// passes the session box ([`geom_core::tolerance::SESSION_BOX_EXTENT`]),
/// which every admitted run's `R` reaches, until `R` reaches it. A slope
/// that is not a number, or not negative (a farthest point), is shallow.
fn steep(lever: f64, slope: f64, reach: f64) -> bool {
    slope > 0.0 && lever <= reach * slope
}

/// **The one search of a foot** (module docs): from `seed`, held to
/// `hold` where there is one, on the carrier `reads` reads at places,
/// its shallow brackets' ends decided against `band`, and posed at `f64`
/// against `rounding_reach` ([`steep`]).
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F55): the foot's bracket is the scalar's route, off the log; only a search that shows no foot hands on the escalations it left"
)]
pub fn search<V: Decide<Value = V>>(
    reads: &Reads<'_, V>,
    q: Point3<V>,
    seed: f64,
    hold: Option<(f64, f64)>,
    band: Band,
    rounding_reach: f64,
) -> FootSearch {
    let jet = reads.jet;
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let read = |t: f64| {
        let (c, d1, _) = jet(t);
        let off = q - c;
        (mid(d1.dot(off)), mid(d1.dot(d1)), mid(off.norm()))
    };
    let mut t = clamp(seed);
    let (mut g, mut speed2, mut gap) = read(t);
    for _ in 0..SEARCH_STEPS {
        // The Gauss–Newton step, halved until it does not grow the gap: a
        // step that overshoots a far point's foot is shortened, not
        // dropped.
        let mut step = g / speed2;
        let mut taken = None;
        for _ in 0..STEP_HALVINGS {
            let next = clamp(t + step);
            if !next.is_finite() || next == t {
                break;
            }
            let (g1, s1, gap1) = read(next);
            // A step that grows the gap, or reads no number, is not taken.
            if gap1.partial_cmp(&gap).is_some_and(|o| o.is_le()) {
                taken = Some((next, g1, s1, gap1));
                break;
            }
            step *= 0.5;
        }
        let Some(next) = taken else {
            break;
        };
        (t, g, speed2, gap) = next;
    }
    if !t.is_finite() {
        return FootSearch::Unproved { last: t };
    }
    // The bracket is the scalar's route: proved at a scalar whose
    // comparisons are proofs, posed at `f64`. Its verdicts stay off the
    // node's log and only the admission's reach it. Where no foot is shown
    // an escalation the route left live would reach it; today none is left,
    // a guard for a future route (ledger row F55).
    geom_core::k_stats::unlogged_but_escalations(
        "F55",
        || match V::WITNESS {
            #[cfg(test)]
            geom_core::Witness::Exact if d8_probe::OLD.get() => d8_probe::old_proved(reads, q, t, hold),
            geom_core::Witness::Exact if d8_old::asked() => d8_old::old_proved(reads, q, t, hold),
            geom_core::Witness::Exact => proved(reads, q, t, hold),
            geom_core::Witness::Inexact => posed(reads, q, t, hold, (band, rounding_reach)),
        },
        |found| {
            matches!(
                found,
                FootSearch::Unproved { .. } | FootSearch::Farthest { .. }
            )
        },
    )
}

/// The residual `g` at a place, at `V`.
fn residual_at<V: Decide<Value = V>>(reads: &Reads<'_, V>, q: Point3<V>, t: f64) -> V {
    let (c, d1, _) = (reads.jet)(t);
    along(q, (c, d1)).0
}

/// **The bracket at a scalar whose comparisons are proofs**: the
/// narrowest about `t` whose ends' residual signs are proved, positive
/// below and negative above (a minimum of the distance:
/// `FootRead::Bracket`), the candidate then bisected to the root inside
/// it and re-bracketed where that is narrower. A held end the residual is
/// proved not to point into is that end (`FootRead::HeldEnd`).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door: a foot proved over windows of several widths: each window that does not prove it is superseded by the next, and each that does by a narrower one or by one that holds a foot"
)]
fn proved<V: Decide<Value = V>>(
    reads: &Reads<'_, V>,
    q: Point3<V>,
    t: f64,
    hold: Option<(f64, f64)>,
) -> FootSearch {
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let residual = |t: f64| residual_at(reads, q, t);
    let at_end = |which: HeldEnd, place: f64| {
        reads
            .end
            .map_or_else(|| residual(place), |end| along(q, end(which)).0)
    };
    if let Some(end) = held_end_proved(hold, t, &at_end) {
        return FootSearch::End(end);
    }
    // The bracket of `widening`'s width about `t`, with its proof's record and
    // whether the residual falls through it, where its sign change is proved.
    // The record is both readings', so a bracket that is left leaves neither.
    let bracket_at = |t: f64, widening: usize| {
        let half = half_width(t, widening);
        let (a, b) = (clamp(t - half), clamp(t + half));
        if a >= b {
            return None;
        }
        let (falls, record) = detached(|| {
            let (at_a, at_b) = (residual(a), residual(b));
            let changes = prove(FootRead::Bracket, Margin::sign_of(at_a * at_b));
            (changes == Ok(Sign::Negative))
                .then(|| prove(FootRead::Bracket, Margin::sign_of(at_a)) == Ok(Sign::Positive))
        });
        let Some(falls) = falls else {
            splice_superseded(record);
            return None;
        };
        Some(((a, b), record, falls))
    };
    // Whether every bracket about `t` ends at `t` itself, a held end, with the
    // residual's sign open there: no width settles that one.
    let end_open = |t: f64| {
        let held = hold.is_some_and(|(lo, hi)| t == lo || t == hi);
        if dm(4) { return held; }
        held && {
            let (r, record) = detached(|| prove(FootRead::Bracket, Margin::sign_of(residual(t))));
            splice_superseded(record);
            !matches!(r, Ok(Sign::Positive | Sign::Negative))
        }
    };
    // The narrowest such bracket of all, or one that holds no root but that one's:
    // from the first width that the residual at `t` leaves room for, up while no
    // width is proved and each is shown to hold one root at most, and down while a
    // narrower one is proved. Whatever it holds, a narrower one that is proved
    // holds too. Else every width that is left, in turn.
    let bracket_about = |t: f64| {
        if end_open(t) {
            return None;
        }
        let jet = (reads.jet)(t);
        let first = first_widening(foot_equation(q, jet), t);
        let mut next = first;
        while next < BRACKET_TRIES && one_root(reads, q, jet, half_width(t, next), t) {
            let Some(mut narrowest) = bracket_at(t, next) else {
                next += 1;
                continue;
            };
            if next == first && !dm(11) {
                for proved in (0..first).rev().map_while(|w| bracket_at(t, w)) {
                    splice_superseded(core::mem::replace(&mut narrowest, proved).1);
                }
            }
            return Some(narrowest);
        }
        let mut left = (0..if dm(12) { 0 } else { first }).chain(next..BRACKET_TRIES);
        left.find_map(|w| bracket_at(t, w))
    };
    let Some(((a, b), record, falls)) = bracket_about(t) else {
        return FootSearch::Unproved { last: t };
    };
    if !falls {
        // Its sign change is proved, so what it leaves open is the fall.
        splice(record);
        return FootSearch::Farthest { last: t };
    }
    let refined = bisected(reads, q, (a, b));
    let ((a, b), record) = match bracket_about(refined) {
        Some(((a2, b2), record2, true)) if b2 - a2 < b - a => {
            splice_superseded(record);
            ((a2, b2), record2)
        }
        Some((_, record2, _)) => {
            splice_superseded(record2);
            ((a, b), record)
        }
        None => ((a, b), record),
    };
    splice(record);
    enclosed(reads, refined, (a, b), (Posed::Proved, f64::NAN))
}

/// Review mutants (d8): `D8_M` names one at run time, in test builds.
fn dm(n: u32) -> bool {
    #[cfg(test)]
    { static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
      return *M.get_or_init(|| std::env::var("D8_M").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == n; }
    #[cfg(not(test))]
    { let _ = n; false }
}

/// **Whether the residual has one root at most within `half` of `t`, at every member**:
/// its slope is proved to keep one sign there ([`slope_bounds`]).
fn one_root<V: Decide<Value = V>>(
    reads: &Reads<'_, V>,
    q: Point3<V>,
    jet: (Point3<V>, Vec3<V>, Vec3<V>),
    half: f64,
    t: f64,
) -> bool {
    if dm(3) { return true; }
    let half = if dm(14) { half * 0.25 } else { half };
    slope_bounds(reads, q, jet, half, t)
        .into_iter()
        .any(|bound| certified_lo(bound) > 0.0)
}

/// **Bounds on the residual's slope within `half` of `t`**: two that it falls by at least,
/// and one that it rises by at least. `jet` is the carrier's at `t`.
///
/// The residual falls at `|C′|² − C″·(q − C)`. Over the bracket let `|C′| ≤ v`,
/// `|C″| ≤ a` and `|C‴| ≤ j`, and let `q` be within `g` of the carrier, which is its
/// distance at `t` and `v·half` more.
/// - The fall changes at `3C′·C″ − C‴·(q − C)`, so it stays within
///   `half·(3va + jg)` of what it is at `t`.
/// - Where no `j` is known, it is at least `|C′|² − ag`, with `|C′|` at least
///   what it is at `t` less `a·half`.
///
/// Each number read enters as the interval that it certifies, and where there is none as
/// poison, which the bounds that read it then are.
fn slope_bounds<V: Decide<Value = V>>(
    reads: &Reads<'_, V>,
    q: Point3<V>,
    jet: (Point3<V>, Vec3<V>, Vec3<V>),
    half: f64,
    t: f64,
) -> [Interval; 3] {
    let held = |x: V| {
        let ends = x.structure_ends().map(geom_core::Ends::pair);
        let (lo, hi) = ends.unwrap_or((f64::NAN, f64::NAN));
        Interval::from_bounds(lo, hi)
    };
    let [v, a, j] = (reads.rates_hi)(if dm(16) { t } else { t - half }, t + half);
    let (v, a, j) = (held(v), held(a), held(j));
    let zero = Interval::zero();
    let j = if dm(2) { zero } else { j };
    let j = if dm(8) && !certified_lo(j).is_finite() { zero } else { j };
    let a = if dm(9) && !certified_lo(a).is_finite() { v } else { a };
    let fall = if dm(15) { Interval::from_f64(mid(foot_equation(q, jet).1)) } else { held(foot_equation(q, jet).1) };
    let (off, speed) = (held((q - jet.0).norm()), held(jet.1.norm()));
    // from_f64: concrete — a width the search chose, exact as it stands
    let half = Interval::from_f64(half);
    let g = if dm(6) { off } else { off + v * half };
    let three = if dm(7) { 1.0 } else { 3.0 };
    let change = half * (Interval::from_f64(three) * v * a + j * g);
    let slowest = (if dm(5) { speed } else { speed - a * half }).max(Interval::zero());
    if dm(1) { return [fall + change, slowest.powi(2) - a * g, -fall - change]; }
    if dm(10) { return [fall - change, slowest.powi(2) - a * g, -fall]; }
    if dm(17) { return [fall - change, slowest.powi(2) + a * g, -fall - change]; }
    [fall - change, slowest.powi(2) - a * g, -fall - change]
}

/// Half the width of the `widening`th bracket about `t` that the search
/// tries ([`BRACKET_TRIES`]).
fn half_width(t: f64, widening: usize) -> f64 {
    let unit = 1.0 + t.abs();
    #[allow(clippy::cast_precision_loss)]
    let doublings = (1_u64 << widening) as f64;
    (unit.next_up() - unit) * doublings
}

/// **Where the search for a bracket about `t` starts**: the first widening past how far
/// off a root is by the residual's slope at `t`, or the last there is. That is the residual
/// `along` there, at its farthest from zero, over how fast it falls, `fall`.
///
/// It is an estimate and proves nothing. A narrower bracket can be proved too, where the
/// residual's enclosure is wider at `t` than about it. And where the slope at `t` is not
/// the slope beside it, the width may be past the next root, where the sign change is lost
/// again. So the search rests on it only where [`one_root`] holds.
/// It is the first of all where the number is none.
fn first_widening<V: Decide>((along, fall): (V, V), t: f64) -> usize {
    let far = along
        .structure_ends()
        .map(geom_core::Ends::pair)
        .map_or(f64::NAN, |(lo, hi)| lo.abs().max(hi.abs()));
    let root = far / mid(fall).abs();
    if root.is_nan() {
        return 0;
    }
    (0..BRACKET_TRIES - 1)
        .find(|&w| half_width(t, w) > root)
        .unwrap_or(BRACKET_TRIES - 1)
}

/// A held end at a proving scalar: `t` at the end, and the residual there,
/// read at the end as the caller holds it ([`Reads::end`]),
/// proved not to point into the interval (`FootRead::HeldEnd`).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door: a held end proved by its residual's sign: spliced where it proves the end, superseded where the search goes on"
)]
fn held_end_proved<V: Decide<Value = V>>(
    hold: Option<(f64, f64)>,
    t: f64,
    residual: &impl Fn(HeldEnd, f64) -> V,
) -> Option<HeldEnd> {
    let (lo, hi) = hold?;
    let at = |end: f64, out: Sign, which: HeldEnd| {
        (t == end).then(|| {
            if mutant("held-end-unproved") {
                return Some(which);
            }
            let held_there =
                |r: &Result<Sign, _>| matches!(r, Ok(s) if *s == out || *s == Sign::Zero);
            let r = sealed(|| prove(FootRead::HeldEnd, Margin::sign_of(residual(which, end))))
                .splice_where(held_there);
            held_there(&r).then_some(which)
        })?
    };
    at(lo, Sign::Negative, HeldEnd::Lo).or_else(|| at(hi, Sign::Positive, HeldEnd::Hi))
}

/// The candidate bisected to the root inside `(a, b)` on the residual's
/// `f64` sign, falling from `a` to `b`.
fn bisected<V: Decide<Value = V>>(reads: &Reads<'_, V>, q: Point3<V>, (a, b): (f64, f64)) -> f64 {
    let sign = |x: f64| mid(residual_at(reads, q, x));
    let (mut lo, mut hi) = (a, b);
    for _ in 0..REFINE_STEPS {
        let m = geom_core::bracket_mid((lo, hi));
        if m <= lo || m >= hi {
            break;
        }
        if sign(m) > 0.0 {
            lo = m;
        } else {
            hi = m;
        }
    }
    geom_core::bracket_mid((lo, hi))
}

/// The enclosure: the candidate, the bracket, and its length along the
/// carrier, rounded up.
fn enclosed<V: Real>(
    reads: &Reads<'_, V>,
    candidate: f64,
    (a, b): (f64, f64),
    (posed, lever): (Posed, f64),
) -> FootSearch {
    FootSearch::Root(Enclosed {
        candidate,
        bracket: (a, b),
        reach: ((b - a).next_up() * (reads.speed_hi)(a, b)).next_up(),
        posed,
        lever,
    })
}

/// **The bracket at `f64`, posed first** (module docs, [`steep`]): the
/// `f64` residual's sign change about `t` is closed to two adjacent
/// floats, and the pose read there. Steep: those two floats are the
/// bracket, their residuals' signs read as real numbers. Shallow: each
/// end moves outward until its residual in metres is decided past the
/// band (`FootRead::BandEnd`), positive below and negative above. A
/// held end is read the same way. Where nothing decides inside the
/// widening budget, no enclosure is shown.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door: an end's pose read on the row it is asked under, held for the search that answers from it or passes"
)]
fn posed<V: Decide<Value = V>>(
    reads: &Reads<'_, V>,
    q: Point3<V>,
    t: f64,
    hold: Option<(f64, f64)>,
    (band, rounding_reach): (Band, f64),
) -> FootSearch {
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let g = |x: f64| mid(residual_at(reads, q, x));
    // `|C − q|` over a bracket, from above: the larger end gap and the
    // bracket's length along the carrier.
    let gap = |x: f64| {
        let (c, _, _) = (reads.jet)(x);
        mid((q - c).norm())
    };
    let lever =
        |a: f64, b: f64| (reads.far)(a, b) + gap(a).max(gap(b)) + (b - a) * (reads.speed_hi)(a, b);
    // `|g′| ÷ |C′|²` at a place, NaN where the slope rises (a farthest
    // point) or reads no number.
    let slope = |x: f64| {
        let (c, d1, d2) = (reads.jet)(x);
        let (gp, s2) = (mid(d2.dot(q - c) - d1.dot(d1)), mid(d1.dot(d1)));
        if gp < 0.0 { -gp / s2 } else { f64::NAN }
    };
    // The lever `L ÷ s` of a bracket posed steep.
    let steep_lever = |a: f64, b: f64| {
        let (lever, slope) = (lever(a, b), slope(a).min(slope(b)));
        (mutant("unposed-sign") || steep(lever, slope, rounding_reach)).then(|| lever / slope)
    };
    // A residual in metres decided past the band, under `row`.
    let decided = |x: f64, row| {
        let (c, d1, _) = (reads.jet)(x);
        let (gx, speed) = along(q, (c, d1));
        detached(|| geom_core::k_stats::decide_reported(row, Margin::of(gx / speed), band))
    };
    if let Some((lo, hi)) = hold {
        for (end, which, inward, out) in [
            (lo, HeldEnd::Lo, lo.next_up(), Sign::Negative),
            (hi, HeldEnd::Hi, hi.next_down(), Sign::Positive),
        ] {
            if t != end {
                continue;
            }
            if mutant("held-end-unproved") {
                return FootSearch::End(which);
            }
            if steep_lever(end, inward).is_some() {
                let ge = g(end);
                let points_out = match out {
                    Sign::Negative => ge <= 0.0,
                    _ => ge >= 0.0,
                };
                if points_out {
                    return FootSearch::End(which);
                }
            } else {
                let (r, record) = decided(end, FootRead::HeldEnd);
                match r {
                    Ok(d) if d.sign == out => {
                        splice(record);
                        return FootSearch::End(which);
                    }
                    Ok(d) if d.sign != Sign::Zero => splice_superseded(record),
                    _ => {
                        splice_superseded(record);
                        return FootSearch::Unproved { last: t };
                    }
                }
            }
        }
    }
    // The `f64` sign change about `t`, widened from a unit in the last
    // place of `1 + |t|`, then closed to adjacent floats.
    let unit = 1.0 + t.abs();
    let mut half = unit.next_up() - unit;
    let mut found = None;
    for _ in 0..BRACKET_TRIES {
        let (a, b) = (clamp(t - half), clamp(t + half));
        if a < b && g(a) * g(b) <= 0.0 {
            found = Some((a, b));
            break;
        }
        half *= 2.0;
    }
    let Some((a, b)) = found else {
        return FootSearch::Unproved { last: t };
    };
    // Closed to adjacent floats on the `f64` sign, whichever way it
    // changes: at a steep pose which way is decided by the slope, and at
    // a shallow one by the band-decided ends below.
    let falls = g(a) > 0.0 || (g(a) == 0.0 && g(b) < 0.0);
    let (mut lo, mut hi) = (a, b);
    for _ in 0..REFINE_STEPS {
        let m = geom_core::bracket_mid((lo, hi));
        if m <= lo || m >= hi {
            break;
        }
        if (g(m) > 0.0) == falls {
            lo = m;
        } else {
            hi = m;
        }
    }
    let candidate = if g(lo) == 0.0 { lo } else { hi };
    // Steep: the slope `g′` is negative there (a minimum of the
    // distance), so the two floats' residuals, read as real numbers,
    // fall across them whatever their rounded readings show.
    if let Some(posed_lever) = steep_lever(lo, hi) {
        let (lo, hi, candidate) = if mutant("steep-narrower") {
            (lo, lo, lo)
        } else {
            (lo, hi, candidate)
        };
        return enclosed(reads, candidate, (lo, hi), (Posed::Steep, posed_lever));
    }
    // Shallow: each end moves outward until its residual is decided past
    // the band, positive below the root and negative above it.
    let outward = |from: f64, sense: f64, want: Sign| {
        let mut step = (1.0 + from.abs()).next_up() - (1.0 + from.abs());
        for _ in 0..BRACKET_TRIES {
            let x = clamp(from + sense * step);
            let (r, record) = decided(x, FootRead::BandEnd);
            match r {
                Ok(d) if d.sign == want => return Ok((x, record)),
                Ok(d) if d.sign != Sign::Zero => {
                    splice_superseded(record);
                    return Err(Some(d.sign));
                }
                _ => splice_superseded(record),
            }
            if x == from + sense * step || hold.is_none() {
                step *= 2.0;
            } else {
                // Held at the interval's end, undecided.
                return Err(None);
            }
        }
        Err(None)
    };
    match (
        outward(lo, -1.0, Sign::Positive),
        outward(hi, 1.0, Sign::Negative),
    ) {
        (Ok((a, ra)), Ok((b, rb))) => {
            splice(ra);
            splice(rb);
            enclosed(reads, candidate, (a, b), (Posed::Shallow, f64::NAN))
        }
        (a, b) => {
            // An end decided on the wrong side: the residual rises
            // through the root, a farthest point.
            let farthest =
                matches!(a, Err(Some(Sign::Negative))) || matches!(b, Err(Some(Sign::Positive)));
            for r in [a, b].into_iter().flatten() {
                splice_superseded(r.1);
            }
            if farthest {
                FootSearch::Farthest { last: candidate }
            } else {
                FootSearch::Unproved { last: candidate }
            }
        }
    }
}

/// The carrier at `T` as the admission reads it: its point, first and
/// second derivative at a parameter.
pub type Jet<'a, T> = &'a dyn Fn(T) -> (Point3<T>, Vec3<T>, Vec3<T>);

/// **Why a foot was not admitted**: the door's refusal, or at a dual a
/// slope that bounds no tangent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootRefusal {
    /// [`decide_admit`]'s.
    Unadmitted(Unadmitted),
    /// At a dual, the residual's slope `g′` at the admitted foot is zero
    /// or its enclosure straddles zero: the foot's tangent has no bound.
    FlatSlope(Option<Indeterminate>),
}

/// **Why no foot was found** where a caller needs one: the search proved
/// no enclosure, or the door refused its candidate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootUnsettled {
    /// [`FootSearch::Unproved`]: the search's last iterate, a place.
    Unproved {
        /// The last iterate.
        last: f64,
    },
    /// [`FootSearch::Farthest`]: the root about the last iterate is a
    /// farthest point.
    Farthest {
        /// The last iterate.
        last: f64,
    },
    /// The admission's refusal.
    Refused(FootRefusal),
}

impl FootUnsettled {
    /// The reading the band left undecided, where the foot was refused on
    /// one: a narrower box may decide it.
    #[must_use]
    pub const fn undecided(self) -> Option<Indeterminate> {
        match self {
            Self::Refused(
                FootRefusal::Unadmitted(Unadmitted::Undecided(why))
                | FootRefusal::FlatSlope(Some(why)),
            ) => Some(why),
            Self::Unproved { .. }
            | Self::Farthest { .. }
            | Self::Refused(FootRefusal::Unadmitted(_) | FootRefusal::FlatSlope(None)) => None,
        }
    }
}

/// **A foot found** ([`crate::Curve3::settle_foot`],
/// [`crate::Curve3::seek_foot`]): the admitted foot with how far along
/// another candidate could lie, or the held end the residual does not
/// point into.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum Settled<T> {
    /// The admitted parameter and its reach along the carrier, metres.
    Admitted {
        /// The parameter.
        t: T,
        /// How far along another admissible candidate's point could lie,
        /// `None` where the check admits no other.
        along: Option<geom_core::solved::Reach>,
    },
    /// The held interval's end.
    End(HeldEnd),
}

/// [`crate::Curve3::settle_foot`]'s answer: a foot is found.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Found;

impl geom_core::k_stats::Answer for Found {
    fn says(self) -> geom_core::k_stats::Says {
        geom_core::k_stats::Says {
            sign: Sign::Zero,
            beside: [None, None],
        }
    }

    fn carries(self) -> bool {
        true
    }
}

/// The foot beside [`Found`]. **An end held and a foot admitted by it are
/// one place, read two ways**: a point scalar can admit where a box holds
/// the end, so which it was is the route and no choice the record owes. A
/// reader decides on the parameter for every candidate within its reach,
/// on its own rows, and one that reads which it was may do so only to word
/// a refusal.
pub(super) struct FoundAt<T>(pub(super) Settled<T>);

impl<T> geom_core::k_stats::Value for FoundAt<T> {}

impl core::fmt::Display for FootUnsettled {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unproved { last } => write!(
                f,
                "no enclosure of the foot was proved about t = {}",
                geom_core::Readable(*last)
            ),
            Self::Farthest { last } => write!(
                f,
                "the only root about t = {} is a farthest point of the carrier",
                geom_core::Readable(*last)
            ),
            Self::Refused(why) => write!(f, "the foot's candidate was not admitted: {why}"),
        }
    }
}

impl core::fmt::Display for FootRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use geom_core::Readable;
        match self {
            Self::Unadmitted(Unadmitted::Outside {
                row,
                candidate,
                over: (lo, hi),
            }) => write!(
                f,
                "{row}: the candidate t = {} lies outside its enclosure [{}, {}]",
                Readable(*candidate),
                Readable(*lo),
                Readable(*hi)
            ),
            Self::Unadmitted(Unadmitted::Off { row, candidate }) => write!(
                f,
                "{row}: the residual at t = {} reads off the band",
                Readable(*candidate)
            ),
            Self::Unadmitted(Unadmitted::Undecided(why)) => {
                write!(f, "the residual is undecided at this tolerance: {why}")
            }
            Self::Unadmitted(Unadmitted::Unbounded { row, candidate }) => write!(
                f,
                "{row}: the enclosure about t = {} bounds nothing",
                Readable(*candidate)
            ),
            Self::FlatSlope(None) => {
                write!(
                    f,
                    "the residual's slope at the foot is zero: its tangent has no bound"
                )
            }
            Self::FlatSlope(Some(why)) => write!(
                f,
                "the residual's slope at the foot straddles zero: its tangent has no bound: {why}"
            ),
        }
    }
}

impl core::error::Error for FootUnsettled {}

mod sealed {
    pub trait Sealed {}
}

/// **The scalars a root found on the value channel is stored at**: a foot
/// by its own check ([`Self::store_foot`], module docs), and any other
/// root, or a number read off one, by the equation it solves
/// ([`Self::found`]). A scalar that certifies has the admitting door and no
/// tangent to add; a dual has its base's door and the root's tangent.
pub trait StoresFoot: Decide + sealed::Sealed {
    /// The foot of `q` the search `found`, admitted on the carrier
    /// `jet` reads at `Self`, `base` the same carrier on the value
    /// channel: the value, and what its check bounded.
    ///
    /// # Errors
    ///
    /// [`FootRefusal`], as its variants say.
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        base: Jet<'_, Self::Value>,
        band: Band,
    ) -> Result<(Self, CandidateBound), FootRefusal>;

    /// **`found`, a root on the value channel, at `Self` with the tangents
    /// of the equations it solves**: `step` reads a step to the solution
    /// from `found` held fixed, whose own value is dropped and whose tangent
    /// is `found`'s, each value bit for bit. A scalar that carries no tangent
    /// gives `found` back and never calls `step`. A search so hands its root
    /// out as a value, and the root stands at `Self` with the tangent `step`
    /// gives it and never with another.
    ///
    /// **What the caller owes** is that `step` is that of the equations
    /// `found` solves or, for a number that is a function of such a root,
    /// that number read at the root's own tangent. Where that number is
    /// the least over the root, it may be read with the root held fixed: its
    /// slope along the root is zero there, or the root is an end of its
    /// range, so the root's motion adds nothing (the envelope theorem). A
    /// step that hands back what it was given claims that the root stands
    /// still, and nothing here can tell, so `scripts/gates/from-computed-sites.sh` lists the
    /// functions that call this.
    ///
    /// Nothing refuses: a step with no bound, over a divisor that is zero or
    /// straddles it, gives a tangent that is not real (ERROR-DESIGN E9).
    #[must_use]
    fn found<const N: usize>(
        found: [Self::Value; N],
        step: impl FnOnce([Self; N]) -> [Self; N],
    ) -> [Self; N];
}

/// **The admitting door at a scalar that certifies** (module docs): the
/// candidate `found` holds, entered at `T` through
/// [`decide_admit`] on the along-residual in metres (`FootRead::On`),
/// with the bracket's length along the carrier as its reach. A caller
/// bounded on [`geom_core::Certifies`] reaches it directly; generic code
/// reaches it through [`StoresFoot`].
///
/// # Errors
///
/// [`FootRefusal::Unadmitted`].
pub fn admit<T: geom_core::Certifies>(
    found: &Enclosed,
    q: Point3<T>,
    jet: Jet<'_, T>,
    band: Band,
) -> Result<(T, CandidateBound), FootRefusal> {
    decide_admit(FootRead::On, found.candidate, found, band, |t: T| {
        let (c, d1, _) = jet(t);
        let (g, speed) = along(q, (c, d1));
        Checked {
            residual: Margin::of(g / speed),
            witness: (),
        }
    })
    .map(|(admitted, ())| admitted.into_parts())
    .map_err(FootRefusal::Unadmitted)
}

// Each scalar's admission spelled out rather than by a macro: the
// enclosure roster (`geom-core/tests/enclosure_mints.rs`) refuses an
// `impl` over a metavariable in a file that names `Encloses`.
impl sealed::Sealed for f64 {}

impl StoresFoot for f64 {
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        _base: Jet<'_, Self>,
        band: Band,
    ) -> Result<(Self, CandidateBound), FootRefusal> {
        admit(found, q, jet, band)
    }

    fn found<const N: usize>(
        found: [Self; N],
        _step: impl FnOnce([Self; N]) -> [Self; N],
    ) -> [Self; N] {
        found
    }
}

impl sealed::Sealed for geom_core::Interval {}

impl StoresFoot for geom_core::Interval {
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        _base: Jet<'_, Self>,
        band: Band,
    ) -> Result<(Self, CandidateBound), FootRefusal> {
        admit(found, q, jet, band)
    }

    fn found<const N: usize>(
        found: [Self; N],
        _step: impl FnOnce([Self; N]) -> [Self; N],
    ) -> [Self; N] {
        found
    }
}

#[cfg(feature = "probe")]
impl sealed::Sealed for geom_core::Probe {}

#[cfg(feature = "probe")]
impl StoresFoot for geom_core::Probe {
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        _base: Jet<'_, Self>,
        band: Band,
    ) -> Result<(Self, CandidateBound), FootRefusal> {
        admit(found, q, jet, band)
    }

    fn found<const N: usize>(
        found: [Self; N],
        _step: impl FnOnce([Self; N]) -> [Self; N],
    ) -> [Self; N] {
        found
    }
}

impl<T> sealed::Sealed for geom_core::Sym<T> {}

impl<T> StoresFoot for geom_core::Sym<T>
where
    Self: geom_core::Certifies,
{
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        _base: Jet<'_, Self>,
        band: Band,
    ) -> Result<(Self, CandidateBound), FootRefusal> {
        admit(found, q, jet, band)
    }

    fn found<const N: usize>(
        found: [Self; N],
        _step: impl FnOnce([Self; N]) -> [Self; N],
    ) -> [Self; N] {
        found
    }
}

impl<B, D> sealed::Sealed for Dual<B, D> {}

impl<B, D> StoresFoot for Dual<B, D>
where
    B: StoresFoot + Decide<Value = B>,
    D: geom_core::Tangent<B>,
    Self: Decide<Value = B>,
{
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        base: Jet<'_, B>,
        band: Band,
    ) -> Result<(Self, CandidateBound), FootRefusal> {
        let qv = Point3::new(q.x.value, q.y.value, q.z.value);
        let (value, reach) = B::store_foot(found, qv, base, base, band)?;
        // `g` at the value held fixed: its tangent is `∂g/∂p`, per slot.
        let (held, _) = foot_equation(q, jet(Self::still(value)));
        let (_, fall) = foot_equation(qv, base(value));
        match geom_core::k_stats::decide(
            FootRead::LiftSlope,
            Margin::sign_of(-fall),
            Band::enclosure_sign(),
        ) {
            Ok(Sign::Positive | Sign::Negative) => {
                Ok((Self::new(value, held.deriv.map(|d| d / fall)), reach))
            }
            Ok(Sign::Zero) => Err(FootRefusal::FlatSlope(None)),
            Err(diag) => Err(FootRefusal::FlatSlope(Some(diag.erased()))),
        }
    }

    fn found<const N: usize>(
        found: [B; N],
        step: impl FnOnce([Self; N]) -> [Self; N],
    ) -> [Self; N] {
        let steps = step(found.map(Self::still));
        core::array::from_fn(|k| Self::new(found[k], steps[k].deriv))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod exact_rows;

#[allow(warnings, clippy::all, clippy::pedantic, clippy::disallowed_methods)]
mod d8_old;

#[cfg(test)]
#[allow(warnings, clippy::all, clippy::pedantic, clippy::disallowed_methods)]
mod d8_probe;

/// The variable names a site of [`MUTANT_SITES`].
#[test]
fn the_named_mutant_is_a_site() {
    assert!(
        MUTANT.is_none_or(|n| MUTANT_SITES.contains(&n)),
        "ONE_FOOT_MUTANT names no site: {MUTANT:?}"
    );
}
