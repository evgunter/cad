//! **What the chart lanes' section handles share.** The residual ×
//! NURBS handle ([`super::implicit_chart::ImplicitSection`], any
//! implicit partner's) and the NURBS × NURBS one
//! ([`super::pair::Section`]) read one section two ways under one
//! contract, and differ in the system, the charts, the boundary pass and
//! the cells a tube is proved over. The rules that are the same on every
//! lane live here, generic over the lane's system:
//! settling a seed, the branch through a settled seed and the check that
//! its tube holds it, the crossings a certified branch already ends at,
//! and the closed loops from the subdivision's seeds.
//!
//! # One unproven step
//!
//! Newton's convergence from a seed to the component nearest it is not
//! proved, and nothing here catches a seed that settles onto another
//! component: the branch is traced through the settled state, so its
//! tube holds it ([`SsiError::SeedOutsideTube`] guards the trace and the
//! certificate, not the selection). A seed far from the section is
//! answered by whichever branch Newton reaches; no distance gate refuses
//! it. The backstops sit with the caller: the offset door's seed, the old
//! edge's middle, lies within `d / sin(φ/2)` of the moved seam at
//! interior dihedral `φ`, and a branch that missed it disagrees with the
//! edge's moved vertices (`VertexDisagreement`).

use crate::ssi::march::MarchRead;
use std::cell::OnceCell;

use geom::{NurbsCurve3, NurbsSurface};
use geom_core::{Band, Point3};

use super::boundary::Crossing;
use super::ends::Ends;
use super::exhaust::UvRect;
use super::four::Box4;
use super::march::{
    BranchEnd, BranchTip, RectEnd, StepperMode, decide_transversality, domain_margin, march,
    newton_refine,
};
use super::system::SectionSystem;
use super::{SsiBranch, SsiError, SsiLimb};
use geom_core::linalg::svd::Svd;

/// A cell of a certified tube, read against a state of the lane's
/// system.
pub(crate) trait TubeCell<const N: usize>: Copy {
    /// Whether the cell holds the state `x`.
    fn holds_state(&self, x: &[f64; N]) -> bool;
}

/// The two-chart tube's cell: the state's four coordinates.
impl TubeCell<4> for Box4 {
    fn holds_state(&self, x: &[f64; 4]) -> bool {
        self.holds(x)
    }
}

/// The chart tube's cell on the ℝ⁴ plane lane: the wall's coordinates,
/// the state's last two.
impl TubeCell<4> for UvRect {
    fn holds_state(&self, x: &[f64; 4]) -> bool {
        self.holds((x[2], x[3]))
    }
}

/// The chart tube's cell on the 1×2 lane: the wall's coordinates, the
/// whole state.
impl TubeCell<2> for UvRect {
    fn holds_state(&self, x: &[f64; 2]) -> bool {
        self.holds((x[0], x[1]))
    }
}

/// The foot of `seed` on a NURBS chart, `(u, v)`, read at `band`
/// ([`crate::stopped_foot`]).
///
/// # Errors
///
/// [`SsiError::FootPointInconclusive`] when the run's best iterate
/// does not read as a foot at `band`.
pub(crate) fn foot(
    s: &NurbsSurface<f64>,
    seed: Point3<f64>,
    band: Band,
) -> Result<(f64, f64), SsiError> {
    crate::stopped_foot::nearest_foot(s.project(seed), band, MarchRead::SeedFoot)
        .map(|f| (f.iterate().u, f.iterate().v))
        .map_err(|run| SsiError::FootPointInconclusive {
            t: f64::NAN,
            last_distance: crate::stopped_foot::best_distance(&run),
        })
}

/// The boundary pass held in `cell`, run by `pass` if no reading has
/// run it yet.
///
/// # Errors
///
/// `pass`'s.
pub(crate) fn passed<P>(
    cell: &OnceCell<P>,
    pass: impl FnOnce() -> Result<P, SsiError>,
) -> Result<&P, SsiError> {
    if let Some(p) = cell.get() {
        return Ok(p);
    }
    let p = pass()?;
    Ok(cell.get_or_init(|| p))
}

impl<const M: usize, const N: usize, S> Ends<'_, S, M, N>
where
    S: SectionSystem<M, N>,
{
    /// **A seed settled onto the section**: Newton from `start`, the
    /// state inside the march's rectangles, and the two surfaces
    /// transverse there.
    ///
    /// # Errors
    ///
    /// [`SsiError::SeedRefinementFailed`] when the state will not settle,
    /// [`SsiError::SeedOffDomain`] when it settles outside a rectangle,
    /// and the transversality decision at the settled state
    /// ([`SsiError::TransversalityBand`] where the surfaces are tangent).
    pub(crate) fn settle(&self, start: [f64; N]) -> Result<[f64; N], SsiError> {
        let mode = StepperMode::Realized;
        let x = newton_refine(self.sys, start, self.ctx.tol)
            .map_err(|unsettled| SsiError::SeedRefinementFailed {
                mode: mode.name(),
                unsettled,
            })?
            .state;
        if !self.exit.holds_domain(&x, &self.ctx) {
            return Err(SsiError::SeedOffDomain {
                mode: mode.name(),
                margin: domain_margin(&x, &self.ctx, self.sys, &x),
            });
        }
        let sigma = Svd::<M, N>::new(self.sys.jacobian(&x)).sigma_min();
        decide_transversality(self.sys, &x, sigma, self.ctx.extent, self.band)?;
        Ok(x)
    }
}

/// The branches a handle has certified, and the cells each one's tube is
/// proved over.
pub(crate) struct Banked<T> {
    /// The certified branches, in the order they were found.
    pub branches: Vec<SsiBranch>,
    /// Each branch's tube, by the branch's index.
    pub tubes: Vec<Vec<T>>,
    /// The cells a certified branch's tube is proved over.
    tube_of: fn(&SsiBranch) -> Vec<T>,
}

/// Whether the settled state `x` lies on the curve traced as `states`:
/// within [`ON_THE_TRACE`] of a step's length of the step. A steer, never
/// a proof: a seed taken for one on a refused arc is traced itself before
/// anything is answered without it ([`Banked::closed_loops`]).
fn on_the_trace<const N: usize>(states: &[[f64; N]], x: &[f64; N]) -> bool {
    let dot = |a: &[f64; N], b: &[f64; N]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    states.windows(2).any(|w| {
        let step: [f64; N] = core::array::from_fn(|k| w[1][k] - w[0][k]);
        let to: [f64; N] = core::array::from_fn(|k| x[k] - w[0][k]);
        let square = dot(&step, &step);
        if square <= 0.0 {
            return false;
        }
        let t = (dot(&to, &step) / square).clamp(0.0, 1.0);
        let off: [f64; N] = core::array::from_fn(|k| to[k] - t * step[k]);
        dot(&off, &off) <= ON_THE_TRACE * ON_THE_TRACE * square
    })
}

/// Whether limb 3 refused the arc: at its tube, over every rung and grade.
/// What decides there is the surfaces about the arc and its ends, and
/// asking costs the whole ladder. Any other refusal is of the samples the
/// carrier was fitted through, which another seed on the arc settles
/// elsewhere, and may certify.
fn at_the_tube(e: &SsiError) -> bool {
    matches!(
        e,
        SsiError::TubeStraddles { .. }
            | SsiError::TubeNotOneArc { .. }
            | SsiError::TubeProbeSilent { .. }
            | SsiError::NodeGradesExhausted { .. }
            | SsiError::CertificateEscalated {
                limb: SsiLimb::Tube,
                ..
            }
    )
}

/// The share of a step within which a state is taken to lie on it
/// ([`on_the_trace`]): a march's step turns little enough that its curve
/// stands off its chord by less.
const ON_THE_TRACE: f64 = 0.125;

impl<T: Copy> Banked<T> {
    /// Nothing certified yet, each tube to be read by `tube_of`.
    pub(crate) fn new(tube_of: fn(&SsiBranch) -> Vec<T>) -> Self {
        Self {
            branches: Vec::new(),
            tubes: Vec::new(),
            tube_of,
        }
    }

    /// The certified branch whose tube holds `x`, by index.
    pub(crate) fn holding<const N: usize>(&self, x: &[f64; N]) -> Option<usize>
    where
        T: TubeCell<N>,
    {
        self.tubes
            .iter()
            .position(|t| t.iter().any(|c| c.holds_state(x)))
    }

    /// **Whether `carrier` runs beside the arc through the settled state
    /// `x`**: certified as a branch is, within the band of both surfaces and
    /// alone with one arc of the section in its tube, which holds `x`. Two
    /// carriers that both do are of one arc.
    ///
    /// # Errors
    ///
    /// The certificate's refusal.
    pub(crate) fn runs_beside<const M: usize, const N: usize, S>(
        &self,
        ends: &Ends<'_, S, M, N>,
        x: [f64; N],
        carrier: NurbsCurve3<f64>,
    ) -> Result<bool, SsiError>
    where
        S: SectionSystem<M, N>,
        T: TubeCell<N>,
    {
        let branch = ends.certified_as_printed(carrier)?;
        Ok((self.tube_of)(&branch).iter().any(|c| c.holds_state(&x)))
    }

    /// Bank `branch` with its tube; its index.
    fn push(&mut self, branch: SsiBranch, tube: Vec<T>) -> usize {
        self.tubes.push(tube);
        self.branches.push(branch);
        self.branches.len() - 1
    }

    /// **The branches `which` names, on shorter spans**
    /// ([`Ends::finer`]), each with its new tube; whether any was halved.
    /// A reader past a branch's certificate that refuses it asks this, and
    /// its refusal stands where none was ([`super::refine`]).
    pub(crate) fn finer<const M: usize, const N: usize, S>(
        &mut self,
        ends: &Ends<'_, S, M, N>,
        which: impl Fn(usize) -> bool,
    ) -> bool
    where
        S: SectionSystem<M, N>,
    {
        let mut any = false;
        for (i, branch) in self.branches.iter_mut().enumerate() {
            if let Some(finer) = which(i).then(|| ends.finer(branch)).flatten() {
                self.tubes[i] = (self.tube_of)(&finer);
                *branch = finer;
                any = true;
            }
        }
        any
    }

    /// Bank a certified branch and its tube; its index.
    pub(crate) fn bank(&mut self, branch: SsiBranch) -> usize {
        let tube = (self.tube_of)(&branch);
        self.push(branch, tube)
    }

    /// **The branch through the settled state `x`**: traced to the
    /// crossings it reaches, fitted, refined and certified, and banked
    /// where its certified tube holds `x`; its index.
    ///
    /// # Errors
    ///
    /// Any refusal of the trace, the fit or the certificate, and
    /// [`SsiError::SeedOutsideTube`] where the certified tube does not
    /// hold `x` (a trace or certificate fault: the branch is traced
    /// through `x`, so this does not detect a seed settled onto another
    /// component).
    pub(crate) fn through<const M: usize, const N: usize, S>(
        &mut self,
        ends: &Ends<'_, S, M, N>,
        x: [f64; N],
        crossings: &[Crossing<[f64; N]>],
    ) -> Result<usize, SsiError>
    where
        S: SectionSystem<M, N>,
        T: TubeCell<N>,
    {
        let (states, end) = ends.through_seed(x, crossings)?;
        self.traced(ends, x, (&states, end))
    }

    /// [`Self::through`] of the states already `traced` through `x`, with
    /// how they end.
    fn traced<const M: usize, const N: usize, S>(
        &mut self,
        ends: &Ends<'_, S, M, N>,
        x: [f64; N],
        (states, end): (&[[f64; N]], BranchEnd),
    ) -> Result<usize, SsiError>
    where
        S: SectionSystem<M, N>,
        T: TubeCell<N>,
    {
        #[cfg(test)]
        super::enclose::ARCS_CERTIFIED.with(|n| n.set(n.get() + 1));
        let branch = ends.finish(states, end)?;
        let tube = (self.tube_of)(&branch);
        if !tube.iter().any(|c| c.holds_state(&x)) {
            return Err(ends.sys.seed_outside_tube(x));
        }
        Ok(self.push(branch, tube))
    }

    /// The `crossings` no certified branch already ends at.
    pub(crate) fn open<X: Copy>(&self, crossings: &[Crossing<X>]) -> Vec<Crossing<X>> {
        let ended: Vec<_> = self
            .branches
            .iter()
            .flat_map(|b| match b.end {
                BranchEnd::Rim { from, to } | BranchEnd::Ring { from, to } => {
                    [Some(from), Some(to)]
                }
                BranchEnd::Node { from, to } => [from, to].map(|t| match t {
                    BranchTip::Rim(at) => Some(at),
                    BranchTip::Node(_) | BranchTip::Cut => None,
                }),
                BranchEnd::Closed | BranchEnd::Cut => [None, None],
            })
            .flatten()
            .collect();
        crossings
            .iter()
            .filter(|c| !ended.contains(&c.at))
            .copied()
            .collect()
    }

    /// **The closed loops, and the arcs between nodes,** from the
    /// subdivision's `seeds`: a seed whose settled state a tube or one of
    /// `also` already holds is skipped, any other is marched, and a march
    /// that closes is fitted, certified and banked. A march that enters a
    /// node's box lies on an arc with a node end that no crossing traced
    /// (between two nodes, or from a node back to it): it is traced both
    /// ways through the seed ([`Ends::through_seed`], ending at the
    /// `crossings` or the nodes) and banked. A seed that will not settle
    /// inside the rectangles is no branch; one whose march leaves the
    /// rectangle settles on an open branch traced from its crossings.
    ///
    /// # Errors
    ///
    /// The first refusal of a closed loop's fit or certificate, and a
    /// march's or a traced arc's refusal from a seed no tube holds by the
    /// end: one some later branch's tube turns out to hold was a wasted
    /// march, not the operation's refusal. An arc refused at its tube
    /// ([`at_the_tube`]) is refused once: a later seed on its traced
    /// states ([`on_the_trace`]) waits for the end, where that refusal
    /// answers for it if its own seed is still held by no tube, and where
    /// the seed is traced itself if it is.
    pub(crate) fn closed_loops<const M: usize, const N: usize, S>(
        &mut self,
        ends: &Ends<'_, S, M, N>,
        seeds: impl IntoIterator<Item = [f64; N]>,
        also: &[T],
        crossings: &[Crossing<[f64; N]>],
    ) -> Result<(), SsiError>
    where
        S: SectionSystem<M, N>,
        T: TubeCell<N>,
    {
        let held = |bank: &Self, x: &[f64; N]| {
            bank.holding(x).is_some() || also.iter().any(|c| c.holds_state(x))
        };
        let mut refused: Vec<([f64; N], SsiError)> = Vec::new();
        // The refused arcs' states, and the seeds on them.
        let mut arcs: Vec<Vec<[f64; N]>> = Vec::new();
        let mut waiting: Vec<[f64; N]> = Vec::new();
        for state in seeds {
            let landed = newton_refine(ends.sys, state, ends.ctx.tol).map_or(state, |s| s.state);
            if held(self, &landed) {
                continue;
            }
            let trace = match march(
                ends.sys,
                &ends.exit,
                state,
                ends.ctx,
                StepperMode::Realized,
                1.0,
                ends.band,
            ) {
                Ok(t) => t,
                // No branch here, which reads nothing as a fact: the
                // accounting decides whether that was a miss.
                Err(SsiError::SeedRefinementFailed { .. } | SsiError::SeedOffDomain { .. }) => {
                    continue;
                }
                Err(e) => {
                    refused.push((landed, e));
                    continue;
                }
            };
            match trace.end {
                RectEnd::Closed => {
                    let branch = ends.finish(&trace.states, BranchEnd::Closed)?;
                    self.bank(branch);
                }
                RectEnd::Node { .. } => {
                    if arcs.iter().any(|arc| on_the_trace(arc, &landed)) {
                        waiting.push(landed);
                        continue;
                    }
                    // The other way: a march that leaves the rectangle
                    // lies on an arc from a crossing, traced from it; one
                    // that enters a node's box too lies on an arc between
                    // nodes, which no crossing traced.
                    let back = march(
                        ends.sys,
                        &ends.exit,
                        state,
                        ends.ctx.rest(&trace),
                        StepperMode::Realized,
                        -1.0,
                        ends.band,
                    );
                    match back {
                        Ok(b) if matches!(b.end, RectEnd::Node { .. }) => {
                            match ends.through_seed(landed, crossings) {
                                Ok((states, end)) => {
                                    if let Err(e) = self.traced(ends, landed, (&states, end)) {
                                        if at_the_tube(&e) {
                                            arcs.push(states);
                                        }
                                        refused.push((landed, e));
                                    }
                                }
                                Err(e) => refused.push((landed, e)),
                            }
                        }
                        Ok(_) => {}
                        Err(e) => refused.push((landed, e)),
                    }
                }
                RectEnd::Left { .. } => {}
            }
        }
        if let Some((_, e)) = refused.into_iter().find(|(x, _)| !held(self, x)) {
            return Err(e);
        }
        for landed in waiting {
            if held(self, &landed) {
                continue;
            }
            let (states, end) = ends.through_seed(landed, crossings)?;
            if let BranchEnd::Node {
                from: BranchTip::Node(_),
                to: BranchTip::Node(_),
            } = end
            {
                self.traced(ends, landed, (&states, end))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::spline::KnotVector;

    /// **The march's seed takes no far foot that wasn't read for the
    /// nearest**: a metre over a flat net, one of whose far corners is no
    /// number. Red against the seed's foot read by
    /// [`crate::stopped_foot::foot`].
    #[test]
    fn a_seed_whose_far_foot_was_not_read_for_the_nearest_is_refused() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let over = |corner: f64| {
            let rows = [(0.0, 0.0), (1.0, 0.0), (2.0, corner)];
            let flat = NurbsSurface::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                rows.into_iter()
                    .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
                    .collect(),
                vec![1.0; 6],
            )
            .unwrap();
            foot(&flat, Point3::new(0.25, 0.5, 1.0), band)
        };
        assert_eq!(over(0.0).ok(), Some((0.125, 0.5)));
        assert!(matches!(
            over(f64::NAN),
            Err(SsiError::FootPointInconclusive { .. })
        ));
    }
}
