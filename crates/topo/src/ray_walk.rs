//! **The ray walk** — the one home for how the crate's containment doors
//! cast rays from a query point `q`: the driver that tries a fixed
//! schedule's rays in order ([`walk`]), the vocabulary of what one ray
//! says ([`RayFault`]), the one sentence for a schedule no ray settled
//! ([`NoRaySettled`]), and the three readings a ray takes.
//!
//! # The driver
//!
//! A walk first asks where `q` itself stands — its boundary pre-pass,
//! whose in-band rows refuse the query. Past it, every reading is about
//! ONE RAY, so the rays are the attempts of one question, read in
//! schedule order through the reader door
//! ([`geom_core::k_stats::read_in_turn`]), which records the answer and
//! nothing of the rays. Each ends one of these ways ([`RayFault`]): a
//! verdict, which answers; a graze, or a member that gave no ray to
//! read, which pass; a reading set aside for this ray alone — an in-band
//! margin, or a limit it definitely met — which the walk keeps, ranks
//! and refuses on should no ray decide; or a refusal of the whole query,
//! which ends the walk at once. No direction is ever picked
//! by coordinate comparison — a comparison-picked basis could diverge
//! between the f64 and interval lanes; a fixed schedule whose degenerate
//! members are detected *by predicate* cannot.
//!
//! **Why a ray-level margin only sets the ray aside.** A verdict is read
//! only off a ray whose every decision on it is definite, so setting a
//! ray aside on an in-band one — as a graze is — can turn a refusal into
//! an answer, never into a wrong one. What it does NOT license is
//! reading an in-band margin as a definite one: a ray that runs along a
//! carrier within the band may or may not meet the face on it, and is
//! set aside too, never skipped past the face.
//!
//! # The three readings
//!
//! - **Parity** ([`on_boundary`], [`ray_crossings`], [`ray_verdict`]):
//!   count proper crossings of a closed planar boundary; odd ⇒ inside.
//!   Orientation-blind, which the chord join's ring re-homing and
//!   validation's ring nesting rely on. Served to a planar loop in
//!   3-space (`containment`) and a chart-space polygon
//!   (`chart_region`).
//! - **The closest crossing** ([`Crossings::closest`], [`crossing_side`]):
//!   keep the crossing nearest `q` and read the material side from the
//!   ray's heading there. Served to a curved face's region, read on a path
//!   of its surface (`region`).
//! - **The running count** ([`Crossings::first_count_as`]): add the signed
//!   crossings from `q` outward to the first place where they do not cancel.
//!   Served to a ray through a body (`solid_contain`, `side_reader`).
//!
//! Each reader keeps what genuinely differs: its schedule and the frame
//! it builds from each member, its crossing arithmetic, what a ray that
//! meets nothing says, its K rows and its typed error.
//!
//! # Predicate rows are the CALLER's
//!
//! Every decision here funnels through [`crate::validate::decide`]
//! under a name the caller supplies ([`ParityRows`], or the row passed
//! to [`Crossings::closest`]). The K ledger meters each
//! consumer's margins separately — a 3-D loop's metres and a chart
//! polygon's metres are different populations — so the shared code
//! must not pool them under one name. Sharing the walk and sharing the
//! ledger row are independent decisions, and this module makes only
//! the first.
//!
//! [`ParityRows`] carries **two** names for the boundary pre-pass,
//! because it asks two questions: `segment` decides whether a segment
//! is degenerate (the margin is the segment's own length), `boundary`
//! decides whether `q` lies on it (the margin is a point-to-segment
//! distance). One name for both would meter two populations as one.
//!
//! # The escalation seam
//!
//! The shared readings return the raw [`Indeterminate`], never a
//! caller-supplied wrapper: the caller's `escalate` stays visible beside
//! the call, and a wrapper parameter here would be the one joint where
//! `|_| RayExhausted` typechecks and relabels an escalation as
//! exhaustion. [`walk`]'s exhaustion argument receives nothing to
//! relabel.

pub(crate) use crate::rows::{ParityRows, SegmentRows};
use geom_core::SizedPass;
use geom_core::k_stats::{AttemptEnd, Ended, OneSided, Wanting, checking, one_sided, read_in_turn};
use geom_core::ladder::{Aborts, Evidence, Ranked, Refusal, climb_any};
use geom_core::{
    Band, Decide, Indeterminate, MOVE_RECOURSE, Margin, Point2, Point3, Sign, Vec2, Vec3,
};

use crate::stands::Strict;
use crate::validate::decide;

/// **Why one ray of a walk gave no verdict.** A ray's reading is
/// `Result<V, RayFault<E>>`, `E` the reader's own typed error.
///
/// There is no `From<E>`: every `?` on a reader's error inside a ray
/// names which of the last three it is, so a stray one cannot widen a
/// ray's reading into a refusal of the query, nor narrow a refusal of
/// the query into one ray's.
///
/// **What a tighter tolerance could change sorts the last three.** A
/// reading a tighter `ε` could decide otherwise is never [`Self::Blocked`]:
/// a `Zero` grazes, an in-band margin is [`Self::InBand`], and only a
/// limit the ray met that no tolerance cures blocks it — one met on
/// definite decisions alone, or the reader's own arithmetic read wrong
/// on this ray.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RayFault<E> {
    /// A `Zero` on one of the ray's rows — a vertex on the ray line, a
    /// crossing at `q`, a tie, a tangency, a ray within the band of a
    /// face or edge the reader cannot cross. Nothing is kept.
    Graze,
    /// This member gave no ray to read: it casts none in the reader's
    /// frame (it lies within the band of the frame's normal, or is aimed
    /// at the point itself), or its ray meets nothing a side is read
    /// from. Nothing is kept.
    Unread,
    /// A reading of this ray stopped on no margin, and a narrower box, or
    /// nothing, may settle it: no claim that there is nothing to read at
    /// every member, as [`Self::Unread`] is. Nothing is kept.
    Unsettled,
    /// An escalation about this ray alone, kept as evidence with its
    /// diagnostics, which say which of [`geom_core::ladder::Rung::InBand`]'s
    /// three kinds it is. No reader of the fault tells them apart; a
    /// reader of the diagnostics does ([`geom_core::ladder::in_band`]).
    InBand(E),
    /// A limit of the reader this ray meets — a face or an edge it has no
    /// exact reading for, met on definite decisions alone, or a
    /// computation of this ray's own that came out wrong (two counts of
    /// its crossings that disagree) — and another ray might miss. No
    /// tolerance moves one, but for a spline crossing the kernel could not
    /// place along its edge (`region::RegionRefusal::CrossingUnread`),
    /// which a band may move and which carries no margin to rank it by
    /// (work/scalar/a-kept-crossings-reach-leaves-crossing-unread-blocked.md).
    Blocked(E),
    /// A refusal of the whole query.
    Fatal(E),
}

impl<E> RayFault<E> {
    /// The same fault over another error type.
    pub(crate) fn map<F>(self, f: impl FnOnce(E) -> F) -> RayFault<F> {
        match self {
            Self::Graze => RayFault::Graze,
            Self::Unread => RayFault::Unread,
            Self::Unsettled => RayFault::Unsettled,
            Self::InBand(e) => RayFault::InBand(f(e)),
            Self::Blocked(e) => RayFault::Blocked(f(e)),
            Self::Fatal(e) => RayFault::Fatal(f(e)),
        }
    }

    /// **The fault's rank among faults one ray raised at several faces**
    /// at once, highest first: a refusal of the whole query, then a limit
    /// no tolerance moves, then an in-band margin, then a graze or no
    /// reading (the order [`Evidence`] ranks a run's readings by). The
    /// highest is the ray's, whatever order its faces were read in.
    pub(crate) const fn rank(&self) -> u8 {
        match self {
            Self::Fatal(_) => 3,
            Self::Blocked(_) => 2,
            Self::InBand(_) => 1,
            Self::Graze | Self::Unread | Self::Unsettled => 0,
        }
    }

    /// One shared reading on this reader's ray: `None` grazes, and an
    /// in-band margin sets the ray aside as `escalate(diag)`.
    pub(crate) fn of<V>(
        reading: Result<Option<V>, Indeterminate>,
        escalate: impl FnOnce(Indeterminate) -> E,
    ) -> Result<V, Self> {
        reading
            .map_err(|diag| Self::InBand(escalate(diag)))?
            .ok_or(Self::Graze)
    }
}

/// **What a refusal is to the reader door it ends an attempt of**
/// ([`geom_core::k_stats::read_in_turn`]): the reading the attempt ended
/// on, read off the refusal's own standing ([`ending_of`]) where it has
/// one. It is a margin a narrower box may decide
/// ([`AttemptEnd::Undecided`], whose margin may become the question's
/// escalation's), an enclosure that did not settle on no margin
/// ([`AttemptEnd::Unsettled`]), or a claim that the attempt read nothing
/// at every member ([`AttemptEnd::Unread`]). The refusals of a ray of
/// [`walk`] and of the side reader's volume state it, each beside its
/// type.
pub(crate) trait AttemptRefusal {
    /// The reading the attempt ended on.
    fn ending(&self) -> AttemptEnd;
}

/// A refusal's standing as the reader door's ending: a margin is the
/// undecided reading itself; in band or unsettled with no margin, or a
/// reached cap, did not settle; a limit, or a refusal of the whole query, read nothing.
pub(crate) fn ending_of(standing: Result<Refusal, Aborts>) -> AttemptEnd {
    match standing {
        Ok(Refusal::Margin(source)) => AttemptEnd::Undecided(source),
        Ok(Refusal::InBand | Refusal::Unsettled | Refusal::Capped(_)) => AttemptEnd::Unsettled,
        Ok(Refusal::Limit) | Err(Aborts) => AttemptEnd::Unread,
    }
}

/// What a ray that gave no verdict keeps for the walk's refusal.
enum Kept<E> {
    Nothing,
    InBand(E),
    Blocked(E),
}

/// **The walk**: `read` each ray of `rays` in order until one reads the
/// point's side.
///
/// The rays are the attempts of one question, `question`, read through
/// the reader door ([`read_in_turn`]), so the record holds the side once
/// under that name ([`Strict::sign`]), in the caller's role, and no step
/// of a ray (ERROR-DESIGN E6). The caller owes the door's two conditions:
///
/// - **a ray that answers proves the side**, with what the caller's
///   boundary pre-pass decided on its own frame before the walk;
/// - **`read` hands out nothing but what it returns.**
///
/// Each ray runs in a check scope, as the side reader's do
/// ([`crate::side_reader::SideAtInfinityRead::Side`] says why). An undecided reading the
/// answering ray itself read past stands on the record beside the
/// answer, as the door keeps it, but for one that the ray's own reader has
/// shown the answer not to rest on (a region path's windows,
/// [`crate::region`]).
///
/// # Errors
///
/// A [`RayFault::Fatal`]'s error at once: a refusal of the question, over
/// its own ray's readings alone. Where no ray answers, [`Evidence`]'s
/// ranking of what the rays kept, or `exhausted()` where they kept nothing
/// ([`NoRaySettled`]); the record then holds one escalation under
/// `question` where some ray ended undecided. **A refusal answers
/// nothing**: a caller that goes on from one as from a side takes an
/// answer the record does not hold.
pub(crate) fn walk<R, E: AttemptRefusal>(
    question: impl geom_core::decision::Names,
    rays: impl IntoIterator<Item = R>,
    mut read: impl FnMut(R) -> Result<Strict, RayFault<E>>,
    exhausted: impl FnOnce() -> E,
) -> Result<Strict, E> {
    let read = read_in_turn(question, rays, |ray| {
        let ended = |ending, report| Ok(Err(Ended { ending, report }));
        match checking(|| read(ray)) {
            Ok(side) => Ok(Ok(side.sign())),
            Err(RayFault::Graze | RayFault::Unread) => ended(AttemptEnd::Unread, Kept::Nothing),
            Err(RayFault::Unsettled) => ended(AttemptEnd::Unsettled, Kept::Nothing),
            // reader_door: door — a ray in band ends its attempt on that reading
            Err(RayFault::InBand(e)) => ended(e.ending(), Kept::InBand(e)),
            Err(RayFault::Blocked(e)) => ended(e.ending(), Kept::Blocked(e)),
            Err(RayFault::Fatal(e)) => Err(e),
        }
    })?;
    let attempts = match read {
        Ok(side) => return Ok(Strict::of_sign(side)),
        // reader_door: door — the walk's refusal, ranked from the rays' reports where none answered
        Err(unanswered) => unanswered.into_attempts(),
    };
    let mut kept = Evidence::default();
    for (_, report) in attempts {
        match report {
            Kept::Nothing => {}
            Kept::InBand(e) => kept.in_band(e),
            Kept::Blocked(e) => kept.blocked(e),
        }
    }
    Err(match kept.ranked() {
        Ranked::Capped(e) | Ranked::Blocked(e) | Ranked::InBand(e) | Ranked::Unsettled(e) => e,
        Ranked::Neither => exhausted(),
    })
}

/// **The one sentence for a walk none of whose rays kept anything**, and
/// its one recourse, which each reader's exhaustion variant renders
/// after its own subject. Every walk asks it only of a point its
/// boundary pre-pass placed off the boundary, and only where each ray
/// grazed ([`RayFault::Graze`]), gave nothing to read
/// ([`RayFault::Unread`]) or stopped on no margin
/// ([`RayFault::Unsettled`]). The rays are the kernel's, so no declaration
/// reaches them, and neither carries a margin to size a tolerance by:
/// the geometry is the lever.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NoRaySettled;

impl core::fmt::Display for NoRaySettled {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the point is off its boundary, but no test ray from it settled where it \
             lies: each grazed the boundary, at a vertex, along an edge or at a \
             tangency, or could not be cast or read from the point. \
             {MOVE_RECOURSE}"
        )
    }
}

/// **Where a crossing lies along the ray from `q`, its side already
/// decided** (a [`geom::Ray::ahead`]): `Positive` ahead, `Negative`
/// behind. A `Zero` is a crossing at `q`, which the boundary pre-pass has
/// ruled out, so it grazes; an undecided one sets the ray aside.
///
/// # Errors
///
/// [`RayFault::Graze`] or [`RayFault::InBand`], over the raw
/// [`Indeterminate`].
pub(crate) fn crossing_side(
    decided: Result<Sign, Indeterminate>,
) -> Result<Sign, RayFault<Indeterminate>> {
    match decided {
        Ok(Sign::Zero) => Err(RayFault::Graze),
        Ok(sign) => Ok(sign),
        Err(diag) => Err(RayFault::InBand(diag)),
    }
}

/// **How the running count shows that the ray meets one thing before
/// another** ([`Crossings::first_count_as`]): each crossing with the span
/// it was offered in. A margin is definitely negative only where the first
/// lies wholly before the second, whatever it is measured along.
pub(crate) trait OnRay<T, H, W> {
    /// How far the far end of `a` lies past the near end of `b`.
    fn past(&self, a: (&H, (T, T)), b: (&H, (T, T))) -> Margin<T>;

    /// How far the far end of `a` lies past `place`, waiting at advance `at`.
    fn past_place(&self, a: (&H, (T, T)), at: T, place: &W) -> Margin<T>;
}

/// [`OnRay`] along the ray itself, by the spans alone: for crossings whose
/// spans hold all they could be off by.
#[cfg(test)]
pub(crate) struct BySpans;

#[cfg(test)]
impl<T: Decide, H, W> OnRay<T, H, W> for BySpans {
    fn past(&self, (_, a): (&H, (T, T)), (_, b): (&H, (T, T))) -> Margin<T> {
        Margin::of(a.1 - b.0)
    }

    fn past_place(&self, (_, a): (&H, (T, T)), at: T, _: &W) -> Margin<T> {
        Margin::of(a.1 - at)
    }
}

/// **One ray's crossings ahead of its start, read to the closest** — the
/// fold the closest-crossing readers share. Each crossing is offered with
/// its advance along the ray's line in metres, already decided ahead of
/// the ray's start ([`crossing_side`], [`geom::Ray::ahead`]), how far along
/// the ray it could stand from there (its span, or its reach), and
/// whether its material side cannot be read there. An advance is read from the
/// line's origin, so one ahead of a start behind that origin may be
/// negative. The forward test against the start is the offering
/// reader's, taken before a crossing reaches this fold; the fold itself
/// compares only one crossing's advance with another's.
///
/// `W` is a place where the ray may meet what it reads nothing at, its
/// reading not taken when it is offered ([`Self::push_waiting`]): only the
/// running count takes one ([`Self::first_count_as`]).
pub(crate) struct Crossings<T, H, W = core::convert::Infallible> {
    ahead: Vec<(T, H, bool)>,
    /// **Where along the ray each crossing could stand**, `[from, to]`,
    /// the one store both folds read: `None` for one at its advance alone,
    /// wider for one placed nowhere narrower ([`Self::push_span`]) or
    /// within a reach ([`Self::push_reaching`]).
    spans: Vec<Option<(T, T)>>,
    /// The places not read yet, each at its advance.
    waiting: Vec<(T, W)>,
}

impl<T: Decide, H, W> Crossings<T, H, W> {
    /// No crossing yet.
    pub(crate) const fn new() -> Self {
        Self {
            ahead: Vec::new(),
            spans: Vec::new(),
            waiting: Vec::new(),
        }
    }

    /// A place at advance `at` that may read nothing, read only where the
    /// running count reaches it ([`Self::first_count_as`]).
    pub(crate) fn push_waiting(&mut self, at: T, place: W) {
        self.waiting.push((at, place));
    }

    /// **Every waiting place read, where no count reads them all**: what
    /// [`Self::all`] lists after this is what lies along the whole ray, and
    /// not what a count over it meets. For probes and rows.
    ///
    /// # Errors
    ///
    /// `read`'s fault.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn read_every_place<E>(
        &mut self,
        mut read: impl FnMut(T, W) -> Result<Option<H>, RayFault<E>>,
    ) -> Result<(), RayFault<E>> {
        for (at, place) in core::mem::take(&mut self.waiting) {
            if let Some(mark) = read(at, place)? {
                self.push_reaching(at, None, mark, true);
            }
        }
        Ok(())
    }

    /// A crossing at advance `at`, in metres, that lies somewhere in
    /// `[from, to]` along the ray, as [`Self::push_reaching`] offers one:
    /// each fold orders it against another only where the whole span lies
    /// definitely before or after it.
    pub(crate) fn push_span(&mut self, at: T, (from, to): (T, T), hit: H, sideless: bool) {
        self.ahead.push((at, hit, sideless));
        self.spans.push(Some((from, to)));
    }

    /// A crossing at advance `at`, in metres, that lies somewhere within
    /// `reach` of it along the ray, its span `[at − reach, at + reach]`
    /// (`None`: at `at`), which both folds read. `sideless` for one whose material side
    /// cannot be read where the ray meets it: it lands on a boundary of
    /// what it crosses (a trim's edge, an arc's end), or meets it at a
    /// tangential incidence.
    pub(crate) fn push_reaching(&mut self, at: T, reach: Option<T>, hit: H, sideless: bool) {
        self.ahead.push((at, hit, sideless));
        self.spans.push(reach.map(|r| (at - r, at + r)));
    }

    /// Crossing `k`'s span, `[at, at]` for one at its advance alone.
    fn span(&self, k: usize) -> (T, T) {
        let at = self.ahead[k].0;
        self.spans[k].unwrap_or((at, at))
    }

    /// How far crossing `k` could stand from its advance either way, read
    /// off its span: the larger of its two sides, so an asymmetric span
    /// is bounded too; `None` for one at its advance alone.
    fn reach(&self, k: usize) -> Option<T> {
        let at = self.ahead[k].0;
        self.spans[k].map(|(from, to)| (to - at).max(at - from))
    }

    /// Every crossing's span, hit and whether it is sideless, as offered:
    /// the probes read a whole ray's count off it.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn all(&self) -> Vec<((T, T), &H, bool)>
    where
        T: Copy,
    {
        (0..self.ahead.len())
            .map(|k| (self.span(k), &self.ahead[k].1, self.ahead[k].2))
            .collect()
    }
}

/// The closest crossing is read off crossings alone: a ray with a waiting
/// place has no closest until the place is read.
impl<T: Decide, H> Crossings<T, H> {
    /// The closest crossing's hit, `None` when the ray met nothing.
    ///
    /// The closest is the least by the caller's `order` row. Every other
    /// crossing is then asked against IT, not against whichever was
    /// least when it was offered, the gap between the two decided with
    /// both their spans' reaches as its allowance
    /// ([`geom_core::solved::decide_reaching_signed`]): one not told apart
    /// from the closest sets the ray aside as `apart(why, hit, closest)`,
    /// `why` the gap undecided, in band or straddling its allowance, or
    /// `None` for a tie; a tie between two crossings beyond it decides
    /// nothing the verdict reads. The same holds of a sideless crossing:
    /// the closest one grazes, one beyond it does not matter.
    ///
    /// # Errors
    ///
    /// [`RayFault::Graze`], or `apart`'s fault.
    pub(crate) fn closest<N: geom_core::decision::Names, E>(
        self,
        order: N,
        band: Band,
        apart: impl FnOnce(Option<geom_core::Indeterminate>, &H, &H) -> RayFault<E>,
    ) -> Result<Option<H>, RayFault<E>> {
        use geom_core::solved::{Reach, decide_reaching_signed};
        let gap_as = |k: usize, b: usize| {
            let [of_k, of_b] = [k, b].map(|i| self.reach(i).map(Reach::of));
            let reach = Reach::both(of_k, of_b);
            let gap = self.ahead[k].0 - self.ahead[b].0;
            decide_reaching_signed(order, gap, reach, band)
        };
        // argmin-fold: nearest-unique — not the decided argmin: the closest is certified against
        // EVERY other crossing, a tie or a reversal with it a graze and an undecided pair with it
        // the ray's in-band refusal. The set rule asks less: it reads every pair, and a tie or an
        // undecided pair between two crossings both beaten would end the door's read, where here it
        // is never read as one. The scan only names a candidate, off the record (F93); the pass
        // below certifies it against every other.
        let mut best = 0;
        for k in 1..self.ahead.len() {
            let gap = Margin::of(self.ahead[k].0 - self.ahead[best].0);
            if geom_core::k_stats::steer(order, gap, "F93") == geom_core::k_stats::Pick::Negative {
                best = k;
            }
        }
        for k in (0..self.ahead.len()).filter(|&k| k != best) {
            match gap_as(k, best) {
                Ok(Sign::Positive) => {}
                // A tie, or a crossing the scan above left behind the
                // one it kept: the closest is not certain.
                Ok(Sign::Zero | Sign::Negative) => {
                    return Err(apart(None, &self.ahead[k].1, &self.ahead[best].1));
                }
                Err(why) => {
                    return Err(apart(Some(why), &self.ahead[k].1, &self.ahead[best].1));
                }
            }
        }
        match self.ahead.into_iter().nth(best) {
            Some((_, _, true)) => Err(RayFault::Graze),
            Some((_, hit, false)) => Ok(Some(hit)),
            None => Ok(None),
        }
    }
}

impl<T: Decide, H, W> Crossings<T, H, W> {
    /// **The sign of the ray's first nonzero running count**: each
    /// crossing counts `count(hit)` (`+1` leaving material, `−1`
    /// entering it, `0` a meeting it passes without crossing), and the
    /// running count is read at each gap the caller's `order` row
    /// decides definite, by the caller's reading of which comes first
    /// (`along`). Crossings in band of each other are summed,
    /// never ordered: a cluster is every crossing that does not lie
    /// definitely after one already in it, so each crossing outside it
    /// lies definitely after every crossing inside it. `None` where every
    /// cluster sums to zero.
    ///
    /// **What a sum hides is no side.** The gap after a cluster is behind
    /// every crossing in it and before every other, so the running count there
    /// is the boundary's net crossing from the start, in whatever order the
    /// members lie. A closed boundary is left once more than it is entered
    /// before such a gap where the start is inside and the gap is outside, and
    /// the other way about where the two are exchanged. So:
    /// - at zero the gap is on the start's side, and the count goes on from it
    ///   with that cluster gone. Each turn of the loop takes a crossing or a
    ///   waiting place, so it ends;
    /// - at one either way the gap is on the other side, which says the
    ///   start's. A sum that passed over an earlier gap on that other side has
    ///   lost nothing: the count there would have been the same one;
    /// - at more no closed boundary was crossed, and the ray is set aside.
    ///
    /// **A waiting place is read only where the count reaches it**
    /// ([`Self::push_waiting`]): `read` says what mark it is, `None` where
    /// the ray is clear of it. A cluster holds crossings and marks already
    /// read, and every waiting place not shown after each of its members is
    /// then read. Where one is a mark the cluster is formed again with it;
    /// where none is, the cluster is counted. A count that runs out of
    /// crossings has reached every place left. So a place left unread lies
    /// after every cluster counted, and the count is the one that reading
    /// every place first gives, or that reading sets the ray aside
    /// ([`first_cluster`]).
    ///
    /// A cluster read before the count turns is read in this order:
    /// - a sideless crossing in it sets the ray aside as `sideless` reads
    ///   the cluster's sideless crossings. What the ray meets there (a
    ///   corner, a wedge, a crossing on a trim's edge) it reads nothing
    ///   at, any pair beside it included: D10 refuses only on a pair, a
    ///   restriction of refusal, not a demand for it, and a ray that meets
    ///   a corner or a wedge reads nothing;
    /// - then `pair` asks each two of its crossings, and its fault sets
    ///   the ray aside (a pair in band) or grazes it (a tie);
    /// - a count that turns by more than one, which no closed boundary
    ///   crossed one cluster at a time gives, grazes.
    ///
    /// **Whether one crossing lies before another is a one-sided test**
    /// ([`geom_core::k_stats::one_sided`]): not shown, the two are summed, and a
    /// sum holds in whatever order they lie. A ray set aside rests on the
    /// orders it did not have, in the cluster that set it aside and in each
    /// one summed to zero before it: a narrower box may place a crossing
    /// that turns the count ahead of what the ray stopped on. Those go on
    /// the record with the fault ([`Wanting`]), in the order they were read.
    ///
    /// # Errors
    ///
    /// [`RayFault::Graze`] or [`RayFault::InBand`].
    pub(crate) fn first_count_as<N: geom_core::decision::Names, E>(
        self,
        (order, along): (N, &impl OnRay<T, H, W>),
        band: Band,
        count: impl Fn(&H) -> i32,
        mut read: impl FnMut(T, W) -> Result<Option<H>, RayFault<E>>,
        mut pair: impl FnMut(&H, &H) -> Result<(), RayFault<E>>,
        sideless: impl FnOnce(&[&H]) -> RayFault<E>,
    ) -> Result<Option<Sign>, RayFault<E>> {
        let mut spans: Vec<(T, T)> = (0..self.ahead.len()).map(|k| self.span(k)).collect();
        let Self {
            mut ahead,
            mut waiting,
            ..
        } = self;
        let mut spanned = std::collections::BTreeMap::<[usize; 2], bool>::new();
        // The orders read so far and not shown, by the pair they are of.
        let mut unordered: Vec<([usize; 2], OneSided)> = Vec::new();
        // Whether all of `k`'s span is shown to lie before all of `b`'s,
        // read once per ordered pair.
        let mut before = |unordered: &mut Vec<_>, held: Held<'_, T, H>, k: usize, b: usize| {
            *spanned.entry([k, b]).or_insert_with(|| {
                let read = one_sided(
                    order,
                    along.past(held.of(k), held.of(b)),
                    band,
                    "a proof: a closed boundary's crossings alternate, so a sum over any of them in \
                     a row turns as the first of them does, and a member sums fewer",
                );
                let shown = read.prunes(SizedPass::Negative).is_some();
                if read.undecided().is_some() {
                    unordered.push(([k, b], read));
                }
                shown
            })
        };
        let mut left: Vec<usize> = (0..ahead.len()).collect();
        // Every crossing in a cluster summed so far, this one's included.
        let mut summed: Vec<usize> = Vec::new();
        let mut running = 0;
        loop {
            let held = Held(&ahead, &spans);
            let (cluster, rest) = first_cluster(&left, |k, b| before(&mut unordered, held, k, b));
            let (reached, beyond): (Vec<_>, Vec<_>) =
                waiting.into_iter().partition(|(at, place)| {
                    cluster.is_empty()
                        || !cluster.iter().all(|&j| {
                            one_sided(
                            order,
                            along.past_place(held.of(j), *at, place),
                            band,
                            "a proof: a place past the cluster is no part of its sum, and one read \
                             early can only set the box's ray aside",
                        )
                        .prunes(SizedPass::Negative)
                        .is_some()
                        })
                });
            waiting = beyond;
            let mut marks = Vec::new();
            for (at, place) in reached {
                if let Some(mark) = read(at, place)? {
                    marks.push(ahead.len());
                    ahead.push((at, mark, true));
                    spans.push((at, at));
                }
            }
            if !marks.is_empty() {
                marks.append(&mut left);
                left = marks;
                continue;
            }
            if cluster.is_empty() {
                return Ok(None);
            }
            summed.extend(&cluster);
            // The orders the clusters were summed without, on the record.
            let rests = || {
                let mut wanting = Wanting::default();
                for (pair, read) in &unordered {
                    if pair.iter().all(|k| summed.contains(k)) {
                        wanting.note(read);
                    }
                }
                let _ = wanting.rests();
            };
            let unread: Vec<&H> = cluster
                .iter()
                .filter(|&&k| ahead[k].2)
                .map(|&k| &ahead[k].1)
                .collect();
            if !unread.is_empty() {
                rests();
                return Err(sideless(&unread));
            }
            for (i, &a) in cluster.iter().enumerate() {
                for &b in &cluster[i + 1..] {
                    pair(&ahead[a].1, &ahead[b].1).inspect_err(|_| rests())?;
                }
            }
            running += cluster.iter().map(|&k| count(&ahead[k].1)).sum::<i32>();
            match running {
                0 => left = rest,
                1 => return Ok(Some(Sign::Positive)),
                -1 => return Ok(Some(Sign::Negative)),
                _ => {
                    rests();
                    return Err(RayFault::Graze);
                }
            }
        }
    }
}

/// The crossings a count holds, each with its span.
struct Held<'a, T, H>(&'a [(T, H, bool)], &'a [(T, T)]);

impl<T, H> Clone for Held<'_, T, H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, H> Copy for Held<'_, T, H> {}

impl<'a, T: Copy, H> Held<'a, T, H> {
    fn of(self, k: usize) -> (&'a H, (T, T)) {
        (&self.0[k].1, self.1[k])
    }
}

/// **The first cluster of `left`, and what lies after it**; both empty
/// where `left` is. `before(a, b)` is whether `a` is shown to lie wholly
/// before `b`.
///
/// What is checked, pair by pair: each of the rest is shown after every
/// member. So at every member of a box, the count over the cluster is the
/// ray's count at a gap.
///
/// **Which cluster it is does not turn on `left`'s order, where `before` is
/// transitive**, and what is shown need not be: `a` shown before `b` and
/// `b` before `c` leave `a` before `c` true, and perhaps not shown, over a
/// box or where each is read at another sine ([`OnRay`]). Another order may
/// then give a larger cluster. Its sum is still the count at a gap, and a
/// closed boundary's count turns to one side at every gap where it is not
/// zero, so it answers the same or, at a mark, sets the ray aside. Where
/// `before` is transitive:
/// - nothing is before the seed: what the scan passed over is not before
///   what it held then, and so not before anything it took later;
/// - anything else that nothing is before is not after the seed, so it
///   joins. Each such seed's cluster therefore holds the other seeds, and,
///   being the least set that nothing outside it fails to be after, is the
///   same one;
/// - an element after every member is no seed and joins nothing, so adding
///   it to `left` leaves the cluster as it is.
fn first_cluster(
    left: &[usize],
    mut before: impl FnMut(usize, usize) -> bool,
) -> (Vec<usize>, Vec<usize>) {
    let Some(&first) = left.first() else {
        return (Vec::new(), Vec::new());
    };
    // Not the decided argmin: the least of the spans names a cluster's seed, and every span not
    // decided after the cluster joins it below, so a tie joins rather than contests.
    let mut least = first;
    for &k in &left[1..] {
        if before(k, least) {
            least = k;
        }
    }
    let mut cluster = vec![least];
    let mut rest: Vec<usize> = left.iter().copied().filter(|&k| k != least).collect();
    loop {
        let (joined, after): (Vec<usize>, Vec<usize>) = rest
            .iter()
            .partition(|&&k| cluster.iter().any(|&j| !before(j, k)));
        if joined.is_empty() {
            return (cluster, rest);
        }
        cluster.extend(joined);
        rest = after;
    }
}

/// The point/displacement algebra the walk needs, so that one body of
/// code serves the 2-D and 3-D consumers without either projecting
/// into the other's space. Every operation is the caller's own
/// arithmetic, unreassociated: a shared walk must not perturb a
/// margin.
///
/// The pre-pass uses all six operations; the parity walk uses two.
/// It is one trait rather than two because the two halves are one
/// procedure — the pre-pass is what licenses the walk's zero-advance
/// retry — and splitting it would let a consumer implement half the
/// space.
pub(crate) trait RaySpace<T: Decide>: Copy {
    /// The displacement between two points of this space.
    type Disp: Copy;

    /// `self - from`.
    fn disp(self, from: Self) -> Self::Disp;

    /// The inner product.
    fn dot(a: Self::Disp, b: Self::Disp) -> T;

    /// The length of `d` through this space's dimensional norm door
    /// (`Margin::norm2` / `Margin::norm3`).
    fn length_margin(d: Self::Disp) -> Margin<T>;

    /// **`q`'s distance from the segment `a → b`**, this space's line's
    /// span `(0, 1)`: [`geom::Line::distance_within`] in space,
    /// [`geom_core::Line2::distance_within`] in the plane.
    fn segment_distance(a: Self, b: Self, q: Self) -> T;
}

impl<T: Decide> RaySpace<T> for Point3<T> {
    type Disp = Vec3<T>;

    fn disp(self, from: Self) -> Vec3<T> {
        self - from
    }

    fn dot(a: Vec3<T>, b: Vec3<T>) -> T {
        a.dot(b)
    }

    fn length_margin(d: Vec3<T>) -> Margin<T> {
        Margin::norm3(d)
    }

    fn segment_distance(a: Self, b: Self, q: Self) -> T {
        let (line, length) = geom::Line::chord(a, b);
        line.distance_within(q, (T::zero(), length))
    }
}

impl<T: Decide> RaySpace<T> for Point2<T> {
    type Disp = Vec2<T>;

    fn disp(self, from: Self) -> Vec2<T> {
        self - from
    }

    fn dot(a: Vec2<T>, b: Vec2<T>) -> T {
        a.dot(b)
    }

    fn length_margin(d: Vec2<T>) -> Margin<T> {
        Margin::norm2(d)
    }

    fn segment_distance(a: Self, b: Self, q: Self) -> T {
        geom_core::Line2 {
            origin: a,
            dir: b - a,
        }
        .distance_within(q, (T::zero(), T::one()))
    }
}

/// The boundary pre-pass: is `q` within the band of any closed
/// segment of the cycle `verts`?
///
/// Run once, before any ray. A `true` here is the `OnBoundary` verdict, and
/// the record holds that answer alone, under `question`. It also licenses
/// [`ray_verdict`] to treat a zero advance as a grazing retry rather than a
/// real answer.
///
/// # Errors
///
/// The raw [`Indeterminate`] of an in-band margin on the
/// [`ParityRows::segment`] or [`ParityRows::boundary`] row. It is
/// returned rather than wrapped: the caller's own
/// `.map_err(escalate)` stays visible at the call site, and this
/// module has no way to drop the diagnostic on the way out.
pub(crate) fn on_boundary<N: geom_core::decision::Names, T, P>(
    question: N,
    verts: &[P],
    q: P,
    rows: &ParityRows<N>,
    band: Band,
) -> Result<bool, Indeterminate>
where
    T: Decide,
    P: RaySpace<T>,
{
    let n = verts.len();
    any_segment(question, n, |i| {
        on_segment(verts[i], verts[(i + 1) % n], q, &rows.segment_rows(), band)
    })
}

/// **Whether any of a cycle's `n` closed segments holds a point**
/// (`question`), each as `holds` reads it: one that does puts the point on
/// the boundary, whatever an earlier one read ([`climb_any`]), and one read
/// in band is kept, refusing only where none does.
///
/// # Errors
///
/// As [`on_boundary`].
pub(crate) fn any_segment(
    question: impl geom_core::decision::Names,
    n: usize,
    holds: impl FnMut(usize) -> Result<bool, Indeterminate>,
) -> Result<bool, Indeterminate> {
    // any-climb: pin — a_segment_holding_the_point_answers_past_one_in_band
    climb_any(question, 0..n, holds, |cause| Ok(Refusal::Margin(*cause)))
}

/// Is `q` within the band of the closed segment `[a, b]`? One step of
/// [`on_boundary`], between two bare points: a polygon's corners. A caller
/// that holds an edge reads the edge's own line ([`on_segment_margin`]).
///
/// # Errors
///
/// As [`on_boundary`].
pub(crate) fn on_segment<N: geom_core::decision::Names, T, P>(
    a: P,
    b: P,
    q: P,
    rows: &SegmentRows<N>,
    band: Band,
) -> Result<bool, Indeterminate>
where
    T: Decide,
    P: RaySpace<T>,
{
    on_segment_margin(a, b, q, || P::segment_distance(a, b, q), rows, band).map(|on| on.is_some())
}

/// [`on_segment`], answering the margin that decided `q` on the segment
/// (`None` off it), with `distance` the reading of how far `q` stands from
/// it, asked where the segment has a length.
///
/// # Errors
///
/// As [`on_segment`].
pub(crate) fn on_segment_margin<N: geom_core::decision::Names, T, P>(
    a: P,
    b: P,
    q: P,
    distance: impl FnOnce() -> T,
    rows: &SegmentRows<N>,
    band: Band,
) -> Result<Option<geom_core::MarginDiag>, Indeterminate>
where
    T: Decide,
    P: RaySpace<T>,
{
    // A point's distance is a displacement's norm, taken inside the norm
    // door (`Margin::norm2`/`norm3`); a span's is its line's home
    // (`segment_distance`), a length upstream geometry states in metres,
    // which `Margin::of` admits. The two are the same norm, bit for bit.
    let gap = match decide(rows.segment(), P::length_margin(b.disp(a)), band).map_err(N::erase)? {
        Sign::Zero => P::length_margin(q.disp(a)),
        _ => Margin::of(distance()),
    };
    // Zero ⇒ on boundary; Positive (Negative unreachable for a
    // distance) ⇒ strictly off this segment.
    let decided =
        geom_core::k_stats::decide_reported(rows.boundary(), gap, band).map_err(N::erase)?;
    Ok(decided.at_zero())
}

/// One schedule member's parity walk, in the in-plane orthonormal
/// frame `(d, side_axis)` the caller derived for that member: `d` is
/// the ray direction, `side_axis` its in-plane perpendicular.
///
/// `Ok(None)` is a **graze** — this ray is unusable and the caller
/// must try the next schedule member (or report its typed exhaustion
/// once the schedule runs out). `Ok(Some(inside))` is the verdict.
///
/// # Errors
///
/// The raw [`Indeterminate`] of an in-band margin on the
/// [`ParityRows::side`] or [`ParityRows::advance`] row — see
/// [`on_boundary`] on why it is not wrapped here.
pub(crate) fn ray_verdict<N: geom_core::decision::Names, T, P>(
    verts: &[P],
    q: P,
    d: P::Disp,
    side_axis: P::Disp,
    rows: &ParityRows<N>,
    band: Band,
) -> Result<Option<bool>, Indeterminate>
where
    T: Decide,
    P: RaySpace<T>,
{
    Ok(ray_crossings(verts, q, d, side_axis, rows, band, |_| true)?
        .map(|crossings| !crossings.is_multiple_of(2)))
}

/// [`ray_verdict`]'s count, over the cycle's segments `i → i + 1` for
/// which `counted(i)` holds — every vertex is still asked the side row,
/// so a vertex on the ray line grazes whichever edges it bounds. A
/// loop with arcs counts its straight edges here and crosses its arcs
/// on their own carriers.
///
/// # Errors
///
/// As [`ray_verdict`].
pub(crate) fn ray_crossings<N: geom_core::decision::Names, T, P>(
    verts: &[P],
    q: P,
    d: P::Disp,
    side_axis: P::Disp,
    rows: &ParityRows<N>,
    band: Band,
    counted: impl Fn(usize) -> bool,
) -> Result<Option<usize>, Indeterminate>
where
    T: Decide,
    P: RaySpace<T>,
{
    let n = verts.len();

    // Signed frame coordinates of each vertex relative to q.
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    let mut sides = Vec::with_capacity(n);
    for p in verts {
        let w = p.disp(q);
        xs.push(P::dot(w, d));
        let y = P::dot(w, side_axis);
        ys.push(y);
        // question-mark: not-a-search — ray_crossings is a crossing count over every vertex and
        // edge.
        match decide(rows.side(), Margin::of(y), band).map_err(N::erase)? {
            Sign::Zero => return Ok(None), // vertex on the ray line
            s => sides.push(s),
        }
    }

    let mut crossings = 0usize;
    for i in 0..n {
        let j = (i + 1) % n;
        if !counted(i) || sides[i] == sides[j] {
            continue; // not a segment of this count, or no straddle
        }
        // Straddling: the crossing's advance along the ray.
        let advance = Margin::over_lever(xs[i] * ys[j] - xs[j] * ys[i], ys[j] - ys[i]);
        // question-mark: not-a-search — ray_crossings is a crossing count over every vertex and
        // edge.
        match decide(rows.advance(), advance, band).map_err(N::erase)? {
            Sign::Positive => crossings += 1,
            Sign::Negative => {}
            // A crossing at q itself contradicts the boundary
            // pre-pass — treat as a graze and retry.
            Sign::Zero => return Ok(None),
        }
    }
    Ok(Some(crossings))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const ROWS: ParityRows<crate::rows::TestRead> = crate::rows::TEST_RAY_WALK;
    const READ: crate::rows::TestRead = crate::rows::TestRead::RayWalkRead;

    /// The rows' scripted refusals: none carries a margin, so a ray ends
    /// undecided on what its own frame caught.
    impl AttemptRefusal for () {
        fn ending(&self) -> AttemptEnd {
            AttemptEnd::Unread
        }
    }
    impl AttemptRefusal for u8 {
        fn ending(&self) -> AttemptEnd {
            AttemptEnd::Unread
        }
    }
    impl AttemptRefusal for &str {
        fn ending(&self) -> AttemptEnd {
            AttemptEnd::Unread
        }
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    fn lift(p: Point2<f64>) -> Point3<f64> {
        Point3::new(p.x, p.y, 0.0)
    }

    /// One ray of the record's rows: a decided vertex side, as a ray logs
    /// before it ends, then its advance.
    fn scripted(margin: f64) -> Result<Strict, RayFault<&'static str>> {
        decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(1.0),
            band(),
        )
        .map_err(|_| RayFault::Fatal("a clear margin decides"))?;
        crossing_side(
            decide(
                geom_core::test_support::StandIn::Reading,
                Margin::of(margin),
                band(),
            )
            .map_err(geom_core::Escalation::erased),
        )
        .map(|side| Strict::of_inside(side == Sign::Positive))
        .map_err(|fault| fault.map(|_| "in band"))
    }

    /// What a walk over `rays` answers, its verdicts, and its
    /// escalations' names.
    #[allow(clippy::type_complexity)] // one row's reading of a walk
    fn recorded(
        rays: &[f64],
    ) -> (
        Result<Strict, &'static str>,
        Vec<(geom_core::Predicate, Sign)>,
        Vec<geom_core::Predicate>,
    ) {
        let bracket = geom_core::k_stats::Bracket::open();
        let got = walk(
            READ,
            rays.iter().copied(),
            |ray| match ray {
                m if m.is_nan() => Err(RayFault::Fatal("corrupt")),
                m => scripted(m),
            },
            || "exhausted",
        );
        let log = bracket.finish();
        (
            got,
            log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            log.escalations.iter().map(|e| e.predicate()).collect(),
        )
    }

    /// **The record holds the answer once and nothing of any ray**,
    /// whichever ray answers: rays set aside in band and grazing ahead of
    /// it, or none, leave one record, and another side another. Red with
    /// the walk a ladder, whose set-aside ray leaves its decided vertex
    /// side.
    #[test]
    fn the_record_holds_the_side_and_nothing_of_a_ray() {
        let in_band = 5e-9;
        for (rays, side) in [
            (&[1.0][..], Strict::In),
            (&[in_band, 1.0], Strict::In),
            (&[0.0, in_band, 1.0], Strict::In),
            (&[-1.0], Strict::Out),
            (&[in_band, -1.0], Strict::Out),
        ] {
            assert_eq!(
                recorded(rays),
                (Ok(side), vec![(READ.erased(), side.sign())], vec![]),
                "{rays:?}"
            );
        }
    }

    /// **A ray's decisions are checks and the walk's answer is the
    /// caller's choice**: a decision inside a ray reads the check role
    /// though the walk runs where choices are made. Red with the rays
    /// outside a check scope.
    #[test]
    fn a_rays_decisions_are_checks_and_its_answer_a_choice() {
        use geom_core::k_stats::{Bracket, Role};
        let mut inner = Vec::new();
        let outer = Bracket::open();
        let got: Result<Strict, ()> = walk(
            READ,
            [()],
            |()| {
                let ray = Bracket::open();
                let side = scripted(1.0).map_err(|fault| fault.map(|_| ()));
                inner.extend(ray.finish().verdicts.iter().map(|v| v.role));
                side
            },
            || (),
        );
        assert_eq!(got, Ok(Strict::In));
        assert_eq!(inner, [Role::Check, Role::Check], "the ray's own");
        let roles: Vec<_> = outer.finish().verdicts.iter().map(|v| v.role).collect();
        assert_eq!(roles, [Role::Choice], "the answer");
    }

    /// **A ray that did not settle keeps the question's escalation from
    /// being terminal**: an enclosure wholly inside the sliver band is
    /// one no narrower box decides, and beside it a ray whose own walk no
    /// ray settled ([`crate::PointInSolidError::RayExhausted`], unsettled
    /// on no margin) is one a narrower box may. Red with every ending
    /// [`AttemptEnd::Unread`].
    #[test]
    fn an_unsettled_ray_leaves_the_escalation_refinable() {
        use crate::PointInSolidError::{RayExhausted, VolumeUncertified};
        let terminal = |slivers: &[bool]| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = walk(
                READ,
                slivers.iter().copied(),
                |sliver| {
                    if !sliver {
                        return Err(RayFault::InBand(RayExhausted));
                    }
                    let inside = geom_core::Interval::from_bounds(4e-9, 6e-9);
                    crossing_side(
                        decide(
                            geom_core::test_support::StandIn::Reading,
                            Margin::of(inside),
                            band(),
                        )
                        .map_err(geom_core::Escalation::erased),
                    )
                    .map(|_| Strict::In)
                    .map_err(|fault| fault.map(|_| VolumeUncertified))
                },
                || RayExhausted,
            );
            assert!(got.is_err(), "no ray answers: {got:?}");
            let log = bracket.finish();
            assert_eq!(log.escalations.len(), 1, "the question's own: {log:?}");
            log.escalations[0].source.terminal_sliver
        };
        assert!(terminal(&[true]), "a sliver alone is terminal");
        assert!(!terminal(&[true, false]), "an unsettled ray after it");
        assert!(!terminal(&[false, true]), "an unsettled ray before it");
    }

    /// **Where no ray decides the record holds one escalation, the
    /// question's**, however many rays ended undecided; and nothing where
    /// every ray grazed.
    #[test]
    fn a_walk_no_ray_decides_escalates_once_under_its_question() {
        assert_eq!(
            recorded(&[5e-9, 0.0, 6e-9]),
            (Err("in band"), vec![], vec![READ.erased()])
        );
        assert_eq!(recorded(&[0.0, 0.0]), (Err("exhausted"), vec![], vec![]));
    }

    /// **A refusal of the whole query is its own ray's**: it is recorded
    /// with nothing of a ray set aside ahead of it.
    #[test]
    fn a_fatal_after_a_set_aside_ray_holds_nothing_of_that_ray() {
        assert_eq!(
            recorded(&[5e-9, f64::NAN, 1.0]),
            (Err("corrupt"), vec![], vec![])
        );
    }

    /// A square carrying a **repeated vertex**, so one segment is
    /// zero-length. Neither consumer's fixtures build one, and it is
    /// the arm where the clamped foot would divide by `|e|² = 0` — the
    /// pre-pass has to take the endpoint distance instead of poisoning.
    fn null_scaffold() -> [Point2<f64>; 5] {
        [
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 0.0), // null scaffolding
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 1.0),
        ]
    }

    /// **A segment holding the point answers past a segment read in
    /// band** ([`on_boundary`] climbs the segments under `Any`, QML T4): a
    /// box `5e-9` tall, the point on its bottom edge, so its top edge
    /// (read first) is in band of it, its left edge decidedly off, and its
    /// bottom edge holds it. The first-refusal loop refused at the top.
    #[test]
    fn a_segment_holding_the_point_answers_past_one_in_band() {
        let h = 5e-9;
        let poly = [
            Point2::new(1.0, h),
            Point2::new(0.0, h),
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
        ];
        let q = Point2::new(0.5, 0.0);
        assert!(
            on_segment(poly[0], poly[1], q, &ROWS.segment_rows(), band()).is_err(),
            "the top edge reads the point in band"
        );
        assert_eq!(
            on_boundary(crate::rows::TestRead::RayWalkOn, &poly, q, &ROWS, band()),
            Ok(true)
        );
    }

    #[test]
    fn a_zero_length_segment_measures_the_endpoint_distance_in_both_spaces() {
        let poly = null_scaffold();
        let lifted: Vec<Point3<f64>> = poly.iter().map(|p| lift(*p)).collect();

        // Interior: the null segment must not poison the verdict.
        let inside = Point2::new(0.5, 0.5);
        assert_eq!(
            on_boundary(
                crate::rows::TestRead::RayWalkOn,
                &poly,
                inside,
                &ROWS,
                band()
            ),
            Ok(false)
        );
        assert_eq!(
            on_boundary(
                crate::rows::TestRead::RayWalkOn,
                &lifted,
                lift(inside),
                &ROWS,
                band()
            ),
            Ok(false)
        );

        // The null segment's own point: distance zero, on boundary —
        // reached through the degenerate arm, not the foot division.
        let at_null = Point2::new(1.0, 0.0);
        assert_eq!(
            on_boundary(
                crate::rows::TestRead::RayWalkOn,
                &poly,
                at_null,
                &ROWS,
                band()
            ),
            Ok(true)
        );
        assert_eq!(
            on_boundary(
                crate::rows::TestRead::RayWalkOn,
                &lifted,
                lift(at_null),
                &ROWS,
                band()
            ),
            Ok(true)
        );

        // Off the boundary and nearest to the null vertex: the
        // endpoint distance answers, and it is finite.
        let off = Point2::new(2.0, -1.0);
        assert_eq!(
            on_boundary(crate::rows::TestRead::RayWalkOn, &poly, off, &ROWS, band()),
            Ok(false)
        );
        assert_eq!(
            on_boundary(
                crate::rows::TestRead::RayWalkOn,
                &lifted,
                lift(off),
                &ROWS,
                band()
            ),
            Ok(false)
        );
    }

    /// A vertex sitting exactly on the `+x` ray line from `(1, 1)`:
    /// that member must GRAZE and a later one must decide. Every
    /// consumer fixture today is decided by its FIRST schedule member,
    /// so nothing else in the crate exercises the retry.
    fn grazing_pentagon() -> [Point2<f64>; 5] {
        [
            Point2::new(0.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, 1.0), // on the +x ray from (1, 1)
            Point2::new(2.0, 2.0),
            Point2::new(0.0, 2.0),
        ]
    }

    #[test]
    fn the_first_ray_grazes_and_a_later_one_decides_in_2d() {
        let poly = grazing_pentagon();
        let q = Point2::new(1.0, 1.0);
        assert_eq!(
            on_boundary(crate::rows::TestRead::RayWalkOn, &poly, q, &ROWS, band()),
            Ok(false)
        );

        let x = Vec2::new(1.0, 0.0);
        let graze = ray_verdict(&poly, q, x, Vec2::new(0.0, 1.0), &ROWS, band());
        assert_eq!(graze, Ok(None), "+x must graze the (2, 1) vertex");

        let y = Vec2::new(0.0, 1.0);
        let sy = Vec2::new(-1.0, 0.0);
        assert_eq!(ray_verdict(&poly, q, y, sy, &ROWS, band()), Ok(Some(true)));

        let out = Point2::new(3.0, 1.5);
        assert_eq!(
            ray_verdict(&poly, out, y, sy, &ROWS, band()),
            Ok(Some(false))
        );
    }

    #[test]
    fn the_first_ray_grazes_and_a_later_one_decides_in_3d() {
        let poly: Vec<Point3<f64>> = grazing_pentagon().iter().map(|p| lift(*p)).collect();
        let q = Point3::new(1.0, 1.0, 0.0);
        assert_eq!(
            on_boundary(crate::rows::TestRead::RayWalkOn, &poly, q, &ROWS, band()),
            Ok(false)
        );

        // The frame the 3-D consumer builds: side_axis = normal x d.
        let x = Vec3::new(1.0, 0.0, 0.0);
        let graze = ray_verdict(&poly, q, x, Vec3::new(0.0, 1.0, 0.0), &ROWS, band());
        assert_eq!(graze, Ok(None), "+x must graze the (2, 1, 0) vertex");

        let y = Vec3::new(0.0, 1.0, 0.0);
        let sy = Vec3::new(-1.0, 0.0, 0.0);
        assert_eq!(ray_verdict(&poly, q, y, sy, &ROWS, band()), Ok(Some(true)));

        let out = Point3::new(3.0, 1.5, 0.0);
        assert_eq!(
            ray_verdict(&poly, out, y, sy, &ROWS, band()),
            Ok(Some(false))
        );
    }

    /// One procedure in two spaces, so on a lifted planar fixture they
    /// must agree not merely on the verdict but on the GRAZE — the
    /// thing a reassociation moves first.
    #[test]
    fn the_two_spaces_agree_ray_for_ray_on_the_lifted_fixture() {
        let poly = grazing_pentagon();
        let lifted: Vec<Point3<f64>> = poly.iter().map(|p| lift(*p)).collect();
        let schedule = [
            (1.0, 0.0),
            (0.0, 1.0),
            (0.5, 1.0),
            (1.0, -0.5),
            (-0.75, 1.0),
        ];
        for q in [(1.0, 1.0), (0.5, 1.5), (3.0, 1.5), (-1.0, -1.0)] {
            let q2 = Point2::new(q.0, q.1);
            let q3 = lift(q2);
            assert_eq!(
                on_boundary(crate::rows::TestRead::RayWalkOn, &poly, q2, &ROWS, band()),
                on_boundary(crate::rows::TestRead::RayWalkOn, &lifted, q3, &ROWS, band()),
                "pre-pass at {q:?}"
            );
            for (dx, dy) in schedule {
                let d2 = Vec2::new(dx, dy).normalize();
                let s2 = Vec2::new(-d2.y, d2.x);
                let d3 = Vec3::new(d2.x, d2.y, 0.0);
                let s3 = Vec3::new(s2.x, s2.y, 0.0);
                assert_eq!(
                    ray_verdict(&poly, q2, d2, s2, &ROWS, band()),
                    ray_verdict(&lifted, q3, d3, s3, &ROWS, band()),
                    "member ({dx}, {dy}) at {q:?}"
                );
            }
        }
    }

    // ---- The driver ----

    /// One ray's scripted outcome, for the driver rows.
    #[derive(Clone, Copy)]
    enum Says {
        Verdict(Strict),
        Graze,
        Unread,
        Unsettled,
        InBand(u8),
        Blocked(u8),
        Fatal(u8),
    }

    fn run(rays: &[Says]) -> Result<Strict, u8> {
        walk(
            READ,
            rays.iter().copied(),
            |r| match r {
                Says::Verdict(v) => Ok(v),
                Says::Graze => Err(RayFault::Graze),
                Says::Unread => Err(RayFault::Unread),
                Says::Unsettled => Err(RayFault::Unsettled),
                Says::InBand(e) => Err(RayFault::InBand(e)),
                Says::Blocked(e) => Err(RayFault::Blocked(e)),
                Says::Fatal(e) => Err(RayFault::Fatal(e)),
            },
            || 0,
        )
    }

    /// **The one ranking**: a limit met outranks an in-band reading
    /// whichever ray met it first, and of each kind the FIRST is kept.
    #[test]
    fn the_walk_ranks_a_limit_before_an_in_band_reading_and_keeps_the_first() {
        use Says::*;
        assert_eq!(run(&[InBand(1), Blocked(2)]), Err(2));
        assert_eq!(run(&[Blocked(2), InBand(1)]), Err(2));
        assert_eq!(run(&[InBand(1), Graze, InBand(2)]), Err(1));
        assert_eq!(run(&[Blocked(3), Blocked(4), InBand(1)]), Err(3));
        assert_eq!(run(&[Unread, InBand(5), Graze, InBand(6)]), Err(5));
        // Nothing kept: the caller's exhaustion.
        assert_eq!(run(&[Graze, Unread, Graze]), Err(0));
        assert_eq!(run(&[Graze, Unsettled, Unread]), Err(0));
        assert_eq!(run(&[]), Err(0));
    }

    /// **A ray that stopped on no margin leaves the question open**: beside
    /// one that ended on a sliver no box moves, the walk's escalation is
    /// not terminal, where a graze, which reads nothing at any member,
    /// leaves it so.
    #[test]
    fn a_ray_that_did_not_settle_keeps_the_walks_escalation_open() {
        struct Sliver(geom_core::Indeterminate);
        impl AttemptRefusal for Sliver {
            fn ending(&self) -> AttemptEnd {
                AttemptEnd::Undecided(self.0)
            }
        }
        let terminal = |other: fn() -> RayFault<Sliver>| {
            let bracket = geom_core::k_stats::Bracket::open();
            let _ = walk(
                READ,
                [true, false],
                |sliver| {
                    if !sliver {
                        return Err(other());
                    }
                    // An enclosure wholly in band, which no box moves.
                    let (zero, escalate) = (band().zero(), band().escalate());
                    let at = geom_core::Interval::from_bounds(
                        0.6 * zero + 0.4 * escalate,
                        0.4 * zero + 0.6 * escalate,
                    );
                    let diag = decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(at),
                        band(),
                    )
                    .map_err(geom_core::Escalation::erased)
                    .unwrap_err();
                    assert!(diag.terminal_sliver, "{diag:?}");
                    Err(RayFault::InBand(Sliver(diag)))
                },
                || unreachable!("the sliver is kept"),
            );
            let log = bracket.finish();
            assert_eq!(log.escalations.len(), 1);
            log.escalations[0].source.terminal_sliver
        };
        assert!(terminal(|| RayFault::Graze));
        assert!(terminal(|| RayFault::Unread));
        assert!(!terminal(|| RayFault::Unsettled));
    }

    /// **A verdict ends the walk, and so does a refusal of the query** —
    /// whatever the rays before it kept, and before any ray after it is
    /// read.
    #[test]
    fn a_verdict_or_a_fatal_refusal_ends_the_walk() {
        use Says::*;
        assert_eq!(
            run(&[Blocked(2), InBand(1), Graze, Verdict(Strict::In)]),
            Ok(Strict::In)
        );
        assert_eq!(run(&[InBand(1), Fatal(9), Verdict(Strict::In)]), Err(9));
        assert_eq!(run(&[Verdict(Strict::In), Fatal(9)]), Ok(Strict::In));
    }

    // ---- The fold ----

    /// **Two crossings are ordered on their spans**: a reach about each,
    /// their gap decided with both reaches as its allowance. Two whose
    /// spans clear are ordered; two whose spans overlap straddle, in
    /// band; two at one place with no reach tie, a graze. Mutant: the
    /// order read at the candidates alone takes the overlapping pair's
    /// nearer candidate.
    #[test]
    fn two_crossings_are_ordered_on_their_spans() {
        let read = |a: (f64, Option<f64>), b: (f64, Option<f64>)| {
            let mut c = Crossings::new();
            c.push_reaching(a.0, a.1, 1u8, false);
            c.push_reaching(b.0, b.1, 2u8, false);
            c.closest(
                geom_core::test_support::StandIn::Reading,
                band(),
                |why, _, _| match why {
                    Some(why) if why.encloses_a_zero() => RayFault::InBand("straddle"),
                    Some(_) => RayFault::InBand("in band"),
                    None => RayFault::Graze,
                },
            )
        };
        assert!(matches!(
            read((1.0, Some(0.1)), (1.5, Some(0.1))),
            Ok(Some(1))
        ));
        assert!(matches!(
            read((1.5, Some(0.1)), (1.0, Some(0.1))),
            Ok(Some(2))
        ));
        assert!(matches!(
            read((1.0, Some(0.1)), (1.05, Some(0.1))),
            Err(RayFault::InBand("straddle"))
        ));
        assert!(matches!(
            read((1.0, None), (1.0, None)),
            Err(RayFault::Graze)
        ));
    }

    fn fold(crossings: &[(f64, u8, bool)]) -> Result<Option<u8>, &'static str> {
        let mut c = Crossings::new();
        for &(at, hit, sideless) in crossings {
            c.push_reaching(at, None, hit, sideless);
        }
        c.closest(
            geom_core::test_support::StandIn::Reading,
            band(),
            |why, _, _| why.map_or(RayFault::Graze, |_| RayFault::InBand(())),
        )
        .map_err(|f| match f {
            RayFault::Graze => "graze",
            RayFault::InBand(()) => "in band",
            _ => "other",
        })
    }

    /// **The closest crossing answers**, wherever it was offered.
    #[test]
    fn the_closest_crossing_answers() {
        assert_eq!(fold(&[]), Ok(None));
        assert_eq!(fold(&[(2.0, 1, false)]), Ok(Some(1)));
        assert_eq!(
            fold(&[(3.0, 1, false), (1.0, 2, false), (2.0, 3, false)]),
            Ok(Some(2))
        );
    }

    /// [`Crossings::first_count_as`] over `(advance, count, a pair's party,
    /// sideless)` crossings: a pair is two parties in band of each other.
    fn count_of(hits: &[(f64, i32, bool, bool)]) -> Result<Option<Sign>, &'static str> {
        let mut c = Crossings::new();
        for &(at, count, party, sideless) in hits {
            c.push_reaching(at, None, (at, count, party), sideless);
        }
        c.first_count_as(
            (geom_core::test_support::StandIn::Reading, &BySpans),
            band(),
            |h| h.1,
            |_, place: core::convert::Infallible| match place {},
            |a, b| match (
                a.2 && b.2,
                decide(
                    geom_core::test_support::StandIn::Reading,
                    Margin::of(a.0 - b.0),
                    band(),
                )
                .map_err(geom_core::Escalation::erased),
            ) {
                (true, Err(_)) => Err(RayFault::InBand("pair")),
                _ => Ok(()),
            },
            |_| RayFault::InBand("mark"),
        )
        .map_err(|f| match f {
            RayFault::InBand(what) => what,
            RayFault::Graze => "graze",
            _ => "other",
        })
    }

    /// **An asymmetric span is ordered by its larger side**: a crossing at
    /// `1.0` that could stand anywhere in `[0.8, 1.05]`, against one at
    /// `1.15`, straddles their order (its reach is `0.2`, behind it); read
    /// by the side ahead of it alone, `0.05`, it would be ordered. Mutant:
    /// [`Crossings::closest`] reading `to − at` alone.
    #[test]
    fn an_asymmetric_span_is_ordered_by_its_larger_side() {
        let mut c = Crossings::new();
        c.push_span(1.0, (0.8, 1.05), 1u8, false);
        c.push_reaching(1.15, None, 2u8, false);
        let got = c.closest(
            geom_core::test_support::StandIn::Reading,
            band(),
            |why, _, _| why.map_or(RayFault::Graze, |_| RayFault::InBand(())),
        );
        assert!(matches!(got, Err(RayFault::InBand(()))), "{got:?}");
    }

    /// **A crossing offered with a reach is counted over its span**
    /// ([`Crossings::push_reaching`], [`Crossings::first_count_as`]): a
    /// crossing leaving at `1.0` and one entering at `1.05`, each `0.1`
    /// either way, lie in one cluster and sum to nothing; with no reach the
    /// first is definitely first and the count turns. Mutant: the span
    /// read as the advance alone.
    #[test]
    fn a_crossing_with_a_reach_is_counted_over_its_span() {
        let count = |reach: Option<f64>| {
            let mut c = Crossings::new();
            c.push_reaching(1.0, reach, 1, false);
            c.push_reaching(1.05, reach, -1, false);
            c.first_count_as(
                (geom_core::test_support::StandIn::Reading, &BySpans),
                band(),
                |h| *h,
                |_, place: core::convert::Infallible| match place {},
                |_, _| Ok::<(), RayFault<()>>(()),
                |_| RayFault::InBand(()),
            )
        };
        assert!(matches!(count(Some(0.1)), Ok(None)), "one cluster");
        assert!(matches!(count(None), Ok(Some(Sign::Positive))), "ordered");
    }

    /// **An order the count did without is on the record only where the ray
    /// is set aside**: two crossings in band of each other sum to nothing
    /// and the next one turns the count, whatever their order, so nothing is
    /// left; with a mark in the cluster, or a count that turns by two, the
    /// ray stops on the orders it lacks, and leaves them. Mutant: `unordered`
    /// not called.
    #[test]
    fn an_order_the_count_did_without_is_left_only_by_a_ray_set_aside() {
        use geom_core::k_stats::Bracket;
        let e = 1e-9;
        let left = |hits: &[(f64, i32, bool)]| {
            let mut c = Crossings::new();
            for &(at, count, sideless) in hits {
                c.push_reaching(at, None, count, sideless);
            }
            let frame = Bracket::open();
            let got = c
                .first_count_as(
                    (geom_core::test_support::StandIn::Reading, &BySpans),
                    band(),
                    |h| *h,
                    |_, place: core::convert::Infallible| match place {},
                    |_, _| Ok::<(), RayFault<()>>(()),
                    |_| RayFault::Graze,
                )
                .ok();
            let record = frame.finish();
            assert!(record.verdicts.is_empty(), "{record:?}");
            (got, record.escalations.len())
        };
        let near = 1.0 + 5.0 * e;
        assert_eq!(
            left(&[(1.0, 1, false), (near, -1, false), (2.0, 1, false)]),
            (Some(Some(Sign::Positive)), 0)
        );
        for stops in [
            [(1.0, 1, false), (near, 0, true)],
            [(1.0, 1, false), (near, 1, false)],
        ] {
            let (got, kept) = left(&stops);
            assert_eq!(got, None, "{stops:?}");
            assert!(kept > 0, "{stops:?}: the order it lacked");
        }
    }

    /// A crossing as `(advance, half its span, count, sideless)`, or a
    /// waiting place at an advance, `true` where it reads as a mark.
    type Crossed = (f64, f64, i32, bool);

    /// What a count over `crossings` and `places` came to, and the advances
    /// of the places it read, in order. `at_once` offers each place that is
    /// a mark as a sideless crossing, read before any count.
    fn counted(
        crossings: &[Crossed],
        places: &[(f64, bool)],
        at_once: bool,
    ) -> (Result<Option<Sign>, &'static str>, Vec<f64>) {
        let mut c = Crossings::new();
        for &(at, half, count, sideless) in crossings {
            c.push_span(at, (at - half, at + half), count, sideless);
        }
        for &(at, mark) in places {
            match at_once {
                true if mark => c.push_reaching(at, None, 0, true),
                true => {}
                false => c.push_waiting(at, mark),
            }
        }
        let mut read = Vec::new();
        let got = c
            .first_count_as(
                (geom_core::test_support::StandIn::Reading, &BySpans),
                band(),
                |h| *h,
                |at, mark: bool| {
                    read.push(at);
                    Ok(mark.then_some(0))
                },
                |_, _| Ok(()),
                |_| RayFault::InBand(()),
            )
            .map_err(|f| match f {
                RayFault::InBand(()) => "mark",
                RayFault::Graze => "graze",
                _ => "other",
            });
        (got, read)
    }

    /// **A waiting place is read only where the count reaches it**, and one
    /// that reads clear is in no cluster. The first crossing turns the
    /// count: a place past it is not read, mark or not, and one before it
    /// or in band of it is. A place reached only through a mark in band of
    /// the cluster is read once that mark joins. A count that never turns
    /// has reached every place. Mutants: every place read; the cluster not
    /// formed again on a mark; the places left where the crossings run out
    /// not read.
    #[test]
    fn a_waiting_place_is_read_where_the_count_reaches_it() {
        let e = 1e-9;
        let (enters, leaves) = ((1.0, 0.0, -1, false), (3.0, 0.0, 1, false));
        let both = [enters, leaves];
        let out = Ok(Some(Sign::Negative));
        for (what, crossings, places, want, read) in [
            (
                "past the turn",
                &both[..],
                vec![(2.0, true), (3.0, true)],
                out,
                vec![],
            ),
            (
                "clear before it",
                &both,
                vec![(0.5, false), (2.0, true)],
                out,
                vec![0.5],
            ),
            (
                "clear in band",
                &both,
                vec![(1.0 + 5.0 * e, false)],
                out,
                vec![1.0 + 5.0 * e],
            ),
            (
                "a mark in band",
                &both,
                vec![(1.0 + 5.0 * e, true)],
                Err("mark"),
                vec![1.0 + 5.0 * e],
            ),
            (
                "a mark before",
                &both,
                vec![(0.5, true), (2.0, true)],
                Err("mark"),
                vec![0.5],
            ),
            (
                "reached through a mark",
                &both,
                vec![(1.0 + 14.0 * e, false), (1.0 + 7.0 * e, true)],
                Err("mark"),
                vec![1.0 + 7.0 * e, 1.0 + 14.0 * e],
            ),
            (
                "no crossing",
                &[],
                vec![(2.0, false), (3.0, false)],
                Ok(None),
                vec![2.0, 3.0],
            ),
            (
                "a mark alone",
                &[],
                vec![(2.0, true)],
                Err("mark"),
                vec![2.0],
            ),
            (
                "past a cluster that sums to nothing",
                &[(1.0, 0.0, 0, false), leaves],
                vec![(2.0, true)],
                Err("mark"),
                vec![2.0],
            ),
        ] {
            assert_eq!(counted(crossings, &places, false), (want, read), "{what}");
        }
    }

    /// **Reading a place where the count reaches it gives the count that
    /// reading every place first gives** (counterexample search): crossings
    /// and places drawn within a few bands of a few stations, so clusters
    /// chain, straddle and tie. Mutant: a place in band of the cluster and
    /// not after it taken as past it.
    #[test]
    fn a_count_reading_on_demand_is_the_count_reading_first() {
        let mut rng = test_utils::fuzz::start("count_on_demand");
        let replay = test_utils::fuzz::replay();
        let e = 1e-9;
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let at = |rng: &mut test_utils::fuzz::Rng| {
                let station = f64::from(u8::try_from(rng.below(3)).unwrap());
                station + rng.range(-25.0, 25.0) * e
            };
            let crossings: Vec<Crossed> = (0..rng.below(5))
                .map(|_| {
                    let count = [-1, 0, 1][rng.below(3)];
                    let half = [0.0, 0.0, 8.0 * e, 30.0 * e][rng.below(4)];
                    (at(&mut rng), half, count, rng.below(8) == 0)
                })
                .collect();
            let places: Vec<(f64, bool)> = (0..rng.below(5))
                .map(|_| (at(&mut rng), rng.below(3) == 0))
                .collect();
            let (first, _) = counted(&crossings, &places, true);
            let (demanded, read) = counted(&crossings, &places, false);
            assert_eq!(
                demanded, first,
                "{crossings:?}, {places:?}, read {read:?} ({replay})"
            );
        }
    }

    /// **The first nonzero running count reads, crossings in band of
    /// each other summed**, and a cluster that holds both a pair and a
    /// mark reads the mark: the ray reads nothing there, and is not
    /// refused on the pair (PR 5422's review R2; D10 refuses only on a
    /// pair, and a ray that meets a corner or a wedge reads nothing).
    #[test]
    fn the_count_reads_its_first_turn_and_a_mark_before_a_pair() {
        let e = 1e-9;
        assert_eq!(
            count_of(&[(2.0, 1, false, false), (1.0, -1, false, false)]),
            Ok(Some(Sign::Negative))
        );
        // A fold at the near crossing: in band, `+1` and `−1` sum to 0.
        assert_eq!(
            count_of(&[
                (1.0, 1, false, false),
                (1.0 + 5.0 * e, -1, false, false),
                (2.0, 1, false, false)
            ]),
            Ok(Some(Sign::Positive))
        );
        let pair = [(1.0, 1, true, false), (1.0 + 5.0 * e, -1, true, false)];
        assert_eq!(count_of(&pair), Err("pair"));
        assert_eq!(
            count_of(&[pair[0], pair[1], (1.0 + 2.0 * e, 0, false, true)]),
            Err("mark")
        );
    }

    /// **A tie with the closest grazes; a tie beyond it does not.** The
    /// later pair is asked against the closest, not against the running
    /// best when it was offered: `[2, 2, 1]` reads its first two as a tie
    /// only on the running best, and its closest is `1`.
    #[test]
    fn a_tie_grazes_only_at_the_closest() {
        assert_eq!(fold(&[(1.0, 1, false), (1.0, 2, false)]), Err("graze"));
        assert_eq!(
            fold(&[(2.0, 1, false), (1.0, 2, false), (1.0, 3, false)]),
            Err("graze")
        );
        assert_eq!(
            fold(&[(2.0, 1, false), (2.0, 2, false), (1.0, 3, false)]),
            Ok(Some(3))
        );
        assert_eq!(
            fold(&[(1.0, 1, false), (2.0, 2, false), (2.0, 3, false)]),
            Ok(Some(1))
        );
        // Within the band's zero is a tie; in its band, undecided.
        assert_eq!(
            fold(&[(1.0, 1, false), (1.0 + 5e-10, 2, false)]),
            Err("graze")
        );
        assert_eq!(
            fold(&[(1.0, 1, false), (1.0 + 5e-9, 2, false)]),
            Err("in band")
        );
    }

    /// **A sideless crossing grazes only as the closest**: one beyond a
    /// definite closest crossing does not matter (the far-edge rule).
    #[test]
    fn a_sideless_crossing_grazes_only_at_the_closest() {
        assert_eq!(fold(&[(1.0, 1, true)]), Err("graze"));
        assert_eq!(fold(&[(2.0, 1, false), (1.0, 2, true)]), Err("graze"));
        assert_eq!(fold(&[(1.0, 1, false), (2.0, 2, true)]), Ok(Some(1)));
        assert_eq!(
            fold(&[(2.0, 1, true), (1.0, 2, false), (3.0, 3, true)]),
            Ok(Some(2))
        );
    }

    /// **A ray that decides answers past rays set aside ahead of it**
    /// ([`walk`]), and the kept rays rank where none decides. Rays
    /// read as the test says:
    /// - in band, then deciding → the verdict;
    /// - in band, then at a limit, then grazing → the limit, ranked ahead
    ///   of the earlier in-band ray;
    /// - in band, then fatal, then deciding → the fatal error;
    /// - grazing only → the exhaustion.
    ///
    /// The first-refusal loop refused at the first ray of each.
    #[test]
    fn a_deciding_ray_answers_past_one_in_band_and_a_limit_outranks_it() {
        let run = |rays: &[(&'static str, char)]| {
            walk(
                READ,
                rays.iter().copied(),
                |(name, kind)| match kind {
                    'v' => Ok(Strict::In),
                    'i' => Err(RayFault::InBand(name)),
                    'b' => Err(RayFault::Blocked(name)),
                    'f' => Err(RayFault::Fatal(name)),
                    _ => Err(RayFault::Graze),
                },
                || "exhausted",
            )
        };
        assert_eq!(run(&[("in band", 'i'), ("decides", 'v')]), Ok(Strict::In));
        assert_eq!(
            run(&[("in band", 'i'), ("limit", 'b'), ("graze", 'g')]),
            Err("limit")
        );
        assert_eq!(
            run(&[("in band", 'i'), ("fatal", 'f'), ("decides", 'v')]),
            Err("fatal")
        );
        assert_eq!(run(&[("graze", 'g')]), Err("exhausted"));
    }

    /// **A ray set aside past an earlier cluster rests on that cluster's
    /// orders too**: a crossing out and one in, not shown in order, sum to
    /// nothing, and the count goes on to a mark, where the ray stops. Shown
    /// in order, the count turns at the first and the ray answers before
    /// the mark. So the reading the ray stopped for want of is on the
    /// record, and the ray is no claim that it reads nothing at any member.
    /// The same where the mark waits, read once the count reaches it.
    #[test]
    fn a_ray_set_aside_past_a_cluster_it_summed_leaves_that_clusters_order() {
        use geom_core::Interval;
        let (zero, escalate) = (band().zero(), band().escalate());
        // The gap between the first two: in band at some members of the
        // box, and past it at others.
        let gap = Interval::from_bounds(0.5 * (zero + escalate), 4.0 * escalate);
        fn ray<T: Decide>(at: [T; 3], waits: bool) -> Result<Option<Sign>, RayFault<()>> {
            let mut c = Crossings::new();
            c.push_reaching(at[0], None, 1, false);
            c.push_reaching(at[1], None, -1, false);
            if waits {
                c.push_waiting(at[2], 0);
            } else {
                c.push_reaching(at[2], None, 0, true);
            }
            c.first_count_as(
                (geom_core::test_support::StandIn::Reading, &BySpans),
                band(),
                |h| *h,
                |_, mark| Ok(Some(mark)),
                |_, _| Ok(()),
                |_| RayFault::Graze,
            )
        }
        let one = Interval::from_bounds(1.0, 1.0);
        let three = Interval::from_bounds(3.0, 3.0);
        for waits in [false, true] {
            let bracket = geom_core::k_stats::Bracket::open();
            let over = ray([one, one + gap, three], waits);
            let left = bracket.finish();
            let member = ray([1.0, 1.0 + 3.0 * escalate, 3.0], waits);
            assert!(matches!(member, Ok(Some(Sign::Positive))), "{member:?}");
            assert!(matches!(over, Err(RayFault::Graze)), "{over:?}");
            assert!(
                !left.escalations.is_empty(),
                "a member answers, and the box's graze says that nothing was undecided"
            );
        }
    }

    /// The same where the pair's own reading leaves nothing, as a met
    /// edge's does beside a face's crossing: the edge's passage is known to
    /// a span and charged no slack, so their gap reads past the band where
    /// their order, read on the span, is in it.
    #[test]
    fn a_met_edges_unplaced_order_is_left_where_the_pair_reads_apart() {
        let e = band().zero();
        let ray = |half: f64| {
            let mut c = Crossings::new();
            c.push_span(1.0, (1.0 - half, 1.0 + half), (1.0, 1), false);
            c.push_reaching(1.0 + 13.0 * e, None, (1.0 + 13.0 * e, -1), false);
            c.push_reaching(2.0, None, (2.0, 0), true);
            let bracket = geom_core::k_stats::Bracket::open();
            let got = c.first_count_as(
                (geom_core::test_support::StandIn::Reading, &BySpans),
                band(),
                |h| h.1,
                |_, place: core::convert::Infallible| match place {},
                |a, b| {
                    let apart = decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of((a.0 - b.0).abs()),
                        band(),
                    );
                    assert!(apart.is_ok(), "the pair reads apart: {apart:?}");
                    Ok::<(), RayFault<()>>(())
                },
                |_| RayFault::Graze,
            );
            (got, bracket.finish().escalations.len())
        };
        let (placed, _) = ray(e);
        assert!(matches!(placed, Ok(Some(Sign::Positive))), "{placed:?}");
        let (aside, left) = ray(4.0 * e);
        assert!(matches!(aside, Err(RayFault::Graze)), "{aside:?}");
        assert!(left > 0, "the order the ray lacked");
    }

    /// Fuzz: a box of crossings and of places, each place its distance from
    /// the ray a box too, against its members with every place read first.
    /// An answer over the box is every member's answer, so no member passes
    /// a mark before its turn; and a fault a split could not change (its
    /// record empty or terminal) is no member's answer.
    #[test]
    fn a_count_on_demand_over_a_box_is_every_members_count_reading_first() {
        use geom_core::Interval;
        use geom_core::k_stats::{Bracket, Magnitude, decide_magnitude};
        const NAME: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;
        type Hits<T> = (Vec<(T, i32)>, Vec<(T, T)>);
        fn ray<T: Decide>(
            (hits, places): &Hits<T>,
            first: bool,
        ) -> Result<Option<Sign>, RayFault<()>> {
            let mark = |d: T| match decide_magnitude(NAME, Margin::of(d), band()) {
                Ok(Magnitude::Positive) => None,
                Ok(Magnitude::Zero) => Some((0, false)),
                Err(_) => Some((0, true)),
            };
            let mut c = Crossings::new();
            for &(at, count) in hits {
                c.push_reaching(at, None, (count, false), false);
            }
            for &(at, d) in places {
                match first {
                    true => {
                        if let Some(m) = mark(d) {
                            c.push_reaching(at, None, m, true);
                        }
                    }
                    false => c.push_waiting(at, d),
                }
            }
            c.first_count_as(
                (NAME, &BySpans),
                band(),
                |h| h.0,
                |_, d| Ok(mark(d)),
                |_, _| Ok(()),
                |hits| match hits.iter().any(|h| h.1) {
                    true => RayFault::InBand(()),
                    false => RayFault::Graze,
                },
            )
        }
        let mut rng = test_utils::fuzz::start("count_on_demand_boxes");
        let e = band().zero();
        let (mut answered, mut settled) = (0, 0);
        for _ in 0..test_utils::fuzz::scaled(5_000) {
            let mut sign = [-1, 1][rng.below(2)];
            let mut at = 1.0;
            let mut hits = Vec::new();
            for _ in 0..1 + rng.below(4) {
                at += [3.0 * e, 20.0 * e, 60.0 * e, 1e-3][rng.below(4)] * rng.range(0.5, 1.5);
                hits.push((
                    at,
                    [0.0, 2.0 * e, 30.0 * e][rng.below(3)] * rng.unit(),
                    sign,
                ));
                sign = -sign;
            }
            let places: Vec<_> = (0..rng.below(4))
                .map(|_| {
                    let by = hits[rng.below(hits.len())].0 + rng.range(-40.0, 40.0) * e;
                    let wide = [0.0, 5.0 * e, 1e-3][rng.below(3)] * rng.unit();
                    let d = [0.0, 5.0 * e, 12.0 * e, 1e-3][rng.below(4)];
                    (by, wide, d, [0.0, 0.0, 4.0 * e, 20.0 * e][rng.below(4)])
                })
                .collect();
            let boxed: Hits<Interval> = (
                hits.iter()
                    .map(|&(x, w, s)| (Interval::from_bounds(x - w, x + w), s))
                    .collect(),
                places
                    .iter()
                    .map(|&(x, w, d, r)| {
                        (
                            Interval::from_bounds(x - w, x + w),
                            Interval::from_bounds((d - r).max(0.0), d + r),
                        )
                    })
                    .collect(),
            );
            let bracket = Bracket::open();
            let over = ray(&boxed, false);
            let kept = bracket.finish().escalations;
            let shut = kept.iter().all(|k| k.source.terminal_sliver);
            for _ in 0..8 {
                // Members keep the crossings' order, which is the body's.
                let mut last = f64::NEG_INFINITY;
                let own_hits = hits
                    .iter()
                    .map(|&(x, w, s)| {
                        last = last.max(x + w * rng.range(-1.0, 1.0));
                        (last, s)
                    })
                    .collect();
                let own_places = places
                    .iter()
                    .map(|&(x, w, d, r)| {
                        (
                            x + w * rng.range(-1.0, 1.0),
                            (d + r * rng.range(-1.0, 1.0)).max(0.0),
                        )
                    })
                    .collect();
                let own = ray(&(own_hits, own_places), true);
                match &over {
                    Ok(Some(side)) => {
                        answered += 1;
                        assert!(
                            matches!(&own, Ok(Some(s)) if s == side),
                            "{over:?} over the box, {own:?} at a member: {hits:?} {places:?} {}",
                            test_utils::fuzz::replay()
                        );
                    }
                    Err(_) if shut => {
                        settled += 1;
                        assert!(
                            !matches!(own, Ok(Some(_))),
                            "{over:?} final, {own:?} at a member: {hits:?} {places:?} {kept:?} {}",
                            test_utils::fuzz::replay()
                        );
                    }
                    _ => {}
                }
            }
        }
        assert!(answered > 1000 && settled > 1000, "{answered} {settled}");
    }

    /// **A ray set aside at a mark in band at every member, on an order it
    /// did not have, is one a split may settle**: a crossing turns the count
    /// somewhere from 6ε to 40ε before the mark, so a narrower box that puts
    /// it definitely before answers, and the walk's escalation is not final.
    /// The mark is read at once and on demand.
    #[test]
    fn a_sliver_mark_reached_on_an_undecided_order_keeps_the_question_open() {
        use geom_core::Interval;
        struct Aside(geom_core::Indeterminate);
        impl AttemptRefusal for Aside {
            fn ending(&self) -> AttemptEnd {
                AttemptEnd::Undecided(self.0)
            }
        }
        const NAME: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;
        let e = band().zero();
        let read = |before: (f64, f64), wait: bool| {
            let bracket = geom_core::k_stats::Bracket::open();
            let side = walk(
                READ,
                [()],
                |()| {
                    let sliver = Interval::from_bounds(4.0 * e, 6.0 * e);
                    let mark = || {
                        decide(NAME, Margin::of(sliver), band())
                            .map_err(geom_core::Escalation::erased)
                            .err()
                    };
                    let one = Interval::from_bounds(1.0, 1.0);
                    let mut c = Crossings::new();
                    c.push_reaching(
                        one - Interval::from_bounds(before.0, before.1),
                        None,
                        None,
                        false,
                    );
                    match wait {
                        true => c.push_waiting(one, ()),
                        false => c.push_reaching(one, None, mark(), true),
                    }
                    c.first_count_as(
                        (NAME, &BySpans),
                        band(),
                        |h: &Option<geom_core::Indeterminate>| -i32::from(h.is_none()),
                        |_, ()| Ok(Some(mark())),
                        |_, _| Ok(()),
                        |hits| RayFault::InBand(Aside(hits[0].unwrap())),
                    )
                    .map(|side| Strict::of_inside(side == Some(Sign::Positive)))
                },
                || unreachable!("the mark is kept"),
            )
            .is_ok();
            let log = bracket.finish();
            (
                side,
                log.escalations.iter().all(|k| k.source.terminal_sliver),
            )
        };
        let narrow = [false, true].map(|wait| read((20.0 * e, 40.0 * e), wait).0);
        assert_eq!(narrow, [true; 2], "the narrower box answers");
        let wide = [false, true].map(|wait| read((6.0 * e, 40.0 * e), wait));
        assert_eq!(
            wide,
            [(false, false); 2],
            "answered, final: at once, on demand"
        );
    }

    /// The walk's escalation: a sliver on one ray beside a ray set aside
    /// past a summed cluster is not terminal.
    #[test]
    fn a_ray_set_aside_past_a_summed_cluster_keeps_the_question_open() {
        use geom_core::Interval;
        struct Sliver(geom_core::Indeterminate);
        impl AttemptRefusal for Sliver {
            fn ending(&self) -> AttemptEnd {
                AttemptEnd::Undecided(self.0)
            }
        }
        let (zero, escalate) = (band().zero(), band().escalate());
        let bracket = geom_core::k_stats::Bracket::open();
        let _ = walk(
            READ,
            [true, false],
            |sliver| {
                if sliver {
                    let at = Interval::from_bounds(
                        0.6 * zero + 0.4 * escalate,
                        0.4 * zero + 0.6 * escalate,
                    );
                    let diag = decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(at),
                        band(),
                    )
                    .map_err(geom_core::Escalation::erased)
                    .unwrap_err();
                    return Err(RayFault::InBand(Sliver(diag)));
                }
                let mut c = Crossings::new();
                let one = Interval::from_bounds(1.0, 1.0);
                let gap = Interval::from_bounds(0.5 * (zero + escalate), 4.0 * escalate);
                c.push_reaching(one, None, 1, false);
                c.push_reaching(one + gap, None, -1, false);
                c.push_reaching(one + one, None, 0, true);
                c.first_count_as(
                    (geom_core::test_support::StandIn::Reading, &BySpans),
                    band(),
                    |h| *h,
                    |_, place: core::convert::Infallible| match place {},
                    |_, _| Ok(()),
                    |_| RayFault::Graze,
                )
                .map(|side| Strict::of_inside(side == Some(Sign::Positive)))
            },
            || unreachable!("the sliver is kept"),
        );
        let log = bracket.finish();
        assert_eq!(log.escalations.len(), 1);
        assert!(
            !log.escalations[0].source.terminal_sliver,
            "a narrower box orders the two crossings, and the ray answers"
        );
    }
}
