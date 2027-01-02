//! **A residual side × NURBS: one complete section, read at a seed or
//! whole**, on the 1×2 trace (C3).
//!
//! The section of a plane, cylinder, cone, sphere or ring torus and a NURBS wall is
//! the zero set of `φ = f∘S` over the wall's knot rectangle, `f` the
//! partner's implicit residual in metres and `S` the wall's chart,
//! traced on the wall's `(u, v)` alone ([`ImplicitChartR2`]): the point
//! is eliminated, the carrier is the wall's image of the traced chart
//! curve, and the branch carries the wall's pcurve and none on the
//! partner, which has no chart. Its limb 3 is the chart tube in the
//! wall's rectangle, read against the partner's form
//! ([`super::enclose::ChartPhi`]).
//!
//! [`ImplicitSection::of`] checks the operands, mints the wall's floors
//! and the march's tolerance ([`ImplicitWall`]); the boundary pass
//! (`super::boundary`, against the partner's form) runs once, at the
//! first reading that needs its crossings or regions. Its two readings
//! are one contract, as on the NURBS × NURBS lane ([`super::Section`]),
//! and a third reads the pass's regions for the carry:
//!
//! - [`ImplicitSection::branch_at`] answers what holds a seed: a tube
//!   already certified, a `Side` or `Corner` region the pass reported, or
//!   the branch traced through the settled seed and certified, whose
//!   chart tube holds it (`super::handle`'s one unproven step stands).
//! - [`ImplicitSection::all`] answers every branch: each open branch
//!   between crossings, each closed loop from the seeds, the pass's
//!   regions, and the accounting that every cell of the wall's rectangle
//!   is excluded, in a tube, or in a region.
//! - [`ImplicitSection::region_rows`] answers each region the pass
//!   reported with its row: a `Side` region's row of the net certified
//!   as the branch along it (limb 3's side arm), where no branch above
//!   is traced, a region's roots being its own; a `Corner` region has
//!   none.
//!
//! **Exclusion.** Seeding and accounting exclude a cell where the
//! partner's form there is clear of zero ([`ChartPhi::clear_of_zero`]:
//! over the wall's box, or about the cell's middle to second order): the
//! cell is certified apart from the partner. The test is a zero test, not a
//! band decision, so it reads the form itself; a distance in metres
//! would carry its sign and no more.

use std::cell::OnceCell;

use geom::{NurbsCurve3, NurbsSurface, Surface};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Band, Interval, Point3};

use super::boundary::BoundaryPass;
use super::enclose::ChartPhi;
use super::ends::Ends;
use super::exhaust::{self, FloorKind, SweepCell, SweepFloor, UvRect};
use super::handle::{Banked, TubeCell, foot, passed};
use super::march::MarchContext;
use super::residual::{ImplicitForm, ImplicitWall};
use super::system::ImplicitChartR2;
use super::{
    ChartedNurbs, SSI_MAX_STEPS, SsiBoundaryContact, SsiBranch, SsiDomain, SsiError, SsiOperand,
    SsiOutcome, branch_chart_tubes, finite_operand,
};

/// **What holds a seed** ([`ImplicitSection::branch_at`]): the branch
/// through it, or the boundary region it settled in.
#[derive(Clone, Copy, Debug)]
pub enum SectionReading<'s> {
    /// The certified branch whose tube holds the settled seed.
    Branch(&'s SsiBranch),
    /// The `Side` or `Corner` region the boundary pass reported that
    /// holds the settled seed: the section there runs along a side of
    /// the wall's rectangle, or leaves it at a corner, within the band.
    Region(&'s SsiBoundaryContact),
}

/// **What [`ImplicitSection::read_about`] reads at a seed**: the
/// section there, owned, [`SectionReading`]'s two answers.
#[derive(Clone, Debug)]
pub enum SectionAt {
    /// The certified branch whose tube holds the settled seed, in world
    /// coordinates.
    Branch(Box<SsiBranch>),
    /// The `Side` or `Corner` region the boundary pass reported that
    /// holds the settled seed.
    Region(SsiBoundaryContact),
}

/// **A region the boundary pass reported, beside its row**
/// ([`ImplicitSection::region_rows`]).
#[derive(Clone, Debug)]
pub(crate) struct RegionRow {
    /// The region.
    pub(crate) region: SsiBoundaryContact,
    /// A `Side` region's row certified as the branch along it, or why
    /// it does not certify; `None` for a `Corner` region, which has no
    /// row.
    pub(crate) row: Option<Result<SsiBranch, SsiError>>,
}

/// **What a boundary pass was run over**: the partner (its `f64`
/// scalars, by their round-trip rendering), the wall by its content (its
/// knots, control points and weights, digested), the domain and the
/// band, bit for bit. The wall is read by content, not address: a pose
/// re-served from a copy of its operands carries the same pass. A pass carries to a section only
/// over the same key ([`ImplicitSection::with_pass`]), as a chart minted
/// once carries only to its own wall ([`ImplicitSection::of_charted`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PassKey {
    partner: String,
    wall: u64,
    domain: [u64; 6],
    band: [u64; 2],
}

/// A digest of a wall's knots, control points and weights, bit for bit.
fn wall_digest(wall: &NurbsSurface<f64>) -> u64 {
    use core::hash::{Hash as _, Hasher as _};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?} {:?}", wall.knot_values_u(), wall.knot_values_v()).hash(&mut h);
    for p in wall.control() {
        [p.x, p.y, p.z].map(f64::to_bits).hash(&mut h);
    }
    for w in wall.weights() {
        w.to_bits().hash(&mut h);
    }
    h.finish()
}

/// What the section is read over, fixed by [`ImplicitSection::of`].
struct Lane<'a> {
    form: ImplicitForm,
    wall: ImplicitWall<'a>,
    wall_op: SsiOperand<'a, f64>,
    sys: ImplicitChartR2<'a>,
    /// The march's context.
    ctx: MarchContext<2>,
    seed_floor: SweepFloor<UvRect>,
    /// The node boxes a march ends on entering, by node
    /// ([`ImplicitSection::hand_criticals`]).
    nodes: Vec<UvRect>,
    /// Each node's chart point, by node: where an arc entering its box
    /// is carried on to.
    node_at: Vec<(f64, f64)>,
    /// The boxes of the decided critical points, nodes' and touches':
    /// each proved to hold the one zero of `∇φ` in it, claimed as
    /// regions by seeding and accounting.
    claimed: Vec<UvRect>,
}

impl Lane<'_> {
    /// The ends' reader over this lane.
    fn ends(&self) -> Ends<'_, ImplicitChartR2<'_>, 1, 2> {
        Ends::implicit(
            &self.sys,
            self.ctx,
            &self.wall_op,
            self.wall.band(),
            (&self.nodes, &self.node_at),
        )
    }

    /// Whether the partner's form over the cell's box is clear of zero
    /// (module docs).
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] where the form over the cell
    /// does not certify.
    fn excluded(&self, cell: UvRect) -> Result<bool, SsiError> {
        ChartPhi(&self.form)
            .clear_of_zero(self.wall.boxes(), cell.window())
            .ok_or(SsiError::UnsupportedCertificate { what: FORM_REFUSED })
    }
}

/// The exclusion's refusal of a cell whose form does not certify.
const FORM_REFUSED: &str = "the partner's form over a cell of the NURBS wall does not \
     certify — the wall's enclosure refused there";

/// **The section of a plane, cylinder, cone, sphere or ring torus and a NURBS wall**
/// (module docs): the operands checked, the boundary pass run once, and
/// every branch certified so far.
pub struct ImplicitSection<'a> {
    lane: Lane<'a>,
    /// The boundary pass, once a reading has run it.
    pass: OnceCell<BoundaryPass<[f64; 2]>>,
    banked: Banked<UvRect>,
    /// The seeds the closed loops were sought from.
    seeds: u32,
}

impl core::fmt::Debug for ImplicitSection<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            lane,
            pass,
            banked,
            seeds: _,
        } = self;
        f.debug_struct("ImplicitSection")
            .field("partner", lane.sys.partner)
            .field("domain", &lane.wall.domain())
            .field("band", &lane.wall.band())
            .field("crossings", &pass.get().map(|p| p.crossings.len()))
            .field("regions", &pass.get().map(|p| p.contacts.len()))
            .field("branches", &banked.branches.len())
            .finish_non_exhaustive()
    }
}

impl<'a> ImplicitSection<'a> {
    /// **The section of `partner` and `wall`** over `domain` at `band`:
    /// the partner's form read, the operands checked, the wall's chart
    /// speeds and both floors minted, and the march's tolerance derived.
    /// The boundary pass runs at the first reading that needs it.
    ///
    /// # Errors
    ///
    /// [`SsiError::WrongLane`] for a partner that is not a plane, a
    /// cylinder, a cone, a sphere or a ring torus, [`SsiError::OperandNotFinite`]
    /// for an operand that is not finite, and [`ImplicitWall::of`]'s and
    /// the seeding floor's refusals.
    pub fn of(
        partner: &'a Surface<f64>,
        wall: &'a NurbsSurface<f64>,
        domain: SsiDomain,
        band: Band,
    ) -> Result<Self, SsiError> {
        Self::within(
            partner,
            (wall, ChartedNurbs::mint),
            domain,
            band,
            SSI_MAX_STEPS,
        )
    }

    /// [`ImplicitSection::of`] with the wall's chart had from `chart`,
    /// called where [`ImplicitSection::of`] mints it: [`ChartedNurbs::mint`]
    /// itself, or a chart a caller minted once for the operation and hands
    /// to every section of that wall. **The chart must be of `wall`**, as
    /// a mint of it is: the door checks that it is the very surface, in
    /// every build, and refuses otherwise.
    ///
    /// # Errors
    ///
    /// As [`ImplicitSection::of`], with the chart's own refusals where it
    /// mints, and [`SsiError::WrongLane`] where the chart is of another
    /// surface.
    pub fn of_charted(
        partner: &'a Surface<f64>,
        (wall, chart): (
            &'a NurbsSurface<f64>,
            impl FnOnce(&'a NurbsSurface<f64>) -> Result<ChartedNurbs<'a, f64>, SsiError>,
        ),
        domain: SsiDomain,
        band: Band,
    ) -> Result<Self, SsiError> {
        Self::within(partner, (wall, chart), domain, band, SSI_MAX_STEPS)
    }

    /// [`ImplicitSection::of_charted`] under a step budget of `max_steps`
    /// a branch.
    pub(super) fn within(
        partner: &'a Surface<f64>,
        (wall, chart): (
            &'a NurbsSurface<f64>,
            impl FnOnce(&'a NurbsSurface<f64>) -> Result<ChartedNurbs<'a, f64>, SsiError>,
        ),
        domain: SsiDomain,
        band: Band,
        max_steps: usize,
    ) -> Result<Self, SsiError> {
        // A partner that is not finite is refused by its kind's name
        // before its form is read, whose frame would refuse it as no
        // partner at all.
        if let Some(kind) = ImplicitForm::kind(partner.kind()) {
            finite_operand(kind, partner)?;
        }
        let form = ImplicitForm::of(partner).map_err(|_| SsiError::WrongLane {
            expected: concat!(
                implicit_partners!(),
                " and a NURBS surface traced on the wall's chart"
            ),
        })?;
        let read = ImplicitWall::of_charted((wall, chart), domain, band)?;
        let (ud, vd) = (wall.knot_values_u().domain(), wall.knot_values_v().domain());
        let root = UvRect { u: ud, v: vd };
        let speed = read.charted().speeds().max();
        let seed_floor =
            SweepFloor::chart(root, domain.scale().seed_floor(), speed, FloorKind::Seeding)?;
        let ctx = MarchContext::<2> {
            domain: [[ud.0, ud.1], [vd.0, vd.1]],
            extent: domain.extent,
            tol: read.march_tol(),
            max_steps,
            spent: Default::default(),
        };
        let wall_op = SsiOperand::Nurbs(read.charted().clone());
        Ok(Self {
            lane: Lane {
                form,
                wall: read,
                wall_op,
                sys: ImplicitChartR2::new(partner, wall),
                ctx,
                seed_floor,
                nodes: Vec::new(),
                node_at: Vec::new(),
                claimed: Vec::new(),
            },
            pass: OnceCell::new(),
            banked: Banked::new(branch_chart_tubes),
            seeds: 0,
        })
    }

    /// **The boundary pass (C3)**, run at its first asking and kept: the
    /// pair's classification reads it before its regularity sweep, and
    /// [`ImplicitSection::all`] reads the same pass.
    ///
    /// # Errors
    ///
    /// The pass's refusal.
    pub(crate) fn pass(&self) -> Result<&BoundaryPass<[f64; 2]>, SsiError> {
        passed(&self.pass, || self.lane.wall.pass(&self.lane.form))
    }

    /// **The section of a plane read at a pivot**, `lift` its stored
    /// plane's height of the pivot ([`ImplicitForm::lifted`]): the exact
    /// empty answers its readings decide are the stored plane's.
    pub(crate) fn lifted(self, lift: Interval) -> Self {
        if self.pass.get().is_some() {
            unreachable!("a section is lifted before its boundary pass runs");
        }
        Self {
            lane: Lane {
                form: self.lane.form.lifted(lift),
                ..self.lane
            },
            ..self
        }
    }

    /// **The section read about `anchor` by its door**
    /// ([`super::pose::Anchor`]): its operands are the world's re-posed
    /// about it, and every carrier it fits is put on the world's grid
    /// about it before it is certified ([`super::system::SectionSystem::grid`]).
    pub(crate) fn on_grid(mut self, anchor: super::pose::Anchor) -> Self {
        self.lane.sys.grid = anchor;
        self
    }

    /// What this section's boundary pass is run over ([`PassKey`]).
    pub(crate) fn pass_key(&self) -> PassKey {
        let d = self.lane.wall.domain();
        // The lift's ends only name the pass: `{:e}` renders each exactly,
        // and nothing compares them or branches on them.
        let lift = self.lane.form.lift();
        PassKey {
            partner: format!(
                "{:?} lifted [{:e}, {:e}]",
                self.lane.sys.partner,
                certified_lo(lift),
                certified_hi(lift)
            ),
            wall: wall_digest(self.lane.sys.wall),
            domain: [
                d.center.x,
                d.center.y,
                d.center.z,
                d.half_extent,
                d.extent,
                d.floor_scale,
            ]
            .map(f64::to_bits),
            band: [
                self.lane.wall.band().zero(),
                self.lane.wall.band().escalate(),
            ]
            .map(f64::to_bits),
        }
    }

    /// The section with its boundary pass already run
    /// ([`ImplicitSection::pass`]'s answer carried from an earlier reading
    /// of this pair), so no reading runs it again, where it was run over
    /// this section's own partner, wall, domain and band.
    ///
    /// # Errors
    ///
    /// [`SsiError::WrongLane`] for a pass run over another key, in every
    /// build, before any reading.
    pub(crate) fn with_pass(
        self,
        (key, pass): (&PassKey, BoundaryPass<[f64; 2]>),
    ) -> Result<Self, SsiError> {
        if *key != self.pass_key() {
            return Err(SsiError::WrongLane {
                expected: "a boundary pass run over the section's own partner, wall, domain \
                           and band",
            });
        }
        Ok(Self {
            pass: OnceCell::from(pass),
            ..self
        })
    }

    /// **The section with the classification's decided critical points
    /// handed in** (C5): `nodes`, each node's box, which a march ends on
    /// entering and an arc is carried through to the node's chart point
    /// beside it (C5's node end), indexed as the branches' node tips
    /// ([`super::BranchTip::Node`]); and `claimed`, every decided point's
    /// box, nodes' and touches', each holding the one zero of `∇φ` in
    /// it, which seeding skips and accounting reads as a region.
    pub(crate) fn hand_criticals(&mut self, nodes: &[(UvRect, (f64, f64))], claimed: &[UvRect]) {
        self.lane.nodes = nodes.iter().map(|&(r, _)| r).collect();
        self.lane.node_at = nodes.iter().map(|&(_, at)| at).collect();
        self.lane.claimed = claimed.to_vec();
    }

    /// The wall's chart enclosures, minted once for the section.
    pub(crate) fn boxes(&self) -> &super::enclose::NurbsBoxes<'a, f64> {
        self.lane.wall.boxes()
    }

    /// The accounting floor over the wall's rectangle.
    pub(crate) fn account_floor(&self) -> SweepFloor<UvRect> {
        self.lane.wall.account_floor()
    }

    /// The partner's form, as the section reads it.
    pub(crate) fn form(&self) -> &ImplicitForm {
        &self.lane.form
    }

    /// **What holds `seed`** (module docs): the seed's foot on the wall,
    /// settled onto the section by Newton, is the state the answer is
    /// selected by.
    ///
    /// # Errors
    ///
    /// [`SsiError::FootPointInconclusive`] when the wall's foot will not
    /// converge, [`SsiError::SeedRefinementFailed`] when the state will
    /// not settle onto the section, [`SsiError::SeedOffDomain`] when it
    /// settles outside the wall's rectangle, the transversality decision
    /// at the settled state, the boundary pass's, any refusal of the
    /// trace, the fit or the certificate, and
    /// [`SsiError::SeedOutsideChartTube`] where the certified branch's
    /// tube does not hold the settled state.
    pub fn branch_at(&mut self, seed: Point3<f64>) -> Result<SectionReading<'_>, SsiError> {
        let (u, v) = foot(
            self.lane.wall.charted().surface(),
            seed,
            self.lane.wall.band(),
        )?;
        let x = self.lane.ends().settle([u, v])?;
        if let Some(i) = self.banked.holding(&x) {
            return Ok(SectionReading::Branch(&self.banked.branches[i]));
        }
        let pass = passed(&self.pass, || self.lane.wall.pass(&self.lane.form))?;
        if let Some(i) = pass.regions.iter().position(|r| r.holds_state(&x)) {
            return Ok(SectionReading::Region(&pass.contacts[i]));
        }
        let i = self.banked.through(&self.lane.ends(), x, &pass.crossings)?;
        Ok(SectionReading::Branch(&self.banked.branches[i]))
    }

    /// **Whether `carrier` over `params` runs beside the branch that `seed`
    /// names** ([`ImplicitSection::branch_at`]): it is certified on this
    /// section as a branch is, and its tube holds the state that `seed`
    /// settles to. The branch's own tube holds that state, so the two are one
    /// arc of the section. A carrier with unequal weights is read whole.
    ///
    /// # Errors
    ///
    /// The seed's refusals ([`ImplicitSection::branch_at`]), and the
    /// certificate's of `carrier`.
    pub fn runs_beside(
        &self,
        (carrier, params): (&NurbsCurve3<f64>, (f64, f64)),
        seed: Point3<f64>,
    ) -> Result<bool, SsiError> {
        let (u, v) = foot(
            self.lane.wall.charted().surface(),
            seed,
            self.lane.wall.band(),
        )?;
        let ends = self.lane.ends();
        let x = ends.settle([u, v])?;
        self.banked
            .runs_beside(&ends, x, super::printed_piece(carrier, params)?)
    }

    /// **The section of `partner` and `wall` at `seed`, read about the
    /// pair's own point** (`pose`): where the anchor of the wall's net
    /// and the partner's frame origin is not the world's, both are
    /// re-posed exactly about it, the wall's chart minted afresh from its
    /// re-posed net, the section read there at the re-posed seed
    /// ([`ImplicitSection::branch_at`]), and a branch written back
    /// exactly; otherwise the section of the pair as it stands, the
    /// wall's chart had from `chart` ([`ImplicitSection::of_charted`]).
    /// A region is a chart's, which a translation leaves alone. The seed
    /// only chooses the branch, so its re-posing need not be exact. The
    /// inner result is the reading's: [`ImplicitSection::branch_at`]'s
    /// refusal.
    ///
    /// # Errors
    ///
    /// [`ImplicitSection::of_charted`]'s.
    pub fn read_about<'s>(
        partner: &'s Surface<f64>,
        (wall, chart): (
            &'s NurbsSurface<f64>,
            impl FnOnce(&'s NurbsSurface<f64>) -> Result<ChartedNurbs<'s, f64>, SsiError>,
        ),
        domain: SsiDomain,
        band: Band,
        seed: Point3<f64>,
    ) -> Result<Result<SectionAt, SsiError>, SsiError> {
        let owned = |r: SectionReading<'_>| match r {
            SectionReading::Branch(b) => SectionAt::Branch(Box::new(b.clone())),
            SectionReading::Region(c) => SectionAt::Region(*c),
        };
        let anchor = super::pose::Anchor::of_net(&[wall], partner.frame().map(|f| f.origin()));
        if anchor.is_world() {
            let mut section = ImplicitSection::of_charted(partner, (wall, chart), domain, band)?;
            return Ok(section.branch_at(seed).map(owned));
        }
        let (posed_partner, posed_wall) = (anchor.partner(partner), anchor.wall(wall));
        let domain = SsiDomain {
            center: anchor.about(domain.center),
            ..domain
        };
        let mut section = ImplicitSection::of_charted(
            &posed_partner,
            (&posed_wall, ChartedNurbs::mint),
            domain,
            band,
        )?
        .on_grid(anchor);
        Ok(section
            .branch_at(anchor.about(seed))
            .map(owned)
            .and_then(|at| match at {
                SectionAt::Branch(b) => {
                    let world = [
                        partner.clone(),
                        Surface::Nurbs(std::sync::Arc::new(wall.clone())),
                    ];
                    let b = anchor.branch_written_back(*b, world)?;
                    Ok(SectionAt::Branch(Box::new(b)))
                }
                region @ SectionAt::Region(_) => Ok(region),
            }))
    }

    /// **Each region the boundary pass reported, beside its row** (C2,
    /// C3), in the pass's order: a `Side` region's row certified as the
    /// branch along it ([`ImplicitSection::row_branch`]), or why it does
    /// not certify; a `Corner` region has no row. Only the pass's own
    /// `Side` regions are read so: a side the pass decided by its
    /// crossings, or cleared, has its section traced as any branch is,
    /// and a row read along it too would be a second carrier for one arc.
    ///
    /// # Errors
    ///
    /// The boundary pass's refusal.
    pub(crate) fn region_rows(&self) -> Result<Vec<RegionRow>, SsiError> {
        Ok(self
            .pass()?
            .contacts
            .iter()
            .map(|&region| RegionRow {
                region,
                row: match region {
                    SsiBoundaryContact::Side { side, .. } => Some(self.row_branch(side)),
                    SsiBoundaryContact::Corner { .. } => None,
                },
            })
            .collect())
    }

    /// **A side's row, certified as a branch** (C2): the row along
    /// `side` of the wall's net, verbatim, with the side's own line on
    /// the wall's chart as its pcurve, on the row's parameter, certified
    /// on the chart lane as a marched branch is; limb 3 holds it by its
    /// side arm, so it certifies where the boundary pass reads the side
    /// within ε of the plane, decided Zero whatever its sign, and no zero
    /// beside it reads apart from it. Its two ends are the side's own. Read for a reported `Side` region only
    /// ([`ImplicitSection::region_rows`]).
    ///
    /// # Errors
    ///
    /// The march tolerance's refusal, [`SsiError::ChartRow`] where the
    /// row does not read, and the certificate's refusal, on the line in parts
    /// where limb 3 refused it whole ([`super::boundary::KnownRow::cut`]).
    fn row_branch(&self, side: super::ChartSide) -> Result<SsiBranch, SsiError> {
        use super::boundary::{BoundaryPoint, WALL_CHART};
        let ends = self.lane.ends();
        let known = || super::boundary::KnownRow::of(self.lane.wall.charted().surface(), side);
        let whole = known()?;
        let (lo, hi) = whole.domain();
        let end = |t: f64| BoundaryPoint {
            chart: WALL_CHART,
            side,
            t,
        };
        let march_tol = super::seam_tol(ends.ctx.tol, ends.band)?;
        let ends_at = || super::BranchEnd::Rim {
            from: end(lo),
            to: end(hi),
        };
        match ends.certified_row(whole, ends_at(), march_tol) {
            Err(e) if tube_refused(&e) => ends.certified_row(known()?.cut()?, ends_at(), march_tol),
            answered => answered,
        }
    }

    /// **Every branch, and the proof they are all of them** (module
    /// docs). Branches [`ImplicitSection::branch_at`] already certified
    /// are kept, and their crossings are not traced again.
    ///
    /// # Errors
    ///
    /// The boundary pass's, the
    /// seeding sweep's, any refusal of the
    /// trace, the fit or the certificate on a branch between crossings
    /// or of a closed loop's march where no tube holds its seed, and the
    /// accounting's ([`SsiError::ExhaustivenessInconclusive`],
    /// [`SsiError::CellBudget`]).
    pub fn all(mut self) -> Result<SsiOutcome, SsiError> {
        self.read_all()
    }

    /// [`ImplicitSection::all`], the section kept for a reader to ask its
    /// branches finer ([`ImplicitSection::finer`]).
    ///
    /// # Errors
    ///
    /// As [`ImplicitSection::all`].
    pub(crate) fn read_all(&mut self) -> Result<SsiOutcome, SsiError> {
        let lane = &self.lane;
        // Every whole reading marches, so the march's tolerance is met
        // first, ahead of the pass whose crossings it would settle.
        let ends = lane.ends();
        let pass = passed(&self.pass, || lane.wall.pass(&lane.form))?;
        // A cell inside a decided point's box is that point's: no seed.
        // A cost guard and nothing depends on it: a seed in a node's box
        // is off the domain ([`RectExit::holds_domain`]), and none in a
        // touch's box settles, so the section is the same without it.
        let seeds = exhaust::seed_chart_partner(lane.seed_floor, |cell| {
            Ok(cell.covered_by(&lane.claimed) || lane.excluded(cell)?)
        })?;
        #[allow(clippy::cast_possible_truncation)]
        {
            self.seeds = seeds.len() as u32;
        }

        for branch in ends.branches(&self.banked.open(&pass.crossings))? {
            self.banked.bank(branch);
        }
        let states = seeds.iter().map(|&(u, v)| [u, v]);
        let regions: Vec<UvRect> = pass.regions.iter().chain(&lane.claimed).copied().collect();
        let open = self.banked.open(&pass.crossings);
        self.banked.closed_loops(&ends, states, &regions, &open)?;
        self.accounted()
    }

    /// **The outcome with the branches `which` names on shorter spans**
    /// ([`Banked::finer`]), accounted over their new tubes, or none where
    /// no span of theirs is left to halve.
    ///
    /// # Errors
    ///
    /// The accounting's.
    pub(crate) fn finer(
        &mut self,
        which: impl Fn(usize) -> bool,
    ) -> Result<Option<SsiOutcome>, SsiError> {
        if self.banked.finer(&self.lane.ends(), which) {
            self.accounted().map(Some)
        } else {
            Ok(None)
        }
    }

    /// The banked branches as the section's, accounted over their tubes.
    fn accounted(&self) -> Result<SsiOutcome, SsiError> {
        let lane = &self.lane;
        let pass = passed(&self.pass, || lane.wall.pass(&lane.form))?;
        let regions: Vec<UvRect> = pass.regions.iter().chain(&lane.claimed).copied().collect();
        let exhaustiveness = exhaust::account_chart_partner(
            (&self.banked.tubes.concat(), &regions, &pass.clear),
            lane.wall.account_floor(),
            |cell| lane.excluded(cell),
        )?;
        Ok(SsiOutcome {
            branches: self.banked.branches.clone(),
            boundary: pass.contacts.clone(),
            exhaustiveness,
            seeds: self.seeds,
        })
    }
}

/// Whether limb 3's reading of its windows is what refused, which windows
/// over shorter parts of the carrier may answer.
fn tube_refused(e: &SsiError) -> bool {
    matches!(
        e,
        SsiError::TubeStraddles { .. }
            | SsiError::TubeNotOneArc { .. }
            | SsiError::TubeProbeSilent { .. }
            | SsiError::CertificateEscalated {
                limb: super::SsiLimb::Tube,
                ..
            }
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Vec3};

    use super::{ImplicitSection, SectionReading};
    use crate::ssi::handle::TubeCell;
    use crate::ssi::{ChartAxis, ChartEnd, SsiBoundaryContact, SsiDomain};

    /// A biquadratic over `[0, 1]²` whose height is `z(i, j)` at control
    /// point `(i, j)`.
    fn net(z: &dyn Fn(usize, usize) -> f64) -> NurbsSurface<f64> {
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                Point3::new(0.5 * i as f64, 0.5 * j as f64, z(i, j))
            })
            .collect();
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap()
    }

    /// The horizontal plane at height `h`.
    fn level(h: f64) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.5, h),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    fn domain() -> SsiDomain {
        SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        }
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// **The march round a closed wall leaves through the seam's other
    /// side** (`Ends::march_from`, the wall's own lane): the march alone
    /// of `ssi::pair`'s `a_plane_across_a_closed_walls_seam_is_one_lap`,
    /// and red as it is.
    #[test]
    fn a_planes_march_round_a_closed_wall_reaches_the_seam() {
        use crate::ssi::pair::tests::{across_the_tube, unit_tube};
        let (plane, tube) = (level(0.1), unit_tube());
        let section = ImplicitSection::of(&plane, &tube, across_the_tube(), band()).unwrap();
        let crossings = &section.pass().expect("the seam's two crossings").crossings;
        assert_eq!(crossings.len(), 2);
        let ended = section
            .lane
            .ends()
            .march_from(crossings[0], crossings, &[true, false]);
        assert!(
            matches!(ended, Ok((crate::ssi::ends::Far::Crossing(1), _))),
            "{ended:?}"
        );
    }

    /// **A branch on shorter spans is banked with its own tube**
    /// ([`ImplicitSection::finer`]): a ball about the middle of a bent plate
    /// meets it in one loop, whose finer carrier has more control points;
    /// the tube banked with it, which the section is then accounted over,
    /// is its certificate's, and not the one of the longer spans.
    ///
    /// Red against the tube left as it was.
    #[test]
    fn a_branch_on_shorter_spans_is_banked_with_its_own_tube() {
        let wall = net(&|i, _| [0.05, -0.05, 0.05][i]);
        let ball = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.5, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.3, geom_core::Tol::witness()),
        };
        let band = Band::new(1e-6, 1e-5).unwrap();
        let mut section = ImplicitSection::of(&ball, &wall, domain(), band).unwrap();
        let before = section.read_all().unwrap().branches;
        let old = format!("{:?}", section.banked.tubes);
        let after = section.finer(|_| true).unwrap().expect("spans to halve");
        assert_eq!((before.len(), after.branches.len()), (1, 1));
        let points = |b: &crate::ssi::SsiBranch| b.locus().net().control().len();
        assert!(points(&after.branches[0]) > points(&before[0]));
        let banked = format!("{:?}", section.banked.tubes);
        assert_ne!(banked, old, "the longer spans' tube");
        let own = section.banked.bank(after.branches[0].clone());
        assert_eq!(banked, format!("{:?}", [&section.banked.tubes[own]]));
    }

    /// **A plane section of a chart minted once reads as of a fresh
    /// mint.** [`ImplicitSection::of_charted`] handed the wall's chart,
    /// minted once and shared by two sections in turn (the second reads
    /// every cell the first formed), answers both seeds with the same
    /// branches and tubes as [`ImplicitSection::of`], bit for bit.
    #[test]
    fn a_plane_section_of_a_chart_minted_once_reads_as_a_fresh_mint() {
        let (plane, wall) = (level(0.1), net(&|i, _| [0.25, -0.25, 0.25][i]));
        let r = 0.1_f64.sqrt();
        let read = |mut section: ImplicitSection<'_>| {
            for x in [0.5 - r, 0.5 + r] {
                section.branch_at(Point3::new(x + 1e-3, 0.4, 0.1)).unwrap();
            }
            format!("{:?} {:?}", section.banked.branches, section.banked.tubes)
        };
        let fresh = read(ImplicitSection::of(&plane, &wall, domain(), band()).unwrap());
        let chart = super::ChartedNurbs::mint(&wall).unwrap();
        for turn in 0..2 {
            let charted = ImplicitSection::of_charted(
                &plane,
                (&wall, |_| Ok(chart.clone())),
                domain(),
                band(),
            )
            .unwrap();
            assert!(
                read(charted) == fresh,
                "turn {turn}: the charted section reads otherwise"
            );
        }
    }

    /// **A chart of another wall is refused.**
    /// [`ImplicitSection::of_charted`] handed another wall's chart refuses
    /// with [`SsiError::WrongLane`] in every build, before any reading.
    #[test]
    fn a_chart_of_another_wall_is_refused() {
        let plane = level(0.1);
        let (wall, other) = (
            net(&|i, _| [0.25, -0.25, 0.25][i]),
            net(&|i, _| [0.3, -0.2, 0.3][i]),
        );
        let chart = super::ChartedNurbs::mint(&other).unwrap();
        let got =
            ImplicitSection::of_charted(&plane, (&wall, |_| Ok(chart.clone())), domain(), band());
        assert!(
            matches!(got, Err(super::SsiError::WrongLane { .. })),
            "a mispaired chart came back {:?}",
            got.err()
        );
    }

    /// **A boundary pass carries only to its own section.** The trough's
    /// pass, run once, carries to a fresh section of the same plane,
    /// wall, domain and band, which then reads both branches; handed to
    /// a section at another height, or of another band, it is refused
    /// with [`SsiError::WrongLane`] before any reading.
    #[test]
    fn a_boundary_pass_carries_only_to_its_own_section() {
        let wall = net(&|i, _| [0.25, -0.25, 0.25][i]);
        let (low, high) = (level(0.1), level(0.2));
        let first = ImplicitSection::of(&low, &wall, domain(), band()).unwrap();
        let (key, pass) = (first.pass_key(), first.pass().unwrap().clone());
        let same = ImplicitSection::of(&low, &wall, domain(), band())
            .unwrap()
            .with_pass((&key, pass.clone()))
            .unwrap();
        assert_eq!(
            same.all().unwrap().branches.len(),
            2,
            "the carried pass reads"
        );
        let wider = Band::new(2e-9, 2e-8).unwrap();
        for (what, other) in [
            (
                "another height",
                ImplicitSection::of(&high, &wall, domain(), band()),
            ),
            (
                "another band",
                ImplicitSection::of(&low, &wall, domain(), wider),
            ),
        ] {
            let got = other.unwrap().with_pass((&key, pass.clone()));
            assert!(
                matches!(got, Err(super::SsiError::WrongLane { .. })),
                "{what}: a foreign pass came back {:?}",
                got.err()
            );
        }
    }

    /// **Each seed is answered by the branch through it.** The trough
    /// `z = (x − ½)²` cut at `z = 0.1` has two branches, at
    /// `x = ½ ± √0.1`. A seed beside each is answered by a branch whose
    /// certified tube holds the state it settled to, the two answers are
    /// different branches, a second seed on a branch already certified
    /// traces nothing, and `all` keeps both and accounts the rectangle.
    #[test]
    fn each_seed_is_answered_by_the_branch_through_it() {
        let (plane, wall) = (level(0.1), net(&|i, _| [0.25, -0.25, 0.25][i]));
        let mut section = ImplicitSection::of(&plane, &wall, domain(), band()).unwrap();
        let r = 0.1_f64.sqrt();
        for x in [0.5 - r, 0.5 + r] {
            let SectionReading::Branch(branch) =
                section.branch_at(Point3::new(x + 1e-3, 0.4, 0.1)).unwrap()
            else {
                panic!("the seed beside x = {x} settles on a branch");
            };
            let mid = branch.witness;
            assert!(
                (mid.x - x).abs() < 1e-6,
                "the branch at x = {x} passes {mid:?}"
            );
        }
        assert_eq!(section.banked.branches.len(), 2, "two branches certified");
        for (i, x) in [0.5 - r, 0.5 + r].into_iter().enumerate() {
            let tube = &section.banked.tubes[i];
            let state = [x, 0.7];
            assert!(
                tube.iter().any(|c| c.holds_state(&state)),
                "branch {i}'s tube holds the section at x = {x}"
            );
        }
        section.branch_at(Point3::new(0.5 + r, 0.7, 0.1)).unwrap();
        assert_eq!(
            section.banked.branches.len(),
            2,
            "a seed on a certified branch is that branch"
        );
        let out = section.all().unwrap();
        assert_eq!(out.branches.len(), 2, "{out:?}");
        assert!(out.exhaustiveness.accounted > 0, "{}", out.exhaustiveness);
    }

    /// **A seed a side region holds is answered by the region.** The
    /// plane `z = 0` holds the bottom row of a wall rising from it, which
    /// the boundary pass reports as a `Side` region; a seed on that row
    /// settles in the region, and the region is the answer.
    #[test]
    fn a_seed_in_a_side_region_is_answered_by_it() {
        let (plane, wall) = (level(0.0), net(&|_, j| 0.5 * j as f64));
        let mut section = ImplicitSection::of(&plane, &wall, domain(), band()).unwrap();
        let reading = section.branch_at(Point3::new(0.5, 0.0, 0.0)).unwrap();
        let SectionReading::Region(SsiBoundaryContact::Side { side, .. }) = reading else {
            panic!("the bottom row is a side region, got {reading:?}");
        };
        assert_eq!(
            (side.fixed, side.end),
            (ChartAxis::V, ChartEnd::Low),
            "the region is the bottom row"
        );
    }

    /// **A side region's row certifies as the branch along the side.**
    /// The plane `z = 0` holds the bottom row of a wall rising from it:
    /// the pass reports that one `Side` region, and its row, read with the
    /// side's own line as its pcurve, certifies on the chart lane, runs
    /// the whole side, and its pcurve holds the side fixed. Red against
    /// the row read off another side, and against the line put on another
    /// side of the chart. The top row, a metre off the plane and no
    /// region of the pass, is refused by its certificate's on-locus limb.
    #[test]
    fn a_side_regions_row_certifies_as_the_branch_along_it() {
        use crate::ssi::{SsiError, SsiLimb};
        let (plane, wall) = (level(0.0), net(&|_, j| 0.5 * j as f64));
        let section = ImplicitSection::of(&plane, &wall, domain(), band()).unwrap();
        let rows = section.region_rows().expect("the pass reads");
        let [row] = rows.as_slice() else {
            panic!("one region, the bottom row: {rows:?}");
        };
        let SsiBoundaryContact::Side { side, .. } = row.region else {
            panic!("the bottom row is a side region: {:?}", row.region);
        };
        assert_eq!((side.fixed, side.end), (ChartAxis::V, ChartEnd::Low));
        let branch = row
            .row
            .clone()
            .expect("a side region has a row")
            .expect("the bottom row certifies");
        assert_eq!(branch.params(), (0.0, 1.0), "the row runs the whole side");
        for t in [0.0, 0.3, 1.0] {
            let p = branch.carrier().eval(t);
            assert!(
                p.z.abs() <= 1e-12,
                "the row at {t} lies on the plane: {p:?}"
            );
            let foot = branch.pcurve_b.as_ref().expect("a wall pcurve").eval(t);
            assert_eq!(
                (foot.x, foot.y),
                (t, 0.0),
                "the pcurve at {t} is the side's line"
            );
        }
        let top = crate::ssi::ChartSide {
            fixed: ChartAxis::V,
            end: ChartEnd::High,
        };
        let refused = section.row_branch(top);
        assert!(
            matches!(
                refused,
                Err(SsiError::CertificateLimb {
                    limb: SsiLimb::OnLocus,
                    ..
                })
            ),
            "the top row stands a metre off the plane, and its on-locus limb refuses it: \
             {refused:?}"
        );
    }

    /// **A side that turns half round on its partner is a side region.** The
    /// wall is half of a loft from a circle of radius 1 to one of 1.2, as
    /// `sweep` writes it, a cubic of two spans round it; the sphere, its
    /// centre a little below the foot's, holds the foot. The slope across the
    /// foot is one-signed in pieces along it and not in one box over all of
    /// it. Red where it is read whole: no strip then decides the foot, and
    /// its own roots are looked for along a side that is all root.
    #[test]
    fn a_foot_half_round_on_a_sphere_is_a_side_region() {
        let ku = vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0];
        let ku = KnotVector::clamped(ku, 3).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let (y, x) = (0.691_609_371_345_924_2, 0.471_404_520_791_031_84);
        let half = [
            (1.0, 0.0),
            (1.0, y),
            (x, 1.0),
            (-x, 1.0),
            (-1.0, y),
            (-1.0, 0.0),
        ];
        let control = half
            .into_iter()
            .flat_map(|(x, y)| [(1.0, 0.0), (1.2, 1.0)].map(|(r, z)| Point3::new(r * x, r * y, z)));
        let (a, b) = (0.681_605_166_618_322, 0.630_601_937_481_870_8);
        let weights = [1.0, a, b, b, a, 1.0].into_iter().flat_map(|w| [w, w]);
        let wall = NurbsSurface::new(ku, kv, control.collect(), weights.collect()).unwrap();
        let below = 0.018_f64;
        let ball = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, -below),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0_f64.hypot(below), geom_core::Tol::witness()),
        };
        let section = ImplicitSection::of(&ball, &wall, domain(), band()).unwrap();
        let contacts = &section.pass().expect("the pass reads").contacts;
        let foot = contacts.iter().any(|region| {
            matches!(region, SsiBoundaryContact::Side { side, .. }
                if (side.fixed, side.end) == (ChartAxis::V, ChartEnd::Low))
        });
        assert!(foot, "the foot is a side region: {contacts:?}");
    }

    /// **A row that turns half way round is read in parts**: a ball through
    /// the lower rim of a flared wall that is one half turn, so the section
    /// runs along the whole side. Read over the whole side at once, the slope
    /// that the wall leaves the ball with holds zero, and so does limb 3's
    /// window.
    ///
    /// - At the first height no strip beside the side has that slope
    ///   one-signed whole. Red (the pass spends its cells on the roots of a
    ///   row that lies on the ball) where the strip is not read in parts.
    /// - At each the row certifies. Red at the last height, where the ball
    ///   meets the wall again a quarter of the way up, where the line is not
    ///   cut.
    #[test]
    fn a_half_turns_side_row_certifies_in_parts() {
        let rounded = core::f64::consts::FRAC_1_SQRT_2;
        let outline = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)];
        let control = outline
            .iter()
            .flat_map(|&(x, y)| [(1.0, 0.0), (1.2, 1.0)].map(|(r, z)| Point3::new(r * x, r * y, z)))
            .collect();
        let weights = (0..10).map(|i| if (i / 2) % 2 == 0 { 1.0 } else { rounded });
        let along = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let up = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let wall = NurbsSurface::new(along, up, control, weights.collect()).unwrap();
        let about = SsiDomain {
            center: Point3::new(0.0, 0.5, 0.5),
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        for height in [-0.018_f64, 0.32] {
            let ball = Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, height),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1f64.hypot(height), geom_core::Tol::witness()),
            };
            let section = ImplicitSection::of(&ball, &wall, about, band()).unwrap();
            let rows = section.region_rows();
            let rows = rows.unwrap_or_else(|e| panic!("{height}: the pass reads: {e:?}"));
            let [row] = rows.as_slice() else {
                panic!("{height}: one region, the bottom row: {rows:?}");
            };
            let branch = row.row.clone().expect("a side region has a row");
            let branch = branch.unwrap_or_else(|e| panic!("{height}: the row certifies: {e:?}"));
            let foot = branch.pcurve_b.as_ref().expect("a wall pcurve");
            for t in [0.0, 0.3, 0.77, 1.0] {
                let at = foot.eval(t);
                assert_eq!(
                    (at.x, at.y),
                    (t, 0.0),
                    "{height}: the side's own line at {t}"
                );
            }
        }
    }

    /// **A side region's row certifies on either side of the plane**
    /// (C2's side arm, D4). Two walls rise from the plane `z = 0`, each
    /// bottom row within ε along the whole side and meeting the plane at
    /// the corner `u = 0`: the pass reports each as a `Side` region. The
    /// row tilted `1e-10` below the plane at `u = 1` certifies, the wall
    /// crossing the plane just inside it; so does the row tilted `1e-10`
    /// above it, on the side the wall rises away from, where the wall
    /// meets the plane nowhere past the corner and no zero beside the
    /// row reads apart from it. Red under the side arm reading a stretch
    /// within ε by its sign.
    #[test]
    fn a_side_regions_row_certifies_on_either_side_of_the_plane() {
        let plane = level(0.0);
        for dz in [-1e-10, 1e-10] {
            let wall = net(&|i, j| {
                if j == 0 {
                    dz * 0.5 * i as f64
                } else {
                    0.5 * j as f64
                }
            });
            let section = ImplicitSection::of(&plane, &wall, domain(), band()).unwrap();
            let rows = section.region_rows().expect("the pass reads");
            let [row] = rows.as_slice() else {
                panic!("dz {dz:e}: one region, the bottom row: {rows:?}");
            };
            assert!(
                matches!(row.region, SsiBoundaryContact::Side { .. }),
                "dz {dz:e}: the bottom row is a side region: {:?}",
                row.region
            );
            let got = row.row.clone().expect("a side region has a row");
            assert!(got.is_ok(), "dz {dz:e}: the row certifies: {got:?}");
        }
    }

    /// **A rim within ε of the plane certifies as the edge on either side
    /// of it; one in band past ε stays the exact empty answer** (D4,
    /// C3). The wall `z = y` rises from the plane `z = 0` through its
    /// bottom row, set flat `1e-10` and `5e-10` above the plane, tilted
    /// from `0` to `1e-10` above it, and crossing it from `−0.5e-10` to
    /// `0.5e-10`: each is decided Zero, a `Side` region, and its row
    /// certifies. Flat `3e-9` above it is in band and clear of the
    /// plane: no region, nothing read. Red under a row within ε read by
    /// its sign.
    #[test]
    fn a_rim_within_eps_certifies_on_either_side_and_one_past_it_stays_empty() {
        let plane = level(0.0);
        // Each bottom row's height at its `i`-th control point.
        type Bottom<'a> = &'a dyn Fn(usize) -> f64;
        // Each bottom row, and whether it is decided Zero (a region).
        let rows: [(&str, Bottom<'_>, bool); 5] = [
            ("flat 1e-10 above", &|_| 1e-10, true),
            ("flat 5e-10 above", &|_| 5e-10, true),
            ("tilted 0 to 1e-10", &|i| 0.5e-10 * i as f64, true),
            ("crossing", &|i| -0.5e-10 + 0.5e-10 * i as f64, true),
            ("flat 3e-9 above", &|_| 3e-9, false),
        ];
        for (what, bottom, zero) in rows {
            let wall = net(&|i, j| if j == 0 { bottom(i) } else { 0.5 * j as f64 });
            let section = ImplicitSection::of(&plane, &wall, domain(), band()).unwrap();
            let rows = section.region_rows().expect("the pass reads");
            if !zero {
                assert!(rows.is_empty(), "{what}: no region: {rows:?}");
                continue;
            }
            let [row] = rows.as_slice() else {
                panic!("{what}: one region, the bottom row: {rows:?}");
            };
            assert!(
                matches!(row.region, SsiBoundaryContact::Side { .. }),
                "{what}: the bottom row is a side region: {:?}",
                row.region
            );
            let got = row.row.clone().expect("a side region has a row");
            assert!(got.is_ok(), "{what}: the row certifies: {got:?}");
        }
    }

    /// A flat wall that fans out from its low side: its slope across the
    /// side is `rise` against `z` everywhere, and its derivative there runs
    /// `±fan` along the side, as a loft's wall between two of its corners
    /// does. The side stands `off` over the plane `z = 0`. Wall and plane
    /// are then turned together by `turn` about an axis askew to the
    /// world's.
    fn fanned(off: f64, rise: f64, fan: f64, turn: f64) -> (Surface<f64>, NurbsSurface<f64>) {
        let axis = Vec3::new(0.3, -0.5, 0.81).normalize();
        let turned = |v: Vec3<f64>| {
            let (s, c) = turn.sin_cos();
            v * c + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - c))
        };
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, 0.5 * (n % 3) as f64);
                let x = (0.5 * i as f64 - 0.5) * (1.0 + 2.0 * fan * j);
                Point3::origin() + turned(Vec3::new(x, 0.1 * j, off + rise * j))
            })
            .collect();
        let wall = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                turned(Vec3::unit_z()),
                turned(Vec3::unit_x()),
            ),
        };
        (plane, wall)
    }

    /// The turns the rows below ask of [`fanned`]; the first is none.
    const TURNS: [f64; 3] = [0.0, 2.0, 4.4];

    /// **The slope of a wall across a plane is as wide in every turn of the
    /// pair**: over a strip as long as the side it is the wall's own, to
    /// rounding. Red where it is read on the world's axes: turned by 2 rad
    /// a slope of 1 reads 0.1 to 1.9.
    #[test]
    fn a_walls_slope_across_a_plane_does_not_widen_with_the_turn() {
        use crate::ssi::boundary::Partner as _;
        use geom_core::interval::{certified_hi, certified_lo};
        for turn in TURNS {
            for rise in [1.0, -1.0] {
                let (plane, wall) = fanned(0.0, rise, 1.0, turn);
                let form = crate::ssi::residual::ImplicitForm::of(&plane).expect("a plane's form");
                let boxes = crate::ssi::enclose::NurbsBoxes::new(&wall);
                let strip = crate::ssi::enclose::UvWindow::new(0.0, 1.0, 0.0, 0.1).unwrap();
                let read = (&form).partial(&boxes, strip, false);
                let (lo, hi) = (certified_lo(read), certified_hi(read));
                assert!(
                    lo <= rise && rise <= hi && hi - lo < 1e-13,
                    "turned {turn}, slope {rise}: {lo} to {hi}"
                );
            }
        }
    }

    /// **A side on a plane or near it is read alike in every turn of the
    /// pair, and is a contact only within ε.** The side stands on the plane
    /// or some ε over it, and the wall leaves it away from the plane, or
    /// through it, where the zeros stand that height over the slope from the
    /// side. A region up to ε, one coincidence refused where the side is
    /// within ε and its zeros are not, and else no region. Red where the
    /// slope is read on the world's axes: turned, the shallow side has no
    /// strip, and refuses as a graze.
    #[test]
    fn a_side_near_a_plane_reads_alike_however_the_pair_is_turned() {
        use crate::ssi::SsiError;
        #[derive(Debug, PartialEq)]
        enum Read {
            Contact,
            Coincidence,
            Nothing,
        }
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let low = |s: &crate::ssi::ChartSide| (s.fixed, s.end) == (ChartAxis::V, ChartEnd::Low);
        // How many ε over the plane, the slope, and the answer.
        let sides = [
            (0.0, 1.0, Read::Contact),
            (0.0, -1.0, Read::Contact),
            (0.5, 1.0, Read::Contact),
            (0.5, -1.0, Read::Contact),
            (0.5, 0.1, Read::Contact),
            (0.5, -0.1, Read::Coincidence),
            (2.0, 1.0, Read::Nothing),
            (2.0, -1.0, Read::Nothing),
            (30.0, 1.0, Read::Nothing),
            (30.0, -1.0, Read::Nothing),
        ];
        for turn in TURNS {
            for (steps, rise, want) in &sides {
                let what = format!("turned {turn}, {steps} eps off, rising {rise}");
                let (plane, wall) = fanned(steps * band.zero(), *rise, 1.0, turn);
                let section = ImplicitSection::of(&plane, &wall, domain(), band).unwrap();
                let read = match section.region_rows() {
                    Err(SsiError::SideCoincidence { side, .. }) if low(&side) => Read::Coincidence,
                    Ok(rows) => match rows.as_slice() {
                        [] => Read::Nothing,
                        [row]
                            if matches!(&row.region,
                                SsiBoundaryContact::Side { side, .. } if low(side))
                                && matches!(&row.row, Some(Ok(_))) =>
                        {
                            Read::Contact
                        }
                        other => panic!("{what}: {other:?}"),
                    },
                    Err(e) => panic!("{what}: {e:?}"),
                };
                assert_eq!(&read, want, "{what}");
            }
        }
    }

    /// **A shallow wall's rim within ε builds on its far side and
    /// escalates as one coincidence on its near side** (C2's structural
    /// paragraph). The wall's slope across its bottom row is a tenth, the
    /// row `1e-10` above the plane `z = 0`. Rising away from the plane,
    /// the strip beside the row is clear: no zero beside it reads apart
    /// from it, so it is a `Side` region and its row certifies. Falling
    /// toward the plane, the exact branch lies about ε inside the row,
    /// its cover past ε but within the band: the row and that branch do
    /// not read apart, and the pass refuses
    /// [`crate::ssi::SsiError::SideCoincidence`] naming the row. Red
    /// under the far side read empty by its sign, and under the near side
    /// read as a branch apart from the row.
    #[test]
    fn a_shallow_walls_rim_builds_on_its_far_side_and_escalates_on_its_near_side() {
        use crate::ssi::SsiError;
        let plane = level(0.0);
        let far = net(&|_, j| 1e-10 + 0.05 * j as f64);
        let section = ImplicitSection::of(&plane, &far, domain(), band()).unwrap();
        let rows = section.region_rows().expect("the far side's pass reads");
        let [row] = rows.as_slice() else {
            panic!("the far side: one region, the bottom row: {rows:?}");
        };
        let SsiBoundaryContact::Side { side, .. } = row.region else {
            panic!(
                "the far side: the bottom row is a side region: {:?}",
                row.region
            );
        };
        assert_eq!((side.fixed, side.end), (ChartAxis::V, ChartEnd::Low));
        let got = row.row.clone().expect("a side region has a row");
        assert!(got.is_ok(), "the far side's row certifies: {got:?}");
        let near = net(&|_, j| 1e-10 - 0.05 * j as f64);
        let section = ImplicitSection::of(&plane, &near, domain(), band()).unwrap();
        let refused = section.region_rows();
        assert!(
            matches!(
                &refused,
                Err(SsiError::SideCoincidence { side, .. })
                    if (side.fixed, side.end) == (ChartAxis::V, ChartEnd::Low)
            ),
            "the near side escalates as one coincidence with the row: {refused:?}"
        );
    }

    /// **A seed a corner region holds is answered by the corner.** The
    /// plane `z = 0` meets the tilted wall `z = x + y` only at its corner
    /// `(0, 0)`; a seed there settles in the corner region.
    #[test]
    fn a_seed_in_a_corner_region_is_answered_by_it() {
        let (plane, wall) = (level(0.0), net(&|i, j| 0.5 * (i + j) as f64));
        let mut section = ImplicitSection::of(&plane, &wall, domain(), band()).unwrap();
        let reading = section.branch_at(Point3::new(0.0, 0.0, 0.0)).unwrap();
        assert!(
            matches!(
                reading,
                SectionReading::Region(SsiBoundaryContact::Corner { .. })
            ),
            "the wall meets the plane at its corner, got {reading:?}"
        );
    }
}
