//! The persistence doors' ONE shared validator (spec D2/D6.3; DESIGN
//! engineering convention 2, discharged M5 S4):
//!
//! [`validate_document`] holds every direction-independent document
//! check and is invoked by BOTH doors — at save on the in-memory
//! document before a byte is written, at load on the parsed document
//! before anything else sees it. A document that would refuse to load is therefore
//! impossible to save by construction: not two mirrored door sets
//! kept in sync by a sweep, but code that is literally the same and
//! cannot drift.
//!
//! **The census of its walks is the code's.** [`Walk`] is the roster,
//! [`Walk::ORDER`] is the order [`validate_document`] iterates, and
//! [`Walk::run`] is the exhaustive map from a walk to the function
//! behind it and to the refusal it raises — none of the three compiles
//! with a walk missing from it. What each walk covers, and why, is on
//! that walk's own variant; a second hand-written list here is exactly
//! what undercounted twice.
//!
//! One thing no roster can carry stays in prose: **the ORDER** — which
//! adjacencies are contracts and which are free — is on
//! [`validate_document`].
//!
//! The genuinely asymmetric residue stays at its door and is the
//! symmetry sweep's whole remit now: header/parse/position errors and
//! the wire-only canonical-set rule ([`super::wire`]) are load-only by
//! nature; serializer failure is save-only; ε reconciliation is
//! process state, not a document property.

use crate::Said;
use crate::appearance::AppearanceRecord;
use crate::distribution::DistributionFault;
use crate::doc::{
    DocParamField, ExpansionFault, FreeVar, NameCarrier, VarName, VarReadFault, WitnessSiteFault,
};
use crate::expr::Expr;
use crate::meta::MetaVersionError;
use crate::node::SlotId;
use crate::node::{AssertionBoundFault, Node, RecipeNodeId};
use crate::program::{ProfileDoc, ProgramRefusal};
use crate::say;
use crate::sentence;
use crate::spoken::SpokenVar;
use crate::spoken::{SpokenName, SpokenNode};
use crate::var::{Var, VarId, VarKind, VarRef};

/// Where a non-finite float sits (the D2 refusal's typed site).
#[derive(Debug, Clone, PartialEq)]
pub enum NonFiniteSite {
    /// The recorded ε.
    Epsilon,
    /// A continuous free variable the document holds, by its name where
    /// it has one.
    DocParam {
        /// The variable.
        var: VarRef,
        /// Which float of the parameter it is — the nominal, or the
        /// annotation's offset. The walk has to identify the field to
        /// decide there is a defect at all, so it says which one
        /// rather than discarding the answer.
        field: DocParamField,
    },
    /// A float inside an appearance record's metadata.
    Metadata {
        /// The attributed name, its minting node spoken from the
        /// document.
        name: SpokenName,
        /// The metadata key.
        key: String,
        /// Path within the value tree (dot/index notation).
        path: String,
    },
}

// The site prose. Each arm names WHERE the float sits, in the
// vocabulary a document author reads.
impl crate::Say for NonFiniteSite {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Epsilon => f.write_str("the recorded ε"),
            Self::DocParam {
                var,
                field: DocParamField::Nominal,
            } => write!(f, "{}", SiteVar(var)),
            Self::DocParam { var, field } => {
                write!(f, "{}, {field}", SiteVar(var))
            }
            Self::Metadata { name, key, path } => {
                say!(
                    f,
                    format_args!("metadata {key} on ", key = geom_core::prose::Quoted(key)),
                    Said(&name, by),
                    format_args!(", at {path}")
                )
            }
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for NonFiniteSite {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// A site's variable as prose: `variable w`, or the bare address's own
/// `variable <tag>`.
struct SiteVar<'a>(&'a VarRef);

impl core::fmt::Display for SiteVar<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.0 {
            VarRef::Name(name) => write!(f, "variable {name}"),
            VarRef::Id(_) => write!(f, "{}", self.0),
        }
    }
}

/// **The roster of [`validate_document`]'s walks, in the order it runs
/// them** — the census of this door's refusals, in code rather than in
/// prose beside it.
///
/// A hand-written table of "which walk produces which refusal"
/// undercounted twice in three rounds, once by a whole walk. Nothing
/// here is written twice: [`Walk::ORDER`] is what
/// [`validate_document`] iterates, [`Walk::run`] is the exhaustive map
/// from a walk to the function behind it, and
/// `tests::every_snapshot_error_arm_names_the_walk_that_produces_it`
/// places every [`SnapshotError`] arm in the walk that raises it —
/// each of the three stops compiling when a walk or an arm is added
/// and not placed. What the code cannot know — the EDIT-door twin each
/// refusal has, and whether its predicate is shared — is said on each
/// [`SnapshotError`] arm's own doc; the table in the closed
/// `work/edit/three-door-predicates-are-hand-copied-not-shared` is the
/// record of the round that measured it, not a census kept current.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Walk {
    /// [`first_non_finite`] over ε, the params and the appearance
    /// records — every float the format would write, checked finite,
    /// with a typed site name.
    ///
    /// Expression literals are finite BY CONSTRUCTION (`Formula::literal`
    /// refuses non-finite — ruled door 1; the load side re-runs the
    /// same constructors), so this walk covers the float carriers
    /// outside that door: profile PLANE PLACEMENTS (program args are
    /// Exprs, already doored), continuous doc params, the recorded ε,
    /// and D7 metadata trees. A NEW float-carrying field must join it — the D2 round-trip
    /// property tests are the tripwire. Post-parse it cannot fire —
    /// JSON has no non-finite tokens — which is the asymmetry being
    /// BYTE-level, not a reason to fork the validator.
    NonFinite,
    /// [`first_distribution_fault`] over the variable table: the E2
    /// invariants of every doc param's distribution beyond finiteness,
    /// by the same `Distribution::check` the edit door runs.
    Distribution,
    /// [`first_display_unit_fault`] over the variable table: every
    /// document parameter's authored display unit measures the
    /// dimension it was declared with. A literal needs no twin walk
    /// (`Formula::literal_with_unit` makes the pairing at construction and
    /// the load side re-runs it); a `FreeVar` does, because its
    /// payload is `pub` and its dimension is data.
    DisplayUnit,
    /// [`first_var_fault`] over the variable table (VARIABLES-DESIGN
    /// VR1–VR3): the mint log it asks counts up from one, every
    /// variable's stored kind is its definition's,
    /// every id is logged in the mint as a variable's, every name sits
    /// on a live variable, and no name is held twice.
    Vars,
    /// [`first_output_fault`] over the variable table and the node map
    /// (D10): every output row names a live node, a port of its
    /// signature and that port's kind, no port has two rows, and every
    /// live node has a row for each of its ports.
    OutputSignature,
    /// [`first_selection_fault`] over the variable table (D10): every
    /// selection is of a selection kind, holds its names in that kind's
    /// stored form, and reads a body variable the mint holds, which, when
    /// live, is a `Body` no world placement defines.
    Selection,
    /// [`first_pose_fault`] over the variable table (D10): every pose
    /// definition reads minted variables, a live read at a kind it
    /// admits and a live scalar at its slot's dimension; no flip flips
    /// a flip, no role is read off a pose that does not offer it or at
    /// a read that does not admit its kind, a move's, a flip's and a
    /// carried pose's stored kind is its read's, and no definition reaches itself through its reads — the
    /// predicates the seat door asks of a pose it mints.
    Pose,
    /// [`first_definition_read_fault`] over every defined variable's
    /// definition: it holds no name leaf, and every variable it reads
    /// is one the mint log holds, read at its kind when live — the
    /// predicate the edit doors ask (`Doc::var_read_faults`). A
    /// definition reading a deleted variable is legal, as a slot's
    /// reader is (VR7).
    DefinitionRead,
    /// [`Doc::observed_read_fault`](crate::Doc) over every construction's
    /// slots (D10): none reads an observed variable — a measure's
    /// output, or a definition reading one, directly or through
    /// another — which only an assertion reads. The edit door's
    /// `ConstructionReadsObserved`, asked of a file.
    ObservedRead,
    /// [`first_definition_cycle`] over the variable table (VR3): no
    /// definition reads its own variable back, and no variable's
    /// expansion outgrows [`crate::edit::DEFINITION_NODE_BOUND`].
    /// After the read walk, so a cycle is a cycle of live variables.
    DefinitionCycle,
    /// [`first_slot_read_fault`] over every slot expression's readers,
    /// by the same `Doc::var_read_faults` the edit doors ask: a reader
    /// names a minted variable, and a live one at its kind. A reader of
    /// a variable minted and since deleted is legal — it is that
    /// variable's unresolved reader (VR7), refused at evaluation.
    SlotRead,
    /// [`first_payload_read_fault`] over the readers of every
    /// expression no slot addresses, asking that same one predicate.
    ///
    /// **Why this is a second walk rather than a wider domain for
    /// [`Walk::SlotRead`]**: the two answer at different ADDRESSES — a
    /// slot fault names the slot, a payload fault has only the node to
    /// name — so folding them would mint an address that is sometimes
    /// absent, and would erase the order between them, which
    /// [`validate_document`] holds as a contract.
    PayloadRead,
    /// [`first_operand_read_fault`] over every operand's read (D10): it
    /// names a minted variable, and a live one of a kind its seat
    /// admits that is no world placement's copy. A read of an output
    /// deleted since is legal — its reader is
    /// stranded, refused at evaluation.
    OperandRead,
    /// [`first_unnamed_reader_fault`] over the variable table: a
    /// variable with no name has exactly one reader (VR2, VR9).
    UnnamedReader,
    /// [`first_program_fault`] over the profile programs
    /// ([`crate::ProfileProgram::door_fault`]) and their blocks' indices
    /// against the document's variable table (`Doc::block_fault`: an
    /// index that is no index, a read of it outside its block), and the
    /// path programs ([`crate::program::ProfilePayload::path_fault`]) —
    /// the questions the edit door asks a program too (`[recipe.doors]`).
    /// A block whose index was deleted loads, as every reader of a
    /// deleted variable does, and is refused at evaluation. No value is read, so a program
    /// whose values refuse loads (V1 class 2: legal at rest) and is
    /// refused typed at evaluation. A step argument's kind is
    /// [`Walk::SlotRead`]'s, not a second spelling here.
    Program,
    /// [`first_line_fault`] over the lines of profiles and the revolves
    /// that turn about them ([`crate::LineFault`]): the predicates the
    /// edit door asks of a revolve it writes. After [`Walk::Program`],
    /// whose lattice says which pieces a program draws.
    Line,
    /// [`validate_snapshot`] over the document's structural invariants
    /// — the ones `apply` maintains, re-checked because a parsed
    /// snapshot is not trusted and an in-memory one can be corrupted
    /// through the `pub` payload or an in-crate bug.
    ///
    /// Every rule an edit door also decides is DELEGATED to the one
    /// predicate both doors ask, and this walk only names the answer in
    /// the load door's vocabulary. What is stated THERE and nowhere
    /// else is what only a FILE can be wrong about — `order` against
    /// the node map, ids the mint log does not hold and a forward input
    /// — plus the two liveness walks
    /// whose rule is the node map's own lookup. Each site says which it
    /// is.
    Snapshot,
}

impl Walk {
    /// Every walk, in the order [`validate_document`] runs them —
    /// which it runs them BY, so this is the order rather than a
    /// description of it.
    pub(crate) const ORDER: [Walk; 17] = [
        Walk::NonFinite,
        Walk::Distribution,
        Walk::DisplayUnit,
        Walk::Vars,
        Walk::OutputSignature,
        Walk::Selection,
        Walk::Pose,
        Walk::DefinitionRead,
        Walk::ObservedRead,
        Walk::DefinitionCycle,
        Walk::SlotRead,
        Walk::PayloadRead,
        Walk::OperandRead,
        Walk::Program,
        Walk::Line,
        Walk::Snapshot,
        Walk::UnnamedReader,
    ];

    /// **This walk over one document**, or `None` when it finds
    /// nothing — the map from a walk to the function behind it and to
    /// the refusal it raises.
    ///
    /// Exhaustive with no wildcard arm, which is what makes [`Walk`]
    /// the census rather than a comment beside one: a walk added to
    /// the enum does not compile until it says what it runs, and one
    /// missing from [`Walk::ORDER`] never executes — which
    /// `tests::every_snapshot_error_arm_names_the_walk_that_produces_it`
    /// reds on.
    fn run(self, snapshot: &ProfileDoc) -> Option<super::PersistError> {
        match self {
            Walk::NonFinite => {
                first_non_finite(snapshot).map(|site| super::PersistError::NonFinite { site })
            }
            Walk::Distribution => first_distribution_fault(snapshot)
                .map(|(var, fault)| super::PersistError::Distribution { var, fault }),
            Walk::DisplayUnit => first_display_unit_fault(snapshot).map(|(var, unit, declared)| {
                super::PersistError::DisplayUnit {
                    var,
                    unit,
                    declared,
                }
            }),
            Walk::Vars => first_var_fault(snapshot).map(super::PersistError::Snapshot),
            Walk::OutputSignature => {
                first_output_fault(snapshot).map(super::PersistError::Snapshot)
            }
            Walk::Selection => first_selection_fault(snapshot).map(super::PersistError::Snapshot),
            Walk::Pose => first_pose_fault(snapshot).map(super::PersistError::Snapshot),
            Walk::DefinitionRead => {
                first_definition_read_fault(snapshot).map(super::PersistError::Snapshot)
            }
            Walk::ObservedRead => snapshot.observed_read_fault().map(|(node, slot, var)| {
                super::PersistError::Snapshot(SnapshotError::ObservedRead {
                    node: snapshot.spoken(node),
                    slot,
                    var: snapshot.spoken_var(var),
                })
            }),
            Walk::DefinitionCycle => {
                first_definition_cycle(snapshot).map(super::PersistError::Snapshot)
            }
            Walk::SlotRead => first_slot_read_fault(snapshot).map(|(node, slot, fault)| {
                read_refusal(
                    snapshot,
                    snapshot.spoken(node),
                    ReadAddress::Slot(slot),
                    fault,
                )
            }),
            Walk::PayloadRead => first_payload_read_fault(snapshot).map(|(node, fault)| {
                read_refusal(snapshot, snapshot.spoken(node), ReadAddress::Payload, fault)
            }),
            Walk::OperandRead => {
                first_operand_read_fault(snapshot).map(super::PersistError::Snapshot)
            }
            Walk::UnnamedReader => {
                first_unnamed_reader_fault(snapshot).map(super::PersistError::Snapshot)
            }
            Walk::Program => first_program_fault(snapshot).map(|(node, refusal)| {
                super::PersistError::ProfileProgram {
                    node: snapshot.spoken(node),
                    refusal: Box::new(refusal),
                }
            }),
            Walk::Line => first_line_fault(snapshot).map(super::PersistError::Snapshot),
            Walk::Snapshot => validate_snapshot(snapshot)
                .err()
                .map(super::PersistError::Snapshot),
        }
    }
}

/// The shared validator (module docs): every direction-independent
/// document check, in one place, invoked by both doors. The walks it
/// runs are [`Walk`]'s variants, in [`Walk::ORDER`] — which this
/// function iterates, so the roster IS the order rather than a
/// description of it.
///
/// **The order is a CONTRACT, not an implementation detail**: a
/// document broken in two ways at once is refused by the EARLIER walk,
/// so that is the refusal every caller comparing two doors' answers
/// reads, and moving a walk changes the diagnosis of every file broken
/// both ways. `rv_onepred3_probes::rv_the_slot_walk_shadows_a_structural_refusal_it_did_not_shadow_before`
/// is the row that pins the class.
///
/// **Which adjacencies are contracts, and which are free.** A walk's
/// position is load-bearing exactly when some document is broken in
/// both its subject and its neighbour's, so that moving it re-diagnoses
/// that document. These are, each with the row that says so:
///
/// - [`Walk::SlotRead`] before [`Walk::PayloadRead`]
///   (`load_door_payload_param_ref::a_document_broken_in_a_slot_and_in_a_payload_reads_the_slot_refusal`).
/// - Both read walks before [`Walk::Snapshot`]
///   (`…::an_assertion_bound_on_a_non_measure_reads_the_payload_refusal`,
///   and `rv_onepred3_probes::rv_the_slot_walk_shadows_a_structural_refusal_it_did_not_shadow_before`
///   for the slot half): a node can carry a broken param reference AND
///   a structurally invalid shape, and the param-table answer names the
///   parameter while the structural one does not.
///
/// [`Walk::UnnamedReader`] comes last: how many readers a variable has
/// is a question about the readers, so it is asked once every reader is
/// known to be well-formed — a slot a structurally broken node no
/// longer addresses leaves its variable unread, and the structural
/// fault is the answer
/// (`rv_payloadrefs_probes::rv_an_expression_no_walk_reads_is_refused_structurally_not_as_a_param_ref`).
///
/// The slot walks before [`Walk::Program`] is a contract of the same
/// kind with a different reason: a step whose argument is an angle
/// where the role fixes a length is a slot fault, and a program fault
/// is the wrong sentence for it.
///
/// The rest are FREE, and no row pins them: [`Walk::NonFinite`],
/// [`Walk::Distribution`] and [`Walk::DisplayUnit`] read the param
/// table's three independent properties, and a parameter broken in two
/// of them is a file this door refuses either way. Reordering those
/// three changes which sentence such a file gets and breaks no stated
/// contract.
pub(crate) fn validate_document(snapshot: &ProfileDoc) -> Result<(), super::PersistError> {
    for walk in Walk::ORDER {
        if let Some(refusal) = walk.run(snapshot) {
            return Err(refusal);
        }
    }
    Ok(())
}

/// **Where a read fault was found** — the ONE thing the two read walks
/// differ in, and therefore the only argument [`read_refusal`] needs
/// beside the fault itself.
enum ReadAddress {
    /// A SLOT expression, at the slot that addresses it
    /// ([`Walk::SlotRead`]).
    Slot(SlotId),
    /// An expression no slot addresses ([`crate::node::payload_expr`],
    /// [`Walk::PayloadRead`]): the node is the whole address.
    Payload,
}

/// **The read walks' answer, in the load door's vocabulary** — one
/// mapper for both walks, because the FAULT is one vocabulary
/// ([`VarReadFault`], the one predicate both doors ask) and only the
/// address differs. The walks hand it only the faults this door
/// refuses: an unminted id, or a live variable read at another kind.
fn read_refusal(
    snapshot: &ProfileDoc,
    node: SpokenNode,
    address: ReadAddress,
    fault: VarReadFault,
) -> super::PersistError {
    super::PersistError::Snapshot(match (address, fault) {
        (_, VarReadFault::Unminted { var }) => SnapshotError::ReaderOfUnmintedVar { node, var },
        (
            ReadAddress::Slot(slot),
            VarReadFault::Kind {
                var,
                declared,
                referenced,
            },
        ) => SnapshotError::SlotVarKind {
            node,
            slot,
            var: Box::new(snapshot.spoken_var(var)),
            found: declared,
            expected: crate::SlotKind::Is(referenced),
        },
        (
            ReadAddress::Payload,
            VarReadFault::Kind {
                var,
                declared,
                referenced,
            },
        ) => SnapshotError::PayloadVarKind {
            node,
            var: snapshot.spoken_var(var),
            declared,
            referenced,
        },
        (_, VarReadFault::Dead { .. }) => {
            unreachable!("the read walks pass on a dead reader")
        }
    })
}

/// The first fault of `expr`'s readers this door refuses: a dead
/// reader is legal.
fn refused_read(snapshot: &ProfileDoc, expr: &Expr) -> Option<VarReadFault> {
    snapshot.var_read_faults(expr).into_iter().find(|fault| {
        matches!(
            fault,
            VarReadFault::Unminted { .. } | VarReadFault::Kind { .. }
        )
    })
}

/// The first document parameter whose authored display unit does not
/// MEASURE its declared dimension, as `(name, what the unit measures,
/// what was declared)`, or `None`.
///
/// Expression literals need no twin walk — `Formula::literal_with_unit`
/// checks the pairing at construction and the load side re-runs that
/// same constructor, so a literal cannot reach a document mismatched.
/// A `FreeVar` has no such door to make total: its payload is `pub`
/// and its dimension is data, which is exactly the asymmetry this walk
/// covers.
fn first_display_unit_fault(
    snapshot: &ProfileDoc,
) -> Option<(SpokenVar, crate::expr::Dimension, crate::expr::Dimension)> {
    free_vars(snapshot).find_map(|(id, p)| match p {
        FreeVar::Continuous {
            dim, display_unit, ..
        } => {
            // The SAME reading the edit door and the literal
            // constructor make (`UnitSym::measures`): what a unit
            // measures is one fact, stated once.
            let measured = display_unit.measures();
            (measured != *dim).then(|| (snapshot.spoken_var(id), measured, *dim))
        }
        FreeVar::Count { .. } => None,
    })
}

/// The snapshot's free variables, by id.
fn free_vars(snapshot: &ProfileDoc) -> impl Iterator<Item = (VarId, &FreeVar)> {
    snapshot
        .vars
        .iter()
        .filter_map(|(&id, var)| Some((id, var.free()?)))
}

/// **The first output row that disagrees with its operation's
/// signature**, or the first port of a live node with no row (D10):
/// the rows in id order, then the live nodes in id order, each by port.
/// A placer whose operand chain is not live has no kind to check its
/// port against, and the structural walk, which runs after, refuses
/// the chain: [`SnapshotError::OperandUnminted`] for a read of a
/// variable never minted. A read a delete stranded loads, and refuses
/// at evaluation (`NodeErrorKind::UnresolvedRead`).
fn first_output_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    let mut rows: std::collections::BTreeMap<(RecipeNodeId, u8), VarId> =
        std::collections::BTreeMap::new();
    for (&id, var) in snapshot.vars.iter() {
        let Some((node, port)) = var.def().output() else {
            continue;
        };
        let fault = |fault| SnapshotError::OutputSignature {
            node: snapshot.spoken(node),
            fault: Box::new(fault),
        };
        let Some(live) = snapshot.nodes.get(&node) else {
            return Some(SnapshotError::OutputSignature {
                node: crate::spoken::SpokenNode::absent(node),
                fault: Box::new(OutputFault::NodeAbsent {
                    var: snapshot.spoken_var(id),
                }),
            });
        };
        let ports = live.outputs();
        let Some(signed) = ports.get(usize::from(port)) else {
            return Some(fault(OutputFault::PortOutside {
                var: snapshot.spoken_var(id),
                port,
                ports: ports.len(),
            }));
        };
        if let Some(kind) = snapshot
            .signature(node)
            .and_then(|sig| sig.get(usize::from(port)).map(|&(_, kind)| kind))
            && kind != var.kind()
        {
            return Some(fault(OutputFault::Kind {
                var: snapshot.spoken_var(id),
                port: signed.name,
                stored: var.kind(),
                signature: kind,
            }));
        }
        if let Some(&first) = rows.get(&(node, port)) {
            return Some(fault(OutputFault::Twice {
                port: signed.name,
                first: snapshot.spoken_var(first),
                second: snapshot.spoken_var(id),
            }));
        }
        rows.insert((node, port), id);
    }
    for (&node, live) in snapshot.nodes.iter() {
        for (port, signed) in (0u8..).zip(live.outputs()) {
            if !rows.contains_key(&(node, port)) {
                return Some(SnapshotError::OutputSignature {
                    node: snapshot.spoken(node),
                    fault: Box::new(OutputFault::Missing { port: signed.name }),
                });
            }
        }
    }
    None
}

/// The first pose definition, in id order, no door could have written
/// ([`Walk::Pose`]). A read or a scalar the mint holds and the table no
/// longer does is legal: its reader is unresolved, refused at
/// evaluation (VR7).
fn first_pose_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    use crate::pose::{PoseDef, PoseFault};
    let fault_of = |id: crate::VarId, def: &PoseDef, kind: crate::VarKind| -> Option<PoseFault> {
        for (read, &var, role, expected) in def.reads() {
            match (snapshot.var(var), role) {
                (None, _) if snapshot.mint.has_var(var) => {}
                (None, _) => return Some(PoseFault::Unminted { var }),
                (Some(held), Some(role)) => {
                    if crate::pose::role_kind(held.kind(), role, expected).is_none() {
                        return Some(PoseFault::Role {
                            read,
                            role,
                            found: held.kind(),
                            expected,
                        });
                    }
                }
                (Some(held), None) if !expected.admits(held) => {
                    return Some(PoseFault::ReadKind {
                        read,
                        found: held.kind(),
                        expected,
                    });
                }
                (Some(_), None) => {}
            }
        }
        for (slot, &var) in def.scalars() {
            match snapshot.var(var) {
                None if snapshot.mint.has_var(var) => {}
                None => return Some(PoseFault::Unminted { var }),
                Some(held) if held.kind().dimension() != Some(slot.dimension()) => {
                    return Some(PoseFault::ScalarKind {
                        slot,
                        found: held.kind(),
                    });
                }
                Some(_) => {}
            }
        }
        if let PoseDef::Flip {
            pose:
                crate::pose::RoleRead {
                    read: pose,
                    role: None,
                },
        } = def
            && snapshot
                .var(*pose)
                .and_then(|held| held.def().pose())
                .is_some_and(|d| matches!(d, PoseDef::Flip { .. }))
        {
            return Some(PoseFault::DoubleFlip);
        }
        if let PoseDef::Carried { copy, .. } = def
            && snapshot.var(*copy).is_some()
            && !matches!(
                snapshot
                    .operation_of(*copy)
                    .and_then(|at| snapshot.node(at)),
                Some(node) if node.makes_a_copy()
            )
        {
            return Some(PoseFault::NotACopy { var: *copy });
        }
        // A move, a flip, a carried pose or a cut is of the kind its reads
        // make.
        let of = |read: crate::VarId| snapshot.var(read).map(crate::Var::kind);
        match def.kind_over(|&read| of(read)) {
            Some(defined) if defined != kind => {
                return Some(PoseFault::Kind {
                    stored: kind,
                    defined,
                });
            }
            Some(_) => {}
            None => {
                if let PoseDef::Cut { pose, by } = def
                    && let (Some(pose), Some(by)) = (
                        crate::mate::side_kind(snapshot, *pose),
                        crate::mate::side_kind(snapshot, *by),
                    )
                {
                    return Some(PoseFault::NoCut { pose, by });
                }
            }
        }
        // A definition reaching itself through the poses it reads.
        let mut stack: Vec<crate::VarId> = def.reads().into_iter().map(|(_, &r, _, _)| r).collect();
        let mut seen = std::collections::BTreeSet::new();
        while let Some(at) = stack.pop() {
            if at == id {
                return Some(PoseFault::Cycle);
            }
            if !seen.insert(at) {
                continue;
            }
            if let Some(next) = snapshot.var(at).and_then(|held| held.def().pose()) {
                stack.extend(next.reads().into_iter().map(|(_, &r, _, _)| r));
            }
        }
        None
    };
    snapshot.vars.iter().find_map(|(&id, var)| {
        let def = var.def().pose()?;
        let fault = fault_of(id, def, var.kind())?;
        Some(SnapshotError::PoseShape {
            var: snapshot.spoken_var(id),
            fault,
        })
    })
}

/// The first line of a profile, in id order, no door could have written,
/// then the first revolve whose line is not in its profile's coordinates
/// ([`Walk::Line`]). A line along a piece whose step was dropped since
/// loads, and refuses at evaluation.
fn first_line_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    let shape = snapshot.vars.iter().find_map(|(&id, var)| {
        Some(SnapshotError::LineShape {
            var: snapshot.spoken_var(id),
            fault: snapshot.line_shape_fault(var.def().pose2()?)?,
        })
    });
    shape.or_else(|| {
        let (id, _, fault) = snapshot.first_line_fault()?;
        Some(SnapshotError::AxisLine {
            node: snapshot.spoken(id),
            fault,
        })
    })
}

/// The first selection, in id order, no door could have written
/// ([`Walk::Selection`]).
fn first_selection_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    // Each selection's seats, gathered in one pass over every seat: a
    // seat reads the selections it reaches, directly or through a pose
    // (`edit::seat_selections`), so asking per selection would scan every
    // seat once for each.
    let mut seats: std::collections::BTreeMap<VarId, Vec<crate::OperandSlot>> =
        std::collections::BTreeMap::new();
    for node in snapshot.nodes.values() {
        for (slot, read) in node.operand_rows() {
            for selection in crate::edit::seat_selections(snapshot, read) {
                seats.entry(selection).or_default().push(slot);
            }
        }
    }
    snapshot.vars.iter().find_map(|(&id, var)| {
        selection_fault(
            snapshot,
            id,
            var,
            seats.get(&id).map_or(&[][..], Vec::as_slice),
        )
    })
}

/// **What the selection `id`, read at `seats`, holds that no door
/// writes** ([`first_selection_fault`]).
fn selection_fault(
    snapshot: &ProfileDoc,
    id: VarId,
    var: &crate::Var,
    seats: &[crate::OperandSlot],
) -> Option<SnapshotError> {
    let select = var.def().select()?;
    let spoken = || snapshot.spoken_var(id);
    if let Some(fault) = crate::var::Select::fault(var.kind(), &select.names) {
        return Some(SnapshotError::SelectionShape {
            var: spoken(),
            fault,
        });
    }
    // Each seat reading it, directly or through a pose, holds its
    // body read to the edit door's rule beyond kind
    // (`edit::selection_body_fault`).
    // A pose read at a seat, named or written in place, reads the
    // selections it reaches there (`edit::seat_selections`): a mate
    // side's plane is its face's.
    if let Some(fault) = seats.iter().find_map(|&slot| {
        crate::edit::selection_body_fault(snapshot, crate::SlotId::Operand(slot), &select.body)
    }) {
        return Some(SnapshotError::SelectionShape {
            var: spoken(),
            fault,
        });
    }
    if let Some((k, found)) = select.body.at.iter().enumerate().find_map(|(k, &index)| {
        let found = snapshot.var(index)?.kind();
        (found != crate::VarKind::Count).then_some((k, found))
    }) {
        return Some(SnapshotError::SelectionBody {
            var: spoken(),
            fault: SelectionBodyFault::Index {
                k,
                index: Box::new(snapshot.spoken_var(select.body.at[k])),
                found,
            },
        });
    }
    let read = select.body.read;
    let body = match snapshot.var(read) {
        None if snapshot.mint.has_var(read) => return None,
        None => SelectionBodyFault::Unminted { body: read },
        Some(held) => {
            // Every seat reading the selection admits its body
            // (the edit door's rule, `edit::selection_body_kind`):
            // a `Bodies` only where mate sides alone read it, and
            // a family for a member read. The body read observes;
            // each seat reading the selection is asked of the copy
            // in the operand walk.
            let narrow = crate::SlotKind::Is(crate::VarKind::Body);
            let instance = matches!(
                snapshot.operation_of(read).and_then(|at| snapshot.node(at)),
                Some(crate::Node::InstantiatePart { .. })
            );
            let expected = if select.body.is_indexed() {
                crate::SlotKind::Is(crate::VarKind::Bodies)
            } else if !instance
                && seats.iter().any(|&slot| {
                    crate::edit::selection_body_kind(crate::SlotId::Operand(slot)) == narrow
                })
            {
                narrow
            } else {
                crate::SlotKind::Placeable
            };
            match snapshot.read_fault(read, held, expected, crate::doc::Reader::Observes)? {
                crate::doc::ReadFault::Kind { found } => SelectionBodyFault::Kind {
                    body: Box::new(snapshot.spoken_var(read)),
                    found,
                },
            }
        }
    };
    Some(SnapshotError::SelectionBody {
        var: spoken(),
        fault: body,
    })
}

/// The first fault of the variable table itself, in the order the
/// variable is built: its kind against its definition, its id against
/// the mint log, then the names — each on a live variable, none held
/// twice. The names are walked by id, so the pair a twice-held name
/// reports is the two lowest ids holding it.
fn first_var_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    // The mint log first, since `has_var` below asks it: its ordinals
    // count up from one, the only log a mint writes. The structural walk asks
    // it again for a snapshot checked alone (`validate_snapshot`).
    if let Some(entry) = snapshot.mint.out_of_order() {
        return Some(SnapshotError::MintLogOrder { entry });
    }
    for (&id, var) in snapshot.vars.iter() {
        if let Some(def) = var.def().kind().filter(|_| !var.kind_holds()) {
            return Some(SnapshotError::VarKind {
                var: snapshot.spoken_var(id),
                kind: var.kind(),
                def,
            });
        }
        // The world's space is every document's from its creation, as
        // the world is: no edit mints it.
        if id != crate::VarId::WORLD && !snapshot.mint.has_var(id) {
            return Some(SnapshotError::VarNotMinted {
                var: snapshot.spoken_var(id),
            });
        }
    }
    let mut held: std::collections::BTreeMap<&VarName, VarId> = std::collections::BTreeMap::new();
    for (&id, name) in snapshot.var_names.iter() {
        if !snapshot.vars.contains_key(&id) {
            return Some(SnapshotError::NameOnMissingVar {
                var: id,
                name: name.clone(),
            });
        }
        if let Some(&a) = held.get(name) {
            return Some(SnapshotError::VarNameTwice {
                name: name.clone(),
                a,
                b: id,
            });
        }
        held.insert(name, id);
    }
    let mut characters = std::collections::BTreeSet::new();
    for (&id, var) in snapshot.vars.iter() {
        let known = |id| snapshot.mint.has_char(id);
        if let Some(fault) = var
            .def()
            .text()
            .and_then(|text| text.fault(known, &mut characters))
        {
            return Some(SnapshotError::TextIds {
                var: snapshot.spoken_var(id),
                fault,
            });
        }
    }
    index_seat_fault(snapshot)
}

/// **The first index whose seat in its binder no edit writes** (D10
/// `[repetition]`), as the index doors and [`crate::DocEdit::SetYields`]
/// hold it: a further index comes after a live index that no other
/// comes after, and a binder's yields are live variables, none an index,
/// none listed twice or by two binders.
fn index_seat_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    let mut after: std::collections::BTreeMap<VarId, VarId> = std::collections::BTreeMap::new();
    for (&id, var) in snapshot.vars.iter() {
        let Some(index) = var.def().index() else {
            continue;
        };
        let refused = |other, fault| {
            Some(SnapshotError::IndexSeat {
                var: id,
                other,
                fault,
            })
        };
        match &index.seat {
            crate::IndexSeat::After(before) => {
                if *before == id
                    || !snapshot
                        .vars
                        .get(before)
                        .is_some_and(|v| v.def().index().is_some())
                {
                    return refused(*before, IndexSeatFault::AfterNoIndex);
                }
                if let Some(&taken) = after.get(before) {
                    return refused(taken, IndexSeatFault::AfterTwice);
                }
                after.insert(*before, id);
            }
            // The yields, below, by the rules' one home.
            crate::IndexSeat::Binder { .. } => {}
        }
    }
    // The yield rules (`Doc::yield_faults`): the ones every edit's door
    // asks too.
    snapshot
        .yield_faults()
        .into_iter()
        .next()
        .map(|(binder, rule)| {
            use crate::repetition::YieldRule as R;
            let (other, fault) = match rule {
                R::NotLive(var) => (var, IndexSeatFault::YieldNotLive),
                R::Index(var) => (var, IndexSeatFault::YieldIndex),
                R::Twice(var) | R::Elsewhere { var, .. } => (var, IndexSeatFault::YieldTwice),
                R::Outside(var) => (var, IndexSeatFault::YieldOutside),
                R::Nothing => unreachable!("a binder yielding nothing is no fault at load"),
            };
            SnapshotError::IndexSeat {
                var: binder,
                other,
                fault,
            }
        })
}

/// **Why an index's seat in its binder is refused at load**
/// ([`SnapshotError::IndexSeat`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexSeatFault {
    /// It comes after a variable that is no other live index.
    AfterNoIndex,
    /// It comes after an index another already comes after.
    AfterTwice,
    /// Its binder yields a variable that is not live.
    YieldNotLive,
    /// Its binder yields an index.
    YieldIndex,
    /// A variable is yielded twice, by one binder or by two.
    YieldTwice,
    /// Its binder yields a variable that reads none of its indices.
    YieldOutside,
}

/// The first defined variable, in declaration order, whose definition
/// reads what no door could have written ([`Walk::DefinitionRead`]).
fn first_definition_read_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    snapshot.vars.iter().find_map(|(&id, var)| {
        if let Some(body) = var.def().source() {
            return source_read_fault(snapshot, id, body);
        }
        let def = var.def();
        let table = def
            .size()
            .and_then(|size| snapshot.read_as(size.table(), VarKind::ThreadTable));
        let var = snapshot.spoken_var(id);
        table
            .into_iter()
            .chain(
                def.exprs()
                    .into_iter()
                    .flat_map(|expr| snapshot.var_read_faults(expr)),
            )
            .find_map(|fault| match fault {
                VarReadFault::Unminted { var: read } => {
                    Some(SnapshotError::DefinitionReadsUnmintedVar {
                        var: var.clone(),
                        read,
                    })
                }
                VarReadFault::Kind {
                    var: read,
                    declared,
                    referenced,
                } => Some(SnapshotError::DefinitionVarKind {
                    var: var.clone(),
                    read: snapshot.spoken_var(read),
                    declared,
                    referenced,
                }),
                // Answered above, and a deleted variable's reader is
                // legal (VR7).
                VarReadFault::Dead { .. } => None,
            })
    })
}

/// **What a source's read holds that no door writes**: an id the mint
/// log never held, or a live read of a kind no source reads, by the
/// predicate the edit door asks ([`crate::Doc::read_fault`]). A read of
/// a deleted variable is its stranded reader (VR7). The load asks it of
/// every source, the edit door of every source a redefined source
/// reaches (`edit::check_source_readers`).
pub(crate) fn source_read_fault<P: crate::program::ProfilePayload>(
    snapshot: &crate::Doc<P>,
    id: VarId,
    body: &crate::BodyRead<VarId>,
) -> Option<SnapshotError> {
    let var = || snapshot.spoken_var(id);
    if let Some(&read) = core::iter::once(&body.read)
        .chain(&body.at)
        .find(|&&read| !snapshot.has_minted_var(read))
    {
        return Some(SnapshotError::DefinitionReadsUnmintedVar { var: var(), read });
    }
    let held = snapshot.var(body.read)?;
    let expected = crate::SlotKind::Is(match body.is_indexed() {
        true => crate::VarKind::Bodies,
        false => crate::VarKind::Body,
    });
    // A source reading a family whole is that family to its readers.
    let family = !body.is_indexed() && snapshot.family_through_sources(body.read);
    if !family
        && let Some(crate::doc::ReadFault::Kind { found }) =
            snapshot.read_fault(body.read, held, expected, crate::doc::Reader::Constructs)
    {
        return Some(SnapshotError::SourceReadKind { var: var(), found });
    }
    let rank = snapshot.member_rank_fault(body.read, body.at.len())?;
    Some(SnapshotError::SourceReadRank {
        var: var(),
        found: body.at.len(),
        rank,
    })
}

/// The first variable, in declaration order, whose definition reads it
/// back, or whose expansion outgrows the bound
/// ([`Walk::DefinitionCycle`]): the search the edit door asks
/// ([`crate::Doc::expansion_fault`]).
fn first_definition_cycle(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    Some(match snapshot.expansion_fault()? {
        ExpansionFault::Cycle { var, through } => SnapshotError::DefinitionCycle {
            var: snapshot.spoken_var(var),
            through: through
                .into_iter()
                .map(|v| snapshot.spoken_var(v))
                .collect(),
        },
        ExpansionFault::TooLarge { var, nodes } => SnapshotError::DefinitionTooLarge {
            var: snapshot.spoken_var(var),
            nodes,
        },
    })
}

/// The first slot expression with a reader this door refuses, by the
/// ONE predicate the edit doors ask ([`crate::Doc::var_read_faults`]).
///
/// Runs after the dimension walk, so a slot broken both ways is
/// diagnosed at its own address first. A reader that does not RESOLVE
/// — its variable deleted — is not the same class as one the table
/// refuses: it is legal at rest and refuses at evaluation (VR7), while
/// an unminted id and a kind the variable does not have are facts about
/// the document itself.
fn first_slot_read_fault(snapshot: &ProfileDoc) -> Option<(RecipeNodeId, SlotId, VarReadFault)> {
    snapshot.nodes.iter().find_map(|(&id, node)| {
        node.slot_reads(snapshot)
            .into_iter()
            .find_map(|(slot, var, dim)| {
                Some((id, slot, refused_read(snapshot, &Expr::var(var, dim))?))
            })
    })
}

/// **The first operand read this door refuses**, in document order and
/// within a node in field order: a read of a variable the mint log
/// does not hold, or a live read [`crate::Doc::read_fault`] — the edit
/// doors' rule, stated once — refuses: a kind its seat does not admit,
/// or a world placement's copy. A placer's read
/// keeping its output's shape is [`Walk::OutputSignature`]'s.
fn first_operand_read_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    snapshot.nodes.iter().find_map(|(&id, node)| {
        // A read through a role reads the kind the role yields.
        if let Some((slot, found)) = node.seat_role_fault() {
            let var = node
                .operand_rows()
                .into_iter()
                .find_map(|(at, var)| (at == slot).then_some(var))?;
            return Some(SnapshotError::SlotVarKind {
                node: snapshot.spoken(id),
                slot: SlotId::Operand(slot),
                var: Box::new(snapshot.spoken_var(var)),
                found,
                expected: slot.kind(),
            });
        }
        node.operand_rows().into_iter().find_map(|(slot, var)| {
            if !snapshot.has_minted_var(var) {
                return Some(SnapshotError::OperandUnminted {
                    node: snapshot.spoken(id),
                    slot,
                    var: snapshot.spoken_var(var),
                });
            }
            // A minted read no live operation defines is a strand the
            // file keeps (DM7), the reader's refusal at evaluation.
            let held = snapshot.var(var)?;
            // A placement's mate reads its own copy, one member of a
            // family its binder yields (D10 `[repetition]`).
            if snapshot.yielding(var).is_some() && snapshot.outputs(id).contains(&var) {
                return None;
            }
            if slot == crate::OperandSlot::Source
                && matches!(node, crate::Node::Place { .. })
                && held.def().source().is_none()
            {
                return Some(SnapshotError::PlacementReadsNoSource {
                    node: snapshot.spoken(id),
                    read: snapshot.spoken_var(var),
                });
            }
            Some(
                match snapshot.read_fault(
                    var,
                    held,
                    node.seat_kind(slot),
                    crate::doc::Reader::of(node.seat_kind(slot)),
                )? {
                    crate::doc::ReadFault::Kind { found } => SnapshotError::SlotVarKind {
                        node: snapshot.spoken(id),
                        slot: SlotId::Operand(slot),
                        var: Box::new(snapshot.spoken_var(var)),
                        found,
                        expected: node.seat_kind(slot),
                    },
                },
            )
        })
    })
}

/// The first PAYLOAD expression with a reader this door refuses, as
/// `(node, fault)`, by the same predicate.
///
/// The expression no slot addresses ([`crate::node::payload_expr`]): a
/// [`crate::Node::Assertion`]'s value. The address reported is the
/// NODE, because that is the address the expression has. Runs after the
/// slot read walk, so a document broken in a slot AND in a payload is
/// diagnosed at the slot, which is the address that carries more.
fn first_payload_read_fault(snapshot: &ProfileDoc) -> Option<(RecipeNodeId, VarReadFault)> {
    snapshot.nodes.iter().find_map(|(&id, node)| {
        let (var, dim) = node.payload_read(snapshot)?;
        Some((id, refused_read(snapshot, &Expr::var(var, dim))?))
    })
}

/// The first variable, in declaration order, that has no name and that
/// nothing reads, then the first with no name and more than one reader,
/// then the first table of threads or thread's size with no name
/// ([`Walk::UnnamedReader`]).
fn first_unnamed_reader_fault(snapshot: &ProfileDoc) -> Option<SnapshotError> {
    if let Some(&var) = snapshot.unread_anonymous_vars().first() {
        return Some(SnapshotError::AnonymousVarUnread {
            var: snapshot.spoken_var(var),
        });
    }
    if let Some(&var) = snapshot.shared_unnamed_vars().first() {
        return Some(SnapshotError::SharedVarNeedsName {
            var: snapshot.spoken_var(var),
        });
    }
    let threads = |var: &Var| matches!(var.kind(), VarKind::ThreadTable | VarKind::ThreadSize);
    let (var, _) = snapshot
        .vars()
        .iter()
        .find(|&(&id, var)| threads(var) && snapshot.var_name(id).is_none())?;
    Some(SnapshotError::ThreadsUnnamed {
        var: snapshot.spoken_var(*var),
    })
}

/// The first non-finite float in ε, the document params, the profile
/// nodes or the appearance records, reported as a [`NonFiniteSite`],
/// or `None`.
///
/// NOT every float the format writes: literal placement frames and mate
/// alignments are checked by [`validate_snapshot`] and reported under
/// [`SnapshotError`], because they are structural state rather than a
/// value the writer is asked to round-trip.
fn first_non_finite(snapshot: &ProfileDoc) -> Option<NonFiniteSite> {
    if !snapshot.epsilon.is_finite() {
        return Some(NonFiniteSite::Epsilon);
    }
    for (id, p) in free_vars(snapshot) {
        let var = snapshot
            .var_name(id)
            .map_or(VarRef::Id(id), |name| VarRef::Name(name.clone()));
        if let Some(site) = param_site(var, p) {
            return Some(site);
        }
    }
    // A PROFILE is no longer walked here, and the two sites it used to
    // reach are gone with it: its payload carried twelve raw
    // sketch-plane floats, and now carries a frame NODE reference. Its
    // remaining content is `Expr`s, which the expression construction
    // door already refuses non-finite, and the frame's own components
    // are `Expr`s under the same door. There is no float left for this
    // walk to find.
    for (at, rec) in &snapshot.appearance {
        if let Some((key, path)) = record_non_finite(rec) {
            return Some(NonFiniteSite::Metadata {
                name: snapshot.spoken_name(&at.name),
                key,
                path,
            });
        }
    }
    None
}

/// The parameter's non-finite float as THIS door names it: the one
/// predicate `FreeVar::first_non_finite` decides, rendered as the
/// site vocabulary a document author reads. The distribution's offsets
/// belong to this walk rather than to a second spelling of the same
/// defect — the shape invariants are `first_distribution_fault`'s.
fn param_site(var: VarRef, p: &FreeVar) -> Option<NonFiniteSite> {
    Some(NonFiniteSite::DocParam {
        var,
        field: p.first_non_finite()?,
    })
}

/// The first document parameter whose distribution breaks an E2
/// invariant other than finiteness (`sigma > 0`; bounds containing the
/// nominal), by the SAME [`crate::Distribution::check`] the edit door
/// runs —
/// so a hand-written file with `sigma: -1` refuses at LOAD with the
/// diagnostics SAVE refuses with, and never loads best-effort.
///
/// Runs after the float walk, so a non-finite offset is reported as a
/// non-finite float rather than as a shape fault.
fn first_distribution_fault(snapshot: &ProfileDoc) -> Option<(SpokenVar, DistributionFault)> {
    free_vars(snapshot).find_map(|(id, p)| match p.distribution()?.check() {
        Ok(()) => None,
        Err(fault) => Some((snapshot.spoken_var(id), fault)),
    })
}

fn record_non_finite(rec: &AppearanceRecord) -> Option<(String, String)> {
    rec.metadata
        .iter()
        .find_map(|(key, value)| value.first_non_finite().map(|path| (key.clone(), path)))
}

/// **How a file's variable table disagrees with an operation's output
/// signature** ([`SnapshotError::OutputSignature`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputFault {
    /// An output row names a node that is not live.
    NodeAbsent {
        /// The row.
        var: SpokenVar,
    },
    /// An output row names a port past the end of the signature.
    PortOutside {
        /// The row.
        var: SpokenVar,
        /// The port it names.
        port: u8,
        /// How many ports the signature has.
        ports: usize,
    },
    /// An output row's kind is not its port's.
    Kind {
        /// The row.
        var: SpokenVar,
        /// The port's name.
        port: &'static str,
        /// The kind stored.
        stored: VarKind,
        /// The kind the signature gives the port.
        signature: VarKind,
    },
    /// Two rows name one port.
    Twice {
        /// The port's name.
        port: &'static str,
        /// The lower id.
        first: SpokenVar,
        /// The higher id.
        second: SpokenVar,
    },
    /// A live node's port has no row.
    Missing {
        /// The port's name.
        port: &'static str,
    },
}

/// **Why a saved loft's section ids are not ones its doors minted**
/// ([`SnapshotError::SectionIds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionIdBreak {
    /// A section carries no id: a file written before a loft's
    /// sections were minted (`names/README.md`, N1) — a format break,
    /// not a fault of the document's history.
    Unminted {
        /// The section, in skin order (the first is `0`).
        section: usize,
    },
    /// An id the mint log does not hold as a section's.
    NotMinted {
        /// The id.
        section: crate::node::SectionId,
    },
    /// One id stands for two sections anywhere in the document.
    Repeated {
        /// The id.
        section: crate::node::SectionId,
    },
}

/// **Why the ids of a saved loft's struts are not ones its doors
/// minted** ([`SnapshotError::StrutIds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrutIdBreak {
    /// A strut carries no id, which no door writes.
    Unminted {
        /// The strut's place in the match's list.
        strut: usize,
    },
    /// An id the mint log does not hold as a strut's.
    NotMinted {
        /// The id.
        strut: crate::node::StrutId,
    },
    /// One id stands for two struts anywhere in the document.
    Repeated {
        /// The id.
        strut: crate::node::StrutId,
    },
}

/// **Why the id of a saved import's file is not one its doors minted**
/// ([`SnapshotError::ImportFileId`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileIdBreak {
    /// It carries none, which no door writes.
    Unminted,
    /// An id the mint log does not hold as a file's.
    NotMinted {
        /// The id.
        file: crate::FileId,
    },
    /// One id stands for the files of two imports of the document.
    Repeated {
        /// The id.
        file: crate::FileId,
    },
}

/// **Why a selection's body read is one no door writes**
/// ([`SnapshotError::SelectionBody`]).
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionBodyFault {
    /// The mint log never minted it.
    Unminted {
        /// The body read.
        body: VarId,
    },
    /// A live variable of another kind than `Body`.
    Kind {
        /// The body read.
        body: Box<SpokenVar>,
        /// Its kind.
        found: crate::VarKind,
    },
    /// An index of a member read (`xs[i]`) that is no `Count`.
    Index {
        /// The index's place, outermost first.
        k: usize,
        /// The index variable.
        index: Box<SpokenVar>,
        /// Its kind.
        found: crate::VarKind,
    },
}

/// A structural invariant violation in a parsed snapshot (load door).
///
/// Every node and name it holds is spoken from the document being
/// judged, when the refusal is raised ([`crate::Doc::spoken`],
/// [`crate::Doc::spoken_name`]): the save door's document, or the load
/// door's parsed one, whose labels `Label`'s `Deserialize` has already
/// admitted. An id that document does not hold reads as
/// [`SpokenNode::absent`]; a machine channel reads the id off
/// [`SpokenNode::id`].
///
/// Its four document-parameter-reference arms are named under the
/// convention stated once on [`crate::EditError`], whose own four are
/// the same four names.
#[derive(Debug, Clone, PartialEq)]
pub enum SnapshotError {
    /// A node id the mint log does not hold as a node's appears in
    /// the document — one the document never minted.
    NodeNotMinted {
        /// The offending id.
        id: SpokenNode,
    },
    /// A profile's step ids are not the ones its edit doors would have
    /// minted (`names/README.md`, "N1, the profile pieces"): not one
    /// per authored step, not in the mint log, or one id standing for
    /// two steps anywhere in the document.
    StepIds {
        /// The profile node.
        node: SpokenNode,
        /// What is wrong.
        fault: crate::program::StepIdFault,
    },
    /// A loft's section ids are not the ones its edit doors would have
    /// minted (`names/README.md`, N1): a section with none (a file from
    /// before sections were minted), an id not in the mint log as a
    /// section's, or one id standing for two sections anywhere in the
    /// document.
    SectionIds {
        /// The loft.
        node: SpokenNode,
        /// What is wrong.
        fault: SectionIdBreak,
    },
    /// The ids of a loft's struts are not the ones its edit doors would
    /// have minted, as [`SnapshotError::SectionIds`] says it of its
    /// sections'.
    StrutIds {
        /// The loft.
        node: SpokenNode,
        /// What is wrong.
        fault: StrutIdBreak,
    },
    /// The id of an import's file is not one its edit doors would have
    /// minted, as [`SnapshotError::SectionIds`] says it of a loft's
    /// sections'.
    ImportFileId {
        /// The import.
        node: SpokenNode,
        /// What is wrong.
        fault: FileIdBreak,
    },
    /// The mint's log does not count up from one: an entry's ordinal
    /// is not its place in the log (a repeat, a step down or a gap) —
    /// a log no mint wrote.
    MintLogOrder {
        /// The first entry whose ordinal is not its place in the log.
        entry: crate::mint::Minted,
    },
    /// A name the document holds carries a read
    /// ([`crate::names::RoleSeg::From`]) its mint log does not hold as a
    /// variable's — one the document never minted, such as a union
    /// fold's own sentinel. A deleted variable's read is legal.
    NameReadNotMinted {
        /// The name.
        name: SpokenName,
        /// The read it carries.
        read: VarId,
    },
    /// An appearance entry is read in a variable the document holds
    /// live that is no output holding a body — a scalar, a selection,
    /// a pose output — so no table names what it holds. No edit
    /// writes one (`EditError::AppearanceBodyNotARead`); a deleted
    /// operation's read, the stranded key, is legal.
    AppearanceReadNotABody {
        /// The entry's name.
        name: SpokenName,
        /// The read it is keyed by.
        read: VarId,
    },
    /// A name the document holds spells a profile step its mint log
    /// does not hold — one the document never minted.
    NameStepNotMinted {
        /// The name.
        name: SpokenName,
        /// The step it spells.
        step: crate::node::StepId,
    },
    /// A name the document holds spells an imported file's id its mint log
    /// does not hold — one the document never minted.
    NameFileNotMinted {
        /// The name.
        name: SpokenName,
        /// The file it spells.
        file: crate::FileId,
    },
    /// An operand reads a variable the mint log does not hold — one
    /// the document never minted. A read of a variable minted and since
    /// deleted is legal: it is that output's stranded reader (D10),
    /// refused at evaluation.
    OperandUnminted {
        /// The reading node.
        node: SpokenNode,
        /// The operand.
        slot: crate::OperandSlot,
        /// The read.
        var: SpokenVar,
    },
    /// A placement whose source slot reads no source — the edit doors'
    /// [`crate::EditError::PlacementReadsNoSource`].
    PlacementReadsNoSource {
        /// The placement.
        node: SpokenNode,
        /// What its source slot reads.
        read: SpokenVar,
    },
    /// A source reading a variable of a kind no source reads — the edit
    /// doors' [`crate::EditError::SourceRead`].
    SourceReadKind {
        /// The source.
        var: SpokenVar,
        /// The read's kind.
        found: crate::VarKind,
    },
    /// A source reading a member at other than its family's rank of
    /// indices (`u = grid[0]` of a family of two) — the edit doors'
    /// [`crate::EditError::SourceRead`], as a node seat's member read is
    /// [`SnapshotError::InputList`]'s `IndexRank`.
    SourceReadRank {
        /// The source.
        var: SpokenVar,
        /// The indices it reads at.
        found: usize,
        /// The family's rank.
        rank: usize,
    },
    /// A selection whose names are not in a stored form of its kind —
    /// the edit doors' [`crate::EditError::SelectionShape`].
    SelectionShape {
        /// The selection.
        var: SpokenVar,
        /// Why.
        fault: crate::var::SelectionFault,
    },
    /// A pose definition no door could have written — the edit doors'
    /// [`crate::EditError::PoseShape`], and the reads and scalars the
    /// seat door lowers ([`crate::pose::PoseFault`]).
    PoseShape {
        /// The pose variable.
        var: SpokenVar,
        /// Why.
        fault: crate::pose::PoseFault,
    },
    /// A line of a profile no door could have written
    /// ([`crate::LineFault`]).
    LineShape {
        /// The line's variable.
        var: SpokenVar,
        /// Why.
        fault: crate::LineFault,
    },
    /// A revolve or a screw whose line can be no axis of its section — the edit
    /// doors' [`crate::EditError::AxisLine`].
    AxisLine {
        /// The revolve or the screw.
        node: SpokenNode,
        /// Why.
        fault: crate::LineFault,
    },
    /// A selection whose body read no door could have written.
    SelectionBody {
        /// The selection.
        var: SpokenVar,
        /// Why.
        fault: SelectionBodyFault,
    },
    /// The nodes' reads close a loop ([`crate::Doc::upstream`], and the
    /// spaces read by name, [`crate::Doc::reader_cycle`]): no edit leaves
    /// a document so, since every door that writes a read asks
    /// acyclicity ([`crate::EditError::WouldCycle`],
    /// [`crate::EditError::ReadsItsReader`]).
    ReadCycle {
        /// A node on the loop.
        at: SpokenNode,
    },
    /// A witness attached to a node that bears no sketch. Its own arm
    /// rather than [`SnapshotError::WitnessOnMissingNode`]: the edit
    /// door names the two apart, and the repairs differ — one moves
    /// the witness, the other has no node to move it to.
    WitnessSite {
        /// The offending node id.
        node: SpokenNode,
    },
    /// A witness attached to a node id that names nothing live.
    WitnessOnMissingNode {
        /// The offending node id.
        node: SpokenNode,
    },
    /// A label attached to a node id that names nothing live — the
    /// state `DeleteNode`, which drops the label, never leaves.
    LabelOnMissingNode {
        /// The offending node id.
        node: SpokenNode,
    },
    /// A variable whose stored kind is not its definition's — the
    /// pairing `Var::new` makes and no door can break.
    VarKind {
        /// The variable.
        var: SpokenVar,
        /// The kind stored beside the definition.
        kind: VarKind,
        /// The kind the definition holds.
        def: VarKind,
    },
    /// The variable table disagrees with an operation's output
    /// signature (D10, [`crate::Node::outputs`]): what the insert door
    /// mints and the delete door removes, so only a file can be wrong
    /// about it.
    OutputSignature {
        /// The operation, absent where the row names no live node.
        node: SpokenNode,
        /// How the table disagrees.
        fault: Box<OutputFault>,
    },
    /// A variable id the mint log does not hold as a variable's — one
    /// the document never minted (VR1).
    VarNotMinted {
        /// The variable.
        var: SpokenVar,
    },
    /// A name attached to a variable id that names nothing live.
    NameOnMissingVar {
        /// The id the name is attached to.
        var: VarId,
        /// The name.
        name: VarName,
    },
    /// An index's seat in its binder no edit writes
    /// ([`IndexSeatFault`]); the edit doors' twins are
    /// [`crate::EditError::Index`] and [`crate::EditError::Yields`].
    IndexSeat {
        /// The index.
        var: VarId,
        /// The other variable the fault names.
        other: VarId,
        /// Why.
        fault: IndexSeatFault,
    },
    /// One name held by two variables (VR2: a name is unique within a
    /// document).
    VarNameTwice {
        /// The name.
        name: VarName,
        /// The lower id holding it.
        a: VarId,
        /// The higher id holding it.
        b: VarId,
    },
    /// The identities of a text's characters are not ones that an edit
    /// writes ([`crate::EditError::TextIdsRefused`]): one for each
    /// character, each minted, and none standing twice in the document.
    TextIds {
        /// The text's variable.
        var: SpokenVar,
        /// What is wrong with them.
        fault: crate::TextIdFault,
    },
    /// The product slot reads a variable the mint log never held, or a
    /// variable that is no `Body`: no edit leaves the slot so
    /// ([`crate::EditError::ProductRead`]).
    ProductRead {
        /// The variable the slot reads.
        read: VarId,
        /// Why it is no product.
        fault: crate::edit::ProductReadFault,
    },
    /// A pick whose path names no piece of its copy, by the edit door's
    /// own walk ([`crate::EditError::PickPath`]).
    PickPath {
        /// The pick.
        var: SpokenVar,
        /// The step that names no one piece, `None` where its read is no
        /// copy or its path is empty.
        at: Option<usize>,
    },
    /// The recorded ε is not admissible: not finite, or below
    /// `geom_core::tolerance::EPS_MIN`.
    EpsilonInvalid {
        /// The recorded value.
        value: f64,
        /// The K it was asked at (`geom_core::tolerance::k_admitted`),
        /// captured when refused.
        k: f64,
    },
    /// A placement's constraint whose id the mint log does not hold
    /// as a constraint's, or that a second constraint of the document
    /// holds too: no edit mints either, so the file is corrupt.
    ConstraintNotMinted {
        /// The placement holding it.
        node: SpokenNode,
        /// The id.
        constraint: crate::node::ConstraintId,
    },
    /// A constraint the edit door would refuse on what the recipe
    /// decides of it ([`crate::mate::solve::admit_mate`]): its `on` reads
    /// no copy, its world read is no pose, or its two poses are of two
    /// kinds. A file holding one is corrupt.
    MateRefused {
        /// The placement holding it.
        node: SpokenNode,
        /// The offending constraint.
        constraint: crate::node::ConstraintId,
        /// The admission's refusal.
        fault: Box<crate::MateFault>,
    },
    /// A node reading a variable id this document never minted. A
    /// deleted variable's reader is legal (its id is in the mint log);
    /// an id the log never held names nothing that ever existed.
    ReaderOfUnmintedVar {
        /// The offending node.
        node: SpokenNode,
        /// The id it reads.
        var: VarId,
    },
    /// A node's slot reads a live variable of a kind it does not
    /// admit: a SLOT expression reads one at another dimension than its
    /// kind, or an operand reads one its field does not take. The edit
    /// doors refuse both through the same predicates
    /// (`Doc::var_read_faults`, [`crate::SlotKind::admits`]), so a file
    /// carrying one is data the edit doors could not have produced.
    SlotVarKind {
        /// The offending node.
        node: SpokenNode,
        /// The slot that reads it.
        slot: SlotId,
        /// The variable it reads, boxed so the refusal stays a small
        /// `Err`.
        var: Box<SpokenVar>,
        /// The kind of the variable read.
        found: VarKind,
        /// What the read there takes: at an operand, the slot's kind;
        /// at an expression, the kind of the dimension its leaf reads
        /// the variable at — the slot's own at the formula's root, and
        /// the leaf's inside a function (`sin(w)` at a length slot
        /// reads `w` as an angle).
        expected: crate::SlotKind,
    },
    /// A node whose PAYLOAD expression — an assertion's value, the one
    /// expression no slot addresses
    /// ([`crate::node::payload_expr`]) — reads a live variable at
    /// another dimension than its kind. The address is the NODE: there
    /// is no slot to name.
    PayloadVarKind {
        /// The offending node.
        node: SpokenNode,
        /// The variable its payload reads.
        var: SpokenVar,
        /// The dimension the variable's kind reads at.
        declared: VarKind,
        /// The dimension the expression reads it at.
        referenced: crate::VarKind,
    },
    /// A variable with no name that nothing reads (VR7: an anonymous
    /// variable goes with its reader).
    AnonymousVarUnread {
        /// The variable.
        var: SpokenVar,
    },
    /// A variable with no name that more than one reader reads (VR2:
    /// an unnamed variable has exactly one reader). A file written
    /// before the doors refused a share holds one.
    SharedVarNeedsName {
        /// The variable.
        var: SpokenVar,
    },
    /// A table of threads or a thread's size with no name, which the edit
    /// door refuses to write ([`crate::EditError::ThreadsUnnamed`]).
    ThreadsUnnamed {
        /// The variable.
        var: SpokenVar,
    },
    /// A definition reading a variable id this document never minted.
    DefinitionReadsUnmintedVar {
        /// The defined variable.
        var: SpokenVar,
        /// The id it reads.
        read: VarId,
    },
    /// A definition reading a live variable as another kind than its own,
    /// which the edit doors refuse through the same predicate.
    DefinitionVarKind {
        /// The defined variable.
        var: SpokenVar,
        /// The variable it reads.
        read: SpokenVar,
        /// The read variable's kind.
        declared: VarKind,
        /// The kind that the definition reads it as.
        referenced: crate::VarKind,
    },
    /// A definition reading its own variable back (VR3), directly or
    /// through other definitions.
    DefinitionCycle {
        /// The variable defined.
        var: SpokenVar,
        /// The cycle, from `var` on: each variable's definition reads
        /// the next, and the last one's reads `var`.
        through: Vec<SpokenVar>,
    },
    /// A variable whose expansion through the definitions it reads
    /// outgrows [`crate::edit::DEFINITION_NODE_BOUND`].
    DefinitionTooLarge {
        /// The variable.
        var: SpokenVar,
        /// Its expansion's node count, saturating at one past the
        /// bound.
        nodes: usize,
    },
    /// A node whose structural content is invalid (DM5): inputs that
    /// are not pairwise distinct, a LIST input holding fewer than two
    /// entries, or a name designation outside the canonical form its
    /// construction door establishes — a shell's repeated `open` entry,
    /// a blend's unsorted or repeating `selection`. Both edit doors
    /// refuse them, so a file carrying one is corrupt — refused,
    /// never repaired.
    InputList {
        /// The offending node.
        node: SpokenNode,
        /// What is wrong with it.
        fault: crate::node::ListFault,
    },
    /// A loft written as no loft can be (`Node::Loft`), as
    /// [`crate::LoftFault`] lists it. The edit doors refuse the same
    /// (`EditError::LoftShape`), by the same
    /// `edit::loft_structure_fault`, so a file carrying one is corrupt.
    /// The shape facts a value moves are evaluation's.
    LoftShape {
        /// The offending loft.
        node: SpokenNode,
        /// What is wrong with it.
        fault: crate::LoftFault,
    },
    /// An assertion whose bound is dimensioned differently from the
    /// value it bounds (E10) — the assertion compares two different
    /// quantities.
    AssertionBound {
        /// The offending assertion.
        node: SpokenNode,
        /// The value's dimension.
        measured: crate::expr::Dimension,
        /// The bound's dimension.
        bound: crate::expr::Dimension,
    },
    /// A construction whose slot reads an observed variable (D10): a
    /// measure's output, or a definition reading one. Only an assertion
    /// reads one, and the edit door refuses the rest
    /// (`EditError::ConstructionReadsObserved`).
    ObservedRead {
        /// The reading node.
        node: SpokenNode,
        /// Its slot.
        slot: crate::node::SlotId,
        /// The variable the slot reads.
        var: crate::SpokenVar,
    },
    /// An appearance metadata value violating the D7 producer
    /// convention (map with an integer `"v"`).
    MetadataUnversioned {
        /// The attributed name.
        name: SpokenName,
        /// The metadata key.
        key: String,
        /// The typed shape refusal.
        error: MetaVersionError,
    },
}

impl SnapshotError {}

/// **A placement frame's refusal at load**: the frame's subject at its
// The document layer's prose for a corrupt snapshot: each arm states
// WHAT is wrong and WHERE, and forwards the payload's own `Display`
// wherever the payload has one (`MetaVersionError`) — a site that re-states a payload it holds
// invents a second vocabulary for a refusal that already has one. A
// node or a name renders through its spoken `Display` (`SpokenNode`,
// `SpokenName`), never a hand-rolled respelling.
impl crate::Say for SnapshotError {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NodeNotMinted { id } => say!(
                f,
                by.mention(id),
                " is not in the document's mint log — the document never minted it"
            ),
            Self::StepIds { node, fault } => {
                say!(f, by.mention(node), "'s step ids: ", Said(fault, by))
            }
            Self::SectionIds { node, fault } => match fault {
                SectionIdBreak::Unminted { section } => say!(
                    f,
                    by.mention(node),
                    format_args!(
                        "'s section {} carries no section id: the file was written \
                     before a loft's sections were minted, a format this build no longer \
                     reads. {}",
                        geom_core::ordinal(*section),
                        crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                    )
                ),
                SectionIdBreak::NotMinted { section } => say!(
                    f,
                    by.mention(node),
                    " spells ",
                    crate::ByTag::Section(*section),
                    format_args!(
                        ", which the document's mint log does not hold as a section's — the \
                         document never minted it. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
                SectionIdBreak::Repeated { section } => say!(
                    f,
                    by.mention(node),
                    " holds ",
                    crate::ByTag::Section(*section),
                    format_args!(
                        " as a second section in the document, which no mint writes. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
            },
            Self::StrutIds { node, fault } => match fault {
                StrutIdBreak::Unminted { strut } => say!(
                    f,
                    by.mention(node),
                    format_args!(
                        "'s strut {} carries no id, and every door that writes one mints it. {}",
                        geom_core::ordinal(*strut),
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
                StrutIdBreak::NotMinted { strut } => say!(
                    f,
                    by.mention(node),
                    " spells ",
                    crate::ByTag::Strut(*strut),
                    format_args!(
                        ", which the document's mint log does not hold as a strut's — the \
                         document never minted it. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
                StrutIdBreak::Repeated { strut } => say!(
                    f,
                    by.mention(node),
                    " holds ",
                    crate::ByTag::Strut(*strut),
                    format_args!(
                        " as a second strut in the document, which no mint writes. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
            },
            Self::ImportFileId { node, fault } => match fault {
                FileIdBreak::Unminted => say!(
                    f,
                    by.mention(node),
                    format_args!(
                        "'s file carries no id, and every door that writes one mints it. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
                FileIdBreak::NotMinted { file } => say!(
                    f,
                    by.mention(node),
                    " holds ",
                    crate::ByTag::File(*file),
                    format_args!(
                        ", which the document's mint log does not hold as a file's — the \
                         document never minted it. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
                FileIdBreak::Repeated { file } => say!(
                    f,
                    by.mention(node),
                    " holds ",
                    crate::ByTag::File(*file),
                    format_args!(
                        " as a second import's file in the document, which no mint writes. {}",
                        geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                    )
                ),
            },
            Self::MintLogOrder { entry } => write!(
                f,
                "the mint's log does not count up from one at {entry} — its ordinal is not its \
                 place in the log (a repeat, a step down or a gap), which no mint writes. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            Self::NameReadNotMinted { name, read } => say!(
                f,
                Said(&name, by),
                " carries the read ",
                by.said_var(*read),
                ", which the document's mint log does not hold as a variable's — the document \
                 never minted it"
            ),
            Self::AppearanceReadNotABody { name, read } => say!(
                f,
                "an appearance entry on ",
                Said(&name, by),
                " is read in ",
                by.said_var(*read),
                format_args!(
                    ", which the document holds as no output holding a body, so no table names \
                     what it holds. {}",
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                )
            ),
            Self::NameStepNotMinted { name, step } => say!(
                f,
                Said(&name, by),
                " spells ",
                crate::ByTag::Step(*step),
                ", which the document's mint log does not hold — the document never minted it"
            ),
            Self::NameFileNotMinted { name, file } => say!(
                f,
                Said(&name, by),
                " spells ",
                crate::ByTag::File(*file),
                ", which the document's mint log does not hold — the document never minted it"
            ),
            // A document written before operands were reads holds a
            // node id in every operand, which the log holds as a node.
            Self::OperandUnminted { node, slot, var } => say!(
                f,
                by.mention(node),
                format_args!("'s {slot} {} ", slot.agree("reads", "read")),
                by.var(var),
                format_args!(
                    ", which the document's mint log does not hold as a \
                 variable — the document never minted it, or was written before an operand \
                 was a read. {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::PlacementReadsNoSource { node, read } => say!(
                f,
                by.mention(node),
                " reads ",
                by.var(read),
                format_args!(
                    " as its source directly, and a placement reads its body \
                 through a source. {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::SourceReadKind { var, found } => say!(
                f,
                by.var(var),
                format_args!(
                    " is a source reading {} {found}, and a source reads one body",
                    crate::sentence::article(&found.to_string())
                )
            ),
            Self::SourceReadRank { var, found, rank } => say!(
                f,
                by.var(var),
                format_args!(
                    " is a source reading a member by {found} {}, where its family has {rank}, \
                 and a member is read at its family's rank",
                    if *found == 1 { "index" } else { "indices" }
                )
            ),
            Self::SelectionShape { var, fault } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(" is not a selection a door writes: {fault}")
                )
            }
            Self::PoseShape { var, fault } => say!(
                f,
                by.var(var),
                " is not a pose a door writes: ",
                Said(fault, by),
                format_args!(
                    ". {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::LineShape { var, fault } => say!(
                f,
                by.var(var),
                " is not a line of a profile a door writes: ",
                Said(fault, by),
                format_args!(
                    ". {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::AxisLine { node, fault } => say!(
                f,
                by.mention(node),
                " cannot turn about its line: ",
                Said(fault, by),
                format_args!(
                    ". {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::SelectionBody { var, fault } => match fault {
                SelectionBodyFault::Unminted { body } => say!(
                    f,
                    by.var(var),
                    " selects in ",
                    by.said_var(*body),
                    format_args!(
                        ", which the document's mint log does not hold as a variable. {}",
                        crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                    )
                ),
                SelectionBodyFault::Kind { body, found } => {
                    say!(
                        f,
                        by.var(var),
                        sentence!(
                            " selects in ",
                            by.var(body),
                            format_args!(
                                ", which is {} {found}, not a body",
                                crate::sentence::article(&found.to_string())
                            )
                        )
                    )
                }
                SelectionBodyFault::Index { k, index, found } => say!(
                    f,
                    by.var(var),
                    sentence!(
                        format_args!(" selects in a member at index {k}, "),
                        by.var(index),
                        format_args!(
                            ", which is {} {found}, not a \
                     count",
                            crate::sentence::article(&found.to_string())
                        )
                    )
                ),
            },
            Self::ReadCycle { at } => say!(
                f,
                "the nodes' reads close a loop through ",
                by.mention(at),
                format_args!(
                    " — no edit writes one. {}",
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                )
            ),
            Self::WitnessSite { node } => {
                say!(
                    f,
                    "a witness is attached to ",
                    by.mention(node),
                    ", which bears no sketch"
                )
            }
            Self::WitnessOnMissingNode { node } => {
                say!(
                    f,
                    "a witness is attached to ",
                    by.mention(node),
                    ", which is not live"
                )
            }
            Self::LabelOnMissingNode { node } => {
                say!(
                    f,
                    "a label is attached to ",
                    by.mention(node),
                    ", which is not live"
                )
            }
            Self::VarKind { var, kind, def } => say!(
                f,
                by.var(var),
                format_args!(" is stored as kind {kind} and its definition is of kind {def}")
            ),
            Self::VarNotMinted { var } => say!(
                f,
                by.var(var),
                " is not in the document's mint log — the document never \
                 minted it"
            ),
            Self::OutputSignature { node, fault } => match &**fault {
                OutputFault::NodeAbsent { var } => {
                    say!(
                        f,
                        by.var(var),
                        " is stored as an output of ",
                        by.mention(node),
                        ", which is not live"
                    )
                }
                OutputFault::PortOutside { var, port, ports } => say!(
                    f,
                    by.var(var),
                    format_args!(" is stored as port {port} of "),
                    by.mention(node),
                    format_args!(
                        ", whose signature has {ports} \
                     port(s)"
                    )
                ),
                OutputFault::Kind {
                    var,
                    port,
                    stored,
                    signature,
                } => say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is stored as {} {stored}, and the {port} port of ",
                        crate::sentence::article(&stored.to_string())
                    ),
                    by.mention(node),
                    format_args!(
                        " defines \
                     {} {signature}: the file was written \
                     when that operation had other ports, a format this build no longer reads. {}",
                        crate::sentence::article(&signature.to_string()),
                        crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                    )
                ),
                OutputFault::Twice {
                    port,
                    first,
                    second,
                } => say!(
                    f,
                    by.var(first),
                    sentence!(
                        " and ",
                        by.var(second),
                        format_args!(" are both stored as the {port} port of ")
                    ),
                    by.mention(node)
                ),
                // A file written before operations defined variables lacks
                // every output, and only a current build can mint them.
                OutputFault::Missing { port } => say!(
                    f,
                    by.mention(node),
                    format_args!(
                        " defines a {port} port and no variable is stored for it. {}",
                        crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                    )
                ),
            },
            Self::AnonymousVarUnread { var } => say!(
                f,
                by.var(var),
                " has no name and nothing reads it, and a variable with no name is one \
                 something reads"
            ),
            Self::SharedVarNeedsName { var } => say!(
                f,
                by.var(var),
                format_args!(
                    " has no name and more than one reader, and a variable with no name has \
                 exactly one. {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::ThreadsUnnamed { var } => say!(
                f,
                by.var(var),
                format_args!(
                    " is a table of threads or a thread's size and has no name, and each keeps \
                     one. {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::DefinitionReadsUnmintedVar { var, read } => say!(
                f,
                "the definition of ",
                by.var(var),
                " reads ",
                by.var_as("variable", *read),
                ", which the document never minted"
            ),
            Self::DefinitionVarKind {
                var,
                read,
                declared,
                referenced,
            } => say!(
                f,
                Said(
                    &crate::edit::DefinitionVarKindSentence {
                        var,
                        read,
                        declared: *declared,
                        referenced: *referenced,
                    },
                    by
                )
            ),
            Self::DefinitionCycle { var, through } => say!(
                f,
                Said(&crate::edit::DefinitionCycleSentence { var, through }, by)
            ),
            Self::DefinitionTooLarge { var, nodes } => say!(
                f,
                Said(
                    &crate::edit::DefinitionTooLargeSentence { var, nodes: *nodes },
                    by
                )
            ),
            Self::NameOnMissingVar { var, name } => say!(
                f,
                format_args!("the name {name} is attached to "),
                by.var_as("variable", *var),
                ", which is not live"
            ),
            Self::IndexSeat { var, other, fault } => match fault {
                IndexSeatFault::AfterNoIndex => say!(
                    f,
                    by.var_as("index", *var),
                    " comes after ",
                    by.said_var(*other),
                    ", which is no other live index"
                ),
                IndexSeatFault::AfterTwice => say!(
                    f,
                    by.var_as("index", *var),
                    " comes after ",
                    by.var_as("index", *other),
                    ", which another index already comes after, and a binder's indices are one \
                     sequence"
                ),
                IndexSeatFault::YieldNotLive => say!(
                    f,
                    by.var_as("binder", *var),
                    " yields ",
                    by.said_var(*other),
                    ", which is not live"
                ),
                IndexSeatFault::YieldIndex => say!(
                    f,
                    by.var_as("binder", *var),
                    " yields ",
                    by.said_var(*other),
                    ", which is an index, and a binder mints its indices"
                ),
                IndexSeatFault::YieldTwice => say!(
                    f,
                    by.said_var(*other),
                    " is yielded twice, and by ",
                    by.var_as("binder", *var),
                    " the second time"
                ),
                IndexSeatFault::YieldOutside => say!(
                    f,
                    by.var_as("binder", *var),
                    " yields ",
                    by.said_var(*other),
                    ", which reads none of its indices, and a binder yields what repeats in it"
                ),
            },
            Self::TextIds { var, fault } => say!(
                f,
                by.var(var),
                format_args!(
                    " is no text that an edit wrote: {fault}. {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            ),
            Self::VarNameTwice { name, a, b } => say!(
                f,
                format_args!("the name {name} is held by two variables"),
                crate::ByTag::Aside(*a),
                crate::ByTag::Aside(*b),
                ", and a name is unique within a document"
            ),
            Self::PickPath { var, at } => {
                say!(
                    f,
                    crate::edit::PicksNoPiece {
                        read: by.var(var),
                        picks: "picks",
                        at: *at
                    }
                )
            }
            Self::ProductRead { read, fault } => {
                say!(
                    f,
                    "the product slot reads ",
                    by.said_var(*read),
                    ", and ",
                    Said(&fault, by)
                )
            }
            Self::EpsilonInvalid { value, k } => write!(
                f,
                "the recorded ε {value:e} is not admissible: {}",
                geom_core::tolerance::EpsFloor { k: *k }
            ),
            Self::ConstraintNotMinted { node, constraint } => say!(
                f,
                by.mention(node),
                format_args!(
                    "'s constraint {constraint} was minted as no constraint's id, or is held \
                 twice"
                )
            ),
            Self::MateRefused {
                node,
                constraint,
                fault,
            } => say!(
                f,
                by.mention(node),
                sentence!(
                    format_args!("'s constraint {constraint} is refused: "),
                    Said(&fault, by)
                )
            ),
            Self::ReaderOfUnmintedVar { node, var } => say!(
                f,
                by.mention(node),
                " reads ",
                by.var_as("variable", *var),
                ", which this document never minted"
            ),
            Self::SlotVarKind {
                node,
                slot,
                var,
                found,
                expected,
            } => match expected {
                crate::SlotKind::Is(kind) if let Some(referenced) = kind.dimension() => say!(
                    f,
                    by.mention(node),
                    format_args!(": slot {} reads ", by.slot(node.id(), *slot)),
                    by.var(var),
                    format_args!(
                        " as {} {referenced}, and it is declared {found}",
                        referenced.article()
                    )
                ),
                _ => say!(
                    f,
                    by.mention(node),
                    format_args!(
                        "'s {} {} ",
                        by.slot(node.id(), *slot),
                        slot.agree("reads", "read")
                    ),
                    by.var(var),
                    format_args!(
                        ", which is {} {found}, where it takes {expected}",
                        crate::sentence::article(&found.to_string())
                    )
                ),
            },
            Self::PayloadVarKind {
                node,
                var,
                declared,
                referenced,
            } => say!(
                f,
                by.mention(node),
                ": its payload expression reads ",
                by.var(var),
                format_args!(
                    " as {} {referenced}, and it is \
                 declared {declared}",
                    crate::sentence::article(&referenced.to_string())
                )
            ),
            Self::InputList { node, fault } => {
                say!(f, by.mention(node), format_args!(": {fault}"))
            }
            Self::LoftShape { node, fault } => {
                fault.problem(f, by.mention(node))?;
                write!(
                    f,
                    ". {}",
                    crate::sentence::Recourse(super::REGENERATE_RECOURSE)
                )
            }
            Self::AssertionBound {
                node,
                measured,
                bound,
            } => say!(
                f,
                by.mention(node),
                format_args!(
                    " bounds {} {measured} value with {} {bound} expression",
                    measured.article(),
                    bound.article()
                )
            ),
            Self::ObservedRead { node, slot, var } => say!(
                f,
                by.mention(node),
                format_args!("'s slot {} reads ", by.slot(node.id(), *slot)),
                by.var(var),
                ", a measured value, which only an assertion reads"
            ),
            Self::MetadataUnversioned { name, key, error } => say!(
                f,
                format_args!("metadata {key} on ", key = geom_core::prose::Quoted(key)),
                Said(&name, by),
                format_args!(
                    " does not carry an integer \
                 \"v\" version field: {error}"
                )
            ),
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// Re-checks the document invariants `apply` maintains — on a parsed
/// snapshot (load) and on the in-memory snapshot (save) alike.
fn validate_snapshot(doc: &ProfileDoc) -> Result<(), SnapshotError> {
    // The recorded ε, by the same `doc::epsilon_admissible` the edit
    // door asks before it records one.
    if !crate::doc::epsilon_admissible(doc.epsilon) {
        return Err(SnapshotError::EpsilonInvalid {
            value: doc.epsilon,
            k: geom_core::tolerance::k_admitted(doc.epsilon),
        });
    }
    // Every id in the document is one the document has minted — an
    // edit after load must never re-mint a referenced id.
    let check_id = |id: RecipeNodeId| -> Result<(), SnapshotError> {
        if !doc.has_minted(id) {
            Err(SnapshotError::NodeNotMinted { id: doc.spoken(id) })
        } else {
            Ok(())
        }
    };
    // The mint log first, since every check below asks it: its ordinals
    // count up from one, the only log a mint writes.
    if let Some(entry) = doc.mint.out_of_order() {
        return Err(SnapshotError::MintLogOrder { entry });
    }
    // Every profile's step ids: one per authored step, each one the
    // mint log holds, and no id standing for two steps anywhere in the
    // document — the three things the edit doors' minting makes true
    // (N1).
    let mut seen_steps = std::collections::BTreeSet::new();
    for (&id, node) in doc.nodes.iter() {
        let (Node::Profile(program) | Node::Path(program)) = node else {
            continue;
        };
        let fault = |fault| SnapshotError::StepIds {
            node: doc.spoken(id),
            fault,
        };
        program.check_id_shape().map_err(fault)?;
        crate::mint::admit_ids(
            program.ids.iter().flatten().copied(),
            |step| doc.mint.has_step(step),
            &mut seen_steps,
        )
        .map_err(|e| {
            fault(match e {
                crate::mint::IdFault::Unknown(step) => {
                    crate::program::StepIdFault::NotMinted { step }
                }
                crate::mint::IdFault::Repeated(step) => {
                    crate::program::StepIdFault::Repeated { step }
                }
            })
        })?;
    }
    // Every loft's section ids, as its steps are a profile's: every
    // section carries one, and they answer the rule every door holds
    // minted ids to (`mint::admit_ids`), against the mint log and
    // across the whole document.
    let mut seen_sections = std::collections::BTreeSet::new();
    for (&id, node) in doc.nodes.iter() {
        let Some(ids) = node.loft_section_ids() else {
            continue;
        };
        let fault = |fault| SnapshotError::SectionIds {
            node: doc.spoken(id),
            fault,
        };
        let ids = ids
            .iter()
            .enumerate()
            .map(|(k, id)| id.ok_or(fault(SectionIdBreak::Unminted { section: k })))
            .collect::<Result<Vec<_>, _>>()?;
        crate::mint::admit_ids(ids, |s| doc.mint.has_section(s), &mut seen_sections).map_err(
            |e| {
                fault(match e {
                    crate::mint::IdFault::Unknown(section) => SectionIdBreak::NotMinted { section },
                    crate::mint::IdFault::Repeated(section) => SectionIdBreak::Repeated { section },
                })
            },
        )?;
    }
    // The ids of every loft's struts, as its sections'.
    let mut seen_struts = std::collections::BTreeSet::new();
    for (&id, node) in doc.nodes.iter() {
        let Some(ids) = node.loft_strut_ids() else {
            continue;
        };
        let fault = |fault| SnapshotError::StrutIds {
            node: doc.spoken(id),
            fault,
        };
        let ids = ids
            .iter()
            .enumerate()
            .map(|(strut, id)| id.ok_or(fault(StrutIdBreak::Unminted { strut })))
            .collect::<Result<Vec<_>, _>>()?;
        crate::mint::admit_ids(ids, |s| doc.mint.has_strut(s), &mut seen_struts).map_err(|e| {
            fault(match e {
                crate::mint::IdFault::Unknown(strut) => StrutIdBreak::NotMinted { strut },
                crate::mint::IdFault::Repeated(strut) => StrutIdBreak::Repeated { strut },
            })
        })?;
    }
    // The id of every import's file, as a loft's sections'.
    let mut seen_files = std::collections::BTreeSet::new();
    for (&id, node) in doc.nodes.iter() {
        let Some(file) = node.import_file_id() else {
            continue;
        };
        let fault = |fault| SnapshotError::ImportFileId {
            node: doc.spoken(id),
            fault,
        };
        let file = file.ok_or_else(|| fault(FileIdBreak::Unminted))?;
        crate::mint::admit_ids([file], |f| doc.mint.has_file(f), &mut seen_files).map_err(|e| {
            fault(match e {
                crate::mint::IdFault::Unknown(file) => FileIdBreak::NotMinted { file },
                crate::mint::IdFault::Repeated(file) => FileIdBreak::Repeated { file },
            })
        })?;
    }
    let mut constraint_ids: std::collections::BTreeSet<crate::node::ConstraintId> =
        std::collections::BTreeSet::new();
    for (&id, node) in doc.nodes.iter() {
        if id == RecipeNodeId::WORLD {
            continue;
        }
        check_id(id)?;
        // Every node a reference is READ AT that is not also an
        // input (`Node::payload_read_sites` — a mate's two operands):
        // an id the mint log does not hold inside an operand is as corrupt as
        // one inside the name beside it, and as unrepairable.
        for at in node.payload_read_sites() {
            check_id(at)?;
        }
        // Every constraint id the mint log holds as a constraint's, and
        // each held once: no edit mints any other.
        if let Some(bundle) = crate::mate::solve::bundle_of(node) {
            for c in bundle {
                if !doc.mint.has_constraint(c.id) || !constraint_ids.insert(c.id) {
                    return Err(SnapshotError::ConstraintNotMinted {
                        node: doc.spoken(id),
                        constraint: c.id,
                    });
                }
            }
        }
        // DM5's third caller: a saved file is DATA, and a SNAPSHOT is the one way
        // a node reaches a document without passing `apply`, so the
        // rule is asked here, of the same function, in this door's
        // vocabulary.
        if let Some(fault) = node.input_fault(doc) {
            return Err(SnapshotError::InputList {
                node: doc.spoken(id),
                fault: fault.list_fault(),
            });
        }
        if let Some(fault) = crate::edit::loft_structure_fault(doc, node) {
            return Err(SnapshotError::LoftShape {
                node: doc.spoken(id),
                fault,
            });
        }
        // An assertion's bound against its value (E10), by the same
        // `Node::assertion_bound_fault` the edit door asks: a saved
        // file is DATA.
        if let Some(AssertionBoundFault { measured, bound }) = node.assertion_bound_fault(doc) {
            return Err(SnapshotError::AssertionBound {
                node: doc.spoken(id),
                measured,
                bound,
            });
        }
        // A mate's own admission, the one the edit door asks
        // (`mate::solve::admit_mate`), asked in THIS walk: a second
        // pass over the nodes would be a second place to forget the
        // question. Whether the bundle fixes an equation twice, a
        // value's freedom among them, is the fold's, for a state the
        // edit doors did not see (A11 (1)).
        let bundle = crate::mate::solve::bundle_of(node).unwrap_or_default();
        for c in bundle {
            let Some(mate) = c.mate() else { continue };
            let at = crate::mate::MateRef::new(id, c.id);
            if let Err(fault) = crate::mate::solve::admit_mate(doc, at, mate) {
                return Err(SnapshotError::MateRefused {
                    node: doc.spoken(id),
                    constraint: c.id,
                    fault,
                });
            }
        }
    }
    // Every `StableName` the document holds, in ONE pass over the
    // carrier enumeration rather than a payload walk inside the node
    // loop above and a store walk down here, hundreds of lines apart
    // and neither reading as half of one list. A carrier added to
    // `Carrier` is checked here without being remembered into this door.
    for carrier in doc.name_carriers() {
        // What stands under an instance's mark is its part's to answer
        // for, and a level of a node that the mint log lacks is let through
        // too ([`crate::Doc::spells`]): what reads the name says so. Every
        // level around them is this document's and is held to every rule
        // below, level by level as the edit doors hold it
        // (`edit::check_name_steps`).
        let spelled = doc.spells(carrier.name());
        let steps = spelled.steps();
        let (reads, files) = (spelled.reads, spelled.files);
        // Every read it carries, against the mint log: the entity
        // derives from that input, and a read is an id no embedded name
        // states.
        // An appearance key's body read is one too (NAMES N1, the scope).
        let body = match carrier {
            NameCarrier::Store { body, .. } => Some(body),
            NameCarrier::Payload { .. } | NameCarrier::Select { .. } => None,
        };
        if let Some(read) = reads
            .into_iter()
            .chain(body)
            .find(|r| !doc.mint.has_var(*r))
        {
            return Err(SnapshotError::NameReadNotMinted {
                name: doc.spoken_name(carrier.name()),
                read,
            });
        }
        // An appearance key's read, while the document holds it, holds
        // a body: what the edit door admits (NAMES N1).
        if let Some(read) = body.filter(|&r| doc.var(r).is_some() && !doc.holds_body(r)) {
            return Err(SnapshotError::AppearanceReadNotABody {
                name: doc.spoken_name(carrier.name()),
                read,
            });
        }
        // And every profile step it spells, against the mint log: a
        // step a `SetProgram` dropped stays in it.
        if let Some(&step) = steps.iter().find(|s| !doc.mint.has_step(**s)) {
            return Err(SnapshotError::NameStepNotMinted {
                name: doc.spoken_name(carrier.name()),
                step,
            });
        }
        // And the file of every imported cell it names: a file a
        // `ReplaceImportFile` took stays in the log.
        if let Some(file) = files.into_iter().find(|f| !doc.mint.has_file(*f)) {
            return Err(SnapshotError::NameFileNotMinted {
                name: doc.spoken_name(carrier.name()),
                file,
            });
        }
    }
    // Acyclicity over the reads and the spaces read by name, by the walk
    // the edit door's backstop asks (`Doc::reader_cycle`): `order` is
    // presentation order, since a
    // re-point may read a node inserted after its reader, so a loop is
    // the one thing a file can be wrong about here.
    if let Some(at) = doc.reader_cycle() {
        return Err(SnapshotError::ReadCycle { at: doc.spoken(at) });
    }
    // The witness store's key rule, by the same
    // `doc::witness_site_fault` the witness edit doors ask: a witness
    // is attached to a live node that bears a sketch. This door names
    // the two answers apart, as the edit door does, because a key that
    // names nothing and a key that names the wrong kind of node are
    // repaired differently.
    for &node in doc.witnesses.keys() {
        check_id(node)?;
        if let Some(fault) = crate::doc::witness_site_fault(doc, node) {
            return Err(match fault {
                WitnessSiteFault::NoSuchNode => SnapshotError::WitnessOnMissingNode {
                    node: doc.spoken(node),
                },
                WitnessSiteFault::NotSketchBearing => SnapshotError::WitnessSite {
                    node: doc.spoken(node),
                },
            });
        }
    }
    // The product slot, by the edit doors' own rules: a variable the
    // mint log holds, and a body. A body an edit moved out of the world
    // (`Maintenance::ProductOutsideWorld`), or one gone, is a state the
    // doors leave, so a file holding it loads and the gather refuses it.
    if let Some(read) = doc.product() {
        let fault = if doc.mint.has_var(read) {
            crate::edit::product_fault(doc, read)
                .filter(|fault| !matches!(fault, crate::edit::ProductReadFault::Space { .. }))
        } else {
            Some(crate::edit::ProductReadFault::Unresolved)
        };
        if let Some(fault) = fault {
            return Err(SnapshotError::ProductRead { read, fault });
        }
    }
    // Every pick, by the edit door's own walk.
    for var in doc.definition_order() {
        if let Some(pick) = doc.pick(var)
            && let Some(at) = crate::edit::pick_fault(doc, pick.placement, &pick.of)
        {
            return Err(SnapshotError::PickPath {
                var: doc.spoken_var(var),
                at,
            });
        }
    }
    // The label store's key rule: every key names a live node.
    for &node in doc.labels.keys() {
        check_id(node)?;
        if !doc.nodes.contains_key(&node) {
            return Err(SnapshotError::LabelOnMissingNode {
                node: doc.spoken(node),
            });
        }
    }
    // D7's producer convention, asked of the whole map. The RULE is
    // already shared — `MetaValue::require_versioned` is the one
    // predicate, and `SetAppearanceMeta` calls it too — and what is not
    // shared is the walk, irreducibly: the edit door holds the one
    // value it is about to write, and this door holds a map that
    // arrived whole. A walk over one value is not a walk.
    for (at, rec) in &doc.appearance {
        for (key, value) in &rec.metadata {
            if let Err(error) = value.require_versioned() {
                return Err(SnapshotError::MetadataUnversioned {
                    name: doc.spoken_name(&at.name),
                    key: key.clone(),
                    error,
                });
            }
        }
    }
    Ok(())
}

/// The first program fault in the document's profile and path nodes
/// (module docs): what no edit can be on the way to, read off the
/// program alone
/// ([`ProfileProgram::door_fault`](crate::ProfileProgram::door_fault)),
/// then a profile's blocks' faults in the document (`Doc::block_fault`);
/// and a path's program that is not one chain drawn on no frame
/// ([`crate::program::ProfilePayload::path_fault`]).
fn first_program_fault(snapshot: &ProfileDoc) -> Option<(RecipeNodeId, ProgramRefusal)> {
    use crate::program::ProfilePayload as _;
    snapshot.nodes.iter().find_map(|(&id, node)| {
        let checked = match node {
            Node::Profile(program) => program
                .door_fault()
                .and_then(|()| snapshot.block_fault(program).map_or(Ok(()), Err)),
            Node::Path(program) => program.path_fault(),
            _ => return None,
        };
        checked.err().map(|refusal| (id, refusal))
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic, clippy::expect_used)]

    use super::Walk;
    use crate::doc::VarName;
    use crate::expr::Dimension;
    use crate::node::{Node, RecipeNodeId, SlotId};
    use crate::persist::{PersistError, SnapshotError, save};
    use crate::program::ProfileDoc;
    use geom_core::Tol;

    test_utils::f6_variants! {
        /// **`validate_document`'s walks**, welded to [`Walk`] by the
        /// match the macro writes: a walk added to the enum leaves it
        /// non-exhaustive, and the census below compares this roster
        /// against [`WALKS_IN_CALL_ORDER`] in both directions.
        const WALK: Walk = [
            NonFinite,
            Distribution,
            DisplayUnit,
            Vars,
            OutputSignature,
            Selection,
            Pose,
            Line,
            DefinitionRead,
            ObservedRead,
            DefinitionCycle,
            SlotRead,
            PayloadRead,
            OperandRead,
            UnnamedReader,
            Program,
            Snapshot,
        ];
    }

    /// Whether a walk's refusal is a [`SnapshotError`] — the rest
    /// raise a [`PersistError`](crate::PersistError) arm of their own.
    ///
    /// Exhaustive with no wildcard arm, for the same reason
    /// [`Walk::run`] is: a walk added to the enum is placed here too,
    /// or this does not compile.
    const fn raises_snapshot_error(walk: Walk) -> bool {
        match walk {
            Walk::NonFinite | Walk::Distribution | Walk::DisplayUnit | Walk::Program => false,
            Walk::Vars
            | Walk::OutputSignature
            | Walk::Selection
            | Walk::Pose
            | Walk::Line
            | Walk::DefinitionRead
            | Walk::ObservedRead
            | Walk::DefinitionCycle
            | Walk::SlotRead
            | Walk::PayloadRead
            | Walk::OperandRead
            | Walk::UnnamedReader
            | Walk::Snapshot => true,
        }
    }

    test_utils::f6_variants! {
        /// **The load door's snapshot vocabulary**, welded to the enum
        /// by the match the macro writes — the roster half of the
        /// census below. See [`test_utils::f6::VariantCensus`] for what
        /// that weld does and does not buy.
        const SNAPSHOT_ERROR: SnapshotError = [
            NodeNotMinted,
            StepIds,
            SectionIds,
            StrutIds,
            ImportFileId,
            MintLogOrder,
            NameReadNotMinted,
            AppearanceReadNotABody,
            NameStepNotMinted,
            NameFileNotMinted,
            OperandUnminted,
            PlacementReadsNoSource,
            SourceReadKind,
            SourceReadRank,
            SelectionShape,
            SelectionBody,
            PoseShape,
            LineShape,
            AxisLine,
            ReadCycle,
            WitnessSite,
            WitnessOnMissingNode,
            LabelOnMissingNode,
            VarKind,
            OutputSignature,
            VarNotMinted,
            NameOnMissingVar,
            IndexSeat,
            VarNameTwice,
            TextIds,
            ReaderOfUnmintedVar,
            SlotVarKind,
            PayloadVarKind,
            AnonymousVarUnread,
            SharedVarNeedsName,
            ThreadsUnnamed,
            DefinitionReadsUnmintedVar,
            DefinitionVarKind,
            ObservedRead,
            DefinitionCycle,
            DefinitionTooLarge,
            ProductRead,
            PickPath,
            EpsilonInvalid,
            ConstraintNotMinted,
            MateRefused,
            InputList,
            LoftShape,
            AssertionBound,
            MetadataUnversioned,
        ];
    }

    /// **The walk each refusal comes out of**, as an exhaustive match
    /// with no wildcard arm: a [`SnapshotError`] arm added tomorrow
    /// does not compile until it says which walk raises it.
    fn walk_of(err: &SnapshotError) -> Walk {
        match err {
            // `validate_document` itself, from the expression walks it
            // maps into this vocabulary.
            // `MintLogOrder`: both this walk and the structural one
            // raise it; this one runs first.
            SnapshotError::VarKind { .. }
            | SnapshotError::MintLogOrder { .. }
            | SnapshotError::VarNotMinted { .. }
            | SnapshotError::NameOnMissingVar { .. }
            | SnapshotError::IndexSeat { .. }
            | SnapshotError::VarNameTwice { .. }
            | SnapshotError::TextIds { .. } => Walk::Vars,
            SnapshotError::OutputSignature { .. } => Walk::OutputSignature,
            SnapshotError::SelectionShape { .. } | SnapshotError::SelectionBody { .. } => {
                Walk::Selection
            }
            SnapshotError::PoseShape { .. } => Walk::Pose,
            SnapshotError::LineShape { .. } | SnapshotError::AxisLine { .. } => Walk::Line,
            // An operand's kind is the operand walk's; the expression
            // walks raise the rest, and the slot walk runs first.
            SnapshotError::SlotVarKind {
                slot: SlotId::Operand(_),
                ..
            } => Walk::OperandRead,
            SnapshotError::ReaderOfUnmintedVar { .. } | SnapshotError::SlotVarKind { .. } => {
                Walk::SlotRead
            }
            SnapshotError::PayloadVarKind { .. } => Walk::PayloadRead,
            SnapshotError::OperandUnminted { .. }
            | SnapshotError::PlacementReadsNoSource { .. } => Walk::OperandRead,
            SnapshotError::AnonymousVarUnread { .. }
            | SnapshotError::SharedVarNeedsName { .. }
            | SnapshotError::ThreadsUnnamed { .. } => Walk::UnnamedReader,
            SnapshotError::DefinitionReadsUnmintedVar { .. }
            | SnapshotError::DefinitionVarKind { .. }
            | SnapshotError::SourceReadKind { .. }
            | SnapshotError::SourceReadRank { .. } => Walk::DefinitionRead,
            SnapshotError::ObservedRead { .. } => Walk::ObservedRead,
            SnapshotError::DefinitionCycle { .. } | SnapshotError::DefinitionTooLarge { .. } => {
                Walk::DefinitionCycle
            }
            // `validate_snapshot`, which is where the rest live.
            SnapshotError::NodeNotMinted { .. }
            | SnapshotError::StepIds { .. }
            | SnapshotError::SectionIds { .. }
            | SnapshotError::StrutIds { .. }
            | SnapshotError::ImportFileId { .. }
            | SnapshotError::NameReadNotMinted { .. }
            | SnapshotError::AppearanceReadNotABody { .. }
            | SnapshotError::NameStepNotMinted { .. }
            | SnapshotError::NameFileNotMinted { .. }
            | SnapshotError::ReadCycle { .. }
            | SnapshotError::WitnessSite { .. }
            | SnapshotError::WitnessOnMissingNode { .. }
            | SnapshotError::LabelOnMissingNode { .. }
            | SnapshotError::ProductRead { .. }
            | SnapshotError::PickPath { .. }
            | SnapshotError::EpsilonInvalid { .. }
            | SnapshotError::ConstraintNotMinted { .. }
            | SnapshotError::MateRefused { .. }
            | SnapshotError::InputList { .. }
            | SnapshotError::LoftShape { .. }
            | SnapshotError::AssertionBound { .. }
            | SnapshotError::MetadataUnversioned { .. } => Walk::Snapshot,
        }
    }

    /// **`validate_document`'s census, in code.** Three rounds of
    /// one-predicate work read this door's refusals off a table
    /// maintained by hand in the tracker, and the table undercounted
    /// twice — the second time by an entire walk and its two refusals.
    /// Nothing here is maintained by hand:
    ///
    /// - a walk added to [`Walk`] does not compile until
    ///   [`Walk::raises_snapshot_error`] places it;
    /// - a [`SnapshotError`] arm added does not compile until
    ///   [`walk_of`] and the [`SNAPSHOT_ERROR`] roster place it;
    /// - and the two sides are compared below, in both directions, so
    ///   an arm that names a walk which refuses in another vocabulary
    ///   — or a snapshot-refusing walk no arm comes out of — is red.
    ///
    /// The column the code cannot know — the EDIT-door twin of each
    /// refusal, and whether the predicate behind it is shared or
    /// hand-copied — is said on each arm's own doc ([`Walk`]'s doc says
    /// where the older table lives).
    #[test]
    fn every_snapshot_error_arm_names_the_walk_that_produces_it() {
        let at = |bits| crate::SpokenNode::absent(RecipeNodeId::new(0, bits));
        let node = || at(5);
        let face = || crate::names::StableName {
            kind: crate::names::EntityKind::Face,
            node: RecipeNodeId::new(0, 5),
            path: Vec::new(),
        };
        // One value per arm, welded to the roster below: a case list
        // that fell behind the enum would name fewer identifiers than
        // the roster holds and red in the comparison.
        let cases = [
            SnapshotError::NodeNotMinted { id: node() },
            SnapshotError::StepIds {
                node: node(),
                fault: crate::program::StepIdFault::Repeated {
                    step: crate::node::StepId::new(0, 2),
                },
            },
            SnapshotError::StrutIds {
                node: at(2),
                fault: super::StrutIdBreak::Unminted { strut: 0 },
            },
            SnapshotError::ImportFileId {
                node: at(2),
                fault: super::FileIdBreak::Repeated {
                    file: crate::FileId::new(0, 2),
                },
            },
            SnapshotError::SectionIds {
                node: node(),
                fault: super::SectionIdBreak::Repeated {
                    section: crate::node::SectionId::new(0, 2),
                },
            },
            SnapshotError::MintLogOrder {
                entry: crate::mint::Minted::Step(crate::node::StepId::new(0, 3)),
            },
            SnapshotError::NameReadNotMinted {
                name: crate::SpokenName::absent(face()),
                read: crate::VarId::new(0, 9),
            },
            SnapshotError::AppearanceReadNotABody {
                name: crate::SpokenName::absent(face()),
                read: crate::VarId::new(0, 9),
            },
            SnapshotError::NameStepNotMinted {
                name: crate::SpokenName::absent(face()),
                step: crate::node::StepId::new(0, 9),
            },
            SnapshotError::NameFileNotMinted {
                name: crate::SpokenName::absent(face()),
                file: crate::FileId::new(0, 9),
            },
            SnapshotError::OperandUnminted {
                node: node(),
                slot: crate::OperandSlot::Target,
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::PlacementReadsNoSource {
                node: node(),
                read: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::SourceReadKind {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                found: crate::VarKind::Profile,
            },
            SnapshotError::SourceReadRank {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                found: 1,
                rank: 2,
            },
            SnapshotError::SlotVarKind {
                node: node(),
                slot: SlotId::Operand(crate::OperandSlot::Target),
                var: Box::new(crate::SpokenVar::new(crate::VarId::new(0, 7), None)),
                found: crate::VarKind::Profile,
                expected: crate::SlotKind::Is(crate::VarKind::Body),
            },
            SnapshotError::SelectionShape {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                fault: crate::var::SelectionFault::Count {
                    kind: crate::VarKind::Edge,
                    count: 2,
                },
            },
            SnapshotError::SelectionBody {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                fault: super::SelectionBodyFault::Unminted {
                    body: crate::VarId::new(0, 8),
                },
            },
            SnapshotError::PoseShape {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                fault: crate::pose::PoseFault::DoubleFlip,
            },
            SnapshotError::LineShape {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                fault: crate::LineFault::Unminted {
                    step: crate::StepId::new(0, 8),
                },
            },
            SnapshotError::AxisLine {
                node: node(),
                fault: crate::LineFault::OtherCoordinates { of: at(9).id() },
            },
            SnapshotError::ReadCycle { at: at(9) },
            SnapshotError::WitnessSite { node: node() },
            SnapshotError::WitnessOnMissingNode { node: node() },
            SnapshotError::LabelOnMissingNode { node: node() },
            SnapshotError::VarKind {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                kind: crate::VarKind::Length,
                def: crate::VarKind::Angle,
            },
            SnapshotError::OutputSignature {
                node: node(),
                fault: Box::new(super::OutputFault::Missing { port: "body" }),
            },
            SnapshotError::VarNotMinted {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::NameOnMissingVar {
                var: crate::VarId::new(0, 7),
                name: VarName::from_static("w"),
            },
            SnapshotError::IndexSeat {
                var: crate::VarId::new(0, 7),
                other: crate::VarId::new(0, 8),
                fault: super::IndexSeatFault::AfterNoIndex,
            },
            SnapshotError::TextIds {
                var: crate::spoken::SpokenVar::new(crate::VarId::new(1, 1), None),
                fault: crate::TextIdFault::Count {
                    characters: 2,
                    given: 1,
                },
            },
            SnapshotError::VarNameTwice {
                name: VarName::from_static("w"),
                a: crate::VarId::new(0, 7),
                b: crate::VarId::new(0, 8),
            },
            SnapshotError::ReaderOfUnmintedVar {
                node: node(),
                var: crate::VarId::new(0, 7),
            },
            SnapshotError::SlotVarKind {
                node: node(),
                slot: SlotId::Distance,
                var: Box::new(crate::SpokenVar::new(
                    crate::VarId::new(0, 7),
                    Some(VarName::from_static("depth")),
                )),
                found: crate::VarKind::Angle,
                expected: crate::SlotKind::Is(crate::VarKind::Length),
            },
            SnapshotError::PayloadVarKind {
                node: node(),
                var: crate::SpokenVar::new(
                    crate::VarId::new(0, 7),
                    Some(VarName::from_static("depth")),
                ),
                declared: crate::VarKind::Angle,
                referenced: crate::VarKind::Length,
            },
            SnapshotError::AnonymousVarUnread {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::SharedVarNeedsName {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::ThreadsUnnamed {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::DefinitionReadsUnmintedVar {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                read: crate::VarId::new(0, 8),
            },
            SnapshotError::DefinitionVarKind {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                read: crate::SpokenVar::new(crate::VarId::new(0, 8), None),
                declared: crate::VarKind::Angle,
                referenced: crate::VarKind::Length,
            },
            SnapshotError::DefinitionCycle {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                through: vec![crate::SpokenVar::new(crate::VarId::new(0, 7), None)],
            },
            SnapshotError::DefinitionTooLarge {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                nodes: 4097,
            },
            SnapshotError::ProductRead {
                read: crate::VarId::new(0, 7),
                fault: crate::edit::ProductReadFault::Unresolved,
            },
            SnapshotError::PickPath {
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
                at: Some(0),
            },
            SnapshotError::EpsilonInvalid {
                value: 0.0,
                k: geom_core::tolerance::DEFAULT_K,
            },
            SnapshotError::ConstraintNotMinted {
                node: node(),
                constraint: crate::node::ConstraintId(crate::MintId::new(2, 2)),
            },
            SnapshotError::MateRefused {
                node: node(),
                constraint: crate::node::ConstraintId(crate::MintId::new(2, 2)),
                fault: Box::new(crate::MateFault::NotOnTheCopy {
                    mate: crate::mate::MateRef::new(
                        crate::node::RecipeNodeId::new(1, 1),
                        crate::node::ConstraintId(crate::MintId::new(2, 2)),
                    ),
                }),
            },
            SnapshotError::InputList {
                node: node(),
                fault: crate::node::ListFault::IndexedFamily,
            },
            SnapshotError::LoftShape {
                node: node(),
                fault: crate::LoftFault::TooFewSections { have: 1 },
            },
            SnapshotError::AssertionBound {
                node: node(),
                measured: Dimension::Length,
                bound: Dimension::Angle,
            },
            SnapshotError::ObservedRead {
                node: node(),
                slot: crate::node::SlotId::Distance,
                var: crate::SpokenVar::new(crate::VarId::new(0, 7), None),
            },
            SnapshotError::MetadataUnversioned {
                name: crate::SpokenName::absent(face()),
                key: "swatch".to_owned(),
                error: crate::meta::MetaVersionError::MissingVersion,
            },
        ];

        let covered: Vec<String> = cases
            .iter()
            .map(test_utils::f6::variant_identifier)
            .collect();
        let covered: Vec<&str> = covered.iter().map(String::as_str).collect();
        if let Some(report) = test_utils::census::set_difference(
            SNAPSHOT_ERROR.identifiers(),
            &covered,
            "the `SnapshotError` roster and the cases this census walks disagree",
            "carried by a case and absent from the roster — add it, spelled as `Debug` \
             renders it",
            "in the roster and carried by no case — give it a case, and place it in `walk_of`",
        ) {
            panic!("{report}");
        }

        let walks: Vec<String> = Walk::ORDER
            .iter()
            .map(test_utils::f6::variant_identifier)
            .collect();
        let walks: Vec<&str> = walks.iter().map(String::as_str).collect();
        if let Some(report) = test_utils::census::set_difference(
            WALK.identifiers(),
            &walks,
            "the `Walk` roster and `Walk::ORDER` disagree",
            "in `Walk::ORDER` and absent from the roster",
            "in the roster and absent from `Walk::ORDER`, which is what `validate_document` \
             runs — so this walk never executes",
        ) {
            panic!("{report}");
        }

        // The two sides against each other: every arm comes out of a
        // walk that refuses in THIS vocabulary, and every such walk is
        // reached by an arm. A walk whose refusals stopped being
        // `SnapshotError`s, or one whose arms were folded into
        // another's, reds here rather than in the tracker.
        for err in &cases {
            let walk = walk_of(err);
            assert!(
                raises_snapshot_error(walk),
                "{err:?} is placed in {walk:?}, a walk that refuses in another vocabulary"
            );
        }
        for walk in Walk::ORDER {
            assert_eq!(
                raises_snapshot_error(walk),
                cases.iter().any(|err| walk_of(err) == walk),
                "{walk:?} and the arms placed in it disagree about whether it refuses with a \
                 `SnapshotError`"
            );
        }
    }

    /// Convention 2's point, pinned at the unit level: a document
    /// that would refuse to load cannot be saved. Both corruptions
    /// need `pub(crate)` access — no API door reaches them, only an
    /// in-crate bug would — and before the consolidation both SAVED
    /// fine, producing a file the load door refuses.
    #[test]
    fn structurally_invalid_documents_refuse_at_save() {
        // ε = 0.0 is finite (past the float walk) but invalid — the
        // load door's EpsilonInvalid, now at save too.
        let mut doc = ProfileDoc::empty_derived("check", Tol::witness());
        doc.epsilon = 0.0;
        match save(&doc, Tol::witness()) {
            Err(PersistError::Snapshot(SnapshotError::EpsilonInvalid { value, .. })) => {
                assert_eq!(value, 0.0);
            }
            other => panic!("non-positive ε must refuse at save, got {other:?}"),
        }
    }

    /// A triangle profile on a frame, the profile labelled `outline`,
    /// as the edit doors build it.
    fn labelled_triangle(tol: Tol) -> (ProfileDoc, RecipeNodeId) {
        let insert = |doc: ProfileDoc, node| {
            let doc = doc
                .apply(
                    &crate::DocEdit::InsertNode {
                        node,
                        fresh: Vec::new(),
                    },
                    tol,
                )
                .expect("the node inserts")
                .doc;
            let id = *doc.ids().last().expect("the inserted node");
            (doc, id)
        };
        let doc = ProfileDoc::empty_derived("check-speak", tol);
        let triangle = crate::program::LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)])
            .expect("finite corners");
        let (doc, profile) = insert(
            doc,
            Box::new(Node::Profile(crate::program::ProfileProgram {
                loops: vec![triangle.into()],
                ids: Vec::new(),
                on: None,
            })),
        );
        let doc = doc
            .apply(
                &crate::DocEdit::SetLabel {
                    node: profile,
                    label: Some(crate::Label::new("outline").expect("a label")),
                },
                tol,
            )
            .expect("the label sets")
            .doc;
        (doc, profile)
    }

    /// The save door speaks a refused program's node from the document
    /// it judges, label and all — not by its tag alone.
    #[test]
    fn the_save_door_speaks_a_refused_programs_node() {
        let tol = Tol::witness();
        let (mut doc, profile) = labelled_triangle(tol);
        let Some(Node::Profile(program)) = doc.nodes_mut().get_mut(&profile) else {
            panic!("the profile is a profile");
        };
        let crate::program::LoopEntry::Drawn(crate::program::LoopProgram::Chain(steps)) =
            &mut program.loops[0]
        else {
            panic!("a polygon is a chain");
        };
        // A trace read by a profile that is drawn on nothing.
        *steps.last_mut().expect("a triangle has steps") =
            crate::program::ProgramStep::LineTo(crate::program::ProgramTarget::OnTrace {
                face: 0,
                crossing: crate::TraceCrossing::first(crate::TracePassage::Leave),
            });
        match save(&doc, tol) {
            Err(e @ PersistError::ProfileProgram { .. }) => {
                let PersistError::ProfileProgram { node, .. } = &e else {
                    unreachable!("matched above")
                };
                assert_eq!(*node, doc.spoken(profile), "spoken from the document");
                assert_eq!(node.label().map(crate::Label::as_str), Some("outline"));
                let said = e.to_string();
                assert!(
                    said.contains(&format!("\"outline\" ({profile})'s program: ")),
                    "{said}"
                );
            }
            other => panic!("a trace read on no frame refuses at save, got {other:?}"),
        }
    }

    /// **A path's program is one open chain at the load door too**: a
    /// path node whose loop closes — here a circle over the straight
    /// path's own variables — is refused as no path, as the edit door
    /// refuses it.
    #[test]
    fn the_load_door_refuses_a_path_that_closes() {
        use crate::program::{LoopEntry, LoopProgram, PathFault, ProgramRefusal, ProgramStep};
        let tol = Tol::witness();
        let doc = ProfileDoc::empty_derived("check-path", tol);
        let applied = doc
            .apply(
                &crate::DocEdit::InsertNode {
                    node: Box::new(crate::test_support::straight_path(1.0)),
                    fresh: Vec::new(),
                },
                tol,
            )
            .expect("a straight path inserts");
        let path = applied.record.minted.expect("an insert mints a node");
        let mut doc = applied.doc;
        let Some(Node::Path(program)) = doc.nodes_mut().get_mut(&path) else {
            panic!("the path is a path");
        };
        let LoopEntry::Drawn(LoopProgram::Chain(steps)) = &program.loops[0] else {
            panic!("a straight path is a chain");
        };
        let (ProgramStep::Start(centre), ProgramStep::Line(radius)) = (&steps[0], &steps[2]) else {
            panic!("a straight path is a point, a heading and a line");
        };
        let circle = LoopProgram::Circle {
            centre: *centre,
            radius: *radius,
        };
        program.loops[0] = circle.into();
        match save(&doc, tol) {
            Err(PersistError::ProfileProgram { node, refusal }) => {
                assert_eq!(node, doc.spoken(path));
                assert!(
                    matches!(*refusal, ProgramRefusal::NotAPath(PathFault::CompleteLoop)),
                    "{refusal:?}"
                );
            }
            other => panic!("a closed path refuses at save, got {other:?}"),
        }
    }

    /// A path's chain that returns to its start is held by the save and
    /// load doors: its steps are evaluation's to judge.
    #[test]
    fn the_load_door_holds_a_path_chain_that_closes() {
        use crate::program::{LoopEntry, LoopProgram, ProgramStep, ProgramTarget};
        let tol = Tol::witness();
        let doc = ProfileDoc::empty_derived("check-path-closes", tol);
        let crate::Node::Path(mut program) = crate::test_support::straight_path(1.0) else {
            panic!("a straight path is a path");
        };
        let LoopEntry::Drawn(LoopProgram::Chain(steps)) = &mut program.loops[0] else {
            panic!("a straight path is a chain");
        };
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        let applied = doc
            .apply(
                &crate::DocEdit::InsertNode {
                    node: Box::new(crate::Node::Path(program)),
                    fresh: Vec::new(),
                },
                tol,
            )
            .expect("the edit door holds it");
        let text = save(&applied.doc, tol).expect("it saves");
        let loaded = crate::persist::load(&text, tol).expect("the load door holds it");
        assert_eq!(save(&loaded, tol).expect("it saves again"), text);
    }

    /// A non-finite metadata float names its record by the name's
    /// minting node, spoken from the document.
    #[test]
    fn the_save_door_speaks_a_non_finite_metadata_sites_name() {
        let tol = Tol::witness();
        let (mut doc, profile) = labelled_triangle(tol);
        let name = crate::names::StableName {
            kind: crate::names::EntityKind::Face,
            node: profile,
            path: Vec::new(),
        };
        let mut record = crate::appearance::AppearanceRecord::default();
        record
            .metadata
            .insert("swatch".to_owned(), crate::meta::MetaValue::Float(f64::NAN));
        doc.appearance.insert(
            crate::appearance::AppearanceKey::new(crate::VarId::new(0, 1), name.clone()),
            record,
        );
        match save(&doc, tol) {
            Err(e @ PersistError::NonFinite { .. }) => {
                let PersistError::NonFinite {
                    site:
                        super::NonFiniteSite::Metadata {
                            name: said_name, ..
                        },
                } = &e
                else {
                    panic!("the site is the metadata's, got {e:?}");
                };
                assert_eq!(*said_name, doc.spoken_name(&name));
                let said = e.to_string();
                assert!(
                    said.contains(&format!(
                        "metadata \"swatch\" on the face of \"outline\" \
                         ({profile})"
                    )),
                    "{said}"
                );
            }
            other => panic!("a NaN in metadata refuses at save, got {other:?}"),
        }
    }

    /// A non-finite parameter float names the parameter and WHICH float
    /// (`FreeVar::first_non_finite`, the predicate the edit door's
    /// `NonFiniteVar` asks). No public door hands this walk a NaN —
    /// the edit door refuses one and JSON carries no such token — so
    /// the document is bent in place.
    #[test]
    fn the_save_door_names_a_non_finite_parameters_field() {
        use crate::distribution::{Distribution, DistributionField};
        use crate::doc::{DocParamField, FreeVar};
        let tol = Tol::witness();
        let doc = crate::edit::apply(
            &ProfileDoc::empty_derived("non-finite-param", tol),
            &crate::DocEdit::DeclareVar {
                name: VarName::from_static("wall"),
                def: crate::var::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.003)),
            },
            tol,
        )
        .expect("a finite parameter declares")
        .doc;
        let wall = doc.var_named("wall").expect("declared");
        let annotated = |distribution| FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.003,
            display_unit: crate::expr::UnitSym::canonical_for(Dimension::Length),
            distribution: Some(distribution),
        };
        let offset = |distribution, field| (annotated(distribution), DocParamField::Offset(field));
        for (free, field) in [
            (
                FreeVar::continuous(Dimension::Length, f64::NAN),
                DocParamField::Nominal,
            ),
            offset(
                Distribution::Normal {
                    sigma: f64::INFINITY,
                },
                DistributionField::Sigma,
            ),
            offset(
                Distribution::TruncatedNormal {
                    sigma: 0.5,
                    lo: f64::NEG_INFINITY,
                    hi: 2.0,
                },
                DistributionField::Lo,
            ),
            offset(
                Distribution::Band {
                    lo: -1.0,
                    hi: f64::INFINITY,
                },
                DistributionField::Hi,
            ),
        ] {
            let mut bent = doc.clone();
            bent.vars_mut().insert(
                wall,
                crate::var::Var::written(crate::var::WrittenDef::Free(free)),
            );
            match save(&bent, tol) {
                Err(PersistError::NonFinite {
                    site: super::NonFiniteSite::DocParam { var, field: said },
                }) => {
                    assert_eq!(var, crate::VarRef::Name(VarName::from_static("wall")));
                    assert_eq!(said, field, "the save door names the offending float");
                }
                other => panic!("a non-finite parameter refuses at save, got {other:?}"),
            }
        }
    }

    // ---- review probes (lane `carriers-rv`, PR #2797) ----

    /// A name minted by `node`, with no role path.
    fn rv_name(node: u64, kind: crate::names::EntityKind) -> crate::names::StableName {
        crate::names::StableName {
            kind,
            node: RecipeNodeId::new(0, node),
            path: Vec::new(),
        }
    }

    /// **The store half of the load door's id check**: a document
    /// whose ONLY fault is an appearance key minted by a node the mint
    /// log does not hold refuses typed, with that id named.
    ///
    /// Before this row the store half was held by nothing — dropping
    /// the whole name pass reds two rows, dropping only its `Store`
    /// arm red none. The check is reachable, not dead: no edit door
    /// writes a key the log lacks, but `SetAppearance` is the one
    /// name-carrying edit the insert door deliberately does not check
    /// (`resolve::walk_names`' match says why — an appearance name
    /// resolves at evaluation, where a miss is a typed
    /// `AppearanceLoss`), so a loaded document can hold such a key and
    /// this door is the only one that refuses it. The corruption
    /// needs in-crate reach for the same reason.
    ///
    /// The twin on the payload side is
    /// `asm_r2a_mate_solve::row6i_a_loaded_mate_head_the_mint_never_minted_is_stranded`.
    #[test]
    fn rv_an_appearance_key_read_in_a_body_the_mint_never_minted_refuses_typed() {
        let mut doc = ProfileDoc::empty_derived("rv-store-id", Tol::witness());
        assert!(
            doc.mint.log().is_empty(),
            "the empty document has minted nothing"
        );
        doc.appearance.insert(
            crate::appearance::AppearanceKey::new(
                crate::VarId::new(0, 1),
                rv_name(7, crate::names::EntityKind::Face),
            ),
            crate::appearance::AppearanceRecord::default(),
        );
        match save(&doc, Tol::witness()) {
            Err(PersistError::Snapshot(SnapshotError::NameReadNotMinted { read, .. })) => {
                assert_eq!(read, crate::VarId::new(0, 1));
            }
            other => panic!(
                "an appearance key in a body the mint never minted must refuse, got {other:?}"
            ),
        }
    }
}
