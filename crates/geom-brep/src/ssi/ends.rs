//! **A chart lane's open branches, between known ends.**
//!
//! The boundary pass (`super::boundary` on the plane × NURBS lane,
//! `super::pair` on the NURBS × NURBS lane) hands over every crossing of
//! the locus with the knot rectangles it bounds, settled onto both
//! surfaces.
//! An open branch runs from one crossing to another, so its two ends are
//! known before any march, at ε, whatever the caller's extent:
//!
//! - From a crossing `A`, the simplest candidate is tried first: the
//!   Hermite cubic from `A` to `B`, the nearest crossing not yet used,
//!   through their tangents, in both charts and in space. It is one span
//!   and exact at both ends, and its two states are the ones the march's
//!   transversality decision reads (`MarchRead::Transversality`); whether `B`
//!   is the branch's other end is the certificate's to decide, on the
//!   chart lane, whose limb 3 proves the tube holds one arc.
//! - Where the certificate refuses it, the march leaves `A` inward, its
//!   step the curvature's against ε, kept only where its predicted state
//!   lies on the locus (`super::march`). It stops at its first state
//!   outside the rectangle, and that step's exit is the first crossing
//!   that the locus meets on it, whichever side it is on: the locus is
//!   followed from the last state inside, so neither the side the step
//!   ends beyond nor a crossing's nearness picks it. A march whose
//!   locus meets no crossing, or first one that it does not leave
//!   through, refuses as the march's limit
//!   ([`SsiError::CrossingUnmatched`]).
//!
//! The Hermite and the march are two candidate generators, each trusted
//! for nothing; C2's three limbs decide either. The march's states reach
//! the fit with at least four samples, by halving
//! (`super::refine::fit_minimum`). Where neither candidate certifies,
//! the march's refusal stands, except where its states were too short to
//! halve, or it refused for want of step on ends whose distance over
//! [`SHORT_BRANCH_STEPS`] falls in the band: a sized refusal in that
//! length ([`SsiError::ShortBranchUncertified`]). A longer branch whose
//! march refused for want of step is the step's refusal
//! ([`SsiError::MarchStepInBand`]). Each carries the Hermite's
//! ([`neither`]).
//!
//! **A branch that goes once round a closed wall** has its two crossings on
//! the two sides that the wall closes across, at one point of space. It is
//! closed where it is made ([`Ends::rings`], [`BranchEnd::Ring`]): fitted by
//! the periodic cubic a closed march is fitted by, so no reader of the
//! section has to know that its ends are one point.

use crate::dihedral::decide_nonzero;
use crate::ssi::march::MarchRead;
use geom::{Curve3, NurbsCurve2, NurbsCurve3, Surface};
use geom_core::k_stats::one_sided;
use geom_core::linalg::svd::Svd;
use geom_core::spline::KnotVector;
use geom_core::{Band, Margin, NonzeroSign, Point2, SizedPass, Vec3};

use super::boundary::{Crossing, KnownRow};
use super::exhaust::UvRect;
use super::march::{
    BranchEnd, BranchTip, MarchContext, RectEnd, RectExit, StepperMode, decide_transversality,
    locus_heading, march, newton_refine,
};
use super::refine::{Candidate, Finer, Marched, refine_by_certificate, refine_finer};
use super::section::{BandVerdict, band_verdict};
use super::system::{ImplicitChartR2, LocalSystem, ParametricPairR4, SectionSystem};
use super::{
    BranchBound, SsiBranch, SsiError, SsiOperand, TraceDecision, branch_limbs, certify, proved,
    seam_tol,
};
use crate::carrier_image::Proposed;
use crate::locus_certificate::LocusCertificate;

/// The most knots [`Ends::graded`] inserts toward one node end (D9).
///
/// A grading that spends it stops short of the node, and the carrier is
/// built on it as it stands.
// work-bound: construction — the carrier is built on the grading as it stands, short of the node
pub(crate) const NODE_GRADES: usize = 512;

/// The most samples [`Ends::enter`] settles inside a node's box, each
/// half the last one's distance from the node (D9): from a box a
/// sixteenth of a unit chart wide, past `√(εR)` at ε = 1e-12.
///
/// The samples it reached are the ones that the carrier is fitted to.
// work-bound: construction — the carrier is fitted to the samples reached
pub(crate) const NODE_SETTLES: usize = 48;

/// How many times the march's tolerance the section's reach across a
/// sample, `|∇φ|` times its distance from the node, stays above for
/// [`Ends::enter`] to settle the next one nearer (D9): about `√(εR)`
/// from the node, where the node's arcs stand apart by some multiple of
/// the band, so the windows of limb 3's chain there still read them
/// apart.
pub(crate) const NODE_SETTLE_FLOOR: f64 = 64.0;

/// How many grades finer [`Ends::graded`] grades a node end within
/// [`NODE_FINE_CHORDS`] of its last chord of the node than past it (D9):
/// there a span is about a tenth of its distance from the node, so the
/// window before the node's box, its hull reaching a span or two past
/// its own toward the node, sees the node across an angle well inside a
/// sector between the node's rays, which is the ray the arc's end names
/// (C5).
// work-bound: unspendable — no loop: the grades added near a node
pub(crate) const NODE_GRADE_FINE: u32 = 2;

/// How many of an arc's last chords to its node, the reach of its node
/// box's neighbourhood ([`crate::ssi::certify::NODE_PAD_REACH`] node-box
/// half-widths, each [`crate::ssi::certify::NODE_BOX_REACH`] last
/// chords), [`Ends::graded`] grades finer within (D9).
pub(crate) const NODE_FINE_CHORDS: f64 =
    crate::ssi::certify::NODE_PAD_REACH * crate::ssi::certify::NODE_BOX_REACH;

/// The grades [`Ends::finish`] climbs at a node end while limb 3's tube
/// straddles (D9), and the ℝ³ lane's `finish_r3` while its tube refuses:
/// at the last, a span is about a fiftieth of its distance from the node.
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`):
/// an arc between nodes that spends them gives way to a later seed on it
/// (`super::handle::Banked::closed_loops`), whose carrier is the one stored.
/// Everywhere else spending them refuses.
// work-bound: construction — a later seed on the same arc gives the carrier; everywhere else it refuses
pub const NODE_GRADE_LEVELS: u32 = 5;

/// Where [`Ends::arc`] reads the cubic between two states: at its middle,
/// where one from one branch to the next is farthest from both, and
/// halfway to each end, for one whose middle falls on a branch between
/// them. A filter: a wall that is near the locus at every one of them
/// passes any number ([`Ends::match_exit`]).
const ARC_SAMPLES: [f64; 3] = [0.25, 0.5, 0.75];

/// Where a march from a crossing ended ([`Ends::march_from`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Far {
    /// At the crossing of this index.
    Crossing(usize),
    /// On entering the box of this node.
    Node(usize),
}

/// What the branches between known ends read, minted once per call,
/// over the lane's system `S` of `M` equations in `N` unknowns.
pub(crate) struct Ends<'a, S, const M: usize, const N: usize> {
    /// The lane's system.
    pub sys: &'a S,
    /// The march's context, the caller's feature extent among it.
    pub ctx: MarchContext<N>,
    /// The rectangles the march is bounded by, and the node boxes it
    /// ends on entering.
    pub exit: RectExit<'a>,
    /// Each node's chart point, by the index of its box among the
    /// exit's: where an arc entering its box is carried on to.
    pub node_at: &'a [(f64, f64)],
    /// The operands the certificate reads.
    pub operands: Operands<'a>,
    /// The run band.
    pub band: Band,
}

/// The operand pair a branch between known ends is certified against.
#[derive(Clone)]
pub(crate) enum Operands<'a> {
    /// A residual side and a NURBS wall (the 1×2 lane): the wall's
    /// pcurve carries the chart tube, read against the partner's form.
    Implicit {
        /// The partner: a plane, cylinder, cone, sphere or torus.
        partner: &'a Surface<f64>,
        /// The wall operand.
        wall: &'a SsiOperand<'a, f64>,
    },
    /// Two NURBS charts: both pcurves carry the two-chart tube.
    Pair {
        /// The first chart.
        a: super::ChartedNurbs<'a, f64>,
        /// The second chart.
        b: super::ChartedNurbs<'a, f64>,
    },
}

impl<'a> Operands<'a> {
    /// **The wall images of a fitted carrier**, one per NURBS operand
    /// ([`crate::carrier_image`]): the image the pcurve mint and the
    /// at-rest certificate derive for the same carrier, so what a branch
    /// is certified on is what rest reads again.
    ///
    /// # Errors
    ///
    /// The image's refusal ([`crate::carrier_image::ImageRefusal::into_lane`]);
    /// against an analytic partner, a miss after the partner's own limbs ([`certify::partner_before_image_miss`]).
    fn images(
        &self,
        carrier: &NurbsCurve3<f64>,
        band: Band,
    ) -> Result<Proposed<Pcurves>, certify::Located> {
        let params = carrier.knot_values().domain();
        let fitted = carrier;
        let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier.clone()));
        match self {
            Self::Implicit { wall, partner } => {
                let SsiOperand::Nurbs(wall) = wall else {
                    return Ok(Proposed::unsearched((None, None)));
                };
                // An image that misses reads the partner's limbs first, by
                // the one rule.
                let image =
                    crate::carrier_image::carrier_image(&carrier, params, wall.surface(), band)
                        .map_err(|e| {
                            certify::located_image_refusal(e, fitted, Some(partner), band)
                        })?;
                Ok(image.map(|image| (None, Some(image))))
            }
            Self::Pair { a, b } => {
                let images = crate::carrier_image::carrier_images(
                    &carrier,
                    params,
                    (a.surface(), b.surface()),
                    band,
                )
                .map_err(|e| certify::located_image_refusal(e, fitted, None, band))?;
                Ok(images.map(|(pa, pb)| (Some(pa), Some(pb))))
            }
        }
    }

    /// **The chart points a state names**, one per wall image
    /// ([`Self::images`]'s order): the wall's own on the 1×2 lane, each
    /// chart's on the pair lane.
    fn chart_points(&self, state: &[f64]) -> [Option<Point2<f64>>; 2] {
        let at = |i: usize| match (state.get(i), state.get(i + 1)) {
            (Some(&u), Some(&v)) => Some(Point2::new(u, v)),
            _ => None,
        };
        match self {
            Self::Implicit { .. } => [None, at(0)],
            Self::Pair { .. } => [at(0), at(2)],
        }
    }

    /// The certificate's lane for a fitted triple's pcurves.
    fn lane<'b>(
        &self,
        pa: Option<&'b NurbsCurve2<f64>>,
        pb: Option<&'b NurbsCurve2<f64>>,
    ) -> Result<certify::Lane<'b, f64>, SsiError>
    where
        'a: 'b,
    {
        let need = || SsiError::UnsupportedCertificate {
            what: certify::NURBS_LIMBS_NEED_PCURVE,
        };
        match self {
            Self::Implicit { partner, wall } => {
                let (SsiOperand::Nurbs(wall), Some(pcurve)) = (wall, pb) else {
                    return Err(need());
                };
                Ok(certify::Lane::Chart {
                    partner,
                    wall: wall.clone(),
                    pcurve,
                })
            }
            Self::Pair { a, b } => {
                let (Some(pcurve_a), Some(pcurve_b)) = (pa, pb) else {
                    return Err(need());
                };
                Ok(certify::Lane::Pair {
                    a: a.clone(),
                    b: b.clone(),
                    pcurve_a,
                    pcurve_b,
                })
            }
        }
    }
}

/// The wall images of a fitted carrier, the first operand's first.
type Pcurves = (Option<NurbsCurve2<f64>>, Option<NurbsCurve2<f64>>);

/// **`carrier` on the world's grid about `sys`'s anchor**: the carrier
/// certified is the one whose world write-back is exact (`pose`, the
/// write-back rule). Every carrier a section certifies passes here after
/// its last change of control points (the fit, a node's grading, the
/// Hermite candidate, a side's known row), and a loop by
/// [`super::Fitted::on_grid`]; a carrier already on the grid is returned as it
/// is.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`] ([`CARRIER_OFF_GRID`]) where a
/// control point lies outside the anchor's reach.
pub(crate) fn on_grid<const M: usize, const N: usize, S: SectionSystem<M, N>>(
    sys: &S,
    carrier: &NurbsCurve3<f64>,
) -> Result<NurbsCurve3<f64>, SsiError> {
    sys.grid()
        .carrier_snapped(carrier)
        .ok_or(SsiError::UnsupportedCertificate {
            what: CARRIER_OFF_GRID,
        })
}

/// The refusal of a carrier with a control point outside its anchor's
/// reach ([`super::pose::Anchor::snapped`]).
pub(crate) const CARRIER_OFF_GRID: &str = "a fitted carrier whose control point lies outside the reach of the anchor its door \
     read the pair about, so the world carrier would not be the one certified";

/// Ends a marched half-branch `states` (its last state the last one
/// inside the wall) at the crossing `end`. A last state nearer `end` than
/// half its own step gives way to it: across a final chord far shorter than
/// the steps before it the states' settling residual turns the branch, and
/// the march is a candidate generator, so which of its samples the fit
/// reads is a selection, not a decision.
pub(crate) fn close_at<const M: usize, const N: usize, S: LocalSystem<M, N>>(
    sys: &S,
    states: &mut Vec<[f64; N]>,
    end: [f64; N],
) {
    if let [.., before, last] = states.as_slice()
        && states.len() >= super::refine::FEWEST_SAMPLES
        && 2.0 * distance(sys, last, &end) < distance(sys, before, last)
    {
        states.pop();
    }
    states.push(end);
}

/// How many steps a branch between known ends is cut into, for the
/// Hermite's length to read as short: the fewest odd count that gives
/// the fit its fewest samples without the two ends. Odd, so no step lands
/// on an end.
// work-bound: unspendable — no loop: divides a length into steps
pub(crate) const SHORT_BRANCH_STEPS: usize = super::refine::FEWEST_SAMPLES | 1;

/// The refusal of a branch neither candidate certified, its ends
/// `length` apart.
///
/// The march's refusal stands, but for a march too short for the fit.
/// Where the march's samples were too short to halve, their sized
/// refusal in the branch's length carries the Hermite's. Where the march
/// refused for want of step, its step falling in the band (decided, or
/// undecided on a valid margin), the Hermite's transversality decision
/// at an end stands first: a march refuses at its own first state as the
/// Hermite does at that end, so the Hermite refused at the far end,
/// which a march too short to step never reaches. Then the branch is
/// short where its ends' distance over [`SHORT_BRANCH_STEPS`] falls in
/// the band (`MarchRead::ShortBranch`): the sized refusal in that distance,
/// carrying the Hermite's. A longer branch is the step's own refusal
/// ([`SsiError::MarchStepInBand`]), carrying the Hermite's.
fn neither(hermite: SsiError, march: SsiError, length: f64, band: Band) -> SsiError {
    // A candidate that was no branch between these two crossings says
    // nothing of the branch's length: the crossings' distance is not its
    // ends', and the march's refusal stands as read.
    if matches!(hermite, SsiError::HermiteCandidate { .. }) {
        return march;
    }
    let verdict = match march {
        SsiError::ShortBranchUncertified {
            length,
            limb: None,
            verdict,
            bounded_by,
        } => {
            return SsiError::ShortBranchUncertified {
                length,
                limb: Some(Box::new(hermite)),
                verdict,
                bounded_by,
            };
        }
        // The step guard's own decision on the step it refused, so the
        // same verdict.
        SsiError::StepCollapsed { step_meters, .. } => {
            match band_verdict(MarchRead::StepProgress, Margin::of(step_meters), band) {
                Some(verdict) => verdict,
                None => return march,
            }
        }
        SsiError::Escalated {
            decision: super::TraceDecision::StepProgress,
            ref cause,
        } if !cause.margin.is_invalid() => BandVerdict::Undecided(*cause),
        _ => return march,
    };
    if matches!(
        hermite,
        SsiError::TransversalityBand { .. }
            | SsiError::Escalated {
                decision: super::TraceDecision::Transversality
                    | super::TraceDecision::TransversalityArm,
                ..
            }
    ) {
        return hermite;
    }
    let step = Margin::of(length / SHORT_BRANCH_STEPS as f64);
    match band_verdict(MarchRead::ShortBranch, step, band) {
        Some(short) => SsiError::ShortBranchUncertified {
            length,
            limb: Some(Box::new(hermite)),
            verdict: short,
            bounded_by: BranchBound::Wall,
        },
        None => SsiError::MarchStepInBand {
            verdict,
            limb: Box::new(hermite),
        },
    }
}

/// The most of a piece's length that either half of it may keep, for a cut
/// of it to count ([`Ends::followed`]): the middle of an arc that turns by
/// less than a right angle leaves each under 0.55. It bounds the work and
/// changes no match: a follow that it ends early would spend its steps.
const CUT_SHORTENS: f64 = 0.75;

/// Which way the locus runs at a state, per metre along it.
#[derive(Clone, Copy, Debug)]
struct Way<const N: usize> {
    /// The states' change.
    state: [f64; N],
    /// The point's change: a unit vector.
    space: Vec3<f64>,
}

impl<const N: usize> Way<N> {
    /// The other way along the same locus.
    fn back(self) -> Self {
        Self {
            state: self.state.map(|c| -c),
            space: -self.space,
        }
    }
}

/// The Bézier controls of the cubic between two states, each with its
/// velocity over a unit parameter.
fn hermite_controls<const N: usize>(
    (a, va): (&[f64; N], [f64; N]),
    (b, vb): (&[f64; N], [f64; N]),
) -> [[f64; N]; 4] {
    [
        *a,
        core::array::from_fn(|i| a[i] + va[i] / 3.0),
        core::array::from_fn(|i| b[i] - vb[i] / 3.0),
        *b,
    ]
}

/// The 3-D distance between two states.
fn distance<const M: usize, const N: usize, S: LocalSystem<M, N>>(
    sys: &S,
    a: &[f64; N],
    b: &[f64; N],
) -> f64 {
    (sys.point(a) - sys.point(b)).norm()
}

/// How far the tangent `d` at state `x` points into the bounded
/// rectangles: the sum of its chart components across every side `x`
/// sits on.
fn inwardness<const N: usize>(
    x: &[f64; N],
    d: &[f64; N],
    ctx: &MarchContext<N>,
    exit: RectExit<'_>,
) -> f64 {
    (exit.first..N)
        .map(|i| {
            if x[i] == ctx.domain[i][0] {
                d[i]
            } else if x[i] == ctx.domain[i][1] {
                -d[i]
            } else {
                0.0
            }
        })
        .sum()
}

/// The unit tangent of the locus at a crossing, pointing into the
/// rectangles when `into`, out of them otherwise.
fn tangent<const M: usize, const N: usize, S: LocalSystem<M, N>>(
    sys: &S,
    x: &[f64; N],
    (ctx, exit): (&MarchContext<N>, RectExit<'_>),
    into: bool,
) -> [f64; N] {
    let d = Svd::<M, N>::new(sys.jacobian(x)).null_direction();
    if (inwardness(x, &d, ctx, exit) >= 0.0) == into {
        d
    } else {
        d.map(|v| -v)
    }
}

/// A carrier's images on the two charts and its certificate.
type Imaged = (
    Option<NurbsCurve2<f64>>,
    Option<NurbsCurve2<f64>>,
    Option<LocusCertificate<f64>>,
);

impl<'a> Ends<'a, ParametricPairR4<'a>, 3, 4> {
    /// The ends' reader for one NURBS × NURBS call.
    pub(crate) fn pair(
        sys: &'a ParametricPairR4<'a>,
        ctx: MarchContext<4>,
        (a, b): (super::ChartedNurbs<'a, f64>, super::ChartedNurbs<'a, f64>),
        band: Band,
    ) -> Self {
        Self {
            sys,
            ctx,
            exit: RectExit::PAIR,
            node_at: &[],
            operands: Operands::Pair { a, b },
            band,
        }
    }
}

impl<'a> Ends<'a, ImplicitChartR2<'a>, 1, 2> {
    /// The ends' reader for one residual × NURBS call: the march bounded
    /// by the wall's rectangle, the state's only coordinates, and ended
    /// on entering any of the node boxes `nodes`, each arc then carried
    /// on to its node's chart point in `node_at`.
    pub(crate) fn implicit(
        sys: &'a ImplicitChartR2<'a>,
        ctx: MarchContext<2>,
        wall: &'a SsiOperand<'a, f64>,
        band: Band,
        (nodes, node_at): (&'a [UvRect], &'a [(f64, f64)]),
    ) -> Self {
        Self {
            sys,
            ctx,
            exit: RectExit::chart_with(nodes),
            node_at,
            operands: Operands::Implicit {
                partner: sys.partner,
                wall,
            },
            band,
        }
    }
}

impl<const M: usize, const N: usize, S: SectionSystem<M, N>> Ends<'_, S, M, N> {
    /// **Every open branch**, each from a crossing to its partner, in the
    /// crossings' order (D9).
    ///
    /// # Errors
    ///
    /// [`SsiError::CrossingUnmatched`] for a crossing with no partner,
    /// or a march whose exit matches none; any refusal of the
    /// march, the fit or the certificate, where the Hermite candidate
    /// was refused too; and [`SsiError::ShortBranchUncertified`] where
    /// neither candidate certifies a branch too short to march or to
    /// halve to the fit's samples ([`neither`]).
    pub(crate) fn branches(
        &self,
        crossings: &[Crossing<[f64; N]>],
    ) -> Result<Vec<SsiBranch>, SsiError> {
        let n = crossings.len();
        let mut used = vec![false; n];
        let mut out = Vec::new();
        for i in 0..n {
            if used[i] {
                continue;
            }
            used[i] = true;
            let a = crossings[i];
            let nearest = (0..n)
                .filter(|&j| !used[j])
                .map(|j| (j, distance(self.sys, &a.state, &crossings[j].state)))
                .min_by(|x, y| x.1.total_cmp(&y.1));
            // With no crossing left, the branch ends at a node: marched
            // alone, with no Hermite candidate between crossings.
            let Some((j, near)) = nearest else {
                let (b, branch) = self.marched(a, crossings, &used)?;
                if b.is_some() {
                    return Err(SsiError::CrossingUnmatched { from: Some(a.at) });
                }
                out.push(branch);
                continue;
            };
            let branch = match self.hermite(a, crossings[j], near) {
                Ok(branch) => {
                    used[j] = true;
                    branch
                }
                Err(hermite) => match self.marched(a, crossings, &used) {
                    Ok((b, branch)) => {
                        if let Some(b) = b {
                            used[b] = true;
                        }
                        branch
                    }
                    Err(march) => return Err(neither(hermite, march, near, self.band)),
                },
            };
            out.push(branch);
        }
        Ok(out)
    }

    /// The marched candidate from crossing `a`: its far crossing's
    /// index (none where it ends at a node), and the branch fitted and
    /// certified.
    fn marched(
        &self,
        a: Crossing<[f64; N]>,
        crossings: &[Crossing<[f64; N]>],
        used: &[bool],
    ) -> Result<(Option<usize>, SsiBranch), SsiError> {
        let (far, states) = self.march_from(a, crossings, used)?;
        let end = match far {
            Far::Crossing(b) => {
                let (from, to) = (a.at, crossings[b].at);
                // A ring no periodic cubic fits at the band (a wall a little
                // creased at its seam, a fit out of steps) is still the arc
                // between its two crossings, and is certified as that. The
                // ring's refusal is let go: a certified arc has no place for
                // it, and where the arc refuses too, its refusal is the one
                // that says why nothing is listed.
                if self.rings(&a, &crossings[b], &states)
                    && let Ok(ring) = self.finish(&states, BranchEnd::Ring { from, to })
                {
                    return Ok((Some(b), ring));
                }
                BranchEnd::Rim { from, to }
            }
            Far::Node(k) => BranchEnd::Node {
                from: BranchTip::Rim(a.at),
                to: BranchTip::Node(k),
            },
        };
        let branch = self.finish(&states, end)?;
        // A node end uses no crossing: the caller marks `a` alone.
        Ok((
            match far {
                Far::Crossing(b) => Some(b),
                Far::Node(_) => None,
            },
            branch,
        ))
    }

    /// **Whether the arc from crossing `a` to crossing `b` goes once round
    /// a closed wall** ([`BranchEnd::Ring`]), on the 1×2 lane: the two
    /// stand on opposite sides of a channel the wall's net closes in
    /// ([`crate::spline_net_closes`]), and are one point of space
    /// (`MarchRead::RingReturn`), through which the arc runs straight on: over
    /// the longer of its two steps there, of `states`, its two directions
    /// part by nothing (`MarchRead::RingTangent`). A parting in the band is
    /// left to the fit, whose steps are finer; past it the wall is creased,
    /// and the fit would only spend its steps on the crease. Any other
    /// verdict that is not the ring's is no ring: the arc is then listed
    /// with its two ends, as it was marched.
    ///
    /// Neither verdict is what keeps a wrong ring out. The fit's certificate
    /// does: it refuses a loop through a crease, and one whose two ends are
    /// two points of the seam, as it refuses any fit that leaves the
    /// surfaces. The two spare it those steps, hundreds of spans each.
    fn rings(&self, a: &Crossing<[f64; N]>, b: &Crossing<[f64; N]>, states: &[[f64; N]]) -> bool {
        let Operands::Implicit {
            wall: super::SsiOperand::Nurbs(wall),
            ..
        } = &self.operands
        else {
            return false;
        };
        let (from, to) = (a.at.side, b.at.side);
        if from.fixed != to.fixed
            || from.end == to.end
            || !crate::spline_net_closes(wall.surface(), from.fixed, self.band)
        {
            return false;
        }
        let apart = self.sys.point(&a.state) - self.sys.point(&b.state);
        let one_point = one_sided(
            MarchRead::RingReturn,
            Margin::norm3(apart),
            self.band,
            "not shown, the branch is the arc between its two crossings, certified as that",
        );
        if one_point.answers(SizedPass::Zero).is_none() {
            return false;
        }
        let way = |x: &[f64; N], into| {
            let still = [0.0; N];
            let d = tangent(self.sys, x, (&self.ctx, self.exit), into);
            let [along, ..] = self.sys.carrier_jet(x, &d, &still, &still);
            along.normalize()
        };
        let [first, second, .., before, last] = states else {
            return false;
        };
        let step = |p, q| (self.sys.point(p) - self.sys.point(q)).norm();
        let reach = step(first, second).max(step(before, last));
        let parting = (way(&a.state, true) - way(&b.state, false)) * reach;
        let creased = one_sided(
            MarchRead::RingTangent,
            Margin::norm3(parting),
            self.band,
            "not shown, the loop is fitted, and a crease refuses its certificate",
        );
        creased.prunes(SizedPass::NonZero).is_none()
    }

    /// The march from crossing `a`, inward, to the crossing it leaves
    /// through, or to the node whose box it enters: which, and the
    /// states.
    pub(super) fn march_from(
        &self,
        a: Crossing<[f64; N]>,
        crossings: &[Crossing<[f64; N]>],
        used: &[bool],
    ) -> Result<(Far, Vec<[f64; N]>), SsiError> {
        let d = Svd::<M, N>::new(self.sys.jacobian(&a.state)).null_direction();
        let direction = if inwardness(&a.state, &d, &self.ctx, self.exit) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let trace = march(
            self.sys,
            &self.exit,
            a.state,
            self.ctx,
            StepperMode::Realized,
            direction,
            self.band,
        )?;
        let (inside, outside) = match trace.end {
            RectEnd::Left { inside, outside } => (inside, outside),
            RectEnd::Node {
                node,
                inside,
                outside,
            } => {
                let mut states = trace.states;
                self.enter(&mut states, node, (inside, outside))?;
                return Ok((Far::Node(node), states));
            }
            // A march from the wall's boundary that comes back to its
            // start without leaving: no crossing ends it.
            RectEnd::Closed => return Err(SsiError::CrossingUnmatched { from: Some(a.at) }),
        };
        let b = self.match_exit(Some(a), inside, outside, crossings, used)?;
        let mut states = trace.states;
        close_at(self.sys, &mut states, crossings[b].state);
        Ok((Far::Crossing(b), states))
    }

    /// **The crossing the locus leaves through**, on the step from
    /// `inside` to `outside`: the first crossing, on whichever side, that
    /// the locus meets going forward from `inside` within the step's
    /// reach.
    ///
    /// Nothing is read off where the step landed but its direction and
    /// its reach. Beside a corner the locus can go over one side and come
    /// back, and be past the adjoining side by the step's end, so the
    /// sides that `outside` lies beyond need not hold the exit.
    ///
    /// The locus is followed to each crossing ([`Self::followed`]). The
    /// first one met has to be the exit: where another branch has it, or
    /// the locus enters the wall there, the true exit is not among the
    /// crossings, and a later one is some other branch's end. The
    /// branch's own start is never the exit. A nearly closed branch has
    /// it ahead, past the exit: the exit is met first, and where the exit
    /// is missing the start is used, or is where the locus enters.
    ///
    /// **The follow is a filter, and the certificate decides the
    /// pairing.** A match proves nothing: the certificate refuses a branch
    /// ended at a crossing its locus does not reach.
    ///
    /// Two neighbouring branches are told apart, however near, by the
    /// surfaces' own direction along each ([`Self::arc`]). Two that run
    /// the same way by it have another between them, and are told apart
    /// where the cubic across is read ([`ARC_SAMPLES`]) and there alone.
    ///
    /// Two walls pass the filter with another end than the branch's own, and
    /// the certificate refuses it on each:
    ///
    /// - one within ε of the partner at every sample between two branches
    ///   that run the same way, wherever the one between them stands: a
    ///   slow rise and a drop just before the far branch, or just after
    ///   the near one. The far one's end is matched where the branch's own
    ///   is missing;
    /// - a saddle that passes the partner by less than ε, whose ground
    ///   between two arms is within ε of the locus and runs the same way.
    ///   The other arm's end can be met before the branch's own, though
    ///   that is listed.
    ///
    /// A cut of the follow that does not settle passes a crossing over too, so
    /// a far one can be met first where a near one was not seen: another end
    /// that the certificate refuses.
    ///
    /// The crossings are read nearest first, and none is read that stands
    /// farther than the first one met runs. So a direction that the band
    /// leaves undecided ([`Self::along`]) refuses the match wherever it
    /// could have met a crossing sooner, and nowhere else.
    ///
    /// # Errors
    ///
    /// [`SsiError::CrossingUnmatched`] where the locus meets no crossing,
    /// or meets first one it does not leave through.
    /// [`SsiError::Escalated`] where a direction read on the way is
    /// undecided, or whether the step runs forward.
    pub(crate) fn match_exit(
        &self,
        a: Option<Crossing<[f64; N]>>,
        inside: [f64; N],
        outside: [f64; N],
        crossings: &[Crossing<[f64; N]>],
        used: &[bool],
    ) -> Result<usize, SsiError> {
        // The exit lies on the locus between the two states, so within
        // the arc of the step: its chord, with the band for the ends'
        // settling.
        let slack = self.band.escalate();
        let at = self.sys.point(&inside);
        let step = self.sys.point(&outside) - at;
        let reach = 1.1 * step.norm() + slack;
        let unmatched = SsiError::CrossingUnmatched {
            from: a.map(|c| c.at),
        };
        let with = self.along(&inside, NonzeroSign::Positive)?;
        // Forward is the way the step went, read through the band like the
        // direction itself: how far the step runs along it, in metres.
        let ran = Margin::of(with.space.dot(step));
        let sense = decide_nonzero(MarchRead::StepProgress, ran, self.band)
            .map_err(|cause| TraceDecision::StepProgress.escalated(cause.erased()))?;
        let forward = match sense {
            NonzeroSign::Positive => with,
            NonzeroSign::Negative => with.back(),
        };
        let met = |state: [f64; N], to: Vec3<f64>| -> Result<Option<f64>, SsiError> {
            // A last inside state that reads past the exit by no more
            // than the band stands at it.
            if to.norm() <= slack && forward.space.dot(to) <= 0.0 && self.leaves(&state, sense)? {
                return Ok(Some(0.0));
            }
            self.followed((inside, forward), state, sense)
        };
        let mut near: Vec<_> = crossings
            .iter()
            .enumerate()
            .map(|(j, c)| (j, self.sys.point(&c.state) - at))
            .filter(|(_, to)| to.norm() <= reach)
            .collect();
        near.sort_by(|x, y| x.1.norm().total_cmp(&y.1.norm()));
        let mut first: Option<(usize, f64)> = None;
        for (j, to) in near {
            if first.is_some_and(|(_, run)| run <= to.norm()) {
                break;
            }
            if let Some(run) = met(crossings[j].state, to)?
                && first.is_none_or(|(_, least)| run < least)
            {
                first = Some((j, run));
            }
        }
        match first {
            Some((j, _)) if !used[j] && self.leaves(&crossings[j].state, sense)? => Ok(j),
            _ => Err(unmatched),
        }
    }

    /// The way the locus runs at `x`, with the surfaces' own direction
    /// where `sense` is positive and against it where it is negative.
    ///
    /// That direction is the cross product of the surfaces' normals. It
    /// turns continuously along a branch, and turns over between two
    /// neighbouring ones. Its sign is read through the band wherever it is
    /// asked ([`locus_heading`]).
    ///
    /// Nothing asks here how near the next branch is: two that close up on
    /// a side are still each their own, and the certificate decides the
    /// one that is ended there.
    ///
    /// # Errors
    ///
    /// [`SsiError::Escalated`] where the band leaves the sign undecided, at
    /// or near a touch of the surfaces, and where the state moves and the
    /// point does not, whose direction is poison.
    fn along(&self, x: &[f64; N], sense: NonzeroSign) -> Result<Way<N>, SsiError> {
        let d = Svd::<M, N>::new(self.sys.jacobian(x)).null_direction();
        let [velocity, ..] = self.sys.carrier_jet(x, &d, &[0.0; N], &[0.0; N]);
        let (space, speed) = velocity.direction_and_length();
        let way = Way {
            state: d.map(|c| c / speed),
            space,
        };
        let heading = locus_heading(self.sys, x, way.space, self.ctx.extent, self.band)?;
        Ok(if heading == sense { way } else { way.back() })
    }

    /// Whether the locus, run by `sense`, leaves the rectangles at the
    /// crossing `x`.
    ///
    /// # Errors
    ///
    /// As [`Self::along`].
    fn leaves(&self, x: &[f64; N], sense: NonzeroSign) -> Result<bool, SsiError> {
        let way = self.along(x, sense)?;
        Ok(inwardness(x, &way.state, &self.ctx, self.exit) < 0.0)
    }

    /// **The locus followed from `x`, the way `forward`, to `c`**: how
    /// far it runs, in metres, or `None` where it is not seen to run there.
    /// `forward` is the way at `x` by `sense`.
    ///
    /// A piece is followed where the cubic through its two states along
    /// the locus's tangents is on the locus and runs with it
    /// ([`Self::arc`]). One that is not is cut: its cubic's middle is
    /// settled onto the locus and the two halves read in turn, so a long
    /// step that bends is followed in shorter ones, down to the least
    /// step the march takes. Toward a crossing of another branch some
    /// piece has to leave the one for the other, and no cut puts that
    /// piece on the locus. A piece is not followed that a cut does not
    /// shorten or is too short to cut, and neither is one whose cut does not
    /// settle. The loop is bounded, for each crossing of its own, by the steps one
    /// march is given.
    ///
    /// # Errors
    ///
    /// As [`Self::along`], at `c`, at a cut and where a cubic is read.
    fn followed(
        &self,
        (x, forward): ([f64; N], Way<N>),
        c: [f64; N],
        sense: NonzeroSign,
    ) -> Result<Option<f64>, SsiError> {
        let (mut at, mut way, mut run) = (x, forward, 0.0);
        let mut ahead = vec![c];
        for _ in 0..self.ctx.max_steps {
            let Some(&to) = ahead.last() else {
                return Ok(Some(run));
            };
            let length = distance(self.sys, &at, &to);
            let end = self.along(&to, sense)?;
            match self.arc((&at, way), (&to, end), sense)? {
                None => {
                    (at, way, run) = (to, end, run + length);
                    ahead.pop();
                }
                Some(_) if length <= self.band.escalate() => return Ok(None),
                Some(middle) => {
                    let Ok(cut) = newton_refine(self.sys, middle, self.ctx.tol) else {
                        return Ok(None);
                    };
                    // Settled beside either end, it stands on that end's
                    // arc and not between the two: it cuts nothing.
                    let half = distance(self.sys, &at, &cut.state)
                        .max(distance(self.sys, &cut.state, &to));
                    if half > CUT_SHORTENS * length {
                        return Ok(None);
                    }
                    ahead.push(cut.state);
                }
            }
        }
        Ok(None)
    }

    /// Whether the cubic from `x` to `c`, along the ways the locus runs
    /// there, is a piece of one branch: the locus runs forward by `sense`
    /// at `c` and where the cubic is read, and there the cubic lies on the
    /// locus, within the ε that a state is kept to. `None` where it is, and
    /// the cubic's middle, to cut it at, where it is not.
    ///
    /// The way it runs is what tells two neighbouring branches apart however
    /// near they are. The ground between them can lie within ε of the
    /// locus for its whole breadth, but the surfaces' own direction turns
    /// over on it.
    ///
    /// # Errors
    ///
    /// As [`Self::along`], where the cubic is read on the locus.
    fn arc(
        &self,
        (x, forward): (&[f64; N], Way<N>),
        (c, end): (&[f64; N], Way<N>),
        sense: NonzeroSign,
    ) -> Result<Option<[f64; N]>, SsiError> {
        let chord = self.sys.point(c) - self.sys.point(x);
        let length = chord.norm();
        let ctrl = hermite_controls(
            (x, forward.state.map(|v| v * length)),
            (c, end.state.map(|v| v * length)),
        );
        let cubic = |t: f64| -> [f64; N] {
            let s = 1.0 - t;
            let weights = [
                s.powi(3),
                3.0 * s.powi(2) * t,
                3.0 * s * t.powi(2),
                t.powi(3),
            ];
            core::array::from_fn(|k| ctrl.iter().zip(weights).map(|(p, w)| p[k] * w).sum())
        };
        let kept = self.ctx.tol.meters();
        let ahead = |way: Way<N>| way.space.dot(chord) > 0.0;
        let middle = Ok(Some(cubic(0.5)));
        if !ahead(end) {
            return middle;
        }
        for state in ARC_SAMPLES.map(cubic) {
            let on = self.sys.residual(&state).iter().all(|r| r.abs() <= kept);
            if !on || !ahead(self.along(&state, sense)?) {
                return middle;
            }
        }
        Ok(None)
    }

    /// **A branch carried into node `node`'s box and on to the node**
    /// (C5's node end): its state where its step from `inside` toward
    /// `outside` enters the box, the chord's entry point settled onto
    /// the section, so no gap lies between its tube and the box; then
    /// samples toward the node's chart point, each half the last one's
    /// distance from it, settled onto the section; then the node's point
    /// itself. The samples stop where the section's reach across the
    /// sample, `|∇φ|` times its distance from the node, is no more than
    /// [`NODE_SETTLE_FLOOR`] times the march's tolerance (about `√(εR)`
    /// from the node, `R` the surfaces' relative curvature radius: inside
    /// it no reading at the band tells the node's arcs apart), where one
    /// does not settle nearer the node, or after [`NODE_SETTLES`].
    ///
    /// # Errors
    ///
    /// [`SsiError::StepRefinementFailed`] where the entry point does not
    /// settle onto the section, the step's chord meeting the box away
    /// from it: the branch would stop short of the box, and the gap
    /// between them is ground no tube holds.
    fn enter(
        &self,
        states: &mut Vec<[f64; N]>,
        node: usize,
        (inside, outside): ([f64; N], [f64; N]),
    ) -> Result<(), SsiError> {
        // The march ended on this chord meeting a box, so it has an entry.
        let Some((_, at)) = self.exit.entry(&inside, &outside) else {
            unreachable!("the march ended on this chord entering a node's box")
        };
        let x = super::march::newton_refine(self.sys, at, self.ctx.tol)
            .map_err(|unsettled| SsiError::StepRefinementFailed {
                mode: StepperMode::Realized.name(),
                step_meters: distance(self.sys, &inside, &at),
                unsettled,
            })?
            .state;
        close_at(self.sys, states, x);
        // The node's chart point, over the bounded coordinates; every
        // other coordinate rides with the last state (the 1×2 lane has
        // none).
        let (Some(&(nu, nv)), Some(&last)) = (self.node_at.get(node), states.last()) else {
            return Ok(());
        };
        let (i, j) = (self.exit.first, self.exit.first + 1);
        let mut centre = last;
        centre[i] = nu;
        centre[j] = nv;
        let chart = |x: &[f64; N]| libm::hypot(x[i] - nu, x[j] - nv);
        let mut prev = last;
        for _ in 0..NODE_SETTLES {
            let d = chart(&prev);
            let sq: f64 = self
                .sys
                .jacobian(&prev)
                .iter()
                .map(|row| row[i] * row[i] + row[j] * row[j])
                .sum();
            let reach = sq.sqrt() * d;
            if reach.partial_cmp(&(NODE_SETTLE_FLOOR * self.ctx.tol.meters()))
                != Some(core::cmp::Ordering::Greater)
            {
                break;
            }
            let aim =
                core::array::from_fn::<f64, N, _>(|k| geom_core::bracket_mid((centre[k], prev[k])));
            let Ok(super::march::Settle { state: y, .. }) =
                super::march::newton_refine(self.sys, aim, self.ctx.tol)
            else {
                break;
            };
            // A sample Newton carries off its halving, to the node or
            // back out, is no settle of this arc's: the march stops. No
            // fixture's Newton leaves the window, so no row pins it.
            let dy = chart(&y);
            if !(dy > 0.25 * d && dy < 0.75 * d) {
                break;
            }
            states.push(y);
            prev = y;
        }
        states.push(centre);
        Ok(())
    }

    /// **The branch through an interior `seed`**: a loop where the march
    /// closes; otherwise marched both ways, each half ending at the
    /// crossing it leaves through or at the node whose box it enters. The
    /// states, and how the branch ends.
    ///
    /// # Errors
    ///
    /// As [`Ends::branches`].
    pub(crate) fn through_seed(
        &self,
        seed: [f64; N],
        crossings: &[Crossing<[f64; N]>],
    ) -> Result<(Vec<[f64; N]>, BranchEnd), SsiError> {
        let run = |direction, ctx| {
            march(
                self.sys,
                &self.exit,
                seed,
                ctx,
                StepperMode::Realized,
                direction,
                self.band,
            )
        };
        let fwd = run(1.0, self.ctx)?;
        if let RectEnd::Closed = fwd.end {
            return Ok((fwd.states, BranchEnd::Closed));
        }
        let bwd = run(-1.0, self.ctx.rest(&fwd))?;
        let mut used = vec![false; crossings.len()];
        let mut tip =
            |end: RectEnd<N>, states: &mut Vec<[f64; N]>| -> Result<BranchTip, SsiError> {
                match end {
                    RectEnd::Left { inside, outside } => {
                        let c = self.match_exit(None, inside, outside, crossings, &used)?;
                        used[c] = true;
                        close_at(self.sys, states, crossings[c].state);
                        Ok(BranchTip::Rim(crossings[c].at))
                    }
                    RectEnd::Node {
                        node,
                        inside,
                        outside,
                    } => {
                        self.enter(states, node, (inside, outside))?;
                        Ok(BranchTip::Node(node))
                    }
                    RectEnd::Closed => Err(SsiError::CrossingUnmatched { from: None }),
                }
            };
        let mut forth = fwd.states;
        let to = tip(fwd.end, &mut forth)?;
        let mut back = bwd.states;
        let from = tip(bwd.end, &mut back)?;
        back.reverse();
        let mut states = back;
        states.extend_from_slice(&forth[1..]);
        let end = match (from, to) {
            (BranchTip::Rim(from), BranchTip::Rim(to)) => BranchEnd::Rim { from, to },
            (from, to) => BranchEnd::Node { from, to },
        };
        Ok((states, end))
    }

    /// Fit, certify and wrap a marched branch, refined where the
    /// certificate refuses it ([`refine_by_certificate`]).
    pub(crate) fn finish(
        &self,
        states: &[[f64; N]],
        end: BranchEnd,
    ) -> Result<SsiBranch, SsiError> {
        self.finished(end, |certify| {
            let marched = Marched {
                states: states.to_vec(),
                end,
            };
            refine_by_certificate(self.sys, marched, &self.ctx, self.band, certify)
        })
    }

    /// **`branch` on spans half as long** where its samples hold two gaps
    /// each ([`Finer`]), certified as [`Self::finish`] certifies it; none
    /// where no span is left to halve, or the finer carrier is refused.
    pub(crate) fn finer(&self, branch: &SsiBranch) -> Option<SsiBranch> {
        let finer = branch.finer.as_deref()?;
        self.finished(branch.end, |certify| {
            let kept = (finer, branch.end);
            refine_finer(self.sys, kept, &self.ctx, self.band, certify)
        })
        .ok()
    }

    /// The branch `refined` certifies, handed the lane's certificate.
    fn finished(
        &self,
        end: BranchEnd,
        refined: impl FnOnce(
            &mut dyn FnMut(Candidate<'_, N>, certify::Limbs) -> Result<Imaged, certify::Located>,
        ) -> Result<(Imaged, Option<Finer>), SsiError>,
    ) -> Result<SsiBranch, SsiError> {
        let march_tol = seam_tol(self.ctx.tol, self.band)?;
        let ((pa, pb, locus), finer) = refined(&mut |Candidate { states, fitted, .. }, limbs| {
            let fitted = fitted.clone().on_grid(self.sys.grid())?;
            // A node end's grading climbs while the tube's
            // transversality enclosure is decided a sliver or left
            // undecided across the band (Self::graded); every other
            // refusal, an in-band clearance's escalation among them,
            // stands at once.
            let mut level = 0;
            loop {
                let carrier = self.graded((end, level), states, fitted.net.clone())?;
                let carrier = on_grid(self.sys, &carrier)?;
                // question-mark: not-a-search — a grade inserts knots into the carrier,
                //   evaluation-invariant in ℝ, so every grade's carrier is one curve and a
                //   refusal of its image (a foot path not followed, an image that misses) is
                //   that curve's, not the grade's; the grades climb for limb 3's
                //   transversality alone, and every other refusal stands at once, as main's
                //   `graded` did.
                let images = self.operands.images(&carrier, self.band)?;
                // Only a node end is graded, so a loop's net is its
                // fit's own, and its certificate is taken on that.
                let carrier = match end {
                    BranchEnd::Closed | BranchEnd::Ring { .. } => fitted.clone().carrier(),
                    _ => Curve3::Nurbs(std::sync::Arc::new(carrier)),
                };
                let read = |(pa, pb): &Pcurves| {
                    let lane = self.operands.lane(pa.as_ref(), pb.as_ref())?;
                    branch_limbs(carrier, lane, self.ctx.extent, self.band, limbs)
                };
                let settled = match limbs {
                    certify::Limbs::All => images.settle(read),
                    // Limb 3 alone certifies no image.
                    certify::Limbs::Tube => {
                        let images = images.uncertified();
                        read(&images).map(|locus| (images, locus))
                    }
                };
                match settled {
                    Ok(((pa, pb), locus)) => return Ok((pa, pb, locus)),
                    Err(certify::Located { error, .. })
                        if grades_on(&error)
                            && matches!(end, BranchEnd::Node { .. })
                            && level + 1 < NODE_GRADE_LEVELS =>
                    {
                        level += 1;
                    }
                    Err(refused) => return Err(refused),
                }
            }
        })?;
        Ok(SsiBranch {
            finer: finer.map(std::sync::Arc::new),
            ..SsiBranch::of(proved(locus), end, (pa, pb), march_tol)
        })
    }

    /// **A fitted carrier graded toward its node ends**, at grade `level`:
    /// knots inserted into the carrier (evaluation-invariant in ℝ), which
    /// its wall images are then built on, at
    /// `t_n ± L·rᵏ` from each node end `t_n`, `L` the domain's length and
    /// `r = 1 − 1/(3·2^level)`, and [`NODE_GRADE_FINE`] grades finer
    /// within [`NODE_FINE_CHORDS`] of the states' last chord of the node,
    /// until the span at the end is no longer against the domain than
    /// that chord is against the arc's chart length.
    ///
    /// Limb 3 encloses the transverse gradient over each window of its
    /// tube, a run of spans whose hull stays within its graded pad
    /// ([`super::certify::chart_tube`]), so a window is no narrower than
    /// its widest span and a run no wider than a span its pad would hold.
    /// Near a node that is about the Hessian times the window's distance
    /// from the node, and its spread about the Hessian times the window's
    /// width, so one span from the side to the box straddles wherever the
    /// node's lines are not the chart's axes. A span `1 − r` of its
    /// distance from the node keeps the spread a share of the value that
    /// halves with each level: the first level suits lines far apart,
    /// and lines nearer each other take more ([`Self::finish`] climbs
    /// them where the tube straddles; D9, a fixed rule, at most
    /// [`NODE_GRADES`] knots an end).
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] where the knot insertion
    /// refuses, which these interior knots never make it do.
    fn graded(
        &self,
        at: (BranchEnd, u32),
        states: &[[f64; N]],
        carrier: NurbsCurve3<f64>,
    ) -> Result<NurbsCurve3<f64>, SsiError> {
        let chord = |a: &[f64; N], b: &[f64; N]| libm::hypot(b[0] - a[0], b[1] - a[1]);
        graded_toward_nodes(carrier, at, states, chord)
    }

    /// The certificate on a carrier and its wall images, and the branch.
    fn certified(
        &self,
        carrier: NurbsCurve3<f64>,
        end: BranchEnd,
        march_tol: f64,
    ) -> Result<SsiBranch, SsiError> {
        let carrier = on_grid(self.sys, &carrier)?;
        let images = self
            .operands
            .images(&carrier, self.band)
            .map_err(|located| located.error)?;
        self.certified_with(carrier, images, end, march_tol)
    }

    /// **The certificate on a carrier that was read, and not fitted here**: a
    /// stretch of a branch, which ends where the carrier does.
    ///
    /// # Errors
    ///
    /// The march tolerance's refusal, the images' and the certificate's.
    pub(crate) fn certified_as_printed(
        &self,
        carrier: NurbsCurve3<f64>,
    ) -> Result<SsiBranch, SsiError> {
        let march_tol = seam_tol(self.ctx.tol, self.band)?;
        self.certified(carrier, BranchEnd::Cut, march_tol)
    }

    /// **The certificate on a row known in advance**, and the branch:
    /// the row's pcurve on the wall is its side's own line
    /// ([`KnownRow`]), which nothing images.
    pub(crate) fn certified_row(
        &self,
        known: KnownRow,
        end: BranchEnd,
        march_tol: f64,
    ) -> Result<SsiBranch, SsiError> {
        let (carrier, line) = known.into_parts();
        let carrier = on_grid(self.sys, &carrier)?;
        let images = Proposed::unsearched((None, Some(line)));
        self.certified_with(carrier, images, end, march_tol)
    }

    /// The three limbs on a carrier with its images, and the branch.
    fn certified_with(
        &self,
        carrier: NurbsCurve3<f64>,
        images: Proposed<Pcurves>,
        end: BranchEnd,
        march_tol: f64,
    ) -> Result<SsiBranch, SsiError> {
        let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
        let ((pa, pb), locus) = images.settle(|(pa, pb)| {
            let lane = self.operands.lane(pa.as_ref(), pb.as_ref())?;
            LocusCertificate::searched(carrier, lane, self.ctx.extent, self.band)
                .map_err(|located| located.error)
        })?;
        Ok(SsiBranch::of(locus, end, (pa, pb), march_tol))
    }

    /// **The Hermite candidate**: the cubic from `a` to `b`
    /// through their tangents, each scaled to the ends' distance: the
    /// carrier is the
    /// Bézier through the system's images of the control states. A
    /// plane's chart is affine, so where the system reads its point on a
    /// plane's chart the carrier is that chart's image of its own
    /// Bézier, exactly; through a NURBS chart it is a candidate like the
    /// march's, which the certificate decides.
    ///
    /// # Errors
    ///
    /// The march tolerance's refusal ([`seam_tol`]), the transversality
    /// decision's at either end, as the march's at a state
    /// ([`decide_transversality`]), and the certificate's refusal of the
    /// candidate, after any of which the caller marches.
    pub(super) fn hermite(
        &self,
        a: Crossing<[f64; N]>,
        b: Crossing<[f64; N]>,
        length: f64,
    ) -> Result<SsiBranch, SsiError> {
        let march_tol = seam_tol(self.ctx.tol, self.band)?;
        for x in [&a.state, &b.state] {
            let sigma = Svd::<M, N>::new(self.sys.jacobian(x)).sigma_min();
            // question-mark: not-a-search — hermite reads both end states' transversality.
            decide_transversality(self.sys, x, sigma, self.ctx.extent, self.band)?;
        }
        let ta = tangent(self.sys, &a.state, (&self.ctx, self.exit), true);
        let tb = tangent(self.sys, &b.state, (&self.ctx, self.exit), false);
        let va = ta.map(|v| v * length / self.sys.tangent_speed(&a.state, &ta));
        let vb = tb.map(|v| v * length / self.sys.tangent_speed(&b.state, &tb));
        let ctrl = hermite_controls((&a.state, va), (&b.state, vb));
        let bezier = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3);
        let built = (|| {
            let carrier = NurbsCurve3::new(
                bezier()?,
                ctrl.iter().map(|s| self.sys.point(s)).collect(),
                vec![1.0; 4],
            )?;
            Ok::<_, geom_core::spline::SplineError>(carrier)
        })();
        let Ok(carrier) = built else {
            // A non-finite tangent scale: the certificate has nothing to
            // decide.
            return Err(SsiError::HermiteCandidate {
                what: "it is not a finite cubic",
            });
        };
        let end = BranchEnd::Rim {
            from: a.at,
            to: b.at,
        };
        let branch = self.certified(carrier, end, march_tol)?;
        // Two crossings at one point of space (the two sides of a closed
        // chart's seam, where a branch leaves it and comes back) are no
        // distance apart: the candidate between them is a point, which
        // the certificate passes on either side of the seam, and it is
        // no branch.
        let (from, to) = (
            self.operands.chart_points(&a.state),
            self.operands.chart_points(&b.state),
        );
        let runs = [&branch.pcurve_a, &branch.pcurve_b]
            .into_iter()
            .zip(from.into_iter().zip(to))
            .all(|(image, ends)| {
                let (Some(image), (Some(from), Some(to))) = (image, ends) else {
                    return true;
                };
                runs_between(image, from, to)
            });
        if !runs {
            return Err(SsiError::HermiteCandidate {
                what: HERMITE_IMAGE_ENDS,
            });
        }
        Ok(branch)
    }
}

/// **Whether a candidate's wall image runs from its own crossing's chart
/// point to the far crossing's**: its start no farther, in the chart,
/// from `from` than from `to`, and its end no farther from `to` than
/// from `from`. A chart reading, with no threshold: it asks nothing of
/// seams as such, and is false wherever an end of the image stands
/// nearer the other crossing's chart point than its own (a point
/// candidate between a seam's two sides, whichever side its image stands
/// on; a collapsed side's two readings of one point likewise).
fn runs_between(image: &NurbsCurve2<f64>, from: Point2<f64>, to: Point2<f64>) -> bool {
    let (t0, t1) = image.knot_values().domain();
    let (start, stop) = (image.eval(t0), image.eval(t1));
    (start - from).norm() <= (start - to).norm() && (stop - to).norm() <= (stop - from).norm()
}

/// What the Hermite candidate's refusal says where its wall image does
/// not run from its own crossing's chart point to the other's
/// ([`runs_between`]).
pub(crate) const HERMITE_IMAGE_ENDS: &str =
    "its wall image does not run from its crossing's chart point to the far crossing's";

/// **`carrier` graded toward its node ends**, at the level given: knots
/// inserted ([`node_grades`], at most [`NODE_GRADES`] an end) by the
/// lengths `chord` reads between the branch's `samples`. The carrier as it
/// is with no node end, or none to insert.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`] where the knot insertion refuses,
/// which these interior knots never make it do.
pub(crate) fn graded_toward_nodes<P>(
    carrier: NurbsCurve3<f64>,
    (end, level): (BranchEnd, u32),
    samples: &[P],
    chord: impl Fn(&P, &P) -> f64,
) -> Result<NurbsCurve3<f64>, SsiError> {
    let (BranchEnd::Node { from, to }, [a0, a1, ..], [.., b0, b1]) = (end, samples, samples) else {
        return Ok(carrier);
    };
    let length: f64 = samples.windows(2).map(|w| chord(&w[0], &w[1])).sum();
    let add = node_grades(
        (from, to),
        level,
        &carrier.knot_values().breakpoints().collect::<Vec<_>>(),
        ([chord(a0, a1), chord(b0, b1)], length),
        (NODE_GRADES, carrier.degree()),
    );
    if add.is_empty() {
        return Ok(carrier);
    }
    // Values strictly inside the domain, none laid more often than the
    // degree less two, on a fit whose own knots are simple and on unit
    // weights: the insertion has no refusal to give, and one that came
    // would be a defect of the knot algebra, named rather than dropped.
    let refused = |_| SsiError::UnsupportedCertificate {
        what: "the node grading's knot insertion refused its interior knots",
    };
    carrier.refine_knots(&add).map_err(refused)
}

/// **The knots that grade a carrier toward its node ends**, at grade
/// `level` ([`Ends::graded`]'s rule, on any lane): at `t_n ± L·rᵏ` from
/// each node end `t_n` of the domain `breaks` cut, `L` its length and
/// `r = 1 − 1/(3·2^level)`, [`NODE_GRADE_FINE`] grades finer within
/// [`NODE_FINE_CHORDS`] of the last chord of the node, until the span at
/// the end is no longer against the domain than that chord, of the
/// states' two end chords `last`, is against the arc's `length`, nor than
/// the spline's own span there, at most
/// `most` knots toward each end. Sorted, strictly inside the domain;
/// empty with no node end.
///
/// The knot nearest the node, one of `breaks` or a graded one, is laid as
/// often as leaves a spline of `degree` C² there, and every other once
/// (each of `breaks` is a simple knot already). The span beyond it has a
/// control point at the mean of the `degree` knots after its own, which
/// are the node's end but for these: with one, a quintic's hull there
/// would reach four fifths of the way from that knot to the node.
pub(crate) fn node_grades(
    (from, to): (BranchTip, BranchTip),
    level: u32,
    breaks: &[f64],
    (last, length): ([f64; 2], f64),
    (most, degree): (usize, usize),
) -> Vec<f64> {
    let (Some(&t0), Some(&t1)) = (breaks.first(), breaks.last()) else {
        return Vec::new();
    };
    let ratio_at = |level: u32| 1.0 - 1.0 / (3.0 * f64::from(1_u32 << level.min(16)));
    let (coarse, fine) = (ratio_at(level), ratio_at(level + NODE_GRADE_FINE));
    let mut add: Vec<f64> = Vec::new();
    let mut nearest: Vec<f64> = Vec::new();
    for (tip, t_end, sense, last) in [(from, t0, 1.0, last[0]), (to, t1, -1.0, last[1])] {
        if !matches!(tip, BranchTip::Node(_)) || !(last > 0.0 && length > last) {
            continue;
        }
        // The spline's own break nearest the end.
        let own = if sense > 0.0 {
            breaks.get(1)
        } else {
            breaks.get(breaks.len().wrapping_sub(2))
        };
        let own = own.filter(|t| t0 < **t && **t < t1);
        let off = |t: &f64| (t - t_end).abs();
        // Spans shrink by `ratio` toward the end until their share of
        // the domain is the last chord's, from the sample nearest the
        // node to the node, of the arc's, or the spline's own end span's
        // where that is less: its breaks halve toward the end, and a
        // hull over spans that double holds points far apart in scale.
        let floor = own.map_or(last / length, |t| (last / length).min(off(t) / (t1 - t0)));
        let near = NODE_FINE_CHORDS * floor;
        let mut share = coarse;
        for _ in 0..most {
            if share <= floor {
                break;
            }
            add.push(t_end + sense * (t1 - t0) * share);
            share *= if share > near { coarse } else { fine };
        }
        nearest.extend(
            own.into_iter()
                .chain(add.last())
                .min_by(|a, b| off(a).total_cmp(&off(b))),
        );
    }
    add.sort_by(f64::total_cmp);
    add.dedup();
    add.retain(|t| !breaks.contains(t));
    nearest.dedup();
    for t in nearest {
        add.extend(core::iter::repeat_n(t, degree.saturating_sub(3)));
    }
    add.retain(|&t| t0 < t && t < t1);
    add.sort_by(f64::total_cmp);
    add
}

/// **Whether a node end's grading climbs on `error`**
/// ([`Ends::finish`]): the tube's transversality enclosure decided a
/// sliver or left undecided across the band. Every other refusal, an
/// in-band clearance's escalation among them, stands at once.
pub(crate) fn grades_on(error: &SsiError) -> bool {
    matches!(error, SsiError::TubeStraddles { .. }) || error.tube_enclosure_undecided()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Indeterminate, MarginDiag};

    use super::{NODE_GRADES, close_at, neither, node_grades, runs_between};
    use crate::recourse::{Classified, Refused};
    use crate::ssi::march::tests::FixedSpeedR3;
    use crate::ssi::section::BandVerdict;
    use crate::ssi::{BranchBound, SsiError, SsiLimb, TraceDecision};

    /// **The knot nearest a node is laid `degree − 2` times and every
    /// other once**, so a graded spline stays C² there: a cubic's grading
    /// is simple, and a quintic's is the cubic's with that one knot three
    /// times. Where the spline has a break of its own nearer, the grades
    /// reach down to it and it is the one repeated. An end that is no node
    /// is not graded.
    #[test]
    fn a_grading_repeats_the_knot_nearest_the_node_alone() {
        use crate::ssi::BranchTip;
        let graded = |to, breaks: &[f64], degree| {
            let tips = (BranchTip::Node(0), to);
            node_grades(tips, 0, breaks, ([1e-3; 2], 1.0), (NODE_GRADES, degree))
        };
        let grades = |to, degree| graded(to, &[0.0, 0.5, 1.0], degree);
        let cubic = grades(BranchTip::Cut, 3);
        assert!(
            cubic.len() > 4 && cubic.windows(2).all(|w| w[0] < w[1]),
            "{cubic:?}"
        );
        let mut quintic = grades(BranchTip::Cut, 5);
        assert_eq!(quintic[..3], [cubic[0]; 3]);
        quintic.drain(..2);
        assert_eq!(quintic, cubic);
        let own = graded(BranchTip::Cut, &[0.0, 1e-4, 0.5, 1.0], 5);
        assert_eq!(own[..2], [1e-4; 2]);
        assert!(own[2] > 1e-4 && own[2] < 2e-4, "{own:?}");
        assert!(
            own[2..]
                .windows(2)
                .all(|w| w[0] < w[1] && w[1] <= 1.6 * w[0])
        );
        let both = grades(BranchTip::Node(1), 5);
        assert_eq!(both[both.len() - 3..], [both[both.len() - 1]; 3]);
    }

    /// **A candidate's image runs from its own crossing's chart point to
    /// the far one's, read at both ends.** A point image standing at
    /// either crossing's chart point (a seam's two sides, a period apart)
    /// does not: at the far crossing's it fails at its start, at its own
    /// at its end. An image from the one to the other does, and so does
    /// one whose crossings share a chart point.
    ///
    /// Red against: the reading at the start alone (the point at its own
    /// crossing passes), or at the end alone.
    #[test]
    fn an_image_runs_between_its_crossings_only_from_its_own_to_the_far_one() {
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;
        let line = |a: Point2<f64>, b: Point2<f64>| {
            let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            NurbsCurve2::new(k, vec![a, b], vec![1.0; 2]).unwrap()
        };
        let (from, to) = (Point2::new(0.0, 0.5), Point2::new(1.0, 0.5));
        assert!(runs_between(&line(from, to), from, to));
        assert!(
            !runs_between(&line(to, to), from, to),
            "a point at the far one"
        );
        assert!(
            !runs_between(&line(from, from), from, to),
            "a point at its own"
        );
        assert!(!runs_between(&line(to, from), from, to), "run backwards");
        assert!(
            runs_between(&line(from, from), from, from),
            "one chart point"
        );
    }

    /// **A Hermite candidate that was no branch leaves the march's
    /// refusal as read**: it is never the limb of a short branch, whose
    /// length the crossings' distance would misstate.
    #[test]
    fn a_candidate_that_was_no_branch_leaves_the_marchs_refusal() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let hermite = || SsiError::HermiteCandidate {
            what: super::HERMITE_IMAGE_ENDS,
        };
        let march = SsiError::StepCollapsed {
            mode: "march",
            step_meters: 1e-12,
            speed: 1.0,
        };
        let got = neither(hermite(), march, 0.0, band);
        assert!(matches!(got, SsiError::StepCollapsed { .. }), "{got:?}");
    }

    /// **A node end grades on the tube's failure to read it, and on
    /// nothing else of the tube's** ([`super::grades_on`]): a sliver and
    /// an enclosure left undecided across the band climb, an in-band
    /// clearance's escalation stands. Red under a fold of every tube
    /// escalation into the climb.
    #[test]
    fn a_node_end_grades_only_on_the_tubes_failure_to_read_it() {
        use super::grades_on;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let escalated = |predicate| SsiError::CertificateEscalated {
            limb: SsiLimb::Tube,
            cause: Indeterminate {
                margin: MarginDiag::value(5e-9),
                band,
                predicate,
                terminal_sliver: false,
            },
        };
        let sliver = SsiError::TubeStraddles {
            verdict: Refused::of(
                geom_core::Decided {
                    sign: geom_core::Sign::Zero,
                    margin: MarginDiag::value(5e-10),
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                },
                band,
            )
            .unwrap(),
            boxes: 4,
            stop: None,
        };
        assert!(grades_on(&sliver));
        assert!(grades_on(&escalated(
            crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddle.erased()
        )));
        assert!(grades_on(&escalated(
            crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddleEnd.erased()
        )));
        assert!(!grades_on(&escalated(
            crate::ssi::certify::SectionLimbRead::TubeTransversality.erased()
        )));
    }

    /// **A branch neither candidate certifies is short only where its
    /// length is.** The march's sized refusal carries the Hermite's.
    /// Beside a march whose step fell in the band, decided or undecided,
    /// a branch whose ends lie 3e-8 apart, a fifth of which falls in the
    /// band, is the sized refusal in that distance, carrying the
    /// Hermite's; one whose ends lie a metre apart is the step's refusal,
    /// carrying the Hermite's and the step's verdict, never a branch
    /// length. The Hermite's transversality decision at an end stands
    /// over a march that could not step. Beside a tangency, an undecided
    /// transversality, an undecided step on a margin that is no number,
    /// or a certificate's refusal, the march's refusal is returned.
    #[test]
    fn a_branch_is_sized_short_only_where_its_length_is() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = |margin| Indeterminate {
            margin,
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let limb = || SsiError::CertificateLimb {
            limb: SsiLimb::OnLocus,
            margin: MarginDiag::value(3e-9),
        };
        let step = |margin| SsiError::Escalated {
            decision: TraceDecision::StepProgress,
            cause: cause(margin),
        };
        let collapsed = || SsiError::StepCollapsed {
            mode: "realized",
            step_meters: 6e-10,
            speed: 1.0,
        };
        let march_again = |what: &str| {
            if what == "the step collapsed" {
                collapsed()
            } else {
                step(MarginDiag::value(6e-9))
            }
        };
        for (what, march, refused) in [
            ("the step collapsed", collapsed(), true),
            ("the step undecided", step(MarginDiag::value(6e-9)), false),
        ] {
            let e = neither(limb(), march, 1.0, band);
            let SsiError::MarchStepInBand {
                limb: ref hermite,
                ref verdict,
            } = e
            else {
                panic!("{what}: the step's refusal, got {e:?}");
            };
            assert!(
                matches!(**hermite, SsiError::CertificateLimb { .. }),
                "{what}: the Hermite's refusal in it: {hermite:?}"
            );
            assert_eq!(
                matches!(verdict, BandVerdict::Refused(_)),
                refused,
                "{what}: the step's verdict {verdict:?}"
            );
            let e = neither(limb(), march_again(what), 3e-8, band);
            assert!(
                matches!(
                    &e,
                    SsiError::ShortBranchUncertified {
                        length,
                        limb: Some(_),
                        bounded_by: BranchBound::Wall,
                        ..
                    } if *length == 3e-8
                ),
                "{what}, ends 3e-8 apart: the sized refusal in their distance, got {e:?}"
            );
        }
        let marched_short = SsiError::ShortBranchUncertified {
            length: 1.5e-8,
            limb: None,
            verdict: BandVerdict::Undecided(cause(MarginDiag::value(7e-9))),
            bounded_by: BranchBound::Wall,
        };
        let e = neither(limb(), marched_short, 1.0, band);
        assert!(
            matches!(
                &e,
                SsiError::ShortBranchUncertified {
                    length,
                    limb: Some(_),
                    ..
                } if *length == 1.5e-8
            ),
            "the march's states too short to halve: theirs, the Hermite's in it: {e}"
        );
        let tangency = SsiError::TransversalityBand {
            sin_theta: 5e-10,
            arm: 1.0,
            lever: crate::ssi::PointLever::Extent,
            sigma_min: 5e-10,
            verdict: Refused::Zero(Classified {
                margin: MarginDiag::value(5e-10),
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            }),
        };
        for (what, march) in [
            ("a tangency", tangency),
            (
                "an undecided transversality",
                SsiError::Escalated {
                    decision: TraceDecision::Transversality,
                    cause: cause(MarginDiag::value(5e-9)),
                },
            ),
            ("an invalid step margin", step(MarginDiag::INVALID)),
            ("a certificate's refusal", limb()),
        ] {
            let e = neither(limb(), march, 1.0, band);
            assert!(
                !matches!(
                    e,
                    SsiError::ShortBranchUncertified { .. } | SsiError::MarchStepInBand { .. }
                ),
                "{what}: the march's refusal, got {e}"
            );
        }
        let far_end = SsiError::Escalated {
            decision: TraceDecision::Transversality,
            cause: cause(MarginDiag::value(5e-9)),
        };
        let e = neither(far_end, collapsed(), 3e-9, band);
        assert!(
            matches!(
                e,
                SsiError::Escalated {
                    decision: TraceDecision::Transversality,
                    ..
                }
            ),
            "the Hermite's far end undecided beside a collapsed step: the far end's, got {e}"
        );
    }

    /// **A last state short of its end gives way to it.** Five states
    /// 0.2 apart up the `x` axis, the last `0.8`, end at `0.8 + δ`: a last
    /// state nearer the end than half its own step (δ from 1e-11 to
    /// 0.099) is dropped, so the fit never reads a final chord far
    /// shorter than the steps before it; one half a step or more short
    /// (δ 0.1, 0.15) is kept. A march of fewer states than the cubic
    /// needs keeps every one.
    #[test]
    fn a_last_state_short_of_its_end_gives_way_to_it() {
        let sys = FixedSpeedR3::at_speed(1.0);
        let marched =
            |n: usize| -> Vec<[f64; 3]> { (0..n).map(|i| [0.2 * i as f64, 0.0, 0.0]).collect() };
        for (delta, kept) in [
            (1e-11, false),
            (1e-6, false),
            (1e-3, false),
            (0.099, false),
            (0.1, true),
            (0.15, true),
        ] {
            let mut states = marched(5);
            let end = [0.8 + delta, 0.0, 0.0];
            close_at(&sys, &mut states, end);
            let want = if kept { 6 } else { 5 };
            assert_eq!(states.len(), want, "δ = {delta:e}: {states:?}");
            assert_eq!(states.last(), Some(&end), "δ = {delta:e}: ends at its end");
            assert_eq!(
                states[states.len() - 2][0] == 0.8,
                kept,
                "δ = {delta:e}: the last state kept"
            );
        }
        let mut short = marched(3);
        close_at(&sys, &mut short, [0.4 + 1e-9, 0.0, 0.0]);
        assert_eq!(short.len(), 4, "three states and the end: {short:?}");
    }

    /// The flat unit wall, and one the same over the chart but raised to
    /// the height `x² − w² + k·(1 − y)` about its middle column, whose
    /// level cut is two arms `2w` apart on `y = 1`.
    fn walls(w: f64, k: f64) -> [geom::NurbsSurface<f64>; 2] {
        use geom_core::spline::KnotVector;
        let ku = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = |height: &dyn Fn(usize, f64) -> f64| {
            let control = (0..6)
                .map(|n| {
                    let (i, y) = (n / 2, f64::from(u8::from(n % 2 == 1)));
                    let x = [0.0, 0.5, 1.0][i];
                    geom_core::Point3::new(x, y, height(i, y))
                })
                .collect();
            geom::NurbsSurface::new(ku(), kv(), control, vec![1.0; 6]).unwrap()
        };
        // `(x − ½)²`'s own controls are ¼, −¼, ¼.
        let square = [0.25, -0.25, 0.25];
        [
            net(&|_, _| 0.0),
            net(&|i, y| square[i] - w * w + k * (1.0 - y)),
        ]
    }

    /// The crossing at the chart point `(u, v)`; where it is told to lie
    /// is the refusal's word alone, and tells one crossing from another.
    fn crossing(state: [f64; 2]) -> super::Crossing<[f64; 2]> {
        use crate::ssi::ChartAxis;
        use crate::ssi::boundary::{BoundaryChart, BoundaryPoint, ChartEnd, ChartSide};
        super::Crossing {
            at: BoundaryPoint {
                chart: BoundaryChart::First,
                side: ChartSide {
                    fixed: ChartAxis::V,
                    end: ChartEnd::High,
                },
                t: state[0],
            },
            state,
        }
    }

    /// A march over the whole unit chart at ε = 1e-9.
    fn context() -> crate::ssi::march::MarchContext<2> {
        crate::ssi::march::MarchContext {
            domain: [[0.0, 1.0], [0.0, 1.0]],
            extent: 1.0,
            tol: crate::ssi::march::MarchTol::of(band()),
            max_steps: 4096,
            spent: Default::default(),
        }
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The crossing the exit from `inside` to `outside` is matched to, on
    /// the section of `partner` and `wall`, for a branch from the first
    /// of `crossings` where `inside` is that crossing.
    fn matched(
        on: (&geom::Surface<f64>, &geom::NurbsSurface<f64>),
        step: ([f64; 2], [f64; 2]),
        crossings: &[[f64; 2]],
        used: &[bool],
    ) -> Option<usize> {
        match matching(on, step, crossings, used) {
            Ok(j) => Some(j),
            Err(SsiError::CrossingUnmatched { .. } | SsiError::Escalated { .. }) => None,
            Err(other) => panic!("{other:?}"),
        }
    }

    /// [`matched`], with the refusal it ends in.
    fn matching(
        (partner, wall): (&geom::Surface<f64>, &geom::NurbsSurface<f64>),
        (inside, outside): ([f64; 2], [f64; 2]),
        crossings: &[[f64; 2]],
        used: &[bool],
    ) -> Result<usize, SsiError> {
        let sys = crate::ssi::system::ImplicitChartR2::new(partner, wall);
        let operand = crate::ssi::SsiOperand::Analytic(partner);
        let ends = super::Ends::implicit(&sys, context(), &operand, band(), (&[], &[]));
        let crossings: Vec<_> = crossings.iter().map(|&c| crossing(c)).collect();
        let from = crossings.first().copied().filter(|c| c.state == inside);
        ends.match_exit(from, inside, outside, &crossings, used)
    }

    /// A circle of radius ¾ over the flat wall that goes over the side
    /// `v = high` beside a corner by `rise`, its top `beside` from the
    /// corner; the wall's four corners by its two reflections.
    struct Dip {
        rise: f64,
        beside: f64,
        flip: [bool; 2],
    }

    impl Dip {
        const RADIUS: f64 = 0.75;

        fn cylinder(&self) -> geom::Surface<f64> {
            let [x, y] = self.place([self.beside, 1.0 + self.rise - Self::RADIUS]);
            geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    geom_core::Point3::new(x, y, 0.0),
                    geom_core::Vec3::new(0.0, 0.0, 1.0),
                    geom_core::Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(Self::RADIUS, geom_core::Tol::witness()),
            }
        }

        fn place(&self, at: [f64; 2]) -> [f64; 2] {
            core::array::from_fn(|k| if self.flip[k] { 1.0 - at[k] } else { at[k] })
        }

        /// The circle's point `along` past its top toward the corner.
        fn at(&self, along: f64) -> [f64; 2] {
            let drop = Self::RADIUS - (Self::RADIUS * Self::RADIUS - along * along).sqrt();
            self.place([self.beside - along, 1.0 + self.rise - drop])
        }

        /// Its two crossings of `v = high`, the exit first, and its
        /// crossing of `u = low`.
        fn crossings(&self) -> [[f64; 2]; 3] {
            let half = (self.rise * (2.0 * Self::RADIUS - self.rise)).sqrt();
            let on_side = |along: f64| self.place([self.beside - along, 1.0]);
            let mut last = self.at(self.beside);
            last[0] = self.place([0.0, 0.0])[0];
            [on_side(-half), on_side(half), last]
        }
    }

    const CORNERS: [[bool; 2]; 4] = [[false, false], [true, false], [false, true], [true, true]];

    /// **A step that goes over one side and ends past the adjoining one
    /// leaves by the side it went over first**, at each of the wall's
    /// corners: where the locus comes back to the first side only past
    /// the corner, so that its one crossing there is not on the side the
    /// step's end lies beyond; and where it comes back before the corner,
    /// so that the side the step's end lies beyond has a crossing too,
    /// which is a later branch's.
    ///
    /// Red against: the crossing looked for on the sides the step's end
    /// lies beyond.
    #[test]
    fn an_exit_beside_a_corner_is_the_side_the_locus_went_over() {
        let [flat, _] = walls(0.0, 0.0);
        for flip in CORNERS {
            let past = Dip {
                rise: 1e-7,
                beside: 1e-4,
                flip,
            };
            let step = (past.at(-1.2e-3), past.at(5e-4));
            assert!(past.place(step.1)[0] < 0.0 && past.place(step.1)[1] < 1.0);
            let [exit, ..] = past.crossings();
            let on = (&past.cylinder(), &flat);
            assert_eq!(matched(on, step, &[exit], &[false]), Some(0), "{flip:?}");

            let before = Dip {
                rise: 1e-7,
                beside: 6e-4,
                flip,
            };
            let step = (before.at(-1.2e-3), before.at(9e-4));
            let on = (&before.cylinder(), &flat);
            let [exit, back, last] = before.crossings();
            let all = [last, back, exit];
            assert_eq!(matched(on, step, &all, &[false; 3]), Some(2), "{flip:?}");
        }
    }

    /// **A step whose exit is not among the crossings is matched to none
    /// of the later ones**: where the locus's first crossing past `inside`
    /// enters the wall, or is used, the exit is missing. Nor is it matched
    /// to a crossing the locus does not reach, or reaches past the step.
    ///
    /// Red against: the first crossing taken without asking whether the
    /// locus leaves there, or passed over where it does not.
    #[test]
    fn an_exit_missing_from_the_crossings_is_refused() {
        let [flat, _] = walls(0.0, 0.0);
        for flip in CORNERS {
            let dip = Dip {
                rise: 1e-7,
                beside: 6e-4,
                flip,
            };
            let on = (&dip.cylinder(), &flat);
            let step = (dip.at(-1.2e-3), dip.at(9e-4));
            let [exit, back, last] = dip.crossings();
            assert_eq!(matched(on, step, &[back, last], &[false; 2]), None);
            assert_eq!(matched(on, step, &[exit, last], &[true, false]), None);
            let off = dip.place([dip.beside + 2e-4, 1.0]);
            assert_eq!(matched(on, step, &[off], &[false]), None, "off the locus");
            let short = (step.0, dip.at(-1.0e-3));
            assert_eq!(matched(on, short, &[exit], &[false]), None, "past the step");
        }
    }

    /// **A step that bends far off its own cubic is followed in shorter
    /// ones**: most of a radius each way over a side and back, its
    /// exit found among all three of the circle's crossings, and refused
    /// where it is missing.
    ///
    /// Red against: a cubic off the locus read as a crossing not met.
    #[test]
    fn a_long_bent_step_is_followed_to_its_exit() {
        let [flat, _] = walls(0.0, 0.0);
        for flip in CORNERS {
            let dip = Dip {
                rise: 0.1,
                beside: 0.45,
                flip,
            };
            let on = (&dip.cylinder(), &flat);
            let step = (dip.at(-0.48), dip.at(0.48));
            let [exit, back, last] = dip.crossings();
            assert_eq!(matched(on, step, &[last, back, exit], &[false; 3]), Some(2));
            assert_eq!(matched(on, step, &[last, back], &[false; 2]), None);
        }
    }

    /// **A branch's own start is no crossing it meets**, though its last
    /// state inside is that crossing; and a last state past its exit by
    /// less than the two's settling stands at it.
    #[test]
    fn an_exit_is_matched_from_the_start_and_from_the_exit_itself() {
        let [flat, _] = walls(0.0, 0.0);
        for flip in CORNERS {
            // The circle comes back over the side and leaves by the next.
            let dip = Dip {
                rise: 1e-7,
                beside: 6e-4,
                flip,
            };
            let on = (&dip.cylinder(), &flat);
            let [exit, back, last] = dip.crossings();
            let onward = (back, dip.at(9e-4));
            assert_eq!(matched(on, onward, &[back, last], &[true, false]), Some(1));
            assert_eq!(matched(on, onward, &[back], &[true]), None);
            let mut past = exit;
            past[0] = dip.place([dip.place(exit)[0] - 1e-12, 0.0])[0];
            let step = (past, dip.at(0.0));
            assert_eq!(matched(on, step, &[exit], &[false]), Some(0));
            // Past it by more, it is an earlier branch's.
            let later = (dip.at(4e-4), dip.at(1.5e-3));
            assert_eq!(matched(on, later, &[exit, last], &[false; 2]), Some(1));
            assert_eq!(matched(on, later, &[exit], &[false]), None);
        }
    }

    /// **A side the locus touches and turns back from ends no branch**, on
    /// a step that touches it beside the corner and leaves by the
    /// adjoining side. The boundary pass refuses the section there as a
    /// graze of the touched side, so no touch reaches the match. Were one
    /// listed, the match refuses and does not end there; were it not, the
    /// exit is the side the locus leaves by.
    ///
    /// Red against: the first crossing met taken without asking whether
    /// the locus leaves there.
    #[test]
    fn a_side_touched_within_the_step_ends_no_branch() {
        use crate::ssi::boundary::ChartEnd;
        let [flat, _] = walls(0.0, 0.0);
        for flip in CORNERS {
            let dip = Dip {
                rise: 0.0,
                beside: 6e-4,
                flip,
            };
            let cylinder = dip.cylinder();
            let on = (&cylinder, &flat);
            let step = (dip.at(-1.2e-3), dip.at(9e-4));
            let [touch, _, last] = dip.crossings();
            assert_eq!(matched(on, step, &[touch, last], &[false; 2]), None);
            assert_eq!(matched(on, step, &[last], &[false]), Some(0));

            let domain = crate::ssi::SsiDomain {
                center: geom_core::Point3::origin(),
                half_extent: 4.0,
                extent: 1.0,
                floor_scale: 1.0,
            };
            let section =
                crate::ssi::implicit_chart::ImplicitSection::of(&cylinder, &flat, domain, band())
                    .unwrap();
            let touched = if flip[1] {
                ChartEnd::Low
            } else {
                ChartEnd::High
            };
            assert!(
                matches!(
                    section.pass(),
                    Err(SsiError::BoundaryGraze { side: Some(side), .. })
                        if side.fixed == crate::ssi::ChartAxis::V && side.end == touched
                ),
                "{flip:?}: {:?}",
                section.pass().err()
            );
        }
    }

    /// **An exit is found on a chart whose two parameters run at unequal
    /// speeds**, on a step that goes over the side and ends lower than it
    /// began: read in the chart, that step runs back.
    ///
    /// Red against: the way along the locus told by a scalar product of
    /// chart directions.
    #[test]
    fn an_exit_is_found_on_a_chart_of_unequal_speeds() {
        use geom_core::spline::KnotVector;
        let (long, high) = (10.0, 1e-2);
        let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 0.0), (0.0, high), (long, 0.0), (long, high)]
            .map(|(x, y)| geom_core::Point3::new(x, y, 0.0))
            .to_vec();
        let wall = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
        let (radius, rise) = (0.75_f64, 1e-7_f64);
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::new(5.0, high + rise - radius, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let at = |x: f64| {
            let y = high + rise - radius + (radius.powi(2) - x.powi(2)).sqrt();
            [(5.0 + x) / long, y / high]
        };
        let half = (rise * (2.0 * radius - rise)).sqrt();
        let side = |x: f64| [(5.0 + x) / long, 1.0];
        for way in [1.0, -1.0] {
            let step = (at(-way * 5e-4), at(way * 1.5e-3));
            let crossings = [side(way * half), side(-way * half)];
            assert_eq!(
                matched((&cylinder, &wall), step, &crossings, &[false; 2]),
                Some(1)
            );
        }
    }

    /// **Two neighbouring arms are told apart by the surfaces' own
    /// direction**, where the ground between them lies within ε of the
    /// locus: on a wall a metre by a tenth of a millimetre, two arms
    /// leaning the same way over its narrow side, 30 and 100 ε apart on
    /// it. Each arm's step is matched to its own crossing, whichever is
    /// listed first, and to nothing where that is missing.
    ///
    /// Red against: the way the locus runs at a state read by the chord to
    /// it, and not by the direction carried from the step's start; and that
    /// direction asked neither at the crossing nor where the cubic is read.
    #[test]
    fn two_arms_with_the_ground_between_them_in_tolerance_are_told_apart() {
        use geom_core::spline::KnotVector;
        let (size, slope) = (1e-4, 0.02);
        let level = level();
        for (apart, below) in [(3e-4, 0.3), (1e-3, 0.01)] {
            // The arms `u = a + 2 q` and `u = b + 2.5 q`, at `q = 1 − v`,
            // and the height `(u − a − 2 q) (u − b − 2.5 q)` by its polar
            // form.
            let (a, b) = (0.2 - 0.5 * apart, 0.2 + 0.5 * apart);
            let height = |[u, u2]: [f64; 2], [q, q2]: [f64; 2]| {
                let (um, qm) = (0.5 * (u + u2), 0.5 * (q + q2));
                let square = u * u2 + 5.0 * q * q2 - 4.5 * um * qm;
                square - (a + b) * um + (2.5 * a + 2.0 * b) * qm + a * b
            };
            let ends = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
            let steep = slope * size / apart;
            let mut control = Vec::new();
            for (i, u) in (0_u32..).zip(ends) {
                for (j, v) in (0_u32..).zip(ends) {
                    let z = steep * height(u, v.map(|v| 1.0 - v));
                    let [x, y] = [i, j].map(|k| 0.5 * f64::from(k));
                    control.push(geom_core::Point3::new(size * x, y, z));
                }
            }
            let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let wall = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap();
            let at = |arm: usize, v: f64| [[a, b][arm] + [2.0, 2.5][arm] * (1.0 - v), v];
            for arm in [0, 1] {
                let step = (at(arm, 1.0 - below), at(arm, 1.0 + below));
                let both = [at(0, 1.0), at(1, 1.0)];
                let got = matched((&level, &wall), step, &both, &[false; 2]);
                assert_eq!(got, Some(arm), "{apart} apart, arm {arm}");
                let turned = [both[1], both[0]];
                let got = matched((&level, &wall), step, &turned, &[false; 2]);
                assert_eq!(got, Some(1 - arm), "{apart} apart, arm {arm}");
                let got = matched((&level, &wall), step, &[both[1 - arm]], &[false]);
                assert_eq!(got, None, "{apart} apart, arm {arm}");
            }
        }
    }

    /// A wall over the unit square, level along `v`, that meets the level
    /// plane in three arms: at `u = 0.4`, from where it rises slowly, `top`
    /// high where [`super::ARC_SAMPLES`]' last reads the cubic to the third
    /// arm; at a second just before `u = 0.5`, through which it drops
    /// steeply; and at `u = 0.5`, which it comes back up through.
    fn slow_rise(top: f64) -> geom::NurbsSurface<f64> {
        use geom_core::spline::KnotVector;
        // The cubic between two level arms is `3t² − 2t³` of the way over.
        let rise = top / 0.84375;
        let drop = 100.0 * band().zero();
        let height = |s: f64| {
            if s < 0.9 {
                rise * s
            } else if s < 0.95 {
                0.9 * rise - (0.9 * rise + drop) * (s - 0.9) / 0.05
            } else {
                -drop * (1.0 - s) / 0.05
            }
        };
        // Quadratic over the height read at its Greville points, so each
        // straight stretch is the wall's own: knots at the bends, and one
        // on either side of each arm and of the last sample.
        let inner = [
            -2.0, -0.2, 0.5, 0.8, 0.885, 0.895, 0.905, 0.915, 0.935, 0.945, 0.955, 0.965, 0.99,
            1.01, 1.2, 2.0, 4.0,
        ];
        let mut knots = vec![0.0; 3];
        knots.extend(inner.map(|s| 0.4 + 0.1 * s));
        knots.extend([1.0; 3]);
        let control: Vec<_> = (0..inner.len() + 3)
            .flat_map(|k| {
                let x = 0.5 * (knots[k + 1] + knots[k + 2]);
                let z = height((x - 0.4) / 0.1);
                [0.0, 1.0].map(|y| geom_core::Point3::new(x, y, z))
            })
            .collect();
        let weights = vec![1.0; control.len()];
        let u = KnotVector::clamped(knots, 2).unwrap();
        let v = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        geom::NurbsSurface::new(u, v, control, weights).unwrap()
    }

    /// **A cubic is on the locus within ε where it is read, and the
    /// readings are a filter.** From the first arm of [`slow_rise`] to the
    /// third's crossing the cubic runs the same way wherever it is read.
    /// Its last reading 1.5 ε up, it is not on the locus, and nothing is
    /// matched where the first arm's own crossing is missing. At 0.95 ε it
    /// passes, and the third arm's end is matched: the wall that
    /// [`super::Ends::match_exit`] leaves to the certificate. The own
    /// crossing is matched on both, wherever it is listed.
    ///
    /// Red against: a cubic held to 2 ε, or to ½ ε.
    #[test]
    fn a_cubic_is_on_the_locus_within_the_tolerance_where_it_is_read() {
        let level = level();
        let (own, far) = ([0.4, 1.0], [0.5, 1.0]);
        for (top, passes) in [(1.5, None), (0.95, Some(0))] {
            let wall = slow_rise(top * band().zero());
            let of = |crossings: &[[f64; 2]]| {
                let used = vec![false; crossings.len()];
                matched((&level, &wall), ([0.4, 0.8], [0.4, 1.2]), crossings, &used)
            };
            assert_eq!(of(&[own, far]), Some(0), "{top} ε");
            assert_eq!(of(&[far, own]), Some(1), "{top} ε");
            assert_eq!(of(&[far]), passes, "{top} ε");
        }
    }

    /// The wall `((x − xs)² − (y − ys)²) / 2 − c` over the unit square, by
    /// its polar form: it touches the level at its saddle point where `c`
    /// is 0, and passes it by `c`.
    fn saddle((xs, ys): (f64, f64), c: f64) -> geom::NurbsSurface<f64> {
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        let square = |k: usize, s: f64| [s * s, s * s - s, (1.0 - s).powi(2)][k];
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                let z = (square(i, xs) - square(j, ys)) / 2.0 - c;
                Point3::new([0.0, 0.5, 1.0][i], [0.0, 0.5, 1.0][j], z)
            })
            .collect();
        let line = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        geom::NurbsSurface::new(line(), line(), control, vec![1.0; 9]).unwrap()
    }

    /// **A crossing whose direction the band leaves undecided is not
    /// passed over.** An arm runs by a saddle on the side `u = low` that
    /// passes the level by half an ε, and leaves over `v = high`. A
    /// crossing listed at the saddle stands nearer than the exit runs, and
    /// whether the locus meets it first cannot be read, so nothing is
    /// matched. One that stands farther than the exit runs is not asked.
    ///
    /// Red against: such a crossing read as one the locus does not meet,
    /// and every crossing within reach asked.
    #[test]
    fn a_crossing_whose_direction_is_undecided_is_not_passed_over() {
        let level = level();
        let (ys, c) = (0.95, 0.5 * band().zero());
        let wall = saddle((0.0, ys), c);
        let on = (&level, &wall);
        let arm = |y: f64| [(2.0 * c + (y - ys).powi(2)).sqrt(), y];
        let (touch, exit) = ([0.0, ys], arm(1.0));
        let near = (arm(ys + 0.01), arm(1.01));
        assert_eq!(matched(on, near, &[exit], &[false]), Some(0));
        let undecided = matching(on, near, &[touch, exit], &[false; 2]);
        assert!(
            matches!(
                undecided,
                Err(SsiError::Escalated {
                    decision: TraceDecision::LocusHeading,
                    ..
                })
            ),
            "{undecided:?}"
        );
        let far = (arm(ys + 0.03), arm(1.03));
        assert_eq!(matched(on, far, &[touch, exit], &[false; 2]), Some(1));
    }

    /// **What passes the follow's filter is refused by the certificate**,
    /// on each of the walls that [`super::Ends::match_exit`] names:
    /// [`slow_rise`]'s first arm ended at its third's crossing, at 0.95
    /// and 1.5 ε; and a saddle half an ε from the plane, one arm ended
    /// at both of the other's. Both are certified ended at their own
    /// crossings.
    ///
    /// **A circle that goes a tenth of a millimetre over the side of a wall a
    /// millimetre wide does not pass it.** With its exit missing, the follow
    /// is cut on the bulge, off the wall, and settles there, so it meets first
    /// where the circle comes back in, which is no exit, and nothing is
    /// matched. The certificate refuses the branch ended there, and where the
    /// circle next leaves. Red
    /// with the settle ended at two corrections in a row that find no new
    /// lowest: the cut does not settle, and the next exit is matched.
    ///
    /// Red too, as a run without end, where a new sample halves every span
    /// its gap holds and not the one it falls in: each round doubles them.
    #[test]
    fn what_passes_the_filter_is_refused_by_the_certificate() {
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        type Chart = [f64; 2];
        let ended = |partner: &geom::Surface<f64>,
                     wall: &geom::NurbsSurface<f64>,
                     states: &[Chart],
                     to: Chart| {
            let sys = crate::ssi::system::ImplicitChartR2::new(partner, wall);
            let operand = crate::ssi::SsiOperand::nurbs(wall).unwrap();
            let ends = super::Ends::implicit(&sys, context(), &operand, band(), (&[], &[]));
            let end = crate::ssi::march::BranchEnd::Rim {
                from: crossing(states[0]).at,
                to: crossing(to).at,
            };
            ends.finish(&[states, &[to]].concat(), end)
        };
        let level = level();
        let eps = band().zero();

        for top in [0.95, 1.5] {
            let wall = slow_rise(top * eps);
            let states: Vec<_> = (0..40).map(|n| [0.4, f64::from(n) / 50.0]).collect();
            let own = ended(&level, &wall, &states, [0.4, 1.0]);
            assert!(own.is_ok(), "{top} ε: {:?}", own.err());
            assert!(
                ended(&level, &wall, &states, [0.5, 1.0]).is_err(),
                "{top} ε"
            );
        }

        let (wide, r, rise) = (1e-3, 0.75e-3, 1e-4);
        let line = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let flat =
            [(0.0, 0.0), (0.0, wide), (1.0, 0.0), (1.0, wide)].map(|(x, y)| Point3::new(x, y, 0.0));
        let flat = geom::NurbsSurface::new(line(), line(), flat.to_vec(), vec![1.0; 4]).unwrap();
        let [cx, cy] = [0.45e-3, wide + rise - r];
        let circle = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(cx, cy, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        // The circle's chart point `along` to the left of its top.
        let at = |along: f64| [cx - along, (cy + (r * r - along * along).sqrt()) / wide];
        let half = (rise * (2.0 * r - rise)).sqrt();
        let states: Vec<_> = (0..=40)
            .map(|n| at(-0.7 * r + (0.7 * r - 1.01 * half) * f64::from(n) / 40.0))
            .collect();
        let own = ended(&circle, &flat, &states, [cx + half, 1.0]);
        assert!(own.is_ok(), "{:?}", own.err());
        let (back, last) = ([cx - half, 1.0], [0.0, at(cx)[1]]);
        let step = (states[states.len() - 1], at(1.02 * cx));
        let all = [last, back, [cx + half, 1.0]];
        let on = (&circle, &flat);
        assert_eq!(matched(on, step, &all, &[false; 3]), Some(2));
        assert!(matches!(
            matching(on, step, &all[..2], &[false; 2]),
            Err(SsiError::CrossingUnmatched { .. })
        ));
        for other in [back, last] {
            let refused = ended(&circle, &flat, &states, other);
            assert!(
                matches!(refused, Err(SsiError::RefinementExhausted { .. })),
                "{other:?}: {:?}",
                refused.err()
            );
        }

        let (h, c) = (2.0 * eps.sqrt(), 0.5 * eps);
        let (xs, ys) = (0.7 * h, 1.0 - h);
        let saddle = saddle((xs, ys), c);
        let right = |y: f64| [xs + (2.0 * c + (y - ys).powi(2)).sqrt(), y];
        let reach = (xs * xs - 2.0 * c).sqrt();
        let states: Vec<_> = (0..=60)
            .map(|n| right(ys - 40.0 * h * (1.0 - f64::from(n) / 60.0)))
            .collect();
        let own = ended(&level, &saddle, &states, right(1.0));
        assert!(own.is_ok(), "{:?}", own.err());
        for other in [[0.0, ys + reach], [0.0, ys - reach]] {
            assert!(ended(&level, &saddle, &states, other).is_err(), "{other:?}");
        }
    }

    /// **The locus runs forward at every reading of a cubic**, and not at
    /// its ends alone: of three level arms evenly spaced, the ground
    /// between them within half an ε of the locus, the cubic from the
    /// first to the third is on the locus at every reading, and crosses
    /// the second, which runs the other way, at its middle. With the first
    /// arm's own crossing missing, the third's is not matched.
    ///
    /// Red against: the readings not asked which way the locus runs; and
    /// no reading at the middle.
    #[test]
    fn a_cubic_through_an_arm_that_runs_the_other_way_is_no_arc() {
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        // The height `A (x − p) (x − q) (x − r)`, by its polar form.
        let arms = [0.4, 0.41, 0.42];
        let steep = 1.3e-3;
        let ends = |d: usize| {
            KnotVector::clamped([vec![0.0; d + 1], vec![1.0; d + 1]].concat(), d).unwrap()
        };
        let [p, q, r] = arms;
        let control = (0..4)
            .flat_map(|n| {
                let [a, b, c] = core::array::from_fn(|k| if k < n { 1.0 } else { 0.0 });
                let height = a * b * c - (p + q + r) * (a * b + b * c + c * a) / 3.0
                    + (p * q + q * r + r * p) * (a + b + c) / 3.0
                    - p * q * r;
                let x = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0][n];
                [0.0, 1.0].map(|y| Point3::new(x, y, steep * height))
            })
            .collect();
        let wall = geom::NurbsSurface::new(ends(3), ends(1), control, vec![1.0; 8]).unwrap();
        let level = level();
        for (own, far) in [(p, r), (r, p)] {
            let step = ([own, 0.98], [own, 1.02]);
            let of = |crossings: &[[f64; 2]]| {
                let used = vec![false; crossings.len()];
                matched((&level, &wall), step, crossings, &used)
            };
            assert_eq!(of(&[[far, 1.0], [own, 1.0]]), Some(1));
            assert_eq!(of(&[[far, 1.0]]), None);
        }
    }

    /// **A branch two away on either side is not met**, though it runs
    /// the same way by the surfaces' own direction, and the cubic across
    /// to it has its middle on a third branch that does too: of five
    /// level arms, a step along an outer one is matched to its own
    /// crossing, and to none of the others'.
    ///
    /// Red against: the cubic read at its middle alone.
    #[test]
    fn an_exit_is_not_read_across_the_arms_between() {
        use geom_core::spline::KnotVector;
        let (w, below, steep): (f64, f64, f64) = (0.02, 0.05, 1e4);
        // The height `x (x² − w²) (x² − 4w²)` over `x ∈ [−½, ½]`, by its
        // polar form at the end parameters: `n` of the five at +½.
        let height = |n: usize| {
            let ends: [f64; 5] = core::array::from_fn(|k| if k < n { 0.5 } else { -0.5 });
            let mut e = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            for x in ends {
                for k in (1..6).rev() {
                    e[k] += x * e[k - 1];
                }
            }
            let w2 = w.powi(2);
            steep * (e[5] - 5.0 * w2 * e[3] / 10.0 + 4.0 * w2.powi(2) * e[1] / 5.0)
        };
        let control = (0_u32..6)
            .flat_map(|n| {
                let x = f64::from(n) / 5.0;
                let z = height(n as usize);
                [0.0, 1.0].map(|y| geom_core::Point3::new(x, y, z))
            })
            .collect();
        let ends = |degree: usize| {
            let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
            KnotVector::clamped(knots, degree).unwrap()
        };
        let wall = geom::NurbsSurface::new(ends(5), ends(1), control, vec![1.0; 12]).unwrap();
        let level = level();
        let at = |arm: f64, v: f64| [0.5 + arm * w, v];
        for arm in [-2.0, 2.0] {
            let step = (at(arm, 1.0 - below), at(arm, 1.0 + below));
            let all = [-arm, -0.5 * arm, 0.0, 0.5 * arm, arm].map(|a| at(a, 1.0));
            let used = [false; 5];
            assert_eq!(matched((&level, &wall), step, &all, &used), Some(4));
            for other in &all[..4] {
                assert_eq!(matched((&level, &wall), step, &[*other], &[false]), None);
            }
        }
    }

    /// The level plane the two arms of [`walls`] are cut by.
    fn level() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.5, 0.5, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    /// The point at height `v` of the arm of [`walls`] on the side `arm`.
    fn on_arm((w, k): (f64, f64), arm: f64, v: f64) -> [f64; 2] {
        [0.5 + arm * (w * w - k * (1.0 - v)).sqrt(), v]
    }

    /// **Of two unused crossings within the step's reach on the side it
    /// leaves, the exit is the one on its own arm**, each arm's step
    /// matched to its own, whichever is listed first, and to nothing
    /// where its own is missing: with the arms far apart, and with the
    /// ground between them within ε of the locus. The arms spread toward
    /// the side, so the other's crossing lies less far ahead of a step
    /// than its own does.
    ///
    /// Red against: the first crossing ahead, on the locus's arc or not.
    #[test]
    fn an_exit_between_two_arms_is_its_own_arms() {
        let level = level();
        for (w, k, below) in [(0.01, 0.002, 0.012), (2e-5, 2e-6, 1e-4)] {
            let [_, arms] = walls(w, k);
            for arm in [-1.0, 1.0] {
                let at = |arm, v| on_arm((w, k), arm, v);
                let step = (at(arm, 1.0 - below), at(arm, 1.0 + below));
                for listed in [[arm, -arm], [-arm, arm]] {
                    let crossings = listed.map(|a| at(a, 1.0));
                    let own = listed.iter().position(|&a| a == arm);
                    let got = matched((&level, &arms), step, &crossings, &[false; 2]);
                    assert_eq!(got, own, "arms {w:e} either side");
                }
                let missing = matched((&level, &arms), step, &[at(-arm, 1.0)], &[false]);
                assert_eq!(missing, None, "arms {w:e} either side");
            }
        }
    }

    /// **A crossing kept half an ε off the locus is still its arm's
    /// exit**: a state is kept to ε, and is no nearer than that.
    ///
    /// Red against: a followed cubic held to an eighth of ε.
    #[test]
    fn an_exit_kept_off_the_locus_within_the_tolerance_is_matched() {
        let (level, (w, k, below)) = (level(), (0.01, 0.002, 0.012));
        let [_, arms] = walls(w, k);
        let at = |v| on_arm((w, k), 1.0, v);
        // The wall climbs at 2w across the arm.
        let off = [at(1.0)[0] + 0.5e-9 / (2.0 * w), 1.0];
        let step = (at(1.0 - below), at(1.0 + below));
        let got = matched((&level, &arms), step, &[off], &[false]);
        assert_eq!(got, Some(0));
    }

    /// **The direction is read through the band, and how near the next arm
    /// is does not enter into it.** Two parallel arms 1 and 10 ε apart on
    /// a steep wall are each their own: each step is matched to its own
    /// crossing, and to nothing where that is missing. On a wall a
    /// thousand times flatter the two an ε apart cross the plane at 1e-9,
    /// which is a touch over the wall's whole metre, and nothing is
    /// matched. No more is it where the two are one and the surfaces touch
    /// along it.
    ///
    /// Red against: a follow through states the surfaces surely cross at
    /// alone, by the curvature's arm; and the sign read bare.
    #[test]
    fn an_exit_is_followed_to_where_the_surfaces_direction_can_be_read() {
        use geom_core::spline::KnotVector;
        let level = level();
        let read = |w: f64, steep: f64, arm: f64| {
            let knots = |d: usize| {
                KnotVector::clamped([vec![0.0; d + 1], vec![1.0; d + 1]].concat(), d).unwrap()
            };
            // `steep · ((x − ½)² − w²)` over the unit square.
            let control = [(0.0, 0.25), (0.5, -0.25), (1.0, 0.25)]
                .into_iter()
                .flat_map(|(x, square)| {
                    let z = steep * (square - w * w);
                    [0.0, 1.0].map(|y| geom_core::Point3::new(x, y, z))
                })
                .collect();
            let wall = geom::NurbsSurface::new(knots(2), knots(1), control, vec![1.0; 6]).unwrap();
            let at = |arm, v| on_arm((w, 0.0), arm, v);
            let step = (at(arm, 0.99), at(arm, 1.01));
            let both = [at(-arm, 1.0), at(arm, 1.0)];
            [&both[..], &both[..1]].map(|crossings| {
                matched(
                    (&level, &wall),
                    step,
                    crossings,
                    &[false; 2][..crossings.len()],
                )
            })
        };
        for arm in [-1.0, 1.0] {
            for w in [0.5e-9, 5e-9] {
                assert_eq!(read(w, 1e3, arm), [Some(1), None], "{w:e} either side");
            }
            assert_eq!(read(0.5e-9, 1.0, arm), [None, None]);
            assert_eq!(read(0.0, 1.0, arm), [None, None]);
        }
    }

    /// **A large wall at a small tolerance costs no exit**: walls a
    /// kilometre across and a kilometre out, turned six ways, at the
    /// least ε there is. Each arm's step is matched to its own crossing,
    /// and to nothing where that is missing.
    ///
    /// Red against: a followed cubic held to an eighth of ε.
    #[test]
    fn an_exit_on_a_wall_a_kilometre_across_is_matched_at_the_least_tolerance() {
        use geom_core::{Point3, Vec3};
        let (w, k, below, size) = (0.01, 0.002, 0.012, 1e3);
        let band = Band::new(1.37e-12, 1.37e-11).unwrap();
        let ctx = crate::ssi::march::MarchContext {
            tol: crate::ssi::march::MarchTol::of(band),
            extent: size,
            ..context()
        };
        let [_, unit] = walls(w, k);
        for turn in 0..6 {
            let t = f64::from(turn) + 0.01;
            let z = Vec3::new(
                t.sin() * (2.0 * t).cos(),
                t.sin() * (2.0 * t).sin(),
                t.cos(),
            );
            let x = z.cross(Vec3::new(0.3, 0.9, 0.1)).normalize();
            let y = z.cross(x);
            let put = |p: Point3<f64>| {
                Point3::new(700.0, -600.0, 400.0) + (x * p.x + y * p.y + z * p.z) * size
            };
            let arms = geom::NurbsSurface::new(
                unit.knot_values_u().clone(),
                unit.knot_values_v().clone(),
                unit.control().iter().map(|&p| put(p)).collect(),
                vec![1.0; 6],
            )
            .unwrap();
            let level = geom::Surface::Plane {
                frame: geom::Frame::new(put(Point3::new(0.5, 0.5, 0.0)), z, x),
            };
            let sys = crate::ssi::system::ImplicitChartR2::new(&level, &arms);
            let operand = crate::ssi::SsiOperand::Analytic(&level);
            let ends = super::Ends::implicit(&sys, ctx, &operand, band, (&[], &[]));
            for arm in [-1.0, 1.0] {
                let at = |arm, v| {
                    let settled = super::newton_refine(&sys, on_arm((w, k), arm, v), ctx.tol);
                    settled.unwrap().state
                };
                let (inside, outside) = (at(arm, 1.0 - below), at(arm, 1.0 + below));
                let [own, other] = [arm, -arm].map(|a| crossing([at(a, 1.0)[0], 1.0]));
                let all = ends.match_exit(None, inside, outside, &[other, own], &[false; 2]);
                assert_eq!(all.ok(), Some(1), "turn {turn}, arm {arm}");
                let missing = ends.match_exit(None, inside, outside, &[other], &[false]);
                assert_eq!(missing.ok(), None, "turn {turn}, arm {arm}");
            }
        }
    }

    /// **A wrong match is the certificate's to refuse**: an arm's states
    /// ended at its own crossing certify as a branch, and the same states
    /// ended at the other arm's do not, the arms 0.4 m and 0.01 m apart: a
    /// limb refuses the carrier across the ground between them, or its
    /// image is off the wall, which a spline that turns so sharply at the
    /// wall's side leaves.
    #[test]
    fn a_branch_handed_the_wrong_exit_is_refused_by_its_certificate() {
        let level = level();
        for (w, k) in [(0.2, 0.02), (0.005, 1.25e-5)] {
            let [_, arms] = walls(w, k);
            let sys = crate::ssi::system::ImplicitChartR2::new(&level, &arms);
            let operand = crate::ssi::SsiOperand::nurbs(&arms).unwrap();
            let ends = super::Ends::implicit(&sys, context(), &operand, band(), (&[], &[]));
            let ended = |far: f64| {
                let mut states: Vec<[f64; 2]> = (0..40)
                    .map(|n| on_arm((w, k), 1.0, f64::from(n) / 40.0))
                    .collect();
                states.push(on_arm((w, k), far, 1.0));
                let end = crate::ssi::march::BranchEnd::Rim {
                    from: crossing(states[0]).at,
                    to: crossing(states[40]).at,
                };
                ends.finish(&states, end)
            };
            assert!(ended(1.0).is_ok(), "{w}: {:?}", ended(1.0).err());
            let refused = ended(-1.0).err();
            assert!(
                matches!(
                    &refused,
                    Some(SsiError::RefinementExhausted { refusal, .. })
                        if matches!(
                            **refusal,
                            SsiError::CertificateLimb { .. }
                                | SsiError::CertificateEscalated { .. }
                                | SsiError::WallImage(_)
                        )
                ),
                "{w}: {refused:?}"
            );
        }
    }
}
