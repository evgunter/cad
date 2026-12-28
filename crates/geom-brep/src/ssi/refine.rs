//! **Refinement by certification** (C3): a fitted carrier is halved where
//! its certificate asks.
//!
//! The carrier stands on the spans its measured miss of the branch's
//! samples asks for ([`super::fit`]), a design target and not a bound.
//! Where limbs 1 and 2 refuse it, the certificate names the spans it
//! refused ([`Located`]); the carrier's spans those meet are halved, and
//! the carrier is refitted and certified again. So what limb 2 may spend
//! before it refuses ([`super::certify::SSI_HULL_WORK`]) is part of the
//! construction: a limb given more could certify an earlier fit.
//!
//! **The samples are close enough first.** Between two of them the fit is
//! no nearer the branch than the cubic through them is, and the march's
//! step, spaced by the curvature against ε (`SSI_STEP_DEVIATION`), can miss
//! that share by far. So the cubic is measured in every gap, and one it
//! misses in is halved, before the first fit ([`sampled_between`]). It is
//! across the branch that it is measured, which a certificate does not read:
//! a carrier within ε of two surfaces that cross at a small angle can stand
//! past ε from their section, and an edge cut there ends off its vertex.
//!
//! **A refused span needs evidence to be halved on.** So a
//! refused span with fewer than [`SPAN_GAPS`] gaps between samples has
//! those gaps halved with it. A new sample is the gap's midpoint settled
//! onto the locus, kept only inside the domain, so it is a candidate like
//! any marched state, and the certificate decides it. On a straight
//! stretch a march can place fewer than the [`FEWEST_SAMPLES`] a fit is
//! measured on; those it is given by the same halving, before any
//! certificate ([`fit_minimum`]).
//!
//! A midpoint that does not settle is read by the march's transversality
//! decision at the gap's chord midpoint ([`halve`]): in the band, or
//! undecided, the surfaces are near tangent there, and that is the
//! refusal; clear of it, the gap is one refinement cannot halve.
//!
//! **Limb 3 is answered on the samples the branch has.** Its tube is laid
//! over the carrier's spans, and a box over a long one can hold too much
//! of the branch to be decided ([`undecided_tube`]). It reads the chain as
//! one claim and names no span, so every span that holds two gaps is
//! halved, and no sample is added: a carrier as dense as the march is the
//! finest it is asked of. Where no span holds two, or the surfaces are
//! decided tangent, limb 3's own refusal stands.
//!
//! **So is a reader past the certificate.** What a branch is read in (its
//! boxes, its pad) is as wide as its spans are long, so a carrier the
//! limbs certify can be refused where shorter spans would be read: a
//! loop's turns, two arcs apart, a node's ray. A refusal of that kind is
//! answered as limb 3's is, with no sample added: the branches it is of are
//! asked again with every span that holds two gaps halved ([`refine_finer`]),
//! and it stands where none does. What each branch was fitted to is kept with
//! it for that ([`Finer`]). An accounting is not such a reader. The cells it
//! spends are those no tube's box holds, a box is a span's hull with the
//! tube's pad about it, and a shorter span's hull holds less: it asks for a
//! wider tube where one may be proved (`ssi::accounted_r3`), and else its
//! refusal stands.
//!
//! **A chart's accounting is given neither.** Its refusals here are beside a
//! node whose two lines cross at a small angle, where the cells between the
//! lines are no branch's, however wide its tube. On the node rows shorter
//! spans won no pose there and cost minutes. As it stands (local, one
//! machine, a wall and a level plane): at ε 1e-9 lines 9° to 45° apart are
//! listed in about 2.5 s, and nearer ones refuse the node's own reading
//! (`CriticalUnread`) in 12 to 16 s; at 1e-6 lines 0.5° to 45° apart are
//! listed, in 2.5 to 22 s.
//!
//! The rule is fixed (D9), and it stops on its own terms, which the
//! refusal then names ([`RefineStop`]): where every refused span is short
//! of samples and no gap of theirs can be halved, half of each falling in
//! the band (`MarchRead::RefineHalving`), its midpoint not settling, or
//! settling outside the domain, and where the next round would give the
//! branch more steps than its budget ([`super::SSI_MAX_STEPS`], the
//! march's own). The band stop is the termination: a gap is halved only
//! while half of it clears the band, so a branch of length `L` holds at
//! most about `2L` over the band's escalate bound in samples, and a span
//! is halved without a new sample only while it holds [`SPAN_GAPS`] gaps.
//! That bound is formal, so the step budget is the resource wall. Every
//! round that does not stop adds a sample or halves a span that holds
//! enough of them, so refinement takes at most about twice the budget in
//! rounds.
//!
//! The refusal carries the earlier rounds' refused limbs and margins
//! ([`RefusedRound`]) beside its own, so a margin that stays flat while
//! the carrier's spans double shows as the stall it is. What refinement routes
//! on is not that report but the refused residual each limb leaves it
//! ([`RefusedResidual`]): whether it stopped falling over the last two
//! rounds ([`stopped_falling`]) asks limb 3, and names the wall the step
//! budget met ([`ResidualTrend`]). Each round's time is
//! linear in the samples and the spans, and only the wall bounds the rounds
//! (`work/ssi/ssi-refinement-can-spend-hours-on-one-branch-before-the-step-wall.md`).

use crate::ssi::march::MarchRead;
use geom_core::linalg::svd::Svd;
use geom_core::{Band, Margin, MarginDiag, Point3};

use super::certify::{Limbs, Located, RefusedSpan, SsiLimb};
use super::march::{
    BranchEnd, BranchTip, MarchContext, SSI_STEP_DEVIATION, Settle, TransversalityData, Unsettled,
    decide_transversality, newton_refine, within,
};
use super::section::{BandVerdict, band_verdict};
use super::system::LocalSystem;
use super::{BranchBound, Fitted, OneArcRefusal, SsiError, fit};
use geom_core::ladder::{Answering, Climb, Rung, climb};

/// The fewest samples a branch's fit is measured on ([`fit_minimum`]).
// work-bound: unspendable — a floor every branch is brought up to, and no loop's end
pub(crate) const FEWEST_SAMPLES: usize = 4;

/// The gaps between samples a refused span is halved on without new ones
/// (D9; module docs): each half then still has two.
// work-bound: unspendable — no loop: says which spans take new samples
const SPAN_GAPS: usize = 4;

/// **What a certified carrier was fitted to, for a reader past the
/// certificate to ask it on shorter spans**: the branch's states and the
/// carrier's breaks with every span that holds two gaps between samples
/// halved. There is none where no span does: the carrier then stands on
/// the branch's samples, as fine as refinement makes one, and a refusal of
/// it stands (module docs).
#[derive(Clone, Debug)]
pub(crate) struct Finer {
    /// The states, end to end.
    states: Vec<f64>,
    /// The breaks, by how often each span between them was halved.
    placed: fit::Halvings,
}

/// A followed branch, as refinement takes it.
pub(crate) struct Marched<const N: usize> {
    /// Its states, in order; a closed branch's last is its first again.
    pub(crate) states: Vec<[f64; N]>,
    /// How it ends.
    pub(crate) end: BranchEnd,
}

/// A round's carrier, as its certificate takes it.
pub(crate) struct Candidate<'a, const N: usize> {
    /// The branch's states.
    pub(crate) states: &'a [[f64; N]],
    /// The states' points.
    pub(crate) points: &'a [Point3<f64>],
    /// The carrier fitted to them.
    pub(crate) fitted: &'a Fitted,
}

/// Where refinement stopped short of a certificate
/// ([`SsiError::RefinementExhausted`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefineStop {
    /// No gap the refusal selected could be halved.
    NothingToHalve {
        /// Gaps half of which falls in the band.
        in_band: usize,
        /// Gaps whose midpoint did not settle onto the locus, where the
        /// surfaces cross clear of the band.
        unsettled: usize,
        /// Gaps whose midpoint settled outside the domain, or onto an
        /// end.
        off_domain: usize,
    },
    /// The next round would have given the branch more steps, the gaps
    /// between its samples, than the step budget the march spends
    /// ([`super::SSI_MAX_STEPS`]): a resource wall, not a verdict on
    /// the carrier.
    StepBudget {
        /// The budget.
        budget: usize,
        /// What the refused residual did over the last two rounds, which
        /// names the wall the budget met.
        trend: ResidualTrend,
    },
}

/// What the refused residual did over refinement's last two rounds
/// ([`RefineStop::StepBudget`]), as the driver decided it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidualTrend {
    /// It stopped falling: both rounds undecided in the band, or both
    /// past it with the later bound no smaller.
    Stalled,
    /// It fell, or no earlier round shows it did not: the branch's size.
    Falling,
}

/// One refinement round's refusal, as the certificate reported it. The
/// certificate stops at the first limb that refuses, so a round names
/// that limb alone, and a later round can name another. A round limb 3
/// refused is not recorded: it leaves no residual to follow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefusedRound {
    /// The samples of the branch the refused carrier was fitted to.
    pub samples: usize,
    /// The spans the refused carrier stood on.
    pub spans: usize,
    /// The limb that refused.
    pub limb: SsiLimb,
    /// What it read.
    pub margin: RoundMargin,
}

/// What the classifier saw of a refusing limb in one round, for the
/// refusal's report only ([`MarginDiag`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RoundMargin {
    /// Past the band: a miss measured by limb 1 at the first sample that
    /// refused or by limb 2 at a break, or limb 2's bound over the whole
    /// carrier, which shows none.
    Over(MarginDiag),
    /// Undecided: inside the band.
    InBand(MarginDiag),
}

/// **The refused residual**: what a refusing limb leaves refinement to
/// drive down, read off the limb's own enclosure where it refused. It
/// drives refinement ([`stopped_falling`]) and is reported nowhere; a
/// round's report is its [`RoundMargin`], which takes its arm from here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RefusedResidual {
    /// Past the band: the upper end of the limb's residual enclosure, in
    /// metres — limb 2's bound over the whole carrier, or limb 1's foot
    /// distance at the first sample that refused.
    Over(f64),
    /// A definite refusal on a measured miss — limb 1's at a sample, or
    /// limb 2's value at a break of its composite: the LOWER end of the
    /// distance's enclosure, in metres, a floor under the bound rather
    /// than an upper end, so it is compared only with another floor.
    Floor(f64),
    /// Undecided: the residual lies in the band.
    InBand,
}

/// Whether the refused residual stopped falling over two consecutive
/// rounds: both in the band, or both past it of one kind with the later
/// no smaller. A round whose residual changed kind has not shown it. It
/// decides when refinement asks limb 3 of the carrier, and the step
/// budget's [`ResidualTrend`].
pub(crate) fn stopped_falling(
    before: Option<RefusedResidual>,
    last: Option<RefusedResidual>,
) -> bool {
    match (before, last) {
        (Some(RefusedResidual::InBand), Some(RefusedResidual::InBand)) => true,
        (Some(RefusedResidual::Over(a)), Some(RefusedResidual::Over(b)))
        | (Some(RefusedResidual::Floor(a)), Some(RefusedResidual::Floor(b))) => b >= a,
        _ => false,
    }
}

/// Fit and certify the branch `marched`, refining it where the
/// certificate refuses (module docs) until it certifies.
///
/// # Errors
///
/// [`fit_minimum`]'s refusals, the sized one bounded by `bounded_by`;
/// `SsiError::PolylineNotOneArc` where a refined midpoint shows its
/// gap does not hold one arc; a refusal the certificate does not locate
/// (limb 3 where no span is left to halve, a foot point, a limb whose
/// margin is no number, the fit), as it is; and a located one that
/// refinement cannot answer as [`SsiError::RefinementExhausted`], naming
/// where it stopped, on how many samples, and every round's refusal.
pub(crate) fn refine_by_certificate<const M: usize, const N: usize, S, C>(
    sys: &S,
    marched: Marched<N>,
    ctx: &MarchContext<N>,
    band: Band,
    certify: impl FnMut(Candidate<'_, N>, Limbs) -> Result<C, Located>,
) -> Result<(C, Option<Finer>), SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let Marched { states, end } = marched;
    let states = fit_minimum(sys, states, ctx, band)?;
    let states = sampled_between(sys, states, end, ctx, band)?;
    refine_from(
        sys,
        (Marched { states, end }, fit::first_breaks(end)),
        ctx,
        band,
        certify,
    )
}

/// **A certified carrier on shorter spans**: the branch `finer` was kept
/// of, which ends as `end`, fitted on its halved breaks and certified as
/// [`refine_by_certificate`] certifies one.
///
/// # Errors
///
/// As [`refine_by_certificate`], but for its minimum.
pub(crate) fn refine_finer<const M: usize, const N: usize, S, C>(
    sys: &S,
    (finer, end): (&Finer, BranchEnd),
    ctx: &MarchContext<N>,
    band: Band,
    certify: impl FnMut(Candidate<'_, N>, Limbs) -> Result<C, Located>,
) -> Result<(C, Option<Finer>), SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let (states, _) = finer.states.as_chunks::<N>();
    let marched = Marched {
        states: states.to_vec(),
        end,
    };
    refine_from(sys, (marched, finer.placed.breaks()), ctx, band, certify)
}

/// [`refine_by_certificate`] from the breaks given.
fn refine_from<const M: usize, const N: usize, S, C>(
    sys: &S,
    (marched, mut breaks): (Marched<N>, Vec<f64>),
    ctx: &MarchContext<N>,
    band: Band,
    mut certify: impl FnMut(Candidate<'_, N>, Limbs) -> Result<C, Located>,
) -> Result<(C, Option<Finer>), SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let Marched { mut states, end } = marched;
    let mut earlier: Vec<RefusedRound> = Vec::new();
    let mut before: Option<RefusedResidual> = None;
    let mut tube_asked = false;
    loop {
        let followed = fit::Followed::of(sys, &states, end)?;
        // question-mark: not-a-search — a spline that does not form on these breaks forms on no
        //   finer ones.
        let (fitted, placed) = followed.place(breaks, band.zero())?;
        let points = followed.points();
        let mut certify = |limbs| {
            let candidate = Candidate {
                states: &states,
                points: &points,
                fitted: &fitted,
            };
            certify(candidate, limbs)
        };
        let (error, at) = match certify(Limbs::All) {
            Ok(certified) => {
                let finer = halved_on_samples(&followed, &placed).map(|breaks| Finer {
                    states: states.as_flattened().to_vec(),
                    placed: fit::Halvings::of(&breaks),
                });
                return Ok((certified, finer));
            }
            Err(Located {
                error,
                at: Some(at),
            }) => (error, at),
            Err(Located { error, at: None }) => {
                match halved_on_samples(&followed, &placed).filter(|_| undecided_tube(&error)) {
                    Some(halved) => {
                        breaks = halved;
                        before = None;
                        continue;
                    }
                    None => return Err(error),
                }
            }
        };
        let stalled = stopped_falling(before, Some(at.refusal.residual));
        // A refused residual that stopped falling may be a carrier across
        // two arcs, which no halving answers: limb 3 is asked once. Where
        // what stalled is the image's hold to its rectangle, the stall is
        // an escape no halving moves, and the hold's refusal names it. (A
        // refusal located on the carrier is no answer of limb 3's: the
        // wall's image refusing the carrier off the wall again, which
        // the halving below goes on answering.)
        if !tube_asked && stalled {
            tube_asked = true;
            if let Err(Located {
                error: tube,
                at: located,
            }) = certify(Limbs::Tube)
            {
                if at.refusal.rectangle {
                    return Err(error);
                }
                if located.is_none() {
                    match halved_on_samples(&followed, &placed).filter(|_| undecided_tube(&tube)) {
                        // Asked again once the residual stalls on the
                        // finer carrier.
                        Some(halved) => {
                            tube_asked = false;
                            breaks = halved;
                            before = None;
                            continue;
                        }
                        None => return Err(tube),
                    }
                }
            }
        }
        // question-mark: not-a-search — each round's read is the next one's premise.
        let round = halve_spans(sys, (&states, &followed), &placed, &at.spans, (ctx, band))?;
        let (
            Halved {
                finer,
                in_band,
                unsettled,
                off_domain,
            },
            halved,
        ) = round;
        let stop = if finer.len() == states.len() && halved.len() == placed.len() {
            Some(RefineStop::NothingToHalve {
                in_band,
                unsettled,
                off_domain,
            })
        } else if finer.len() - 1 > ctx.max_steps {
            Some(RefineStop::StepBudget {
                budget: ctx.max_steps,
                trend: if stalled {
                    ResidualTrend::Stalled
                } else {
                    ResidualTrend::Falling
                },
            })
        } else {
            None
        };
        if let Some(stop) = stop {
            return Err(SsiError::RefinementExhausted {
                stop,
                samples: states.len(),
                spans: placed.len() - 1,
                refusal: Box::new(error),
                earlier,
            });
        }
        earlier.push(RefusedRound {
            samples: states.len(),
            spans: placed.len() - 1,
            limb: at.refusal.limb,
            margin: at.refusal.round(),
        });
        before = Some(at.refusal.residual);
        states = finer;
        breaks = halved;
    }
}

/// Whether `error` is limb 3's refusal of a tube it did not decide, which
/// one laid over shorter spans may: a clearance in the band or straddling
/// it, a chain not proved one arc, or one that measured nothing. A tube
/// whose crossing is decided zero is the surfaces' own
/// ([`SsiError::TubeStraddles`]), and a chain that joins two arcs along a
/// side does so over spans of any length ([`OneArcRefusal::JoinsArms`]).
fn undecided_tube(error: &SsiError) -> bool {
    matches!(
        error,
        SsiError::CertificateEscalated {
            limb: SsiLimb::Tube,
            ..
        } | SsiError::TubeProbeSilent { .. }
    ) || matches!(
        error,
        SsiError::TubeNotOneArc { cause, .. } if *cause != OneArcRefusal::JoinsArms
    )
}

/// `breaks` with every span that holds two gaps or more between samples
/// halved, `None` where none does.
fn halved_on_samples(followed: &fit::Followed, breaks: &[f64]) -> Option<Vec<f64>> {
    let finer = followed.halved(breaks, |i| {
        followed.gaps(breaks[i], breaks[i + 1]).len() >= 2
    });
    (finer.len() > breaks.len()).then_some(finer)
}

/// A branch's samples after a round ([`halve_spans`]), and what
/// each selected gap's midpoint did.
struct Halved<const N: usize> {
    finer: Vec<[f64; N]>,
    in_band: usize,
    unsettled: usize,
    off_domain: usize,
}

/// **The spans between `breaks` that `refused` meets, halved**,
/// and with them the gaps between samples of a span that holds fewer than
/// [`SPAN_GAPS`]. Such a span is halved only where a new sample stands in
/// it: one with none would be fitted to what refused it. Of the spans that
/// lie inside one gap that is the one, or the two, its sample falls in, and
/// a round adds no more spans than it adds samples, twice over. A
/// refusal at one parameter meets the spans it stands on the end of.
///
/// # Errors
///
/// The transversality decision's refusal where a selected midpoint does
/// not settle and the surfaces are near tangent there.
fn halve_spans<const M: usize, const N: usize, S>(
    sys: &S,
    (states, followed): (&[[f64; N]], &fit::Followed),
    breaks: &[f64],
    refused: &[RefusedSpan],
    (ctx, band): (&MarchContext<N>, Band),
) -> Result<(Halved<N>, Vec<f64>), SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let meets = |lo: f64, hi: f64| {
        refused
            .iter()
            .any(|r| (r.lo < hi && lo < r.hi) || (r.lo == r.hi && lo <= r.lo && r.lo <= hi))
    };
    // Each refused span's gaps, where it is short of them.
    let short: Vec<Option<core::ops::Range<usize>>> = breaks
        .windows(2)
        .map(|span| {
            meets(span[0], span[1]).then(|| {
                let gaps = followed.gaps(span[0], span[1]);
                if gaps.len() < SPAN_GAPS { gaps } else { 0..0 }
            })
        })
        .collect();
    let mut wanted = vec![false; states.len()];
    for gap in short.iter().flatten().cloned().flatten() {
        wanted[gap] = true;
    }
    let (mut in_band, mut unsettled, mut off_domain) = (0usize, 0usize, 0usize);
    // The new samples' parameters, each gap's split as its sample splits
    // the chord.
    let mut placed: Vec<f64> = Vec::new();
    let mut finer = Vec::with_capacity(2 * states.len());
    for (i, pair) in states.windows(2).enumerate() {
        finer.push(pair[0]);
        if !wanted[i] {
            continue;
        }
        match halve(sys, &pair[0], &pair[1], ctx, band) {
            Halving::Settled(mid) => {
                let at = [&pair[0], &mid, &pair[1]].map(|s| sys.point(s));
                let (before, after) = (at[0].distance(at[1]), at[1].distance(at[2]));
                let (lo, hi) = followed.gap(i);
                placed.push(lo + (hi - lo) * (before / (before + after)));
                finer.push(mid);
            }
            Halving::InBand(_) => in_band += 1,
            Halving::Unsettled(_) => unsettled += 1,
            Halving::OffDomain => off_domain += 1,
            Halving::Tangent(tangent) => return Err(tangent),
        }
    }
    finer.extend(states.last().copied());
    let breaks = followed.halved(breaks, |i| {
        let stands_in = |t: &f64| breaks[i] <= *t && *t <= breaks[i + 1];
        short[i]
            .clone()
            .is_some_and(|gaps| gaps.is_empty() || placed.iter().any(stands_in))
    });
    let round = Halved {
        finer,
        in_band,
        unsettled,
        off_domain,
    };
    Ok((round, breaks))
}

/// **The fit's minimum** (C3): `states` given [`FEWEST_SAMPLES`]
/// samples where it has fewer. Each round halves the
/// longest gap whose midpoint settles ([`halve`]), so a branch reaches
/// the minimum exactly.
///
/// # Errors
///
/// The transversality decision's refusal at a gap's chord midpoint where
/// the midpoint does not settle and the surfaces are near tangent there.
/// Where nothing halves: [`SsiError::ShortBranchUncertified`] in the
/// polyline's length where every gap's half falls in the band, bounded
/// by the lane ([`BranchBound::of_lane`]). Otherwise, on the ℝ³ lane,
/// [`SsiError::RefinementExhausted`] stopped with nothing to halve, the
/// slab's limit as its refusal ([`SsiError::TraceUnresolved`]); on a
/// chart lane, [`SsiError::MarchShortOfFit`], counting what each gap's
/// midpoint did.
pub(crate) fn fit_minimum<const M: usize, const N: usize, S>(
    sys: &S,
    mut states: Vec<[f64; N]>,
    ctx: &MarchContext<N>,
    band: Band,
) -> Result<Vec<[f64; N]>, SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let chord =
        |states: &[[f64; N]], i: usize| (sys.point(&states[i + 1]) - sys.point(&states[i])).norm();
    'round: while states.len() < FEWEST_SAMPLES {
        let mut gaps: Vec<usize> = (0..states.len().saturating_sub(1)).collect();
        gaps.sort_by(|&i, &j| {
            chord(&states, j)
                .total_cmp(&chord(&states, i))
                .then(i.cmp(&j))
        });
        // The round is a ladder over the gaps, longest first: the first
        // whose midpoint settles is where the sample goes, and a near
        // tangency refuses the fit. The refusal where none settles is a
        // census of every gap, so each is counted beside the ladder.
        let (mut halves_in_band, mut unsettled, mut off_domain) = (0usize, 0usize, 0usize);
        let mut reading: Option<Box<BandVerdict>> = None;
        let round = climb(Answering::First, &gaps, |&i| {
            match halve(sys, &states[i], &states[i + 1], ctx, band) {
                Halving::Settled(mid) => Rung::Answers(Ok((i, mid))),
                Halving::Tangent(tangent) => Rung::Aborts(Err(tangent)),
                Halving::InBand(verdict) => {
                    halves_in_band += 1;
                    read_gap(&mut reading, &verdict);
                    Rung::InBand(verdict)
                }
                Halving::Unsettled(stopped) => {
                    unsettled += 1;
                    read_gap(&mut reading, &stopped.verdict);
                    Rung::Passes
                }
                Halving::OffDomain => {
                    off_domain += 1;
                    Rung::Passes
                }
            }
        });
        let in_band = match round {
            Climb::Answered {
                answer: Ok((i, mid)),
                ..
            } => {
                states.insert(i + 1, mid);
                continue 'round;
            }
            Climb::Answered {
                answer: Err(tangent),
                ..
            } => return Err(tangent),
            Climb::Undecided(verdict) => Some(verdict),
            Climb::Passed => None,
        };
        // Every gap's half in the band: the branch is short.
        if let (Some(verdict), 0, 0) = (in_band, unsettled, off_domain) {
            return Err(SsiError::ShortBranchUncertified {
                length: gaps.iter().map(|&i| chord(&states, i)).sum(),
                limb: None,
                verdict,
                bounded_by: BranchBound::of_lane::<N>(),
            });
        }
        return Err(match BranchBound::of_lane::<N>() {
            BranchBound::Slab => SsiError::RefinementExhausted {
                stop: RefineStop::NothingToHalve {
                    in_band: halves_in_band,
                    unsettled,
                    off_domain,
                },
                samples: states.len(),
                spans: 0,
                refusal: Box::new(SsiError::TraceUnresolved {
                    samples: states.len(),
                    step: gaps.first().map_or(0.0, |&i| chord(&states, i)),
                }),
                earlier: Vec::new(),
            },
            BranchBound::Wall => SsiError::MarchShortOfFit {
                samples: states.len(),
                in_band: halves_in_band,
                unsettled,
                off_domain,
                reading,
            },
        });
    }
    Ok(states)
}

/// A gap between two samples, as [`sampled_between`] reads it.
#[derive(Clone)]
struct Gap<const N: usize> {
    /// Its midpoint settled onto the branch ([`halve`]): `None` until it is
    /// asked, then `Some(None)` where it does not settle.
    mid: Option<Option<[f64; N]>>,
    /// The least miss of the gaps it was halved from.
    least: f64,
    /// Whether the last halving did not lessen that by half.
    idle: bool,
}

/// **Samples close enough for the cubic through them to follow the
/// branch between them**: `states`, with every gap halved in whose middle
/// the cubic stands off the branch by more than [`SSI_STEP_DEVIATION`] of
/// ε. The march spaces its steps for that share by the curvature, taking
/// the fourth derivative for its cube, and where the curvature swings a
/// step is too long by far: what the cubic misses there the fit misses
/// too, and no miss read at a sample shows it. So it is measured.
///
/// Every gap is read in each round, a halving beside it having moved the
/// cubic in it, at the midpoint it would be halved at, which is settled
/// once. A half is halved in turn while its miss is past ε or falls to half
/// the least of the gaps it was halved from, which a cubic's does
/// sixteenfold and the samples' own rounding does not. One halving that does
/// not is let pass: where the branch bends unevenly the miss changes sign
/// inside a gap, and its middle can read none of it. Where the midpoint does
/// not settle, or the budget of steps would be passed, the samples stand as
/// they are and the certificate judges them. The gaps a branch leaves a node
/// by are left ([`graded_out`]): the fit's grading lays its own spans there
/// (`super::ends::node_grades`).
///
/// # Errors
///
/// [`SsiError::Fit`] for samples no arc length orders.
fn sampled_between<const M: usize, const N: usize, S>(
    sys: &S,
    mut states: Vec<[f64; N]>,
    end: BranchEnd,
    ctx: &MarchContext<N>,
    band: Band,
) -> Result<Vec<[f64; N]>, SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let mut gaps = vec![
        Gap {
            mid: None,
            least: f64::INFINITY,
            idle: false,
        };
        states.len() - 1
    ];
    if let BranchEnd::Node { from, to } = end {
        let mut chords: Vec<f64> = (states.windows(2))
            .map(|pair| sys.point(&pair[0]).distance(sys.point(&pair[1])))
            .collect();
        for tip in [from, to] {
            let left = graded_out(&chords, tip);
            gaps[..left].fill(Gap {
                mid: Some(None),
                least: f64::INFINITY,
                idle: false,
            });
            gaps.reverse();
            chords.reverse();
        }
    }
    loop {
        let followed = fit::Followed::of(sys, &states, end)?;
        let mut finer = Vec::with_capacity(2 * states.len());
        let mut next = Vec::with_capacity(2 * gaps.len());
        for (i, (pair, mut gap)) in states.windows(2).zip(gaps).enumerate() {
            finer.push(pair[0]);
            let mid =
                *(gap.mid).get_or_insert_with(|| match halve(sys, &pair[0], &pair[1], ctx, band) {
                    Halving::Settled(mid) => Some(mid),
                    _ => None,
                });
            let halved = mid.and_then(|mid| {
                let off = followed.off_in_gap(i, sys.point(&mid));
                let falls = off <= 0.5 * gap.least;
                let halve = off > SSI_STEP_DEVIATION * band.zero()
                    && (falls || !gap.idle || off > band.zero());
                halve.then_some((mid, off, falls))
            });
            if let Some((mid, off, falls)) = halved {
                finer.push(mid);
                let half = Gap {
                    mid: None,
                    least: gap.least.min(off),
                    idle: !falls,
                };
                next.extend([half.clone(), half]);
            } else {
                next.push(gap);
            }
        }
        finer.extend(states.last().copied());
        if finer.len() == states.len() || finer.len() - 1 > ctx.max_steps {
            return Ok(states);
        }
        (states, gaps) = (finer, next);
    }
}

/// How many of the gaps from `tip` on, as long as `chords`, are the march's
/// steps out of a node: none where `tip` is no node, else the first while one
/// among the next four is as long, and those after it while one among the next
/// four is four times as long or more. The march doubles its step out of a
/// node, so such a step is a quarter or less of one it went on to take, and a
/// cubic's miss goes as its fourth power. The first is a step onto the ray,
/// and as long as the longest where the branch is a short loop. Nor could a
/// miss be read in a short one. Beside a node the surfaces' sine falls to
/// nothing, and a state settled on both stands off the branch by its rounding
/// over the sine: taken for the cubic's miss, that turns the carrier's end off
/// the ray it leaves the node along.
fn graded_out(chords: &[f64], tip: BranchTip) -> usize {
    if !matches!(tip, BranchTip::Node(_)) {
        return 0;
    }
    let grows = |i: &usize| {
        let by = if *i == 0 { 1.0 } else { 4.0 };
        (chords.iter().skip(i + 1).take(4)).any(|on| *on >= by * chords[*i])
    };
    (0..chords.len()).take_while(grows).count()
}

/// A gap's reading kept for [`SsiError::MarchShortOfFit`]: the first
/// undecided one, else the first read.
fn read_gap(kept: &mut Option<Box<BandVerdict>>, read: &BandVerdict) {
    let undecided = |v: &BandVerdict| matches!(v, BandVerdict::Undecided(_));
    if kept
        .as_deref()
        .is_none_or(|k| !undecided(k) && undecided(read))
    {
        *kept = Some(Box::new(read.clone()));
    }
}

/// What halving one gap gave.
enum Halving<const N: usize> {
    /// The midpoint, settled onto the locus inside the domain.
    Settled([f64; N]),
    /// Half the gap's chord does not clear the band: the verdict on it.
    InBand(BandVerdict),
    /// The midpoint did not settle, the surfaces crossing clear of the
    /// band at the gap's chord midpoint: the value its settle stopped at.
    Unsettled(Unsettled),
    /// The midpoint did not settle, and the transversality decision at
    /// at the gap's chord midpoint refused: the surfaces are near tangent
    /// there.
    Tangent(SsiError),
    /// The midpoint settled outside the domain, or onto an end.
    OffDomain,
}

/// The midpoint of the gap from `a` to `b`, settled onto the locus,
/// where half the gap's chord clears the band.
///
/// Where it does not settle, the march's transversality decision
/// (`MarchRead::Transversality`) is read at the gap's chord midpoint, the state
/// Newton started from. Newton's last iterate is not read: where it
/// stops is wherever its fixed iterations ran out, off the chart or far
/// from the gap, where the decision's lever arm is not the gap's. A
/// midpoint between two branches in the band of each other lies where
/// the surfaces' normals align, and that is the refusal; clear of the
/// band, the gap is one Newton could not settle.
fn halve<const M: usize, const N: usize, S>(
    sys: &S,
    a: &[f64; N],
    b: &[f64; N],
    ctx: &MarchContext<N>,
    band: Band,
) -> Halving<N>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let half = 0.5 * (sys.point(b) - sys.point(a)).norm();
    if let Some(verdict) = band_verdict(MarchRead::RefineHalving, Margin::of(half), band) {
        return Halving::InBand(verdict);
    }
    let mid: [f64; N] = core::array::from_fn(|i| geom::mid_param(a[i], b[i]));
    match newton_refine(sys, mid, ctx.tol) {
        Ok(Settle { state, .. }) if within(&state, &ctx.domain) && state != *a && state != *b => {
            Halving::Settled(state)
        }
        Ok(_) => Halving::OffDomain,
        Err(stopped) => {
            let sigma = Svd::<M, N>::new(sys.jacobian(&mid)).sigma_min();
            match decide_transversality(sys, &mid, sigma, ctx.extent, band) {
                Ok(()) => Halving::Unsettled(stopped),
                Err(tangent) => Halving::Tangent(tangent),
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom_core::{Band, MarginDiag};

    use super::{
        BranchBound, BranchEnd, Candidate, Limbs, Located, Marched, RefineStop, RefusedResidual,
        RefusedRound, ResidualTrend, RoundMargin, SsiError, SsiLimb, refine_by_certificate,
        refine_finer, stopped_falling,
    };
    use crate::recourse::{Classified, Refused};
    use crate::ssi::SSI_MAX_STEPS;
    use crate::ssi::certify::{LimbRefusal, OneArcRefusal, RefusedSpan, Spans};
    use crate::ssi::march::MarchContext;
    use crate::ssi::march::tests::{FixedSpeedR3, unit_ctx};
    use crate::ssi::march::{NormalPair, TransversalityData};
    use crate::ssi::system::LocalSystem;
    use geom_core::{Point3, Vec3};

    /// The x coordinates of states on the `x` axis.
    fn xs(states: &[[f64; 3]]) -> Vec<f64> {
        states.iter().map(|s| s[0]).collect()
    }

    /// The chord parameter of `x` on the `x` axis from −0.8 to 0.8.
    fn t(x: f64) -> f64 {
        (x + 0.8) / 1.6
    }

    /// The hull limb's refusal of `[lo, hi]` in `x`, reading `value`, as
    /// the stand-ins below raise it.
    fn refusal(lo: f64, hi: f64, value: f64) -> Located {
        Located {
            error: SsiError::CertificateLimb {
                limb: SsiLimb::HullSupChart,
                margin: MarginDiag::value(value),
            },
            at: Some(Box::new(Spans {
                refusal: LimbRefusal {
                    limb: SsiLimb::HullSupChart,
                    margin: MarginDiag::value(value),
                    residual: RefusedResidual::Over(value),
                    rectangle: false,
                },
                spans: vec![RefusedSpan {
                    lo: t(lo),
                    hi: t(hi),
                }],
            })),
        }
    }

    /// The `x` coordinates of the ends of a candidate's spans, on the `x`
    /// axis from −0.8 to 0.8.
    fn ends(candidate: &Candidate<'_, 3>) -> Vec<f64> {
        candidate
            .fitted
            .net
            .knot_values()
            .breakpoints()
            .map(|t| 1.6 * t - 0.8)
            .collect()
    }

    /// A certificate stand-in over the `x` axis from −0.8 to 0.8: it
    /// refuses `[lo, hi]` in `x` while any span meeting it is longer than
    /// `longest`, reading the longest such span, and otherwise passes the
    /// spans' ends and the samples through.
    fn refusing(
        lo: f64,
        hi: f64,
        longest: f64,
    ) -> impl FnMut(&Candidate<'_, 3>) -> Result<(Vec<f64>, Vec<f64>), Located> {
        move |candidate| {
            let ends = ends(candidate);
            let widest = ends
                .windows(2)
                .filter(|g| g[1] >= lo && g[0] <= hi)
                .map(|g| g[1] - g[0])
                .fold(0.0, f64::max);
            if widest > longest {
                Err(refusal(lo, hi, widest))
            } else {
                Ok((ends, xs(candidate.states)))
            }
        }
    }

    /// An open branch through `states`, fitted as the kernel fits one that
    /// is not cut, whose end spans are as long as any other.
    fn marched(states: Vec<[f64; 3]>) -> Marched<3> {
        let bottom = crate::ssi::ChartSide {
            fixed: crate::ssi::ChartAxis::V,
            end: crate::ssi::ChartEnd::Low,
        };
        let rim = |t| crate::ssi::BoundaryPoint {
            chart: crate::ssi::BoundaryChart::First,
            side: bottom,
            t,
        };
        Marched {
            states,
            end: BranchEnd::Rim {
                from: rim(0.0),
                to: rim(1.0),
            },
        }
    }

    /// Five states 0.4 apart along the `x` axis.
    fn axis_states() -> Marched<3> {
        marched([-0.8, -0.4, 0.0, 0.4, 0.8].map(|x| [x, 0.0, 0.0]).to_vec())
    }

    /// The unit context with the kernel's step budget.
    fn kernel_ctx(band: Band) -> MarchContext<3> {
        MarchContext {
            max_steps: SSI_MAX_STEPS,
            ..unit_ctx(band)
        }
    }

    /// **Refinement halves the spans the certificate refused, and no
    /// others**, and gives a span its gaps' midpoints where it is short of
    /// samples. The stand-in refuses `|x| ≤ 0.05` until the spans meeting
    /// it are at most 0.1 long. The straight line is one span over four
    /// gaps, halved as it is; each half then holds two gaps, so from there
    /// on the two spans about 0 are halved with their gaps, and the spans
    /// they leave behind keep theirs.
    #[test]
    fn refinement_halves_the_refused_spans_alone() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = kernel_ctx(band);
        let mut seen = Vec::new();
        let mut certify = refusing(-0.05, 0.05, 0.1 + 1e-12);
        let ((ends, samples), _) =
            refine_by_certificate(&sys, axis_states(), &ctx, band, |c, limbs| {
                if limbs == Limbs::Tube {
                    return Ok((Vec::new(), Vec::new()));
                }
                seen.push((ends(&c).len() - 1, c.states.len()));
                certify(&c)
            })
            .unwrap();
        let close = |got: &[f64], want: &[f64]| {
            got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12)
        };
        let want = [-0.8, -0.4, -0.2, -0.1, 0.0, 0.1, 0.2, 0.4, 0.8];
        assert!(close(&ends, &want), "the refused spans alone: {ends:?}");
        let want = [
            -0.8, -0.6, -0.4, -0.3, -0.2, -0.15, -0.1, -0.05, 0.0, 0.05, 0.1, 0.15, 0.2, 0.3, 0.4,
            0.6, 0.8,
        ];
        assert!(close(&samples, &want), "their gaps' midpoints: {samples:?}");
        assert_eq!(seen, [(1, 5), (2, 5), (4, 9), (6, 13), (8, 17)]);
    }

    /// **A gap too long for the cubic is halved until the cubic follows the
    /// branch in it, and gaps far from it are left.** A circle of radius 0.8
    /// is sampled every 0.025 rad, which the march's step rung allows at ε
    /// 1e-6, but for one gap of 0.4 rad, whose cubic misses by 6e-6.
    #[test]
    fn a_gap_the_cubic_misses_the_branch_in_is_halved_before_the_fit() {
        let band = Band::new(1.0e-6, 1.0e-5).unwrap();
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let ball = geom::Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
        };
        let level = geom::Surface::Plane { frame };
        let sys = crate::ssi::system::ImplicitPairR3 {
            a: &ball,
            b: &level,
        };
        let ctx = kernel_ctx(band);
        let at = |i: u32| 0.025 * f64::from(i);
        let angles: Vec<f64> = (0..=40).chain(56..=96).map(at).collect();
        let states: Vec<[f64; 3]> = (angles.iter())
            .map(|a| [0.8 * a.cos(), 0.8 * a.sin(), 0.0])
            .collect();
        let end = BranchEnd::Cut;
        let worst = |states: &[[f64; 3]]| {
            let followed = super::fit::Followed::of(&sys, states, end).unwrap();
            let miss = |(i, w): (usize, &[[f64; 3]])| {
                let mid = 0.5 * (w[0][1].atan2(w[0][0]) + w[1][1].atan2(w[1][0]));
                followed.off_in_gap(i, Point3::new(0.8 * mid.cos(), 0.8 * mid.sin(), 0.0))
            };
            states.windows(2).enumerate().map(miss).fold(0.0, f64::max)
        };
        let before = worst(&states);
        assert!(before > 5.0e-6, "the long gap is missed: {before:e}");
        let close = super::sampled_between(&sys, states.clone(), end, &ctx, band).unwrap();
        let after = worst(&close);
        let share = crate::ssi::march::SSI_STEP_DEVIATION * band.zero();
        assert!(after <= share, "{after:e} against {share:e}");
        assert_eq!(close[..20], states[..20]);
        assert_eq!(close[close.len() - 20..], states[states.len() - 20..]);
    }

    /// **An undecided tube halves every span that holds two gaps, on the
    /// samples there are**: a straight line of five samples starts on one
    /// span, and a limb 3 that asks for spans of at most 0.4 gets them with
    /// no sample added. One that nothing answers is asked down to a span a
    /// gap, and its refusal is then returned as it is. One whose crossing
    /// is decided zero is returned at once.
    #[test]
    fn an_undecided_tube_halves_the_spans_on_their_samples() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = kernel_ctx(band);
        let run = |longest: f64, tube: fn() -> SsiError| {
            let mut seen = Vec::new();
            let got = refine_by_certificate(&sys, axis_states(), &ctx, band, |c, _| {
                let ends = ends(&c);
                seen.push((ends.len() - 1, c.states.len()));
                let widest = ends.windows(2).map(|g| g[1] - g[0]).fold(0.0, f64::max);
                if widest > longest {
                    Err(Located::from(tube()))
                } else {
                    Ok(())
                }
            });
            (got, seen)
        };
        let undecided = || SsiError::TubeNotOneArc {
            rungs: 1,
            cause: OneArcRefusal::Unlinked,
        };
        let (got, seen) = run(0.4 + 1e-12, undecided);
        assert!(got.is_ok(), "{got:?}");
        assert_eq!(seen, [(1, 5), (2, 5), (4, 5)]);
        let (got, seen) = run(0.0, undecided);
        assert!(
            matches!(got, Err(SsiError::TubeNotOneArc { .. })),
            "{got:?}"
        );
        assert_eq!(seen, [(1, 5), (2, 5), (4, 5)]);
        let decided = || SsiError::TubeStraddles {
            verdict: Refused::Zero(Classified {
                margin: MarginDiag::value(0.0),
                band: Band::new(1.0e-9, 1.0e-8).unwrap(),
                predicate: crate::SectionLimbRead::TubeTransversality.erased(),
            }),
            boxes: 1,
            stop: None,
        };
        let (got, seen) = run(0.0, decided);
        assert!(
            matches!(got, Err(SsiError::TubeStraddles { .. })),
            "{got:?}"
        );
        assert_eq!(seen, [(1, 5)]);
    }

    /// **A carrier that certified is asked finer until its samples are
    /// spent** ([`refine_finer`]): five samples on one span, every fit
    /// certified, give two spans when asked again and four after that, no
    /// sample added, and then nothing finer to ask, with each finer carrier
    /// through the same states.
    ///
    /// Red against: the carrier's breaks kept unhalved, a halving offered
    /// where every span holds one gap, and the states kept of another
    /// round.
    #[test]
    fn a_certified_carrier_is_asked_finer_until_its_samples_are_spent() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = kernel_ctx(band);
        let states = |c: &Candidate<'_, 3>| -> Vec<f64> { c.states.iter().map(|s| s[0]).collect() };
        let take = |c: Candidate<'_, 3>, _| Ok((ends(&c).len() - 1, states(&c)));
        let marched = axis_states();
        let end = marched.end;
        let ((spans, first), mut finer) =
            refine_by_certificate(&sys, marched, &ctx, band, take).unwrap();
        let mut seen = vec![spans];
        while let Some(kept) = finer {
            let ((spans, through), next) =
                refine_finer(&sys, (&kept, end), &ctx, band, take).unwrap();
            assert_eq!(through, first, "the branch's own samples");
            seen.push(spans);
            finer = next;
        }
        assert_eq!((first.len(), seen), (5, vec![1, 2, 4]));
    }

    /// **Refinement stops at the band, carrying every round's refusal**:
    /// a refusal at `x = 0` that no density answers is halved until half
    /// a gap would fall in the band, and stops naming the band, with one
    /// round recorded per refused carrier, each on the samples it had and
    /// the margin it read, and the certificate's own refusal standing.
    #[test]
    fn refinement_stops_at_the_band_with_its_history() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = kernel_ctx(band);
        let mut finest = f64::INFINITY;
        let mut seen = Vec::new();
        let mut certify = refusing(0.0, 0.0, 0.0);
        let r = refine_by_certificate(&sys, axis_states(), &ctx, band, |c, limbs| {
            if limbs == Limbs::Tube {
                return Ok((Vec::new(), Vec::new()));
            }
            for g in c.states.windows(2) {
                finest = finest.min(g[1][0] - g[0][0]);
            }
            let verdict = certify(&c);
            if let Err(Located {
                error: SsiError::CertificateLimb { margin, .. },
                ..
            }) = &verdict
            {
                seen.push((c.states.len(), ends(&c).len() - 1, *margin));
            }
            verdict
        });
        match r {
            Err(SsiError::RefinementExhausted {
                stop:
                    RefineStop::NothingToHalve {
                        in_band,
                        unsettled,
                        off_domain,
                    },
                refusal,
                samples,
                spans,
                earlier,
            }) => {
                assert!(
                    in_band > 0 && unsettled == 0 && off_domain == 0,
                    "{in_band} in band, {unsettled}"
                );
                assert!(
                    matches!(
                        *refusal,
                        SsiError::CertificateLimb {
                            limb: SsiLimb::HullSupChart,
                            ..
                        }
                    ),
                    "the stand-in's refusal stands: {refusal:?}"
                );
                assert_eq!(
                    earlier.len() + 1,
                    seen.len(),
                    "a round per refused carrier, the last as the refusal"
                );
                for (round, (n, spans, margin)) in earlier.iter().zip(&seen) {
                    assert_eq!(
                        *round,
                        RefusedRound {
                            samples: *n,
                            spans: *spans,
                            limb: SsiLimb::HullSupChart,
                            margin: RoundMargin::Over(*margin),
                        },
                        "each round as it was refused"
                    );
                }
                let (n, on, _) = seen.last().unwrap();
                assert_eq!((samples, spans), (*n, *on), "the last carrier's");
            }
            other => panic!("expected refinement exhausted at the band, got {other:?}"),
        }
        assert!(
            finest > band.escalate() && finest <= 4.0 * band.escalate(),
            "the last cut is the band's: {finest:e}"
        );
    }

    /// **A floor refinement cannot pass meets the step budget, typed,
    /// with the floor in its history.** The stand-in refuses the whole
    /// branch at a margin that does not move, as an enclosure's floor
    /// would, so every round doubles the spans, and the samples from the round
    /// a half is short of them; the round that would overrun the context's 64
    /// steps is not taken, and every round reads the same margin.
    #[test]
    fn a_flat_margin_stops_at_the_step_budget_with_its_history() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = unit_ctx(band);
        let floor = 3.0e-9;
        let r = refine_by_certificate(&sys, axis_states(), &ctx, band, |_, limbs| match limbs {
            Limbs::Tube => Ok(()),
            Limbs::All => Err(refusal(-0.8, 0.8, floor)),
        });
        match r {
            Err(SsiError::RefinementExhausted {
                stop: RefineStop::StepBudget { budget, trend },
                samples,
                earlier,
                ..
            }) => {
                assert_eq!(budget, ctx.max_steps);
                assert_eq!(trend, ResidualTrend::Stalled, "the flat residual stalled");
                assert_eq!(samples, 65, "the doubling the wall stopped: 128 steps next");
                let counts: Vec<usize> = earlier.iter().map(|r| r.samples).collect();
                assert_eq!(counts, [5, 5, 9, 17, 33], "the samples doubled each round");
                let spans: Vec<usize> = earlier.iter().map(|r| r.spans).collect();
                assert_eq!(spans, [1, 2, 4, 8, 16], "and the spans");
                assert!(
                    earlier
                        .iter()
                        .all(|r| r.margin == RoundMargin::Over(MarginDiag::value(floor))),
                    "the flat margin, round by round: {earlier:?}"
                );
            }
            other => panic!("expected refinement exhausted at the step budget, got {other:?}"),
        }
    }

    /// **A residual still falling meets the step budget as the branch's
    /// size.** The stand-in's bound halves as the spans double, so no
    /// two rounds show it stalled: limb 3 is never asked, and the wall's
    /// trend is `Falling`.
    #[test]
    fn a_falling_residual_stops_at_the_step_budget_as_falling() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = unit_ctx(band);
        #[allow(clippy::cast_precision_loss)]
        let r: Result<((), _), _> =
            refine_by_certificate(&sys, axis_states(), &ctx, band, |c, limbs| match limbs {
                Limbs::Tube => panic!("limb 3 asked of a residual still falling"),
                Limbs::All => Err(refusal(-0.8, 0.8, 1.0e-6 / ends(&c).len() as f64)),
            });
        match r {
            Err(SsiError::RefinementExhausted {
                stop: RefineStop::StepBudget { trend, .. },
                samples,
                ..
            }) => {
                assert_eq!(trend, ResidualTrend::Falling, "the halving residual fell");
                assert_eq!(samples, 65, "the doubling the wall stopped: 128 steps next");
            }
            other => panic!("expected refinement exhausted at the step budget, got {other:?}"),
        }
    }

    /// **The refused residual stops falling only where two rounds show
    /// it**: both in the band, or both definite of one kind with the
    /// later no smaller. A fall, a single round, a change of arm, or a
    /// change of kind between a bound and a floor does not.
    #[test]
    fn the_residual_stops_falling_only_over_two_rounds_that_show_it() {
        use RefusedResidual::{Floor, InBand, Over};
        for (before, last, stalled) in [
            (Some(Over(1.0e-14)), Some(Over(1.17e-14)), true),
            (Some(Over(3.0e-9)), Some(Over(3.0e-9)), true),
            (Some(InBand), Some(InBand), true),
            (Some(Over(1.30e-10)), Some(Over(2.15e-11)), false),
            (None, Some(Over(1.0e-14)), false),
            (Some(InBand), Some(Over(1.0e-14)), false),
            (Some(Over(1.0e-14)), Some(InBand), false),
            (Some(Floor(3.0e-6)), Some(Floor(3.0e-6)), true),
            (Some(Floor(3.0e-6)), Some(Floor(1.0e-6)), false),
            (Some(Floor(1.0e-6)), Some(Over(3.0e-6)), false),
            (Some(Over(1.0e-6)), Some(Floor(3.0e-6)), false),
            (Some(Floor(1.0e-6)), Some(InBand), false),
        ] {
            assert_eq!(
                stopped_falling(before, last),
                stalled,
                "{before:?} then {last:?}"
            );
        }
    }

    /// **A refusal that creeps one span a round is bounded.** The
    /// stand-in refuses only the leftmost span longer than 1e-3, so the
    /// branch would certify on 1600 spans, over more samples than the
    /// context's 64 steps: refusal by refusal, the leftmost coarse span
    /// moves right. A round halves a span that holds four gaps or adds a
    /// sample, so the rounds are at most twice the budget; the refusal
    /// names the step budget.
    #[test]
    fn a_creeping_refusal_is_bounded_by_the_budget() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = unit_ctx(band);
        let tau = 1.0e-3;
        let mut calls = 0usize;
        let r = refine_by_certificate(&sys, axis_states(), &ctx, band, |c, limbs| {
            if limbs == Limbs::Tube {
                return Ok(());
            }
            calls += 1;
            match ends(&c).windows(2).find(|g| g[1] - g[0] > tau) {
                Some(g) => Err(refusal(g[0] + 1e-12, g[1] - 1e-12, g[1] - g[0])),
                None => Ok(()),
            }
        });
        let rounds = match r {
            Err(SsiError::RefinementExhausted {
                stop: RefineStop::StepBudget { .. },
                earlier,
                ..
            }) => earlier.len() + 1,
            other => panic!("expected refinement exhausted at the step budget, got {other:?}"),
        };
        assert_eq!(rounds, calls, "a round per refused carrier");
        assert!(calls <= 2 * ctx.max_steps, "{calls} rounds");
    }

    /// The parabola `y = 4x²`: a gap across its vertex from `x = −½` to
    /// `½` is 1 long, and its midpoint settles onto the vertex, 1 from
    /// the chord's midpoint.
    fn hairpin(x: f64) -> [f64; 3] {
        [4.0 * x * x, 8.0 * x, 8.0]
    }

    /// States on the hairpin at `xs`.
    fn on_hairpin(xs: &[f64]) -> Vec<[f64; 3]> {
        xs.iter().map(|&x| [x, hairpin(x)[0], 0.0]).collect()
    }

    /// A locus with a hole: `y = 0` but for `|x| < 0.1`, where the
    /// residual is no number, and the surfaces cross at a right angle
    /// everywhere. A midpoint in the hole does not settle.
    fn holed(x: f64) -> [f64; 3] {
        if x.abs() < 0.1 {
            [f64::NAN, 0.0, 0.0]
        } else {
            [0.0; 3]
        }
    }

    /// The plane `z = 0` and the wall `z = y(y − g)` in ℝ³: two branches,
    /// the lines `y = 0` and `y = g`, and between them a sliver where the
    /// wall's normal turns onto the plane's, parallel at `y = g/2`.
    struct SliverR3 {
        g: f64,
    }

    impl LocalSystem<2, 3> for SliverR3 {
        fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
            [x[2], x[2] - x[1] * (x[1] - self.g)]
        }

        fn jacobian(&self, x: &[f64; 3]) -> [[f64; 3]; 2] {
            [[0.0, 0.0, 1.0], [0.0, self.g - 2.0 * x[1], 1.0]]
        }

        fn rhs2(&self, _x: &[f64; 3], d1: &[f64; 3]) -> [f64; 2] {
            [0.0, 2.0 * d1[1] * d1[1]]
        }

        fn rhs3(&self, _x: &[f64; 3], d1: &[f64; 3], d2: &[f64; 3]) -> [f64; 2] {
            [0.0, 6.0 * d1[1] * d2[1]]
        }

        fn point(&self, x: &[f64; 3]) -> Point3<f64> {
            Point3::from_array(*x)
        }

        fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
            [1.0; 3]
        }

        fn tangent_speed(&self, _x: &[f64; 3], d: &[f64; 3]) -> f64 {
            Vec3::from_array(*d).norm()
        }

        fn carrier_jet(
            &self,
            _x: &[f64; 3],
            d1: &[f64; 3],
            d2: &[f64; 3],
            d3: &[f64; 3],
        ) -> [Vec3<f64>; 3] {
            [*d1, *d2, *d3].map(Vec3::from_array)
        }
    }

    impl TransversalityData<3> for SliverR3 {
        fn normals(&self, x: &[f64; 3]) -> NormalPair {
            (
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, self.g - 2.0 * x[1], 1.0),
            )
        }

        fn max_curvature(&self, _x: &[f64; 3]) -> f64 {
            1.0
        }
    }

    /// **The fit's minimum halves the longest gap to its four
    /// samples, keeping a midpoint wherever it settles.** On the
    /// hairpin, two states 0.2 apart across the vertex take four samples,
    /// each settled onto the locus; two states 1 apart across it keep
    /// the vertex, 1 from the chord's midpoint, as a sample, which the
    /// fit and the certificate decide. Two states the band apart are too
    /// short to halve: the sized refusal in their length, bounded by the
    /// lane (ℝ³, the slab).
    #[test]
    fn the_fits_minimum_halves_to_four_keeping_every_settled_midpoint() {
        use super::fit_minimum;
        use crate::ssi::march::tests::GraphR3;
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let ctx = kernel_ctx(band);
        let sys = GraphR3(hairpin);
        for xs in [[-0.1, 0.1], [-0.5, 0.5]] {
            let four = fit_minimum(&sys, on_hairpin(&xs), &ctx, band)
                .unwrap_or_else(|e| panic!("{xs:?}: {e}"));
            assert_eq!(four.len(), 4, "{xs:?}: the fit's four: {four:?}");
            assert!(
                four.iter()
                    .all(|s| (s[1] - hairpin(s[0])[0]).abs() <= ctx.tol.meters()),
                "{xs:?}: every sample on the locus: {four:?}"
            );
            assert!(
                four.iter().any(|s| s[0].abs() < 1e-9),
                "{xs:?}: the vertex kept: {four:?}"
            );
        }
        let sys = FixedSpeedR3::at_speed(1.0);
        match fit_minimum(&sys, vec![[0.0; 3], [2e-9, 0.0, 0.0]], &ctx, band) {
            Err(SsiError::ShortBranchUncertified {
                length,
                limb: None,
                bounded_by: BranchBound::Slab,
                ..
            }) => assert!((length - 2e-9).abs() < 1e-18, "its length {length:e}"),
            other => panic!("two states the band apart: expected the sized refusal, got {other:?}"),
        }
    }

    /// **A midpoint that does not settle is read by the transversality
    /// decision at the gap's chord midpoint.** Across the hole, where the
    /// surfaces cross at a right angle, the gap is one nothing halves:
    /// the fit's minimum stops with nothing to halve, one gap unsettled,
    /// the slab's limit its refusal; refinement counts it and halves the
    /// rest. Across the sliver between the two lines `0.1` apart, the
    /// surfaces are tangent at the chord's midpoint, and both refuse
    /// there by the transversality decision, whose ending is the clearer
    /// angle.
    #[test]
    fn a_midpoint_that_does_not_settle_is_read_by_the_transversality_at_its_chord() {
        use super::fit_minimum;
        use crate::recourse::Reading;
        use crate::ssi::march::tests::GraphR3;
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let ctx = kernel_ctx(band);
        let sys = GraphR3(holed);
        match fit_minimum(&sys, vec![[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]], &ctx, band) {
            Err(SsiError::RefinementExhausted {
                stop:
                    RefineStop::NothingToHalve {
                        in_band: 0,
                        unsettled: 1,
                        off_domain: 0,
                    },
                refusal,
                ..
            }) => assert!(
                matches!(*refusal, SsiError::TraceUnresolved { .. }),
                "the slab's limit: {refusal:?}"
            ),
            other => panic!("across the hole: expected nothing to halve, got {other:?}"),
        }
        let states: Vec<[f64; 3]> = [-0.8, -0.4, 0.4, 0.8].map(|x| [x, 0.0, 0.0]).to_vec();
        let r = refine_by_certificate(&sys, marched(states), &ctx, band, |c, limbs| {
            if limbs == Limbs::Tube {
                return Ok(());
            }
            match c.states.windows(2).find(|g| g[0][0] < 0.0 && g[1][0] > 0.0) {
                Some(g) => Err::<(), _>(refusal(g[0][0] + 1e-12, g[1][0] - 1e-12, 1.0)),
                None => Ok(()),
            }
        });
        assert!(
            matches!(
                r,
                Err(SsiError::RefinementExhausted {
                    stop: RefineStop::NothingToHalve {
                        unsettled: 1,
                        off_domain: 0,
                        ..
                    },
                    ..
                })
            ),
            "refinement across the hole: {r:?}"
        );
        let sys = SliverR3 { g: 0.1 };
        let across = vec![[0.0, 0.0, 0.0], [0.1, 0.1, 0.0]];
        let e = fit_minimum(&sys, across, &ctx, band).unwrap_err();
        assert!(
            matches!(e, SsiError::TransversalityBand { .. }),
            "the fit's minimum across the sliver: {e:?}"
        );
        assert!(
            e.ending(Reading::Build)
                .contains("move the geometry so the surfaces cross at a clearer angle"),
            "the clearer angle: {}",
            e.ending(Reading::Build)
        );
        let states = vec![
            [-0.2, 0.0, 0.0],
            [-0.1, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.1, 0.1, 0.0],
            [0.2, 0.1, 0.0],
        ];
        let r = refine_by_certificate(&sys, marched(states), &ctx, band, |_, _| {
            Err::<(), _>(refusal(-1.0, 1.0, 1.0))
        });
        assert!(
            matches!(r, Err(SsiError::TransversalityBand { .. })),
            "refinement across the sliver: {r:?}"
        );
    }

    /// The plane × NURBS lane's shape of [`holed`]: the line `a = b = c =
    /// 0` in a state `(s, a, b, c)`, with a hole for `|s| < 0.1` where the
    /// residual is no number, and the surfaces crossing at a right angle.
    struct HoledR4;

    impl LocalSystem<3, 4> for HoledR4 {
        fn residual(&self, x: &[f64; 4]) -> [f64; 3] {
            let r = [x[1], x[2], x[3]];
            if x[0].abs() < 0.1 { [f64::NAN; 3] } else { r }
        }

        fn jacobian(&self, _x: &[f64; 4]) -> [[f64; 4]; 3] {
            [
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ]
        }

        fn rhs2(&self, _x: &[f64; 4], _d1: &[f64; 4]) -> [f64; 3] {
            [0.0; 3]
        }

        fn rhs3(&self, _x: &[f64; 4], _d1: &[f64; 4], _d2: &[f64; 4]) -> [f64; 3] {
            [0.0; 3]
        }

        fn point(&self, x: &[f64; 4]) -> Point3<f64> {
            Point3::new(x[0], x[1], x[2])
        }

        fn coordinate_scale(&self, _x: &[f64; 4]) -> [f64; 4] {
            [1.0; 4]
        }

        fn tangent_speed(&self, _x: &[f64; 4], d: &[f64; 4]) -> f64 {
            d[0].abs()
        }

        fn carrier_jet(
            &self,
            _x: &[f64; 4],
            d1: &[f64; 4],
            d2: &[f64; 4],
            d3: &[f64; 4],
        ) -> [Vec3<f64>; 3] {
            [*d1, *d2, *d3].map(|d| Vec3::new(d[0], d[1], d[2]))
        }
    }

    impl TransversalityData<4> for HoledR4 {
        fn normals(&self, _x: &[f64; 4]) -> NormalPair {
            (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
        }

        fn max_curvature(&self, _x: &[f64; 4]) -> f64 {
            1.0
        }
    }

    /// **On the plane × NURBS lane, a polyline short of the fit's samples
    /// that nothing halves says what its midpoints did.** Two states
    /// across the hole of [`HoledR4`], 1 apart: the midpoint does not
    /// settle, the surfaces crossing at a right angle there, so the
    /// refusal is the march's samples short of the fit, one gap
    /// unsettled; with a third state the band past the second, one gap in
    /// the band does not make the branch short while the other does not
    /// settle. Two states the band apart are short: the sized refusal,
    /// the wall's.
    #[test]
    fn a_wall_polyline_short_of_the_fit_says_what_its_midpoints_did() {
        use super::fit_minimum;
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let ctx = MarchContext::<4> {
            domain: [[-1.0, 1.0]; 4],
            extent: 1.0,
            tol: kernel_ctx(band).tol,
            max_steps: SSI_MAX_STEPS,
            spent: Default::default(),
        };
        let across = vec![[-0.5, 0.0, 0.0, 0.0], [0.5, 0.0, 0.0, 0.0]];
        match fit_minimum(&HoledR4, across, &ctx, band) {
            Err(SsiError::MarchShortOfFit {
                samples: 2,
                in_band: 0,
                unsettled: 1,
                off_domain: 0,
                ..
            }) => {}
            other => panic!("across the hole: expected the march short of the fit, got {other:?}"),
        }
        let mixed = vec![
            [-0.5, 0.0, 0.0, 0.0],
            [0.5, 0.0, 0.0, 0.0],
            [0.5 + 2e-9, 0.0, 0.0, 0.0],
        ];
        match fit_minimum(&HoledR4, mixed, &ctx, band) {
            Err(SsiError::MarchShortOfFit {
                samples: 3,
                in_band: 1,
                unsettled: 1,
                off_domain: 0,
                ..
            }) => {}
            other => panic!("one gap in the band, one across the hole: not short, got {other:?}"),
        }
        let short = vec![[0.5, 0.0, 0.0, 0.0], [0.5 + 2e-9, 0.0, 0.0, 0.0]];
        assert!(
            matches!(
                fit_minimum(&HoledR4, short, &ctx, band),
                Err(SsiError::ShortBranchUncertified {
                    bounded_by: BranchBound::Wall,
                    ..
                })
            ),
            "two states the band apart on the wall: the sized refusal"
        );
    }

    /// **A 1×2 branch short of the fit is bounded by the wall.** A plane
    /// at height ½ cuts the ramp `z = v` along `v = ½`; two states of that
    /// section `2e-9` apart in `u` have their one gap's half in the band,
    /// so the fit's minimum refuses the sized way, bounded by the wall's
    /// rectangle with the wall's recourse, not the ℝ³ slab's. Red against
    /// a bound read off the state's length as ℝ⁴ alone.
    #[test]
    fn a_short_implicit_chart_branch_is_bounded_by_the_wall() {
        use super::fit_minimum;
        use geom::{NurbsSurface, Surface};
        use geom_core::spline::KnotVector;
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ramp = NurbsSurface::new(
            k.clone(),
            k,
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 1.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 1.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.5, 0.5),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let sys = crate::ssi::system::ImplicitChartR2::new(&plane, &ramp);
        let ctx = MarchContext::<2> {
            domain: [[0.0, 1.0]; 2],
            extent: 1.0,
            tol: kernel_ctx(band).tol,
            max_steps: SSI_MAX_STEPS,
            spent: Default::default(),
        };
        let got = fit_minimum(&sys, vec![[0.5, 0.5], [0.5 + 2e-9, 0.5]], &ctx, band);
        assert!(
            matches!(
                got,
                Err(SsiError::ShortBranchUncertified {
                    bounded_by: BranchBound::Wall,
                    ..
                })
            ),
            "two states the band apart on the wall's chart: {got:?}"
        );
    }
}
