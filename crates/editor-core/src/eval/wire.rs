//! **Four jobs**: node-to-kernel wiring, the mid-evaluation name
//! ladder, the union's fold, and the placement-rule arithmetic two
//! modules share.
//!
//! **The wiring** (spec D3: wire, don't invent). Each F4 node that
//! names a geometric operation maps to an EXISTING public kernel op;
//! every editor-side geometric judgment goes through the kernel's
//! decided-predicate door, never a raw comparison. Which value a node's
//! operand may be, and what it is told when it is not, is one door
//! ([`operand`]) speaking one vocabulary ([`super::family`],
//! [`super::phrase`]).
//!
//! **The mid-evaluation name ladder** ([`ladder`]). A name a slot reads
//! is a selection's ([`crate::VarDef::Select`]), and [`select`] is where
//! it is resolved, against the tables THIS run has built so far, in the
//! order [`ladder`] gives, into a key of the kind the selection holds.
//!
//! **The n-ary naming pass.** A union, an intersect, and a subtract of
//! two or more tools evaluate through the kernel's n-ary door
//! (`topo::nary_boolean`), which judges the member pairs and folds the
//! members; this layer names the
//! judgements and the steps it returns ([`fold_members`]).

use std::borrow::Cow;
use std::sync::Arc;

use geom_core::{
    Band, Decide, OrthoAxis, Point2, Point3, RigidMotion, Sign, Tol, UnitVec3, UnitVec3Error, Vec2,
    Vec3,
};
use sweep::{Revolution, RevolveAxis};
use topo::ClearanceLaneOf;
use topo::splitting::SplitPart;

use super::anchor::{self, PieceLines, ProfilePre, ProfileValue};
use super::slots::{self, SlotValues};
use super::{BooleanValue, NodeErrorKind, PoseValue, SplitSide, Stand, ValuePayload};
use crate::mate::reach::Reached;
use crate::mate::solve::distance_from;
use crate::names::{self, NameTable, SplitHalf};
use crate::node::{Axis3, Node, RecipeNodeId, SlotId};
use crate::program::ProfileProgram;
use profile::path::prefix::{read_loop, read_path};
use topo::BooleanOp;

pub(super) use super::results::Results;

/// An op's product: the payload, its eagerly-emitted name table (N4;
/// emission lives in the wire layer, spec D4), and what its body
/// carries from its source ([`super::Carry`]).
///
/// The records a carry holds are keyed in the op's OUTPUT BODY 0 arena,
/// or each member's of a family in its own. A split never fills them:
/// "output body 0" would be a lie for its other half.
pub(crate) struct OpOut<T: topo::AtRestPolicy + Decide> {
    pub payload: ValuePayload<T>,
    /// Each output's names, by port (`NodeValue::outputs`): one for an
    /// op with one body output, a split's two halves apart; the
    /// fragment groups beside them empty for an op that forms none.
    pub outputs: Vec<super::OutputNames>,
    /// What its body carries (`NodeValue::carry`).
    pub carry: super::Carry<T>,
    /// The coincidences the op decided from values, named in its
    /// inputs' tables (`NodeValue::coincidences`).
    pub coincidences: Arc<[crate::coincide::NamedCoincidence]>,
    /// A placement's solved motion (`NodeValue::motion`).
    pub motion: Option<RigidMotion<T>>,
    /// The least work factor at which the op would have answered
    /// (`NodeValue::need`).
    pub need: geom_core::WorkNeed,
    /// The pairs its gate could not read of the cells the op made
    /// (`NodeValue::unread`).
    pub unread: Arc<[(u8, topo::ValidationError)]>,
    /// What material the op added does to another solid
    /// (`NodeValue::added`).
    pub added: Arc<[crate::checks::at_rest::AddedReading]>,
}

impl<T: topo::AtRestPolicy + Decide> OpOut<T> {
    /// An op that carries nothing from a source: a body of its own.
    fn plain(payload: ValuePayload<T>, names: Arc<NameTable>) -> Self {
        Self {
            payload,
            outputs: vec![super::OutputNames::new(names, Arc::default())],
            carry: super::Carry::default(),
            coincidences: Arc::new([]),
            motion: None,
            need: geom_core::WorkNeed::ONE,
            unread: Arc::new([]),
            added: Arc::new([]),
        }
    }

    /// **The typed empty result** (F8: ∅ is a value, not an error),
    /// naming nothing: the one spelling of an empty value an op or a
    /// read makes.
    fn empty() -> Self {
        Self::plain(ValuePayload::Boolean(BooleanValue::Empty), names::empty())
    }

    /// **∅ read in the stead of `value`** — a family's empty member, a
    /// split's empty half, a piece that is ∅: `value` with the payload
    /// and names [`Self::empty`] spells, carrying `carry`.
    fn empty_in(value: &super::NodeValue<T>, carry: super::Carry<T>) -> super::NodeValue<T> {
        let empty = Self::empty();
        super::NodeValue {
            payload: empty.payload,
            outputs: empty.outputs.into(),
            carry,
            ..value.clone()
        }
    }

    /// This output, a placement's, sitting at `motion` in its target.
    fn moved(self, motion: Option<RigidMotion<T>>) -> Self {
        Self { motion, ..self }
    }

    /// This output's body holding its op's records as [`super::Citing`]
    /// says, whose carried citations name `inputs` by position.
    fn holding(self, citing: super::Citing, inputs: Vec<crate::coincide::CitedInput>) -> Self {
        Self {
            carry: self.carry.recording(citing, inputs),
            ..self
        }
    }

    /// **Every row this output's records cite is one it lists**: each
    /// body's records as the value cites them ([`super::Carry::contacts`];
    /// a split's sides by their own carries) against
    /// [`Self::coincidences`]. The door every value is built through
    /// runs it, so a citation that names nothing is caught where it is
    /// made.
    ///
    /// # Panics
    ///
    /// Where a record cites past the list: the op's or the evaluator's
    /// defect.
    pub(super) fn assert_cites_listed(&self) {
        let bodies: Vec<(usize, &super::Framed<T>)> = match &self.payload {
            ValuePayload::Split { above, below } => [above, below]
                .into_iter()
                .enumerate()
                .filter_map(|(i, side)| match side {
                    super::SplitSide::Body(body) => Some((i, body)),
                    super::SplitSide::Empty => None,
                })
                .collect(),
            payload => payload
                .one_body()
                .flatten()
                .map(|body| (0, body))
                .into_iter()
                .collect(),
        };
        for (i, body) in bodies {
            let held = body.holding().records();
            if let Some(k) = self
                .carry
                .member(i)
                .contacts(held)
                .cites_past(self.coincidences.len())
            {
                unreachable!(
                    "a value's record cites row {k}, though the value lists {} rows",
                    self.coincidences.len()
                );
            }
        }
    }

    /// This output with coincidence rows already named.
    fn with_coincidences(
        self,
        coincidences: impl Into<Arc<[crate::coincide::NamedCoincidence]>>,
    ) -> Self {
        Self {
            coincidences: coincidences.into(),
            ..self
        }
    }

    /// This output with the kernel's coincidence rows, named in the
    /// op's inputs' tables.
    fn recording(
        self,
        rows: &[topo::Coincidence],
        inputs: &crate::coincide::RowInputs<'_>,
    ) -> Result<Self, NodeErrorKind> {
        let named = crate::coincide::name_rows(rows, inputs).map_err(NodeErrorKind::Naming)?;
        Ok(self.with_coincidences(named))
    }

    /// This output with what its door's gate decided of the cells it made,
    /// `made[port]` over output `port`: each touch a row past the op's own,
    /// its cells named as that output names them, and each pair left unread
    /// and each overlap that material the op added makes kept for the at-rest
    /// check.
    ///
    /// # Errors
    ///
    /// [`NodeErrorKind::Naming`] where a row's cell has no name.
    fn reading_made<P>(
        self,
        doc: &crate::doc::Doc<P>,
        id: RecipeNodeId,
        made: Vec<topo::MadeRead>,
    ) -> Result<Self, NodeErrorKind> {
        let mut rows = self.coincidences.to_vec();
        let mut unread = Vec::new();
        let mut added = Vec::new();
        for (port, read) in (0u8..).zip(made) {
            unread.extend(read.unread.into_iter().map(|finding| (port, finding)));
            let sure = read.overlaps.into_iter().map(|pair| (pair, true));
            let unsure = read.undecided.into_iter().map(|pair| (pair, false));
            let pairs: Vec<_> = sure.chain(unsure).collect();
            if read.rows.is_empty() && pairs.is_empty() {
                continue;
            }
            let output = doc.output(id, port).unwrap_or_else(|| {
                unreachable!("{id:?} built its output {port}, which it defines")
            });
            rows.extend(
                crate::coincide::name_made(
                    read.rows,
                    output,
                    self.outputs[usize::from(port)].table(),
                )
                .map_err(NodeErrorKind::Naming)?,
            );
            let table = self.outputs[usize::from(port)].table();
            for pair in pairs {
                let reading = crate::checks::at_rest::AddedReading::of((id, output), table, pair);
                added.push(reading.map_err(NodeErrorKind::Naming)?);
            }
        }
        Ok(Self {
            coincidences: rows.into(),
            unread: unread.into(),
            added: added.into(),
            ..self
        })
    }

    /// This output, whose op needed `need` of its caps.
    fn needing(self, need: geom_core::WorkNeed) -> Self {
        Self { need, ..self }
    }

    /// This output carrying `carry` from its source ([`super::Carry::copied`]).
    fn carrying(self, carry: super::Carry<T>) -> Self {
        Self { carry, ..self }
    }
}

impl<T: topo::AtRestPolicy + Decide> OpOut<T> {
    /// This output with the fragment groups its emitter formed beside
    /// its one table.
    fn grouped(self, groups: Arc<names::FragmentGroups>) -> Self {
        let outputs = self
            .outputs
            .iter()
            .map(|names| super::OutputNames::new(names.shared_table(), Arc::clone(&groups)))
            .collect();
        Self { outputs, ..self }
    }

    /// An op whose outputs carry names apart (a split's two halves):
    /// `outputs` by port.
    fn per_output(payload: ValuePayload<T>, outputs: Vec<super::OutputNames>) -> Self {
        Self {
            outputs,
            ..Self::plain(payload, names::empty())
        }
    }
}

type OpResult<T> = Result<OpOut<T>, NodeErrorKind>;

/// **The table a read holds**: the names of the one output the read
/// names, its value already resolved to that output (`reads_projected`
/// for a split's port or a family's member, the operation's own value
/// otherwise). Empty for an output that carries no names.
fn read_table<T: topo::AtRestPolicy + Decide>(value: &super::NodeValue<T>) -> Arc<NameTable> {
    value
        .output(0)
        .map_or_else(names::empty, super::OutputNames::shared_table)
}

/// The LANE half of an evaluation's environment: the parameter
/// environments profile geometry is elaborated over at `T`. They
/// travel together so that no call site can elaborate the lift over a
/// different box than the node's slots were evaluated at.
#[derive(Debug)]
pub(crate) struct LaneEnv<'a, T> {
    /// The evaluation's parameter environment — nominals, or nominals
    /// widened by [`crate::analysis::ParamBox`] (E6's leaf replay).
    pub params: &'a crate::expr::VarEnv<T>,
    /// The document's own f64 parameter environment, under no box and
    /// no seed, built once per evaluation beside `params`. Every
    /// f64-pinned decision the evaluation makes reads it — a profile's
    /// program resolution — so it is what a content key owes
    /// ([`super::tag::slot`]). Nothing under evaluation builds a second
    /// one.
    pub nominal: &'a crate::expr::VarEnv<f64>,
    /// **The `f64` rebuild a clearance assertion's verifier reads**,
    /// built beside a certifying lane when the document asserts a
    /// clearance ([`Witnessing`]).
    pub witness: Option<&'a Witnessing<'a>>,
    /// Whether an `f64` lane over the nominal takes the first pass's
    /// form ([`super::PassTwo`]).
    pub pass_two: super::PassTwo,
}

impl<'a, T: topo::AtRestPolicy + super::ProfileLane> LaneEnv<'a, T> {
    /// **The first pass's validated form as this lane's value**, where
    /// this lane IS the first pass: an `f64` lane whose environment
    /// binds the nominal ([`super::ProfileLane`]). `None` wherever the
    /// second pass runs.
    pub(crate) fn pass_one<'p>(
        &self,
        pre: &'p ProfilePre,
    ) -> Option<(&'p profile::ValidatedProfile<T>, &'p PieceLines<T>)> {
        match self.pass_two {
            super::PassTwo::SkippedAtF64 => T::pass_one(
                (&pre.validated_f64, &pre.lines_f64),
                self.params,
                self.nominal,
            ),
            #[cfg(any(test, feature = "test-support"))]
            super::PassTwo::Run => None,
        }
    }

    /// [`Self::pass_one`] for a path: the first pass's chain as this
    /// lane's value, where this lane is the first pass.
    pub(crate) fn path_pass_one<'p>(
        &self,
        pre: &'p PathPre,
    ) -> Option<&'p profile::PlanarChain<T>> {
        match self.pass_two {
            super::PassTwo::SkippedAtF64 => {
                T::path_pass_one(&pre.chain_f64, self.params, self.nominal)
            }
            #[cfg(any(test, feature = "test-support"))]
            super::PassTwo::Run => None,
        }
    }
}

impl<T> Clone for LaneEnv<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for LaneEnv<'_, T> {}

/// The evaluation-wide context an op may need beyond its own inputs:
/// the boolean candidate-generation switch, the document seam's part
/// table, and the lane environment — everything ambient to the
/// run, as opposed to the op's inputs and slots.
pub(crate) struct OpEnv<'a, T: topo::AtRestPolicy + Decide> {
    /// **A second computing frame**
    /// ([`super::EvalOptions::computing_twist`]): each construction's body
    /// built, then mapped by its node's variation of it
    /// ([`super::ComputingTwist::for_node`]), its frame the inverse, so
    /// every operation downstream computes in a frame the twist turned
    /// and its operands in frames turned apart. A twist that is no rigid
    /// motion refuses at each construction.
    #[cfg(any(test, feature = "test-support"))]
    pub twist: Option<super::ComputingTwist>,
    pub boolean_sweep: topo::SweepStrategy,
    /// What the run lets each question spend
    /// ([`super::EvalOptions::allowance`]).
    pub allowance: geom_core::WorkAllowance,
    /// What stops a refused op's search for what builds in its place;
    /// `None` where the run asks for none
    /// ([`super::EvalOptions::remedies`]).
    pub remedies: Option<&'a super::CancelToken>,
    /// Whether no op runs: a node that no memo holds is told so
    /// ([`super::Unsettled::Works`]).
    pub looks: bool,
    pub parts: &'a super::parts::Reached<T>,
    /// The environments profile geometry is elaborated over.
    pub lane: LaneEnv<'a, T>,
    /// The mint scope this evaluation's nodes are named inside
    /// ([`super::node_mints`]).
    pub mints: geom_core::sym::MintScope,
}

/// **A node as its op reads it**: the node, with what
/// [`super::eval_node`] computed for it before its content key, by the
/// node's kind. Built there and not in [`run_op`], because a profile's
/// precompute decides on the node's behalf ahead of the key (its
/// decisions are the log's first entries) and an assertion's payload
/// feeds the key.
pub(crate) enum OpInput<'n, T: geom_core::Real> {
    /// A profile, with its program resolved at the nominal and the f64
    /// precompute made from it.
    Profile {
        program: &'n ProfileProgram,
        resolved: Vec<Vec<profile::Step<f64>>>,
        pre: Box<ProfilePre>,
        form: ProfileForm<T>,
        /// The frame the profile is drawn on, at the lane, where it is
        /// drawn on one.
        frame: Option<trace::OnFrame<T>>,
    },
    /// A path, with its program resolved at the nominal (one loop) and
    /// the f64 precompute made from it.
    Path {
        resolved: Vec<Vec<profile::Step<f64>>>,
        pre: Box<PathPre>,
        form: PathForm<T>,
    },
    /// An assertion over a value, with its value and bound evaluated
    /// ([`super::Payload`]) and the dimensions they are read at.
    Assertion {
        relation: crate::measure::AssertionRelation,
        dims: (crate::expr::Dimension, crate::expr::Dimension),
        payload: super::Payload<T>,
    },
    /// A clearance assertion, with its bounds evaluated: the node, whose
    /// two seats are read as any operation's are.
    Clearance {
        node: &'n Node<ProfileProgram>,
        payload: super::Payload<T>,
    },
    /// A claim about a mould ([`crate::Claim::Releases`],
    /// [`crate::Claim::LeastDraft`]), with the angle it asks evaluated,
    /// whose seats are read as any operation's are.
    Mould {
        node: &'n Node<ProfileProgram>,
        payload: super::Payload<T>,
    },
    /// Any other node, which carries nothing computed ahead of its key.
    Other(&'n Node<ProfileProgram>),
}

/// **How a profile's lane value is formed** ([`super::ProfileLane`]).
pub(crate) enum ProfileForm<T: geom_core::Real> {
    /// The `f64` lane over the nominal IS the first pass: its validated
    /// form is the value.
    FirstPass(profile::ValidatedProfile<T>, PieceLines<T>),
    /// Every other lane replays the program, resolved at the lane
    /// scalar, guided by the first pass's records.
    Lane(crate::ResolvedProgram<T>),
}

/// **How a path's lane value is formed**, as [`ProfileForm`] for a
/// profile.
pub(crate) enum PathForm<T: geom_core::Real> {
    /// The `f64` lane over the nominal IS the first pass: its chain is
    /// the value.
    FirstPass(profile::PlanarChain<T>),
    /// Every other lane replays the program, resolved at the lane
    /// scalar (one loop), guided by the first pass's record.
    Lane(Vec<Vec<profile::Step<T>>>),
}

impl<T: geom_core::Real> OpInput<'_, T> {
    /// The assertion's payload, for the content key.
    pub(crate) fn payload(&self) -> Option<&super::Payload<T>> {
        match self {
            Self::Assertion { payload, .. }
            | Self::Clearance { payload, .. }
            | Self::Mould { payload, .. } => Some(payload),
            Self::Profile { .. } | Self::Path { .. } | Self::Other(_) => None,
        }
    }

    /// The profile's or path's program resolved at the nominal, for the
    /// content key, with a profile's written-address map (a path's is
    /// its one chain's, the identity).
    pub(crate) fn resolved_program(&self) -> Option<KeyedProgram<'_>> {
        match self {
            Self::Profile { resolved, pre, .. } => Some((resolved, Some(&pre.written))),
            Self::Path { resolved, .. } => Some((resolved, None)),
            Self::Assertion { .. }
            | Self::Clearance { .. }
            | Self::Mould { .. }
            | Self::Other(_) => None,
        }
    }

    /// The profile's or path's program resolved at the lane scalar,
    /// where the lane replays it, for the content key.
    pub(crate) fn lane_program(&self) -> Option<&[Vec<profile::Step<T>>]> {
        match self {
            Self::Profile {
                form: ProfileForm::Lane(resolved),
                ..
            } => Some(resolved.loops.as_slice()),
            Self::Path {
                form: PathForm::Lane(resolved),
                ..
            } => Some(resolved),
            Self::Profile {
                form: ProfileForm::FirstPass(..),
                ..
            }
            | Self::Path {
                form: PathForm::FirstPass(_),
                ..
            }
            | Self::Assertion { .. }
            | Self::Clearance { .. }
            | Self::Mould { .. }
            | Self::Other(_) => None,
        }
    }
}

/// Runs one node's op against its (already Ok) inputs and evaluated
/// slots, emitting the node's name table alongside the payload.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
pub(crate) fn run_op<T>(
    id: RecipeNodeId,
    input: &OpInput<'_, T>,
    doc: &crate::doc::Doc<ProfileProgram>,
    reads: &Reads<'_, T>,
    vals: &SlotValues<T>,
    env: &OpEnv<'_, T>,
    tol: Tol,
) -> OpResult<T>
where
    T: Decide
        + super::ContentBits
        + geom_core::Bounds
        + Send
        + Sync
        + topo::AtRestPolicy
        + crate::analysis::AxisScalar
        + crate::analysis::SeedScalar
        + crate::mate::SolveScalar
        + super::ProfileLane,
{
    use crate::OperandSlot as O;
    // An assertion over a value reads no operand, and a profile's frame
    // and traced faces were read ahead of its key (`trace::drawn`), so
    // neither has a read to project here. A clearance's two seats are
    // read as any operation's are.
    let (node, cleared) = match input {
        OpInput::Profile {
            program,
            pre,
            form,
            frame,
            ..
        } => {
            let datum = program
                .on
                .as_ref()
                .and_then(|on| pose::frame_datum(doc, on.frame));
            let value = wire_profile(id, program, pre, form, (frame.clone(), datum), tol)?;
            let rows = crate::coincide::name_junctions(id, &value.validated, &value.pieces);
            return Ok(
                OpOut::plain(ValuePayload::Profile(value), names::empty()).with_coincidences(rows)
            );
        }
        OpInput::Path { pre, form, .. } => {
            let chain = match form {
                // The first pass's chain is the value, and the node logs
                // what the second pass it skips decides.
                PathForm::FirstPass(first) => {
                    geom_core::k_stats::relog(&pre.decided);
                    first.clone()
                }
                // The second pass: the program resolved at the lane
                // scalar, replayed as a path GUIDED by the f64 pass's
                // record, as `lane_profile` replays a profile's loops.
                PathForm::Lane(resolved) => {
                    profile::replay_open_guided(one_chain(resolved), &pre.structure, tol)
                        .map_err(|error| lane_replay_refusal(&pre.written, &error))?
                }
            };
            return Ok(OpOut::plain(
                ValuePayload::Path(Arc::new(super::PathValue {
                    chain,
                    pieces: pre.pieces.clone(),
                })),
                names::empty(),
            ));
        }
        OpInput::Assertion {
            relation,
            dims,
            payload,
        } => {
            return wire_assertion(*dims, *relation, payload, tol);
        }
        OpInput::Clearance { node, payload } | OpInput::Mould { node, payload } => {
            (*node, Some(payload))
        }
        OpInput::Other(node) => (*node, None),
    };
    // Each read at its seat's view, and whether a projection read it.
    let project_each = |rows: &[(O, crate::VarId)]| {
        rows.iter()
            .map(|&row| {
                let view = reads.view(row.0);
                Ok(
                    match reads_projected(node, &[row], doc, (&view, vals, env.lane.params))? {
                        Some(projected) => (projected, true),
                        None => (view, false),
                    },
                )
            })
            .collect::<Result<Vec<_>, NodeErrorKind>>()
    };
    // The one read at `seat`, at its view, projected where it reads a
    // member, a half or a piece. Each seat is its own view: two reads of
    // one operation are two bodies, which one view keyed by the
    // operation cannot hold, and a pose read beside a body seat may read
    // another member of the body's own family
    // (`mirror(xs[k], plane(xs[k + 1].f))`).
    let seat_view = |seat: O| -> Result<View<'_, T>, NodeErrorKind> {
        let rows: Vec<_> = body_rows(node, doc)
            .into_iter()
            .filter(|&(at, _)| at == seat)
            .collect();
        Ok(project_each(&rows)?
            .pop()
            .map_or_else(|| reads.view(seat), |(view, _)| view))
    };
    // An operand reads an output; the op reads the operation's value.
    // Every read resolves here: an unresolved one refused the node
    // before its op was reached (`eval::read_at`).
    let at = |slot, var| super::read_at(doc, slot, var);
    // A construction's value: in a test build, mapped into the second
    // computing frame where the evaluation asks for one.
    let constructed = |built: OpResult<T>| -> OpResult<T> {
        #[cfg(any(test, feature = "test-support"))]
        {
            built.and_then(|out| twisted(out, id, env, tol))
        }
        #[cfg(not(any(test, feature = "test-support")))]
        {
            built
        }
    };
    match node {
        Node::Profile(_) | Node::Path(_) | Node::Assertion(crate::measure::Claim::Value { .. }) => {
            unreachable!(
                "`eval_node` gives a profile, a path and an assertion their own `OpInput` arm"
            )
        }
        Node::Assertion(crate::measure::Claim::Clearance { bounds, .. }) => {
            let rows = body_rows(node, doc);
            let each = project_each(&rows)?;
            let at = |seat: usize| {
                &each
                    .get(seat)
                    .unwrap_or_else(|| unreachable!("a clearance reads its two seats"))
                    .0
            };
            let seats: [(O, crate::VarId); 2] = node
                .operand_rows()
                .try_into()
                .unwrap_or_else(|_| unreachable!("a clearance reads two seats"));
            let payload =
                cleared.unwrap_or_else(|| unreachable!("a clearance carries its bounds' values"));
            let ends: Vec<geom_core::Interval> = payload
                .values
                .iter()
                .map(|&v| {
                    geom_core::Interval::from_bounds(
                        geom_core::interval::certified_lo(v),
                        geom_core::interval::certified_hi(v),
                    )
                })
                .collect();
            wire_clearance(
                doc,
                seats,
                bounds,
                (&at, env.lane.params),
                &ends,
                // The rebuild's one reader (`super::reads_the_rebuild`).
                env.lane.witness,
                tol,
            )
        }
        Node::Assertion(crate::measure::Claim::Releases { body, pull }) => {
            let results = &seat_view(O::Released)?;
            let of = at(O::Released, *body)?;
            let along = claimed_pull(doc, reads, (*pull, of), results, env.lane.params, tol)?;
            wire_releases(of, along, results, tol)
        }
        Node::Assertion(crate::measure::Claim::LeastDraft {
            faces,
            pull,
            angle: _,
        }) => {
            let results = &seat_view(O::Leaning)?;
            // A selection's own faces, and a body's every one.
            let (of, chosen) = match doc.selection(*faces) {
                Some(_) => {
                    let chosen = select(doc, results, O::Leaning, *faces, env.lane.params)?;
                    let keys = chosen.ents.iter().map(|&(_, face)| face).collect();
                    (chosen.at, Some(keys))
                }
                None => (at(O::Leaning, *faces)?, None),
            };
            let along = claimed_pull(doc, reads, (*pull, of), results, env.lane.params, tol)?;
            let Some(&[asked]) = cleared.map(|payload| payload.values.as_slice()) else {
                unreachable!("a least draft carries the angle it asks")
            };
            wire_least_draft(of, chosen, along, asked, results, tol)
        }
        Node::Extrude { profile, .. } => {
            let results = &seat_view(O::Profile)?;
            constructed(wire_extrude(
                id,
                slots::runs_along_its_normal(doc, node),
                at(O::Profile, *profile)?,
                results,
                vals,
                tol,
            ))
        }
        Node::Revolve { profile, axis, .. } => {
            let results = &seat_view(O::Profile)?;
            constructed(wire_revolve(
                id,
                doc,
                (*axis, &seat_view(O::AxisLine)?),
                at(O::Profile, *profile)?,
                results,
                vals,
                tol,
            ))
        }
        Node::Loft {
            first,
            then,
            matching,
            ..
        } => {
            let sections = core::iter::once(*first)
                .chain(then.iter().map(|section| section.profile))
                .enumerate()
                .map(|(i, var)| at(O::Section(i), var))
                .collect::<Result<Vec<_>, _>>()?;
            let stations: Vec<&[crate::node::StationMove]> = then
                .iter()
                .map(|section| section.station.as_slice())
                .collect();
            let Some(ids) = node
                .loft_section_ids()
                .and_then(|ids| ids.into_iter().collect::<Option<Vec<_>>>())
            else {
                unreachable!(
                    "loft {id} reached evaluation with a section that carries no id: the insert \
                     door mints one per section and the load door refuses a section without"
                )
            };
            let views = (0..sections.len())
                .map(|i| seat_view(O::Section(i)))
                .collect::<Result<Vec<_>, _>>()?;
            constructed(wire_loft(
                id, &sections, &ids, &stations, matching, &views, vals, tol,
            ))
        }
        Node::Sweep { section, motion } => {
            let seat = motion.section_seat();
            let read = at(seat, *section)?;
            let view = &seat_view(seat)?;
            constructed(match motion {
                crate::node::SweepMotion::Path { path, .. } => {
                    let along = at(O::Path, *path)?;
                    let views = (view, &seat_view(O::Path)?);
                    wire_path_sweep(id, (read, along), views, vals, tol)
                }
                crate::node::SweepMotion::Screw { stance, extent, .. } => {
                    let axis =
                        |var: crate::VarId| turned_axis(doc, var, &seat_view(O::AxisLine)?, vals);
                    wire_screw(id, (read, view), (stance, extent), axis, vals, tol)
                }
            })
        }
        Node::Tube { window, .. } => constructed(wire_tube(id, window, vals, tol)),
        Node::HollowTube { window, .. } => constructed(wire_hollow_tube(id, window, vals, tol)),
        Node::Fillet { selection, .. } => {
            let results = &seat_view(O::Selection)?;
            wire_blend(
                &crate::verbs::blend::fillet(),
                id,
                &select(doc, results, O::Selection, *selection, env.lane.params)?,
                (doc, results, env.remedies),
                vals,
                tol,
            )
        }
        Node::Chamfer { selection, .. } => {
            let results = &seat_view(O::Selection)?;
            wire_blend(
                &crate::verbs::blend::chamfer(),
                id,
                &select(doc, results, O::Selection, *selection, env.lane.params)?,
                (doc, results, env.remedies),
                vals,
                tol,
            )
        }
        Node::Shell { open, .. } => {
            let allowance = env.allowance;
            match open {
                crate::ShellOpen::Closed { target } => {
                    let each = project_each(&[(O::Target, target.read)])?;
                    let of = (target.read, at(O::Target, target.read)?);
                    wire_shell(id, of, None, (doc, &each[0].0), vals, tol, allowance)
                }
                // A mode that is not built refuses before anything of the
                // body is read, as at the kernel's own door.
                &crate::ShellOpen::Faces(topo::Opening { mode, .. }) if !mode.is_built() => {
                    Err(NodeErrorKind::Shell {
                        error: Box::new(topo::ShellError::ModeNotBuilt { mode }),
                        site: super::Site::of(Vec::new()),
                    })
                }
                &crate::ShellOpen::Faces(topo::Opening { faces, mode }) => {
                    let results = &seat_view(O::Open)?;
                    let open = select(doc, results, O::Open, faces, env.lane.params)?;
                    let faces = open.ents.iter().map(|&(_, face)| face).collect();
                    // Designation order: the first designated face of a
                    // chart carries its rim.
                    let opening = topo::Opening::of_list(faces, mode).unwrap_or_else(|| {
                        unreachable!("the doors admit no `Faces` selection of no names")
                    });
                    let of = (open.read, open.at);
                    wire_shell(id, of, Some(opening), (doc, results), vals, tol, allowance)
                }
            }
        }
        Node::Draft {
            walls,
            neutral,
            pull,
            angle: _,
        } => {
            let results = &seat_view(O::Walls)?;
            let walls = select(doc, results, O::Walls, *walls, env.lane.params)?;
            let b = band(tol)?;
            let stand = read_stand(results, walls.at)?;
            let body_reach = |about| copy_reach(stand, walls.at, about, b);
            // A turn of either read swings a wall about its pivot line,
            // and the wall reaches up to twice as far from that line as
            // from the datum: the turn twice over.
            let neutral_view = reads.view(O::Neutral);
            let plane = pose::eval_posed(
                doc,
                &neutral_view,
                O::Neutral,
                *neutral,
                env.lane.params,
                tol,
            )?;
            let plane_pose = plane.clone().in_its_space(b)?;
            let to_plane = |about| body_reach(about).map(|r| r + distance_from(&plane_pose, about));
            carries_datums(doc, &neutral_view, *neutral, to_plane, true, tol)?;
            let pull_view = reads.view(O::Pull);
            let along = pose::eval_posed(doc, &pull_view, O::Pull, *pull, env.lane.params, tol)?;
            carries_datums(doc, &pull_view, *pull, body_reach, true, tol)?;
            wire_draft(id, &walls, (plane, along), (doc, results), vals, tol)
        }
        Node::Split { target, tool } => {
            let each = project_each(&[(O::Target, target.read)])?;
            let results = &each[0].0;
            let of = at(O::Target, target.read)?;
            let tool_view = reads.view(O::Tool);
            let posed = pose::eval_posed(doc, &tool_view, O::Tool, *tool, env.lane.params, tol)?;
            // The cut lies on the plane, so its faces move with the plane
            // at the target's points: the turn once over.
            let b = band(tol)?;
            let tool_pose = posed.clone().in_its_space(b)?;
            let cut = read_stand(results, of)?;
            let reach =
                |about| copy_reach(cut, of, about, b).map(|r| r + distance_from(&tool_pose, about));
            carries_datums(doc, &tool_view, *tool, reach, false, tol)?;
            wire_split(id, (target.read, of), (posed, *tool), (doc, results), tol)
        }
        Node::Mirror { body, plane } => {
            let each = project_each(&[(O::Body, body.read)])?;
            let results = &each[0].0;
            let of = at(O::Body, body.read)?;
            let plane_view = reads.view(O::Plane);
            let posed = pose::eval_posed(doc, &plane_view, O::Plane, *plane, env.lane.params, tol)?;
            // A reflection moves its image by twice the plane's tilt
            // times the offset: the turn twice over.
            let b = band(tol)?;
            let plane_pose = posed.clone().in_its_space(b)?;
            let source = read_stand(results, of)?;
            let reach = |about| {
                copy_reach(source, of, about, b).map(|r| r + distance_from(&plane_pose, about))
            };
            carries_datums(doc, &plane_view, *plane, reach, true, tol)?;
            wire_mirror(body.read, of, posed, results, tol)
        }
        Node::Subtract { from, tool } => {
            let each = project_each(&[(O::From, from.read)])?;
            let ra = &each[0].0;
            let tools = member_reads(
                (BooleanOp::Subtract, node, tool, crate::operand::Seats::CUTS),
                id,
                (reads, vals, env.lane.params),
                doc,
                tol,
            )?
            .members;
            wire_subtract(
                id,
                (from.read, at(O::From, from.read)?, ra),
                tools,
                doc,
                env.boolean_sweep,
                tol,
            )
        }
        Node::Union { members } | Node::Intersect { members } => {
            let op = if matches!(node, Node::Union { .. }) {
                BooleanOp::Union
            } else {
                BooleanOp::Intersect
            };
            wire_combine(
                (op, node, members),
                id,
                (reads, vals, env.lane.params),
                doc,
                env.boolean_sweep,
                tol,
            )
        }
        Node::Place {
            source,
            target: _,
            constraints,
        } => {
            let each = project_each(&[(O::Source, source.read)])?;
            let values = &each[0].0;
            let of = at(O::Source, source.read)?;
            let reach = copy_reach(
                read_stand(values, of)?,
                of,
                geom_core::linalg::Point3::origin(),
                band(tol)?,
            );
            let placed = fold_with(
                doc,
                None,
                reads,
                id,
                constraints,
                FoldAs::Carries(reach),
                env,
                tol,
            )?
            .motion;
            wire_place(id, (of, source.read, values), placed.as_ref(), tol)
                .map(|out| out.moved(placed))
        }
        Node::Assemble { members } => {
            // The graft finishes what it gathers, which reads geometry:
            // the band door first, as at every op that does.
            band(tol)?;
            let rows: Vec<(O, crate::VarId)> = members
                .seated()
                .into_iter()
                .map(|(seat, read)| (seat, read.read))
                .collect();
            let each = project_each(&rows)?;
            let reads = rows
                .iter()
                .zip(&each)
                .map(|(&(seat, read), (view, projected))| {
                    let of = at(seat, read)?;
                    // A yield read whole is its family, less the members
                    // its splice leaves out; one projected to a member
                    // (`xs[i]`) is that member's one body.
                    let family = match doc.yielding(read).filter(|_| !projected) {
                        Some(_) => Some(spliced_family(
                            doc,
                            (node, seat),
                            (of, family_read(view, of, port_of(doc, read, of))?),
                            (vals, env.lane.params),
                        )?),
                        None => None,
                    };
                    Ok((of, read, view, family))
                })
                .collect::<Result<Vec<_>, NodeErrorKind>>()?;
            wire_assemble(id, reads, tol)
        }
        // A space DENOTES NO BODY.
        Node::World | Node::Space => {
            unreachable!("a space is scheduled nowhere (`eval::schedule`)")
        }
        Node::Measure { primitive } => {
            let each = project_each(&body_rows(node, doc))?;
            let at = |reference: usize| {
                &each
                    .get(reference)
                    .unwrap_or_else(|| unreachable!("a measure reads each reference at its seat"))
                    .0
            };
            wire_measure(primitive, doc, &at, env.lane.params, tol)
        }
        Node::Datum {
            target: _,
            constraints,
        } => {
            // Its frame before placement is its target's own axes, which
            // its mates' `on` read through their roles, as an instance's
            // read its copy; it reaches nowhere past them.
            let own = View::own(
                id,
                super::NodeValue::scratch(OpOut::plain(
                    ValuePayload::Datum(crate::mate::DatumFrame::new(
                        RigidMotion::identity(),
                        None,
                        Vec::new(),
                    )),
                    names::empty(),
                )),
            );
            let folded = fold_with(
                doc,
                Some(&own),
                reads,
                id,
                constraints,
                FoldAs::Datum,
                env,
                tol,
            )?;
            let placed = folded.motion;
            let frame = placed.unwrap_or_else(RigidMotion::identity);
            let datum = crate::mate::DatumFrame::new(frame, folded.own, folded.passed);
            Ok(OpOut::plain(ValuePayload::Datum(datum), names::empty()).moved(placed))
        }
        Node::InstantiatePart {
            doc_ref,
            interface,
            target: _,
            constraints,
        } => {
            // The copy before placement is what its mates' `on` poses
            // read: the part's product where the part put it.
            let part = entered_part(id, doc_ref, interface, env, tol)?;
            let unplaced = wire_instantiate_part(id, doc_ref, &part, None, tol)?;
            let reach = payload_reach(
                &unplaced.payload,
                id,
                geom_core::linalg::Point3::origin(),
                band(tol)?,
            );
            // `on` reads the copy alone (the door's `on_reads_the_copy`),
            // so the copy is all its reads need.
            let own = View::own(id, super::NodeValue::scratch(unplaced));
            let placed = fold_with(
                doc,
                Some(&own),
                reads,
                id,
                constraints,
                FoldAs::Carries(reach),
                env,
                tol,
            )?
            .motion;
            let out = wire_instantiate_part(id, doc_ref, &part, placed, tol)?;
            Ok(out.moved(placed))
        }
    }
}

/// **A reader carrying what reaches `reach(o)` from each datum's origin
/// `o` through the datums `read` reads** (`[placement.datums]`): each
/// datum's chart decided where the reader uses its turn
/// ([`pose::datum_charts`]), twice over for a reader that turns by it `twice`,
/// over the reader's reach about that datum's origin, as a profile drawn
/// on the datum is. A reach not in hand is the reader's body's, carried
/// through the turn.
///
/// # Errors
///
/// A datum's chart refusing over that reach.
fn carries_datums<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    read: crate::pose::RoleRead<crate::VarId>,
    reach: impl Fn(geom_core::linalg::Point3<T>) -> Result<Reached, crate::mate::LeverRefusal>,
    twice: bool,
    tol: Tol,
) -> Result<(), NodeErrorKind> {
    use crate::mate::LeverRefusal;
    let charts = pose::datum_charts(doc, results, read);
    if charts.is_empty() {
        return Ok(());
    }
    let reach = |about| {
        reach(about).map_err(|refusal| match refusal {
            LeverRefusal::Shape { shape, refusal } => LeverRefusal::Carried { shape, refusal },
            other => other,
        })
    };
    let b = band(tol)?;
    charts.into_iter().try_for_each(|chart| {
        let chart = if twice { chart.doubled() } else { chart };
        chart.carries(reach, b, tol)
    })
}

/// **A construction's value in the second computing frame**, where the
/// evaluation asks for one ([`OpEnv::twist`]): its body mapped by the
/// twist, its frame the twist's inverse, so it stands where it did in
/// its space. Itself everywhere else.
#[cfg(any(test, feature = "test-support"))]
fn twisted<T: Decide + topo::AtRestPolicy>(
    out: OpOut<T>,
    id: RecipeNodeId,
    env: &OpEnv<'_, T>,
    tol: Tol,
) -> OpResult<T> {
    if let (Some(twist), ValuePayload::Body(body)) = (env.twist.as_ref(), &out.payload) {
        let twist = twist
            .for_node(id)
            .at::<T>(tol)
            .map_err(NodeErrorKind::Motion)?;
        // The twisted copy is what its source holds, moved: of the same
        // kind, its verdict carried.
        let turned = body
            .holding()
            .moved(&twist, tol)
            .map_err(|findings| NodeErrorKind::NotFinished { findings })?;
        let back = super::Frame::Own
            .moved(&twist.inverse().map_err(NodeErrorKind::Motion)?)
            .map_err(NodeErrorKind::Motion)?;
        return Ok(OpOut {
            payload: ValuePayload::Body(super::Framed::held(turned, back)),
            ..out
        });
    }
    Ok(out)
}

/// **A copy's reach, measured from `about`, a point of its space** — a
/// shape's body's, as [`crate::mate::part_reach`] bounds a part's, each
/// body read in its own coordinates about where its frame puts `about`
/// ([`body_reach`]) — for the arm of a fold or of a datum's reader.
fn copy_reach<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    stands: Stand<'_, T>,
    at: RecipeNodeId,
    about: geom_core::linalg::Point3<T>,
    band: Band,
) -> Result<Reached, crate::mate::LeverRefusal> {
    match stands {
        Stand::Value(value) => payload_reach(&value.payload, at, about, band),
        // A family reaches as far as its farthest member.
        Stand::Family(family) => family
            .members
            .members
            .iter()
            .map(|(_, member)| payload_reach(&member.payload, at, about, band))
            .try_fold(Reached::NOWHERE, |held, r| r.map(|r| held.max(r))),
    }
}

/// **The operation `at` as `results` holds it**, for a reader that
/// reads it as a value or a family alike.
///
/// # Errors
///
/// [`NodeErrorKind::MissingInput`] for one the view does not hold, as
/// every lookup refuses it ([`value_as`]).
fn read_stand<'v, T: topo::AtRestPolicy + Decide>(
    results: &'v View<'_, T>,
    at: RecipeNodeId,
) -> Result<Stand<'v, T>, NodeErrorKind> {
    results
        .get(at)
        .ok_or(NodeErrorKind::MissingInput { input: at })
}

/// [`copy_reach`] of a value's payload: its body's, or the farthest of
/// its bodies' (a split's halves). A value that is no
/// body, or an empty boolean, reaches nowhere.
fn payload_reach<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    payload: &ValuePayload<T>,
    at: RecipeNodeId,
    about: geom_core::linalg::Point3<T>,
    band: Band,
) -> Result<Reached, crate::mate::LeverRefusal> {
    let farthest = |bodies: &mut dyn Iterator<Item = &super::Framed<T>>| {
        bodies
            .map(|body| body_reach(body, at, about, band))
            .try_fold(Reached::NOWHERE, |held, r| r.map(|r| held.max(r)))
    };
    if let Some(body) = payload.one_body() {
        return body.map_or(Ok(Reached::NOWHERE), |body| {
            body_reach(body, at, about, band)
        });
    }
    match payload {
        ValuePayload::Split { above, below } => farthest(
            &mut [above, below].into_iter().filter_map(|side| match side {
                SplitSide::Body(b) => Some(b),
                SplitSide::Empty => None,
            }),
        ),
        _ => Ok(Reached::NOWHERE),
    }
}

/// [`copy_reach`] of one body, read off the node `at`: from `about`, a
/// point of its space.
fn body_reach<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    body: &super::Framed<T>,
    at: RecipeNodeId,
    about: geom_core::linalg::Point3<T>,
    band: Band,
) -> Result<Reached, crate::mate::LeverRefusal> {
    body.point_in_body(about)
        .map_err(|_| crate::mate::ReachRefusal::NoFiniteBound)
        .and_then(|about| {
            crate::mate::reach::lever_reach(crate::mate::part_reach_from(body.body(), about, band))
        })
        .map_err(|refusal| crate::mate::LeverRefusal::Shape { shape: at, refusal })
}

/// **A placement's bundle, folded where it evaluates** (INTENT stage 3
/// C), each pose read at its seat's view of `reads`, an `on` reading the
/// placement's own copy before placement in `own`.
/// Each mate's `on` is read off the copied shapes before placement, in
/// their own coordinates, and its `to` off a body in the target space,
/// in that space's coordinates; the bundle folded
/// ([`crate::mate::solve::solve_bundle`]), its values charted on the
/// target space's axes. Every mate's `to` is in the target space, which
/// the edit door checked and evaluation refuses a node a re-target left
/// otherwise before it runs ([`NodeErrorKind::SpaceMismatch`]). Answers
/// the copy's motion in its target space's coordinates (`None` for the
/// identity bundle, the one placement placed by no map), and for a datum
/// the charts it leaves to its readers.
///
/// # Errors
///
/// [`NodeErrorKind::Mate`] with the bundle's fault, or with a fault of
/// the chart of a datum its reads carry.
#[allow(clippy::too_many_arguments)]
fn fold_with<T>(
    doc: &crate::doc::Doc<ProfileProgram>,
    own: Option<&View<'_, T>>,
    reads: &Reads<'_, T>,
    id: RecipeNodeId,
    constraints: &[crate::mate::Constraint],
    fold: FoldAs,
    env: &OpEnv<'_, T>,
    tol: Tol,
) -> Result<FoldOut<T>, NodeErrorKind>
where
    T: topo::AtRestPolicy + crate::mate::SolveScalar,
{
    use crate::mate::{MateFault, MateRef, MateSide};
    let fault = |f: MateFault| NodeErrorKind::Mate(Box::new(f));
    let b = band(tol)?;
    let params = env.lane.params;
    let mut mates = Vec::with_capacity(constraints.len());
    let mut values = Vec::new();
    // Each mate's orientation, which the chart of the one mate fixing a
    // direction reads beside its poses.
    let mut orients = Vec::new();
    // The datums' charts the target-side reads hold.
    let mut passed = Vec::new();
    for c in constraints {
        let mate = MateRef::new(id, c.id);
        let m = match &c.kind {
            crate::mate::ConstraintKind::Mate(m) => m,
            crate::mate::ConstraintKind::Value(v) => {
                let slot = if v.coord.is_slide() {
                    SlotId::ValueSlide { constraint: c.id }
                } else {
                    SlotId::ValueSpin { constraint: c.id }
                };
                let by = crate::expr::eval_var(v.by, v.coord.dimension(), params)
                    .map_err(|source| NodeErrorKind::Expr { slot, source })?;
                // A direction or an axis a value reads, read in the
                // target space as a mate's target is.
                let line = match v.coord.read() {
                    Some(&read) => {
                        let seat = v.coord.seat(c.id);
                        let to_results = &reads.view(seat);
                        let pose = pose::eval_pose(doc, to_results, seat, read, params, tol)
                            .map_err(|kind| {
                                fault(MateFault::ReadUnevaluated {
                                    value: mate,
                                    refusal: Box::new(super::NodeRefusal::from(kind)),
                                })
                            })?;
                        // A spin about a line a datum's turn carries
                        // moves a point by twice its offset times the
                        // tilt.
                        let charts = pose::datum_charts(doc, to_results, read);
                        passed.extend(charts.into_iter().map(|chart| {
                            if v.coord.is_slide() {
                                chart
                            } else {
                                chart.doubled()
                            }
                        }));
                        Some(crate::mate::value::heading_of(
                            &crate::mate::solve::tightened(pose),
                        ))
                    }
                    None => None,
                };
                values.push(crate::mate::value::ReadValue {
                    value: mate,
                    coord: v.coord,
                    by,
                    turns: params.turns.get(&v.by).copied(),
                    line,
                });
                continue;
            }
        };
        // A sense held against the mate's kind, or a side reversed under
        // a sensed mate by a definition rewritten after it was written.
        crate::mate::solve::held_as_kind(doc, mate, m).map_err(|f| fault(*f))?;
        crate::mate::solve::admit_sides(doc, mate, m).map_err(|f| fault(*f))?;
        let unevaluated = |side, kind| {
            fault(MateFault::SideUnevaluated {
                mate,
                side,
                refusal: Box::new(super::NodeRefusal::from(kind)),
            })
        };
        let seat = |side| crate::OperandSlot::Side {
            constraint: c.id,
            side,
        };
        // A placement's own side reads its own copy, which no read
        // reaches; every other side reads its seat.
        let on_view;
        let own_side = crate::mate::solve::own_copy_side(doc, id, seat(MateSide::On), m.on.read);
        let on_results = match own.filter(|_| own_side) {
            Some(own) => own,
            None => {
                on_view = reads.view(seat(MateSide::On));
                &on_view
            }
        };
        let to_results = &reads.view(seat(MateSide::To));
        let on = pose::eval_pose(doc, on_results, seat(MateSide::On), m.on, params, tol)
            .map_err(|kind| unevaluated(MateSide::On, kind))?;
        let on = crate::mate::solve::tightened(on);
        let to = pose::eval_pose(doc, to_results, seat(MateSide::To), m.to, params, tol)
            .map_err(|kind| unevaluated(MateSide::To, kind))?;
        // The target's pose as the mate equates the copy's with it.
        let to = match m.sense() {
            Some(sense) => sense.mated(crate::mate::solve::tightened(to)),
            None => crate::mate::solve::tightened(to),
        };
        passed.extend(pose::datum_charts(doc, to_results, m.to));
        orients.push(m.orient());
        mates.push(crate::mate::solve::ReadMate {
            mate,
            on,
            to,
            against: crate::mate::value::against(doc, m),
        });
    }
    let equations = crate::mate::solve::equations_of(doc, constraints);
    // A bundle with no mate reading a direction decides its slides'
    // independence in the band, over the session box, as any placement's
    // are (`[placement.values]`), the identity bundle's included: its
    // verdict is read off its directions, never off its values. A flag
    // mate's read slide is held to its line in the same band.
    let reads = values.iter().any(|v| v.line.is_some()).then_some(b);
    if mates.is_empty() && crate::mate::solve::identity_bundle(doc, constraints) {
        // The identity bundle places by no map, once the rule and its
        // read slides' verdict have admitted it.
        crate::mate::solve::solve_bundle(id, &equations, &mates, &values, None, reads)?;
        return Ok(FoldOut {
            motion: None,
            own: None,
            passed,
        });
    }
    // Every lever this fold forms refuses naming its first mate, or its
    // first value reading a line.
    let first = mates.first().map(|m| m.mate).or_else(|| {
        values
            .iter()
            .find(|v| v.line.is_some())
            .or(values.first())
            .map(|v| v.value)
    });
    let unleverable = |refusal| {
        fault(MateFault::Unleverable {
            mate: first.unwrap_or_else(|| unreachable!("a lever is formed for a mate or a value")),
            refusal: Box::new(refusal),
        })
    };
    // The read lines' farthest from `about`, a point of the target space.
    let lines = |about| {
        values
            .iter()
            .filter_map(|v| v.line)
            .map(|line| distance_from(&PoseValue::Axis(line), about))
            .fold(Reached::NOWHERE, Reached::max)
    };
    // The chart of the one mate fixing a direction, read only where a
    // value is charted on it: a copy's decided over its reach; a datum's
    // minted over the session box's, its pole verdict alone, and left to
    // its readers (`[placement.datums]`).
    let mut chart = None;
    let mut own = None;
    let carried_arm = match &fold {
        FoldAs::Carries(reach) if !mates.is_empty() => Some(
            crate::mate::solve::bundle_arm(reach.clone().map_err(unleverable)?, &mates, &values)
                .map_err(|f| fault(*f))?,
        ),
        _ => None,
    };
    let charted = mates.iter().zip(&orients).filter(|_| !values.is_empty());
    for (read, orient) in charted {
        let crate::mate::solve::ReadMate {
            mate,
            on,
            to,
            against,
        } = read;
        let found = match carried_arm {
            Some(arm) => {
                crate::mate::value::Chart::of(*mate, on, to, *against, *orient, arm, b, tol)?
            }
            None => {
                let slides = values.iter().filter(|v| v.coord.is_slide()).map(|v| v.by);
                let reach = crate::mate::value::selection_reach(to, slides);
                let arm = crate::mate::solve::bundle_arm(reach, &mates, &values)
                    .map_err(|f| fault(*f))?;
                // Its slides are decided at its own node, as any
                // placement's are (`[placement.datums]`).
                let found = crate::mate::value::Chart::selected_of(
                    *mate,
                    on,
                    to,
                    *against,
                    *orient,
                    arm,
                    b,
                    crate::mate::MateRead::DatumSelectionPole,
                )?;
                if found.is_some() {
                    own = Some(crate::mate::value::DatumChart::new(
                        *mate,
                        (on.clone(), to.clone()),
                        *against,
                        *orient,
                        values.clone(),
                    ));
                }
                found
            }
        };
        if found.is_some() {
            chart = found;
            break;
        }
    }
    let passed = crate::mate::value::distinct(passed);
    let motion =
        match crate::mate::solve::solve_bundle(id, &equations, &mates, &values, chart, reads)? {
            // Every placement is the motion its solve composed, at every
            // value and in every lane: nothing re-derives its rigidity.
            crate::mate::solve::Folded::Chained(motion)
            | crate::mate::solve::Folded::Pinned(motion) => motion,
        };
    // A copy carries what its reads of datums use their turns at: its
    // own points, which stand within its reach of where the motion puts
    // its origin, measured about each datum's origin; and the read lines
    // it spins about.
    if let FoldAs::Carries(reach) = &fold
        && !passed.is_empty()
    {
        let reach = reach.clone().map_err(unleverable)?;
        let placed = motion.origin();
        for chart in &passed {
            let about = |o: geom_core::linalg::Point3<T>| {
                Ok(crate::mate::value::reach_past(reach, placed, o) + lines(o))
            };
            chart.carries(about, b, tol)?;
        }
    }
    Ok(FoldOut {
        motion: Some(motion),
        own,
        passed,
    })
}

/// **How a placement's fold decides its chart** ([`fold_with`]).
enum FoldAs {
    /// A copy, reaching this far from its source's origin: its own chart
    /// decided over its fold's arm, and those of the datums its reads
    /// hold over its reach about each datum's origin, where its motion
    /// stands it.
    Carries(Result<Reached, crate::mate::LeverRefusal>),
    /// A datum, which carries nothing: its turn minted over the session
    /// box, its chart and those of the datums it reads passed on.
    Datum,
}

/// **What a placement's fold answers**: the copy's motion, and a
/// datum's own chart and those its reads pass on to it.
struct FoldOut<T: geom_core::Real> {
    motion: Option<RigidMotion<T>>,
    own: Option<crate::mate::value::DatumChart<T>>,
    passed: Vec<crate::mate::value::Pending<T>>,
}

/// **What an instance takes in of its part** ([`entered_part`]), as its copy
/// holds it wherever the copy stands.
struct EnteredPart<T: topo::AtRestPolicy + Decide> {
    /// The product's body.
    body: super::Framed<T>,
    /// The product's names, each with the instance's mark (names README,
    /// N1).
    names: Arc<NameTable>,
    /// What the copy carries
    /// ([`super::parts::PartValue::carry_through`]).
    carry: super::Carry<T>,
    need: geom_core::WorkNeed,
}

/// **The part `doc_ref`, as the instance `id` takes it in**: the referenced
/// document's A10 product, which the evaluation entered, its names marked
/// and each crossing of `interface` found in it.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn entered_part<T>(
    id: RecipeNodeId,
    doc_ref: &crate::ident::DocRef,
    interface: &crate::node::InterfaceRecord,
    env: &OpEnv<'_, T>,
    tol: Tol,
) -> Result<EnteredPart<T>, NodeErrorKind>
where
    T: Decide
        + super::ContentBits
        + geom_core::Bounds
        + Send
        + Sync
        + topo::AtRestPolicy
        + crate::analysis::AxisScalar
        + crate::analysis::SeedScalar
        + crate::mate::SolveScalar
        + super::ProfileLane,
{
    let part = env
        .parts
        .get(doc_ref, tol)
        .map_err(|fault| NodeErrorKind::Part {
            doc_ref: *doc_ref,
            fault,
        })?;
    // ASM-R2b D-4/D-5: the structural half of A4's fit gate (the
    // geometric half is `crate::checks::at_rest::assemble`). Every crossing
    // names an entity of the PART's product, so a pin move (A13 clause
    // 4) that changed the part's contact face arrives as a crossing
    // that no longer resolves. INVARIANT: this runs on every
    // evaluation, not only at the moving edit — an edit-time-only gate
    // would bless a document loaded from disk with a hand-moved pin.
    for crossing in &interface.crossings {
        let crate::node::InterfaceCrossing::Mate { outer, inner, .. } = crossing;
        if part.names.lookup(inner).is_none() {
            return Err(NodeErrorKind::CrossingUnverified {
                instance: id,
                outer: Box::new(outer.clone()),
                name: Box::new((**inner).clone()),
            });
        }
    }
    // ASM-R2b D-1: the part's product is the source, and its copy
    // carries what any copy carries ([`copy_of`]): its records with
    // their cells UNCHANGED, because the copy is the part's body itself
    // (re-deriving them from the placed geometry is the scan-to-bless
    // move F1 bans), each citing the part's record it is through this
    // instance ([`crate::coincide::CitedInput::Part`]); and the part's
    // findings, each routed through this instance
    // ([`crate::checks::at_rest::PartRow::through`]). The part's census
    // decided the meetings inside its product: no door here holds them.
    Ok(EnteredPart {
        names: names::marked_through(&part.names, &[id]).map_err(NodeErrorKind::Naming)?,
        carry: part.carry_through(id),
        body: part.body.clone(),
        need: part.need,
    })
}

/// ASM-2A D-3: materialize an instance through the shipped doors.
///
/// Hand back a body-denoting value: the product's body, shared, under its
/// frame moved by the instance's map. The copy is an ordinary `Body` value —
/// one solid or N, under ONE rigid map — so the product gather and the
/// export door consume it with no new arms.
fn wire_instantiate_part<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    doc_ref: &crate::ident::DocRef,
    part: &EnteredPart<T>,
    map: Option<RigidMotion<T>>,
    tol: Tol,
) -> OpResult<T> {
    copy_of(
        id,
        (&part.body, &part.names),
        &part.carry,
        map.as_ref(),
        &crate::coincide::CitedInput::Part(*doc_ref),
        tol,
    )
    .map(|copy| copy.needing(part.need))
}

/// **A placement's copy of one body** (D10 `[placement.placement]`):
/// `source` shared under `map`, named as the source names it
/// ([`names::name_copy`]), carrying `carry` as a copy carries it
/// ([`super::Carry::copied`]), its source `cites`. A copy is never
/// rebuilt.
fn copy_of<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    (source, table): (&super::Framed<T>, &NameTable),
    carry: &super::Carry<T>,
    map: Option<&RigidMotion<T>>,
    cites: &crate::coincide::CitedInput,
    tol: Tol,
) -> OpResult<T> {
    let copy = place(source, map, id, tol)?;
    let table = names::name_copy(id, table, &[copy.body()]).map_err(NodeErrorKind::Naming)?;
    Ok(OpOut::plain(ValuePayload::Body(copy), table)
        .carrying(carry.copied(super::carry::Stands::placed(map), cites)?))
}

/// **A rigid placement of `body`**: its body shared, its frame moved by
/// `map`, and the session box asked of where the copy stands
/// ([`super::Framed::asked_where_it_stands`]): the door that places a
/// copy asks its placement, `placement`. `None` is the identity bundle's
/// placement by no map: the value itself.
///
/// # Errors
///
/// [`NodeErrorKind::Motion`] where the composed frame overflows;
/// [`NodeErrorKind::PastSessionBox`] where the copy stands past the box.
fn place<T: topo::AtRestPolicy + Decide>(
    body: &super::Framed<T>,
    map: Option<&RigidMotion<T>>,
    placement: RecipeNodeId,
    tol: Tol,
) -> Result<super::Framed<T>, NodeErrorKind> {
    match map {
        None => Ok(body.clone()),
        Some(map) => body
            .moved(map)
            .map_err(NodeErrorKind::Motion)?
            .asked_where_it_stands(super::StoodBy::Placement { placement }, tol),
    }
}

/// **The port of `at` the read `var` reads**: a split's half by its
/// variable, 0 for every other read.
fn port_of<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    var: crate::VarId,
    at: RecipeNodeId,
) -> u8 {
    doc.var(var)
        .and_then(|held| held.def().output())
        .filter(|&(node, _)| node == at)
        .map_or(0, |(_, port)| port)
}

// OPERAND-DOOR BEGIN — the region the `wire_operand_door` suite's
// `source_rules` census reads; it requires the file's one
// `WrongOperand` construction to sit in here.

/// **The operand refusal, constructed** — the one site in this file
/// that writes [`NodeErrorKind::WrongOperand`]'s three fields.
///
/// Private to the two doors below, which are the two SOURCES of the
/// word for what was found — a value's payload, and a node's kind — so
/// no caller ever writes that word.
fn operand_refusal(
    input: RecipeNodeId,
    expected: &'static str,
    found: &'static str,
) -> NodeErrorKind {
    NodeErrorKind::WrongOperand {
        input,
        expected,
        found,
    }
}

/// **What kind is this operand, and refuse if it is not** — the one
/// home for that question, over a value.
///
/// `read` is the projection the consumer needs, `None` when the value
/// does not carry it. `expected` comes from [`super::family`] or
/// [`super::phrase`], never a literal here. `found:` is the family the
/// value actually carries, read off the payload HERE, so a refusal can
/// never answer with the negation of its own `expected:`.
///
/// # Errors
///
/// [`NodeErrorKind::MissingInput`] for a reference with no value
/// ([`value_as`]), and [`NodeErrorKind::WrongOperand`] when `read`
/// finds the value is not the operand asked for.
fn operand<'v, T: topo::AtRestPolicy + Decide, R>(
    results: &'v View<'_, T>,
    input: RecipeNodeId,
    expected: &'static str,
    read: impl FnOnce(&'v super::NodeValue<T>) -> Option<R>,
) -> Result<R, NodeErrorKind> {
    let v = value_as(results, input, expected)?;
    read(v).ok_or_else(|| wrong_operand(v, input, expected))
}

/// **The value of `input`, read as `expected`**: a family that is no one
/// value ([`super::NodeResult::Members`]) is refused as `expected`,
/// found a family — what its reader reads is a yield, or a member.
///
/// # Errors
///
/// [`NodeErrorKind::MissingInput`] for a reference with no value, and
/// [`NodeErrorKind::WrongOperand`] for a family that is no one value.
fn value_as<'v, T: topo::AtRestPolicy + Decide>(
    results: &'v View<'_, T>,
    input: RecipeNodeId,
    expected: &'static str,
) -> Result<&'v super::NodeValue<T>, NodeErrorKind> {
    // Failed/Poisoned inputs never reach run_op (the node is poisoned
    // first), so what a read finds is a value or a family that is no
    // one value; a finished evaluation's may hold no value.
    match results.get(input) {
        Some(Stand::Value(value)) => Ok(value),
        Some(Stand::Family(family)) => Err(operand_refusal(input, expected, family.kind_name())),
        None => Err(NodeErrorKind::MissingInput { input }),
    }
}

/// **What one member of `family` holds at its port `port`**: its body,
/// `None` where it holds none (a boolean's empty result, a split's empty
/// half), what that body carries, and its own names. One sentence per
/// member kind: a body, a copy or a boolean gives its body; a split gives
/// its half at the port; a measure, an assertion, a profile or a datum
/// holds no body and is refused in its own word.
///
/// # Errors
///
/// [`NodeErrorKind::WrongOperand`] for a member that holds no body.
pub(super) fn member_port<T: topo::AtRestPolicy + Decide>(
    family: &super::FamilyResult<T>,
    member: &super::NodeValue<T>,
    port: u8,
) -> Result<super::FamilyPlace<T>, NodeErrorKind> {
    let names = || member.output(port).cloned().unwrap_or_default();
    match (&member.payload, member.payload.one_body()) {
        (ValuePayload::Split { above, below }, _) => {
            let half = SplitHalf::of_output_body(u32::from(port))
                .unwrap_or_else(|| unreachable!("a split defines a port per half"));
            let side = match half {
                SplitHalf::Above => above,
                SplitHalf::Below => below,
            };
            Ok(super::FamilyPlace {
                at: Vec::new(),
                body: match side {
                    SplitSide::Body(body) => Some(body.clone()),
                    SplitSide::Empty => None,
                },
                carry: member.carry.member(half.output_body() as usize).clone(),
                names: names(),
            })
        }
        (_, Some(body)) if port == 0 => Ok(super::FamilyPlace {
            at: Vec::new(),
            body: body.cloned(),
            carry: member.carry.clone(),
            names: names(),
        }),
        // An axis or a space beside the member's body.
        (_, Some(_)) => Err(not_of_bodies(family)),
        _ => Err(wrong_operand(member, family.node, super::family::BODY)),
    }
}

/// **The refusal of a family that is not of bodies**, in the family's
/// own word: one read by place alone whose members are not one body each
/// ([`super::FamilyResult::bodies_of_family`]), or one read at a port
/// where its members hold an axis or a space ([`member_port`]).
pub(super) fn not_of_bodies<T: topo::AtRestPolicy + Decide>(
    family: &super::FamilyResult<T>,
) -> NodeErrorKind {
    operand_refusal(family.node, super::family::BODY, family.kind_name())
}

/// **The family of bodies `family`'s port `port` yields, gathered**
/// ([`super::FamilyResult::bodies`], the one door): each member's
/// [`member_port`] at its place, and the family's one name table over
/// them ([`names::name_family`]).
///
/// # Errors
///
/// [`member_port`]'s refusal of the first member that holds no body, or
/// the naming's.
pub(super) fn gather_bodies<T: topo::AtRestPolicy + Decide>(
    family: &super::FamilyResult<T>,
    port: u8,
) -> Result<super::FamilyBodies<T>, NodeErrorKind> {
    let members = &family.members;
    let places: Vec<super::FamilyPlace<T>> = members
        .members
        .iter()
        .map(|(at, member)| {
            member_port(family, member, port).map(|place| super::FamilyPlace {
                at: at.clone(),
                ..place
            })
        })
        .collect::<Result<_, _>>()?;
    family_of(family.node, &members.over, places)
}

/// **The family of bodies over `places`**, of the family `node` defines
/// over the indices `over`: the one name table over them, each body
/// named by its member's own index values, and their carries together.
fn family_of<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    over: &Arc<[crate::VarId]>,
    places: Vec<super::FamilyPlace<T>>,
) -> Result<super::FamilyBodies<T>, NodeErrorKind> {
    let tables: Vec<(names::MemberAt, &NameTable)> = places
        .iter()
        .map(|place| {
            let at = over.iter().copied().zip(place.at.iter().copied());
            (at.collect(), place.names.table())
        })
        .collect();
    let raw: Vec<Option<&topo::Body<T>>> = places
        .iter()
        .map(|place| place.body.as_ref().map(super::Framed::body))
        .collect();
    let table = names::name_family(node, &tables, &raw).map_err(NodeErrorKind::Naming)?;
    let carry = super::Carry::of_family(places.iter().map(|place| place.carry.clone()).collect());
    Ok(super::FamilyBodies {
        over: Arc::clone(over),
        places,
        names: super::OutputNames::new(table, Arc::default()),
        carry,
    })
}

/// [`operand`]'s refusal alone, for callers that already hold the
/// value.
fn wrong_operand<T: topo::AtRestPolicy + Decide>(
    v: &super::NodeValue<T>,
    input: RecipeNodeId,
    expected: &'static str,
) -> NodeErrorKind {
    operand_refusal(input, expected, v.payload.kind_name())
}

// OPERAND-DOOR END

/// **A body read for its geometry**: a Body value, or a boolean's
/// non-empty result, refusing the other in its own one-body word. A
/// reader consumes no material (a pose read off a face reads a face).
/// A selection's resolved name lives here too: a selection reads one
/// body — a member's own, projected ([`project_selection`]), where its
/// body read is a family (`selection_table` refuses a family read
/// whole).
pub(super) fn read_body<T: topo::AtRestPolicy + Decide>(
    results: &View<'_, T>,
    input: RecipeNodeId,
) -> Result<super::Framed<T>, NodeErrorKind> {
    let v = value_as(results, input, super::family::BODY)?;
    match v.payload.one_body() {
        Some(Some(b)) => Ok(b.clone()),
        Some(None) => Err(NodeErrorKind::EmptyOperand { input }),
        None => Err(wrong_operand(v, input, super::family::BODY)),
    }
}

/// **What an operation reading a body refuses `value`, `input`'s, with**
/// where it is none, for a reader outside the evaluation.
pub(crate) fn no_body<T: topo::AtRestPolicy + Decide>(
    value: &super::NodeValue<T>,
    input: RecipeNodeId,
) -> NodeErrorKind {
    wrong_operand(value, input, super::family::BODY)
}

/// **Whether `input` reads ∅** ([`ValuePayload::is_empty`]), which a
/// seat that reads ∅ by its algebra answers before it reads a body;
/// a value that is no body refuses as [`value_as`] refuses it.
fn reads_empty<T: topo::AtRestPolicy + Decide>(
    results: &View<'_, T>,
    input: RecipeNodeId,
) -> Result<bool, NodeErrorKind> {
    Ok(value_as(results, input, super::family::BODY)?
        .payload
        .is_empty())
}

/// **The family of bodies a read of `at`'s port `port` reaches whole**
/// (the one door, [`super::FamilyResult::bodies`]): `at`'s family, as it
/// stands or in a member's view; a read of one value is no family, and
/// refuses as the family it is not.
fn family_read<'v, T: topo::AtRestPolicy + Decide>(
    results: &'v View<'_, T>,
    at: RecipeNodeId,
    port: u8,
) -> Result<&'v super::FamilyBodies<T>, NodeErrorKind> {
    match results.family(at) {
        Some(family) => family.bodies(port),
        None => {
            let value = value_as(results, at, super::family::FAMILY)?;
            Err(wrong_operand(value, at, super::family::FAMILY))
        }
    }
}

/// Whether `key` covers the member at `place` ([`crate::key_covers`]).
fn under<T: topo::AtRestPolicy + Decide>(place: &super::FamilyPlace<T>, key: &[i64]) -> bool {
    crate::key_covers(key, &place.at, |&a, &b| a == i64::from(b))
}

/// Whether the outer indices of a family over `over` reach the row `key`,
/// which may have no member in it.
fn reaches<T: topo::AtRestPolicy + Decide>(
    over: &[crate::VarId],
    key: &[i64],
    doc: &crate::doc::Doc<ProfileProgram>,
    params: &crate::expr::VarEnv<T>,
) -> bool {
    over.get(..key.len()).is_some_and(|outer| {
        let bind = |env: &mut _, at: &[_]| doc.bind_member(env, at);
        super::members::members(doc, params.clone(), outer, |env| env, bind)
            .any(|row| row.is_ok_and(|(at, _)| at == key))
    })
}

/// **The keys that a splice names, at their values**, and what the
/// members of its family do not say of them.
struct SpliceKeys {
    /// The row read, no index for all of the family.
    row: Vec<i64>,
    /// The members and the rows left out.
    less: Vec<Vec<i64>>,
    /// Of each row named, read or left out, that no member stands in, whether
    /// it is there, in the order named.
    memberless: Vec<(Vec<i64>, bool)>,
}

impl SpliceKeys {
    /// The keys of the splice at `seat` of `reader`, of the family `bodies`.
    ///
    /// # Errors
    ///
    /// [`NodeErrorKind::MissingSlot`] for an index with no value.
    fn of<T: topo::AtRestPolicy + Decide>(
        doc: &crate::doc::Doc<ProfileProgram>,
        (reader, seat): (&Node<ProfileProgram>, crate::OperandSlot),
        bodies: &super::FamilyBodies<T>,
        (vals, params): (&SlotValues<T>, &crate::expr::VarEnv<T>),
    ) -> Result<Self, NodeErrorKind> {
        let less = left_out_values(vals, seat, reader.family_read(seat).unwrap_or_default())?;
        let rank = reader.body_read(seat).map_or(0, |read| read.at.len());
        let row = seat_indices(vals, seat, rank)?;
        let memberless = core::iter::once(&row)
            .chain(&less)
            .filter(|key| (1..bodies.over.len()).contains(&key.len()))
            .filter(|key| !bodies.places.iter().any(|place| under(place, key)))
            .map(|key| (key.clone(), reaches(&bodies.over, key, doc, params)))
            .collect();
        Ok(Self {
            row,
            less,
            memberless,
        })
    }

    /// Whether `key`, one of these, names a member of `bodies` or a row that
    /// is there with none in it.
    fn names<T: topo::AtRestPolicy + Decide>(
        &self,
        bodies: &super::FamilyBodies<T>,
        key: &[i64],
    ) -> bool {
        bodies.places.iter().any(|place| under(place, key))
            || key.is_empty()
            || self
                .memberless
                .iter()
                .any(|(row, there)| *there && row == key)
    }
}

/// **Of each row that `node`'s splices name and no member stands in,
/// whether it is there** ([`SpliceKeys::memberless`], which
/// [`spliced_family`] reads too): what the node's content key holds beside
/// the keys of what it reads. A family's key is its members', so an empty
/// family's says neither its rank nor its outer count, and a kept run would
/// go on listing nothing for a row that is gone. No row for a read that the
/// operation refuses.
pub(super) fn memberless_rows<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    node: &Node<ProfileProgram>,
    reads: &Reads<'_, T>,
    (vals, params): (&SlotValues<T>, &crate::expr::VarEnv<T>),
) -> Vec<bool> {
    let mut rows = Vec::new();
    for (seat, read) in node.body_reads() {
        let keyed = |less: &[Vec<crate::VarId>]| read.is_indexed() || !less.is_empty();
        if !node.family_read(seat).is_some_and(keyed) {
            continue;
        }
        let view = reads.view(seat);
        let keys = super::read_at(doc, seat, read.read)
            .and_then(|at| family_read(&view, at, port_of(doc, read.read, at)))
            .and_then(|family| SpliceKeys::of(doc, (node, seat), family, (vals, params)));
        let memberless = keys.into_iter().flat_map(|keys| keys.memberless);
        rows.extend(memberless.map(|(_, there)| there));
    }
    rows
}

/// **What the splice at list seat `seat` of `reader` takes of `bodies`,
/// `node`'s family** (`…xs`, `…g[i]`, `…xs less xs[k]`, D10
/// `[repetition]`, [`crate::Spell`]): the members in the row it reads, or
/// all, that are at no key it leaves out and in no row it does, each at its
/// own index values and by its own names.
///
/// # Errors
///
/// [`NodeErrorKind::MemberOutOfRange`] for a row that the family's outer
/// indices do not reach, and [`NodeErrorKind::MemberLeftOut`] for a key left
/// out that names no member and no row of what is read, and for two that
/// name one member.
fn spliced_family<'v, T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    splice: (&Node<ProfileProgram>, crate::OperandSlot),
    (node, bodies): (RecipeNodeId, &'v super::FamilyBodies<T>),
    at: (&SlotValues<T>, &crate::expr::VarEnv<T>),
) -> Result<Cow<'v, super::FamilyBodies<T>>, NodeErrorKind> {
    let keys = SpliceKeys::of(doc, splice, bodies, at)?;
    if keys.row.is_empty() && keys.less.is_empty() {
        return Ok(Cow::Borrowed(bodies));
    }
    if !keys.names(bodies, &keys.row) {
        return Err(NodeErrorKind::MemberOutOfRange {
            input: node,
            at: keys.row,
        });
    }
    let refused = |key: &[i64], fault| NodeErrorKind::MemberLeftOut {
        input: node,
        at: key.to_vec(),
        fault,
    };
    let meet = |a: &[i64], b: &[i64]| crate::operand::keys_meet(a, b, |a, b| a == b);
    for (i, key) in keys.less.iter().enumerate() {
        if !keys.names(bodies, key) {
            return Err(refused(key, super::LeftOutFault::NoSuchMember));
        }
        if !meet(&keys.row, key) {
            return Err(refused(key, super::LeftOutFault::OutsideTheRow));
        }
        if keys.less[..i].iter().any(|before| meet(before, key)) {
            return Err(refused(key, super::LeftOutFault::Twice));
        }
    }
    let SpliceKeys { row, less, .. } = &keys;
    let places = (bodies.places.iter())
        .filter(|place| under(place, row) && !less.iter().any(|key| under(place, key)))
        .cloned()
        .collect();
    family_of(node, &bodies.over, places).map(Cow::Owned)
}

/// **The index values of each member the family read at `seat` leaves
/// out** ([`SlotId::LeftOut`]), `less` holding the keys as stored. A
/// family that is the whole argument leaves none out.
fn left_out_values<T>(
    vals: &SlotValues<T>,
    seat: crate::OperandSlot,
    less: &[Vec<crate::VarId>],
) -> Result<Vec<Vec<i64>>, NodeErrorKind> {
    let (crate::OperandSlot::Member(i) | crate::OperandSlot::Cut(i)) = seat else {
        return Ok(Vec::new());
    };
    let entry = spelled_place(i)?;
    (0u32..)
        .zip(less)
        .map(|(key, at)| {
            (0u32..)
                .zip(at)
                .map(|(k, _)| {
                    let slot = SlotId::LeftOut { entry, key, k };
                    slots::count(vals, slot).ok_or(NodeErrorKind::MissingSlot { slot })
                })
                .collect()
        })
        .collect()
}

/// **A family of bodies read whole, as its bodies** (a splice, `…xs`, an
/// assemble's yield), in index order, each with its place. An empty
/// place is ∅, which every seat that reads a family whole joins as the
/// identity (`docs/DESIGN.md` `[topology.conventions]`), so it holds
/// no body here.
fn spliced_bodies<T: topo::AtRestPolicy + Decide>(
    bodies: &super::FamilyBodies<T>,
) -> impl Iterator<Item = (usize, &super::Framed<T>, &super::FamilyPlace<T>)> {
    bodies
        .places
        .iter()
        .enumerate()
        .filter_map(|(i, place)| place.body.as_ref().map(|body| (i, body, place)))
}

/// The linear classification band (kernel-ambient tolerance).
pub(crate) fn band(tol: Tol) -> Result<Band, NodeErrorKind> {
    Band::linear(tol).map_err(NodeErrorKind::Band)
}

geom_core::decisions! {
    /// **What the evaluation decides of its own.**
    pub enum EvalRead {
        /// Whether a direction has a length: a transform's rotation
        /// axis, a pattern's direction, and the mate solve's
        /// re-derivation of both from the recipe.
        DirectionNorm,
        /// Whether a revolve makes a full turn ([`turns_off`]).
        RevolveFullTurn,
        /// Whether a length of a thread's size that is written out is
        /// positive. Read for its sign alone, and only a definite answer
        /// refuses, so no refusal renders it undecided.
        ThreadLength,
    }
}

/// What each of this layer's decisions decides, in words
/// (`crate::decision::words` reads them).
pub(crate) const DECISION_WORDS: &[(geom_core::Predicate, &str)] = &[
    (
        EvalRead::DirectionNorm.erased(),
        geom_core::DIRECTION_LENGTH_SUBJECT,
    ),
    (
        EvalRead::RevolveFullTurn.erased(),
        "whether the revolve makes a full turn",
    ),
    (
        EvalRead::ThreadLength.erased(),
        "whether a length of a thread's size is positive",
    ),
];

/// Normalizes a direction-valued vector; a non-finite length refuses,
/// an underflowed one refuses, a decided-zero length refuses, in-band
/// indeterminacy escalates.
///
/// The decision is the kernel's one body
/// ([`geom_core::decide_unit_direction`]); this adds the funnel name
/// ([`EvalRead::DirectionNorm`]) and the ROLE word each refusal carries, so
/// a user reads which vector of theirs was refused.
///
/// **Two names, one body** (Ev's ruling on the direction-family home):
/// the layer that OWNS a value names its length decision. A pose's
/// directions are decided under `topo::PoseQueryRead::UnitNorm` inside
/// [`UnitVec3::new`], because `PoseValue` has no unnormalized
/// spelling. The mate solve derives its offsets through this function,
/// so a circular pattern's axis is decided under this name on
/// the solve road and under `topo::PoseQueryRead::UnitNorm` on the evaluation road:
/// same arithmetic, two names by road (`crate::mate::solve`,
/// `docs/K-REPORT.md`).
pub(crate) fn unit<T: Decide>(
    v: Vec3<T>,
    role: &'static str,
    band: Band,
) -> Result<UnitVec3<T>, NodeErrorKind> {
    UnitVec3::new(v, EvalRead::DirectionNorm, band).map_err(|e| {
        refusal(e, role, |source| {
            if role == crate::placement::PLACEMENT_AXIS_ROLE {
                NodeErrorKind::PlacementAxisEscalated { source }
            } else {
                NodeErrorKind::Escalated { source }
            }
        })
    })
}

/// **The kernel refusal in this layer's vocabulary** — the ONE map for
/// every direction door.
///
/// `role` names the vector the CALLER passed, which is what a user
/// reads; `escalated` is the arm the door puts an escalation in: the
/// evaluation's ([`NodeErrorKind::Escalated`]), a placement frame's
/// rotation axis ([`NodeErrorKind::PlacementAxisEscalated`]), or a pose's
/// direction ([`pose_direction_escalated`]).
fn refusal(
    e: UnitVec3Error,
    role: &'static str,
    escalated: impl FnOnce(geom_core::Indeterminate) -> NodeErrorKind,
) -> NodeErrorKind {
    match e {
        UnitVec3Error::NonFiniteLength => NodeErrorKind::NonFiniteDirection { role },
        UnitVec3Error::UnderflowedLength => NodeErrorKind::UnderflowedDirection { role },
        UnitVec3Error::Degenerate => NodeErrorKind::DegenerateDirection { role },
        UnitVec3Error::Escalated(source) => escalated(source),
    }
}

/// A pose's direction length that could not be called,
/// decided under `topo::PoseQueryRead::UnitNorm`: the arm D10's pose ground keeps,
/// [`NodeErrorKind::PoseDirectionEscalated`].
fn pose_direction_escalated(source: geom_core::Indeterminate) -> NodeErrorKind {
    NodeErrorKind::PoseDirectionEscalated { source }
}

/// A named scalar slot of an evaluated node, with the typed backstop
/// for a slot the node does not carry. Shared with the mate solve's
/// derived offset, which reads the same nodes' slots.
pub(crate) fn need_scalar<T: Decide>(
    vals: &SlotValues<T>,
    slot: SlotId,
) -> Result<T, NodeErrorKind> {
    slots::scalar(vals, slot).ok_or(NodeErrorKind::MissingSlot { slot })
}

/// [`need_scalar`] of an angle slot, with the form it was written in.
pub(crate) fn need_angle<T: Decide>(
    vals: &SlotValues<T>,
    slot: SlotId,
) -> Result<geom_core::Angle<T>, NodeErrorKind> {
    slots::angle(vals, slot).ok_or(NodeErrorKind::MissingSlot { slot })
}

/// **A slot the node declares, as its evaluated value.**
///
/// # Panics
///
/// When `found` is `None`, which only a kernel bug reaches:
/// `slots::eval_slots` evaluates every row `Doc::slots` declares for
/// the node, a reader asks only for the slots its node's kind declares,
/// and the slot's address fixes whether it is a scalar or a count, so
/// the value is always there.
#[track_caller]
fn declared<V>(found: Option<V>, slot: SlotId) -> V {
    let Some(value) = found else {
        unreachable!(
            "the node's {slot:?} slot is not among its evaluated values, though \
             `slots::eval_slots` evaluates every slot `Doc::slots` declares and its reader \
             asks only for one its node declares"
        )
    };
    value
}

/// A declared scalar slot ([`declared`]).
#[track_caller]
fn slot_scalar<T: Decide>(vals: &SlotValues<T>, slot: SlotId) -> T {
    declared(slots::scalar(vals, slot), slot)
}

/// A declared angle slot, with the form it was written in
/// ([`declared`]).
#[track_caller]
fn slot_angle<T: Decide>(vals: &SlotValues<T>, slot: SlotId) -> geom_core::Angle<T> {
    declared(slots::angle(vals, slot), slot)
}

/// A declared count slot ([`declared`]).
#[track_caller]
fn slot_count<T: Decide>(vals: &SlotValues<T>, slot: SlotId) -> i64 {
    declared(slots::count(vals, slot), slot)
}

/// **The line a revolve or a screw turns about**, in its section's
/// coordinates: the one reading a revolve's body ([`wire_revolve`]), a
/// screw's ([`wire_screw`]) and either's `axis` output ([`pose`]) share. A
/// line along a piece is the piece's own start and ray, as its profile's
/// finished outline drew them, read in `results`, the view of the seat the line is read at; an axis moved is through the
/// point its slides reach, `vals` holding its numbers, along the axis
/// turned by its spin.
///
/// # Errors
///
/// [`NodeErrorKind::UnresolvedRead`] for a line the document does not
/// hold, and [`NodeErrorKind::AxisPiece`] for a piece the profile
/// does not draw.
fn turned_axis<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    axis: crate::VarId,
    results: &View<'_, T>,
    vals: &SlotValues<T>,
) -> Result<RevolveAxis<T>, NodeErrorKind> {
    use crate::pose2::{LineMove, Pose2Def, SketchAxis};
    let Some(line) = doc.var(axis).and_then(|held| held.def().pose2()) else {
        return Err(NodeErrorKind::UnresolvedRead {
            slot: crate::OperandSlot::AxisLine,
            var: axis,
        });
    };
    Ok(match line {
        Pose2Def::Along { piece } => {
            let gone = || NodeErrorKind::AxisPiece {
                piece: piece.clone(),
            };
            let at = doc.profile_of_step(piece.step).ok_or_else(gone)?;
            let drawn = &value_as(results, at, super::family::PROFILE)?.payload;
            let ValuePayload::Profile(drawn) = drawn else {
                return Err(gone());
            };
            let (origin, ray) = drawn.lines.along(piece).ok_or_else(gone)?;
            RevolveAxis {
                origin,
                dir: ray.get(),
            }
        }
        Pose2Def::Moved { axis, .. } => {
            let at = SlotId::AxisLine;
            let along_x = heading(vals, at(LineMove::Spin));
            RevolveAxis {
                origin: Point2::new(
                    slot_scalar(vals, at(LineMove::SlideX)),
                    slot_scalar(vals, at(LineMove::SlideY)),
                ),
                dir: match axis {
                    SketchAxis::X => along_x,
                    SketchAxis::Y => Vec2::new(-along_x.y, along_x.x),
                },
            }
        }
    })
}

/// **A direction in a profile's plane, at the heading `slot` holds**:
/// the unit vector at that angle from the profile's x axis, `(cos h,
/// sin h)` — the turn of a line of the profile, a path
/// sweep's bend ([`SlotId::Heading`]). Unit by construction, up to the
/// rounding of the sine and cosine, which a heading written as a
/// fraction of a turn reads exactly ([`geom_core::Angle`]); its readers
/// decide it as they decide any authored direction.
fn heading<T: Decide>(vals: &SlotValues<T>, slot: SlotId) -> Vec2<T> {
    let (sin, cos) = slot_angle(vals, slot).sin_cos();
    Vec2::new(cos, sin)
}

/// **A direction refusal before it is spelled as a node error** — what
/// the kernel's door said and which vector said it.
///
/// Separate from its spelling because a pose's direction is decided
/// where the pose is made and spelled by the reader that needed it.
/// Every road spells it through [`DirectionRefusal::node_error`].
#[derive(Debug, Clone, Copy)]
pub struct DirectionRefusal {
    /// What refused, in the words a user reads: a vector ("frame x axis",
    /// "frame y axis") or the "frame origin".
    pub role: &'static str,
    /// What the kernel's direction door said.
    pub error: UnitVec3Error,
}

impl DirectionRefusal {
    /// The node error this refusal spells, under `topo::PoseQueryRead::UnitNorm`,
    /// because on this road the kernel type owns the value. **The one
    /// spelling** from a refusal to a [`NodeErrorKind`]. `pub` because
    /// the refusal is: a consumer holding one asks for the raise here
    /// rather than re-spelling it.
    pub fn node_error(self) -> NodeErrorKind {
        refusal(self.error, self.role, pose_direction_escalated)
    }
}

/// A vector as a pose's direction, through the kernel type's own
/// constructor: the decision and its three refusals live there, and
/// this layer names the ROLE.
fn pose_unit<T: Decide>(
    v: Vec3<T>,
    role: &'static str,
    band: Band,
) -> Result<UnitVec3<T>, DirectionRefusal> {
    UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band)
        .map_err(|error| DirectionRefusal { role, error })
}

/// **A frame's authored pair, made orthonormal** — the one spelling of
/// it.
///
/// `u` is normalized and KEPT; `v` yields its component along `u`.
/// Gram-Schmidt states "these two span no plane" as a length, so a
/// parallel pair refuses at the same decided door every other
/// direction does, under the y axis's role.
///
/// The refusal comes out UNSPELLED ([`DirectionRefusal`]).
pub(crate) fn frame_axes<T: Decide>(
    origin: Point3<T>,
    u_raw: Vec3<T>,
    v_raw: Vec3<T>,
    band: Band,
) -> Result<RigidMotion<T>, DirectionRefusal> {
    RigidMotion::gram_schmidt(origin, u_raw, v_raw, topo::PoseQueryRead::UnitNorm, band).map_err(
        |e| DirectionRefusal {
            role: match e.axis {
                OrthoAxis::U => FRAME_X_ROLE,
                OrthoAxis::V => FRAME_Y_ROLE,
                OrthoAxis::Origin => FRAME_ORIGIN_ROLE,
            },
            error: e.error,
        },
    )
}

/// The program-order coordinates of a profile's `n` loops, as the
/// `u32` a program loop is addressed by (a program edit's `loop_`, a
/// profile name's `loop_index`), or a naming refusal when `n` loops do
/// not fit: past `u32::MAX` a loop's coordinate would name another
/// loop's.
fn loop_coordinates(n: usize) -> Result<core::ops::Range<u32>, NodeErrorKind> {
    names::narrow(n, names::Numbered::Loop)
        .map(|n| 0..n)
        .map_err(NodeErrorKind::Naming)
}

/// The profile node's F64 PRECOMPUTE (LIB-SWITCH §4b): the resolved
/// program replays through `profile::replay` — the ONLY path from
/// steps to geometry — then the assembled `Profile<f64>` validates at
/// f64 (the C6 structure-selection gate, which also yields the
/// canonical form the naming anchor is derived from). Runs inside the
/// node's verdict frame (`eval_node`) ahead of the op, so its structure
/// decisions are logged as the node's own. At `f64` the validated
/// form IS the op's value, on the lane's plane (`wire_profile`,
/// [`super::ProfileLane`]), so the node decides each structure question
/// once, and logs in the second pass's place what that pass decides
/// ([`ProfilePre::decided`]). VQ6: replay and
/// validation run under the same tolerance the evaluation pins.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the f64 pass's recording is read for its decisions and spliced whole; a loop past the wrong one is read aside"
)]
pub(crate) fn prepare_profile(
    resolved: &crate::ResolvedProgram<f64>,
    ids: &[Vec<crate::node::StepId>],
    tol: Tol,
) -> Result<ProfilePre, Box<StepsRefused>> {
    let plane = profile::SketchPlane::xy();
    let elaborated = geom_core::k_stats::sealed(|| {
        // The first loop that is wrong, and the first only unfinished,
        // which is said where nothing else is wrong.
        let (mut wrong, mut unfinished) = (None, None);
        let mut read = Vec::with_capacity(resolved.loops.len());
        for (index, steps) in resolved.loops.iter().enumerate() {
            let one = || read_loop(steps, tol);
            // The first wrong loop is what refuses, so a loop after it
            // is read for its picture only.
            let one = match wrong {
                None => one(),
                Some(_) => geom_core::k_stats::sealed(one).dropped_under("F83"),
            };
            if let Err(short) = &one {
                let first = if short.is_unfinished() {
                    &mut unfinished
                } else {
                    &mut wrong
                };
                first.get_or_insert(index);
            }
            read.push(one);
        }
        let Some(stop) = wrong.or(unfinished) else {
            let mut loops = Vec::with_capacity(read.len());
            let mut records = Vec::with_capacity(read.len());
            let mut emitted = Vec::with_capacity(read.len());
            for (lp, record, pieces) in read.into_iter().flatten() {
                loops.push(lp);
                records.push(record);
                emitted.push(pieces);
            }
            // The loops are the replay's own construction, so validation
            // decides no arc's consistency checks (D1).
            let replayed = profile::ConstructedProfile::new(plane, loops);
            // The kernel's loops are numbered as names number loops.
            let validated = loop_coordinates(resolved.loops.len()).and_then(|_| {
                (replayed.validate_recording(tol))
                    .map_err(|error| validation_refusal(error, &resolved.written))
            });
            return match validated {
                Ok((validated_f64, canonical)) => Ok((records, emitted, validated_f64, canonical)),
                Err(kind) => Err(Box::new(StepsRefused {
                    kind,
                    stop: None,
                    loops: (replayed.into_parts().1.into_iter())
                        .map(super::WrittenLoop::Closed)
                        .collect(),
                })),
            };
        };
        // Beside a loop only unfinished, the closed ones are held to what
        // stands whatever it becomes.
        let among = wrong.is_none().then(|| {
            let (at, closed): (Vec<_>, Vec<_>) = (read.iter().enumerate())
                .filter_map(|(at, one)| Some((at, one.as_ref().ok()?.0.clone())))
                .unzip();
            profile::ConstructedProfile::new(plane, closed).wrong_among(&at, tol)
        });
        let (kind, stop) = match (
            among.flatten(),
            &read[stop],
            &resolved.written.loops()[stop],
        ) {
            (Some(error), ..) => (validation_refusal(error, &resolved.written), None),
            (None, Err(short), at) => (
                NodeErrorKind::ProfileReplay {
                    loop_: at.loop_(),
                    member: Box::new(at.member().clone()),
                    error: short.refused.clone(),
                },
                Some(stop),
            ),
            (None, Ok(_), _) => unreachable!("the loop at {stop} is one that did not close"),
        };
        Err(Box::new(StepsRefused {
            kind,
            stop,
            loops: (read.into_iter().zip(&resolved.loops))
                .map(|(one, steps)| super::WrittenLoop::of(one, steps))
                .collect(),
        }))
    });
    let decided = unpinned(elaborated.recorded());
    let (replay_records, emitted, validated_f64, canonical) = elaborated.splice()?;
    let naming = anchor::validated_naming(&canonical);
    let pieces = super::ProfilePieces::publish(&naming, &replay_records, &resolved.written, ids);
    Ok(ProfilePre {
        validated_f64,
        lines_f64: PieceLines::of(&emitted, &resolved.written, ids),
        naming,
        pieces,
        structure: profile::ProfileStructure {
            replay: replay_records,
            canonical,
        },
        written: resolved.written.clone(),
        decided,
    })
}

/// **A profile's or a path's program refused by its f64 pass**
/// ([`prepare_profile`], [`prepare_path`]).
pub(crate) struct StepsRefused {
    /// The refusal.
    pub kind: NodeErrorKind,
    /// The kernel loop a replay's refusal is about.
    stop: Option<usize>,
    /// Each kernel loop, as far as it draws.
    loops: Vec<super::WrittenLoop>,
}

impl StepsRefused {
    /// **A program some loop of which did not resolve**, `kind`: each
    /// loop of `loops` read on its own, one that did not resolve (`Err`)
    /// as the steps before the one that stops it draw
    /// ([`super::WrittenLoop::Unresolved`]). Read aside, since the
    /// refusal decided none of them.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: the loops a failed node draws for its refusal's payload are made aside; the refusal decided none of them"
    )]
    pub(crate) fn unresolved(
        kind: NodeErrorKind,
        loops: Vec<crate::program::LoopResolved>,
        tol: Tol,
    ) -> Self {
        let loops = geom_core::k_stats::sealed(|| {
            (loops.into_iter())
                .map(|steps| match steps {
                    Ok(steps) => super::WrittenLoop::of(read_loop(&steps, tol), &steps),
                    Err(short) => super::WrittenLoop::Unresolved {
                        drawn: profile::path::prefix::drawable_prefix(
                            &short.steps,
                            short.steps.len(),
                            tol,
                        )
                        .prefix,
                        anchor: short.anchor,
                    },
                })
                .collect()
        })
        .dropped_under("F83");
        Self {
            kind,
            stop: None,
            loops,
        }
    }

    /// **What the refused program wrote, as far as it got**
    /// ([`super::WrittenLoops`]), and the refusal: its loops on the frame
    /// `on` carried over their reach, which `at_f64` gives at `f64`, and
    /// the places the refusal names on them ([`super::WrittenPlace`]).
    /// `None` where the frame does not carry the loops. Called on the
    /// first-pass lane only ([`super::ProfileLane::is_first_pass`]).
    ///
    /// The frame is carried aside: drawing the loops decides nothing for
    /// the node.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: the frame a failed node's loops are drawn on is carried aside; the refusal did not decide it"
    )]
    pub(crate) fn written<T: crate::mate::SolveScalar>(
        self,
        on: Option<trace::OnFrame<T>>,
        tol: Tol,
        at_f64: impl Fn(&RigidMotion<T>) -> Option<RigidMotion<f64>>,
    ) -> (NodeErrorKind, Option<super::WrittenLoops>) {
        use super::{WrittenLoop, WrittenPlace};
        let Self { kind, stop, loops } = self;
        let places = |error: &profile::ProfileError| {
            let places = error.places();
            (places.segments.into_iter().map(WrittenPlace::Segment))
                .chain(places.loops.into_iter().map(WrittenPlace::Loop))
                .collect()
        };
        let named: Vec<WrittenPlace> = match &kind {
            NodeErrorKind::Profile(error) => places(error),
            NodeErrorKind::RepeatedProfile { error, .. } => places(error),
            NodeErrorKind::ProfileReplay { .. } => {
                stop.map(WrittenPlace::Stop).into_iter().collect()
            }
            // A resolve refusal is at the loops that did not resolve.
            _ => (loops.iter().enumerate())
                .filter(|(_, lp)| matches!(lp, WrittenLoop::Unresolved { .. }))
                .map(|(at, _)| WrittenPlace::Stop(at))
                .collect(),
        };
        let frame = geom_core::k_stats::sealed(|| match on {
            None => Some(None),
            Some(on) => {
                let carried = on
                    .carrying(Ok(Reached::exactly(written_reach(&loops))), tol)
                    .ok()?;
                Some(Some(at_f64(carried.map())?))
            }
        })
        .dropped_under("F83");
        let written = frame.map(|frame| super::WrittenLoops {
            frame,
            loops,
            named,
        });
        (kind, written)
    }
}

/// How far from the profile's origin its written loops reach, bounded
/// above (each point's `|x| + |y|`): every vertex, every arc's and
/// ellipse arc's carrier whole, and a cut loop's anchor.
fn written_reach(loops: &[super::WrittenLoop]) -> f64 {
    let point = |p: geom_core::Point2<f64>| p.x.abs() + p.y.abs();
    let of = |vertices: &[geom_core::Point2<f64>],
              curves: Vec<Option<profile::path::prefix::Curved>>| {
        (vertices.iter().map(|&p| point(p)))
            .chain((curves.into_iter().flatten()).map(|c| point(c.centre()) + c.reach().abs()))
            .fold(0.0, f64::max)
    };
    let reach = |lp: &super::WrittenLoop| match lp {
        super::WrittenLoop::Closed(lp) => {
            of(lp.vertices(), profile::path::prefix::leaving_arcs(lp))
        }
        super::WrittenLoop::Cut { drawn, anchor }
        | super::WrittenLoop::Unresolved { drawn, anchor } => (drawn.iter())
            .map(|p| of(&p.drawn.vertices(), p.drawn.arcs()))
            .chain(anchor.map(point))
            .fold(0.0, f64::max),
    };
    loops.iter().map(reach).fold(0.0, f64::max)
}

/// A program's kernel loops resolved at the nominal, with a profile's
/// written-address map: what the content key reads
/// ([`OpInput::resolved_program`]).
pub(crate) type KeyedProgram<'a> = (&'a [Vec<profile::Step<f64>>], Option<&'a crate::WrittenAt>);

/// **Validation's refusal as the node's**: as it stands where every
/// kernel loop is its written loop drawn once, and otherwise with the
/// written address of each kernel loop it names
/// ([`NodeErrorKind::RepeatedProfile`]).
fn validation_refusal(error: profile::ProfileError, written: &crate::WrittenAt) -> NodeErrorKind {
    if written.is_identity() {
        return NodeErrorKind::Profile(error);
    }
    let at = kernel_loops_named(&error)
        .into_iter()
        .filter_map(|kernel| {
            let at = written.loop_(kernel)?;
            Some((
                crate::program::program_index(kernel),
                at.loop_(),
                at.member().clone(),
            ))
        })
        .collect();
    NodeErrorKind::RepeatedProfile {
        error: Box::new(error),
        at,
    }
}

/// The kernel loops `error` names, ascending
/// ([`profile::validate::ErrorPlaces::loops_touched`]).
fn kernel_loops_named(error: &profile::ProfileError) -> Vec<usize> {
    error.places().loops_touched()
}

/// **What a guided second pass decides at `f64` over the nominal**: the
/// first pass's decisions less those guidance pins
/// ([`profile::validate::PINNED_UNDER_GUIDANCE`]), each mark kept in its place
/// among the verdicts that stay.
fn unpinned(all: &geom_core::k_stats::Recorded) -> geom_core::k_stats::Recorded {
    let pinned =
        |name: geom_core::Predicate| profile::validate::PINNED_UNDER_GUIDANCE.contains(&name);
    let kept_before = |k: usize| {
        all.verdicts[..k.min(all.verdicts.len())]
            .iter()
            .filter(|v| !pinned(v.predicate))
            .count()
    };
    geom_core::k_stats::Recorded {
        verdicts: (all.verdicts.iter())
            .filter(|v| !pinned(v.predicate))
            .copied()
            .collect(),
        escalations: (all.escalations.iter())
            .filter(|e| !pinned(e.predicate()))
            .copied()
            .collect(),
        marks: (all.marks.iter())
            .map(|m| geom_core::k_stats::Mark {
                before: kept_before(m.before),
                ..*m
            })
            .collect(),
    }
}

/// **A path's f64 precompute**, [`PathPre`]: [`prepare_profile`]'s
/// replay for the one chain a path's program holds, as a path
/// ([`read_path`]), its decisions logged as the
/// node's own. A path is not validated as a region, so the replay is
/// the whole of it.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the f64 pass's recording is read for its decisions and spliced whole"
)]
pub(crate) fn prepare_path(
    resolved: &crate::ResolvedProgram<f64>,
    ids: &[Vec<crate::StepId>],
    tol: Tol,
) -> Result<PathPre, Box<StepsRefused>> {
    let steps = one_chain(&resolved.loops);
    let [written] = resolved.written.loops() else {
        unreachable!("a path's one chain lowers to one kernel loop")
    };
    let replayed = geom_core::k_stats::sealed(|| {
        read_path(steps, tol).map_err(|short| {
            Box::new(StepsRefused {
                kind: NodeErrorKind::ProfileReplay {
                    loop_: 0,
                    member: Box::default(),
                    error: short.refused,
                },
                stop: Some(0),
                loops: vec![super::WrittenLoop::Cut {
                    drawn: short.prefix,
                    anchor: profile::path::prefix::loop_anchor(steps),
                }],
            })
        })
    });
    let decided = unpinned(replayed.recorded());
    let (chain_f64, structure) = replayed.splice()?;
    Ok(PathPre {
        chain_f64,
        pieces: super::ProfilePieces::of_path(&structure, written, ids),
        structure,
        written: written.clone(),
        decided,
    })
}

/// **A path's f64 pass**, read by its lane pass ([`run_op`]'s path arm).
pub(crate) struct PathPre {
    /// The chain the f64 pass lowered.
    pub chain_f64: profile::PlanarChain<f64>,
    /// The discrete decisions it made, which the lane's guided replay
    /// consumes and re-verifies at its own scalar.
    pub structure: profile::ReplayStructure,
    /// The piece each of its legs is.
    pub pieces: super::ProfilePieces,
    /// Where its kernel steps were written, which a lane refusal names
    /// its step by.
    pub written: crate::LoopWrittenAt,
    /// What the second pass logs at `f64` over the nominal
    /// ([`unpinned`]), logged in its place where it is skipped.
    pub decided: geom_core::k_stats::Recorded,
}

/// The one chain a path's resolved program holds.
fn one_chain<T: geom_core::Real>(resolved: &[Vec<profile::Step<T>>]) -> &[profile::Step<T>] {
    let [steps] = resolved else {
        unreachable!(
            "a path's program holds {} loops: the edit and load doors admit one chain \
             (`ProfilePayload::path_fault`)",
            resolved.len()
        )
    };
    steps
}

/// A loop's guided replay refused at the lane scalar
/// ([`NodeErrorKind::ProfileLaneReplay`]): the consumed decision, where
/// the record was the wall.
fn lane_replay_refusal<T: geom_core::Real>(
    at: &crate::LoopWrittenAt,
    error: &profile::ReplayError<T>,
) -> NodeErrorKind {
    // A refusal names the written step by the lane's own map.
    NodeErrorKind::ProfileLaneReplay {
        loop_: at.loop_(),
        member: Box::new(at.member().clone()),
        step: at.written_point(error.step()) as usize,
        structure: match &error.kind {
            profile::ReplayErrorKind::Path(source) => match source.refusal() {
                profile::PathError::Structure(r) => Some(r.clone()),
                _ => None,
            },
            profile::ReplayErrorKind::Transition { .. } => None,
        },
    }
}

/// The lift's SECOND PASS (M10-P PP1/PP5): the same program, `resolved`
/// at the lane scalar (`eval_node`), elaborated there, GUIDED by pass
/// 1's record.
///
/// This is where a profile parameter reaches the lane, over the
/// evaluation's own environment ([`LaneEnv::params`]) — a `Dual` seed
/// on a fillet radius carries its tangent to the vertex it moves, a
/// parameter over a span of width (at `Sym<Interval>`) widens the loop
/// it describes — while structure
/// stays exactly what the f64 pass chose.
///
/// The naming is pass 1's verbatim (PP4): names are canonical indices,
/// and the canonical permutation they hang off is pinned by the record,
/// so `T`-valued geometry changes no name.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
pub(crate) fn lane_profile<T: geom::StoresFoot + geom_core::Bounds>(
    resolved: &crate::ResolvedProgram<T>,
    ids: &[Vec<crate::node::StepId>],
    plane: profile::SketchPlane<T>,
    pre: &ProfilePre,
    tol: Tol,
) -> Result<(profile::ValidatedProfile<T>, PieceLines<T>), NodeErrorKind> {
    let kernel_loops = resolved.loops.iter().zip(resolved.written.loops());
    let mut loops = Vec::with_capacity(resolved.loops.len());
    let mut emitted = Vec::with_capacity(resolved.loops.len());
    for (li, (steps, at)) in loop_coordinates(resolved.loops.len())?.zip(kernel_loops) {
        let Some(record) = pre.structure.replay.get(li as usize) else {
            unreachable!(
                "the f64 pass recorded {} loops and the lane resolves kernel loop {li}: both \
                 lower the one program the one way, one entry per kernel loop",
                pre.structure.replay.len()
            )
        };
        let (lp, pieces) = profile::path::program::replay_guided_emitting(steps, record, tol)
            .map_err(|error| lane_replay_refusal(at, &error))?;
        loops.push(lp);
        emitted.push(pieces);
    }
    let validated = profile::ConstructedProfile::new(plane, loops)
        .validate_guided(tol, &pre.structure.canonical)
        .map_err(|error| validation_refusal(error, &resolved.written))?;
    Ok((validated, PieceLines::of(&emitted, &resolved.written, ids)))
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_profile<
    T: crate::mate::SolveScalar + geom::StoresFoot + geom_core::Bounds + super::ProfileLane,
>(
    id: RecipeNodeId,
    program: &ProfileProgram,
    pre: &ProfilePre,
    form: &ProfileForm<T>,
    (frame, frame_datum): (Option<trace::OnFrame<T>>, Option<RecipeNodeId>),
    tol: Tol,
) -> Result<Arc<ProfileValue<T>>, NodeErrorKind> {
    let plane = profile::SketchPlane::xy();
    let (validated, lines) = match form {
        // The first pass's validated form is the value, on the
        // profile's own `xy`, and the node logs what the second pass it
        // skips decides.
        ProfileForm::FirstPass(first, lines) => {
            geom_core::k_stats::relog(&pre.decided);
            (first.clone().on_plane(plane), lines.clone())
        }
        ProfileForm::Lane(resolved) => lane_profile::<T>(resolved, &program.ids, plane, pre, tol)?,
    };
    // The profile stands in the frame it is drawn on, carried over its
    // own loops' reach.
    let frame = frame
        .map(|on| {
            let reach = super::anchor::loops_reach(&validated, id);
            on.carrying(reach, tol)
        })
        .transpose()?;
    Ok(Arc::new(ProfileValue {
        validated,
        naming: pre.naming.clone(),
        written: pre.written.clone(),
        pieces: pre.pieces.clone(),
        lines,
        edge_radii: edge_radii(program, pre),
        frame,
        frame_datum,
    }))
}

/// **The per-edge radius expressions, in the sweep's own indexing** —
/// `ProfileProgram::segment_radii`'s answer laid out per CANONICAL loop
/// and segment, which is what a wall record is keyed by.
///
/// The door already answers in canonical positions, so this is a
/// lookup by position `(l, k)`; nothing here re-derives a permutation.
///
/// **A refusal here is the evaluation contradicting itself**: the
/// records were minted from this program by the same pre-pass, so no
/// document can reach one and no caller can repair it. It is a kernel
/// bug observed in a branch — `unreachable!`'s job (D9 row 4).
fn edge_radii(program: &ProfileProgram, pre: &ProfilePre) -> Vec<Vec<Option<crate::var::VarId>>> {
    pre.naming
        .loops
        .iter()
        .enumerate()
        .map(|(canonical_loop, anchor)| {
            let kernel = anchor.kernel_loop as usize;
            let Some(at) = pre.written.loop_(kernel) else {
                unreachable!(
                    "the anchor names kernel loop {kernel} and the pre-pass's map has {} \
                     loops, though both were made from one resolution",
                    pre.written.loops().len()
                )
            };
            let by_program_segment = program
                .kernel_segment_radii(&pre.structure, kernel, at)
                .unwrap_or_else(|e| {
                    unreachable!(
                        "this profile's structure record was minted from this one \
                         program by one pre-pass, so the record \
                         describes THIS program — its steps, its segments and its \
                         radius arguments. Kernel loop {kernel} is answered from a record \
                         that does not: {e}"
                    )
                });
            (0..anchor.len)
                .map(|k| {
                    let want = super::CanonicalSegment {
                        loop_index: u32::try_from(canonical_loop)
                            .unwrap_or_else(|_| unreachable!("a profile's loop count fits in u32")),
                        segment: k,
                    };
                    // FIRST match: one segment carries at most one
                    // emission, because each arc's bulge is set once
                    // (`no_two_emissions_of_one_loop_name_the_same_segment`,
                    // `crates/profile/tests/path_program.rs`).
                    by_program_segment
                        .iter()
                        .find(|(e, _)| *e == want)
                        .map(|(_, var)| **var)
                })
                .collect()
        })
        .collect()
}

/// **The profile-operand verbs' ONE lowering**, driven by the verb's
/// correspondence ([`crate::verbs::sweep`]) rather than written twice.
///
/// It shares a SHAPE with `wire_blend` and `wire_subtract` — build the
/// verb, run it through its own door, read the birth record, emit
/// names — but no code, because the operand differs at every step.
///
/// The verb ARGUMENTS come in already resolved: a revolve's axis is a
/// line in its profile's own 2-D coordinates, with an angle classified
/// full or partial under a document-layer refusal. That is what the document MEANS, not a verb
/// parameter, so each node's arm resolves it and this body takes over
/// from the built verb.
///
/// # What it writes
///
/// The body and the name table (profile refs in canonical numbering).
/// The body stands in the profile's frame, moved by `lift` there where
/// it is lifted ([`super::ProfileValue::lifted`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_swept<T: crate::mate::SolveScalar + geom_core::Bounds + topo::AtRestPolicy, A, P, R>(
    verb: &crate::verbs::sweep::ProfileVerb<T, A, P, R>,
    args: A,
    id: RecipeNodeId,
    profile: RecipeNodeId,
    results: &View<'_, T>,
    tol: Tol,
    lift: Option<Vec3<T>>,
) -> OpResult<T> {
    let vp = operand(results, profile, super::family::PROFILE, |v| {
        match &v.payload {
            ValuePayload::Profile(vp) => Some(vp),
            _ => None,
        }
    })?;
    let payload = (verb.build)(args);
    let bundle = (verb.run)(&payload, &vp.validated, tol)
        .map_err(|e| sweep_refused(verb_refused(e), &vp.pieces))?;
    // Eager N4 emission, BEFORE the structural handoff is taken apart.
    let out = (verb.read)(id, bundle, &vp.pieces)?;
    let body = Arc::new(out.body);
    // A lifted sweep stands `by` from its profile, a placement
    // of its own, so it asks where it stands as a placed copy does.
    let framed = match lift {
        None => vp.framed(body, id, tol)?,
        Some(by) => vp
            .lifted(body, by, id, tol)?
            .asked_where_it_stands(super::StoodBy::Lift, tol)?,
    };
    Ok(OpOut::plain(ValuePayload::Body(framed), out.table))
}

/// **Extrudes a profile by a signed depth, leaning by its slides**
/// (`Node::Extrude`) — the translation its slots come to
/// ([`slots::translation`]), and the generic lowering from there. The
/// sweep takes a depth that is a size and refuses one that is not
/// definitely positive; on its verdict that the depth is definitely
/// negative, the extrude is the sweep back up from its far end: by the
/// translation reversed, from a start cap standing the whole translation
/// from the profile. Its zero and its band are the sweep's to refuse.
///
/// `straight` is [`slots::runs_along_its_normal`]'s answer: the sweep is
/// then given no slide, and a slide that only comes to zero is given.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_extrude<T: crate::mate::SolveScalar + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    straight: bool,
    profile: RecipeNodeId,
    results: &View<'_, T>,
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let by = declared(slots::translation(vals), SlotId::Distance);
    let verb = crate::verbs::sweep::extrude();
    match wire_swept(&verb, (by, straight), id, profile, results, tol, None) {
        Err(NodeErrorKind::Extrude(sweep::ExtrudeError::NegativeDepth { .. })) => {
            let back = Vec3::zero() - by;
            wire_swept(&verb, (back, straight), id, profile, results, tol, Some(by))
        }
        swept => swept,
    }
}

/// **Revolves a profile about an axis line written in its own plane**
/// — the document semantics (the axis slots, the full-vs-partial
/// classification), and the generic lowering from there. The axis's
/// lift, the node's `axis` output, is read by the pose evaluator.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_revolve<T: crate::mate::SolveScalar + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    doc: &crate::doc::Doc<ProfileProgram>,
    (axis, axis_results): (crate::VarId, &View<'_, T>),
    profile: RecipeNodeId,
    results: &View<'_, T>,
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    operand(results, profile, super::family::PROFILE, |v| {
        matches!(v.payload, ValuePayload::Profile(_)).then_some(())
    })?;
    // The kernel's `RevolveAxis` and the line are both in the profile's
    // own 2-D coordinates, so the wiring is the identity.
    let axis2 = turned_axis(doc, axis, axis_results, vals)?;
    let b = band(tol)?;
    // Kernel contract: exactly-full must SAY Full. Anything else wires
    // Partial and the kernel's own classification rules on it.
    let angle = slot_scalar(vals, SlotId::RevolveAngle);
    let revolution = match turns_off(EvalRead::RevolveFullTurn, angle, T::tau(), b)? {
        Sign::Zero => Revolution::Full,
        _ => Revolution::Partial(angle),
    };
    wire_swept(
        &crate::verbs::sweep::revolve(),
        (axis2, revolution),
        id,
        profile,
        results,
        tol,
        None,
    )
}

/// The spine frame and window a tube door takes: the tube's own
/// coordinates, and its slots.
///
/// The RESOLUTION is shared by the two tube arms; each then calls its
/// own public door. This layer decides nothing: the window and wall
/// verdicts stay the door's own; a check here would be a weaker second
/// opinion.
struct TubeArgs<T: geom_core::Real> {
    frame: geom_core::RigidMotion<T>,
    major_radius: T,
    window: sweep::TubeWindow<T>,
    minor_radius: T,
}

fn tube_args<T: Decide>(window: &crate::node::TubeWindow, vals: &SlotValues<T>) -> TubeArgs<T> {
    TubeArgs {
        frame: RigidMotion::identity(),
        major_radius: slot_scalar(vals, SlotId::TubeMajorRadius),
        window: match window {
            crate::node::TubeWindow::Full => sweep::TubeWindow::Full,
            crate::node::TubeWindow::Arc { .. } => sweep::TubeWindow::Arc {
                t0: slot_scalar(vals, SlotId::TubeWindowStart),
                t1: slot_scalar(vals, SlotId::TubeWindowEnd),
            },
        },
        minor_radius: slot_scalar(vals, SlotId::TubeMinorRadius),
    }
}

/// **A solid tube** — `sweep::tube_along_arc` (RECIPE-DOORS D4 as
/// revised).
///
/// # Naming: the revolve template applies WHOLESALE
///
/// [`names::name_revolve`] reads only the `Revolved<T>` maps and the
/// pieces it names them by, never the profile that produced them, and
/// the tube doors return a `Revolved<T>` from the same machinery. So a
/// tube is named with NO new `RoleSeg` variants, spelled with the
/// section's structural locators ([`tube_pieces`]).
fn wire_tube<T: Decide + topo::AtRestPolicy>(
    id: RecipeNodeId,
    window: &crate::node::TubeWindow,
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let a = tube_args(window, vals);
    let built = sweep::tube_along_arc(a.frame, a.major_radius, a.window, a.minor_radius, tol)
        .map_err(|e| NodeErrorKind::Tube(Box::new(e)))?;
    let table =
        names::name_revolve(id, &built, &tube_pieces(&built)).map_err(NodeErrorKind::Naming)?;
    Ok(OpOut::plain(
        ValuePayload::Body(super::Framed::own_leaf(Arc::new(built.body))),
        table,
    ))
}

/// **A tube's section, named structurally**: the door builds the
/// outer circle (and a hollow tube's bore) itself, so each piece is
/// named by its place in that construction under the tube node
/// (`names/README.md`, "N1, the profile pieces") — the shape the node
/// kind fixes, which nothing can renumber.
fn tube_pieces<T: topo::AtRestPolicy + Decide>(built: &sweep::Revolved<T>) -> super::ProfilePieces {
    let counts: Vec<usize> = built.rims.iter().map(Vec::len).collect();
    super::ProfilePieces::section(&counts)
}

/// **A hollow tube** — `sweep::tube_along_arc_hollow`, the OTHER
/// public door.
///
/// The wall crosses to it unexamined: its three verdicts are decided
/// kernel-side, and the last (the gap between the radii the body would
/// STORE) is about stored numbers this layer cannot see.
///
/// Naming is [`wire_tube`]'s: the cavity shell is the revolve's own
/// hole-loop vocabulary.
fn wire_hollow_tube<T: Decide + topo::AtRestPolicy>(
    id: RecipeNodeId,
    window: &crate::node::TubeWindow,
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let a = tube_args(window, vals);
    let wall = slot_scalar(vals, SlotId::TubeWall);
    let built =
        sweep::tube_along_arc_hollow(a.frame, a.major_radius, a.window, a.minor_radius, wall, tol)
            .map_err(|e| NodeErrorKind::Tube(Box::new(e)))?;
    let table =
        names::name_revolve(id, &built, &tube_pieces(&built)).map_err(NodeErrorKind::Naming)?;
    Ok(OpOut::plain(
        ValuePayload::Body(super::Framed::own_leaf(Arc::new(built.body))),
        table,
    ))
}

/// **The verb dispatch's one refusal translation**: this layer READS
/// the family off the refusal the `verbs` run door carried through,
/// rather than re-deriving which door it called.
///
/// Exhaustive over [`verbs::VerbError`] with no wildcard arm, so a new
/// refusal shape breaks here.
// sole-bounds: payload — lowers a verb's refusal into the scalar-free document vocabulary; its only
// bracket reads are the shell fold's below
fn verb_refused<T: geom_core::Bounds>(refusal: verbs::VerbError<T>) -> NodeErrorKind {
    match refusal {
        // An operand record a door's carry refuses is the node's, whichever
        // door carried it.
        verbs::VerbError::Blend(sweep::blend::BlendRefusal {
            error: sweep::blend::BlendError::Carry { refusal },
            ..
        })
        | verbs::VerbError::Split(topo::SplitError::Finish(topo::SplitFinishError::Carry {
            refusal,
        })) => NodeErrorKind::ContactCarry { refusal },
        // Every other blend refusal, and every boolean refusal, cites
        // entities of its operands, and only the operation that read
        // them holds their tables. So `wire_blend` and `subtract_from`
        // translate those refusals themselves and never pass them here,
        // as `subtract_from` already does for a placed operand's
        // `UnfinishedLeaf`.
        verbs::VerbError::Blend(refusal) => {
            unreachable!("a blend's refusal ({refusal:?}) is sited by the operation that ran it")
        }
        verbs::VerbError::Boolean(error) => {
            unreachable!("a boolean's refusal ({error:?}) is sited by the operation that ran it")
        }
        verbs::VerbError::Placed { operand, .. } => unreachable!(
            "a placed operand's refusal ({operand:?}) is raised by the operation that placed it"
        ),
        verbs::VerbError::Extrude(error) => NodeErrorKind::Extrude(error),
        verbs::VerbError::Revolve(error) => NodeErrorKind::Revolve(error),
        verbs::VerbError::Split(error) => NodeErrorKind::Split(error),
        verbs::VerbError::Shell(_) => unreachable!(
            "a shell's refusal is read in its operand's names where it is run (`wire_shell`)"
        ),
        verbs::VerbError::Draft(_) => unreachable!(
            "a draft's refusal is read in its operand's names where it is run (`wire_draft`)"
        ),
    }
}

/// **An extrude's or a revolve's refusal in the document's numbers**: a
/// loop the kernel counts among its validated profile's is said as the
/// loop the author wrote (`pieces`, the profile's). Any other refusal of
/// theirs names no loop.
fn sweep_refused(refusal: NodeErrorKind, pieces: &super::ProfilePieces) -> NodeErrorKind {
    let at = |l| pieces.written_loop(l);
    match refusal {
        NodeErrorKind::Extrude(e) => NodeErrorKind::Extrude(e.renumbered(&at)),
        NodeErrorKind::Revolve(e) => NodeErrorKind::Revolve(e.renumbered(&at)),
        other => other,
    }
}

/// **The unit a size stated for `slot` of `node` is a short number in**:
/// the length unit the refusal is told in ([`super::failure_notation`]).
/// Where nothing was written in one (an expression, in a node with no
/// other length) the refusal is told in the reader's working unit, which
/// no evaluation knows: the metre then, whose three figures are three
/// figures of the millimetre and the centimetre too.
fn size_unit(
    doc: &crate::doc::Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
) -> quantity::LengthUnit {
    match super::failure_notation(doc, node, Some((node, slot))).length {
        None => quantity::M,
        Some(unit) => unit.as_length().unwrap_or_else(|| {
            unreachable!("`failure_notation` chose {unit:?} among the length units")
        }),
    }
}

/// **The blend pair's ONE lowering**, driven by the verb's
/// correspondence ([`crate::verbs::blend`]) rather than written twice.
///
/// Constant-radius rolling-ball fillets and equal-setback flat
/// chamfers on a SELECTION of the target's edges. The correspondence
/// supplies what differs: the size slot and which verb to build.
///
/// # Refusals
///
/// The selection is resolved before this runs ([`select`]). Failure of
/// the op itself is [`NodeErrorKind::Blend`], carrying
/// the kernel's error unaltered; the input body is never passed
/// through, so a blend that did not happen reads as a failed node.
/// Where the run asks for remedies ([`super::EvalOptions::remedies`]), it
/// carries what builds in the request's place too
/// ([`verbs::Blend::what_builds`]), a size being a short number of the
/// unit the refusal is told in ([`size_unit`]).
/// An operand record the carry onto the blended body refuses is
/// [`NodeErrorKind::ContactCarry`].
///
/// # Naming
///
/// The emitter translates per-entity birth records into a FULL table,
/// never matching geometry. The role vocabulary is SHARED by the two
/// verbs; which node minted a strip tells a chamfer from a fillet
/// (RECIPE-DOORS D3).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
#[allow(clippy::too_many_arguments)] // `verb` is the correspondence that makes this one function
fn wire_blend<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    verb: &crate::verbs::blend::BlendVerb<T>,
    id: RecipeNodeId,
    selection: &Selected<topo::EdgeKey>,
    (doc, results, remedies): (
        &crate::doc::Doc<ProfileProgram>,
        &View<'_, T>,
        Option<&super::CancelToken>,
    ),
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let (target_read, target) = (selection.read, selection.at);
    if selection.ents.is_empty() {
        unreachable!("an edge set holds at least one name (`Select::fault`), one entity per name");
    }
    // It computes in its operand's frame.
    let operand = read_body(results, target)?;
    let body = operand
        .holding()
        .finished(tol)
        .map_err(NodeErrorKind::unfinished(target))?;
    let size = slot_scalar(vals, verb.slots.size_slot);
    let target_value = value_as(results, target, super::family::BODY)?;
    let target_table = read_table(target_value);
    // D9 order; the kernel refuses a repeated edge itself.
    let mut edges: Vec<topo::EdgeKey> = selection.ents.iter().map(|&(_, edge)| edge).collect();
    edges.sort_unstable();
    let blend = (verb.build)(edges, size);
    let out = blend
        .run(&body, tol)
        .map_err(|refusal| match (refusal, remedies) {
            (verbs::VerbError::Blend(refused), Some(cancel)) => {
                verbs::VerbError::Blend(blend.what_builds(
                    &body,
                    size_unit(doc, id, verb.slots.size_slot),
                    refused,
                    tol,
                    || cancel.is_canceled(),
                ))
            }
            (refusal, _) => refusal,
        })
        .map_err(|refusal| match refusal {
            // The kernel names its entities by key; the reader is told
            // each one's name in the operand's table, or that it has none.
            verbs::VerbError::Blend(sweep::blend::BlendRefusal { verb, error })
                if !matches!(error, sweep::blend::BlendError::Carry { .. }) =>
            {
                let site = super::site::read(error.site(), |()| {
                    super::site::Side::of_input(target_read, 0, &target_table, &body)
                });
                NodeErrorKind::Blend {
                    verb,
                    error,
                    site: super::Site::of(site),
                }
            }
            other => verb_refused(other),
        })?;
    let table = names::name_blend(id, target, (&target_table, &body), &out.body, &out.record)
        .map_err(NodeErrorKind::Naming)?;
    let inputs = crate::coincide::RowInputs {
        a: (target_read, &target_table),
        b: None,
        tool: None,
    };
    let groups = grouped_past(target_value, &operand, &out.made);
    OpOut::plain(
        ValuePayload::Body(
            super::Framed::in_frame(Arc::new(out.body), operand.frame().clone()).grouped(groups),
        ),
        table,
    )
    .holding(
        super::Citing::Own,
        vec![crate::coincide::CitedInput::Read(target_read)],
    )
    .recording(&out.coincidences, &inputs)?
    .reading_made(doc, id, vec![out.made])
}

/// **The groups of what a door that reads the cells it made hands back**
/// ([`super::framed::groups_past`]): `read` what its gate read, `operand`
/// its operand, which `value` holds.
fn grouped_past<T: topo::AtRestPolicy + Decide>(
    value: &super::NodeValue<T>,
    operand: &super::Framed<T>,
    read: &topo::MadeRead,
) -> Option<Arc<super::framed::SolidGroups>> {
    if read.descent.is_empty() {
        return None;
    }
    let decided = super::DecidedPairs::of(value.carry.censused, operand);
    super::framed::groups_past(&read.descent, &decided).map(Arc::new)
}

/// **The shell's lowering**: build the kernel verb over the body `target`
/// reads and `open`, the resolved faces and their mode or `None` for the
/// sealed hollow; run it through the seat's shell door; emit names from
/// the birth record under THIS node's id. The thickness slot is the one its
/// join names ([`crate::verbs::shell::SHELL_SLOTS`]).
///
/// # Refusals
///
/// The open faces are resolved before this runs ([`select`]). Failure of
/// the op itself is [`NodeErrorKind::Shell`]; the input body is never passed through. A
/// scalar that cannot form the door's call at all — a dual — refuses
/// [`NodeErrorKind::ShellLaneUnsupported`]. The operand is taken through
/// the one taker door ([`super::Held::finished`]): a finished body as it
/// is, a leaf finished there at the box scalars, which refuses
/// [`NodeErrorKind::UnfinishedLeaf`] naming the operand.
///
/// # Naming
///
/// The record is written by the doors as they act; the emitter
/// translates every row.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_shell<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (target_read, target): (crate::VarId, RecipeNodeId),
    open: Option<topo::Opening>,
    (doc, results): (&crate::doc::Doc<ProfileProgram>, &View<'_, T>),
    vals: &SlotValues<T>,
    tol: Tol,
    allowance: geom_core::WorkAllowance,
) -> OpResult<T> {
    // It computes in its operand's frame.
    let operand = read_body(results, target)?;
    let body = operand
        .holding()
        .finished(tol)
        .map_err(NodeErrorKind::unfinished(target))?;
    let thickness = slot_scalar(vals, crate::verbs::shell::SHELL_SLOTS.size_slot);
    let target_value = value_as(results, target, super::family::BODY)?;
    let target_table = read_table(target_value);
    let built = verbs::Shell { thickness, open };
    // A scalar that may not certify has no shell door and refuses here
    // rather than at an unvalidated hollow.
    let door = <T as topo::AtRestPolicy>::shell_door()
        .ok_or(NodeErrorKind::ShellLaneUnsupported { scalar: T::NAME })?;
    let out = built
        .run_shell(&body, tol, allowance, door)
        .map_err(|refusal| match refusal {
            verbs::VerbError::Shell(error) => match *error {
                topo::ShellError::Carry { refusal } => NodeErrorKind::ContactCarry { refusal },
                error => {
                    let cited = error.site().into_iter().map(|key| topo::SiteEntry {
                        side: (),
                        key,
                        point: None,
                    });
                    let site = super::site::read(cited.collect(), |()| {
                        super::site::Side::of_input(target_read, 0, &target_table, &body)
                    });
                    // The kernel's error is generic over the lane scalar and
                    // the node's is scalar-free, so it crosses as a total
                    // fold at the lane's `f64` witness.
                    NodeErrorKind::Shell {
                        error: Box::new(crate::verbs::shell::fold_shell_error_at(error)),
                        site: super::Site::of(site),
                    }
                }
            },
            other => verb_refused(other),
        })?;
    let (body, need, made) = (out.body, out.need, out.made);
    let groups = grouped_past(target_value, &operand, &made);
    let table = names::name_shell(id, target, &target_table, &body, &out.record)
        .map_err(NodeErrorKind::Naming)?;
    OpOut::plain(
        ValuePayload::Body(
            super::Framed::in_frame(Arc::new(body), operand.frame().clone()).grouped(groups),
        ),
        table,
    )
    .needing(need)
    .holding(
        super::Citing::Own,
        vec![crate::coincide::CitedInput::Read(target_read)],
    )
    .reading_made(doc, id, vec![made])
}

/// **The draft's lowering**: the walls, the neutral plane and the pull
/// read into the operand's frame, the verb run through the seat's draft
/// door, and the operand's names handed on (DR5: a draft makes no cell). What
/// the door read of the cells it changed against the operand's other solids is
/// kept as [`wire_shell`]'s is.
///
/// # Refusals
///
/// The walls are resolved before this runs ([`select`]). A failure of the
/// op is [`NodeErrorKind::Draft`], each cell it cites read in the
/// operand's table. No selection here is empty: the document's doors
/// refuse one. An operand record the carry refuses is [`NodeErrorKind::ContactCarry`],
/// and a scalar that cannot form the door's call refuses
/// [`NodeErrorKind::DraftLaneUnsupported`]. The operand is taken as
/// [`wire_shell`] takes it.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_draft<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    walls: &Selected<topo::FaceKey>,
    (neutral, pull): (pose::Posed<T>, pose::Posed<T>),
    (doc, results): (&crate::doc::Doc<ProfileProgram>, &View<'_, T>),
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let (target_read, target) = (walls.read, walls.at);
    // It computes in its operand's frame, its plane and pull read into it.
    let operand = read_body(results, target)?;
    let body = operand
        .holding()
        .finished(tol)
        .map_err(NodeErrorKind::unfinished(target))?;
    let b = band(tol)?;
    let neutral = neutral.read_into(operand.frame(), b)?;
    let PoseValue::Plane { normal, offset } = neutral else {
        unreachable!(
            "the door admits a plane alone at a draft's neutral plane, not {}",
            neutral.kind()
        )
    };
    let pull = pull.read_into(operand.frame(), b)?;
    let Some(along) = pull.heading() else {
        unreachable!(
            "the door admits a direction or an axis at a draft's pull, not {}",
            pull.kind()
        )
    };
    let target_value = value_as(results, target, super::family::BODY)?;
    let table = read_table(target_value);
    // The order the walls were picked in means nothing to a draft, so the
    // kernel reads them in key order, whose first refusal is one refusal.
    let mut faces: Vec<topo::FaceKey> = walls.ents.iter().map(|&(_, face)| face).collect();
    faces.sort_unstable();
    let built = verbs::Draft {
        walls: faces,
        draft: topo::Draft {
            pull: along,
            neutral: topo::NeutralPlane {
                origin: PoseValue::plane_foot(normal, offset),
                normal,
            },
            angle: slot_angle(vals, crate::verbs::draft::DRAFT_SLOTS.size_slot),
        },
    };
    let door = <T as topo::AtRestPolicy>::draft_door()
        .ok_or(NodeErrorKind::DraftLaneUnsupported { scalar: T::NAME })?;
    let out = built
        .run_draft(&body, tol, door)
        .map_err(|refusal| match refusal {
            verbs::VerbError::Draft(error) => match *error {
                topo::DraftError::Carry { refusal } => NodeErrorKind::ContactCarry { refusal },
                error => {
                    let cited = error.site().into_iter().map(|key| topo::SiteEntry {
                        side: (),
                        key,
                        point: None,
                    });
                    let site = super::site::read(cited.collect(), |()| {
                        super::site::Side::of_input(target_read, 0, &table, &body)
                    });
                    NodeErrorKind::Draft {
                        error: Box::new(crate::verbs::draft::fold_draft_error_at(error)),
                        site: super::Site::of(site),
                    }
                }
            },
            other => verb_refused(other),
        })?;
    let table = names::name_copy(id, &table, &[&out.body]).map_err(NodeErrorKind::Naming)?;
    let groups = grouped_past(target_value, &operand, &out.made);
    OpOut::plain(
        ValuePayload::Body(
            super::Framed::in_frame(Arc::new(out.body), operand.frame().clone()).grouped(groups),
        ),
        table,
    )
    .holding(
        super::Citing::Own,
        vec![crate::coincide::CitedInput::Read(target_read)],
    )
    .reading_made(doc, id, vec![out.made])
}

/// **The direction a claim about a mould pulls along**, its datums read
/// over the body the claim is of, `of`, as a draft's are: the body is
/// claimed as it stands, so a turn of the pull leans each face once.
///
/// # Errors
///
/// As [`pose::eval_posed`] and [`carries_datums`].
fn claimed_pull<T: Decide + topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    reads: &Reads<'_, T>,
    (pull, of): (crate::pose::RoleRead<crate::VarId>, RecipeNodeId),
    results: &View<'_, T>,
    params: &crate::expr::VarEnv<T>,
    tol: Tol,
) -> Result<pose::Posed<T>, NodeErrorKind> {
    let slot = crate::OperandSlot::Pull;
    let b = band(tol)?;
    let stand = read_stand(results, of)?;
    let view = reads.view(slot);
    let along = pose::eval_posed(doc, &view, slot, pull, params, tol)?;
    let body_reach = |about| copy_reach(stand, of, about, b);
    carries_datums(doc, &view, pull, body_reach, false, tol)?;
    Ok(along)
}

/// The heading of a claim's pull in the frame of the body it is of.
fn heading_into<T: Decide + topo::AtRestPolicy>(
    pull: pose::Posed<T>,
    operand: &super::Framed<T>,
    b: Band,
) -> Result<geom_core::UnitVec3<T>, NodeErrorKind> {
    let pull = pull.read_into(operand.frame(), b)?;
    Ok(pull.heading().unwrap_or_else(|| {
        unreachable!(
            "the door admits a direction or an axis at a claim's pull, not {}",
            pull.kind()
        )
    }))
}

/// **An answer that leaves the node's log as it needs to stand**: one that
/// decided rests on nothing it left open on the way, so those escalations
/// are superseded; one that did not decide leaves them, which is what a
/// subdivision of the parameter box reads.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: one claim answered by the kernel: superseded where it is decided, spliced where it is not"
)]
fn claimed<R>(ask: impl FnOnce() -> R, decided: impl FnOnce(&R) -> bool) -> R {
    geom_core::k_stats::sealed(ask).splice_where(|answer| !decided(answer))
}

/// **A release's lowering** ([`topo::releases_along`]), asked in the frame
/// of the body `of` answers.
///
/// # Refusals
///
/// A body that is ∅ or not finished, as any reader of one.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_releases<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    of: RecipeNodeId,
    pull: pose::Posed<T>,
    results: &View<'_, T>,
    tol: Tol,
) -> OpResult<T> {
    let operand = read_body(results, of)?;
    let body = operand
        .holding()
        .finished(tol)
        .map_err(NodeErrorKind::unfinished(of))?;
    let b = band(tol)?;
    let pull = heading_into(pull, &operand, b)?;
    let verdict = match <T as topo::AtRestPolicy>::release_door() {
        Some(door) => {
            let answer = claimed(
                || topo::ReleaseDoorOf::releases_along(door, &body, pull, b, tol),
                |answer| !matches!(answer, topo::Release::NotDecided { .. }),
            );
            let table = read_table(value_as(results, of, super::family::BODY)?);
            let told = crate::mould::ClaimedBody {
                operand: &operand,
                table: &table,
                body: &body,
            };
            told.release(answer)
        }
        None => crate::mould::ReleaseVerdict::NeedsCertifyingLane { scalar: T::NAME },
    };
    Ok(OpOut::plain(
        ValuePayload::Assertion(crate::measure::AssertionVerdict::Releases(Box::new(
            verdict,
        ))),
        names::empty(),
    ))
}

/// **A least draft's lowering** ([`topo::least_draft`]), of the faces
/// `chosen` of the body `of` answers, or of all of them.
///
/// # Refusals
///
/// A body that is ∅ or not finished, as any reader of one; and a claim of
/// no face, or at an angle that no face can be asked,
/// [`NodeErrorKind::LeastDraft`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_least_draft<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    of: RecipeNodeId,
    chosen: Option<Vec<topo::FaceKey>>,
    pull: pose::Posed<T>,
    asked: T,
    results: &View<'_, T>,
    tol: Tol,
) -> OpResult<T> {
    use crate::mould::LeastDraftRefusal;
    let operand = read_body(results, of)?;
    let body = operand
        .holding()
        .finished(tol)
        .map_err(NodeErrorKind::unfinished(of))?;
    let b = band(tol)?;
    let pull = heading_into(pull, &operand, b)?;
    // The order the faces were picked in means nothing, so the kernel reads
    // them in key order, and the one it tells does not turn on it.
    let mut faces = chosen.unwrap_or_else(|| body.face_views().map(|view| view.key()).collect());
    faces.sort_unstable();
    faces.dedup();
    let refused = |error| NodeErrorKind::LeastDraft {
        error: Box::new(error),
    };
    if faces.is_empty() {
        return Err(refused(LeastDraftRefusal::NoFaces));
    }
    let answer = claimed(
        || topo::least_draft(&body, &faces, pull, geom_core::Angle::radians(asked), b),
        |answer| !matches!(answer, Ok(topo::LeastDraft::NotDecided { .. })),
    )
    .map_err(|error| refused(LeastDraftRefusal::angle(error)))?;
    let table = read_table(value_as(results, of, super::family::BODY)?);
    let told = crate::mould::ClaimedBody {
        operand: &operand,
        table: &table,
        body: &body,
    };
    Ok(OpOut::plain(
        ValuePayload::Assertion(crate::measure::AssertionVerdict::LeastDraft(Box::new(
            told.least_draft(answer),
        ))),
        names::empty(),
    ))
}

/// The mid-evaluation N5 refusal ladder, shared by every door that
/// resolves an AUTHORED name against the tables the run has built so
/// far.
///
/// Mid-evaluation there is no prior run and no whole-evaluation
/// index, so [`mod@crate::resolve`]'s full ladder does not apply. Three
/// rungs remain, asked in this order by [`ladder::resolve_key`], the
/// walk every door takes:
///
/// 1. [`ladder::live`] — the minting node must still be in the
///    document, asked of a name that is not a part's without its copy's
///    mark ([`crate::resolve::ResolveError::unmarked`]). Ids are never reused, so an id the mint log holds was
///    DELETED and one it does not hold was never this document's
///    (`ForeignNode`). The [`ladder::Live`] token makes this rung
///    outrank every later refusal, a door's own included.
/// 2. a tie row → `Ambiguous`: the tie row IS the ambiguity (N5).
/// 3. no row → `Vanished`, through [`ladder::vanished`]: there is no
///    evidence to weigh mid-evaluation.
///
/// A door names the ONE table its name is read against and keeps its
/// own arity (which kind it accepts). Every refusal PAYLOAD is [`mod@crate::resolve`]'s, minted
/// by one constructor each ([`crate::resolve::ResolveError::node_gone`],
/// [`crate::resolve::ResolveError::ambiguous`],
/// [`crate::resolve::ResolveError::vanished_fallback`]); what is this
/// module's is the rung ORDER. Refusals come out BOXED, as the doors'
/// error variants carry them.
mod ladder {
    use crate::names::interrogate::{Denoted, TableRefusal, key_in};
    use crate::names::{NameTable, StableName};
    use crate::resolve::ResolveError;

    /// Proof that rung 1 passed: `name`'s minting node is live.
    ///
    /// Constructible only by [`live`], and required by [`resolve_key`],
    /// so no door can read a table — and so raise a refusal ABOUT the
    /// tables — before the `NodeGone` check. Carrying the name means the
    /// table is read for the same name.
    pub(super) struct Live<'n, P> {
        name: &'n StableName,
        doc: &'n crate::doc::Doc<P>,
        /// The body the name is read in.
        read: crate::VarId,
    }

    /// Rung 1: `NodeGone` with the deleted-vs-foreign split, taken
    /// from the one home that mints it ([`ResolveError::node_gone`]).
    pub(super) fn live<'n, P: crate::program::ProfilePayload>(
        name: &'n StableName,
        doc: &'n crate::doc::Doc<P>,
        read: crate::VarId,
    ) -> Result<Live<'n, P>, Box<ResolveError>> {
        match ResolveError::node_gone(name, doc) {
            None => Ok(Live { name, doc, read }),
            Some(gone) => Err(Box::new(gone)),
        }
    }

    /// **The single-table walk into a key of the kind `K`**: rung 1,
    /// then the table read through [`key_in`], which asks what the name
    /// denotes before how many entities answer to it, so a tie is a tie
    /// of the kind the reader takes.
    ///
    /// A name that does not denote a `K` is an invariant broken, not an
    /// author's fault: every door that writes a selection holds its
    /// names at its kind ([`crate::var::Select::fault`]), and every
    /// `NameTable` door that seats a row holds its key at its name's
    /// kind, so it panics.
    pub(super) fn resolve_key<K: Denoted, P: crate::program::ProfilePayload>(
        name: &StableName,
        doc: &crate::doc::Doc<P>,
        read: crate::VarId,
        table: &NameTable,
        refuse: impl Fn(Box<ResolveError>) -> super::NodeErrorKind,
    ) -> Result<(u32, K), super::NodeErrorKind> {
        if let Some((unmarked, _)) = ResolveError::unmarked(name, doc, table) {
            return Err(refuse(Box::new(unmarked)));
        }
        let live = live(name, doc, read).map_err(&refuse)?;
        key_in::<K>(table, live.name).map_err(|refusal| match refusal {
            TableRefusal::NoSuchName => refuse(vanished(&live)),
            TableRefusal::Ambiguous { candidates } => refuse(tied(&live, candidates)),
            TableRefusal::Kind { found } => unreachable!(
                "the selection's name {name:?} denotes {} {}, not the {} {} the selection holds, \
                 though every door that writes a selection holds its names at its kind and \
                 every table door seats a row at its name's kind",
                found.article(),
                found.noun(),
                K::KIND.article(),
                K::KIND.noun()
            ),
        })
    }

    /// Rung 2's payload: the tie row is the name itself.
    fn tied<P: crate::program::ProfilePayload>(
        live: &Live<'_, P>,
        width: usize,
    ) -> Box<ResolveError> {
        Box::new(ResolveError::ambiguous(live.name, live.name.node, width))
    }

    /// Rung 3's payload, from the one home that mints it.
    pub(super) fn vanished<P: crate::program::ProfilePayload>(
        live: &Live<'_, P>,
    ) -> Box<ResolveError> {
        Box::new(ResolveError::vanished_fallback(
            live.name, live.doc, live.read,
        ))
    }
}

/// **A selection, evaluated** ([`select`]): the operation whose value
/// its body read holds, and the entities its names denote there, in the
/// selection's stored order, as keys of the kind `K` it holds.
pub(super) struct Selected<K> {
    /// The body read: what a blend's or a shell's carried names are
    /// keyed by ([`names::RoleSeg::From`]).
    pub(super) read: crate::VarId,
    /// The operation the body read is an output of.
    pub(super) at: RecipeNodeId,
    /// The entities, one per name: the output body each lies in, and its
    /// key.
    pub(super) ents: Vec<(u32, K)>,
}

/// **The selection `var` the node reads at `slot`, evaluated** (D10): its
/// body read resolved to the operation whose value holds it, then each
/// name through that value's table under the [`ladder`], into a key of
/// the kind `K` the seat reads. This is the one place a name a slot
/// reads is resolved.
///
/// What each name denotes is authored data, held at the selection's
/// kind by the doors that write one ([`crate::var::Select::fault`]), so
/// nothing here refuses an author over it ([`ladder::resolve_key`]).
///
/// # Errors
///
/// [`NodeErrorKind::UnresolvedRead`] for a body read no live operation
/// defines, [`NodeErrorKind::SelectResolve`] for a name the ladder
/// refuses.
///
/// # Panics
///
/// For a caller whose `K` is not the selection's kind, a wiring bug
/// ([`resolve_selection`]).
fn select<T: topo::AtRestPolicy + Decide, K: names::interrogate::Denoted>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    params: &crate::expr::VarEnv<T>,
) -> Result<Selected<K>, NodeErrorKind> {
    let Some(selection) = doc.selection(var) else {
        return Err(NodeErrorKind::UnresolvedRead { slot, var });
    };
    let member = selection_member(doc, slot, selection, params)?;
    let at = super::read_at(doc, slot, selection.body.read)?;
    let port = port_of(doc, selection.body.read, at);
    let table = selection_table(member.as_ref(), results, (at, port))?;
    resolve_selection(doc, &table, slot, var, at)
}

/// **A singleton selection `var`, evaluated at the kind its variable
/// holds** ([`select`]): where its body read lies, and its one entity,
/// for a reader that admits several kinds (a measure's reference, a
/// pose read off geometry).
///
/// # Errors
///
/// [`select`]'s.
fn select_one<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    params: &crate::expr::VarEnv<T>,
) -> Result<(RecipeNodeId, names::EntityRef), NodeErrorKind> {
    let (Some((entity, crate::var::SelectionCount::One)), Some(selection)) = (
        doc.var(var).and_then(|held| held.kind().selection()),
        doc.selection(var),
    ) else {
        return Err(NodeErrorKind::UnresolvedRead { slot, var });
    };
    let [name] = selection.names.as_slice() else {
        unreachable!("a singleton selection holds one name (`Select::fault`)")
    };
    if name.kind != entity {
        unreachable!(
            "selection {var:?} holds {} {} name, though the edit and load doors hold a \
             selection's names at its kind, {} {}",
            name.kind.article(),
            name.kind.noun(),
            entity.article(),
            entity.noun()
        );
    }
    let member = selection_member(doc, slot, selection, params)?;
    let at = super::read_at(doc, slot, selection.body.read)?;
    let port = port_of(doc, selection.body.read, at);
    let table = selection_table(member.as_ref(), results, (at, port))?;
    let refuse = |error| NodeErrorKind::SelectResolve {
        slot,
        var,
        reference: 0,
        error,
    };
    Ok((
        at,
        resolve_in(name, doc, doc.selected_body(selection).read, &table, refuse)?,
    ))
}

/// **One name of the body `read` holds, resolved as a measure's
/// reference resolves it**: the read to the operation whose value
/// holds it, then the name through that value's table under the
/// [`ladder`], into an entity of the name's own kind. The quieting
/// rule's [`crate::checks::at_rest::quieting`] resolves a row's
/// cell here, as [`select_one`] resolves a selection's one name, so the
/// two read one entity.
///
/// # Errors
///
/// [`NodeErrorKind::UnresolvedRead`] for a read no live operation
/// defines, `refuse`'s for a name the ladder refuses.
pub(crate) fn resolve_name<P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy>(
    doc: &crate::doc::Doc<P>,
    results: &View<'_, T>,
    slot: crate::OperandSlot,
    read: crate::VarId,
    name: &names::StableName,
    refuse: impl Fn(Box<crate::resolve::ResolveError>) -> NodeErrorKind,
) -> Result<(RecipeNodeId, names::EntityRef), NodeErrorKind> {
    let at = super::read_at(doc, slot, read)?;
    // A family read whole names its bodies in the one table its read
    // gathers (`FamilyResult::bodies`), member `i` at body `i`.
    if let Some(Stand::Family(family)) = results.get(at) {
        let bodies = family.bodies(port_of(doc, read, at))?;
        return Ok((at, resolve_in(name, doc, read, bodies.table(), refuse)?));
    }
    let table = read_table(value_as(results, at, super::family::BODY)?);
    Ok((at, resolve_in(name, doc, read, &table, refuse)?))
}

/// `name`, read through `read`, resolved in `table` under the
/// [`ladder`] into an entity of the name's own kind.
fn resolve_in<P: crate::program::ProfilePayload>(
    name: &names::StableName,
    doc: &crate::doc::Doc<P>,
    read: crate::VarId,
    table: &NameTable,
    refuse: impl Fn(Box<crate::resolve::ResolveError>) -> NodeErrorKind,
) -> Result<names::EntityRef, NodeErrorKind> {
    use names::interrogate::Denoted;
    fn entity<K: Denoted>((body, key): (u32, K)) -> names::EntityRef {
        names::EntityRef {
            body,
            key: key.entity(),
        }
    }
    Ok(match name.kind {
        names::EntityKind::Face => entity(ladder::resolve_key::<topo::FaceKey, P>(
            name, doc, read, table, refuse,
        )?),
        names::EntityKind::Edge => entity(ladder::resolve_key::<topo::EdgeKey, P>(
            name, doc, read, table, refuse,
        )?),
        names::EntityKind::Vertex => entity(ladder::resolve_key::<topo::VertexKey, P>(
            name, doc, read, table, refuse,
        )?),
        names::EntityKind::Body => unreachable!("a cell's name names a face, an edge or a vertex"),
    })
}

/// **The body a resolved reference lands in**, as a measure reads it:
/// body `ent.body` of the value `at`, in its own frame. A reader of two
/// references reads them into one computing frame
/// ([`super::Framed::computing_among`]) before it compares them.
///
/// # Errors
///
/// [`NodeErrorKind::MissingInput`] for `at` with no value,
/// [`NodeErrorKind::EmptyOperand`] for a body that is ∅, which has no
/// cell or point to measure (`docs/DESIGN.md` `[topology.conventions]`),
/// [`NodeErrorKind::MeasureRefUnreadable`] for a value holding no such
/// body.
pub(crate) fn reference_body<
    'r,
    P: crate::program::ProfilePayload,
    T: topo::AtRestPolicy + Decide,
>(
    doc: &crate::doc::Doc<P>,
    results: &'r View<'_, T>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    (at, ent): (RecipeNodeId, names::EntityRef),
) -> Result<&'r super::Framed<T>, NodeErrorKind> {
    body_landed(doc, results.get(at), slot, var, (at, ent))
}

/// [`reference_body`] in a finished evaluation, read whole: a report's
/// read, after the run.
///
/// # Errors
///
/// As [`reference_body`].
pub(crate) fn reference_body_in<
    'e,
    P: crate::program::ProfilePayload,
    T: topo::AtRestPolicy + Decide,
>(
    doc: &crate::doc::Doc<P>,
    ev: &'e super::Evaluation<T>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    (at, ent): (RecipeNodeId, names::EntityRef),
) -> Result<&'e super::Framed<T>, NodeErrorKind> {
    body_landed(doc, ev.stand(at).ok(), slot, var, (at, ent))
}

/// [`reference_body`] of what a read of `at` found.
fn body_landed<'a, P: crate::program::ProfilePayload, T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<P>,
    found: Option<super::Stand<'a, T>>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    (at, ent): (RecipeNodeId, names::EntityRef),
) -> Result<&'a super::Framed<T>, NodeErrorKind> {
    let value = match found {
        // A family read whole holds its member `i`'s body at body `i` of
        // the bodies its read gathers (`FamilyResult::bodies`).
        Some(Stand::Family(family)) => {
            let bodies = family.bodies(port_of(doc, var, at))?;
            let empty = usize::try_from(ent.body)
                .ok()
                .and_then(|k| bodies.places.get(k))
                .is_some_and(|place| place.body.is_none());
            if empty {
                return Err(NodeErrorKind::EmptyOperand { input: at });
            }
            return bodies
                .body_at(ent.body)
                .ok_or(NodeErrorKind::MeasureRefUnreadable {
                    slot,
                    var,
                    error: crate::InterrogateError::NoSuchBody { index: ent.body },
                });
        }
        Some(Stand::Value(value)) => value,
        None => return Err(NodeErrorKind::MissingInput { input: at }),
    };
    if value.payload.is_empty() {
        return Err(NodeErrorKind::EmptyOperand { input: at });
    }
    crate::names::interrogate::output_body(&value.payload, ent.body)
        .map_err(|error| NodeErrorKind::MeasureRefUnreadable { slot, var, error })
}

/// **A selection's names resolved in `table`**, the value read `at`:
/// [`select`]'s ladder walk, for a table already in hand.
fn resolve_selection<K: names::interrogate::Denoted>(
    doc: &crate::doc::Doc<ProfileProgram>,
    table: &names::NameTable,
    slot: crate::OperandSlot,
    var: crate::VarId,
    at: RecipeNodeId,
) -> Result<Selected<K>, NodeErrorKind> {
    let Some(selection) = doc.selection(var) else {
        return Err(NodeErrorKind::UnresolvedRead { slot, var });
    };
    // The key kind each caller asks for restates the seat's entity, so
    // it is checked once here against the variable's own kind — which
    // the edit and load doors hold to the seat's — rather than trusted
    // at every call site. A mismatch is this module's wiring, never the
    // author's.
    let held = doc
        .var(var)
        .and_then(|held| held.kind().selection())
        .map(|(entity, _)| entity);
    if held != Some(K::KIND) {
        unreachable!(
            "the {slot:?} seat is wired to read {} keys from a selection of {held:?}, though \
             the edit and load doors hold a selection variable's kind to its seat's",
            K::KIND.noun()
        );
    }
    let ents = selection
        .names
        .iter()
        .enumerate()
        .map(|(reference, name)| {
            ladder::resolve_key(
                name,
                doc,
                doc.selected_body(selection).read,
                table,
                |error| NodeErrorKind::SelectResolve {
                    slot,
                    var,
                    reference,
                    error,
                },
            )
        })
        .collect::<Result<_, _>>()?;
    Ok(Selected {
        read: selection.body.read,
        at,
        ents,
    })
}

/// **A measurement** (E3): read the primitive's references, read the
/// carriers they sit on, run the closed form, hand back a typed F1
/// quantity. No body in, no body out.
///
/// # What a reference reads
///
/// A `Body` read is that whole body; a `Face`, `Edge` or `Vertex` read
/// is a one-name selection, evaluated by [`select`] in the body it
/// states. The body
/// read is what makes the answer the placed carrier: a selection of a
/// transform's output names the moved geometry.
fn wire_measure<'r, T: Decide + topo::AtRestPolicy + crate::mate::SolveScalar>(
    primitive: &crate::measure::MeasurePrimitive<crate::VarId>,
    doc: &crate::doc::Doc<ProfileProgram>,
    results_at: &dyn Fn(usize) -> &'r View<'r, T>,
    params: &crate::expr::VarEnv<T>,
    tol: Tol,
) -> OpResult<T> {
    let dim = primitive.dim();
    // What is measured over two carriers, or the part a projection reads
    // and its two axes.
    let mut part: Vec<(RecipeNodeId, &super::Framed<T>, Vec<topo::entity::FaceKey>)> = Vec::new();
    let (measure, refs) = match primitive.reads() {
        crate::measure::MeasureReads::Solids { of } => {
            return solids_of(doc, results_at(0), *of).map(|count| {
                OpOut::plain(
                    ValuePayload::Measure {
                        value: T::integer(count),
                        dim,
                        off: None,
                    },
                    names::empty(),
                )
            });
        }
        crate::measure::MeasureReads::Diameter { of } => {
            return diameter_of(doc, results_at(0), *of, params, tol).map(|value| {
                OpOut::plain(
                    ValuePayload::Measure {
                        value,
                        dim,
                        off: None,
                    },
                    names::empty(),
                )
            });
        }
        crate::measure::MeasureReads::Pair { measure, refs } => (
            Some(measure),
            refs.into_iter().enumerate().collect::<Vec<_>>(),
        ),
        crate::measure::MeasureReads::Stretch { of, onto, from } => {
            part = part_of(doc, results_at(0), *of, params)?;
            (None, vec![(1, onto), (2, from)])
        }
    };
    let mut cells = Vec::with_capacity(2);
    let mut poses = Vec::with_capacity(2);
    for (index, &var) in refs {
        // Each reference reads its own body: two ports of one split are
        // two bodies (`reads_projected`).
        let results = results_at(index);
        let slot = crate::OperandSlot::Measured(
            primitive.kind(),
            u8::try_from(index).unwrap_or_else(|_| unreachable!("a primitive reads three at most")),
        );
        // A pose reference (D10 `[assertions.quiet]`): one read directly
        // off a cell is read off that cell ([`pose::read_off_cell`]); any
        // other (a split's tool, a construction) is evaluated.
        let off_cell = pose::read_directly_off(doc, var);
        if off_cell.is_none()
            && doc.var(var).is_some_and(|v| {
                matches!(
                    v.kind(),
                    crate::VarKind::Point
                        | crate::VarKind::Axis
                        | crate::VarKind::Plane
                        | crate::VarKind::Frame
                )
            })
        {
            let posed = pose::eval_posed(
                doc,
                results,
                slot,
                crate::pose::RoleRead::plain(var),
                params,
                tol,
            )?;
            poses.push((index, var, posed));
            continue;
        }
        let (read, kind) = off_cell.map_or((var, None), |(cell, kind)| (cell, Some(kind)));
        let (at, ent) = if doc.selection(read).is_some() {
            select_one(doc, results, slot, read, params)?
        } else {
            let at = super::read_at(doc, slot, read)?;
            (
                at,
                names::EntityRef {
                    body: 0,
                    key: names::EntityKey::Body,
                },
            )
        };
        let body = reference_body(doc, results, slot, read, (at, ent))?;
        cells.push((index, at, ent, kind, body));
    }
    // Its references are in one space (D′1): it measures in the
    // first cell's frame, or the second's where only that one is in its
    // space's coordinates ([`super::Framed::computing_among`]). Each cell
    // is read off its own body, the other's carrier taken through their
    // relative motion ([`super::Seat`]), a pose through its own relative
    // map. Two poses measure in their space's coordinates.
    let computing = super::Framed::computing_among(
        (part.iter().map(|(_, framed, _)| *framed)).chain(cells.iter().map(|(.., framed)| *framed)),
    );
    let bodies = cells
        .iter()
        .map(|(index, at, ent, kind, framed)| {
            let seat = match computing {
                Some(computing) => computing.seat(framed).map_err(NodeErrorKind::Motion)?,
                None => unreachable!("a cell gives the computing frame"),
            };
            Ok((*index, *at, *ent, *kind, seat))
        })
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    let b = band(tol)?;
    // A datum's chart a pose reference reads is decided where the measure
    // reads the turn: at a point (a cell, bounded by its body's reach, or
    // a point pose), and at that point's foot on an axis or a plane pose.
    // The foot of `p` stands within `|p − o| + dist(o, pose)` of the
    // datum's origin `o` (projection onto a line or plane moves no two
    // points apart), so the reach is the farthest point and the farthest
    // such pose added.
    let at_rest = poses
        .iter()
        .map(|(_, _, posed)| posed.clone().in_its_space(b))
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    let cell_stands = cells
        .iter()
        .map(|&(index, at, ..)| (index, at))
        .chain(part.iter().map(|&(at, ..)| (0, at)))
        .map(|(index, at)| Ok((read_stand(results_at(index), at)?, at)))
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    let reach = |about| {
        let (points, extents): (Vec<_>, Vec<_>) = at_rest
            .iter()
            .partition(|pose| matches!(pose, PoseValue::Point { .. }));
        let farthest = |poses: Vec<&PoseValue<T>>| {
            poses
                .into_iter()
                .map(|pose| distance_from(pose, about))
                .fold(Reached::NOWHERE, Reached::max)
        };
        let point = cell_stands
            .iter()
            .map(|&(stands, at)| copy_reach(stands, at, about, b))
            .try_fold(farthest(points), |held, r| r.map(|r| held.max(r)))?;
        Ok(point + farthest(extents))
    };
    for (index, var, _) in &poses {
        carries_datums(
            doc,
            results_at(*index),
            crate::pose::RoleRead::plain(*var),
            reach,
            false,
            tol,
        )?;
    }
    let mut posed = Vec::with_capacity(poses.len());
    for (index, _, read) in poses {
        let value = match computing {
            Some(computing) => read.read_into(computing.frame(), b)?,
            None => read.in_its_space(b)?,
        };
        let pose = super::measure::Pose::of(&value).unwrap_or_else(|| {
            unreachable!("a measure admits a point, an axis, a plane or a frame")
        });
        posed.push((index, pose));
    }
    let mut carriers: Vec<(usize, super::measure::Carrier<'_, T>)> = Vec::with_capacity(2);
    for (index, _, ent, kind, seat) in &bodies {
        carriers.push((
            *index,
            match kind {
                None => super::measure::carrier_of(*seat, *ent, b),
                Some(kind) => pose::read_off_cell(*seat, *ent, *kind, b)?,
            },
        ));
    }
    carriers.extend(
        posed
            .into_iter()
            .map(|(index, pose)| (index, super::measure::Carrier::Pose { pose, beside: None })),
    );
    carriers.sort_by_key(|(index, _)| *index);
    let [(_, ca), (_, cb)] = carriers.as_slice() else {
        unreachable!("a primitive reads two references")
    };
    let read = match (measure, computing) {
        (Some(measure), _) => measured(measure, ca, cb, b)?,
        (None, Some(computing)) => {
            let part = part
                .into_iter()
                .map(|(_, framed, faces)| Ok((computing.seat(framed)?, faces)))
                .collect::<Result<Vec<_>, _>>()
                .map_err(NodeErrorKind::Motion)?;
            super::measure::offset_of_projection(&part, ca, cb, b)
                .map_err(unmeasured)?
                .into()
        }
        (None, None) => unreachable!("a part gives the computing frame"),
    };
    Ok(OpOut::plain(
        ValuePayload::Measure {
            value: read.value,
            dim,
            off: read.off,
        },
        names::empty(),
    ))
}

/// **The part a projection reads, as its faces by body**: a body, all of
/// its faces, or the faces a selection names, each with the operation the
/// part is read at.
#[allow(clippy::type_complexity)] // each body's faces, and where it is read
fn part_of<'r, T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &'r View<'_, T>,
    of: crate::VarId,
    params: &crate::expr::VarEnv<T>,
) -> Result<
    Vec<(
        RecipeNodeId,
        &'r super::Framed<T>,
        Vec<topo::entity::FaceKey>,
    )>,
    NodeErrorKind,
> {
    let slot = crate::OperandSlot::Measured(crate::MeasureVerb::OffsetOfProjection, 0);
    let body = |at, body| {
        let key = names::EntityKey::Body;
        reference_body(doc, results, slot, of, (at, names::EntityRef { body, key }))
    };
    if doc.selection(of).is_none() {
        let at = super::read_at(doc, slot, of)?;
        let framed = body(at, 0)?;
        let faces = framed.body().faces().map(|(face, _)| face).collect();
        return Ok(vec![(at, framed, faces)]);
    }
    let selected = select::<T, topo::entity::FaceKey>(doc, results, slot, of, params)?;
    let mut by_body = std::collections::BTreeMap::<u32, Vec<_>>::new();
    for (index, face) in selected.ents {
        by_body.entry(index).or_default().push(face);
    }
    by_body
        .into_iter()
        .map(|(index, faces)| Ok((selected.at, body(selected.at, index)?, faces)))
        .collect()
}

/// **The number `measure` reads over two carriers**, finite, or the
/// refusal its node fails with: the one mapping a measure's evaluation
/// and a measure asked of two entities ([`measure_between`]) share.
fn measured<T: geom_brep::ScalarLanes + crate::mate::SolveScalar>(
    measure: crate::measure::PairMeasure,
    a: &super::measure::Carrier<'_, T>,
    b: &super::measure::Carrier<'_, T>,
    band: geom_core::Band,
) -> Result<super::measure::Read<T>, NodeErrorKind> {
    super::measure::primitive(measure, a, b, band)
        .and_then(|read| {
            Ok(super::measure::Read {
                value: super::measure::finite(read.value)?,
                off: read.off,
            })
        })
        .map_err(unmeasured)
}

/// The refusal a measure's node fails with where its closed form has no
/// value.
fn unmeasured(refusal: super::measure::PrimitiveRefusal) -> NodeErrorKind {
    match refusal {
        super::measure::PrimitiveRefusal::Unsupported(u) => NodeErrorKind::MeasureUnsupported(u),
        super::measure::PrimitiveRefusal::Escalated(source) => NodeErrorKind::MeasureEscalated {
            source,
            swapped: false,
        },
        super::measure::PrimitiveRefusal::EscalatedOneWay(source) => {
            NodeErrorKind::MeasureEscalated {
                source,
                swapped: true,
            }
        }
        super::measure::PrimitiveRefusal::Motion(e) => NodeErrorKind::Motion(e),
        super::measure::PrimitiveRefusal::NonFinite(source) => {
            NodeErrorKind::MeasureNonFinite { source }
        }
        super::measure::PrimitiveRefusal::PassesTooFar { away, reach } => {
            NodeErrorKind::MeasurePassesTooFar { away, reach }
        }
        super::measure::PrimitiveRefusal::NotParallel {
            verb,
            a,
            b,
            predicate,
            swapped,
        } => NodeErrorKind::MeasureNotParallel {
            verb,
            a,
            b,
            predicate,
            swapped,
        },
    }
}

/// **The diameter of the face or the edge `of` selects**
/// ([`crate::measure::MeasurePrimitive::Diameter`]), in its own body: a
/// motion keeps it, so no frame is asked for.
fn diameter_of<T: Decide + topo::AtRestPolicy>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    of: crate::VarId,
    params: &crate::expr::VarEnv<T>,
    tol: Tol,
) -> Result<T, NodeErrorKind> {
    let slot = crate::OperandSlot::Measured(crate::MeasureVerb::Diameter, 0);
    let (at, ent) = select_one(doc, results, slot, of, params)?;
    let body = reference_body(doc, results, slot, of, (at, ent))?;
    let seat = body.seat(body).map_err(NodeErrorKind::Motion)?;
    super::measure::diameter(seat, ent, band(tol)?).map_err(unmeasured)
}

/// **What `measure` reads between two entities, each in its own body**,
/// as [`wire_measure`] reads two selected cells: in one computing frame
/// ([`super::Framed::computing_among`]), by the same closed form at the
/// same band. The two bodies stand in one space.
///
/// # Errors
///
/// What a measure over the two fails with.
pub(crate) fn measure_between<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    measure: crate::measure::PairMeasure,
    cells: [(&super::Framed<T>, names::EntityRef); 2],
    tol: Tol,
) -> Result<T, NodeErrorKind> {
    let at = band(tol)?;
    let computing = super::Framed::computing_among(cells.iter().map(|(framed, _)| *framed))
        .unwrap_or_else(|| unreachable!("two cells"));
    let [(first, a), (second, b)] = cells;
    let first = computing.seat(first).map_err(NodeErrorKind::Motion)?;
    let second = computing.seat(second).map_err(NodeErrorKind::Motion)?;
    measured(
        measure,
        &super::measure::carrier_of(first, a, at),
        &super::measure::carrier_of(second, b, at),
        at,
    )
    .map(|read| read.value)
}

/// **What [`crate::MeasurePrimitive::axes_apart`] reads over two cells**,
/// the first one's stretch of its axis from the second's axis, as
/// [`wire_measure`] reads it. The two bodies stand in one space.
///
/// # Errors
///
/// What that measure over the two fails with.
pub(crate) fn axes_apart_between<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    cells: [(&super::Framed<T>, names::EntityRef); 2],
    tol: Tol,
) -> Result<T, NodeErrorKind> {
    let at = band(tol)?;
    let computing = super::Framed::computing_among(cells.iter().map(|(framed, _)| *framed))
        .unwrap_or_else(|| unreachable!("two cells"));
    let [(first, of), (second, from)] = cells;
    let first = computing.seat(first).map_err(NodeErrorKind::Motion)?;
    let second = computing.seat(second).map_err(NodeErrorKind::Motion)?;
    let onto = pose::read_off_cell(first, of, crate::VarKind::Axis, at)?;
    let from = pose::read_off_cell(second, from, crate::VarKind::Axis, at)?;
    let faces = match of.key {
        names::EntityKey::Face(face) => vec![face],
        names::EntityKey::Body => first.body().faces().map(|(face, _)| face).collect(),
        names::EntityKey::Edge(_) | names::EntityKey::Vertex(_) => Vec::new(),
    };
    super::measure::offset_of_projection(&[(first, faces)], &onto, &from, at).map_err(unmeasured)
}

/// **How many solids the body `of` reads holds**
/// ([`crate::measure::MeasurePrimitive::Solids`]): `0` for ∅, which every
/// body seat reads by its algebra, the body of no solids.
fn solids_of<T: Decide + topo::AtRestPolicy>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    of: crate::VarId,
) -> Result<usize, NodeErrorKind> {
    let slot = crate::OperandSlot::Measured(crate::MeasureVerb::Solids, 0);
    let at = super::read_at(doc, slot, of)?;
    let value = value_as(results, at, super::family::BODY)?;
    match value.payload.one_body() {
        Some(body) => Ok(body.map_or(0, |body| body.body().solids().count())),
        None => Err(wrong_operand(value, at, super::family::BODY)),
    }
}

/// **A clearance assertion's verdict** (E3's clearance amendment, E7):
/// read the two seats in one frame, each body as it stands and its
/// carriers through their relative motion, and run the sweep at the
/// bounds — both bounds in one subdivision. The minimum is never
/// computed.
///
/// Report-ONLY, like every assertion. An engine refusal is the verdict's
/// third state, never a node failure; so is a scalar that cannot
/// certify, which names the lane that can. What fails the node is what
/// fails any reader: a seat that does not resolve, a frame that does not
/// read.
///
/// Each verified pair is confirmed on the `f64` rebuild beside this
/// evaluation ([`LaneEnv::witness`]).
fn wire_clearance<'r, T>(
    doc: &crate::doc::Doc<ProfileProgram>,
    seats: [(crate::OperandSlot, crate::VarId); 2],
    bounds: &crate::measure::ClearanceBounds<crate::VarId>,
    (results_at, params): (&dyn Fn(usize) -> &'r View<'r, T>, &crate::expr::VarEnv<T>),
    ends: &[geom_core::Interval],
    witness: Option<&Witnessing<'_>>,
    tol: Tol,
) -> OpResult<T>
where
    T: Decide + topo::AtRestPolicy,
{
    use crate::clearance::{ClearanceRefusal, ClearanceReport, RebuildHold};
    let answer = |report: ClearanceReport| {
        Ok(OpOut::plain(
            ValuePayload::Assertion(crate::measure::AssertionVerdict::Clearance(Box::new(
                report,
            ))),
            names::empty(),
        ))
    };
    // Each seat reads its own body: two ports of one split are two
    // bodies (`reads_projected`).
    let mut read = Vec::with_capacity(2);
    for (index, &(slot, var)) in seats.iter().enumerate() {
        let results = results_at(index);
        let (at, ent) = if doc.selection(var).is_some() {
            select_one(doc, results, slot, var, params)?
        } else {
            (
                super::read_at(doc, slot, var)?,
                names::EntityRef {
                    body: 0,
                    key: names::EntityKey::Body,
                },
            )
        };
        let framed = reference_body(doc, results, slot, var, (at, ent))?;
        // A member read is its body alone where it is read, and its
        // place among the family's bodies where the pair is reported and
        // the rebuild reads it.
        let place = match doc.selection(var) {
            Some(select) => member_place(doc, results, slot, select, params)?,
            None => None,
        };
        let ent = names::EntityRef {
            body: place.unwrap_or(ent.body),
            ..ent
        };
        // A pick reads one piece of its copy (`pick_of`): its path is
        // part of the seat's address, for the rebuild and for `same_body`.
        let body_read = match doc.selection(var) {
            Some(select) => doc.selected_body(select),
            None => doc.through_sources(var),
        };
        let pick = doc.pick_path(body_read.read).map(|(_, path)| path);
        read.push((at, ent, pick, framed));
    }
    let Some(lane) = T::clearance_lane() else {
        return answer(ClearanceReport::refused(
            ClearanceRefusal::NeedsCertifyingLane { scalar: T::NAME },
        ));
    };
    let b = band(tol)?;
    // The bounds arrive as the enclosures they are at this lane (the
    // caller's `Bounds` reads them), and are asked as a question before
    // any cell pair is read (`ClearanceRefusal::of_bound`).
    let bounds = bounds.with(ends);
    if let Some(refusal) = ClearanceRefusal::of_bound(bounds.sweep_bound()) {
        return answer(ClearanceReport::refused(refusal));
    }
    // In the frame the two seats condition on (`Framed::computing_among`),
    // each body read as it stands and its carriers through their
    // relative motion ([`super::Seat`]).
    let computing = super::Framed::computing_among(read.iter().map(|(.., framed)| *framed))
        .unwrap_or_else(|| unreachable!("two seats"));
    let bodies = read
        .iter()
        .map(|(.., framed)| computing.seat(framed).map_err(NodeErrorKind::Motion))
        .collect::<Result<Vec<_>, _>>()?;
    let side = |i: usize| {
        let (at, ent, ref pick, _) = read[i];
        crate::measure::ClearanceSeat {
            at,
            index: ent.body,
            pick: pick.clone(),
            read: bodies[i],
            faces: match ent.key {
                names::EntityKey::Body => bodies[i].body().faces().map(|(k, _)| k).collect(),
                names::EntityKey::Face(k) => vec![k],
                names::EntityKey::Edge(_) | names::EntityKey::Vertex(_) => {
                    unreachable!("a clearance seat reads a body or a face (its seat's kind)")
                }
            },
        }
    };
    let (sa, sb) = (side(0), side(1));
    let sides = [(sa.at, sa.index), (sb.at, sb.index)];
    let refused = |refusal| ClearanceRefusal::Engine { refusal, sides };
    let (wa, wb) = match (
        lane.windows_at(&sa.side(), topo::clearance::Which::First, sa.read.motion()),
        lane.windows_at(&sb.side(), topo::clearance::Which::Second, sb.read.motion()),
    ) {
        (Ok(wa), Ok(wb)) => (wa, wb),
        (Err(r), _) | (_, Err(r)) => return answer(ClearanceReport::refused(refused(r))),
    };
    // The `f64` bodies the verifier reads, in the same frame.
    let bodies = witness
        .ok_or_else(|| "no f64 rebuild stands beside this evaluation".to_owned())
        .and_then(|w| {
            w.bodies([
                (sides[0], sa.pick.as_deref()),
                (sides[1], sb.pick.as_deref()),
            ])
        });
    let verified = std::cell::Cell::new(false);
    let sweep = topo::clearance::Sweep {
        bound: bounds.sweep_bound(),
        band: b,
        budgets: crate::clearance::ClearanceConfig::default().budgets,
    };
    let report = lane.sweep(&sweep, &wa, &wb, sa.same_body(&sb), |candidate| {
        let (faces, ask, over) = (candidate.faces(), candidate.ask(), candidate.enclosure());
        verified.set(true);
        let [bx, by] = bodies.as_ref().map_err(Clone::clone)?;
        crate::clearance::closest_pair(
            (*bx, *by),
            faces,
            lane.on_face_stations(candidate),
            (ask, b),
            &over,
        )
    });
    let param =
        || witness.map_or_else(crate::clearance::ParamWitness::nominal, |w| w.param.clone());
    // **The drive's cue** (audit row F41's one exception): an upper
    // bound whose proving pair held at one point of the box only is no
    // verdict over the box, and a narrower box can decide it. The
    // sweep's own readings stay out of the node's log; this one reading
    // — the pair's separation over the box against the bound — goes in,
    // so the drive bisects on it exactly as on an assertion it could
    // not decide, and a leaf it cannot narrow refuses.
    if let topo::clearance::BoundVerdict::Refused(topo::clearance::EngineRefusal::BoxDependent {
        separation: (lo, hi),
        ..
    }) = report.verdict
        && let Some(upper) = sweep.bound.upper()
    {
        let reach = geom_core::Interval::from_bounds(lo, hi);
        // Read as the verifier reads a pair's separation against this
        // bound. It is the cue; no answer is taken from it.
        let _ = topo::clearance::Ask::Within { bound: upper }.confirms(reach, b);
    }
    // **The seats' material** (ERROR-DESIGN E3): a body seat selects
    // its material, a face seat its face. Past a verdict that certified
    // every face pair apart, `topo::clearance::buried` reads whether a
    // part of one seat lies in the other's material: on this lane's
    // bodies where a part stands past the other's reach, and on the
    // `f64` rebuild only for a part nested in it. Over a drive leaf the
    // rebuild stands at the box's midpoint, and the faces apart at every
    // point of the box, a part's side of the other's boundary is the
    // same at each, so the midpoint's reading is the box's. One seat
    // read twice is the self-clearance, whose material is not asked.
    let selects = |i: usize| match read[i].1.key {
        names::EntityKey::Body => topo::clearance::Selects::Material,
        _ => topo::clearance::Selects::Faces,
    };
    let evidence = crate::clearance::pairs(report.verdict.clone());
    let evidence = if sa.same_body(&sb) {
        evidence
    } else {
        topo::clearance::with_material(
            evidence,
            (sweep.bound, b),
            || {
                topo::clearance::buried(
                    [
                        (sa.read, &sa.faces, selects(0)),
                        (sb.read, &sb.faces, selects(1)),
                    ],
                    || {
                        verified.set(true);
                        bodies.clone()
                    },
                    b,
                    tol,
                )
            },
            |buried| {
                crate::clearance::Evidence::Buried(crate::clearance::BuriedWitness {
                    side: buried.side,
                    face: buried.face,
                    point: buried.point,
                })
            },
        )
    };
    let verdict = crate::clearance::verdict_of(evidence, param, sides, refused);
    let read = verified.get().then(|| {
        witness
            .and_then(|w| w.read(sides))
            .map_or(RebuildHold::Unkeyed, RebuildHold::Stood)
    });
    answer(ClearanceReport::of(verdict, &report).having_read(read))
}

/// **Where a clearance's side is read**: output `index` of node `at`,
/// and the path of the pick it reads one piece of that output by, if any.
type SideAt<'p> = ((RecipeNodeId, u32), Option<&'p [crate::VarId]>);

/// **The `f64` rebuild a clearance's verifier reads**, and the parameter
/// point it stands at: the nominal document where the evaluation is
/// over no box, the box's midpoint where it is over one
/// ([`crate::clearance::midpoint_of`]). A pair is a witness about the
/// box only where the rebuild is a point of it.
#[derive(Debug)]
pub(crate) struct Witnessing<'a> {
    /// The rebuild's results.
    pub results: Results<'a, f64>,
    /// The point it stands at, as offsets from the nominal.
    pub param: crate::clearance::ParamWitness,
}

impl Witnessing<'_> {
    /// **What a verifier reading `sides` of this rebuild stands on**
    /// ([`crate::clearance::RebuildRead`]): its point, and the rebuild's
    /// content key at each side. `None` where a side has no key: the
    /// verifier reads no body there.
    pub(crate) fn read(
        &self,
        sides: [(RecipeNodeId, u32); 2],
    ) -> Option<crate::clearance::RebuildRead> {
        let key = |(at, _): (RecipeNodeId, u32)| {
            self.results
                .get(&at)
                .and_then(super::NodeResult::content_key)
        };
        Some(crate::clearance::RebuildRead {
            param: self.param.clone(),
            sides,
            keys: [key(sides[0])?, key(sides[1])?],
        })
    }

    /// The two seats' bodies in the rebuild — output `index` of node
    /// `at`, or the piece of it a pick's path reaches, each — read into
    /// the frame the lane's pair is decided in.
    ///
    /// # Errors
    ///
    /// The prose of what the rebuild could not read.
    fn bodies(&self, sides: [SideAt<'_>; 2]) -> Result<[topo::Seat<'_, f64>; 2], String> {
        let framed = |((at, index), pick): SideAt<'_>| {
            let no_body = |e| format!("the f64 rebuild has no body for a seat: {e:?}");
            let stand = super::stand_in(self.results.get(&at), at, || {
                super::NodeStanding::NotInDocument { node: at }
            });
            match (stand, pick) {
                // A pick's seat is the piece its path reaches, as the lane
                // read it (`pick_of`).
                (Ok(Stand::Value(value)), Some(path)) => {
                    let pieces = value.carry.pieces.as_deref();
                    let piece = super::Reached::along(pieces, path).map_err(|at| {
                        format!("the f64 rebuild's copy holds no piece at step {at} of a pick")
                    })?;
                    match piece.bodies() {
                        [Some(body)] if !piece.family() => Ok(body),
                        _ => Err("the f64 rebuild's piece at a pick is no one body".to_owned()),
                    }
                }
                (Ok(Stand::Family(_)), Some(_)) => {
                    Err("the f64 rebuild's copy at a pick is a family".to_owned())
                }
                // A family's seat is its member at `index`, among the
                // bodies its read gathers (`FamilyResult::bodies`).
                (Ok(Stand::Family(family)), None) => {
                    crate::names::interrogate::family_output_body(family, index).map_err(no_body)
                }
                (Ok(Stand::Value(value)), None) => {
                    crate::names::interrogate::output_body(&value.payload, index).map_err(no_body)
                }
                (Err(_), _) => {
                    let kind = NodeErrorKind::MissingInput { input: at };
                    Err(format!("the f64 rebuild has no value for a seat: {kind}"))
                }
            }
        };
        let (fa, fb) = (framed(sides[0])?, framed(sides[1])?);
        let computing =
            super::Framed::computing_among([fa, fb]).unwrap_or_else(|| unreachable!("two seats"));
        // A reader: each seat's body as it stands, no taker's finish.
        let read = |f| {
            computing.seat(f).map_err(|motion| {
                format!(
                    "the f64 rebuild could not read a seat into the frame its pair is decided \
                     in: {}",
                    NodeErrorKind::Motion(motion)
                )
            })
        };
        Ok([read(fa)?, read(fb)?])
    }
}

/// **An assertion's verdict** (E10): compare the value this node reads
/// against its bound, and report.
///
/// Report-ONLY: no op accepts a verdict as an operand, and nothing here
/// touches the value or the document.
fn wire_assertion<T: topo::AtRestPolicy + Decide>(
    (value_dim, bound_dim): (crate::expr::Dimension, crate::expr::Dimension),
    relation: crate::measure::AssertionRelation,
    payload: &super::Payload<T>,
    tol: Tol,
) -> OpResult<T> {
    let [value, bound] = payload.values[..] else {
        unreachable!("a value claim's payload is its value and its bound")
    };
    // The bound's DECLARED dimension must agree (units erase at the
    // evaluation boundary), through the rule the document doors ask.
    if crate::node::AssertionBoundFault::against(value_dim, bound_dim).is_some() {
        return Err(NodeErrorKind::AssertionDimension {
            measured: value_dim,
            bound: bound_dim,
        });
    }
    Ok(OpOut::plain(
        ValuePayload::Assertion(crate::measure::decide_assertion(
            value,
            bound,
            relation,
            band(tol)?,
        )),
        names::empty(),
    ))
}

/// **The split's lowering**: one body and one POSE operand in, read as
/// a parting plane ([`crate::verbs::split::plane_of`]), TWO sides out
/// under one record, stamped in one index space.
///
/// # Refusals
///
/// A tool that is not a plane pose is `WrongOperand`, decided before
/// any verb exists. Failure of the op itself is
/// [`NodeErrorKind::Split`] through [`verb_refused`]; nothing here
/// re-derives the plane. An operand record the carry onto the sides
/// refuses is [`NodeErrorKind::ContactCarry`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_split<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (target_read, target): (crate::VarId, RecipeNodeId),
    (tool, tool_read): (pose::Posed<T>, crate::pose::RoleRead<crate::VarId>),
    (doc, results): (&crate::doc::Doc<ProfileProgram>, &View<'_, T>),
    tol: Tol,
) -> OpResult<T> {
    // A split of ∅ is ∅ on both sides.
    if reads_empty(results, target)? {
        return Ok(empty_split(target_read));
    }
    // It computes in its operand's frame, its tool read into it.
    let operand = read_body(results, target)?;
    let body = operand
        .holding()
        .finished(tol)
        .map_err(NodeErrorKind::unfinished(target))?;
    let tool = &tool.read_into(operand.frame(), band(tol)?)?;
    let plane = crate::verbs::split::plane_of(tool).unwrap_or_else(|| {
        unreachable!(
            "the door admits a {} alone at a split's tool, not {}",
            super::phrase::PLANE_POSE,
            tool.kind()
        )
    });
    let verbs::SplitOut {
        above,
        below,
        record: naming,
        coincidences,
        made,
    } = verbs::Split { plane }
        .run_split(&body, tol)
        .map_err(verb_refused)?;
    let target_value = value_as(results, target, super::family::BODY)?;
    let target_table = read_table(target_value);
    let side = |part: SplitPart<T>, groups| match part {
        SplitPart::Body(b) => SplitSide::Body(
            super::Framed::in_frame(Arc::new(b), operand.frame().clone()).grouped(groups),
        ),
        SplitPart::Empty => SplitSide::Empty,
    };
    let above = side(above, grouped_past(target_value, &operand, &made[0]));
    let below = side(below, grouped_past(target_value, &operand, &made[1]));
    let as_body = |s: &SplitSide<T>| match s {
        SplitSide::Body(b) => Some(b.holding().clone()),
        SplitSide::Empty => None,
    };
    let (ab, bb) = (as_body(&above), as_body(&below));
    let emitted = names::name_split(
        id,
        ab.as_deref(),
        bb.as_deref(),
        &naming,
        target,
        &target_table,
        &body,
    )
    .map_err(NodeErrorKind::Naming)?;
    // Each half is its own output with its own names (N1, the scope).
    let outputs = emitted
        .iter()
        .map(|half| {
            super::OutputNames::new(
                Arc::clone(&half.table),
                Arc::new(names::FragmentGroups::minted(&half.groups)),
            )
        })
        .collect();
    split_out(ValuePayload::Split { above, below }, outputs, target_read)
        .recording(
            &coincidences,
            &crate::coincide::RowInputs {
                a: (target_read, &target_table),
                b: None,
                tool: Some(tool_read),
            },
        )?
        .reading_made(doc, id, made.into())
}

/// A split's two halves and their names: each side's carry at its
/// half's output body, its body holding the records the split's door
/// carried onto it, citing the operand's read.
fn split_out<T: topo::AtRestPolicy + Decide>(
    payload: ValuePayload<T>,
    outputs: Vec<super::OutputNames>,
    target_read: crate::VarId,
) -> OpOut<T> {
    let sides = [(); 2].map(|()| {
        super::Carry::default().recording(
            super::Citing::Own,
            vec![crate::coincide::CitedInput::Read(target_read)],
        )
    });
    OpOut::per_output(payload, outputs).carrying(super::Carry {
        members: Some(Arc::from(sides)),
        ..super::Carry::default()
    })
}

/// **A split of ∅**: both halves ∅, each named by nothing.
fn empty_split<T: topo::AtRestPolicy + Decide>(target_read: crate::VarId) -> OpOut<T> {
    split_out(
        ValuePayload::Split {
            above: SplitSide::Empty,
            below: SplitSide::Empty,
        },
        vec![super::OutputNames::new(names::empty(), Arc::default()); 2],
        target_read,
    )
}

/// **A mirror** (D10 `[repetition]`): the body `source` defines,
/// reflected across `plane` ([`super::Held::moved`] at a reflection),
/// a construction, not a copy. The door keeps
/// every arena key, so the image carries the source's names verbatim,
/// and carries what the source carries as a copy carries it
/// ([`super::Carry::copied`]): its records, findings and census, each
/// meeting inside it the source's. No rigid motion
/// stands the source's pieces in the image, so it holds none.
///
/// A refusal of the reflection's data map reads
/// [`NodeErrorKind::Mirror`]. No pin reaches that arm: no finished body
/// known here makes the re-mint refuse. A reflection keeps every
/// distance, so each re-minted pcurve row reads its source's margins,
/// which certified, up to the reflected data's rounding, and no fixture
/// holds a margin within that rounding of its band's edge.
fn wire_mirror<T: Decide + topo::AtRestPolicy>(
    read: crate::VarId,
    source: RecipeNodeId,
    plane: pose::Posed<T>,
    results: &View<'_, T>,
    tol: Tol,
) -> OpResult<T> {
    // A mirror of ∅ is ∅.
    if reads_empty(results, source)? {
        return Ok(OpOut::empty());
    }
    // It computes in its source's frame, its plane read into it.
    let body = read_body(results, source)?;
    let plane = &plane.read_into(body.frame(), band(tol)?)?;
    let PoseValue::Plane { normal, offset } = plane else {
        unreachable!(
            "the door admits a plane alone at a mirror's plane, not {}",
            plane.kind()
        )
    };
    let reflection =
        topo::Reflection::across_unit(PoseValue::plane_foot(*normal, *offset), *normal);
    // The image is what its source holds, moved by the reflection: of
    // the same kind, its verdict carried.
    let image = body
        .holding()
        .moved_by(&topo::Isometry::Improper(reflection), tol)
        .map_err(|refused| match refused {
            topo::MoveError::Map(error) => NodeErrorKind::Mirror(error),
            topo::MoveError::NotFinished(findings) => {
                NodeErrorKind::stood(super::StoodBy::Reflection)(findings)
            }
        })?;
    let value = value_as(results, source, super::family::BODY)?;
    let table = read_table(value)
        .project(0)
        .map_err(|dup| NodeErrorKind::Naming(names::NamingError::from(dup)))?;
    let table = names::finish(table, &image, 0).map_err(NodeErrorKind::Naming)?;
    Ok(OpOut::plain(
        // The image stands where the copy's frame puts it, which the
        // reflection can carry past its source's reach: the result asks
        // where it stands.
        ValuePayload::Body(
            super::Framed::held(image, body.frame().clone())
                .grouped(body.groups().cloned())
                .asked_where_it_stands(super::StoodBy::Reflection, tol)?,
        ),
        Arc::new(table),
    )
    .carrying(value.carry.copied(
        super::carry::Stands::Reflected,
        &crate::coincide::CitedInput::Read(read),
    )?))
}

/// **The index values a node's indexed read at `seat` writes**: its
/// `rank` index slots, in order.
fn seat_indices<T>(
    vals: &SlotValues<T>,
    seat: crate::OperandSlot,
    rank: usize,
) -> Result<Vec<i64>, NodeErrorKind> {
    (0..rank)
        .map(|k| {
            let slot = SlotId::Index { seat, k };
            slots::count(vals, slot).ok_or(NodeErrorKind::MissingSlot { slot })
        })
        .collect()
}

/// **The member of `of`'s family at the index values `at`**: its place
/// among the family's members, and its own value. A read of another
/// rank, or at values no member stands at, refuses as one out of range
/// ([`NodeErrorKind::MemberOutOfRange`]).
fn member_at<'v, T: topo::AtRestPolicy + Decide>(
    of: RecipeNodeId,
    members: &'v super::members::Members<T>,
    at: &[i64],
) -> Result<(u32, &'v super::NodeValue<T>), NodeErrorKind> {
    let out = || NodeErrorKind::MemberOutOfRange {
        input: of,
        at: at.to_vec(),
    };
    if at.len() != members.over.len() {
        return Err(out());
    }
    let narrow: Vec<u32> = at
        .iter()
        .map(|&v| u32::try_from(v).ok())
        .collect::<Option<_>>()
        .ok_or_else(out)?;
    let index = members.position(&narrow).ok_or_else(out)?;
    let place = names::narrow(index, names::Numbered::OutputBody).map_err(NodeErrorKind::Naming)?;
    Ok((place, &members.members[index].1))
}

/// **The member a selection's body read picks** (REFERENCES DM3,
/// `xs[i]`): the family's operation and the member's index values, the
/// selection's own `Count` variables evaluated in `params`, which binds
/// the member a per-member reader stands for. `None` for a plain read.
pub(super) fn selection_member<T: Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    slot: crate::OperandSlot,
    select: &crate::var::Select,
    params: &crate::expr::VarEnv<T>,
) -> Result<Option<(RecipeNodeId, Vec<i64>)>, NodeErrorKind> {
    let body = doc.selected_body(select);
    if !body.is_indexed() {
        return Ok(None);
    }
    let family = super::read_at(doc, slot, body.read)?;
    let at = body
        .at
        .iter()
        .enumerate()
        .map(|(k, &index)| {
            crate::expr::eval_var_count(index, params).map_err(|source| NodeErrorKind::Expr {
                slot: SlotId::Index { seat: slot, k },
                source,
            })
        })
        .collect::<Result<Vec<i64>, _>>()?;
    Ok(Some((family, at)))
}

/// **The index values of a source's member read** (VARIABLES VR4), each
/// `Count` evaluated under `params`.
fn source_indices<T: Decide>(
    seat: crate::OperandSlot,
    body: &crate::BodyRead<crate::VarId>,
    params: &crate::expr::VarEnv<T>,
) -> Result<Vec<i64>, NodeErrorKind> {
    body.at
        .iter()
        .enumerate()
        .map(|(k, &index)| {
            crate::expr::eval_var_count(index, params).map_err(|source| NodeErrorKind::Expr {
                slot: SlotId::Index { seat, k },
                source,
            })
        })
        .collect()
}

/// **The place of the member a selection's body read picks** among its
/// family's bodies ([`selection_member`]), `None` for a plain read.
fn member_place<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: crate::OperandSlot,
    select: &crate::var::Select,
    params: &crate::expr::VarEnv<T>,
) -> Result<Option<u32>, NodeErrorKind> {
    let Some((family, at)) = selection_member(doc, slot, select, params)? else {
        return Ok(None);
    };
    results.member(family, &at).map(|(place, _)| Some(place))
}

/// **The table a selection's names are**: the body's own. For a member
/// read, the member's own value's table ([`selection_member`]), read
/// off the family's members in `results`; a member that is a boolean's
/// empty result refuses as an empty operand. For a plain read, `at`'s.
fn selection_table<T: topo::AtRestPolicy + Decide>(
    member: Option<&(RecipeNodeId, Vec<i64>)>,
    results: &View<'_, T>,
    (at, port): (RecipeNodeId, u8),
) -> Result<Arc<NameTable>, NodeErrorKind> {
    let Some((family, at)) = member else {
        return Ok(read_table(value_as(results, at, super::family::BODY)?));
    };
    let held = results.holder(*family, at)?;
    let (_, own) = member_at(*family, &held.members, at)?;
    // The member's own names at the port the selection reads: a split's
    // half's own, at its half's port.
    let place = member_port(held, own, port)?;
    if place.body.is_none() {
        return Err(NodeErrorKind::EmptyOperand { input: *family });
    }
    Ok(place.names.shared_table())
}

/// The reads `node`'s operands make, each at its seat, in field order:
/// a pose read directly off a cell as that cell, a selection, which
/// [`reads_projected`] reads in the body it states.
fn body_rows(
    node: &Node<ProfileProgram>,
    doc: &crate::doc::Doc<ProfileProgram>,
) -> Vec<(crate::OperandSlot, crate::VarId)> {
    node.operand_rows()
        .into_iter()
        .map(|(seat, var)| {
            let cell = pose::read_directly_off(doc, var).map_or(var, |(cell, _)| cell);
            (
                seat,
                if doc.selection(cell).is_some() {
                    cell
                } else {
                    var
                },
            )
        })
        .collect()
}

/// **The member a read at a seat picks**: the family's operation and
/// the member's index values. A selection's by its own indices
/// ([`selection_member`]), a source's by its own, a node's indexed read
/// by its index slots. `None` for a read that picks none, a pick's
/// among them ([`pick_of`] reads its copy's piece).
fn member_read<T: Decide>(
    node: &Node<ProfileProgram>,
    doc: &crate::doc::Doc<ProfileProgram>,
    (seat, row): (crate::OperandSlot, crate::VarId),
    vals: &SlotValues<T>,
    params: &crate::expr::VarEnv<T>,
) -> Result<Option<(RecipeNodeId, Vec<i64>)>, NodeErrorKind> {
    let select = doc.selection(row);
    let sourced = match select {
        Some(select) => doc.selected_body(select),
        None => doc.through_sources(row),
    };
    let var = sourced.read;
    if doc.pick(var).is_some() {
        return Ok(None);
    }
    Ok(match select {
        Some(select) => selection_member(doc, seat, select, params)?,
        None if sourced.is_indexed() => Some((
            super::read_at(doc, seat, var)?,
            source_indices(seat, &sourced, params)?,
        )),
        // A splice's key is a row's, which its list reads
        // ([`spliced_family`]).
        None => match node
            .body_read(seat)
            .filter(|read| read.is_indexed() && node.family_read(seat).is_none())
        {
            Some(read) => Some((
                super::read_at(doc, seat, var)?,
                seat_indices(vals, seat, read.at.len())?,
            )),
            None => None,
        },
    })
}

/// **The value a read at a seat is**, where that is not the value of
/// the operation it reads: a split's port is that half (FORK-1: a
/// split defines two bodies); an indexed read at a body seat
/// ([`crate::BodyRead`], DM3) is the family's member its index picks
/// ([`member_at`]). Either is the body alone with the operation's
/// part count: a half with its own output's table (N1, the scope), a
/// member with the family's table projected onto it
/// ([`NameTable::project`]), so an indexed read and the `Part` spelling
/// of it give one value. The view `results` with each such operation's
/// value replaced, or `None` when no read in `rows` is either. A member
/// is the one the read's list entry picks ([`View::projected_member`]).
///
/// Every body seat resolves through here, one read at a time, each in
/// its own seat's view (`run_op`): two reads of one operation are two
/// bodies, which one view keyed by the operation cannot hold.
fn reads_projected<'r, T: topo::AtRestPolicy + Decide>(
    node: &Node<ProfileProgram>,
    rows: &[(crate::OperandSlot, crate::VarId)],
    doc: &crate::doc::Doc<ProfileProgram>,
    (results, vals, params): (&View<'r, T>, &SlotValues<T>, &crate::expr::VarEnv<T>),
) -> Result<Option<View<'r, T>>, NodeErrorKind> {
    let mut replaced: Vec<reads::Replacement<T>> = Vec::new();
    for &(seat, row) in rows {
        // A selection is read in the body it states, and a source as the
        // body it reads: a member read of a source by its own indices.
        let var = match doc.selection(row) {
            Some(select) => doc.selected_body(select),
            None => doc.through_sources(row),
        }
        .read;
        if let Some((_, path)) = doc.pick_path(var) {
            let placement = super::read_at(doc, seat, var)?;
            let indexed = node
                .body_read(seat)
                .is_some_and(crate::BodyRead::is_indexed);
            let (at, value) = pick_of((var, &path), placement, indexed, results)?;
            replaced.push(reads::Replacement {
                at,
                value,
                projected: reads::Projected::Part,
            });
            continue;
        }
        if let Some((family, at)) = member_read(node, doc, (seat, row), vals, params)? {
            // A member read reads the member at its port alone, the half
            // of a split of each member at its half's port (D10
            // `[repetition]`); a read of one value takes no member.
            let port = port_of(doc, var, family);
            let held = results.bound(family);
            let mut member = results.projected_member(family, port, &at)?;
            // A member read at its binder's own indices, inside the
            // binder, is the member the reader stands at (D10
            // `[repetition]`): it answers that member's own table, as
            // the member evaluated.
            let select = doc.selection(row);
            let sourced = doc.through_sources(row);
            let written = match select {
                Some(select) => doc.selected_body(select),
                None if sourced.is_indexed() => sourced.clone(),
                None => node
                    .body_read(seat)
                    .cloned()
                    .unwrap_or_else(|| crate::BodyRead::plain(var)),
            };
            let own = held.is_some()
                && doc
                    .operation_of(written.read)
                    .is_some_and(|at| at == member.at)
                && doc
                    .outputs(member.at)
                    .iter()
                    .find_map(|&out| doc.yielding(out))
                    .is_some_and(|binder| doc.binder_indices(binder) == written.at);
            if let Some(names) = held.filter(|_| own).and_then(|held| held.output(port)) {
                member.value.outputs = Arc::from([names.clone()]);
            }
            replaced.push(member);
            continue;
        }
        replaced.extend(split_port(var, doc, results)?);
    }
    Ok(results.with_replaced(replaced))
}

/// **The table a read of member `at` of the family `node` evaluated to
/// holds at its port `port`** ([`reads::member_projected`], `xs[i]`):
/// for the test support only. `None` where `node` evaluated to no
/// family.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn projected_table<T: topo::AtRestPolicy + Decide>(
    ev: &super::Evaluation<T>,
    node: RecipeNodeId,
    port: u8,
    at: &[i64],
) -> Option<Result<Arc<NameTable>, NodeErrorKind>> {
    let family = ev.result(node).and_then(super::NodeResult::family)?;
    Some(
        reads::member_projected(family, port, at).map(|(_, _, value)| {
            value
                .output(0)
                .map_or_else(Arc::default, |names| Arc::new(names.table().clone()))
        }),
    )
}

/// **One piece of a copy, read by its pick** ([`crate::VarDef::Pick`]):
/// the copy's pieces walked by the pick's path, the piece reached where
/// its holder stands, with its own names, and what it carries as a copy
/// carries it ([`super::Carry::copied`]), its source the piece's read. A
/// path naming no piece, and a piece that is a family, refuse typed:
/// which pieces a copy holds is this evaluation's to answer. No door
/// admits an index at a pick, which reads one body.
fn pick_of<T: topo::AtRestPolicy + Decide>(
    (var, path): (crate::VarId, &[crate::VarId]),
    placement: RecipeNodeId,
    indexed: bool,
    results: &View<'_, T>,
) -> Result<(RecipeNodeId, super::NodeValue<T>), NodeErrorKind> {
    let value = value_as(results, placement, super::family::BODY)?;
    let reached = super::Reached::along(value.carry.pieces.as_deref(), path)
        .map_err(|at| NodeErrorKind::NoSuchPiece { pick: var, at })?;
    if reached.family() || indexed {
        return Err(NodeErrorKind::PieceShape {
            pick: var,
            family: reached.family(),
        });
    }
    let [body] = reached.bodies() else {
        unreachable!("a piece that is a body holds one place")
    };
    let body = body.clone();
    // The piece already stands where its holder stands.
    let carry = reached.carry().copied(
        super::carry::Stands::Still,
        &crate::coincide::CitedInput::Read(reached.read()),
    )?;
    // A piece that is ∅ is read as ∅.
    let Some(body) = body else {
        return Ok((placement, OpOut::empty_in(value, carry)));
    };
    let table = reached.names().map_err(NodeErrorKind::Naming)?;
    let table = names::finish((*table).clone(), body.body(), 0).map_err(NodeErrorKind::Naming)?;
    Ok((
        placement,
        super::NodeValue {
            payload: ValuePayload::Body(body),
            outputs: Arc::new([super::OutputNames::new(Arc::new(table), Arc::default())]),
            carry,
            ..value.clone()
        },
    ))
}

/// [`reads_projected`] of the one selection `var` read at `slot` where
/// no seat row holds it — a pose definition's read, a traced face: the
/// member its body read picks ([`selection_member`]), or the split's
/// half it reads. Any other read is its split port's alone.
pub(super) fn project_selection<'r, T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    slot: crate::OperandSlot,
    var: crate::VarId,
    results: &View<'r, T>,
    params: &crate::expr::VarEnv<T>,
) -> Result<Option<View<'r, T>>, NodeErrorKind> {
    let read = doc
        .selection(var)
        .map_or(var, |select| doc.selected_body(select).read);
    match reads::selection_read(doc, slot, var, params)? {
        Some((family, at)) => {
            let member = results.projected_member(family, port_of(doc, read, family), &at)?;
            Ok(results.with_replaced(vec![member]))
        }
        None => project_ports(&[read], doc, results),
    }
}

/// [`reads_projected`]'s split ports alone, for reads no seat holds: a
/// pose definition's reads are projected here on their own, since the
/// half a pose reads need not be the one its reader's body is.
pub(super) fn project_ports<'r, T: topo::AtRestPolicy + Decide>(
    reads: &[crate::VarId],
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'r, T>,
) -> Result<Option<View<'r, T>>, NodeErrorKind> {
    let mut replaced = Vec::new();
    for &var in reads {
        replaced.extend(split_port(var, doc, results)?);
    }
    Ok(results.with_replaced(replaced))
}

/// The half a read of a split's port is, projected, keyed by the split;
/// `None` when `var` reads no split by port.
fn split_port<T: topo::AtRestPolicy + Decide>(
    var: crate::VarId,
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
) -> Result<Option<reads::Replacement<T>>, NodeErrorKind> {
    let Some((split, port)) = doc
        .var(var)
        .and_then(|held| held.def().output())
        .filter(|(split, _)| matches!(doc.node(*split), Some(Node::Split { .. })))
    else {
        return Ok(None);
    };
    let half = SplitHalf::of_output_body(u32::from(port))
        .unwrap_or_else(|| unreachable!("a split defines a port per half"));
    // A split inside a binder, `{k in xs: split(xs[k])}`, is a family
    // of splits (D10 `[repetition]`): a reader of its yielded half
    // outside the binder reads the family of bodies it yields through
    // the one door ([`super::FamilyResult::bodies`]), at a seat that
    // takes a family; inside it, the split read is the reader's own
    // member, read here.
    if let Some(Stand::Family(_)) = results.get(split) {
        return Ok(None);
    }
    let value = value_as(results, split, super::family::SPLIT)?;
    let ValuePayload::Split { above, below } = &value.payload else {
        return Err(wrong_operand(value, split, super::family::SPLIT));
    };
    // A half the plane leaves empty is ∅, read as each seat reads ∅.
    let side = match half {
        SplitHalf::Above => above,
        SplitHalf::Below => below,
    };
    let at = half.output_body() as usize;
    let SplitSide::Body(body) = side else {
        return Ok(Some(reads::Replacement {
            at: split,
            value: OpOut::empty_in(value, value.carry.member(at).clone()),
            projected: reads::Projected::Part,
        }));
    };
    let body = body.clone();
    // The half's names are its own output's (N1, the scope).
    let names = value.output(port).cloned().unwrap_or_else(|| {
        unreachable!(
            "split {split:?}'s value holds no name table for its {half:?} half (port {port}), \
             though the split's lowering names each half's output"
        )
    });
    let (of, _, projected) = projected(split, value, body, names, half.output_body())?;
    // A half carries its own side's records, keyed in its arena.
    let carry = value.carry.member(at).clone();
    Ok(Some(reads::Replacement {
        at: of,
        value: super::NodeValue { carry, ..projected },
        projected: reads::Projected::Part,
    }))
}

/// `value`'s output `index` as the body alone, at output 0, with that
/// output's names.
fn projected<T: topo::AtRestPolicy + Decide>(
    of: RecipeNodeId,
    value: &super::NodeValue<T>,
    body: super::Framed<T>,
    names: super::OutputNames,
    index: u32,
) -> Result<(RecipeNodeId, u32, super::NodeValue<T>), NodeErrorKind> {
    let names = super::OutputNames::new(
        names::finish_shared(names.shared_table(), body.body(), 0)
            .map_err(NodeErrorKind::Naming)?,
        names.shared_groups(),
    );
    Ok((
        of,
        index,
        super::NodeValue {
            payload: ValuePayload::Body(body),
            outputs: Arc::new([names]),
            ..value.clone()
        },
    ))
}

/// **One member of an n-ary boolean, as read and not yet finished** —
/// a union's or an intersect's member, or a subtract's body kept or
/// tool: the read it came through, which keys its names but for a body
/// that a subtract keeps, whose names pass on; its body in
/// its own frame and its own table. The fold finishes it in its own
/// frame, once ([`MemberRead::taken`]), and places it in the frame it
/// computes in, where the n-ary door moves it (`topo::nary_placed`).
#[derive(Clone)]
struct MemberRead<T: topo::AtRestPolicy + Decide> {
    read: crate::VarId,
    /// Its place in the node's list as spelled, a member that is ∅
    /// counted though it holds no body to read (a subtract's kept body
    /// 0, its tools after): the place a row, a step or a refusal names.
    place: u32,
    /// The node it is read from: the operand a refusing take names.
    node: RecipeNodeId,
    /// Where it stands: its body in its own frame.
    framed: super::Framed<T>,
    table: Arc<NameTable>,
    /// What its body carries, as a reader reads it
    /// ([`super::Carry::kept`]): its records, carried into the fold step
    /// that joins it (D1 (ii)), and what a boolean of it alone carries
    /// on ([`lone_member`]).
    carry: super::Carry<T>,
    /// The member as an intersect distributes over it, where it holds
    /// pieces ([`distribute`]).
    pieces: Option<Arc<distribute::Operand<T>>>,
}

/// **One member of an n-ary boolean, as the fold reads it**:
/// a [`MemberRead`] taken, its body finished in its own frame; the fold
/// places it in its computing frame. After the run it is the member as
/// the run read it: a member the n-ary door moved is its image in the
/// computing frame, `framed` and `body` alike.
#[derive(Clone)]
struct Member<T: topo::AtRestPolicy + Decide> {
    read: crate::VarId,
    /// Its place as spelled ([`MemberRead::place`]).
    place: u32,
    /// Where it stands: its body and the frame it is in.
    framed: super::Framed<T>,
    /// Its finished body, in `framed`'s frame.
    body: Arc<T::Finished>,
    table: Arc<NameTable>,
    /// What its body carries ([`MemberRead::carry`]).
    carry: super::Carry<T>,
}

impl<T: Decide + topo::AtRestPolicy> MemberRead<T> {
    /// `whole` at `place`, met piece by piece where the node
    /// `distributes` over it. The one read of it serves both: a door's
    /// census is asked for once, and is on the node's log once.
    fn whole(whole: distribute::Operand<T>, place: u32, distributes: bool) -> Self {
        Self {
            read: whole.read,
            place,
            node: whole.node,
            framed: whole.body.clone(),
            table: Arc::clone(&whole.table),
            carry: whole.carry.clone(),
            pieces: distributes.then(|| Arc::new(whole)),
        }
    }

    /// **This member taken** as the Boolean takes it
    /// ([`super::Held::finished`]), in its own frame: the fold places it
    /// in its computing frame and the n-ary door moves it there
    /// (`topo::nary_placed`), so its record is what is finished.
    fn taken(&self, tol: Tol) -> Result<Member<T>, NodeErrorKind> {
        let body = self
            .framed
            .holding()
            .finished(tol)
            .map_err(NodeErrorKind::unfinished(self.node))?;
        let framed = self.framed.clone();
        Ok(Member {
            read: self.read,
            place: self.place,
            framed,
            body,
            table: Arc::clone(&self.table),
            carry: self.carry.clone(),
        })
    }
}

// `Bounds` rides along for the boolean lane only: the sweep's BVH
// candidate generation reads coordinate brackets (the L7 driver-code
// allowance).
//
// Kept apart from `wire_blend`'s lowering: the operand tables, the
// contact-record carry and the typed empty success would otherwise
// become runtime arity.
/// **The subtract's lowering** (DM4): `from` cut by every tool, the
/// fold `from − t₁ − … − tₙ`. `from`'s entities keep their names, and each
/// tool's are keyed by its read ([`names::RoleSeg::From`]). None leave
/// `from` as it is
/// ([`lone_member`]); one is one pair run ([`subtract_from`]); several
/// are the n-ary fold a union's members take ([`combine_members`]),
/// `from` its first member: judged pairwise, folded in list order, named
/// by the union's end pass, so neither the names nor the judged rows say
/// in which order the tools were listed (a fold step's rows follow it,
/// as a union's do). The pair run and the fold name an entity alike
/// (`names/README.md`: the face rule is one for the union, the
/// intersect and the subtract), so a tool added or dropped renames
/// nothing the other tools' cuts made. A `from` that holds pieces is
/// cut piece by piece ([`distribute`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn wire_subtract<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (from_read, from_at, results): (crate::VarId, RecipeNodeId, &View<'_, T>),
    tools: Vec<MemberRead<T>>,
    doc: &crate::doc::Doc<ProfileProgram>,
    boolean_sweep: topo::SweepStrategy,
    tol: Tol,
) -> OpResult<T> {
    // `∅ − t = ∅`.
    if reads_empty(results, from_at)? {
        return Ok(OpOut::empty());
    }
    let from = distribute::Operand::read(results, from_at, from_read, doc, tol)?;
    match <[MemberRead<T>; 1]>::try_from(tools) {
        Ok([tool]) => {
            // A body with pieces is taken piece by piece.
            let body_a = match from.carry.pieces {
                None => Some(from.taken(tol)?),
                Some(_) => None,
            };
            let tool = distribute::Operand {
                node: tool.node,
                read: tool.read,
                body: tool.framed,
                table: tool.table,
                carry: tool.carry,
                seat: tool.read,
                wraps: Vec::new(),
                through: None,
            };
            // The tool taken in its own frame, once: read as it stands
            // wherever a cut computes in that frame.
            let body_b = tool.taken(tol)?;
            subtract_from(id, (&from, body_a), (&tool, &body_b), boolean_sweep, tol)
        }
        Err(tools) if tools.is_empty() => {
            let body = from.taken(tol)?;
            lone_member(
                id,
                true,
                &Member {
                    read: from.read,
                    place: 0,
                    framed: from.body.clone(),
                    body,
                    table: Arc::clone(&from.table),
                    carry: from.carry.clone(),
                },
            )
        }
        Err(tools) => {
            let distributes = from.carry.pieces.is_some();
            let first = MemberRead::whole(from, 0, distributes);
            // The kept body is place 0, so each tool's place is one on.
            let tools = tools.into_iter().map(|tool| MemberRead {
                place: tool.place + 1,
                ..tool
            });
            let members = core::iter::once(first).chain(tools).collect();
            combine_members(
                BooleanOp::Subtract,
                id,
                own_read(doc, id),
                members,
                boolean_sweep,
                tol,
            )
        }
    }
}

/// `from` cut by `tool`, by piece where `from` holds pieces. Each cut
/// computes in its `from`'s frame, or the tool's where only that one is
/// in its space's coordinates, and reads the other into it
/// ([`super::Framed::relative`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn subtract_from<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (from, body_a): (&distribute::Operand<T>, Option<Arc<T::Finished>>),
    (b, body_b): (&distribute::Operand<T>, &Arc<T::Finished>),
    boolean_sweep: topo::SweepStrategy,
    tol: Tol,
) -> OpResult<T> {
    if from.carry.pieces.is_some() {
        let outs = from
            .units()?
            .iter()
            .map(|unit| {
                let out = subtract_from(id, (unit, None), (b, body_b), boolean_sweep, tol)?;
                Ok((unit.read, unit.through, out))
            })
            .collect::<Result<Vec<_>, NodeErrorKind>>()?;
        return distribute::assembled(id, distribute::Assembling::Cut, outs, tol);
    }
    // Its names as the seat spells them, which the cut passes on.
    let table = from.spelled()?;
    let body_a = match body_a {
        Some(body) => body,
        None => from.taken(tol)?,
    };
    // It computes in `from`'s frame unless only the tool is in its space's
    // coordinates ([`super::Framed::computing_among`]).
    let computing = super::Framed::computing_among([&from.body, &b.body])
        .unwrap_or(&from.body)
        .frame()
        .clone();
    let body_a_placed = from.placed_in(&computing, &body_a)?;
    let body_b_placed = b.placed_in(&computing, body_b)?;
    let verbs::PlacedPairOut {
        out,
        a: read_a,
        b: read_b,
    } = verbs::Boolean {
        op: BooleanOp::Subtract,
    }
    .run_pair(body_a_placed, body_b_placed, boolean_sweep, tol)
    .map_err(|refusal| match refusal {
        // A refused image names its operand, beside the one whose
        // frame the subtract computes in.
        verbs::VerbError::Placed { operand, findings } => {
            let (input, into) = match operand {
                topo::Operand::A => (from.node, b.node),
                topo::Operand::B => (b.node, from.node),
            };
            NodeErrorKind::unfinished_in(input, Some(into))(findings)
        }
        // Its site in the two operands' names: the body kept is
        // place 0, the tool place 1.
        verbs::VerbError::Boolean(error) => {
            use super::site::Side;
            NodeErrorKind::Boolean {
                site: super::Site::of(super::site::of_pair(
                    &error,
                    Side::of_input(from.read, 0, &from.table, &body_a),
                    Side::of_input(b.read, 1, &b.table, body_b),
                )),
                error: Box::new(error),
            }
        }
        refusal => verb_refused(refusal),
    })?;
    match out {
        verbs::PairOut::Empty => Ok(OpOut::empty()),
        verbs::PairOut::Out(out) => {
            let verbs::BooleanRecord {
                kind,
                naming,
                verdicts: _,
                holdings,
                lost,
            } = out.record;
            // The names, against each operand where the result stands:
            // the pass compares the result's geometry with theirs.
            let emit = |body_a: &T::Finished, body_b: &T::Finished| {
                names::name_boolean(
                    id,
                    BooleanOp::Subtract,
                    &out.body,
                    &naming,
                    &holdings,
                    &lost,
                    &names::OperandCtx {
                        node: from.node,
                        seat: names::Seat::Continued,
                        table: &table,
                        body: body_a,
                    },
                    &names::OperandCtx {
                        node: b.node,
                        seat: names::Seat::From(b.read),
                        table: &b.table,
                        body: body_b,
                    },
                    tol,
                )
            };
            let emitted = emit(&read_a, &read_b).map_err(NodeErrorKind::Naming)?;
            #[cfg(any(test, feature = "test-support"))]
            crate::test_support::probe_subtract_names(
                id,
                &emitted.table,
                [(&from.body, &body_a), (&b.body, body_b)],
                &computing,
                tol,
                |a, b| emit(a, b).ok().map(|again| again.table),
            );
            OpOut::plain(
                ValuePayload::Boolean(BooleanValue::Body {
                    body: super::Framed::in_frame(Arc::new(out.body), computing.clone()),
                    kind,
                }),
                emitted.table,
            )
            .grouped(Arc::new(names::FragmentGroups::minted(&emitted.groups)))
            .holding(
                super::Citing::Own,
                vec![
                    crate::coincide::CitedInput::Read(from.read),
                    crate::coincide::CitedInput::Read(b.read),
                ],
            )
            .recording(
                &out.coincidences,
                &crate::coincide::RowInputs {
                    a: (from.seat, &table),
                    b: Some((b.read, &b.table)),
                    tool: None,
                },
            )
        }
    }
}

/// **One row a fold step returned**, until the records are recited.
enum FoldRow {
    /// It restates given pairs' decisions: the judged rows of their
    /// verdicts, by place ([`topo::NaryStep::restates`]), each about
    /// the members' faces as they stand. A subtract's step reads a
    /// tool's face turned, so its one-carrier row states the turned
    /// relation of the judged row it restates.
    Restates(Vec<usize>),
    /// The step decided it, in member space ([`in_member_space`]).
    Decided(crate::coincide::NamedCoincidence),
    /// Two pieces of one member's line read as one line
    /// ([`joins_one_line`]): structure, and no coincidence.
    Structure,
}

/// Whether the fold row `row` joined two edges of one line: every member
/// cell that one lies along, the other lies along too. An earlier step cut
/// a member's edge, or the line that several members' edges share, and the
/// join takes the cut away. In member space the row would say that the line
/// runs on itself, which is one construction read twice, as the kernel says
/// of two pieces of one input edge.
///
/// Two edges that share a member cell and each lie along another besides
/// are not such a row: it says that those others are one line.
fn joins_one_line(row: &crate::coincide::NamedCoincidence) -> bool {
    use crate::coincide::NamedCell;
    if row.site != topo::DecisionSite::CarrierJoin {
        return false;
    }
    let mut on = row.cells.iter().map(|cell| match cell {
        NamedCell::Entity { name, .. } => names::member_cells(name),
        _ => Vec::new(),
    });
    let (Some(a), Some(b)) = (on.next(), on.next()) else {
        return false;
    };
    let within = |a: &[_], b: &[_]| a.iter().all(|cell| b.contains(cell));
    !a.is_empty() && !b.is_empty() && (within(&a, &b) || within(&b, &a))
}

/// Whether `a` and `b` make one statement: one relation between one
/// multiset of cells. Which cell a decision read first follows operand
/// order and sweep order, and says nothing about the coincidence.
fn one_statement(
    a: &crate::coincide::NamedCoincidence,
    b: &crate::coincide::NamedCoincidence,
) -> bool {
    fn sorted(r: &crate::coincide::NamedCoincidence) -> Vec<&crate::coincide::NamedCell> {
        let mut cells: Vec<&crate::coincide::NamedCell> = r.cells.iter().collect();
        cells.sort();
        cells
    }
    a.relation == b.relation && sorted(a) == sorted(b)
}

/// Whether the fold row `row` is the judged row `judged`: one statement
/// decided at one point ([`crate::coincide::NamedCoincidence::at_one_vertex`]).
/// One statement can hold at two points (an edge touching a curved face
/// at two isolated points), and a statement whose cells fix no point is
/// its own row.
fn restates(
    judged: &crate::coincide::NamedCoincidence,
    row: &crate::coincide::NamedCoincidence,
) -> bool {
    one_statement(judged, row) && judged.at_one_vertex(row)
}

/// Where `rows` holds the judged row `row` restates, pushing it where
/// none does. Two judged rows are one only when two different pairs
/// made them and they agree exactly, site, margin and discharge too:
/// that is a member read twice, whose pairs are bit-identical runs. One
/// pair's two rows are two decisions (an edge touching a curved face at
/// two isolated points), and both publish.
fn judged_at(
    rows: &mut Vec<crate::coincide::NamedCoincidence>,
    row: crate::coincide::NamedCoincidence,
) -> usize {
    rows.iter()
        .position(|r| {
            one_statement(r, &row)
                && r.origin != row.origin
                && r.site == row.site
                && r.margin == row.margin
                && r.discharge == row.discharge
        })
        .unwrap_or_else(|| {
            rows.push(row);
            rows.len() - 1
        })
}

/// **A fold step's row in member space** (DM4, "A row names member
/// cells"): each cell, named in the node's own space `own_read` by its
/// collapsed fold name, is the member cells it is made of
/// ([`names::member_cells`]).
///
/// **Of a cell merged of several, those that hold the contact.** The row says
/// where the contact lies, and a wall that an earlier cut made one face of two
/// halves holds a tool's edge in one of them, or in both. The step does not
/// say which. The rows `judged` do, each pair's own about its members as they
/// stand: a merged cell keeps those of its cells that a row of the same site
/// names with the rest of this one. It keeps all of them where no judged row
/// does. Where what is left is what a judged row says, the step's restates it.
///
/// **The relation** stays as the step read it where a member's own vertex or
/// edge lies on one member cell, in the order read. Any other row that a
/// vertex or an edge is in is the [`topo::Relation::Meet`] of the member
/// cells, sorted.
///
/// `step` is the place of the member the step folds in, and `read_keyed` the
/// read of the member that the fold keys by a variable.
///
/// # Errors
///
/// [`crate::coincide::NamedCoincidence::meet`]'s refusals.
///
/// # Panics
///
/// For a row whose cells are not named in the node's own space, the
/// only space a fold step's rows are named in; for a row other than a
/// `Meet` that is not two cells, as only a `Meet` holds more
/// (`topo::Coincidence::more`); or for a decision between two faces
/// that are not one member cell each: a fold
/// step runs with the pairwise verdicts given (`topo::nary_boolean`),
/// so a carrier pair's row is the judgement's and no step returns one.
fn in_member_space(
    row: crate::coincide::NamedCoincidence,
    own_read: crate::VarId,
    step: u32,
    read_keyed: impl Fn(crate::VarId) -> crate::VarId,
    judged: &[crate::coincide::NamedCoincidence],
) -> Result<FoldRow, names::NamingError> {
    use crate::coincide::NamedCell;
    let mut slots = row
        .cells
        .iter()
        .map(|cell| match cell {
            NamedCell::Entity { input, name } if *input == own_read => names::member_slots(name),
            _ => unreachable!(
                "fold step {step}'s row names {cell:?}, outside the node's own read \
                 {own_read:?}, though a fold step's rows are named in its two operands' tables, \
                 both keyed by that read"
            ),
        })
        .collect::<Vec<_>>();
    let entity = |(by, name): (crate::VarId, names::StableName)| NamedCell::Entity {
        input: read_keyed(by),
        name,
    };
    let small = |cell: &NamedCell| match cell {
        NamedCell::Entity { name, .. } => Some(name.kind).filter(|&k| k != names::EntityKind::Face),
        _ => None,
    };
    let lies = row.relation == topo::Relation::OnCarrier
        && row.cells.iter().any(|cell| small(cell).is_some());
    if lies || row.relation == topo::Relation::Meet {
        let said = saying_so(row.site, &slots, entity, judged);
        if !said.is_empty() {
            let named = |cell: &_| {
                let cell = entity(Clone::clone(cell));
                said.iter().any(|&j| judged[j].cells.contains(&cell))
            };
            slots
                .iter_mut()
                .flatten()
                .for_each(|slot| slot.retain(named));
            if slots.iter().flatten().all(|slot| slot.len() == 1) {
                return Ok(FoldRow::Restates(said));
            }
        }
    }
    let spelled: Vec<Vec<_>> = slots.iter().map(|slots| names::flat(slots)).collect();
    let single = |cells: &[(crate::VarId, names::StableName)]| match cells {
        [one] => Some(one.clone()),
        _ => None,
    };
    let origin = crate::coincide::RowOrigin::Fold { step };
    let two = |a: Vec<_>, b: Vec<_>| match (single(&a), single(&b)) {
        (Some(a), Some(b)) => Ok(FoldRow::Decided(crate::coincide::NamedCoincidence {
            cells: vec![entity(a), entity(b)],
            origin,
            ..row.clone()
        })),
        (a, b) => unreachable!(
            "fold step {step} decided {:?} between cells made of several member \
             cells ({a:?}, {b:?}), though a step runs with the pairwise verdicts given and \
             decides no carrier pair itself",
            row.relation
        ),
    };
    let meet = |spelled: Vec<Vec<_>>| {
        crate::coincide::NamedCoincidence::meet(
            spelled.into_iter().flatten().map(entity).collect(),
            row.site,
            (row.margin, row.discharge),
            origin,
        )
        .map(FoldRow::Decided)
    };
    if row.relation == topo::Relation::Meet {
        return meet(spelled);
    }
    let mut spelled = spelled.into_iter();
    let (Some(p), Some(x), None) = (spelled.next(), spelled.next(), spelled.next()) else {
        unreachable!(
            "fold step {step}'s {:?} row holds {} cells, though `name_rows` names a \
             kernel row's two, and more only on a `Meet`",
            row.relation,
            row.cells.len()
        )
    };
    let on = match (small(&row.cells[0]), small(&row.cells[1])) {
        (Some(kind), _) => Some((kind, &p, &x)),
        (None, Some(kind)) => Some((kind, &x, &p)),
        (None, None) => None,
    };
    match on {
        Some((kind, lies, holds)) => {
            let a_members_own = single(lies).is_some_and(|(_, name)| name.kind == kind);
            if a_members_own && single(holds).is_some() {
                two(p, x)
            } else {
                meet(vec![p, x])
            }
        }
        // A carrier pair, which a step does not decide (Panics).
        None => two(p, x),
    }
}

/// The rows of `judged`, by place, that say of their own two members what a
/// fold step's row at `site` says of the cells `slots`
/// ([`names::member_slots`]): each names a cell of every slot, and none but
/// the slots'.
fn saying_so(
    site: topo::DecisionSite,
    slots: &[Vec<Vec<names::MemberCell>>],
    entity: impl Fn(names::MemberCell) -> crate::coincide::NamedCell,
    judged: &[crate::coincide::NamedCoincidence],
) -> Vec<usize> {
    let slots: Vec<Vec<_>> = slots
        .iter()
        .flatten()
        .map(|slot| slot.iter().cloned().map(&entity).collect())
        .collect();
    if slots.iter().all(|slot| slot.len() == 1) {
        return Vec::new();
    }
    let says = |row: &crate::coincide::NamedCoincidence| {
        row.site == site
            && slots
                .iter()
                .all(|slot| row.cells.iter().any(|c| slot.contains(c)))
            && row
                .cells
                .iter()
                .all(|c| slots.iter().any(|slot| slot.contains(c)))
    };
    let places = judged.iter().enumerate();
    places
        .filter(|(_, row)| says(row))
        .map(|(j, _)| j)
        .collect()
}

/// **The union's and the intersect's lowering** (DM4): the kernel's
/// n-ary door over the members in list order (`verbs::Members`,
/// `topo::nary_boolean`), which judges the member pairs and folds
/// `((m0 ∘ m1) ∘ m2) ∘ …` with the pair boolean, one body out in the
/// `BooleanValue::Body` shape a subtract yields.
///
/// **One member builds that body and none the typed empty body**: no
/// boolean runs, and a lone member's entities are named by its read as
/// in any union ([`names::member_view`]), under this node's own body.
///
/// No new numeric decision is taken here: the geometry is the pair
/// verb's at every step. What the node adds is the NAMING — the fold's
/// tables record join depth, and `names::name_union` rewrites the last
/// one into read-keyed names. A read spelled twice is two members that
/// glue to each other (DM5): every cell meets its twin, and a glued row
/// is that one name (N3).
///
/// **Contact is judged before the fold, pairwise** (DM4's contact
/// rule), by the kernel: each member pair whose boxes meet runs as its
/// own two-member boolean (a subtract's two tools as a union, for its
/// verdicts alone), its operand A the lesser read
/// ([`member_ranks`]), so its verdicts and refusals are the same in
/// every member order, and the edge pieces each judgement classified are
/// the senses the node's vertices read (N2, [`names::UnionPairSenses`]).
/// **One verdict per carrier pair**: the kernel gives each step the
/// verdicts on the member it joins, and the step decides no carrier pair
/// of its own; the member faces each face holds are the last step's
/// holdings ([`topo::NaryStep::holdings`], which [`names::UnionFold`]
/// reads). A refusal only a step raises
/// names the member that step folds in
/// ([`NodeErrorKind::FoldStep`]). Two members are one pair: their
/// one step is the judgement, run and logged once, its refusals the
/// pair's own.
///
/// **The node's rows are its evaluation's decisions** (DM4): the
/// judged rows, each marked by its pair ([`crate::coincide::RowOrigin`]),
/// then every row each fold step decided, in fold order, spelled as the
/// member cells that meet ([`in_member_space`]); a fold row stating what
/// a judged row states at the same point is that row ([`restates`]), and
/// one restating a given pair's decision is the judged rows of its
/// verdicts ([`topo::NaryStep::restates`]). The judged rows are the same in every
/// member order, modulo the members' places, and the fold's follow the
/// order, as a step's refusal does.
///
/// **∅ is read by its algebra** (`docs/DESIGN.md`
/// `[topology.conventions]`): a member that is ∅, spelled or a family's
/// member read whole, is the identity of a union, which joins the rest,
/// and absorbs an intersect, which is ∅ ([`member_reads`]). An
/// intersect whose pair or fold step is empty is the typed empty
/// result. A union fold step that returns empty from two real bodies is
/// a kernel bug, at every step including the last: it panics and names
/// no member, since each one is fine.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
#[allow(clippy::too_many_arguments)] // one parameter per named input, as `wire_subtract`
fn wire_combine<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    (op, node, bodies): (
        BooleanOp,
        &Node<ProfileProgram>,
        &crate::Bodies<crate::VarId>,
    ),
    id: RecipeNodeId,
    (results, vals, params): (&Reads<'_, T>, &SlotValues<T>, &crate::expr::VarEnv<T>),
    doc: &crate::doc::Doc<ProfileProgram>,
    boolean_sweep: topo::SweepStrategy,
    tol: Tol,
) -> OpResult<T> {
    let MemberReads { members, met_empty } = member_reads(
        (op, node, bodies, crate::operand::Seats::MEMBERS),
        id,
        (results, vals, params),
        doc,
        tol,
    )?;
    if met_empty && op == BooleanOp::Intersect {
        return Ok(OpOut::empty());
    }
    combine_members(op, id, own_read(doc, id), members, boolean_sweep, tol)
}

/// The node's own read: the space a fold step's rows are read in.
fn own_read(doc: &crate::doc::Doc<ProfileProgram>, id: RecipeNodeId) -> crate::VarId {
    doc.output(id, 0).unwrap_or_else(|| {
        unreachable!(
            "boolean {id:?} defines no output variable, though the doors that insert an \
             operation define its outputs with it"
        )
    })
}

/// **The members a `Bodies` argument reads** (DM4), in list order: each
/// spelled read, projected one by one (two ports of one split are two
/// bodies, which one map keyed by the split cannot hold), a splice
/// `…xs` its family's every member (D10 `[repetition]`), and a
/// family read whole every member in index order, its table the
/// family's rows for that member. A union's, an intersect's and an
/// assemble's members, and a subtract's tools, are read alike; an
/// intersect's member that holds pieces is met piece by piece.
///
/// **A member that is ∅ holds no body to read**, so it is not listed,
/// and [`MemberReads::met_empty`] says one was met: the union and the
/// subtract's tools join the rest (∅ is the identity of `∪`, and
/// `a − ∅ = a`), and an intersect is ∅ (∅ absorbs `∩`), as
/// `docs/DESIGN.md` `[topology.conventions]` reads ∅.
fn member_reads<T: Decide + topo::AtRestPolicy>(
    (op, node, bodies, seats): (
        BooleanOp,
        &Node<ProfileProgram>,
        &crate::Bodies<crate::VarId>,
        crate::operand::Seats,
    ),
    id: RecipeNodeId,
    (reads, vals, params): (&Reads<'_, T>, &SlotValues<T>, &crate::expr::VarEnv<T>),
    doc: &crate::doc::Doc<ProfileProgram>,
    tol: Tol,
) -> Result<MemberReads<T>, NodeErrorKind> {
    use crate::OperandSlot as O;
    let mut met_empty = false;
    // Each member of the family of bodies read at `slot` (the one door,
    // [`super::FamilyResult::bodies`]) that the splice does not leave out
    // ([`spliced_family`]), in index order, each named as the family names
    // it, that member alone ([`names::name_member`]).
    // Each takes the places from `first` on, one per member, ∅ or not.
    let whole =
        |slot: O, read: crate::VarId, at: RecipeNodeId, results: &View<'_, T>, first: usize| {
            let family = family_read(results, at, port_of(doc, read, at))?;
            let bodies = spliced_family(doc, (node, slot), (at, family), (vals, params))?;
            let held = spliced_bodies(&bodies)
                .map(|(i, body, place)| {
                    let table = names::name_member(
                        at,
                        &bodies.member_at(i),
                        place.names.table(),
                        Some(body.body()),
                    )
                    .map_err(NodeErrorKind::Naming)?;
                    Ok(MemberRead {
                        read,
                        place: spelled_place(first + i)?,
                        node: at,
                        framed: body.clone(),
                        table,
                        // Each member's own, its records keyed in its arena.
                        carry: place.carry.kept(doc, tol),
                        pieces: None,
                    })
                })
                .collect::<Result<Vec<_>, NodeErrorKind>>()?;
            let met_empty = bodies.places.iter().any(|p| p.body.is_none());
            Ok::<_, NodeErrorKind>((held, met_empty, bodies.places.len()))
        };
    // The next member's place as spelled.
    let mut next = 0;
    let mut members = Vec::new();
    match bodies {
        crate::Bodies::Family(family) => {
            // Every door refuses an indexed family argument
            // (`InputFault::IndexedFamily`); one reaching here would
            // read the whole family, so it is refused, not read.
            if family.is_member() {
                unreachable!(
                    "boolean {id:?}'s family argument {family:?} carries an index, though every \
                     door refuses an indexed family argument (`InputFault::IndexedFamily`)"
                );
            }
            let slot = seats.of(O::Members);
            let at = super::read_at(doc, slot, family.read)?;
            let (held, empty, _) = whole(slot, family.read, at, &reads.view(slot), next)?;
            members.extend(held);
            met_empty |= empty;
        }
        crate::Bodies::Spelled(entries) => {
            for (i, entry) in entries.iter().enumerate() {
                let member = entry.read();
                let read = member.read;
                let slot = seats.of(O::Member(i));
                let at = super::read_at(doc, slot, read)?;
                let view = reads.view(slot);
                let projected = reads_projected(node, &[(slot, read)], doc, (&view, vals, params))?;
                let results = projected.as_ref().unwrap_or(&view);
                // A splice, `…xs`, is the family's every member it does not
                // leave out (D10 `[repetition]`); a member read is the member its index
                // takes out of the family, projected above; any other read
                // inside a binder is of the member at the reader's own
                // values.
                if entry.is_splice() {
                    let (held, empty, width) = whole(slot, read, at, results, next)?;
                    members.extend(held);
                    met_empty |= empty;
                    next += width;
                    continue;
                }
                let place = spelled_place(next)?;
                next += 1;
                let value = value_as(results, at, super::family::BODY)?;
                if value.payload.is_empty() {
                    met_empty = true;
                    continue;
                }
                let whole = distribute::Operand::read(results, at, read, doc, tol)?;
                let distributes = op == BooleanOp::Intersect && whole.carry.pieces.is_some();
                members.push(MemberRead::whole(whole, place, distributes));
            }
        }
    }
    Ok(MemberReads { members, met_empty })
}

/// A member's place as spelled, in the name vocabulary's width.
fn spelled_place(place: usize) -> Result<u32, NodeErrorKind> {
    names::narrow(place, names::Numbered::InputPosition).map_err(NodeErrorKind::Naming)
}

/// [`member_reads`]' answer: the members that hold a body, and whether
/// a member read was ∅.
struct MemberReads<T: topo::AtRestPolicy + Decide> {
    members: Vec<MemberRead<T>>,
    met_empty: bool,
}

/// **An intersect distributes over a member that holds pieces**
/// ([`distribute`]): the first such member's pieces each take its place
/// in turn, and what each intersect made is assembled. Every other
/// combine folds its members ([`fold_members`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn combine_members<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    op: BooleanOp,
    id: RecipeNodeId,
    own_read: crate::VarId,
    members: Vec<MemberRead<T>>,
    boolean_sweep: topo::SweepStrategy,
    tol: Tol,
) -> OpResult<T> {
    let held = members
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.pieces.clone().map(|whole| (i, whole)));
    let Some((i, whole)) = held else {
        return fold_members(op, id, own_read, &members, boolean_sweep, tol);
    };
    let outs = whole
        .units()?
        .into_iter()
        .map(|unit| {
            let mut replaced = members.clone();
            let unit = Arc::new(unit);
            replaced[i] = MemberRead {
                read: unit.read,
                place: members[i].place,
                node: unit.node,
                framed: unit.body.clone(),
                table: match op {
                    // A cut passes on its names as the seat spells them.
                    BooleanOp::Subtract => unit.spelled()?,
                    BooleanOp::Union | BooleanOp::Intersect => Arc::clone(&unit.table),
                },
                carry: unit.carry.clone(),
                pieces: unit.carry.pieces.is_some().then(|| Arc::clone(&unit)),
            };
            let out = combine_members(op, id, own_read, replaced, boolean_sweep, tol)?;
            // A row names the piece's cells as the member's read spells
            // them, unless another member is read through the piece's
            // own read, whose cells a row could not tell apart.
            let shared = members
                .iter()
                .enumerate()
                .any(|(j, m)| j != i && m.read == unit.read);
            let out = if shared {
                out
            } else {
                let rows = match op {
                    BooleanOp::Subtract => unit.reseated(&out.coincidences),
                    BooleanOp::Union | BooleanOp::Intersect => unit.respelled(&out.coincidences)?,
                };
                out.with_coincidences(rows)
            };
            Ok((unit.read, unit.through, out))
        })
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    let how = match op {
        BooleanOp::Subtract => distribute::Assembling::Cut,
        BooleanOp::Union | BooleanOp::Intersect => distribute::Assembling::Intersected,
    };
    distribute::assembled(id, how, outs, tol)
}

/// **The union's fast path** (D10 `[repetition]`): the member pairs
/// that are rigid images of one body — a family's members, each a
/// [`super::Framed`] over its source's one `Arc` — and that the body's
/// separation certificate ([`topo::Separation`]) holds apart, read in
/// `computing`'s coordinates. Each such pair cannot meet, so the n-ary
/// pass judges only the rest (DM4's pairwise pass).
///
/// The certificate is for a body that passes tier 3 ([`topo::Separation::of`]).
/// At a box scalar a member can be a leaf, tier 2 alone; [`fold_members`] takes
/// every member before it uses these pairs, so a leaf that fails refuses the
/// union.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn images_apart<T: topo::AtRestPolicy + Decide + geom_core::Bounds>(
    members: &[MemberRead<T>],
    computing: &super::Frame<T>,
    tol: Tol,
) -> Result<topo::Apart, NodeErrorKind> {
    let mut pairs = Vec::new();
    let mut seen = vec![false; members.len()];
    for (i, m) in members.iter().enumerate() {
        if seen[i] {
            continue;
        }
        let images: Vec<usize> = (i..members.len())
            .filter(|&j| members[j].framed.holding().same(m.framed.holding()))
            .collect();
        for &j in &images {
            seen[j] = true;
        }
        if images.len() < 2 {
            continue;
        }
        let maps = images
            .iter()
            .map(|&j| {
                Ok(computing
                    .relative(members[j].framed.frame())
                    .map_err(NodeErrorKind::Motion)?
                    .unwrap_or_else(geom_core::RigidMotion::identity))
            })
            .collect::<Result<Vec<geom_core::RigidMotion<T>>, NodeErrorKind>>()?;
        // The box builder reads one body: whichever operand its refusal
        // tags, the key indexes member `i`'s.
        let place = m.place;
        let certificate = topo::Separation::of(m.framed.body(), tol).map_err(|error| {
            let side = || super::site::Side::of_input(m.read, place, &m.table, m.framed.body());
            NodeErrorKind::Boolean {
                site: super::Site::at(
                    super::site::of_pair(&error, side(), side()),
                    super::NaryAt::Hull { member: place },
                ),
                error: Box::new(error),
            }
        })?;
        pairs.extend(
            certificate
                .apart(&maps)
                .into_iter()
                .map(|(a, b)| (images[a], images[b])),
        );
    }
    Ok(topo::Apart::of(pairs))
}

/// The fold of a union's or an intersect's members ([`wire_combine`]), or of a
/// subtract's body kept and its tools ([`wire_subtract`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering at the boolean lane's
// header, ratified for the sweep's BVH brackets; a caller spelling the verb's header, reading no
// bound of its own
fn fold_members<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(
    op: BooleanOp,
    id: RecipeNodeId,
    own_read: crate::VarId,
    members: &[MemberRead<T>],
    boolean_sweep: topo::SweepStrategy,
    tol: Tol,
) -> OpResult<T> {
    let empty = || Ok(OpOut::empty());
    // It computes in its first member's frame that is its space's, else
    // its first's ([`super::Framed::computing_among`]), each other member
    // placed in it through `relative` and moved there by the n-ary door.
    // Each member's node, which a refusal of its move names, beside the
    // member whose frame it was placed into. A family's members are each
    // read from the family's node (`MemberRead::node`), so a member of a
    // family is named by the family.
    let nodes: Vec<RecipeNodeId> = members.iter().map(|m| m.node).collect();
    let (members, apart, computing, frame_of) = match members {
        [] => return empty(),
        // A cut's tools were all ∅, so what is left is the body it keeps.
        [one] => return lone_member(id, op == BooleanOp::Subtract, &one.taken(tol)?),
        [first, ..] => {
            let chosen = super::Framed::computing_among(members.iter().map(|m| &m.framed))
                .unwrap_or(&first.framed);
            let frame_of = members
                .iter()
                .find(|m| core::ptr::eq(&m.framed, chosen))
                .map_or(first.node, |m| m.node);
            let computing = chosen.frame().clone();
            let apart = match op {
                BooleanOp::Union => images_apart(members, &computing, tol)?,
                BooleanOp::Intersect | BooleanOp::Subtract => topo::Apart::default(),
            };
            let finished = members
                .iter()
                .map(|m| m.taken(tol))
                .collect::<Result<Vec<_>, NodeErrorKind>>()?;
            (finished, apart, computing, frame_of)
        }
    };
    let members = members.as_slice();
    let own: Vec<(crate::VarId, &NameTable)> =
        members.iter().map(|m| (m.read, m.table.as_ref())).collect();
    // What the fold keys each member's names by: its read, or the seat of
    // the body that a cut continues, whose names it passes on at the end
    // ([`names::pass_on_kept`]).
    let keyed: Vec<crate::VarId> = members
        .iter()
        .enumerate()
        .map(|(i, m)| match op {
            BooleanOp::Subtract if i == 0 => names::FOLD_KEPT,
            BooleanOp::Subtract | BooleanOp::Union | BooleanOp::Intersect => m.read,
        })
        .collect();
    let read_keyed = |by: crate::VarId| {
        if by == names::FOLD_KEPT {
            members[0].read
        } else {
            by
        }
    };
    // Every member's keyed view, taken once for the fold. The FIRST
    // member enters keyed too, so every operand of every step is
    // already in this node's name space.
    let views = members
        .iter()
        .zip(&keyed)
        .map(|(m, &by)| {
            names::member_view(id, by, &m.table)
                .map(Arc::new)
                .map_err(NodeErrorKind::Naming)
        })
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    let reads: Vec<crate::VarId> = members.iter().map(|m| m.read).collect();
    let ranks = member_ranks(&reads)?;
    let nary = match op {
        BooleanOp::Union => topo::NaryOp::Union,
        BooleanOp::Intersect => topo::NaryOp::Intersect,
        BooleanOp::Subtract => topo::NaryOp::Subtract,
    };
    // Each member where it stands in the computing frame; the door moves
    // each one not in it.
    let placed = members
        .iter()
        .zip(ranks)
        .map(|(m, rank)| {
            m.framed
                .placed_in(&computing, &m.body)
                .map(|placed| topo::NaryPlaced::<T> { placed, rank })
                .map_err(NodeErrorKind::Motion)
        })
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    // The kernel runs every judgement and step first, and the run holds
    // what it ran before it stopped. Each is named here in the order it
    // ran, so the first defect in that order is the one announced: a
    // naming refusal of an earlier judgement or step comes before a
    // later one's refusal or empty result (`[failure.taxonomy]`).
    let (
        topo::NaryRun {
            judgements,
            steps,
            pairwise,
            end,
        },
        taken,
    ) = {
        let run = verbs::Members { op: nary, apart };
        run.run_members(&placed, boolean_sweep, tol)
            .map_err(|(i, findings)| {
                NodeErrorKind::unfinished_in(nodes[i], Some(frame_of))(findings)
            })?
    };
    // Each member as the run read it, in the computing frame, which the
    // names below compare the result's points with: a member the door moved
    // is its image there.
    let members: Vec<Member<T>> = members
        .iter()
        .zip(taken)
        .map(|(m, read)| match read {
            std::borrow::Cow::Borrowed(_) => m.clone(),
            std::borrow::Cow::Owned(image) => {
                let body = Arc::new(image);
                Member {
                    framed: super::Framed::in_frame(Arc::clone(&body), computing.clone()),
                    body,
                    ..m.clone()
                }
            }
        })
        .collect();
    let members = members.as_slice();
    let first = &members[0];
    super::counters::judgements(judgements.len());
    // Two members are one pair: its one fold step IS its judgement, and
    // its refusals the pair's own. Three or more are judged pairwise
    // first, and a refusal only a step raises names the member that
    // step folds in.
    // The judgements' rows, whole, each named in its two members' own
    // tables: the node's coincidences are its member pairs' (DM4), each
    // pair's in the order the kernel judged it. The edge pieces each
    // judgement classified are the node's senses ([`names::UnionPairSenses`]).
    let mut pair_senses = names::UnionPairSenses::default();
    let mut judged: Vec<Vec<crate::coincide::NamedCoincidence>> =
        Vec::with_capacity(judgements.len());
    for (k, j) in judgements.iter().enumerate() {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(fault) = crate::test_support::judgement_naming_fault(k) {
            return Err(NodeErrorKind::Naming(fault));
        }
        #[cfg(not(any(test, feature = "test-support")))]
        let _ = k;
        judged.push(
            crate::coincide::name_rows(
                &j.body.coincidences,
                &crate::coincide::RowInputs {
                    a: own[j.a],
                    b: Some(own[j.b]),
                    tool: None,
                },
            )
            .map_err(NodeErrorKind::Naming)?,
        );
        pair_senses
            .judged(j.a, j.b, &j.body.naming, (&j.body.body, &j.body.dissolved))
            .map_err(NodeErrorKind::Naming)?;
    }
    // Every judged pair's rows are the node's own (DM4), a subtract's
    // two tools' included: they are judged in the union's sense
    // (`topo::NaryOp::Subtract`), and their contact is published whole
    // whichever tool is cut first, so the rows are order-free in the
    // tools. One row per statement: two pairs that state one thing (a
    // member read twice, beside a third) publish it once.
    // `published[j][r]` is where judgement `j`'s row `r` is published.
    let mut coincidences = Vec::new();
    let mut published: Vec<Vec<usize>> = Vec::with_capacity(judged.len());
    for (j, rows) in judgements.iter().zip(&judged) {
        let pair = [members[j.a.min(j.b)].place, members[j.a.max(j.b)].place];
        let rows: Vec<crate::coincide::NamedCoincidence> = rows
            .iter()
            .map(|row| crate::coincide::NamedCoincidence {
                origin: crate::coincide::RowOrigin::Judged { pair },
                ..row.clone()
            })
            .collect();
        published.push(
            rows.into_iter()
                .map(|row| judged_at(&mut coincidences, row))
                .collect(),
        );
    }
    let mut last: Option<(topo::BooleanResultKind, Arc<topo::ContactRecords>)> = None;
    // What the end pass reads of every step: each step's discards, and
    // the member faces each face of the last holds.
    let mut fold = names::UnionFold::new();
    for j in judgements {
        fold.share((j.a, j.b), &j.body.naming.shared_rims);
    }
    // The accumulation's own records in the node's terms: each cites a
    // fold row (`fold_rows`) or a member's record, by its place in the
    // member list. Row for row, they are the records the kernel carried
    // into the next step as the accumulation's own (checked at each
    // step), so a step's `Carried { input: 0, record }` indexes them.
    let mut acc_records = Arc::new(topo::FinishedBody::records(&*first.body).carried_from(0));
    let mut acc_body: &T::Finished = &first.body;
    let mut acc_table = Arc::clone(&views[0]);
    // Every step's rows, in fold order: a record's `Decided(k)` cites
    // the `k`-th until the records are recited onto the published rows.
    let mut fold_rows: Vec<FoldRow> = Vec::new();
    // Each step's fragment groups, in fold order (`FragmentGroups::folded`).
    let mut step_groups = Vec::with_capacity(steps.len());
    // What the steps so far made of each of the first member's edges.
    let mut kept_edges = names::EdgeDescent::default();
    for (step, stepped) in steps.iter().enumerate() {
        let joined = stepped.member;
        let member_body: &T::Finished = &members[joined].body;
        let member_table = Arc::clone(&views[joined]);
        let out = &stepped.body;
        let (kind, naming) = (out.kind, &out.naming);
        // Its place among the members the run read, which a record it
        // carries in cites as its input; a row names its place as
        // spelled ([`MemberRead::place`]).
        let member =
            names::narrow(joined, names::Numbered::InputPosition).map_err(NodeErrorKind::Naming)?;
        if !pairwise {
            // The pair's rows and senses are its one step's, in the two
            // members' own tables and the order its records cite them,
            // as a pair verb records them.
            coincidences = crate::coincide::name_rows(
                &out.coincidences,
                &crate::coincide::RowInputs {
                    a: own[0],
                    b: Some(own[1]),
                    tool: None,
                },
            )
            .map_err(NodeErrorKind::Naming)?
            .into_iter()
            .map(|row| crate::coincide::NamedCoincidence {
                origin: crate::coincide::RowOrigin::Judged {
                    pair: [members[0].place, members[1].place],
                },
                ..row
            })
            .collect();
            pair_senses
                .judged(0, 1, naming, (&out.body, &out.dissolved))
                .map_err(NodeErrorKind::Naming)?;
        }
        // The step's records in the node's terms: every row the step
        // decided is a fold row, named in the node's own space and read
        // in member space; an accumulation record stands for what it
        // cited; the joining member's is that member's.
        let base = fold_rows.len();
        let decided = out.coincidences.len();
        if pairwise {
            let acc_view = names::collapse_table(id, &acc_table).map_err(NodeErrorKind::Naming)?;
            let inputs_named = crate::coincide::RowInputs {
                a: (own_read, &acc_view),
                b: Some((own_read, &member_table)),
                tool: None,
            };
            for (k, row) in out.coincidences.iter().enumerate() {
                // A row restating a given pair's decision is the judged
                // rows of its verdicts, as published.
                if let Some(restated) = stepped.restates(k) {
                    let mut at = Vec::new();
                    for r in restated {
                        let i = published[r.judgement][r.row];
                        if !at.contains(&i) {
                            at.push(i);
                        }
                    }
                    fold_rows.push(FoldRow::Restates(at));
                    continue;
                }
                let named = crate::coincide::name_rows(std::slice::from_ref(row), &inputs_named)
                    .map_err(NodeErrorKind::Naming)?;
                let [named] = <[_; 1]>::try_from(named)
                    .unwrap_or_else(|_| unreachable!("one row names one row"));
                if joins_one_line(&named) {
                    fold_rows.push(FoldRow::Structure);
                    continue;
                }
                #[cfg(any(test, feature = "test-support"))]
                let as_named = named.clone();
                let place = members[joined].place;
                let spelled = in_member_space(named, own_read, place, read_keyed, &coincidences)
                    .map_err(NodeErrorKind::Naming)?;
                #[cfg(any(test, feature = "test-support"))]
                if let FoldRow::Decided(spelled) = &spelled {
                    crate::test_support::record_fold_row(&as_named, spelled);
                }
                fold_rows.push(spelled);
            }
        }
        let carried_in = steps[..step].last().map_or_else(
            || topo::FinishedBody::records(&*first.body).carried(),
            |s| s.body.contacts().carried(),
        );
        if acc_records.carried() != carried_in {
            unreachable!(
                "{op:?} {id:?}'s fold step {step} was carried records that are not the \
                 accumulation's the node holds, row for row, though the kernel carries each \
                 step's records into the next"
            );
        }
        let held = Arc::clone(&acc_records);
        let rows = (base..base + decided)
            .map(|row| names::narrow(row, names::Numbered::Row))
            .collect::<Result<Vec<u32>, _>>()
            .map_err(NodeErrorKind::Naming)?;
        let contacts = out
            .contacts()
            .clone()
            .recited(|b| match b {
                topo::Backing::Decided(k) if pairwise => {
                    if let Some(&row) = rows.get(k as usize) {
                        vec![topo::Backing::Decided(row)]
                    } else {
                        unreachable!(
                            "{op:?} {id:?}'s fold step {step} cites its row {k}, though it \
                             decided {decided}: a step's records cite the rows it returned"
                        )
                    }
                }
                decided @ topo::Backing::Decided(_) => vec![decided],
                topo::Backing::Carried { input, record }
                    if topo::Operand::of_input(input) == Some(topo::Operand::A) =>
                {
                    held.rows()
                        .get(record as usize)
                        .map(|c| c.cites.iter().collect())
                        .unwrap_or_else(|| {
                            unreachable!(
                                "{op:?} {id:?}'s fold step {step} carries accumulation record \
                             {record}, which the fold does not hold, though the step's operand \
                             A is that accumulation"
                            )
                        })
                }
                topo::Backing::Carried { record, .. } => vec![topo::Backing::Carried {
                    input: member,
                    record,
                }],
            })
            .unwrap_or_else(|k| {
                unreachable!(
                    "{op:?} {id:?}'s fold step {step}'s record {k} cites nothing once carried, \
                     though every citation maps to one or more"
                )
            });
        acc_records = Arc::new(contacts);
        last = Some((kind, Arc::clone(&acc_records)));
        // Minted under THIS node's id, its two sides keyed by the fold's
        // own reads, which tell an intermediate row from a member's own
        // name when the chain is collapsed.
        let emitted = names::name_boolean(
            id,
            op,
            &out.body,
            naming,
            &out.holdings,
            &out.lost,
            &names::OperandCtx {
                node: id,
                seat: names::Seat::From(names::FOLD_A),
                table: &acc_table,
                body: acc_body,
            },
            &names::OperandCtx {
                node: id,
                seat: names::Seat::From(names::FOLD_B),
                table: &member_table,
                body: member_body,
            },
            tol,
        )
        .map_err(NodeErrorKind::Naming)?;
        fold.step(
            naming,
            &out.lost,
            &out.body,
            (&stepped.holdings, &stepped.parts),
        )
        .map_err(NodeErrorKind::Naming)?;
        acc_table = emitted.table;
        step_groups.push(emitted.groups);
        kept_edges = match step {
            0 => emitted.edges,
            _ => kept_edges.then(&emitted.edges),
        };
        acc_body = &out.body;
    }
    // The judged rows the node publishes: every one a judged pair
    // publishes, and each held-back one a step restated.
    let judged_rows = coincidences.len();
    // Every judgement and step the kernel ran is named; now how it ended.
    match end {
        topo::NaryEnd::Built => {}
        topo::NaryEnd::Empty => return empty(),
        topo::NaryEnd::Refused(refusal) => {
            return Err(nary_refused(
                op,
                refusal,
                &Folded {
                    id,
                    members,
                    keyed: &keyed,
                    table: &acc_table,
                    body: acc_body,
                },
            ));
        }
    }
    // The members' own bodies and tables: where each member edge the
    // published table names pieces of is defined (`name_union`).
    let member_views: Vec<names::UnionMember<'_, T>> = members
        .iter()
        .zip(&keyed)
        .map(|(m, &by)| names::UnionMember {
            read: by,
            body: &m.body,
            table: &m.table,
        })
        .collect();
    let (table, published_groups) = names::name_union(
        id,
        acc_body,
        &acc_table,
        &member_views,
        &fold,
        &pair_senses,
        tol,
    )
    .and_then(|(table, groups)| match op {
        BooleanOp::Subtract => names::pass_on_kept(
            id,
            acc_body,
            (&table, groups),
            (&members[0].table, &kept_edges),
        ),
        BooleanOp::Union | BooleanOp::Intersect => Ok((table, groups)),
    })
    .map_err(NodeErrorKind::Naming)?;
    let body = acc_body.clone();
    // The LAST step's records are the result's: every earlier step's
    // were carried into the step after it.
    let Some((kind, contacts)) = last else {
        unreachable!(
            "{op:?} {id:?}'s fold of {} members ran no step, though a fold of two or more runs \
             one per member after the first",
            members.len()
        )
    };
    // The node's rows are its evaluation's decisions (DM4): the judged
    // rows, then every fold step's, a fold row a judged row restates
    // being that row; the records are recited onto the rows they cite.
    let contacts = if pairwise {
        let at: Vec<Vec<u32>> = fold_rows
            .into_iter()
            .map(|row| match row {
                FoldRow::Restates(judged) => judged,
                FoldRow::Structure => Vec::new(),
                // A fold row the judgement already states is that row: a
                // record citing it cites the judged decision and its
                // margin, not the step's (which can differ in its last
                // bits, 0.0 against 2.22e-16).
                FoldRow::Decided(row) => vec![
                    coincidences[..judged_rows]
                        .iter()
                        .position(|judged| restates(judged, &row))
                        .unwrap_or_else(|| {
                            coincidences.push(row);
                            coincidences.len() - 1
                        }),
                ],
            })
            .map(|rows| {
                rows.into_iter()
                    .map(|row| names::narrow(row, names::Numbered::Row))
                    .collect::<Result<Vec<u32>, _>>()
            })
            .collect::<Result<_, _>>()
            .map_err(NodeErrorKind::Naming)?;
        Arc::new(
            (*contacts)
                .clone()
                .recited(|b| match b {
                    topo::Backing::Decided(k) => at
                        .get(k as usize)
                        .map(|rows| rows.iter().map(|&i| topo::Backing::Decided(i)).collect())
                        .unwrap_or_else(|| {
                            unreachable!(
                                "{op:?} {id:?}'s records cite fold row {k}, though the fold \
                                 returned {} rows",
                                at.len()
                            )
                        }),
                    carried @ topo::Backing::Carried { .. } => vec![carried],
                })
                .unwrap_or_else(|k| {
                    unreachable!(
                        "{op:?} {id:?}'s record {k} cites nothing once recited onto the node's \
                         rows, though a held-out fold row is one no record cites"
                    )
                }),
        )
    } else {
        contacts
    };
    Ok(OpOut::plain(
        ValuePayload::Boolean(BooleanValue::Body {
            body: super::Framed::in_frame(Arc::new(body), computing.clone()),
            kind,
        }),
        table,
    )
    .grouped(Arc::new(names::FragmentGroups::folded(
        id,
        &step_groups,
        &published_groups,
    )))
    .with_coincidences(coincidences)
    // The body's records as the node cites them: each a row of the
    // node's own or a member's record, by its place in the list.
    .holding(
        super::Citing::each(&contacts),
        members
            .iter()
            .map(|m| crate::coincide::CitedInput::Read(m.read))
            .collect(),
    ))
}

/// **A union or an intersect of one body is that body, and so is a
/// subtract with no tool** (DM4): no boolean runs. A member's entities
/// are named by its read, and a body that the subtract continues keeps
/// its names ([`names::name_lone_member`]). The body itself is named by
/// this node; it
/// carries what the member carries, as a copy carries it
/// ([`super::Carry::copied`]).
fn lone_member<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    continued: bool,
    one: &Member<T>,
) -> OpResult<T> {
    let read = (!continued).then_some(one.read);
    let table = names::name_lone_member(id, read, &one.table).map_err(NodeErrorKind::Naming)?;
    let table = names::finish(table, one.framed.body(), 0).map_err(NodeErrorKind::Naming)?;
    Ok(
        OpOut::plain(ValuePayload::Body(one.framed.clone()), Arc::new(table)).carrying(
            one.carry.copied(
                super::carry::Stands::Still,
                &crate::coincide::CitedInput::Read(one.read),
            )?,
        ),
    )
}

/// **Each member's rank** for the kernel's n-ary door
/// ([`topo::NaryMember::rank`]): the place of its read among the
/// distinct reads, ascending, so a judged pair's operand A is the member
/// whose read is the lesser (the earlier minted), and a read spelled
/// twice ties, the listed-first then A. One pair is one run of the pair
/// verb in every member order, and publishes one margin.
fn member_ranks(reads: &[crate::VarId]) -> Result<Vec<u32>, NodeErrorKind> {
    let mut distinct = reads.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    reads
        .iter()
        .map(|r| {
            let at = distinct
                .binary_search(r)
                .unwrap_or_else(|_| unreachable!("every read is among the distinct reads"));
            names::narrow(at, names::Numbered::InputPosition).map_err(NodeErrorKind::Naming)
        })
        .collect()
}

/// **An n-ary refusal, in the node's terms**: the pair boolean's or the
/// box door's, its site read in the members' names
/// ([`super::site::read`]) and which run refused kept by its members'
/// places; a fold step's names the member the step folds in
/// ([`NodeErrorKind::FoldStep`]); two verdicts that disagree are a
/// naming refusal. Each member is named by its place as spelled
/// ([`MemberRead::place`]).
fn nary_refused<T: Decide + topo::AtRestPolicy>(
    op: BooleanOp,
    refusal: topo::NaryRefusal,
    folded: &Folded<'_, T>,
) -> NodeErrorKind {
    let &Folded {
        id,
        members,
        keyed,
        table,
        body,
    } = folded;
    let places: Vec<super::site::FoldMember> = members
        .iter()
        .zip(keyed)
        .map(|(m, &keyed)| super::site::FoldMember {
            keyed,
            read: m.read,
            place: m.place,
        })
        .collect();
    let place = |i: usize| places[i].place;
    let site = super::site::read(refusal.site(), |side| match side {
        topo::NarySide::Member(i) => super::site::Side::of_input(
            members[i].read,
            place(i),
            &members[i].table,
            &members[i].body,
        ),
        topo::NarySide::Accumulated { before } => super::site::Side::Accumulated {
            node: id,
            before: place(before),
            table,
            body,
            members: &places,
        },
    });
    let at = refused_at(&refusal, place);
    match refusal {
        topo::NaryRefusal::Hull { error, .. }
        | topo::NaryRefusal::Judgement { error, .. }
        | topo::NaryRefusal::Class { error, .. } => NodeErrorKind::Boolean {
            error,
            site: Box::new(super::Site { entries: site, at }),
        },
        topo::NaryRefusal::Step { member, error } => NodeErrorKind::FoldStep {
            member: place(member),
            read: members[member].read,
            refusal: Box::new(NodeErrorKind::Boolean {
                error,
                site: super::Site::of(site),
            }),
        },
        topo::NaryRefusal::VerdictsDisagree { .. } => {
            NodeErrorKind::Naming(names::NamingError::Emission {
                what: verdicts_disagree(op),
            })
        }
        topo::NaryRefusal::ClassRelationsDisagree { .. } => {
            NodeErrorKind::Naming(names::NamingError::Emission {
                what: "the pairwise judgements glue one class of member faces under two \
                       relations",
            })
        }
        topo::NaryRefusal::Arity { members } => unreachable!(
            "the n-ary door refused {members} members, though the lowering runs it over two or \
             more"
        ),
    }
}

/// **Which of a combine's runs an n-ary refusal names**, by its
/// members' places (`place`): a judgement's pair, a box read's
/// member, and the two members a class read before the fold names;
/// `None` for a refusal a fold step raised, which
/// [`NodeErrorKind::FoldStep`] names, and for one no run raised.
fn refused_at(refusal: &topo::NaryRefusal, place: impl Fn(usize) -> u32) -> Option<super::NaryAt> {
    match *refusal {
        topo::NaryRefusal::Hull { member, .. } => Some(super::NaryAt::Hull {
            member: place(member),
        }),
        topo::NaryRefusal::Judgement { a, b, .. } => Some(super::NaryAt::Judgement {
            a: place(a),
            b: place(b),
        }),
        topo::NaryRefusal::Class { kept, member, .. } => Some(super::NaryAt::Class {
            kept: place(kept),
            member: place(member),
        }),
        topo::NaryRefusal::ClassRelationsDisagree { a, b, .. } => Some(super::NaryAt::Class {
            kept: place(a),
            member: place(b),
        }),
        topo::NaryRefusal::Step { .. }
        | topo::NaryRefusal::VerdictsDisagree { .. }
        | topo::NaryRefusal::Arity { .. } => None,
    }
}

/// **A fold as it stood when the kernel refused**: its members as the
/// run read them, and the body it had folded before the refusing step
/// with that body's table, in the fold's own space.
struct Folded<'a, T: topo::AtRestPolicy + Decide> {
    id: RecipeNodeId,
    members: &'a [Member<T>],
    /// What the fold keys each member's names by.
    keyed: &'a [crate::VarId],
    table: &'a NameTable,
    body: &'a topo::Body<T>,
}

/// Two of a boolean's pairwise verdicts glue one accumulation face to
/// one member face under two relations
/// ([`topo::NaryRefusal::VerdictsDisagree`]), worded by the node's own
/// operation.
fn verdicts_disagree(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => {
            "a union's pairwise judgements glue one accumulation face to one member face under \
             two relations"
        }
        BooleanOp::Intersect => {
            "an intersect's pairwise judgements glue one accumulation face to one member face \
             under two relations"
        }
        BooleanOp::Subtract => {
            "a subtract's pairwise judgements glue one accumulation face to one tool face under \
             two relations"
        }
    }
}

/// The role word a frame's authored +x direction is normalized under
/// ([`frame_axes`]).
pub(crate) const FRAME_X_ROLE: &str = "frame x axis";

/// The role word a frame's authored +y direction is normalized under,
/// after Gram-Schmidt ([`frame_axes`]).
pub(crate) const FRAME_Y_ROLE: &str = "frame y axis";

/// The role word a frame's origin is refused under, where it is not a
/// finite point ([`frame_axes`]).
pub(crate) const FRAME_ORIGIN_ROLE: &str = "frame origin";

/// The role word a plane pose's normal is normalized under.
pub(crate) const PLANE_NORMAL_ROLE: &str = "plane normal";

/// The role word an axis pose's direction is normalized under — one
/// word on both roads, though the funnel name differs by road (see
/// [`unit()`]).
pub(crate) const AXIS_DIRECTION_ROLE: &str = "axis direction";

/// **A placement** (D10 `[placement.placement]`): the copy of its
/// source's one body ([`copy_of`]). A placement whose source is a
/// family reaches the family's index, so it is evaluated once per
/// member and never meets the family whole.
fn wire_place<T: Decide + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (of, read, results): (RecipeNodeId, crate::VarId, &View<'_, T>),
    map: Option<&RigidMotion<T>>,
    tol: Tol,
) -> OpResult<T> {
    let value = value_as(results, of, super::family::BODY)?;
    let cites = crate::coincide::CitedInput::Read(read);
    let body = match value.payload.one_body() {
        Some(None) => return Ok(OpOut::empty()),
        Some(Some(body)) => body,
        None => return Err(wrong_operand(value, of, super::family::BODY)),
    };
    let table = read_table(value)
        .project(0)
        .map_err(|dup| NodeErrorKind::Naming(names::NamingError::from(dup)))?;
    // A placement moves its source and re-mints no key, so the census
    // its source's door kept keys this copy too.
    copy_of(id, (body, &table), &value.carry, map, &cites, tol)
}

/// **One operand of an assemble, read**: its operation, its read, its
/// view, and, where it is a family, the bodies of it the list takes
/// ([`spliced_family`]).
type AssembleRead<'v, T> = (
    RecipeNodeId,
    crate::VarId,
    &'v View<'v, T>,
    Option<Cow<'v, super::FamilyBodies<T>>>,
);

/// **The assemble** (`⊔`, D10 `[operations.operators]`): each member
/// grafted beside the others as a piece of one body, in member order,
/// none decided against another. Its names are each member's keyed by
/// the member's read ([`names::name_assemble`]); its records are each
/// member's, carried through the graft and citing that member by its
/// read; its pieces are its members, each with its own body, names and
/// pieces. A member that is a family is a piece of several bodies,
/// each member's records keyed in its own arena.
fn wire_assemble<T: Decide + topo::AtRestPolicy>(
    id: RecipeNodeId,
    members: Vec<AssembleRead<'_, T>>,
    tol: Tol,
) -> OpResult<T> {
    let mut fused = topo::Assembling::new();
    // Each operand's bodies, read once, with its table and what it
    // carries: a yield is the bodies of its family the list takes, each
    // at its place; any
    // other read is one body. ∅ is the identity of `⊔`: an empty place,
    // or an operand that is ∅, holds no body and grafts nothing.
    let count = members.len();
    let operands = members
        .into_iter()
        .map(|(of, read, results, family)| {
            if let Some(bodies) = family {
                let held = bodies.places.iter().map(|p| p.body.clone()).collect();
                return Ok((
                    read,
                    bodies.names.shared_table(),
                    bodies.carry.clone(),
                    held,
                    true,
                ));
            }
            let value = value_as(results, of, super::family::BODY)?;
            let Some(body) = value.payload.one_body() else {
                return Err(wrong_operand(value, of, super::family::BODY));
            };
            Ok((
                read,
                read_table(value),
                value.carry.clone(),
                vec![body.cloned()],
                false,
            ))
        })
        .collect::<Result<Vec<_>, NodeErrorKind>>()?;
    // An assemble that grafts no body is ∅, as a union of no body is:
    // the one empty value, never a body of no solids, which every
    // reader would have to read as ∅ again.
    if operands
        .iter()
        .all(|(_, _, _, bodies, _)| bodies.iter().all(Option::is_none))
    {
        return Ok(OpOut::empty());
    }
    // The frame it computes in, its first operand's
    // ([`super::Framed::computing_among`]); every body is grafted into it
    // through its own placement ([`super::Framed::graft_into`]).
    let frame = super::Framed::computing_among(
        operands
            .iter()
            .flat_map(|(_, _, _, bodies, _)| bodies.iter().flatten()),
    )
    .map_or(super::Frame::Own, |first| first.frame().clone());
    let mut named: Vec<names::AssembledMember> = Vec::with_capacity(count);
    let mut pieces: Vec<super::Piece<T>> = Vec::with_capacity(count);
    let mut citing: Vec<crate::coincide::CitedInput> = Vec::with_capacity(count);
    let mut parts = 0;
    for (place, (read, table, carry, bodies, family)) in operands.into_iter().enumerate() {
        let input =
            names::narrow(place, names::Numbered::InputPosition).map_err(NodeErrorKind::Naming)?;
        let mut bridges = Vec::with_capacity(bodies.len());
        for (i, body) in bodies.iter().enumerate() {
            let Some(body) = body else {
                bridges.push(None);
                continue;
            };
            // A family's rows answer each member by its index.
            let output = match family {
                true => {
                    names::narrow(i, names::Numbered::OutputBody).map_err(NodeErrorKind::Naming)?
                }
                false => 0,
            };
            let keys = super::Framed::graft_into(&frame, &mut fused, body, tol).map_err(|e| {
                e.refused(super::site::Side::Operand {
                    at: super::SiteOperand {
                        read,
                        member: Some(input),
                    },
                    table: &table,
                    output,
                    body: body.body(),
                })
            })?;
            bridges.push(Some(keys));
        }
        // Each body it grafts is one arrival, cited by the member's read.
        citing.extend(
            bridges
                .iter()
                .flatten()
                .map(|_| crate::coincide::CitedInput::Read(read)),
        );
        parts += carry.parts;
        pieces.push(super::Piece {
            read,
            through: None,
            bodies,
            family,
            table: Arc::clone(&table),
            carry,
        });
        named.push((read, table, bridges));
    }
    let fused = fused.close();
    let table =
        names::name_assemble(id, true, &named, fused.body()).map_err(NodeErrorKind::Naming)?;
    let arrivals = Arrivals::of(&fused, &citing);
    // The graft of its members is its scalar's leaf
    // (`topo::AtRestPolicy::leaf_assembled`), as they are: finished at
    // `f64`, its census recording each touch between two members; tier
    // 2 at the box scalars, where a taker finishes it.
    let leaf = T::leaf_assembled(fused, tol)
        .map_err(|findings| NodeErrorKind::NotFinished { findings })?;
    // Where the door's finish decided its graft (`f64`, `Probe`, a dual),
    // its census's rows are the value's coincidences, numbered as the
    // census numbered them, so a record it minted cites its row there.
    // Where it did not (a box scalar's leaf), the `⊔`'s gate decides its
    // census, once for every reader of this value, and the door names
    // that run's rows where they are read.
    let (fused, decided, rows) = match leaf {
        topo::CensusedLeaf::Finished {
            leaf,
            body,
            rows,
            findings,
        } => {
            let (census, reads) = arrivals.named(&body, &table, rows);
            let coincidences: Arc<[crate::coincide::NamedCoincidence]> =
                census.iter().map(|row| row.row.clone()).collect();
            let decided = crate::product::Decided::new(body, (census, reads), findings);
            (leaf, decided, coincidences)
        }
        topo::CensusedLeaf::AtItsGate(leaf) => {
            let decided = crate::product::Decided::AtItsGate {
                leaf: Arc::clone(&leaf),
                arrivals,
                table: Arc::clone(&table),
            };
            (leaf, decided, Arc::from([]))
        }
    };
    let pieces = Arc::new(super::Pieces {
        by: Some(id),
        marks: Vec::new(),
        pieces,
    });
    Ok(OpOut::plain(
        ValuePayload::Body(super::Framed::in_frame_leaf(Arc::clone(&fused), frame)),
        table,
    )
    .with_coincidences(rows)
    .carrying(super::Carry {
        citing: super::Citing::Own,
        cited_inputs: citing.into(),
        parts,
        // The census at this door, over its pieces: decided in the
        // graft's finish, and reported where a reader first asks for its
        // verdict ([`crate::product::Census`]).
        census: Some(Arc::new(crate::product::Census::new(
            id,
            Arc::clone(&pieces),
            Some(decided),
        ))),
        censused: true,
        pieces: Some(pieces),
        findings: Arc::default(),
        members: None,
    }))
}

/// **Which arrival of a `⊔`'s graft each solid came by, and the read
/// each arrival entered through**: what names its census's rows
/// ([`crate::checks::at_rest::arrival_rows`]).
pub(crate) struct Arrivals {
    of_solid: std::collections::BTreeMap<topo::SolidKey, u32>,
    reads: Vec<crate::VarId>,
}

impl Arrivals {
    /// The arrivals of `fused`, the `k`-th entering through `cited[k]`.
    ///
    /// # Panics
    ///
    /// Where an arrival entered through no read: an evaluator bug.
    pub(super) fn of<T: topo::AtRestPolicy + Decide>(
        fused: &topo::Assembled<T>,
        cited: &[crate::coincide::CitedInput],
    ) -> Self {
        let reads = cited
            .iter()
            .map(|input| match input {
                crate::coincide::CitedInput::Read(read) => *read,
                crate::coincide::CitedInput::Part(_) => {
                    unreachable!("a `⊔`'s arrival enters through a read of its own")
                }
            })
            .collect();
        let of_solid = fused
            .body()
            .solids()
            .filter_map(|(solid, _)| Some((solid, fused.arrival_of(solid)?)))
            .collect();
        Self { of_solid, reads }
    }

    /// `rows`, decided over `body`, named in `table`, each with the two
    /// arrivals it is between; and the read each arrival entered
    /// through, in arrival order.
    pub(crate) fn named<T: geom_core::Real>(
        &self,
        body: &topo::Body<T>,
        table: &names::NameTable,
        rows: Vec<topo::OwnRow>,
    ) -> (Vec<crate::checks::at_rest::ArrivalRow>, Vec<crate::VarId>) {
        let named = crate::checks::at_rest::arrival_rows(
            body,
            table,
            &|solid| self.of_solid.get(&solid).copied(),
            &|arrival| {
                *self.reads.get(arrival as usize).unwrap_or_else(|| {
                    unreachable!("arrival {arrival} of a `⊔` entered through no read")
                })
            },
            rows,
        );
        (named, self.reads.clone())
    }
}

mod distribute;
pub(crate) mod pose;
mod reads;
pub(crate) mod trace;

pub(crate) use reads::{FamilyOf, Reads, Seats, SeenRead, View, seen_reads};

/// **The full-turn decision**: the sign of `|angle| − whole`, `whole`
/// a whole number of turns, read by the revolve's full-or-partial
/// wiring (at one turn) and by a circular pattern's step. Radians
/// against the linear band (ledger row F14): the honest lever, the
/// radial extent the angle sweeps at, is the kernel's for the revolve
/// and not in hand for the pattern's derived offset.
fn turns_off<T: Decide>(
    decision: EvalRead,
    angle: T,
    whole: T,
    band: Band,
) -> Result<Sign, NodeErrorKind> {
    geom_core::k_stats::decide_flagged(decision, angle.max(-angle) - whole, band, "F14")
        .map_err(|e| NodeErrorKind::Escalated { source: e.erased() })
}

// ---------------------------------------------------------------------
// The definitional §10.3/§10.4 nodes
// ---------------------------------------------------------------------

/// **A loft section: the section operand's Profile value at `T`**, as
/// an extrude reads its profile ([`wire_swept`]): the canonical form
/// the profile node validated at this scalar, on its own sketch plane
/// (the section's placement), and the pass-1 pieces its walls and
/// seams are named by. Nothing is re-resolved; the profile node's
/// errors are the operand's own.
fn section_value<T: topo::AtRestPolicy + Decide>(
    results: &View<'_, T>,
    id: RecipeNodeId,
) -> Result<Arc<ProfileValue<T>>, NodeErrorKind> {
    operand(results, id, super::family::PROFILE, |v| match &v.payload {
        ValuePayload::Profile(vp) => Some(Arc::clone(vp)),
        _ => None,
    })
}

/// A declared structural (Count) slot read as a `usize`, refused typed
/// when outside `least..=most`: the slot's own domain, which the
/// caller states (pass `usize::MAX` for a domain with no upper end).
/// The refusal carries that domain as the slot admits it, clamped to
/// what an `i64` holds, so `admits` always names values that evaluate.
fn need_count(
    vals: &SlotValues<impl Decide>,
    slot: SlotId,
    least: usize,
    most: usize,
) -> Result<usize, NodeErrorKind> {
    let n = slot_count(vals, slot);
    let wide = |u: usize| i64::try_from(u).unwrap_or(i64::MAX);
    usize::try_from(n)
        .ok()
        .filter(|u| (least..=most).contains(u))
        .ok_or(NodeErrorKind::CountOutOfRange {
            slot,
            count: n,
            admits: wide(least)..=wide(most),
        })
}

/// The Loft node: the §10.3 walls and their solid assembly, over its
/// sections' Profile values at `T` ([`section_value`]): a section that
/// is a function of the document's variables lofts into walls that are
/// functions of them, and the structure is selected on the sections'
/// value channel (`sweep::loft_profiles`). At `Interval` a section wider
/// than a point lofts the family it spans.
#[allow(clippy::too_many_arguments)]
fn wire_loft<T: crate::mate::SolveScalar + topo::AtRestPolicy>(
    id: RecipeNodeId,
    profiles: &[RecipeNodeId],
    ids: &[crate::SectionId],
    stations: &[&[crate::node::StationMove]],
    matching: &crate::LoftMatch,
    views: &[View<'_, T>],
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let values = profiles
        .iter()
        .zip(views)
        .map(|(pid, view)| section_value(view, *pid))
        .collect::<Result<Vec<_>, _>>()?;
    // The v degree admits `1 ..= sections − 1` (`Node::Loft`).
    if profiles.len() < 2 {
        unreachable!(
            "loft {id} reached evaluation through {} section(s): every edit door that writes a \
             loft and the load door refuse fewer than two (`edit::loft_structure_fault`)",
            profiles.len()
        );
    }
    let v_degree = need_count(vals, SlotId::VDegree, 1, profiles.len() - 1)?;
    // The first section is the loft's own plane; each after it stands
    // where its station carries that plane.
    let mut sections: Vec<profile::ValidatedProfile<T>> = Vec::with_capacity(values.len());
    for (k, value) in values.iter().enumerate() {
        let plane = match k.checked_sub(1) {
            None => profile::SketchPlane::xy(),
            Some(after) => section_plane(
                k,
                (profiles[k], value.frame.is_some()),
                stations[after],
                vals,
            )?,
        };
        sections.push(value.validated.clone().on_plane(plane));
    }
    let pieces: Vec<super::ProfilePieces> = values.iter().map(|v| v.pieces.clone()).collect();
    let joined = kernel_match(matching, profiles, &pieces, vals)?;
    // Skin refusals keep their own node-error shape (the §2
    // compatibility contract); assembly refusals arrive as `Loft`.
    let built =
        sweep::loft_profiles::<T>(&sections, &joined, v_degree, tol).map_err(|e| {
            match e.renumbered(&|l| pieces[0].written_loop(l)) {
                sweep::LoftError::Skin(error) => NodeErrorKind::Skin {
                    error: Box::new(error),
                    sections: profiles
                        .iter()
                        .zip(&pieces)
                        .map(|(&profile, pieces)| super::SkinSection {
                            profile,
                            pieces: pieces.clone(),
                        })
                        .collect(),
                },
                other => NodeErrorKind::Loft(other),
            }
        })?;
    // Eager N4 emission, BEFORE the structural handoff is dropped. Wall
    // `k` lies between struts `k` and `k + 1`, so it is named by the piece
    // it lies on in each section it spans, with that section's id, and by
    // the strut it starts at where that ends part way along one.
    let struts: Vec<crate::StrutId> = matching
        .struts()
        .iter()
        .map(|strut| {
            strut.id.unwrap_or_else(|| {
                unreachable!(
                    "loft {id} reached evaluation with a strut that carries no id: every door \
                     that writes one mints it and the load door refuses a strut without"
                )
            })
        })
        .collect();
    let table =
        names::name_loft(id, &built, &pieces, ids, &struts).map_err(NodeErrorKind::Naming)?;
    Ok(OpOut::plain(
        ValuePayload::Body(values[0].framed(Arc::new(built.body), id, tol)?),
        table,
    ))
}

/// **A loft's match as the skin takes it**: each strut's end found in its
/// section's profile, by the piece it is on. A loop is walked in its
/// canonical sense, so a fraction along a piece of a loop drawn the other
/// way is counted from the piece's far end.
fn kernel_match<T: Decide>(
    matching: &crate::LoftMatch,
    profiles: &[RecipeNodeId],
    pieces: &[super::ProfilePieces],
    vals: &SlotValues<T>,
) -> Result<sweep::LoftMatch<T>, NodeErrorKind> {
    use crate::LoftStrutEnd as E;
    let struts = match matching {
        crate::LoftMatch::InOrder => return Ok(sweep::LoftMatch::InOrder),
        crate::LoftMatch::Wrap => return Ok(sweep::LoftMatch::Wrap),
        crate::LoftMatch::Struts(struts) => struts,
    };
    let struts = struts
        .iter()
        .enumerate()
        .map(|(strut, listed)| {
            let refused = |fault| NodeErrorKind::LoftStrut { strut, fault };
            let mut ends = Vec::with_capacity(listed.ends.len());
            let mut on: Option<usize> = None;
            for (section, (end, drawn)) in listed.ends.iter().zip(pieces).enumerate() {
                let found = match end {
                    E::Vertex { piece } => drawn.vertex_at(piece),
                    E::Along { piece, .. } => drawn.edge_at(piece),
                };
                let Some((loop_index, at)) = found else {
                    return Err(refused(super::StrutFault::NotDrawn {
                        section,
                        profile: profiles[section],
                        piece: end.piece().clone(),
                    }));
                };
                if *on.get_or_insert(loop_index) != loop_index {
                    return Err(refused(super::StrutFault::LoopsApart {
                        profiles: [profiles[0], profiles[section]],
                    }));
                }
                ends.push(match end {
                    E::Vertex { .. } => sweep::StrutEnd::Vertex(at),
                    E::Along { .. } => {
                        let drawn_from =
                            need_scalar(vals, SlotId::StrutFraction { strut, section })?;
                        sweep::StrutEnd::Within {
                            side: at,
                            fraction: if drawn.reversed[loop_index] {
                                T::one() - drawn_from
                            } else {
                                drawn_from
                            },
                        }
                    }
                });
            }
            let Some(loop_index) = on else {
                unreachable!(
                    "a strut reached evaluation with no ends: every door that writes a loft \
                     and the load door hold it to one a section \
                     (`edit::loft_structure_fault`)"
                )
            };
            Ok(sweep::Strut { loop_index, ends })
        })
        .collect::<Result<_, _>>()?;
    Ok(sweep::LoftMatch::Struts(struts))
}

/// **Where the sections of the loft `node` stand**, first to last, over
/// the document's nominal values: each section's plane in the first
/// section's own coordinates, as [`wire_loft`] skins them, whether or not
/// the loft builds. `None` for a node that is no loft, or one with a
/// section that [`section_plane`] stands nowhere.
#[doc(hidden)]
#[must_use]
pub fn loft_section_planes(
    doc: &crate::Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Option<Vec<RigidMotion<f64>>> {
    let found @ crate::Node::Loft { then, .. } = doc.node(node)? else {
        return None;
    };
    let vals = slots::eval_slots(doc, found, doc.nominal_env()).ok()?;
    let later = then.iter().enumerate().map(|(after, at)| {
        let (profile, _) = doc.defined_by(at.profile)?;
        let crate::Node::Profile(program) = doc.node(profile)? else {
            return None;
        };
        let drawn = program.on.is_some();
        section_plane(after + 1, (profile, drawn), &at.station, &vals).ok()
    });
    core::iter::once(Some(profile::SketchPlane::xy()))
        .chain(later)
        .map(|plane| plane.map(|plane| plane.frame()))
        .collect()
}

/// **The struts of the loft `node` as `evaluation` built it**, whatever
/// match gave them, in the first section's own coordinates, as
/// [`loft_section_planes`] has its planes: the edges of its body that run
/// between two sections' own points, each flattened from the lower
/// section's end or the upper's. A strut through several slabs is an edge
/// in each at v-degree 1, one whose walls turn is an edge for each piece
/// it is parted into, and two that are one edge are said once. Empty
/// for a node that is no loft, or one that `evaluation` has no body of.
#[doc(hidden)]
#[must_use]
pub fn loft_struts(
    doc: &crate::Doc<ProfileProgram>,
    evaluation: &super::Evaluation<f64>,
    node: RecipeNodeId,
) -> Vec<Vec<Point3<f64>>> {
    use crate::names::{EntityKey, Qualifier, RoleSeg as R};
    // The chords that a strut that is no straight line is drawn in.
    const CHORDS: u32 = 16;
    let built = || {
        let crate::Node::Loft { .. } = doc.node(node)? else {
            return None;
        };
        let ValuePayload::Body(framed) = &evaluation.value(node)?.payload else {
            return None;
        };
        Some((framed.body(), evaluation.table(doc.output(node, 0)?)?))
    };
    let Some((body, names)) = built() else {
        return Vec::new();
    };
    // A sub-arc joint is a seam inside a wall, and no strut. A piece of a
    // strut has the strut's name, and its ends after it.
    let strut = |path: &[R]| {
        let whole = match path {
            [whole @ .., R::Fragment(Qualifier::Ends(_))] => whole,
            whole => whole,
        };
        matches!(
            whole,
            [R::LoftSeam(_)] | [R::LoftWall(_), R::AtStrut(_) | R::AtFacing(..)]
        )
    };
    (names.iter())
        .filter(|(name, _)| strut(&name.path))
        .flat_map(|(_, entry)| entry.entities())
        .filter_map(|entity| {
            let EntityKey::Edge(edge) = entity.key else {
                return None;
            };
            let curve = body.edge(edge)?.certified()?;
            let (from, to) = curve.params();
            let chords = match curve.carrier() {
                geom::Curve3::Line { .. } => 1,
                _ => CHORDS,
            };
            let at = |k: u32| from + (to - from) * (f64::from(k) / f64::from(chords));
            Some((0..=chords).map(|k| curve.carrier().eval(at(k))).collect())
        })
        .collect()
}

/// **Section `section`'s plane, after the first**: the first section's,
/// carried by the station's moves in order, each a slide along or a spin
/// about one of the first section's own axes through its origin.
///
/// `drawn` says that `profile`, the section's, is drawn on a frame. It
/// stands where that frame is, so no station can stand it.
fn section_plane<T: Decide>(
    section: usize,
    (profile, drawn): (RecipeNodeId, bool),
    station: &[crate::node::StationMove],
    vals: &SlotValues<T>,
) -> Result<profile::SketchPlane<T>, NodeErrorKind> {
    use crate::node::StationMove as M;
    if drawn {
        return Err(operand_refusal(
            profile,
            super::phrase::FREE_PROFILE,
            "drawn profile",
        ));
    }
    let axis = |a: Axis3| match a {
        Axis3::X => UnitVec3::exact_x(),
        Axis3::Y => UnitVec3::exact_y(),
        Axis3::Z => UnitVec3::exact_z(),
    };
    let mut frame = PoseValue::Frame(RigidMotion::axes_xy(Point3::origin()));
    for (step, m) in station.iter().enumerate() {
        frame = match m {
            M::Slide { along, by: _ } => {
                let by = need_scalar(vals, SlotId::StationSlide { section, step })?;
                pose::slide(frame, axis(*along), by)?
            }
            M::Spin { about, by: _ } => {
                let by = need_angle(vals, SlotId::StationSpin { section, step })?;
                pose::spin(frame, Point3::origin(), axis(*about), by)?
            }
        };
    }
    let PoseValue::Frame(frame) = frame else {
        unreachable!("a frame slid and spun is a frame")
    };
    Ok(profile::SketchPlane::from_frame(frame))
}

/// **A path operand's value at `T`**, as the path
/// node replayed it at this scalar. Nothing is re-resolved; the path
/// node's errors are the operand's own.
fn path_value<T: topo::AtRestPolicy + Decide>(
    results: &View<'_, T>,
    id: RecipeNodeId,
) -> Result<Arc<super::PathValue<T>>, NodeErrorKind> {
    operand(results, id, super::family::PATH, |v| match &v.payload {
        ValuePayload::Path(path) => Some(Arc::clone(path)),
        _ => None,
    })
}

/// **A sweep along a path**: the path's legs read in the profile's own
/// coordinates ([`path_legs`]) and swept by the kernel's chain sweep
/// (`sweep::path_sweep`) at the lane scalar, then named per leg
/// (`names::name_path_sweep`). The body stands in the profile's frame,
/// as an extrude's does.
fn wire_path_sweep<T: crate::mate::SolveScalar + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (profile, path): (RecipeNodeId, RecipeNodeId),
    (profile_view, path_view): (&View<'_, T>, &View<'_, T>),
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    let section = section_value(profile_view, profile)?;
    let path = path_value(path_view, path)?;
    let (legs, places) = path_legs(
        &path.chain,
        section_radius(&section.validated),
        heading(vals, SlotId::Heading),
        band(tol)?,
    )
    .map_err(NodeErrorKind::PathSweep)?;
    let built = sweep::path_sweep::<T>(&section.validated, &legs, tol).map_err(|e| {
        let e = e.renumbered(&|l| section.pieces.written_loop(l));
        NodeErrorKind::PathSweep(path_refusal(
            e,
            &places,
            &path.chain,
            (&section.validated, &legs),
        ))
    })?;
    // Eager N4 emission, before the body is handed to its frame.
    let table =
        names::name_path_sweep(id, &built, &section.pieces).map_err(NodeErrorKind::Naming)?;
    Ok(OpOut::plain(
        ValuePayload::Body(section.framed(Arc::new(built.body), id, tol)?),
        table,
    ))
}

/// **A sweep along a screw**: the section swept by the kernel's screw
/// sweep (`sweep::screw_sweep`) in its own coordinates, about the line
/// `axis` reads or square to the axis at the place its slots hold, then
/// named by its pieces ([`names::name_screw_sweep`]). A profile's body
/// stands in the profile's frame, as an extrude's does; an outline is
/// drawn on no frame, and its body stands where the outline does.
fn wire_screw<T: crate::mate::SolveScalar + topo::AtRestPolicy>(
    id: RecipeNodeId,
    (section, view): (RecipeNodeId, &View<'_, T>),
    (stance, extent): (&crate::node::ScrewStance, &crate::node::ScrewExtent),
    axis: impl Fn(crate::VarId) -> Result<RevolveAxis<T>, NodeErrorKind>,
    vals: &SlotValues<T>,
    tol: Tol,
) -> OpResult<T> {
    use crate::node::ScrewStance as At;
    use sweep::ScrewSection;
    let climb = slot_scalar(vals, SlotId::Climb);
    let extent = match extent {
        crate::node::ScrewExtent::Turns(_) => {
            sweep::ScrewExtent::Turns(slot_scalar(vals, SlotId::Turns))
        }
        crate::node::ScrewExtent::Length(_) => {
            sweep::ScrewExtent::Length(slot_scalar(vals, SlotId::ScrewLength))
        }
    };
    let build = |drawn: ScrewSection<'_, T>, pieces: &super::ProfilePieces| {
        let built = sweep::screw_sweep(drawn, climb, extent, tol)
            .map_err(|e| NodeErrorKind::ScrewSweep(Box::new(screw_refusal(e, section, pieces))))?;
        let table = names::name_screw_sweep(id, &built, pieces).map_err(NodeErrorKind::Naming)?;
        Ok::<_, NodeErrorKind>((Arc::new(built.body), table))
    };
    let (body, table) = match stance {
        At::Around { axis: line } => {
            let outline = path_value(view, section)?;
            let drawn = ScrewSection::Around {
                outline: &outline.chain,
                plane: profile::SketchPlane::xy(),
                axis: axis(*line)?,
            };
            let (body, table) = build(drawn, &outline.pieces)?;
            (super::Framed::own_leaf(body), table)
        }
        At::Beside { .. } | At::Across { .. } => {
            let profile = section_value(view, section)?;
            let drawn = match stance {
                At::Beside { axis: line } | At::Around { axis: line } => ScrewSection::Beside {
                    profile: &profile.validated,
                    axis: axis(*line)?,
                },
                At::Across { at: _ } => ScrewSection::Across {
                    profile: &profile.validated,
                    at: Point2::new(
                        slot_scalar(vals, SlotId::AcrossX),
                        slot_scalar(vals, SlotId::AcrossY),
                    ),
                },
            };
            let (body, table) = build(drawn, &profile.pieces)?;
            (profile.framed(body, id, tol)?, table)
        }
    };
    Ok(OpOut::plain(ValuePayload::Body(body), table))
}

/// **The screw sweep's refusal**, with the piece of `section` that each
/// segment it names is.
fn screw_refusal(
    source: sweep::ScrewSweepError,
    section: RecipeNodeId,
    pieces: &super::ProfilePieces,
) -> super::ScrewSweepRefusal {
    // Which segments a sentence names is one list, whoever reads its ending.
    let segments = source
        .parts(None)
        .into_iter()
        .filter_map(|part| match part {
            sweep::RefusalPart::Segment(at) => {
                Some((at, names::edge_at(pieces, at.loop_index, at.segment)))
            }
            sweep::RefusalPart::Words(_) => None,
        })
        .collect();
    super::ScrewSweepRefusal {
        source,
        section,
        segments,
    }
}

/// **The chain sweep's refusal placed on the author's path**: a refusal
/// naming a leg is placed at the drawn leg or corner `places` holds for
/// it, and one that finds the section not wholly outside a bend
/// (reaching across or touching its axis, or wholly inside the bend) is
/// the corner's own refusal, whose recourse is to round it, or the arc's,
/// whose recourse is its radius: `section` against `legs`, the ones the
/// sweep was handed for `chain`.
fn path_refusal<T: Decide>(
    e: sweep::PathSweepError,
    places: &[super::PathPlace],
    chain: &profile::PlanarChain<T>,
    (section, legs): (&profile::ValidatedProfile<T>, &[sweep::PathLeg<T>]),
) -> super::PathSweepRefusal {
    use super::{PathPlace, PathSweepRefusal};
    use geom_core::{Dimension, Told};
    let place = e
        .leg()
        .and_then(|k| Some((places.get(k).copied()?, legs.get(k)?)));
    let not_outside_the_bend = matches!(
        e,
        sweep::PathSweepError::Turn {
            source: sweep::RevolveError::VertexCrossesAxis { .. }
                | sweep::RevolveError::ArcCrossesAxis { .. },
            ..
        } | sweep::PathSweepError::TouchesAxis { .. }
            | sweep::PathSweepError::TurnsBack { .. }
    );
    match place {
        Some((PathPlace::CornerAfter { after }, _)) if not_outside_the_bend => {
            PathSweepRefusal::Corner {
                after,
                source: Arc::new(e),
            }
        }
        // The axis stands at the arc's centre, seen from where the path
        // runs through the section.
        Some((PathPlace::Leg { leg }, sweep::PathLeg::Turn { axis, .. }))
            if not_outside_the_bend =>
        {
            let centre = axis.origin - Point2::origin();
            let turned = centre.norm();
            let drawn = match chain.legs().nth(leg).map(|leg| leg.segment) {
                Some(profile::ConstructedSegment::Arc { arc, .. }) => arc.radius,
                _ => turned,
            };
            let ratio = |of: T| Told::about(&of, Dimension::Dimensionless, 3);
            let told = |radius: T| Told::about(&radius, Dimension::Length, 3);
            PathSweepRefusal::Bend {
                leg,
                radius: told(drawn),
                turned: (ratio(turned / drawn) != ratio(T::one())).then(|| told(turned)),
                reach: Told::at_least(&section_reach(section, centre), Dimension::Length),
                source: Arc::new(e),
            }
        }
        place => PathSweepRefusal::Build {
            place: place.map(|(place, _)| place),
            source: Arc::new(e),
        },
    }
}

/// **How far a section reaches from the sketch's origin**, where its path
/// starts, or further: the farthest vertex, and past an arc's both ends
/// the far side of its circle.
fn section_radius<T: Decide>(section: &profile::ValidatedProfile<T>) -> T {
    let from_origin = |p: Point2<T>| (p - Point2::origin()).norm();
    let mut reach = T::zero();
    for lp in section.loops() {
        for (vertex, segment) in lp.vertices().iter().zip(lp.segments()) {
            reach = reach.max(from_origin(*vertex));
            reach = match segment.kind {
                profile::SegmentKind::Line { .. } => reach,
                profile::SegmentKind::Arc { arc, .. } => {
                    reach.max(from_origin(arc.centre) + arc.radius)
                }
                profile::SegmentKind::Ellipse { ellipse, .. } => {
                    reach.max(from_origin(ellipse.centre) + ellipse.semi_max())
                }
            };
        }
    }
    reach
}

/// **How far `section` reaches from its origin along `toward`**, for a
/// sentence: the farthest of its vertices and of points close along each
/// curved segment.
fn section_reach<T: Decide>(section: &profile::ValidatedProfile<T>, toward: Vec2<T>) -> T {
    /// Points along a segment: a chord between two sags under a
    /// thousandth of the radius, below the figures the sentence spells.
    const ALONG: u32 = 128;
    let along = |p: Point2<T>| (p - Point2::origin()).dot(toward) / toward.norm();
    let mut reach: Option<T> = None;
    let mut take = |p: Point2<T>| {
        let here = along(p);
        reach = Some(reach.map_or(here, |most| most.max(here)));
    };
    for lp in section.loops() {
        for (&from, segment) in lp.vertices().iter().zip(lp.segments()) {
            take(from);
            for k in 1..ALONG {
                let at = T::integer(k) / T::integer(ALONG);
                match segment.kind {
                    profile::SegmentKind::Line { .. } => break,
                    profile::SegmentKind::Arc { arc, .. } => take(arc.point_from(from, at)),
                    profile::SegmentKind::Ellipse { ellipse, .. } => {
                        take(ellipse.point_from(from, at));
                    }
                }
            }
        }
    }
    reach.unwrap_or_else(T::zero)
}

/// **A path's legs in its sweep's section coordinates** (DESIGN
/// `[variables.kinds]`, a path sweep), each with its place on the
/// author's path, for a section that reaches `reach` from it. The path's
/// start frame stands on the profile: its start at the origin, its start tangent along +z, and its left, the
/// side a counterclockwise turn bends toward, along `heading`. So the
/// path's plane holds +z and `heading`, and its normal is `heading`
/// turned a quarter turn counterclockwise in the profile's plane: the
/// direction of every turn's axis.
///
/// Each leg is carried as the path says it runs ([`profile::Leg::course`]):
/// a straight one by its length, and an arc by its turn about the axis
/// that stands `heading` times its centre's offset to the left of its
/// start. A corner turns, by the turn from its arriving tangent to its
/// leaving one, about the axis through the corner itself, and is a leg of
/// the sweep's own. A cusp has no side to turn toward, and refuses. A nearly
/// round ellipse arc is a circle's ([`profile::PlanarChain::legs_in_form`]),
/// and any other refuses.
fn path_legs<T: Decide>(
    chain: &profile::PlanarChain<T>,
    reach: T,
    heading: Vec2<T>,
    band: Band,
) -> Result<(Vec<sweep::PathLeg<T>>, Vec<super::PathPlace>), super::PathSweepRefusal> {
    use super::PathPlace;
    let left = |v: Vec2<T>| Vec2::new(T::zero() - v.y, v.x);
    let axis = |origin: Point2<T>| RevolveAxis {
        origin,
        dir: left(heading),
    };
    let mut legs = Vec::new();
    let mut places = Vec::new();
    let joints = core::iter::once(None).chain(chain.joints().map(|j| Some(j.kind)));
    for (drawn, (leg, joint)) in chain
        .legs_in_form(reach, band)
        .into_iter()
        .zip(joints)
        .enumerate()
    {
        match joint {
            None | Some(profile::JointKind::Tangent) => {}
            Some(profile::JointKind::Cusp) => {
                return Err(super::PathSweepRefusal::Cusp { leg: drawn });
            }
            Some(kind @ profile::JointKind::Corner { .. }) => {
                let Some((sin, cos)) = kind.turn() else {
                    unreachable!("a corner's turn has a sine and a cosine")
                };
                legs.push(sweep::PathLeg::Turn {
                    axis: axis(Point2::origin()),
                    angle: geom::Azimuth::of(sin, cos).near(T::zero()),
                });
                places.push(PathPlace::CornerAfter { after: drawn - 1 });
            }
        }
        legs.push(match leg.course {
            profile::Course::Straight { length } => sweep::PathLeg::Line { length },
            profile::Course::Ellipse => {
                return Err(super::PathSweepRefusal::EllipseLeg { leg: drawn });
            }
            profile::Course::Turn { angle, centre_left } => sweep::PathLeg::Turn {
                axis: axis(Point2::new(
                    heading.x * centre_left,
                    heading.y * centre_left,
                )),
                angle,
            },
        });
        places.push(PathPlace::Leg { leg: drawn });
    }
    Ok((legs, places))
}

#[cfg(test)]
mod loop_coordinates_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{NodeErrorKind, loop_coordinates};
    use crate::names::NamingError;

    /// Every loop a `u32` addresses gets its own coordinate; one loop
    /// more refuses the profile rather than wrapping onto loop 0.
    #[test]
    fn addresses_every_loop_and_refuses_one_past_the_bound() {
        assert_eq!(loop_coordinates(3).ok(), Some(0..3));
        let max = usize::try_from(u32::MAX).expect("a 32-bit or wider usize");
        assert_eq!(loop_coordinates(max).ok(), Some(0..u32::MAX));
        let Some(past) = max.checked_add(1) else {
            return; // a 32-bit usize holds no count past the bound
        };
        assert!(
            matches!(
                loop_coordinates(past),
                Err(NodeErrorKind::Naming(NamingError::PastWidth { .. }))
            ),
            "one loop past u32::MAX is refused"
        );
    }
}

#[cfg(test)]
mod written_loops_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{NodeErrorKind, StepsRefused};
    use geom_core::{Point2, RigidMotion, Tol, k_stats::Bracket};
    use profile::{Step, Target};

    /// A square of side 1 at `(x, 0)`.
    fn square(x: f64) -> Vec<Step<f64>> {
        let to = |x, y| Step::LineTo(Target::Point(Point2::new(x, y)));
        vec![
            Step::Start(Point2::new(x, 0.0)),
            to(x + 1.0, 0.0),
            to(x + 1.0, 1.0),
            to(x, 1.0),
            Step::LineTo(Target::Start),
        ]
    }

    /// **Keeping what a failed profile wrote decides nothing for the
    /// node**: the loops read for their picture log nothing into the
    /// frame they are read in, so the node's verdict log is what its
    /// refusal decided. The control: the same replay in the frame logs.
    #[test]
    fn the_kept_loops_log_nothing_in_the_nodes_frame() {
        let tol = Tol::witness();
        let control = Bracket::open();
        profile::replay(&square(0.0), tol).expect("a square replays");
        assert!(
            !control.finish().verdicts.is_empty(),
            "the control: a replay decides in the frame it runs in"
        );
        let frame = Bracket::open();
        let kind = NodeErrorKind::Profile(profile::ProfileError::PlaneNotFinite);
        let refused = StepsRefused::unresolved(kind, vec![Ok(square(0.0)), Ok(square(0.5))], tol);
        let (_, kept) = refused.written::<f64>(None, tol, |m: &RigidMotion<f64>| Some(*m));
        let recorded = frame.finish();
        assert_eq!(kept.map(|k| k.loops.len()), Some(2), "both loops are kept");
        assert!(
            recorded.verdicts.is_empty()
                && recorded.escalations.is_empty()
                && recorded.marks.is_empty(),
            "the kept loops logged into the node's frame: {} verdicts",
            recorded.verdicts.len()
        );
    }
}

#[cfg(test)]
mod union_row_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{FoldRow, in_member_space, joins_one_line, judged_at, member_ranks, refused_at};
    use crate::coincide::{NamedCell, NamedCoincidence, RowOrigin};
    use crate::names::{CapEnd, EntityKind, RoleSeg, Sense, StableName};
    use crate::{RecipeNodeId, VarId};

    fn name(kind: EntityKind, node: RecipeNodeId, path: Vec<RoleSeg>) -> StableName {
        StableName { kind, node, path }
    }

    /// Member `m`'s entity `of`, as the union `union` keys it.
    fn from(union: RecipeNodeId, m: u64, of: StableName) -> StableName {
        name(
            of.kind,
            union,
            vec![RoleSeg::From {
                read: VarId::new(1, m),
                of: of.into(),
            }],
        )
    }

    fn row(a: NamedCell, b: NamedCell) -> NamedCoincidence {
        let margin = geom_core::MarginDiag::value(0.0);
        NamedCoincidence {
            cells: vec![a, b],
            relation: topo::Relation::OnCarrier,
            site: topo::DecisionSite::VertexFusion,
            margin,
            discharge: topo::Discharge::of(margin),
            origin: RowOrigin::Node,
        }
    }

    /// Member `m`'s entity of `kind`, a cap role at `end`.
    fn member(m: u64, kind: EntityKind, end: CapEnd) -> StableName {
        name(
            kind,
            RecipeNodeId::new(0, m),
            vec![RoleSeg::Cap(end, crate::RegionRef::Section)],
        )
    }

    /// The row that a step's own is, in member space.
    fn decided<E: core::fmt::Debug>(spelled: Result<FoldRow, E>) -> NamedCoincidence {
        match spelled.unwrap() {
            FoldRow::Decided(row) => row,
            FoldRow::Restates(at) => panic!("restates the judged rows {at:?}"),
            FoldRow::Structure => panic!("structure"),
        }
    }

    /// **A fold row is the member cells that meet** (DM4, "A row names
    /// member cells"): member 1's edge `e` crossed by member 2's two
    /// caps, each crossing decided on member 3's edge `c`, is two
    /// meetings of three member cells, one per cap; a crossing of a seam
    /// the fold minted is the seam's two faces and the crossing face; a
    /// member vertex on a member edge keeps its relation and the order
    /// the step read it in.
    #[test]
    fn a_fold_row_is_the_member_cells_that_meet() {
        let union = RecipeNodeId::new(0, 9);
        let own = VarId::new(1, 9);
        let in_own = |n: StableName| NamedCell::Entity {
            input: own,
            name: n,
        };
        let cell = |m: u64, n: StableName| NamedCell::Entity {
            input: VarId::new(1, m),
            name: n,
        };
        let e = member(1, EntityKind::Edge, CapEnd::Start);
        let c = member(3, EntityKind::Edge, CapEnd::Start);
        let crossing = |edge: StableName, face: StableName| {
            name(
                EntityKind::Vertex,
                union,
                vec![RoleSeg::Crossing {
                    edge: edge.into(),
                    face: face.into(),
                    sense: Sense::Leaves,
                }],
            )
        };
        let sorted = |mut v: Vec<NamedCell>| {
            v.sort();
            v
        };
        for end in [CapEnd::Start, CapEnd::End] {
            let cap = member(2, EntityKind::Face, end);
            let r = decided(in_member_space(
                row(
                    in_own(crossing(
                        from(union, 1, e.clone()),
                        from(union, 2, cap.clone()),
                    )),
                    in_own(from(union, 3, c.clone())),
                ),
                own,
                2,
                |by| by,
                &[],
            ));
            assert_eq!(
                r.relation,
                topo::Relation::Meet,
                "a crossing is no member point"
            );
            assert_eq!(
                r.cells,
                sorted(vec![cell(1, e.clone()), cell(2, cap), cell(3, c.clone())]),
                "the crossing's edge and face, and the cell it was decided on"
            );
            assert_eq!(r.origin, RowOrigin::Fold { step: 2 });
        }
        let (fa, fb, top) = (
            member(1, EntityKind::Face, CapEnd::Start),
            member(2, EntityKind::Face, CapEnd::Start),
            member(3, EntityKind::Face, CapEnd::End),
        );
        let seam = name(
            EntityKind::Edge,
            union,
            vec![RoleSeg::Seam {
                a: from(union, 1, fa.clone()).into(),
                b: from(union, 2, fb.clone()).into(),
            }],
        );
        let v = member(4, EntityKind::Vertex, CapEnd::Start);
        let r = decided(in_member_space(
            row(
                in_own(from(union, 4, v.clone())),
                in_own(crossing(seam, from(union, 3, top.clone()))),
            ),
            own,
            3,
            |by| by,
            &[],
        ));
        assert_eq!(
            (r.relation, r.cells),
            (
                topo::Relation::Meet,
                sorted(vec![
                    cell(1, fa),
                    cell(2, fb),
                    cell(3, top),
                    cell(4, v.clone())
                ])
            ),
            "a member vertex on a seam's crossing meets the seam's faces and the face"
        );
        let r = decided(in_member_space(
            row(
                in_own(from(union, 4, v.clone())),
                in_own(from(union, 1, e.clone())),
            ),
            own,
            1,
            |by| by,
            &[],
        ));
        assert_eq!(
            (r.relation, r.cells),
            (topo::Relation::OnCarrier, vec![cell(4, v), cell(1, e)]),
            "a member vertex on a member edge is the two-cell row, as read"
        );
        // A point decided on the very cell it is states nothing.
        let on_itself = NamedCoincidence {
            relation: topo::Relation::Meet,
            ..row(
                in_own(from(union, 1, member(1, EntityKind::Edge, CapEnd::Start))),
                in_own(from(union, 1, member(1, EntityKind::Edge, CapEnd::Start))),
            )
        };
        assert!(
            in_member_space(on_itself, own, 3, |by| by, &[]).is_err(),
            "a meeting of one cell is refused"
        );
    }

    /// **Of a wall made of two halves, a row names those that hold the contact**,
    /// as the judged rows say. Member 3's edge lies in member 1's wall, whose
    /// halves an earlier step left one face.
    #[test]
    fn a_fold_row_names_the_halves_of_a_wall_that_hold_the_contact() {
        let union = RecipeNodeId::new(0, 9);
        let own = VarId::new(1, 9);
        let of = |input, name| NamedCell::Entity { input, name };
        let cell = |m, n: &StableName| of(VarId::new(1, m), n.clone());
        let edge = member(3, EntityKind::Edge, CapEnd::Start);
        let [near, far] = [CapEnd::Start, CapEnd::End].map(|end| member(1, EntityKind::Face, end));
        let halves = [&near, &far].map(|half| from(union, 1, half.clone()));
        let wall = name(
            EntityKind::Face,
            union,
            vec![RoleSeg::Merged(halves.to_vec())],
        );
        let at = |site, row| NamedCoincidence { site, ..row };
        let lies = |a, b| at(topo::DecisionSite::LineOnFace, row(a, b));
        let step = |judged: &[NamedCoincidence]| {
            let row = lies(of(own, from(union, 3, edge.clone())), of(own, wall.clone()));
            in_member_space(row, own, 3, |by| by, judged)
        };
        let in_half = |half: &StableName| lies(cell(3, &edge), cell(1, half));
        let all = {
            let mut all = vec![cell(1, &near), cell(1, &far), cell(3, &edge)];
            all.sort();
            all
        };

        let other = at(topo::DecisionSite::ArcOnFace, in_half(&far));
        let one = step(&[other.clone(), in_half(&near)]);
        assert!(
            matches!(&one, Ok(FoldRow::Restates(at)) if *at == [1]),
            "the edge in one half is what the judged row says, and the other site's says nothing"
        );
        let both = decided(step(&[in_half(&near), in_half(&far)]));
        assert_eq!(
            (both.relation, &both.cells),
            (topo::Relation::Meet, &all),
            "the edge in both"
        );
        let neither = decided(step(&[other]));
        assert_eq!(neither.cells, all, "no judged row says which");
        // An edge that the fold minted between two faces of member 2, both
        // pieces of one: its one member cell is no edge, so the two meet.
        let face = from(union, 2, member(2, EntityKind::Face, CapEnd::Start));
        let seam = vec![RoleSeg::Seam {
            a: face.clone().into(),
            b: face.into(),
        }];
        let seam = of(own, name(EntityKind::Edge, union, seam));
        let on = of(own, from(union, 1, near.clone()));
        let minted = decided(in_member_space(lies(seam, on), own, 3, |by| by, &[]));
        assert_eq!(minted.relation, topo::Relation::Meet);
        assert!(minted.cells.contains(&cell(1, &near)));
        assert_eq!(minted.cells.len(), 2);
    }

    /// **A carrier pair's row is never a fold step's**: an `OnCarrier`
    /// between a member face and a face the fold merged from two is one
    /// no step decides, since a step runs with the pairwise verdicts
    /// given, so one that would be rewritten is a kernel bug.
    #[test]
    #[should_panic(expected = "decides no carrier pair itself")]
    fn a_fold_row_on_a_face_made_of_two_panics() {
        let union = RecipeNodeId::new(0, 9);
        let own = VarId::new(1, 9);
        let in_own = |n: StableName| NamedCell::Entity {
            input: own,
            name: n,
        };
        let merged = name(
            EntityKind::Face,
            union,
            vec![RoleSeg::Merged(vec![
                from(union, 1, member(1, EntityKind::Face, CapEnd::Start)),
                from(union, 2, member(2, EntityKind::Face, CapEnd::End)),
            ])],
        );
        let pair = row(
            in_own(from(union, 3, member(3, EntityKind::Face, CapEnd::End))),
            in_own(merged),
        );
        let _ = in_member_space(pair, own, 3, |by| by, &[]);
    }

    /// **A join of a line with itself is structure, and a join of two
    /// lines is a row though a member lies along both**: a line merged from
    /// members 1 and 2 against member 1's own edge states nothing, and
    /// against one merged from 1 and 3 it says that all three edges are one
    /// line.
    #[test]
    fn a_join_is_structure_only_where_one_line_holds_the_other() {
        let union = RecipeNodeId::new(0, 9);
        let own = VarId::new(1, 9);
        let edge = |m: u64| from(union, m, member(m, EntityKind::Edge, CapEnd::Start));
        let merged = |ms: [u64; 2]| {
            let of = ms.map(edge).to_vec();
            name(EntityKind::Edge, union, vec![RoleSeg::Merged(of)])
        };
        let joined = |a: StableName, b: StableName| {
            let [a, b] = [a, b].map(|name| NamedCell::Entity { input: own, name });
            NamedCoincidence {
                relation: topo::Relation::SameOriented,
                site: topo::DecisionSite::CarrierJoin,
                ..row(a, b)
            }
        };
        assert!(joins_one_line(&joined(edge(1), edge(1))));
        assert!(joins_one_line(&joined(merged([1, 2]), edge(1))));
        assert!(joins_one_line(&joined(edge(2), merged([1, 2]))));
        assert!(!joins_one_line(&joined(edge(1), edge(2))));
        let two = joined(merged([1, 2]), merged([1, 3]));
        assert!(!joins_one_line(&two));
        let spelled = decided(in_member_space(two, own, 3, |by| by, &[]));
        let cells = [1, 2, 3].map(|m| NamedCell::Entity {
            input: VarId::new(1, m),
            name: member(m, EntityKind::Edge, CapEnd::Start),
        });
        assert_eq!(spelled.cells, cells);
    }

    /// **One pair's two rows are two statements** (DM4: a coincidence
    /// row is a decision): an edge touching a curved face at two
    /// isolated points is two rows with one cell pair and one relation,
    /// and both publish. Two pairs stating one row exactly, a member
    /// read twice, publish it once; two pairs whose rows differ in their
    /// margin are two rows.
    #[test]
    fn one_pairs_two_rows_publish_and_a_repeated_read_collapses() {
        let cell = |m: u64, kind| NamedCell::Entity {
            input: VarId::new(1, m),
            name: name(
                kind,
                RecipeNodeId::new(0, m),
                vec![RoleSeg::Cap(CapEnd::Start, crate::RegionRef::Section)],
            ),
        };
        let at = |margin: f64, pair: [u32; 2]| {
            let margin = geom_core::MarginDiag::value(margin);
            NamedCoincidence {
                cells: vec![cell(1, EntityKind::Edge), cell(2, EntityKind::Face)],
                relation: topo::Relation::SurfaceTangent,
                site: topo::DecisionSite::TangentWitness,
                margin,
                discharge: topo::Discharge::of(margin),
                origin: RowOrigin::Judged { pair },
            }
        };
        let publish = |judged: &[NamedCoincidence]| {
            let mut rows = Vec::new();
            judged
                .iter()
                .map(|r| judged_at(&mut rows, r.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            publish(&[at(0.0, [0, 1]), at(0.0, [0, 1])]),
            [0, 1],
            "one pair's two touches, both published"
        );
        assert_eq!(
            publish(&[at(1e-9, [0, 2]), at(1e-9, [1, 2])]),
            [0, 0],
            "a member read twice states one row"
        );
        assert_eq!(
            publish(&[at(0.0, [0, 2]), at(1e-9, [1, 2])]),
            [0, 1],
            "two pairs at two margins are two rows"
        );
    }

    /// **An n-ary refusal keeps the members it names**: a box read its
    /// member and a judgement its pair, each at the member's place, and a
    /// fold step none (its `FoldStep` names the member).
    #[test]
    fn a_refusal_keeps_the_members_its_run_names() {
        let error = || Box::new(topo::BooleanError::UnrepresentableResult);
        // Places offset from the indices, so a place read where an index
        // belongs shows.
        let place = |i: usize| u32::try_from(i).unwrap() + 10;
        assert_eq!(
            refused_at(
                &topo::NaryRefusal::Hull {
                    member: 2,
                    error: error()
                },
                place
            ),
            Some(crate::eval::NaryAt::Hull { member: 12 })
        );
        assert_eq!(
            refused_at(
                &topo::NaryRefusal::Judgement {
                    a: 3,
                    b: 1,
                    error: error()
                },
                place
            ),
            Some(crate::eval::NaryAt::Judgement { a: 13, b: 11 })
        );
        assert_eq!(
            refused_at(
                &topo::NaryRefusal::Step {
                    member: 2,
                    error: error()
                },
                place
            ),
            None
        );
    }

    /// **A member's rank is its read's place among the distinct reads**:
    /// the lesser read the lesser rank, whatever the list order, and a
    /// read spelled twice one rank, which the kernel breaks by list
    /// order (`topo::nary_boolean`).
    #[test]
    fn a_members_rank_is_its_reads_place() {
        let reads = [
            VarId::new(7, 7),
            VarId::new(3, 3),
            VarId::new(5, 5),
            VarId::new(3, 3),
        ];
        assert_eq!(member_ranks(&reads).ok(), Some(vec![2, 0, 1, 0]));
    }
}

#[cfg(test)]
mod frame_origin_rows {
    use super::*;

    /// **A frame whose origin is not finite is told as a point**, which has
    /// no length. Red with the origin's refusal worded as a direction's.
    #[test]
    fn a_frame_origin_that_is_not_finite_is_told_as_a_point() {
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let refused = |at: f64| {
            frame_axes(Point3::new(at, 0.0, 0.0), x, y, Band::least())
                .err()
                .map(|e| e.node_error().to_string())
        };
        assert_eq!(refused(0.0), None);
        for at in [f64::INFINITY, f64::NAN] {
            let said = refused(at).unwrap_or_default();
            assert!(
                said.starts_with("the frame origin is not a finite point."),
                "{said:?}"
            );
        }
    }
}
