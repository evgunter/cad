//! The dispatch sites over the kernel's op doors, one per declared
//! door, and what comes back out of them.

use geom_core::{Bounds, Decide, Real, Tol};
use profile::ValidatedProfile;
use sweep::blend::BlendRefusal;
use sweep::blend::naming::BlendNaming;
use sweep::{ExtrudeError, Extruded, RevolveError, Revolved};
use topo::splitting::SplitNaming;
use topo::{
    BooleanError, BooleanNaming, BooleanResult, BooleanResultKind, DraftDoorOf, DraftError,
    GlueVerdict, ShellDoorOf, ShellError, ShellNaming, Shelled, SplitError, SplitPart, SplitResult,
    SweepStrategy, split,
};

use crate::verb::{Blend, Boolean, Draft, Extrude, Members, Revolve, Shell, Split};

/// **What a one-body verb produced**: the body, the operation's own
/// record of what it minted, and the coincidences it decided.
///
/// `R` is the door's own record type — the blends' `BlendNaming`, the
/// boolean's [`BooleanRecord`], the shell's `ShellNaming`, the draft's
/// `topo::Lineage` — moved across
/// by value and never restated, so a change INSIDE a record reaches this
/// door with no edit, and a consumer holds its family's record with
/// nothing to project and no other family to refuse. A record GROWN at
/// the top level (a new `BooleanBody` field, a new blend record beside
/// `naming`) is a compile-time visit at the door instead: a door that
/// takes its op's result apart destructures it exhaustively, and the
/// sweep doors move theirs across whole, so a grown field cannot vanish
/// in the move.
///
/// The blend doors also hand back their solid, shell and per-role face
/// lists. Those are geometry a caller who wants them reads off the door
/// directly; the lowering reads the body and the record, so those are
/// what a verb result carries.
#[derive(Debug)]
pub struct VerbOut<T: topo::AtRestPolicy, R> {
    /// The operation's output body, finished at the door that built it
    /// ([`topo::AtRestPolicy::finish`]).
    pub body: T::Finished,
    /// The operation's own record of the result.
    pub record: R,
    /// The coincidences the operation decided from values, in decision
    /// order and its operands' keys ([`topo::coincidence`]).
    pub coincidences: Vec<topo::Coincidence>,
    /// The least work factor at which the operation would have answered
    /// ([`geom_core::WorkNeed`]).
    ///
    /// **The shell is the one verb that asks a question the factor
    /// reaches**, the fit of a wall that has no exact offset. Every other
    /// verb states [`geom_core::WorkNeed::ONE`] where it answers, and one
    /// that comes to ask such a question joins its need there instead.
    pub need: geom_core::WorkNeed,
    /// What the door's gate decided of the cells it made, against the
    /// result's other solids ([`topo::MadeRead`]): empty where the door's
    /// gate does not read them. A record of the body cites a row of these
    /// by its place after [`Self::coincidences`].
    pub made: topo::MadeRead,
}

/// **The boolean's record**: the fields of the kernel's `BooleanBody`
/// beside the body and its coincidences, each the kernel's own type
/// moved across by value.
#[derive(Debug)]
pub struct BooleanRecord<T: Real> {
    /// How the result body came to be.
    pub kind: BooleanResultKind,
    /// Mint-time naming facts the naming layer consumes.
    pub naming: BooleanNaming,
    /// The face pairs the op glued on its own decision — what an n-ary
    /// union's pairwise judgement hands its fold steps.
    pub verdicts: Vec<GlueVerdict<T>>,
    /// Per result face, and per discarded face, the operand faces whose
    /// area it holds.
    pub holdings: topo::Holdings,
    /// The region each discard row of [`Self::naming`] lost.
    pub lost: topo::LostRegions<T>,
}

/// **What the split produced**: its two sides, each a body or the
/// typed empty, under ONE record — the out-type of the split door
/// ([`crate::Split::run_split`]).
///
/// It is its own out-type, per door, for the reason [`PairOut`] is:
/// a one-body consumer reads [`VerbOut::body`] without matching,
/// and widening that into "one body or two sides" would make every
/// blend consumer handle a two-sidedness its verbs cannot mean. The
/// two sides are the kernel's own [`SplitPart`]s moved across by
/// value — never a list of bodies, because which side is ABOVE is
/// the plane's own fact and a role the consumer selects by, and
/// never a single body with a side marker, because an EMPTY side is
/// a value of the split's contract (a plane that misses the material
/// on one side) and not a failure.
#[derive(Debug)]
pub struct SplitOut<T: topo::AtRestPolicy> {
    /// The material on the plane normal's side.
    pub above: SplitPart<T>,
    /// The material on the opposite side.
    pub below: SplitPart<T>,
    /// The split's mint-time naming facts — the section faces with
    /// their side, the chord-mef fragment rows and the null-edge vertex
    /// pairs.
    pub record: SplitNaming,
    /// The coincidences the split decided from values (its pinches), in
    /// the operand's keys ([`topo::coincidence`]).
    pub coincidences: Vec<topo::Coincidence>,
    /// What each side's gate decided of the cells the cut made on it, above
    /// then below ([`topo::SplitResult::made`]).
    pub made: [topo::MadeRead; 2],
}

/// **What a two-operand verb produced**: the typed empty success, or a
/// body with its record.
///
/// `Empty` exists because it is part of the boolean's contract (F8: a
/// regularized result that vanishes is a VALUE, not an error), and the
/// one-operand door does not carry it because no one-operand verb can
/// produce it — the split is per DOOR, so a blend consumer never
/// handles an emptiness its verbs cannot mean.
// Size skew vs `Empty` is inherent (same posture as `BooleanResult`).
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum PairOut<T: topo::AtRestPolicy> {
    /// The regularized result is empty.
    Empty,
    /// A real result body, finished, and its record.
    Out(VerbOut<T, BooleanRecord<T>>),
}

/// **Why a verb refused**, carrying the op door's own typed refusal
/// unaltered.
///
/// Closed with no wildcard arm (D3): the arms grow one per migrated op
/// family, and a consumer that renders refusals is forced to visit the
/// new one. The blend pair shares a single arm because the two doors
/// share one refusal vocabulary and the door itself records which verb
/// refused (`BlendRefusal::verb`).
///
/// **`T: Real`, and the scalar is the shell's.** Every other door's
/// refusal is scalar-free, and this enum was too until the shell's
/// arrived: `ShellError<T>` carries the thickness it refused, the
/// measured wall gap and the width two offsets would have needed —
/// numbers at the operand's own scalar. Carrying the scalar is what
/// lets this arm hold the door's refusal UNALTERED, which is the one
/// thing this enum promises. The alternative — a scalar-free
/// projection minted here — would be a second vocabulary for shell
/// refusals, hand-kept in a crate that owns neither end and with
/// nothing to force it to follow `ShellError`; and rendering the
/// numbers instead would mean reading brackets in this file, which is
/// exactly the abstention its `Bounds` allowlist entry rests on.
#[derive(Debug)]
pub enum VerbError<T: Real> {
    /// A blend door refused.
    Blend(BlendRefusal),
    /// The boolean pipeline refused.
    Boolean(BooleanError),
    /// A placed operand's image in the computing frame reaches past the
    /// session box (`topo::Placed::taken`).
    Placed {
        /// Which operand.
        operand: topo::Operand,
        /// The move's findings.
        findings: topo::NotFinished,
    },
    /// The extrude door refused.
    Extrude(ExtrudeError),
    /// The revolve door refused.
    Revolve(RevolveError),
    /// The split op refused.
    Split(SplitError),
    /// The shell door refused, carrying its typed refusal verbatim.
    /// Boxed: `ShellError` is the widest refusal in the channel (it
    /// nests the face-replacement door's own, which nests the fit
    /// door's), and an unboxed arm would make every `VerbError` that
    /// size.
    Shell(Box<ShellError<T>>),
    /// The draft door refused, carrying its typed refusal verbatim, its
    /// numbers at the operand's scalar as the shell's are. Boxed for the
    /// shell's reason: it nests the face-replacement door's refusal too.
    Draft(Box<DraftError<T>>),
}

impl<T: Real> VerbError<T> {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        match self {
            Self::Blend(refusal) => write!(f, "{}", read_at(refusal, at)),
            Self::Boolean(refusal) => write!(f, "{}", read_at(refusal, at)),
            Self::Placed { findings, .. } => write!(f, "{}", read_at(findings, at)),
            Self::Extrude(refusal) => write!(f, "{}", read_at(refusal, at)),
            Self::Revolve(refusal) => write!(f, "{}", read_at(refusal, at)),
            Self::Split(refusal) => write!(f, "{}", read_at(refusal, at)),
            Self::Shell(refusal) => write!(f, "{}", read_at(refusal.as_ref(), at)),
            Self::Draft(refusal) => write!(f, "{}", read_at(refusal.as_ref(), at)),
        }
    }
}

geom_brep::ended_by_write!([T: Real] VerbError<T>);

impl<T: Real> core::error::Error for VerbError<T> {}

/// **The scalar every run door runs at**: the bound set the op doors
/// it delegates to ask for, spelled once (SEAT-4, `geom_core::Real`'s
/// `Bounds` doc). Every lane scalar that has the three has this, by the
/// blanket impl; nothing here reads a bracket.
// bounds: seat-4 — SEAT-4, in the Bounds trait doc: the verb dispatch site, which decides nothing
// and reads no bracket; DoorScalar spells the five run doors' bound set once
pub trait DoorScalar: Decide + Bounds + topo::AtRestPolicy {}

// bounds: seat-4 — SEAT-4, in the Bounds trait doc: DoorScalar's blanket impl, one bound set
// spelled once
impl<T: Decide + Bounds + topo::AtRestPolicy> DoorScalar for T {}

impl<T: DoorScalar> Blend<T> {
    /// **Run this blend against its operand.**
    ///
    /// The operand comes in borrowed, never in the payload, and finished
    /// ([`topo::AtRestPolicy::Finished`]), as at [`Boolean::run_pair`]. Every
    /// check, every refusal and every minted entity is the op door's —
    /// this dispatches and re-wraps, and adds no decision of its own.
    ///
    /// # Errors
    ///
    /// [`VerbError::Blend`] carrying the door's [`BlendRefusal`]
    /// verbatim; the door's own docs
    /// (`sweep::blend::build::fillet_edges`,
    /// `sweep::blend::build::chamfer_edges`) enumerate the cases.
    pub fn run(
        &self,
        operand: &T::Finished,
        tol: Tol,
    ) -> Result<VerbOut<T, BlendNaming>, VerbError<T>> {
        let blended = match self {
            Self::Fillet { edges, radius } => {
                sweep::blend::build::fillet_edges(operand, edges, *radius, tol)
            }
            Self::Chamfer { edges, distance } => {
                sweep::blend::build::chamfer_edges(operand, edges, *distance, tol)
            }
        }
        .map_err(VerbError::Blend)?;
        // Exhaustive destructure, deliberately: a field grown onto
        // `Blended` breaks this door at compile time, so whether it rides
        // in the verb result is decided here instead of by omission. The
        // solid, shell and per-role face lists stay on the op door.
        let sweep::blend::build::Blended {
            body,
            shells: _,
            blend_faces: _,
            corner_faces: _,
            band_faces: _,
            naming,
            coincidences,
            made,
        } = blended;
        Ok(VerbOut {
            body,
            record: naming,
            coincidences,
            need: geom_core::WorkNeed::ONE,
            made,
        })
    }
}

impl<T: DoorScalar> Blend<T> {
    /// **What builds in this blend's place**, on `refused`, the refusal
    /// [`Self::run`] gave it over `operand`: the op door's own search
    /// (`sweep::blend::build::what_builds`), its own question because it
    /// builds blends to answer it. A size stated is a short number of
    /// `unit`. `stop` is read before each build.
    pub fn what_builds(
        &self,
        operand: &T::Finished,
        unit: geom_core::quantity::LengthUnit,
        refused: BlendRefusal,
        tol: Tol,
        stop: impl Fn() -> bool,
    ) -> BlendRefusal {
        let (Self::Fillet {
            edges,
            radius: size,
        }
        | Self::Chamfer {
            edges,
            distance: size,
        }) = self;
        sweep::blend::build::what_builds(operand, edges, (*size, unit), refused, tol, stop)
    }
}

impl Boolean {
    /// **Run this boolean against its operands.**
    ///
    /// Both bodies come in borrowed, in operand order, finished
    /// ([`topo::AtRestPolicy::Finished`]: the door's operands are finished
    /// bodies, and the result it hands back is one too), each where it
    /// stands ([`topo::Placed`]: a body alone is in the computing frame),
    /// and the door moves each one not in it ([`topo::boolean_placed`]). `sweep` is the
    /// candidate-generation strategy — a property of the RUN, not of
    /// the operation (both strategies produce bit-identical results;
    /// the kernel's differential suite pins it), which is why it rides
    /// beside the tolerance witness here instead of in the payload.
    ///
    /// # Errors
    ///
    /// [`VerbError::Boolean`] carrying the pipeline's [`BooleanError`]
    /// verbatim (`topo::boolean_op_with` enumerates the cases);
    /// [`VerbError::Placed`] where an operand's image past the session
    /// box refuses its move, naming which.
    ///
    /// The run comes back with the two operands it read, each in the
    /// computing frame (`topo::PairTaken`), which a namer that compares
    /// the result's geometry with an operand's reads.
    pub fn run_pair<'p, F: topo::FinishedBody>(
        &self,
        a: impl Into<topo::Placed<'p, F>>,
        b: impl Into<topo::Placed<'p, F>>,
        sweep: SweepStrategy,
        tol: Tol,
    ) -> Result<PlacedPairOut<'p, F>, VerbError<F::Scalar>>
    where
        F::Scalar: DoorScalar,
    {
        let Self { op } = self;
        let (result, read) =
            topo::boolean_placed(*op, (a.into(), b.into()), sweep, tol).map_err(|refusal| {
                match refusal {
                    topo::PlacedBooleanError::Placed { operand, findings } => {
                        VerbError::Placed { operand, findings }
                    }
                    topo::PlacedBooleanError::Boolean(error) => VerbError::Boolean(error),
                }
            })?;
        let out = match result {
            BooleanResult::Empty => PairOut::Empty,
            BooleanResult::Body(bb) => {
                // Exhaustive destructure, deliberately: a field
                // grown onto `BooleanBody` breaks this door at
                // compile time instead of silently vanishing
                // in a field-by-field move.
                let topo::BooleanBody {
                    body,
                    kind,
                    naming,
                    coincidences,
                    verdicts,
                    holdings,
                    lost,
                    // No contact, so no record of the result's: an n-ary
                    // run's steps read a judgement's.
                    parted: _,
                    // A pair's crossings are read at the vertices its
                    // result holds; only an n-ary run's judgements are
                    // asked at another body's.
                    dissolved: _,
                    // Read by the door that ran it, which refuses an
                    // overlap of two solids that a union joined.
                    joined: _,
                } = bb;
                PairOut::Out(VerbOut {
                    body,
                    record: BooleanRecord {
                        kind,
                        naming,
                        verdicts,
                        holdings,
                        lost,
                    },
                    coincidences,
                    need: geom_core::WorkNeed::ONE,
                    made: topo::MadeRead::default(),
                })
            }
        };
        let topo::PairTaken { a, b } = read;
        Ok(PlacedPairOut { out, a, b })
    }
}

/// **What [`Boolean::run_pair`] returns**: the pair's outcome and the two
/// operands it read, each in the computing frame (`topo::PairTaken`).
#[derive(Debug)]
pub struct PlacedPairOut<'p, F: topo::FinishedBody> {
    /// The pair's outcome.
    pub out: PairOut<F::Scalar>,
    /// `a` as the pair read it.
    pub a: std::borrow::Cow<'p, F>,
    /// `b` as the pair read it.
    pub b: std::borrow::Cow<'p, F>,
}

impl Members {
    /// **Run this union, intersect or cut over its members**, in list order,
    /// each its body and its rank (`topo::NaryPlaced`).
    ///
    /// The bodies come in borrowed, finished and placed, as at
    /// [`Boolean::run_pair`] (`topo::nary_placed` moves each one not in
    /// the computing frame). What comes back is the kernel's own run
    /// (`topo::NaryRun`): every judgement and every fold step, each a
    /// pair boolean's body and record, which a consumer names from, and
    /// how the operation ended, with the members it read in its computing
    /// frame (`topo::NaryTaken`). A refusal is carried there verbatim
    /// (`NaryEnd::Refused`), after what ran before it.
    ///
    /// # Errors
    ///
    /// The first member whose image past the session box refuses its
    /// move, by its place, with the box's finding.
    pub fn run_members<'m, T: DoorScalar>(
        &self,
        members: &[topo::NaryPlaced<'m, T>],
        sweep: SweepStrategy,
        tol: Tol,
    ) -> topo::NaryPlacedRun<'m, T> {
        let Self { op, apart } = self;
        topo::nary_placed(*op, members, apart, sweep, tol)
    }
}

impl<T: DoorScalar> Extrude<T> {
    /// **Run this extrude against its operand profile.**
    ///
    /// The validated profile comes in BORROWED, never in the payload:
    /// it is the thing operated on, and a declaration owning a clone
    /// of it is what the operand rule exists to prevent.
    ///
    /// What comes back is the door's whole bundle, not a [`VerbOut`]:
    /// the bundle IS the record, its body a field of it, and the
    /// extrude's emitter reads the whole — so a consumer takes the body
    /// out after naming, and nothing is restated by splitting it here.
    ///
    /// # Errors
    ///
    /// [`VerbError::Extrude`] carrying the door's own typed refusal
    /// verbatim (`sweep::extrude` enumerates the cases).
    pub fn run_profile(
        &self,
        operand: &ValidatedProfile<T>,
        tol: Tol,
    ) -> Result<Extruded<T>, VerbError<T>> {
        let Self { distance, slide } = self;
        let extrusion = sweep::Extrusion::Distance {
            depth: *distance,
            side: sweep::ExtrudeSide::Along,
            slide: *slide,
        };
        sweep::extrude(operand, extrusion, tol).map_err(VerbError::Extrude)
    }
}

impl<T: DoorScalar> Revolve<T> {
    /// **Run this revolve against its operand profile**, borrowed as at
    /// [`Extrude::run_profile`], and for its reason the door's whole
    /// bundle comes back.
    ///
    /// # Errors
    ///
    /// [`VerbError::Revolve`] carrying the door's own typed refusal
    /// verbatim (`sweep::revolve` enumerates the cases).
    pub fn run_profile(
        &self,
        operand: &ValidatedProfile<T>,
        tol: Tol,
    ) -> Result<Revolved<T>, VerbError<T>> {
        let Self { axis, revolution } = self;
        sweep::revolve(operand, *axis, *revolution, tol).map_err(VerbError::Revolve)
    }
}

impl<T: DoorScalar> Split<T> {
    /// **Run this split against its operand body.**
    ///
    /// The operand comes in borrowed, never in the payload, and finished
    /// ([`topo::AtRestPolicy::Finished`]), as at [`Boolean::run_pair`]; what differs is what
    /// comes back. A split hands back TWO sides, each a body or the typed
    /// empty, and the one-body out-type cannot carry them — so this is
    /// the split's own door
    /// with its own out-type ([`SplitOut`]). Every decision, the pinch's
    /// copies included, is the kernel door's, reached here unchanged:
    /// this dispatches and re-wraps, and adds no decision of its own.
    ///
    /// # Errors
    ///
    /// [`VerbError::Split`] carrying the door's [`SplitError`]
    /// verbatim (`topo::split` enumerates the cases — every stage's
    /// typed refusal passed through whole).
    pub fn run_split(&self, operand: &T::Finished, tol: Tol) -> Result<SplitOut<T>, VerbError<T>> {
        // Exhaustive destructure, deliberately: a field grown onto
        // `SplitResult` breaks this door at compile time instead of
        // silently vanishing in the move.
        let SplitResult {
            above,
            below,
            naming,
            coincidences,
            made,
        } = split(operand, &self.plane, tol).map_err(VerbError::Split)?;
        Ok(SplitOut {
            above,
            below,
            record: naming,
            coincidences,
            made,
        })
    }
}

impl<T: DoorScalar> Shell<T> {
    /// **Run this shell against its operand body**, through
    /// the certified door the caller hands in.
    ///
    /// The DOOR is what says the scalar may certify. `topo::shell_open`
    /// validates what it built and the `+V` invariant of that
    /// validation is a certified claim, so a
    /// [`topo::ShellDoor`] has one constructor
    /// ([`topo::ShellDoor::certified`]) and it is bounded on
    /// `CertifiedPolicy + CertifiedBounds`: holding the value IS
    /// the right, and passing it here is how this door asks for more
    /// of the scalar than the rest of the vocabulary does without
    /// asking it of every other door on this block. The one seam that
    /// answers it per scalar is
    /// [`topo::AtRestPolicy::shell_door`]; a caller that gets
    /// [`None`] there has nothing to pass and refuses typed where it
    /// stands, so there is no run-time arm here for the absence.
    ///
    /// The operand comes in borrowed, never in the payload, and finished
    /// ([`topo::AtRestPolicy::Finished`]). An `open` of `None` is the
    /// sealed hollow, which is the kernel door's own contract and not a
    /// case decided here.
    /// Every check, every refusal and every minted entity is the
    /// door's — this dispatches and re-wraps, and adds no decision of
    /// its own; the tolerance witness travels down unaltered and no
    /// number is derived from it here. `allowance` is what the call lets
    /// a wall's fit spend, and travels down the same way.
    ///
    /// # Errors
    ///
    /// [`VerbError::Shell`] carrying the door's [`ShellError`] verbatim
    /// (`topo::shell_open` enumerates the cases — the band derivation,
    /// the thickness gate, the wall-clearance gate, the per-face offset
    /// refusals, the designation gates and a result that does not
    /// validate).
    pub fn run_shell(
        &self,
        operand: &T::Finished,
        tol: Tol,
        allowance: geom_core::WorkAllowance,
        door: T::ShellDoor,
    ) -> Result<VerbOut<T, ShellNaming>, VerbError<T>> {
        let Self { thickness, open } = self;
        // Exhaustive destructure, deliberately: a field grown onto
        // `Shelled` breaks this door at compile time instead of
        // silently vanishing in the move.
        let Shelled {
            body,
            naming,
            need,
            made,
        } = door
            .open(operand, *thickness, open.as_ref(), tol, allowance)
            .map_err(|error| VerbError::Shell(Box::new(error)))?;
        Ok(VerbOut {
            body,
            record: naming,
            // The shell's offsets glue nothing a margin decided.
            coincidences: Vec::new(),
            need,
            made,
        })
    }
}

impl<T: DoorScalar> Draft<T> {
    /// **Run this draft against its operand body**, through the certified
    /// door the caller hands in, as [`Shell::run_shell`] does and for its
    /// reason: `topo::draft_faces` finishes what it built with a certified
    /// claim. The one seam that answers the door is
    /// [`topo::AtRestPolicy::draft_door`].
    ///
    /// The record is the door's lineage. A draft mints nothing and every
    /// cell keeps its key, so there is no birth row in it.
    ///
    /// # Errors
    ///
    /// [`VerbError::Draft`] carrying the door's [`DraftError`] verbatim
    /// (`topo::draft_faces` enumerates the cases).
    pub fn run_draft(
        &self,
        operand: &T::Finished,
        tol: Tol,
        door: T::DraftDoor,
    ) -> Result<VerbOut<T, topo::Lineage>, VerbError<T>> {
        let Self { walls, draft } = self;
        let drafted = door
            .draft(operand, walls, *draft, tol)
            .map_err(|error| VerbError::Draft(Box::new(error)))?;
        let record = drafted.lineage();
        Ok(VerbOut {
            body: drafted.body,
            record,
            // A draft turns planes and glues nothing.
            coincidences: Vec::new(),
            need: geom_core::WorkNeed::ONE,
            made: drafted.made,
        })
    }
}
