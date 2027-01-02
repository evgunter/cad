//! **The structure record**: the discrete decisions one elaboration
//! made, named so another scalar can consume them instead of remaking
//! them.
//!
//! # What a structure record is for
//!
//! Elaborating a profile program splits cleanly in two. Almost
//! everything in it is CONTINUOUS — tangent-fit solves, arc-carrier
//! boundaries, bulges, the arrival family — and is already scalar-
//! generic, so an interval lane can evaluate it and enclose the answer.
//! A small, enumerable remainder is DISCRETE: which derived corner the
//! gates admit, which surviving fillet candidate the selection ladder
//! ranks first, which way a fit classifies, which way a loop is
//! traversed, which loop is the outer one. Those choices are
//! structure, and structure is selected ONCE, at `f64`, identically for
//! every lane — the alternative is two lanes describing two different
//! solids and calling the disagreement a tolerance.
//!
//! The record is what makes "once" enforceable rather than hoped for.
//! An `f64` pass emits it; a lane pass consumes it and re-verifies
//! every entry at its own scalar. Agreement proceeds. An entry the lane
//! cannot classify aborts typed — the cue to bisect the parameter box,
//! never a silent keep-the-nominal-structure. An entry the lane
//! classifies DEFINITELY otherwise refuses typed and names the flipped
//! decision: the binding provably left the nominal's structure, which
//! is a real answer about the geometry and not an error to smooth over.
//!
//! The selection ladder is the sharpest case and the reason the record
//! carries an index rather than a rule. `fillet_select`'s own docs
//! state that in a hairline-asymmetric lens two lanes may legally pick
//! DIFFERENT pockets, because both candidates are valid fillets of the
//! authored legs — so re-running the ladder at a second scalar is not a
//! check, it is a second, independent choice. A guided pass therefore
//! never ranks: it takes the recorded index, having first verified that
//! the joint space it indexes into still has the same shape.
//!
//! # What it is NOT
//!
//! A derived value: rebuilt on demand beside the geometry it describes,
//! content-keyed with everything else, and never persisted. Nothing
//! here is a cache of numbers — every field is a decision, and the
//! coordinates the decision was made about live in the loop.

use geom_core::{ArcSweep, Indeterminate, Real, Sign};

use crate::gate::{Escalation, Gate};

use crate::validate::LoopRole;

/// What the corner gates made of one derived corner.
///
/// The two gates run in a fixed order and short-circuit, so a refusal
/// names the gate that stopped the corner rather than a pair of signs:
/// the arrival gate is not evaluated at all once the incoming gate has
/// rejected, and a record that claimed a value for it would be
/// inventing one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerGate {
    /// Both gates admitted the corner; its candidates entered the joint
    /// space.
    Admitted,
    /// The corner is not strictly ahead of the incoming side's anchor.
    RefusedAdvance,
    /// The corner is not strictly behind the arrival side's anchor.
    RefusedReach,
}

impl core::fmt::Display for CornerGate {
    /// The outcome as prose — the one spelling a user-facing message
    /// uses, so a rendered gate never leans on `Debug`.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Admitted => "admitted",
            Self::RefusedAdvance => "refused (corner not ahead of the incoming anchor)",
            Self::RefusedReach => "refused (corner not behind the arrival anchor)",
        })
    }
}

/// One fillet resolution's discrete decisions.
///
/// A line×line fillet derives its single corner from the carrier pair
/// directly and never enumerates alternatives, so `corners` is empty
/// and `survivors` is one; the fit signs are the whole record. An
/// arc-carrier fillet enumerates 0, 1 or 2 corners, gates each, and
/// ranks the surviving (corner, candidate) pairs — the shape the two
/// remaining fields describe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilletDecision {
    /// Per derived corner, in the carrier pair's fixed enumeration
    /// order, what the gates made of it.
    pub corners: Vec<CornerGate>,
    /// How many survivors the flattened (corner, candidate) list held.
    ///
    /// Recorded because it is what makes `candidate` mean anything: an
    /// index into a differently-shaped list addresses a different
    /// construction, so a guided pass verifies the shape before it
    /// honours the index.
    pub survivors: usize,
    /// The winner's index into that flattened list.
    pub candidate: usize,
    /// The incoming side's fit classification.
    pub fit_in: Sign,
    /// The arrival side's fit classification.
    pub fit_out: Sign,
}

/// The segments one authored step drew: a half-open range of
/// PRE-CANONICAL segment indices, in the chain the replay emitted.
///
/// The segments a step drew are the pieces it owns (names README N1,
/// "One namer: the walk's schedule"), wherever the walk fills them. A
/// step is not one segment. An entry verb and a binder own none; a
/// fillet owns its run in and its arc, though the step that resolves
/// its corner fills them; a complete-loop carrier form owns the whole
/// loop. The range is contiguous because the walk fills a step's pieces
/// together, at one step, in emission order.
///
/// `start <= end` always: the fields are private and
/// [`StepSpan::new`] is the only constructor, so a backwards span
/// cannot be built at all rather than being papered over where it is
/// read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepSpan {
    /// The first segment index this step produced.
    start: usize,
    /// One past the last — equal to `start` where the step produced no
    /// segment at all.
    end: usize,
}

impl StepSpan {
    /// The span `start..end`.
    ///
    /// # Panics
    ///
    /// If `end < start`. A backwards span is not a shape this type
    /// admits: every reader below then takes `end - start` and
    /// `start..end` at face value, and a caller that could produce one
    /// has a broken derivation rather than an empty step. The fields
    /// are private so this is the only way in.
    #[must_use]
    pub fn new(start: usize, end: usize) -> Self {
        assert!(
            start <= end,
            "a step's segment span runs forwards: {start}..{end} does not"
        );
        Self { start, end }
    }

    /// The first segment index this step produced.
    #[must_use]
    pub fn start(&self) -> usize {
        self.start
    }

    /// One past the last — equal to [`StepSpan::start`] where the step
    /// produced no segment.
    #[must_use]
    pub fn end(&self) -> usize {
        self.end
    }

    /// How many segments the step produced.
    #[must_use]
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Whether the step produced no segment.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.end == self.start
    }

    /// The segment indices, ascending.
    pub fn iter(&self) -> impl Iterator<Item = usize> + use<> {
        self.start..self.end
    }
}

impl core::fmt::Display for StepSpan {
    /// The span as prose — the spelling a user-facing message uses, so
    /// a rendered span never leans on `Debug`. An empty span says so in
    /// words: a printed `3..3` reads as a range rather than as nothing.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.is_empty() {
            f.write_str("no segment")
        } else if self.len() == 1 {
            write!(f, "segment {}", self.start)
        } else {
            write!(f, "segments {}..{}", self.start, self.end)
        }
    }
}

/// Which of an authored step's radius arguments drew an arc.
///
/// A step holds up to three: a fused verb authors an incoming arc
/// carrier, the fillet it opens, and an arrival arc carrier, each from
/// its own argument. The role is what separates them, and it is
/// profile-side vocabulary — a document layer that addresses arguments
/// by name translates it at its own end rather than this crate growing
/// that vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadiusRole {
    /// The fillet's own radius (`fillet(r)`, and the `r` of every fused
    /// verb).
    Fillet,
    /// The INCOMING arc spec's carrier radius — a plain arc leg's, or
    /// the arc a fused verb authors before its fillet.
    Carrier,
    /// The ARRIVAL arc spec's carrier radius (`fillet_arc`'s spec,
    /// `arc_fillet_arc`'s spec₂).
    Carrier2,
}

impl RadiusRole {
    /// Every role the vocabulary declares, declaration order.
    ///
    /// The anchor a coverage census reads, exactly as [`crate::Verb`]'s
    /// and [`crate::ArcMode`]'s are: a role the vocabulary gains is in
    /// this list the moment the match below is made total again, so a
    /// census over it cannot fall behind the record.
    pub const ALL: [RadiusRole; 3] = [Self::Fillet, Self::Carrier, Self::Carrier2];
}

impl core::fmt::Display for RadiusRole {
    /// The role as prose — the spelling a user-facing message uses, so
    /// a rendered role never leans on `Debug`.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Fillet => "fillet",
            Self::Carrier => "incoming carrier",
            Self::Carrier2 => "arrival carrier",
        })
    }
}

/// **Which of `owner`'s radius arguments drew its piece `role`**, if
/// one did: a fillet's arc its own radius; a fused verb's run in, and
/// an `arc_to`'s leg, the incoming spec's where that spec authors a
/// radius ([`crate::ArcData::carries_radius`]); a fused verb's run out
/// the arrival spec's where that one does. A bulge, a through-point, a
/// centre or an end along the heading authors its carrier from no
/// radius, so its arc has no address.
#[must_use]
pub(crate) fn radius_role<T: Real>(owner: &crate::Step<T>, role: PieceRole) -> Option<RadiusRole> {
    use crate::Step as S;
    match (owner, role) {
        (
            S::Fillet { .. }
            | S::FilletArc { .. }
            | S::ArcFillet { .. }
            | S::ArcFilletArc { .. }
            | S::FilletOne(_),
            PieceRole::Arc,
        ) => Some(RadiusRole::Fillet),
        (S::ArcTo(spec), PieceRole::Leg)
        | (
            S::ArcFillet { spec, .. }
            | S::ArcFilletArc { spec, .. }
            | S::FilletOne(crate::Rounding::OffArc { from: spec, .. }),
            PieceRole::RunIn,
        ) if spec.carries_radius() => Some(RadiusRole::Carrier),
        (S::FilletArc { spec, .. } | S::ArcFilletArc { spec2: spec, .. }, PieceRole::RunOut)
            if spec.carries_radius() =>
        {
            Some(RadiusRole::Carrier2)
        }
        (
            S::FilletOne(
                crate::Rounding::OntoArc {
                    to: crate::ArcArrival::Radius { .. },
                    ..
                }
                | crate::Rounding::OffArc {
                    to: crate::FilletTo::Arc(crate::ArcArrival::Radius { .. }),
                    ..
                },
            ),
            PieceRole::RunOut,
        ) => Some(RadiusRole::Carrier2),
        _ => None,
    }
}

/// **Which segment one authored radius drew.**
///
/// A radius draws a piece of the step that authors it, but a step can
/// hold up to three radii and own as many arcs, or own a straight run
/// beside its arc. So a step's span alone cannot say which radius drew
/// which segment, and this says it: the authored step whose radius
/// argument drew the arc, which of that step's radius roles it was, and
/// the segment the arc IS.
///
/// `segment` is a PRE-CANONICAL index, the numbering [`StepSpan`] uses:
/// segment `k` leaves vertex `k` of the chain the replay emitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadiusEmission {
    /// The authored step holding the radius argument, in program order.
    pub step: usize,
    /// Which of that step's radius arguments it was.
    pub role: RadiusRole,
    /// The segment the arc that radius drew occupies.
    pub segment: usize,
}

impl core::fmt::Display for RadiusEmission {
    /// The emission as prose, in the vocabulary of its own parts — a
    /// refusal that reports two of these is read by a person.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "step {}'s {} radius drew segment {}",
            self.step, self.role, self.segment
        )
    }
}

/// **Which of its step's pieces a segment is** — the role half of a
/// profile piece's name (`crates/editor-core/src/names/README.md`, "N1,
/// the profile pieces").
///
/// Each verb draws from a fixed list:
///
/// - a verb that draws one segment draws its [`PieceRole::Leg`];
/// - a fillet — `fillet(r)` and the fused verbs alike — draws its
///   [`PieceRole::RunIn`] and its [`PieceRole::Arc`], a fused verb's
///   authored incoming arc being its run in; a fused verb that authors
///   its arrival arc (`fillet_arc`, `arc_fillet_arc`) also draws that
///   arc as its [`PieceRole::RunOut`]. A straight arrival's run is the
///   segment of the step that draws it;
/// - `fillet_one` draws the same three, its run out straight or an arc,
///   and none where it arrives `along` a line, which ends at its arc;
/// - a complete-loop form (`circle`, `circle_split`, `rectangle`) draws
///   [`PieceRole::Piece`] `k` for its segment `k`, and so does a
///   section a kernel door builds rather than an author (a tube's).
///
/// The one role type: the name vocabulary (`editor_core::names`)
/// re-exports it, and its `Display` is the one spelling a user reads.
///
/// A role the values do not draw has no segment: a run that a `Zero`
/// fit suppresses, say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PieceRole {
    /// The one segment a single-segment verb draws.
    Leg,
    /// The run into a fillet: the trimmed incoming side.
    RunIn,
    /// A fillet's own arc.
    Arc,
    /// The run out of a fillet whose step writes where its arrival ends:
    /// the trimmed arrival side.
    RunOut,
    /// Piece `k` of a complete-loop form, or of a section a
    /// kernel door builds.
    Piece(u32),
}

impl core::fmt::Display for PieceRole {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Leg => f.write_str("leg"),
            Self::RunIn => f.write_str("run in"),
            Self::Arc => f.write_str("arc"),
            Self::RunOut => f.write_str("run out"),
            Self::Piece(k) => write!(f, "piece {k}"),
        }
    }
}

/// How many pieces a `circle` draws: it is drawn as the `circle_split`
/// with `n = 2`, two semicircles split at the circle's `±x` points. The
/// circle's lowering builds its vertex table at this length.
pub const CIRCLE_PIECES: u32 = 2;

/// How many pieces an `ellipse` draws: the one full turn at one vertex.
pub const ELLIPSE_PIECES: u32 = 1;

/// How many pieces a `rectangle` draws: its four sides, bottom, right,
/// top and left, from the lower-left corner.
pub const RECTANGLE_PIECES: u32 = 4;

/// **How many indexed pieces a step of `verb` draws**, `n` being a
/// `circle_split`'s count (read for that verb alone): [`CIRCLE_PIECES`]
/// for `circle`, `n` for `circle_split`, [`ELLIPSE_PIECES`] for
/// `ellipse`, [`RECTANGLE_PIECES`] for `rectangle`, and `0` for every verb whose
/// roles are not indexed. The one derivation the replay's role check
/// and an authored step's address both read.
#[must_use]
pub fn carrier_pieces(verb: crate::Verb, n: usize) -> u32 {
    match verb {
        crate::Verb::Circle => CIRCLE_PIECES,
        // `circle_split` refuses a count past `u32` at construction
        // (`PathError::CircleSplitCount`), so no step holds one.
        crate::Verb::CircleSplit => u32::try_from(n).unwrap_or(u32::MAX),
        crate::Verb::Ellipse => ELLIPSE_PIECES,
        crate::Verb::Rectangle => RECTANGLE_PIECES,
        _ => 0,
    }
}

impl<T: Real> crate::Step<T> {
    /// How many indexed pieces this step draws ([`carrier_pieces`]).
    #[must_use]
    pub fn pieces(&self) -> u32 {
        let n = match self {
            Self::CircleSplit { n, .. } => *n,
            _ => 0,
        };
        carrier_pieces(self.verb(), n)
    }
}

/// **The roles a verb's steps may draw** — one list per verb
/// ([`RoleList::of`]), the lists [`PieceRole`] describes.
///
/// It is what the replay draws, stated per verb: every closed chain
/// and complete-loop form checks its per-segment pieces against it
/// ([`ReplayStructure::check_role_lists`]), so a verb whose emission
/// claims a role its list lacks fails at its first replay. The doors
/// that spell a piece from an authored step check it, and an authoring
/// surface's per-role accessors are generated from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoleList {
    /// A verb that only binds a point, a direction or a junction draws
    /// nothing.
    Bind,
    /// A verb that draws one segment draws its [`PieceRole::Leg`].
    Leg,
    /// A fillet whose arrival a later step draws (`fillet`,
    /// `arc_fillet`) draws [`PieceRole::RunIn`] and [`PieceRole::Arc`].
    Fillet,
    /// A fillet whose step authors its arrival arc (`fillet_arc`,
    /// `arc_fillet_arc`) draws [`PieceRole::RunIn`], [`PieceRole::Arc`]
    /// and that arc as its [`PieceRole::RunOut`].
    AuthoredArrival,
    /// A complete-loop form draws [`PieceRole::Piece`] `k` for each `k`
    /// below its piece count ([`carrier_pieces`]).
    Carrier,
}

impl RoleList {
    /// Every list, in declaration order. That it is exactly the lists
    /// [`RoleList::of`] answers for [`crate::Verb::ALL`] is pinned by
    /// `tests/path_program.rs`.
    pub const ALL: [Self; 5] = [
        Self::Bind,
        Self::Leg,
        Self::Fillet,
        Self::AuthoredArrival,
        Self::Carrier,
    ];

    /// The list `verb`'s steps draw from. A step's own is
    /// [`crate::StepForm::roles`], which its written form can narrow.
    #[must_use]
    pub const fn of(verb: crate::Verb) -> Self {
        use crate::Verb as V;
        match verb {
            V::Start | V::At | V::Angle | V::Toward | V::Tangent | V::Cusp | V::Turn => Self::Bind,
            V::Line
            | V::LineTo
            | V::LineToCoordinate
            | V::ArcTo
            | V::EllipseTo
            | V::ArcOnto
            | V::FarEndTo
            | V::CloseTo => Self::Leg,
            V::Fillet | V::ArcFillet => Self::Fillet,
            V::FilletArc | V::ArcFilletArc | V::FilletOne => Self::AuthoredArrival,
            V::Circle | V::CircleSplit | V::Ellipse | V::Rectangle => Self::Carrier,
        }
    }

    /// The list's roles that are not indexed, in drawing order: empty
    /// for [`RoleList::Bind`], and for [`RoleList::Carrier`], whose
    /// roles are [`PieceRole::Piece`] `k`.
    #[must_use]
    pub const fn named(self) -> &'static [PieceRole] {
        match self {
            Self::Bind | Self::Carrier => &[],
            Self::Leg => &[PieceRole::Leg],
            Self::Fillet => &[PieceRole::RunIn, PieceRole::Arc],
            Self::AuthoredArrival => &[PieceRole::RunIn, PieceRole::Arc, PieceRole::RunOut],
        }
    }

    /// Whether a step on this list may draw `role`, where `pieces` is
    /// the step's piece count if it is a carrier form (read by
    /// [`RoleList::Carrier`] alone).
    #[must_use]
    pub fn admits(self, role: PieceRole, pieces: u32) -> bool {
        match (self, role) {
            (Self::Carrier, PieceRole::Piece(k)) => k < pieces,
            _ => self.named().contains(&role),
        }
    }
}

/// **The piece one segment is**: the authored step that owns it, in
/// program order, and which of that step's roles it plays. The walk's
/// schedule names every piece (`crate::path::Schedule`); a replay fills
/// those it draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Piece {
    /// The authored step, in program order.
    pub step: usize,
    /// Which of that step's pieces.
    pub role: PieceRole,
}

impl core::fmt::Display for Piece {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "step {}'s {}", self.step, self.role)
    }
}

/// The structure one replay selected, for one loop: its fillet
/// resolutions in the order the program reached them, which
/// segments each authored step became, and which segment each
/// authored radius drew.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplayStructure {
    /// The fillet resolutions, in resolution order.
    pub fillets: Vec<FilletDecision>,
    /// How many authored steps the record covers: the length of the
    /// program it was recorded from. Which segments each step drew is
    /// read off `pieces` ([`ReplayStructure::owned`],
    /// [`ReplayStructure::spans`]).
    pub step_count: usize,
    /// Every arc an authored radius drew, in segment order: each drawn
    /// piece some radius argument of its owner draws ([`radius_role`]).
    /// An arc no radius argument authored (a bulge, a through-point, a
    /// centre, an end along the heading) contributes no entry: there is no address to name.
    ///
    /// Not the same fact as `Core`'s fillet-arc list: that one is a
    /// close-time tangency re-read keyed by vertex, this is the
    /// authored ADDRESS of every radius-drawn arc.
    pub radii: Vec<RadiusEmission>,
    /// **The piece each segment is**, per PRE-CANONICAL segment: the
    /// schedule's pieces this pass drew, in order (see [`Piece`]).
    pub pieces: Vec<Piece>,
}

impl ReplayStructure {
    /// **The segments step `step` drew**: those whose piece it owns
    /// (names README N1, "The edges a step drew are the pieces it
    /// owns"), ascending. None for a step that owns no drawn piece.
    pub fn owned(&self, step: usize) -> impl Iterator<Item = usize> + '_ {
        self.pieces
            .iter()
            .enumerate()
            .filter(move |(_, piece)| piece.step == step)
            .map(|(segment, _)| segment)
    }

    /// **Per authored step, the span of segments it owns**, read off
    /// `pieces` in one pass. A step that owns no drawn piece has an
    /// empty span where the step before it ended.
    ///
    /// `None` where `pieces` names a step past `step_count`, or lays one
    /// step's pieces apart. A replay records neither: the walk fills an
    /// owner's pieces together, at one step.
    #[must_use]
    pub fn spans(&self) -> Option<Vec<StepSpan>> {
        let mut owned: Vec<Option<StepSpan>> = vec![None; self.step_count];
        for (segment, piece) in self.pieces.iter().enumerate() {
            let span = owned.get_mut(piece.step)?;
            *span = Some(match *span {
                None => StepSpan::new(segment, segment + 1),
                Some(run) if run.end() == segment => StepSpan::new(run.start(), segment + 1),
                Some(_) => return None,
            });
        }
        let mut end = 0;
        Some(
            owned
                .into_iter()
                .map(|span| {
                    let span = span.unwrap_or(StepSpan::new(end, end));
                    end = span.end();
                    span
                })
                .collect(),
        )
    }

    /// **Every piece this record names is on its step's role list**
    /// ([`RoleList`]) in `program`, the steps it was recorded from.
    ///
    /// # Panics
    ///
    /// When one is not: the emission claimed a role its verb's list
    /// lacks, or named a step past the program. Both are kernel bugs
    /// in the emission, not refusals of an author's program.
    pub fn check_role_lists<T: Real>(&self, program: &[crate::Step<T>]) {
        for piece in &self.pieces {
            let Some(step) = program.get(piece.step) else {
                unreachable!(
                    "the replay named {piece}, but the program has {} steps",
                    program.len()
                )
            };
            let roles = step.form().roles();
            assert!(
                roles.admits(piece.role, step.pieces()),
                "the replay drew {piece}, a role `{}`'s list ({roles:?}) does not hold",
                step.verb()
            );
        }
    }

    /// The record of a COMPLETE-LOOP form (`circle`, `circle_split`,
    /// `rectangle`): its one step `form` fills every piece its schedule
    /// names, all drawn, and resolves no fillet.
    ///
    /// `radii` is empty and that is not an omission: a circle form's
    /// whole boundary is one arc carrier at the loop's one radius, so
    /// the answer is per LOOP and needs no per-segment address, and a
    /// rectangle draws no arc — the shape this record exists for is the
    /// chain, where two segments of one loop are drawn at two different
    /// radii.
    ///
    /// # Errors
    ///
    /// [`crate::PathError::ScheduleDisagrees`] where the walk refuses the
    /// form, which its kernel refused first, or the loop's `segments`
    /// are not its schedule's pieces.
    pub(crate) fn carrier<T: Real>(
        form: crate::StepForm,
        segments: usize,
    ) -> Result<Self, crate::PathError<T>> {
        let schedule = carrier_schedule(form)?;
        let Filled { pieces, .. } = read_off::<T>(&schedule, &vec![true; segments], &[])?;
        Ok(Self {
            fillets: Vec::new(),
            step_count: schedule.len(),
            radii: Vec::new(),
            pieces,
        })
    }
}

/// **The schedule of a complete-loop form's one step**.
///
/// # Errors
///
/// [`crate::PathError::ScheduleDisagrees`] where the walk refuses it:
/// the form's own kernel refused that first.
pub(crate) fn carrier_schedule<T: Real>(
    form: crate::StepForm,
) -> Result<crate::Schedule, crate::PathError<T>> {
    crate::chain_shape(&[form])
        .map(|shape| shape.schedule)
        .map_err(|fault| crate::PathError::ScheduleDisagrees {
            site: "a complete-loop form its walk refuses",
            walk: Some(fault),
        })
}

/// **What a replay filled**: every arc an authored radius drew, and the
/// piece each segment is ([`ReplayStructure`]'s fields of the same
/// names).
pub(crate) struct Filled {
    pub(crate) radii: Vec<RadiusEmission>,
    pub(crate) pieces: Vec<Piece>,
}

/// **What a replay filled, read off the walk's schedule** and, per
/// piece in its order, whether the replay `drawn` it: each radius
/// emission a drawn piece one of whose owner's radius arguments drew it
/// ([`radius_role`], `program` holding the owners).
///
/// # Errors
///
/// [`crate::PathError::ScheduleDisagrees`] where `drawn` does not hold
/// one flag per piece the schedule names.
pub(crate) fn read_off<T: Real>(
    schedule: &crate::Schedule,
    drawn: &[bool],
    program: &[crate::Step<T>],
) -> Result<Filled, crate::PathError<T>> {
    let fills: Vec<Piece> = schedule.pieces();
    if fills.len() != drawn.len() {
        return Err(crate::PathError::ScheduleDisagrees {
            site: "a replay left a piece its schedule names unfilled",
            walk: None,
        });
    }
    let (mut radii, mut pieces) = (Vec::new(), Vec::new());
    for (piece, _) in fills.into_iter().zip(drawn).filter(|(_, drawn)| **drawn) {
        if let Some(role) = program
            .get(piece.step)
            .and_then(|owner| radius_role(owner, piece.role))
        {
            radii.push(RadiusEmission {
                step: piece.step,
                role,
                segment: pieces.len(),
            });
        }
        pieces.push(piece);
    }
    Ok(Filled { radii, pieces })
}

/// A segment's structural shape — the part of a classification that is
/// a decision rather than a measurement.
///
/// The centre and radius of an arc are continuous data the lane
/// computes for itself; which of the two kinds a segment IS, and which
/// way an arc turns, are not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentShape {
    /// A straight segment.
    Line,
    /// A circular arc winding this way about its centre.
    Arc {
        /// Which way the arc winds.
        turn: ArcSweep,
    },
    /// An ellipse arc winding this way about its centre.
    Ellipse {
        /// Which way the arc winds.
        turn: ArcSweep,
    },
}

impl core::fmt::Display for SegmentShape {
    /// The shape as prose — the one spelling a user-facing message
    /// uses, so a rendered shape never leans on `Debug`. The arc
    /// carries its turn, since which way it turns is half of what
    /// distinguishes two arcs a record disagrees about.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Line => f.write_str("a line"),
            Self::Arc {
                turn: ArcSweep::Ccw,
            } => f.write_str("an arc turning counterclockwise"),
            Self::Arc { turn: ArcSweep::Cw } => f.write_str("an arc turning clockwise"),
            Self::Ellipse {
                turn: ArcSweep::Ccw,
            } => f.write_str("an ellipse arc turning counterclockwise"),
            Self::Ellipse { turn: ArcSweep::Cw } => f.write_str("an ellipse arc turning clockwise"),
        }
    }
}

/// The structure one validation selected, for one loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopCanonical {
    /// The loops of the profile that contain this one, by input index
    /// and ascending — the containment forest's row for this loop, and
    /// so its depth and [`Self::role`]. Recorded pairwise rather than as a count because
    /// the count alone cannot say WHICH answer moved when a lane
    /// disagrees.
    pub inside: Vec<usize>,
    /// The lexicographic-minimum vertex of the INPUT chain: the
    /// containment representative point.
    pub representative: usize,
    /// Whether canonicalization reversed the input chain to reach the
    /// role's required winding. The only permutation it applies: the
    /// canonical start is always the authored vertex 0, which reversal
    /// keeps in place.
    pub reversed: bool,
    /// The canonical chain's per-segment shapes.
    pub segments: Vec<SegmentShape>,
    /// The canonical chain's tangent joints
    /// ([`crate::ValidatedLoop::tangent_joints`]), sorted and
    /// deduplicated: derived from its constructors and its junction
    /// verdicts, and recorded so a lane re-deriving them is compared.
    pub tangent_joints: Vec<usize>,
    /// Which of those joints reverse the heading — the cusps, sorted
    /// ([`crate::ValidatedLoop::cusp_joints`]).
    pub cusp_joints: Vec<usize>,
}

impl LoopCanonical {
    /// Whether the loop bounds a region from outside or a hole in one:
    /// read off how many loops contain it ([`Self::inside`]), and
    /// stored nowhere.
    #[must_use]
    pub fn role(&self) -> LoopRole {
        role_at(self.inside.len())
    }
}

/// **The even-odd rule**: what a loop that `depth` others contain
/// bounds. Material and hole alternate from the outside in.
pub(crate) fn role_at(depth: usize) -> LoopRole {
    if depth.is_multiple_of(2) {
        LoopRole::Outer
    } else {
        LoopRole::Hole
    }
}

/// **The loops that bound one region**, by number: the outer boundary
/// and its holes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionLoops {
    /// The loop the region is inside.
    pub outer: usize,
    /// The loops the region is outside of, ascending.
    pub holes: Vec<usize>,
}

impl RegionLoops {
    /// **The one region of a section that the kernel builds itself**,
    /// which has `count` loops, one or more, and lists its outline
    /// first. A drawn profile's regions are its validation's to say
    /// ([`crate::ValidatedProfile::region_loops`]).
    #[must_use]
    pub fn of_built_section(count: usize) -> Self {
        Self {
            outer: 0,
            holes: (1..count).collect(),
        }
    }

    /// The outer loop, then the holes.
    pub fn loops(&self) -> impl Iterator<Item = usize> + '_ {
        core::iter::once(self.outer).chain(self.holes.iter().copied())
    }
}

/// **The regions a containment forest bounds**: `inside[i]` is the
/// loops that contain loop `i`. One region per loop of even depth,
/// ascending; a loop of odd depth `d` is a hole in the region of the
/// one loop of depth `d - 1` that contains it.
///
/// # Errors
///
/// The first loop, of either parity, whose containers do not form a
/// chain, each inside the next: such an `inside` is no nesting.
pub(crate) fn nest(inside: &[Vec<usize>]) -> Result<Vec<RegionLoops>, usize> {
    let mut holes: Vec<Vec<usize>> = vec![Vec::new(); inside.len()];
    for (i, around) in inside.iter().enumerate() {
        if around.is_empty() {
            continue;
        }
        // The loop just outside `i` is inside every other loop around
        // `i`. Asked of each loop in turn, that makes the containers of
        // every one a chain.
        let next_out = around.iter().copied().find(|&j| {
            inside.get(j).is_some_and(|further| {
                further.len() + 1 == around.len() && further.iter().all(|k| around.contains(k))
            })
        });
        match next_out {
            None => return Err(i),
            Some(j) if role_at(around.len()) == LoopRole::Hole => holes[j].push(i),
            Some(_) => {}
        }
    }
    Ok(holes
        .into_iter()
        .zip(inside)
        .enumerate()
        .filter(|(_, (_, around))| role_at(around.len()) == LoopRole::Outer)
        .map(|(outer, (holes, _))| RegionLoops { outer, holes })
        .collect())
}

/// The structure one validation selected, for a whole profile.
///
/// It stores each loop's containment row and nothing drawn from it:
/// the regions ([`Self::regions`]) and the canonical order
/// ([`Self::canonical_order`]) are read off the rows, so no second
/// spelling of either can disagree with them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalStructure {
    /// Per input loop, in input order.
    pub loops: Vec<LoopCanonical>,
}

impl CanonicalStructure {
    /// **The regions the loops bound**, by input index: the grouping
    /// and order of [`crate::ValidatedProfile::regions`].
    ///
    /// # Errors
    ///
    /// The input index of the first loop whose containers do not form a
    /// chain, each inside the next. No validation records one
    /// ([`crate::ProfileError::NestingContradicted`]); a record made
    /// any other way may.
    pub fn regions(&self) -> Result<Vec<RegionLoops>, usize> {
        let inside: Vec<Vec<usize>> = self.loops.iter().map(|l| l.inside.clone()).collect();
        nest(&inside)
    }

    /// **The input loops in canonical order**
    /// ([`crate::ValidatedProfile::loops`]): entry `k` is the input
    /// index of canonical loop `k`.
    ///
    /// # Errors
    ///
    /// As [`Self::regions`].
    pub fn canonical_order(&self) -> Result<Vec<usize>, usize> {
        Ok(self
            .regions()?
            .iter()
            .flat_map(RegionLoops::loops)
            .collect())
    }

    /// **Which canonical loop input loop `loop_` became**: its place in
    /// [`Self::canonical_order`]. The loop half of
    /// [`Self::canonical_vertex`].
    ///
    /// `None` where `loop_` is past what was input, or the record
    /// orders no loops.
    #[must_use]
    pub fn canonical_loop(&self, loop_: usize) -> Option<usize> {
        self.canonical_order()
            .ok()?
            .iter()
            .position(|&i| i == loop_)
    }

    /// **Where the author's vertex `vertex` of input loop `loop_` sits
    /// in the canonical profile**, as `(canonical loop, canonical
    /// vertex)`: the index a sweep's per-loop, per-vertex records (a
    /// revolve's rims and poles, an extrusion's struts) are read at.
    ///
    /// "Authored" means validation's input: the loops handed to it and
    /// the vertices of each. For a profile written as a path program
    /// with fillets, that is the program's replayed loop, whose
    /// vertices include each fillet's tangent points, so it is not the
    /// corner the author wrote.
    ///
    /// The loop is [`Self::canonical_loop`]'s. Within a loop the
    /// canonical start is the authored vertex 0, and the one permutation
    /// is the recorded reversal ([`crate::ProfileLoop::reversed`]),
    /// which takes vertex `k` of `n` to [`crate::structure::reversed_joint`]`(k, n)`.
    ///
    /// `None` where `loop_` or `vertex` is past what was input, or the
    /// record orders no loops.
    #[must_use]
    pub fn canonical_vertex(&self, loop_: usize, vertex: usize) -> Option<(usize, usize)> {
        let rec = self.loops.get(loop_)?;
        let n = rec.segments.len();
        if vertex >= n {
            return None;
        }
        let k = if rec.reversed {
            crate::structure::reversed_joint(vertex, n)
        } else {
            vertex
        };
        Some((self.canonical_loop(loop_)?, k))
    }
}

/// A whole profile's structure record: what its replays selected, per
/// loop in program order, and what its validation canonicalized.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileStructure {
    /// Per program loop, in program order.
    pub replay: Vec<ReplayStructure>,
    /// The validation's own decisions.
    pub canonical: CanonicalStructure,
}

/// Which recorded decision a guided pass could not honour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// The gate outcome of one derived corner of one fillet.
    CornerGate {
        /// Which fillet resolution, in resolution order.
        fillet: usize,
        /// Which derived corner, in enumeration order.
        corner: usize,
    },
    /// The SHAPE of one fillet's flattened joint space — how many
    /// survivors the recorded index addresses.
    ///
    /// Also the site named when the joint space cannot be BUILT at all
    /// here: a carrier-meet classification this scalar cannot make
    /// leaves the survivor list undefined, so the recorded index has
    /// nothing to address.
    JointSpace {
        /// Which fillet resolution.
        fillet: usize,
    },
    /// The ratified tangent-circle construction at a consumed fillet
    /// resolution.
    ///
    /// Deliberately NOT split into `FitIn` / `FitOut`: the fit signs
    /// are produced INSIDE that construction, so a scalar that cannot
    /// classify one of them has not yet reached a sign to attribute the
    /// failure to. Naming a leg here would be inventing a fact; the
    /// escalation payload names the predicate, which is the part that
    /// is actually known.
    FilletConstruction {
        /// Which fillet resolution.
        fillet: usize,
    },
    /// One fillet's incoming-side fit classification.
    FitIn {
        /// Which fillet resolution.
        fillet: usize,
    },
    /// One fillet's arrival-side fit classification.
    FitOut {
        /// Which fillet resolution.
        fillet: usize,
    },
    /// Which loop contains which — the containment forest.
    Containment {
        /// The contained loop's input index.
        loop_: usize,
        /// The loop it was tested against.
        against: usize,
    },
    /// One canonical segment's shape.
    SegmentShape {
        /// The loop's input index.
        loop_: usize,
        /// The canonical segment index.
        segment: usize,
    },
    /// Which segment one authored radius drew.
    ///
    /// Addressed by POSITION in the emission list rather than by step:
    /// a step holds up to three radii and each draws its own arc, so
    /// the step alone does not name one of them, and the position is
    /// what both sides of the comparison have in common.
    RadiusEmission {
        /// The emission's index, in segment order.
        at: usize,
    },
    /// Which piece one segment is.
    Piece {
        /// The pre-canonical segment index.
        segment: usize,
    },
    /// A loop's derived tangent-joint set after canonicalization.
    TangentJoints {
        /// The loop's input index.
        loop_: usize,
    },
    /// Which of a loop's tangent joints are cusps, after
    /// canonicalization.
    CuspJoints {
        /// The loop's input index.
        loop_: usize,
    },
    /// **The guide never reached the chain.** An entry verb mints the
    /// chain's core, and exactly the entry rows install the guide into
    /// it; a row that mints a core without installing would leave the
    /// walk running under a fresh RECORDING guide, which is free lane
    /// selection wearing a guided pass's name — the one failure this
    /// machinery must not have silently. Not a lane disagreement: an
    /// internal invariant break, refused typed.
    GuideNotInstalled,
    /// The record's own shape does not describe this program: a
    /// different loop count, fillet count, or vertex count. Not a lane
    /// disagreement at all — the record and the program are not about
    /// the same thing.
    RecordShape,
}

/// A recorded decision's value, in the one vocabulary a refusal can
/// report both sides of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionValue {
    /// A corner-gate outcome.
    Gate(CornerGate),
    /// A classification sign.
    Sign(Sign),
    /// A position — an index into something.
    Index(usize),
    /// A cardinality. Distinct from [`DecisionValue::Index`] on
    /// purpose: a refusal that reports "the record says 5, this pass
    /// says 4" is unreadable when one of those is a position and the
    /// other is a length, and the two are mixed at exactly the sites
    /// where a record describes a different program.
    Count(usize),
    /// A segment shape.
    Shape(SegmentShape),
    /// A containment answer.
    Inside(bool),
    /// A set of indices, in full.
    ///
    /// Sets are carried whole rather than as a count: two sets of equal
    /// size with different members are a real disagreement, and a
    /// refusal that reported only the sizes would call them equal.
    Set(Vec<usize>),
    /// Which segment one authored radius drew.
    Emission(RadiusEmission),
    /// Which piece one segment is.
    Piece(Piece),
}

/// Why a guided pass could not reproduce the recorded structure.
#[derive(Clone, Debug, PartialEq)]
pub enum StructureRefusalKind {
    /// The lane cannot classify the decision's own gate at all. The
    /// parameter box is too wide to answer the question — the driver's
    /// cue to bisect it, and never grounds to assume the nominal
    /// answer.
    Indeterminate {
        /// The gate that escalated.
        gate: Gate,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The lane classifies the decision DEFINITELY otherwise: this
    /// binding provably leaves the nominal elaboration's structure.
    Flipped {
        /// What the `f64` pass decided.
        recorded: DecisionValue,
        /// What this lane decides.
        found: DecisionValue,
    },
}

/// A guided pass's refusal to proceed on a consumed decision.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureRefusal {
    /// Which decision.
    pub decision: Decision,
    /// Why it could not be honoured.
    pub kind: StructureRefusalKind,
}

impl StructureRefusal {
    /// The indeterminate arm, for an escalation already carried as a
    /// public error's fields.
    pub(crate) fn indeterminate(decision: Decision, gate: Gate, source: Indeterminate) -> Self {
        Self {
            decision,
            kind: StructureRefusalKind::Indeterminate { gate, source },
        }
    }

    /// The indeterminate arm, for an escalation in hand.
    pub(crate) fn escalated(decision: Decision, e: Escalation) -> Self {
        let (gate, source) = (e.decision(), e.erased());
        Self::indeterminate(decision, gate, source)
    }

    /// The definite-disagreement arm.
    pub(crate) fn flipped(
        decision: Decision,
        recorded: DecisionValue,
        found: DecisionValue,
    ) -> Self {
        Self {
            decision,
            kind: StructureRefusalKind::Flipped { recorded, found },
        }
    }

    /// The entry row that minted this chain's core did not install the
    /// guide into it.
    pub(crate) fn guide_not_installed() -> Self {
        Self {
            decision: Decision::GuideNotInstalled,
            kind: StructureRefusalKind::Flipped {
                recorded: DecisionValue::Inside(true),
                found: DecisionValue::Inside(false),
            },
        }
    }

    /// The record-does-not-describe-this-program arm: two CARDINALITIES
    /// that should have matched.
    pub(crate) fn shape(recorded: usize, found: usize) -> Self {
        Self {
            decision: Decision::RecordShape,
            kind: StructureRefusalKind::Flipped {
                recorded: DecisionValue::Count(recorded),
                found: DecisionValue::Count(found),
            },
        }
    }

    /// The same arm for a recorded POSITION that the thing it indexes
    /// is too short to contain — reported as the position against the
    /// cardinality, because calling them both "5 vs 4" is what made
    /// these two sites unreadable.
    pub(crate) fn out_of_range(index: usize, len: usize) -> Self {
        Self {
            decision: Decision::RecordShape,
            kind: StructureRefusalKind::Flipped {
                recorded: DecisionValue::Index(index),
                found: DecisionValue::Count(len),
            },
        }
    }
}

impl core::fmt::Display for Decision {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CornerGate { fillet, corner } => {
                write!(f, "fillet {fillet}'s corner-{corner} gate")
            }
            Self::JointSpace { fillet } => write!(f, "fillet {fillet}'s joint space"),
            Self::FilletConstruction { fillet } => {
                write!(f, "fillet {fillet}'s tangent-circle construction")
            }
            Self::FitIn { fillet } => write!(f, "fillet {fillet}'s incoming fit"),
            Self::FitOut { fillet } => write!(f, "fillet {fillet}'s arrival fit"),
            Self::Containment { loop_, against } => {
                write!(f, "whether loop {loop_} lies inside loop {against}")
            }
            Self::SegmentShape { loop_, segment } => {
                write!(f, "loop {loop_}'s canonical segment {segment}")
            }
            Self::RadiusEmission { at } => {
                write!(f, "which segment the radius at emission {at} drew")
            }
            Self::Piece { segment } => write!(f, "which piece segment {segment} is"),
            Self::TangentJoints { loop_ } => write!(f, "loop {loop_}'s tangent joints"),
            Self::CuspJoints { loop_ } => {
                write!(f, "which of loop {loop_}'s tangent joints are cusps")
            }
            Self::GuideNotInstalled => {
                write!(f, "the guide's installation into the chain's core")
            }
            Self::RecordShape => write!(f, "the structure record's shape"),
        }
    }
}

/// A list of indices as a sentence writes it: `[0, 2, 5]`.
pub(crate) fn index_list(indices: &[usize]) -> impl core::fmt::Display {
    core::fmt::from_fn(move |f| {
        f.write_str("[")?;
        for (k, index) in indices.iter().enumerate() {
            if k > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{index}")?;
        }
        f.write_str("]")
    })
}

// A payload that has a vocabulary reaches prose through that
// vocabulary's own `Display`, never through `Debug`: a refusal sentence
// is read by a person, and a fieldless variant's `Debug` spelling is the
// type's identifier, not a word. `Set`'s members are loop indices,
// identifiers-as-location with no prose form to reach for, so it is a
// bracketed list a noun introduces.
impl core::fmt::Display for DecisionValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Gate(g) => write!(f, "{g}"),
            Self::Sign(s) => write!(f, "{s}"),
            Self::Index(i) => write!(f, "index {i}"),
            Self::Count(n) => write!(f, "{n} of them"),
            Self::Shape(s) => write!(f, "{s}"),
            Self::Inside(b) => write!(f, "inside = {b}"),
            Self::Set(v) => write!(f, "indices {}", index_list(v)),
            Self::Emission(e) => write!(f, "{e}"),
            Self::Piece(p) => write!(f, "{p}"),
        }
    }
}

/// The lever a lane's refusal of its guided elaboration offers first:
/// a box of parameter values is narrowed until one structure holds
/// across it. A point pass (a seeded dual, no box) has no box to
/// narrow, so each sentence names moving the nominal as its second
/// lever.
const NARROW_THE_BOX: &str = "narrow the parameter box";

impl core::fmt::Display for StructureRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.kind {
            // The gate ends here as it ends at its own door. The box
            // lever is the reading's: an enclosure the box can still
            // tighten puts "subdivide the parameter box" first, while a
            // point pass has no box and a terminal sliver no box that
            // helps, so neither is told to narrow one.
            StructureRefusalKind::Indeterminate { gate, source } => write!(
                f,
                "{} cannot be re-verified at this scalar: {}",
                self.decision,
                gate.kind().under(source)
            ),
            StructureRefusalKind::Flipped { recorded, found } => write!(
                f,
                "{} is decided differently at this scalar: the elaboration selected \
                 {recorded}, this binding gives {found} — the binding leaves the \
                 elaborated structure, which no lane may silently re-select. {}",
                self.decision,
                geom_core::Recourse(format_args!(
                    "{NARROW_THE_BOX} until the structure holds across it, or move the \
                     nominal off this decision"
                ))
            ),
        }
    }
}

impl std::error::Error for StructureRefusal {}

/// How an elaboration treats the discrete decisions inside it.
///
/// Recording is the default and costs one push per fillet: no
/// arithmetic changes, so a recording pass emits the same bits as one
/// that recorded nothing.
#[derive(Clone, Debug)]
pub(crate) enum Guide<T: Real> {
    /// Selecting freely and recording what was selected — and, where
    /// the pass draws its construction, what each fillet's fit was
    /// handed, and where it reports its pieces, what it emitted.
    Recording(
        ReplayStructure,
        Option<crate::path::program::Drawing<T>>,
        Option<crate::path::program::Emitting<T>>,
    ),
    /// Consuming a prior pass's selections and re-verifying each.
    Guided {
        /// The decisions to consume, in resolution order.
        record: ReplayStructure,
        /// How many have been consumed.
        next: usize,
        /// Where the pass reports its pieces, if it does.
        emitting: Option<crate::path::program::Emitting<T>>,
    },
}

impl<T: Real> Guide<T> {
    /// A fresh recording guide.
    pub(crate) fn recording() -> Self {
        Self::Recording(ReplayStructure::default(), None, None)
    }

    /// A fresh recording guide that also draws into `drawing`.
    pub(crate) fn drawing(drawing: crate::path::program::Drawing<T>) -> Self {
        Self::Recording(ReplayStructure::default(), Some(drawing), None)
    }

    /// Where this pass draws its construction, if it does.
    pub(crate) fn drawn(&self) -> Option<&crate::path::program::Drawing<T>> {
        match self {
            Self::Recording(_, drawing, _) => drawing.as_ref(),
            Self::Guided { .. } => None,
        }
    }

    /// This guide, reporting the pieces its chain emitted into
    /// `emitting` when the chain closes.
    pub(crate) fn emitting_into(mut self, sink: crate::path::program::Emitting<T>) -> Self {
        match &mut self {
            Self::Recording(_, _, emitting) | Self::Guided { emitting, .. } => {
                *emitting = Some(sink);
            }
        }
        self
    }

    /// Where this pass reports the pieces its chain emitted, if it does.
    pub(crate) fn emitting(&self) -> Option<&crate::path::program::Emitting<T>> {
        match self {
            Self::Recording(_, _, emitting) | Self::Guided { emitting, .. } => emitting.as_ref(),
        }
    }

    /// Whether this guide is still consuming a record.
    ///
    /// Read by the driver AFTER the entry step, where it answers a
    /// different question than it looks like: the entry rows install by
    /// TAKING the guide (leaving a fresh recording one behind), so a
    /// guide that is still `Guided` in the driver's hand is one no row
    /// took, and the chain is therefore elaborating unguided.
    pub(crate) fn is_guided(&self) -> bool {
        matches!(self, Self::Guided { .. })
    }

    /// A guide that consumes `record`.
    pub(crate) fn guided(record: ReplayStructure) -> Self {
        Self::Guided {
            record,
            next: 0,
            emitting: None,
        }
    }

    /// The decision this resolution must honour, and its index — or
    /// `None` when this pass is selecting freely.
    ///
    /// A guided pass that reaches MORE resolutions than the record
    /// describes refuses here rather than falling through to free
    /// selection: running off the end of the record is exactly the
    /// state in which a lane would start choosing structure for itself.
    pub(crate) fn consume(&mut self) -> Result<Option<(usize, FilletDecision)>, StructureRefusal> {
        match self {
            Self::Recording(..) => Ok(None),
            Self::Guided { record, next, .. } => {
                let i = *next;
                *next += 1;
                match record.fillets.get(i) {
                    Some(d) => Ok(Some((i, d.clone()))),
                    None => Err(StructureRefusal::shape(record.fillets.len(), i + 1)),
                }
            }
        }
    }

    /// The fit signs of a line×line fillet resolution: the whole of its
    /// discrete content, since a straight carrier pair derives ONE
    /// corner and its construction admits one candidate — there is no
    /// enumeration to gate and no ladder to rank.
    ///
    /// Returns the signs the emission must use. Under guidance those
    /// are the RECORDED ones: a fit sign decides whether a straight
    /// piece and its constructed joint exist at all, so the lane's own
    /// answer is compared and reported, never adopted.
    pub(crate) fn line_fits(
        &mut self,
        fit_in: Sign,
        fit_out: Sign,
    ) -> Result<(Sign, Sign), StructureRefusal> {
        match self.consume()? {
            None => {
                self.record(FilletDecision {
                    corners: Vec::new(),
                    survivors: 1,
                    candidate: 0,
                    fit_in,
                    fit_out,
                });
                Ok((fit_in, fit_out))
            }
            Some((fillet, decision)) => {
                for (site, recorded, found) in [
                    (Decision::FitIn { fillet }, decision.fit_in, fit_in),
                    (Decision::FitOut { fillet }, decision.fit_out, fit_out),
                ] {
                    if recorded != found {
                        return Err(StructureRefusal::flipped(
                            site,
                            DecisionValue::Sign(recorded),
                            DecisionValue::Sign(found),
                        ));
                    }
                }
                Ok((decision.fit_in, decision.fit_out))
            }
        }
    }

    /// Records one resolution's decisions (a no-op under guidance,
    /// where the decisions came from the record).
    pub(crate) fn record(&mut self, decision: FilletDecision) {
        if let Self::Recording(s, ..) = self {
            s.fillets.push(decision);
        }
    }

    /// The record of what this pass actually did — for a guided pass,
    /// the prefix of its input the elaboration genuinely reached, so a
    /// program with fewer resolutions than the record describes is
    /// visible to the caller as the shorter record it produced.
    ///
    /// `step_count`, `radii` and `pieces` are what THIS pass emitted,
    /// whichever arm it ran under: a guided pass reports the pieces and
    /// the radius emissions it reproduced rather than the ones it was
    /// handed,
    /// because the caller's comparison is only worth making against a
    /// value the pass actually produced.
    pub(crate) fn into_record(
        self,
        step_count: usize,
        radii: Vec<RadiusEmission>,
        pieces: Vec<Piece>,
    ) -> ReplayStructure {
        match self {
            Self::Recording(mut s, ..) => {
                s.step_count = step_count;
                s.radii = radii;
                s.pieces = pieces;
                s
            }
            Self::Guided {
                mut record, next, ..
            } => {
                record.fillets.truncate(next);
                record.step_count = step_count;
                record.radii = radii;
                record.pieces = pieces;
                record
            }
        }
    }
}

/// **Joint `j` of an `n`-vertex chain, in the chain reversed**: the
/// same geometric junction, at index (n − j) mod n. An involution. An
/// out-of-range index passes through untouched, so code carrying one
/// stays total and validation refuses it typed.
#[must_use]
pub fn reversed_joint(j: usize, n: usize) -> usize {
    if j < n { (n - j) % n } else { j }
}
