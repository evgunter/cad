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
//!   outside the rectangle, and that step is matched to the unused
//!   crossing on the side it left within the step's reach, the one
//!   nearest where the step's chord meets the side where two are
//!   (branches converging on a side). A march that leaves where no
//!   crossing matches refuses as the march's limit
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

use crate::ssi::march::MarchRead;
use geom::{Curve3, NurbsCurve2, NurbsCurve3, Surface};
use geom_core::linalg::svd::Svd;
use geom_core::spline::KnotVector;
use geom_core::{Band, Margin, Point2};

use super::boundary::{Crossing, KnownRow};
use super::exhaust::UvRect;
use super::march::{
    BranchEnd, BranchTip, MarchContext, RectEnd, RectExit, StepperMode, decide_transversality,
    march,
};
use super::refine::{Candidate, Finer, Marched, refine_by_certificate, refine_finer};
use super::section::{BandVerdict, band_verdict};
use super::system::{ImplicitChartR2, LocalSystem, ParametricPairR4, SectionSystem};
use super::{
    BranchBound, SsiBranch, SsiError, SsiOperand, branch_limbs, certify, proved, seam_tol,
};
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

/// Where a march from a crossing ended ([`Ends::march_from`]).
#[derive(Clone, Copy, Debug)]
enum Far {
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
    fn images(&self, carrier: &NurbsCurve3<f64>, band: Band) -> Result<Pcurves, certify::Located> {
        let params = carrier.knot_values().domain();
        let fitted = carrier;
        let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier.clone()));
        match self {
            Self::Implicit { wall, partner } => {
                let SsiOperand::Nurbs(wall) = wall else {
                    return Ok((None, None));
                };
                // An image that misses reads the partner's limbs first, by
                // the one rule.
                let image =
                    crate::carrier_image::carrier_image(&carrier, params, wall.surface(), band)
                        .map_err(|e| {
                            certify::located_image_refusal(e, fitted, Some(partner), band)
                        })?;
                Ok((None, Some(image)))
            }
            Self::Pair { a, b } => {
                let (pa, pb) = crate::carrier_image::carrier_images(
                    &carrier,
                    params,
                    (a.surface(), b.surface()),
                    band,
                )
                .map_err(|e| certify::located_image_refusal(e, fitted, None, band))?;
                Ok((Some(pa), Some(pb)))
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
            Far::Crossing(b) => BranchEnd::Rim {
                from: a.at,
                to: crossings[b].at,
            },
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

    /// The march from crossing `a`, inward, to the crossing on the side
    /// it leaves, or to the node whose box it enters: which, and the
    /// states.
    fn march_from(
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

    /// The unused crossing on a side the step from `inside` to
    /// `outside` left through, within the step's reach of `inside`: the
    /// one nearest where the step's chord meets that side.
    pub(crate) fn match_exit(
        &self,
        a: Option<Crossing<[f64; N]>>,
        inside: [f64; N],
        outside: [f64; N],
        crossings: &[Crossing<[f64; N]>],
        used: &[bool],
    ) -> Result<usize, SsiError> {
        let dom = &self.ctx.domain;
        // The sides the step crossed, as (coordinate, end value).
        let mut crossed: Vec<(usize, f64)> = Vec::new();
        for i in self.exit.first..N {
            if outside[i] < dom[i][0] {
                crossed.push((i, dom[i][0]));
            } else if outside[i] > dom[i][1] {
                crossed.push((i, dom[i][1]));
            }
        }
        // The exit lies on the locus between the two states, so within
        // the arc of the step: its chord, with the band for the ends'
        // settling.
        let reach = 1.1 * distance(self.sys, &inside, &outside) + self.band.escalate();
        // The step's chord where it meets the side it crossed: the exit
        // point's estimate, from which the nearest candidate is taken.
        // Two branches converging on a side can both have a crossing in
        // the window; picking the nearer is a candidate's choice, trusted
        // for nothing, and the certificate decides it.
        let exit = |i: usize, end: f64| {
            let t = (end - inside[i]) / (outside[i] - inside[i]);
            core::array::from_fn::<f64, N, _>(|k| inside[k] + (outside[k] - inside[k]) * t)
        };
        let found = crossings
            .iter()
            .enumerate()
            .filter_map(|(j, c)| {
                if used[j] || distance(self.sys, &inside, &c.state) > reach {
                    return None;
                }
                crossed
                    .iter()
                    .find(|&&(i, end)| c.state[i] == end)
                    .map(|&(i, end)| (j, distance(self.sys, &exit(i, end), &c.state)))
            })
            .min_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)));
        match found {
            Some((b, _)) => Ok(b),
            None => Err(SsiError::CrossingUnmatched {
                from: a.map(|c| c.at),
            }),
        }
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
    /// crossing on the side it leaves or at the node whose box it
    /// enters. The states, and how the branch ends.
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
                let (pa, pb) = self.operands.images(&carrier, self.band)?;
                let lane = self.operands.lane(pa.as_ref(), pb.as_ref())?;
                // Only a node end is graded, so a loop's net is its
                // fit's own, and its certificate is taken on that.
                let carrier = match end {
                    BranchEnd::Closed => fitted.clone().carrier(),
                    _ => Curve3::Nurbs(std::sync::Arc::new(carrier)),
                };
                match branch_limbs(carrier, lane, self.ctx.extent, self.band, limbs) {
                    Ok(locus) => return Ok((pa, pb, locus)),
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
        let (pa, pb) = self
            .operands
            .images(&carrier, self.band)
            .map_err(|located| located.error)?;
        self.certified_with(carrier, (pa, pb), end, march_tol)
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
        self.certified_with(carrier, (None, Some(line)), end, march_tol)
    }

    /// The three limbs on a carrier with its images, and the branch.
    fn certified_with(
        &self,
        carrier: NurbsCurve3<f64>,
        (pa, pb): (Option<NurbsCurve2<f64>>, Option<NurbsCurve2<f64>>),
        end: BranchEnd,
        march_tol: f64,
    ) -> Result<SsiBranch, SsiError> {
        let lane = self.operands.lane(pa.as_ref(), pb.as_ref())?;
        let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
        let locus = LocusCertificate::searched(carrier, lane, self.ctx.extent, self.band)
            .map_err(|located| located.error)?;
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
        let ctrl: [[f64; N]; 4] = [
            a.state,
            core::array::from_fn(|i| a.state[i] + va[i] / 3.0),
            core::array::from_fn(|i| b.state[i] - vb[i] / 3.0),
            b.state,
        ];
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
                predicate: Some(predicate),
                terminal_sliver: false,
            },
        };
        let sliver = SsiError::TubeStraddles {
            verdict: Refused::of(
                geom_core::Decided {
                    sign: geom_core::Sign::Zero,
                    margin: MarginDiag::value(5e-10),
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
            predicate: None,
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
}
