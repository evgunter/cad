//! **Profiles-as-programs (v2) — the profile side, and the transition
//! table both surfaces are projected from.** The PATHS algebra's
//! authoring surface, recorded as data and replayed through a driver
//! that mirrors the typestate lattice at runtime — the two being
//! MECHANICAL PROJECTIONS of one declaration (PATHS-DESIGN §2c rounds
//! 13–15).
//!
//! Four things carry the design; the rest of the module is their
//! vocabulary ([`Target`] with its [`TargetKind`] tag, [`ArcData`]
//! with its [`ArcMode`] tag,
//! [`TipState`], [`ReplayError`], [`DynTip`]) and the arc-spec
//! dispatchers the arms call (`spec_dispatch!`, one declaration each,
//! projected into the match and its [`SpecForms`]).
//!
//! 1. `transition_table!` — the one declaration. One row per
//!    (state, verb, kernel fn, next state), expanded into
//!    the projections the macro's own docs list: per row, the typed
//!    method, the driver arm, the row-set entry and the arc-spec forms;
//!    per verb, the [`Step`] variant, the [`Verb`] tag, its `ALL`
//!    membership, its [`Step::verb`] read-back arm, the word the
//!    verb is called by, so its `Display` is the row's too, the
//!    sentence that says what it does ([`Verb::meaning`], which also
//!    heads the variant's rustdoc), and whether it is a complete-loop
//!    form ([`Verb::is_loop_form`]).
//! 2. [`Step`] — the step vocabulary: one variant per authoring verb,
//!    storing **authored data only**. `ArcVia`/`ArcCenter` keep the
//!    points the author wrote; their arcs are DERIVED at replay, by the
//!    same binders the typed surface calls. Storing a derived arc would
//!    re-type a computed value as authored and kill its parametricity
//!    (PROFILES-V2 §V1/§V2).
//! 3. [`ClosedLoop`] — what a closing verb now returns: the lowered
//!    loop ([`ConstructedLoop`]) *and* the program that produced it. One authoring
//!    surface, two consumers; no second spelling of any verb.
//! 4. [`replay`] — the driver. It holds the in-flight tip as [`DynTip`],
//!    an enum over the lattice states each of which carries the TYPED
//!    [`super::PartialPath`] value, and applying a step is a
//!    match on (state, verb) whose arm bodies can only call the ONE typed
//!    binder that is well-typed at that state.
//!
//! # What the construction makes unwritable — precisely
//!
//! The binder bodies are never duplicated here, the lattice is never
//! re-stated as data by hand — [`Verb::states`] and [`arc_specs_at`]
//! are projected from the same declarations the driver is — and,
//! since the table shipped, neither surface is written twice. Two distinct properties hold, and both are worth
//! stating exactly rather than generously:
//!
//! **Unwritable, by the table:** a transition present in one surface
//! and absent (or different) in the other. A row IS the transition;
//! delete it and its typed method, driver arm, row-set entry and
//! arc-spec forms vanish together — and with the verb's declaration,
//! every projection it makes — so every consumer of any of them breaks at
//! COMPILE. There is no second place to write a
//! transition, so an inconsistent pair cannot be spelled.
//!
//! **Unwritable, by the types:** calling a binder on the CARRIED VALUE
//! of a state where that binder is not well-typed. Every arm
//! destructures the real `PartialPath`, so `.tangent()` on a
//! `PlainPoint` tip or a leg on an `Angle` tip is a compile error, not
//! a test failure.
//!
//! **Still writable, and NOT prevented by either:** a row whose arm
//! IGNORES the carried value — a no-op arm returning the tip unchanged,
//! or a laundering arm that MINTS a fresh tip from the step's own
//! arguments — and a row whose arm is merely OVER-STRICT, refusing a
//! pair the typed method accepts. Those compile. The table's grammar
//! rules out only the emptiest case: `arms { }` is a parse error, so a
//! row cannot ship with NO driver projection at all.
//!
//! The rest is backstopped downstream, by tests, and it is worth being
//! exact about which test catches which shape, because a stale claim
//! here is how an unpinned arm hides:
//!
//! - the **no-op** shape → the refusal census
//!   (`lattice_violations_refuse_as_the_transition_class`);
//! - the **over-strict / missing** shape → the replay-coverage census
//!   (`every_table_verb_is_replayed_by_the_corpus`), which replays a
//!   chain for every verb the table declares, anchored on
//!   [`Verb::ALL`] so a new verb cannot join unpinned. It is VERB
//!   granular: an arm of a multi-row verb is covered only where the
//!   corpus reaches its state;
//! - a **laundering** arm, and everything finer than verb granularity
//!   → review of the table, plus the blanket record→replay differential
//!   every closing verb in the corpus funnels through
//!   (`common::pinned`: the recorded program must replay to a
//!   bit-identical loop).
//!
//! Most arms are one expression of the form "destructure, call the one
//! binder, re-wrap". The exceptions are honest and deliberate: the
//! fused `FilletArc`/`ArcFilletArc` arms compose the two HALVES of
//! their verb (open the incoming side, then apply the arrival spec)
//! rather than calling the fused binder, because the wire's arrival
//! mode is an `ArcData` value while the binder takes the mode's own
//! type. They are pinned by the fused-family corpus.
//!
//! # Serde plays no role
//!
//! The `profile` crate stays serde-free (G1 layering). The Expr-bearing,
//! wire-shaped step type is `editor-core`'s; this one is the resolved,
//! scalar-valued form the driver consumes.

use geom_core::{Decide, Point2, Real};

use super::{
    Ahead, ArcArrival, ArcCarrierScalar, Bulge, Center, Curved, FilletArrival, FilletIncoming,
    FilletTo, Flavor, HasAng, HasPos, LineArrival, NoAng, NoPos, Open, OpenPath, PartialPath,
    PathError, Plain, PlanarChain, Rounding, Rounds, Start, Straight, Via, WithIncoming,
};
use crate::structure::{Decision, DecisionValue, Guide, ReplayStructure, StructureRefusal};
use crate::sugar::ArcSweep;
use crate::{ConstructedSegment, ProfileLoop};
use geom_core::Tol;

// ------------------------------------------------------------------
// The step vocabulary
// ------------------------------------------------------------------

/// **The tag half of a payload vocabulary — THREE projections of one
/// variant list.**
///
/// Given a tag enum spelled `pub enum Tag { $($name),* }`, a payload
/// enum `P<T: Real>` with the same variant names, and a read-back
/// `fn read(&P)`, this expands exactly three projections: the
/// payload-free tag enum, that tag's `ALL` (every variant, in
/// declaration order), and the payload → tag read-back method. The tag
/// is spelled as an `enum` item at each call site so that a reader
/// searching for its declaration finds it under its own name.
///
/// Its callers are `target_forms!`, `arc_modes!` and
/// `transition_table!`. Each declares its payload enum from the same
/// variant list and hands the names here, so their tag halves are ONE
/// expansion rather than parallel copies. The payload side stays with
/// each caller: the payload enums differ in variant SHAPE (a tuple
/// variant and two unit ones; struct variants with per-mode fields;
/// the verb table's row grammar), and each keeps its own grammar.
///
/// **The trigger, by shape.** A vocabulary has this shape when it has
/// all three projections — a payload-free tag, an `ALL` over it, and a
/// read-back from a payload enum — however they are spelled. A macro in
/// this crate that declares a vocabulary of that shape, with a payload
/// generic as `P<T: Real>` and a tag deriving exactly `Clone, Copy,
/// Debug, PartialEq, Eq`, calls this rather
/// than spelling another copy. The macro is crate-private
/// (`macro_rules!`, not exported), and the tree has vocabularies of the
/// same shape it does not reach, each for a reason of its own:
///
/// - `editor-core`'s `SegTag` (`seg_tags!` for the tag and `ALL`,
///   `SegTag::of` for the read-back, over `RoleSeg`): another crate,
///   whose own macro is private too; `RoleSeg` is not generic, against
///   the `impl<T: Real>` here; and `SegTag` derives `Hash` and `Ord`.
/// - `viewer`'s `ToolKind` (`vocabulary!` for the tag and `ALL`,
///   `OpenTool::kind` for the read-back): another crate; `OpenTool` is
///   not generic; and `ToolKind` derives `Hash`.
///
/// An `ALL`-only vocabulary (a closed enum with no payload to read a
/// tag back from) is not this shape. Nor is this macro an invitation
/// to migrate hand-written kind mirror pairs — `PathErrorKind` beside
/// `PathError`, `verbs`'s `VerbKind` beside `Verb` — onto a single
/// declaration. For the error/kind pairs that was declined (Ev,
/// 2026-09-12).
/// This macro serves the macros that already declare a vocabulary
/// from one list.
///
/// **Each tag variant's rustdoc names its payload variant** rather
/// than repeating that variant's prose: the payload's docs describe
/// what the payload carries, which is false of a tag that carries
/// nothing.
///
/// **The read-back is `#[must_use]` at every caller alike.** It is one
/// door expanded once per caller, so it carries one attribute set; the
/// returned tag is the method's only effect. This is the rule for this
/// door, not a crate-wide convention.
macro_rules! tag_projections {
    (
        $(#[doc = $tdoc:literal])*
        pub enum $tag:ident { $($name:ident),* }
        $(#[doc = $adoc:literal])*
        const ALL;
        $(#[doc = $rdoc:literal])*
        fn $read:ident(&$payload:ident);
    ) => {
        $(#[doc = $tdoc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $tag {
            $(
                #[doc = concat!("The tag of [`", stringify!($payload), "::", stringify!($name), "`].")]
                $name
            ),*
        }

        impl $tag {
            $(#[doc = $adoc])*
            #[doc(hidden)]
            pub const ALL: &'static [$tag] = &[$( $tag::$name ),*];

            /// The tag's name as the declaration spells it: what a
            /// sentence in the table's own identifiers writes.
            #[must_use]
            pub const fn identifier(self) -> &'static str {
                match self {
                    $( $tag::$name => stringify!($name) ),*
                }
            }
        }

        impl<T: Real> $payload<T> {
            $(#[doc = $rdoc])*
            #[must_use]
            pub fn $read(&self) -> $tag {
                match self {
                    $( $payload::$name { .. } => $tag::$name ),*
                }
            }
        }
    };
}

/// **The target vocabulary — ONE declaration, FOUR projections.**
///
/// A target form is named exactly once here, and the macro expands
/// the name into [`Target`]'s variant and, through `tag_projections!`,
/// the [`TargetKind`] tag, that tag's membership in `TargetKind::ALL`,
/// and its arm in the [`Target::kind`] read-back. So the form SET has
/// one home, and a census anchored on `ALL` cannot fall behind a form
/// the vocabulary gains — the same construction `arc_modes!` gives
/// the mode vocabulary one level up and `transition_table!` gives the
/// verbs one level above that.
///
/// The payload half is this macro's own because its variant SHAPE is
/// its own (a tuple variant and two unit ones); the tag half is
/// `tag_projections!`'s, shared with the other two.
macro_rules! target_forms {
    (
        $(
            $(#[doc = $doc:literal])*
            form $name:ident $(($payload:ty))?
        )*
    ) => {
        /// Where a target-taking verb ends: an authored absolute point,
        /// or the entry vertex ([`Start`]).
        ///
        /// The distinction is STRUCTURAL — it is the verb's shape, never
        /// a value — so it stays literal in the step when the continuous
        /// arguments become expressions (PROFILES-V2 §V2). Targeting
        /// `Start` IS closing, here exactly as in the typed surface.
        #[derive(Clone, Copy, Debug)]
        pub enum Target<T: Real> {
            $( $(#[doc = $doc])* $name $(($payload))? ),*
        }

        tag_projections! {
            /// Which form a target names — [`Target`]'s tag, one value per
            /// variant, projected from the same declaration.
            ///
            /// It is what a census over the target vocabulary is keyed on,
            /// exactly as [`ArcMode`] is for the modes: a target travels
            /// inside a verb AND inside an arc spec, so a form that fails to
            /// reach a downstream spelling is invisible to both the
            /// verb-keyed and the mode-keyed checks.
            pub enum TargetKind { $($name),* }
            /// Every target form the vocabulary declares, in declaration
            /// order — enumerated from the same declaration as the
            /// variants, so a census keyed on it grows with the
            /// vocabulary rather than behind it.
            const ALL;
            /// Which form this target names.
            ///
            /// A read-back door rather than a convenience, on
            /// [`ArcData::mode`]'s model: a census over the target
            /// vocabulary has to be able to ASK a resolved target what
            /// form it is, and re-deriving that by matching the forms at
            /// every such site is how a new form goes missing from one
            /// of them.
            fn kind(&Target);
        }
    };
}

target_forms! {
    /// An authored absolute point in the profile frame.
    form Point(Point2<T>)
    /// The entry vertex: this step closes the loop.
    form Start
    /// The entry vertex, with the seam's tangent joint DECLARED: the
    /// seam is the one junction whose arriving leg is the
    /// later-authored one, so the declaration that elsewhere rides the
    /// departing leg rides the target here. Authored data, not a
    /// derived flag — the kernel CHECKS the arriving direction against
    /// `Start`'s own and refuses a seam that contradicts it.
    ///
    /// It carries NO payload, and that is the ruling's shape (Ev,
    /// in-chat, 2026-09-02): every zero-turn joint is a declared
    /// tangent joint, so there is exactly one thing to declare here. A
    /// one-member enum in this slot would be a tag distinguishing
    /// nothing — bound by every match, branched on by no reader. If a
    /// second declaration is ever ruled, the variant grows a payload
    /// then, additively, exactly as this one arrived.
    form StartArriving
}

/// **A direction as a step's data write it**: an angle from the
/// profile's +x, or a ray by its components, whose ratio alone is read.
/// Both forms are kept, since the ray of an angle carries the rounding of
/// its sine and cosine and a written ray none (PATHS-DESIGN §2a item 5).
#[derive(Clone, Copy, Debug)]
pub enum Direction<T: Real> {
    /// [`angle`]`(θ)`, in radians.
    Angle(T),
    /// [`toward`]`(dx, dy)`.
    Toward {
        /// x component.
        dx: T,
        /// y component.
        dy: T,
    },
}

/// The direction at `theta` radians from the profile's +x.
#[must_use]
pub fn angle<T: Real>(theta: T) -> Direction<T> {
    Direction::Angle(theta)
}

/// The direction of the ray `(dx, dy)`, kept exactly.
#[must_use]
pub fn toward<T: Real>(dx: T, dy: T) -> Direction<T> {
    Direction::Toward { dx, dy }
}

impl<T: Decide> Direction<T> {
    /// The unit ray, as the director of the same form binds it.
    pub(super) fn ray(self, tol: Tol) -> Result<super::UnitVec2<T>, PathError<T>> {
        match self {
            Self::Angle(theta) => Ok(super::UnitVec2::of_angle(theta)),
            Self::Toward { dx, dy } => super::unit_from_components(dx, dy, tol),
        }
    }
}

/// **Where `arc_onto` ends and the direction it arrives along**: a
/// [`Target`] of the same three forms, with the direction its form leaves
/// open.
#[derive(Clone, Copy, Debug)]
pub enum DirectedTarget<T: Real> {
    /// An authored point, arrived at along `dir`.
    Point {
        /// The point.
        p: Point2<T>,
        /// The direction the arc arrives along.
        dir: Direction<T>,
    },
    /// The entry, arrived at along `dir`: this step closes the loop, and
    /// the seam is classified.
    Start {
        /// The direction the arc arrives along.
        dir: Direction<T>,
    },
    /// The entry, arrived at along its own direction: this step closes the
    /// loop, and the seam's joint is constructed tangent.
    StartArriving,
}

impl<T: Real> DirectedTarget<T> {
    /// Which form this target names.
    #[must_use]
    pub fn kind(&self) -> TargetKind {
        match self {
            Self::Point { .. } => TargetKind::Point,
            Self::Start { .. } => TargetKind::Start,
            Self::StartArriving => TargetKind::StartArriving,
        }
    }

    /// The direction it writes, `None` where it takes `Start`'s own.
    #[must_use]
    pub fn dir(&self) -> Option<Direction<T>> {
        match *self {
            Self::Point { dir, .. } | Self::Start { dir } => Some(dir),
            Self::StartArriving => None,
        }
    }
}

impl<T: Real> ArcData<T> {
    /// The endpoint this spec names, where it names one (`Radius`,
    /// `Sweep` and `ArcLen` complete against a state and carry none).
    ///
    /// A read-back door rather than a convenience: a census over the
    /// mode x target matrix has to be able to ASK a spec what it
    /// targets, and matching the variants that hold one at every
    /// such site is how a new mode goes missing from one of them.
    #[must_use]
    pub fn target(&self) -> Option<&Target<T>> {
        match self {
            ArcData::Bulge { target, .. }
            | ArcData::Via { target, .. }
            | ArcData::Center { target, .. }
            | ArcData::End { target } => Some(target),
            ArcData::Radius { .. } | ArcData::Sweep { .. } | ArcData::ArcLen { .. } => None,
        }
    }

    /// [`Self::target`], to write.
    #[must_use]
    pub fn target_mut(&mut self) -> Option<&mut Target<T>> {
        match self {
            ArcData::Bulge { target, .. }
            | ArcData::Via { target, .. }
            | ArcData::Center { target, .. }
            | ArcData::End { target } => Some(target),
            ArcData::Radius { .. } | ArcData::Sweep { .. } | ArcData::ArcLen { .. } => None,
        }
    }
}

/// **The arc-mode vocabulary — ONE declaration, FOUR projections.**
///
/// A mode is named exactly once here, and the macro expands the name
/// into [`ArcData`]'s variant and, through `tag_projections!`, the
/// [`ArcMode`] tag, that tag's membership in [`ArcMode::ALL`], and its
/// arm in the [`ArcData::mode`] read-back. So the mode SET has one home, and
/// the census anchored on `ALL` cannot fall behind a mode the
/// vocabulary gains — the same construction, one level down, that
/// `transition_table!` gives the verb vocabulary through
/// [`Verb::ALL`].
///
/// What it does NOT unify is the mode's field LAYOUT: the typed
/// surface's standalone spec types ([`Radius`](super::Radius),
/// [`Bulge`], [`Via`], [`Center`], [`Sweep`](super::Sweep),
/// [`ArcLen`](super::ArcLen), [`End`](super::End)) spell their fields under their own
/// generics, because the state-keyed trait matrix keys on them
/// (`Center<T, Point2<T>>` and `Center<T, Start>` are different
/// impls), and `editor-core` spells two more layouts for reasons G1
/// layering makes structural. The vocabulary those layouts must
/// carry is what lives here.
macro_rules! arc_modes {
    (
        $(
            $(#[doc = $doc:literal])*
            mode $name:ident { $($(#[doc = $fdoc:literal])* $f:ident : $ft:ty),* $(,)? }
        )*
    ) => {
        /// **The unified arc-spec record (§2c rounds 5–9)**: one enum,
        /// every authored mode, exactly as the surface's standalone
        /// spec types authored it (record-as-you-lower keeps the mode;
        /// the VQ contracts rely on that distinctness). The typed
        /// surface consumes the standalone types
        /// ([`Radius`](super::Radius), [`Bulge`], [`Via`], [`Center`],
        /// [`Sweep`](super::Sweep), [`ArcLen`](super::ArcLen),
        /// [`End`](super::End)) through the state-keyed trait matrix; the
        /// wire and the replay driver match THIS enum exhaustively, which
        /// is the round-9 forcing argument for the whole family shipping
        /// at once.
        #[derive(Clone, Copy, Debug)]
        pub enum ArcData<T: Real> {
            $( $(#[doc = $doc])* $name { $($(#[doc = $fdoc])* $f : $ft),* } ),*
        }

        tag_projections! {
            /// Which mode an arc spec names — [`ArcData`]'s tag, one value
            /// per variant, projected from the same declaration.
            ///
            /// It is what a census over the mode vocabulary is keyed on,
            /// exactly as [`Verb`] is for the verb vocabulary: the mode
            /// travels INSIDE a verb, so a mode that fails to reach a
            /// downstream spelling is invisible to every verb-keyed check.
            pub enum ArcMode { $($name),* }
            /// Every arc mode the vocabulary declares, in declaration
            /// order — enumerated from the same declaration as the
            /// variants, so a census keyed on it grows with the
            /// vocabulary rather than behind it.
            const ALL;
            /// The mode this spec names.
            fn mode(&ArcData);
        }
    };
}

arc_modes! {
    /// `Radius { r, side }` — arrival mode: centre derived from the
    /// arrival's directed anchor.
    mode Radius {
        /// The carrier radius.
        r: T,
        /// Which side of the tangent the centre sits on.
        side: super::ArcSide,
    }
    /// `Bulge { p, b }` — chord-relative: leg targets and fused
    /// incoming specs.
    mode Bulge {
        /// The authored endpoint.
        target: Target<T>,
        /// The authored bulge (M2 convention).
        b: T,
    }
    /// `Via { q, p }` — the arc through an authored point.
    mode Via {
        /// The through-point.
        q: Point2<T>,
        /// The authored endpoint.
        target: Target<T>,
    }
    /// `Center { c, winding, p }` — the arc about an authored centre.
    mode Center {
        /// The carrier centre.
        c: Point2<T>,
        /// Travel sense (structural).
        winding: ArcSweep,
        /// The authored anchor/endpoint (`Start` closes).
        target: Target<T>,
    }
    /// `Sweep { r, side, angle }` — endpoint-free: tangent-departing,
    /// endpoint derived.
    mode Sweep {
        /// The carrier radius.
        r: T,
        /// Which side of the departure tangent the centre sits on.
        side: super::ArcSide,
        /// The swept central angle, radians.
        angle: T,
    }
    /// `ArcLen { r, side, len }` — endpoint-free, extent as arc length.
    mode ArcLen {
        /// The carrier radius.
        r: T,
        /// Which side of the departure tangent the centre sits on.
        side: super::ArcSide,
        /// The arc length, meters.
        len: T,
    }
    /// `End { p }` — the one arc that leaves along the bound heading and
    /// ends at `p`; its shape and end direction derived.
    mode End {
        /// The authored endpoint (`Start` closes).
        target: Target<T>,
    }
}

impl<T: Real> ArcData<T> {
    /// **Whether this spec's carrier was authored by a RADIUS
    /// argument.**
    ///
    /// `Radius`, `Sweep` and `ArcLen` carry one. The others author the
    /// same carrier from a bulge, a through-point, a centre or the
    /// bound heading, and carry none. That is what decides
    /// whether an arc emitted from this spec has an address for the
    /// replay's radius-emission record: an arc no radius drew has no
    /// radius to name.
    ///
    /// Total over the mode vocabulary with no wildcard arm, exactly as
    /// the spec dispatchers below are: a mode the vocabulary gains
    /// breaks here rather than defaulting to "no radius" and dropping
    /// its arcs out of the record silently.
    ///
    /// **Its mirror is a document-layer table.** `editor-core`'s
    /// `spec_roles` decides, over the same modes, whether the spec
    /// holds a `CarrierRadius`/`CarrierRadius2` ARGUMENT — the address
    /// the emission this predicate admits is read against. The two
    /// decide one fact in two crates, and
    /// `edit_step_segments::every_arc_mode_carries_a_radius_in_both_vocabularies_or_in_neither`
    /// is where they are held to it; without that row the only thing
    /// that notices a disagreement is `eval::wire::edge_radii`'s
    /// `unreachable!`, after the emission has been recorded with
    /// nowhere to land.
    #[must_use]
    pub fn carries_radius(&self) -> bool {
        match self {
            Self::Radius { .. } | Self::Sweep { .. } | Self::ArcLen { .. } => true,
            Self::Bulge { .. } | Self::Via { .. } | Self::Center { .. } | Self::End { .. } => false,
        }
    }
}

/// **The transition table — ONE declaration, every projection**
/// (PATHS-DESIGN §2c rounds 13–15, lean (a)).
///
/// A verb is declared exactly once, with one `on` row per lattice
/// state it is well-typed at. The macro expands each ROW into the
/// **typed method** on that state (a `free` row: the free function),
/// the **driver arm** in [`apply`], the state's entry in the verb's
/// row set ([`Verb::states`]) and, for an arc-spec verb, the forms its
/// spec takes there ([`arc_specs_at`]); and each VERB into the
/// [`Step`] variant and its rustdoc, its `Display` word, its
/// [`Verb::meaning`], whether it is a loop form ([`Verb::is_loop_form`]),
/// and — through
/// `tag_projections!` — the [`Verb`] tag, its membership in
/// [`Verb::ALL`], and its arm in the [`Step::verb`] read-back. So none
/// of those is written twice and no two of them can drift: a missing
/// row is missing from every projection it feeds, consistently and
/// loudly, and an
/// inconsistent pair is unwritable because there is no second place
/// to write it. That list is the whole of what the macro expands.
///
/// **The round-9 exhaustiveness pressure does NOT ride this table.**
/// That pressure is over the ARC-MODE vocabulary — [`ArcData`] — and
/// this table is over the VERB vocabulary. The mode vocabulary has its
/// own declaration (`arc_modes!` above) and its own census anchor
/// ([`ArcMode::ALL`]), and the sites that must handle each mode are
/// the arc-spec dispatchers below this invocation, each declared once
/// by `spec_dispatch!` with no wildcard arm — so rustc enforces the
/// pressure at each of them, and what the mode declaration adds is
/// that a mode cannot go missing from a spelling this crate cannot
/// see. An arm's `specs [..]` names the dispatcher its spec goes
/// through; that it names the one the arm CALLS is the one fact here
/// written beside a call rather than projected from it, and
/// `tests/arc_spec_census.rs` walks every cell to pin it.
///
/// # What the table does not reach
///
/// The projections stop at this crate's edge because that is as far as
/// the macro reaches, not because they are all the spellings there
/// are. `editor-core` spells the same
/// vocabulary twice more — an expression-valued document form and a
/// serde-bearing persisted form — because a step there carries `Expr`s
/// and must serialize, and G1 layering keeps both out of `profile`.
///
/// Adding a row here does not add a verb there. It breaks that crate's
/// two exhaustive matches on [`Step`] (its content-key tag table and
/// its lifting door) and stops. The function that goes the other way —
/// document form to [`Step`] — matches the DOCUMENT type and
/// CONSTRUCTS this one, so it cannot see a row added here, and the
/// document, wire and expression-slot vocabularies can stay short
/// while everything compiles. That they do not is a census rather than
/// a compile error, and it lives where it can see both sides:
/// `editor-core/tests/switch_program_vocabulary.rs`, anchored on
/// [`Verb::ALL`] exactly as this crate's own replay-coverage census
/// is.
///
/// The arc modes travel one level down, inside those same steps, and
/// go the same way: the document form spells them again and the hop
/// back CONSTRUCTS. The same suite carries their census, anchored on
/// [`ArcMode::ALL`], and there the mode-keyed witness turns a mode
/// missing from the document vocabulary into a compile error.
///
/// # Row grammar
///
/// ```text
/// verb Name { field: Ty } = "name" // the Step payload (+ rustdoc past
///                                  // its meaning),
///                                  // then the word the verb is CALLED
/// means "One sentence."            // what the verb does, for a reader;
///                                  // the head of the variant's rustdoc
/// bind { field }                   // how an arm destructures the step
/// rows {
///     row {
///         /// rustdoc for the generated typed method
///         on [generics] SelfTy;
///         fn name [ (mut self, a: A) -> Out ] { body }
///         arms { X(p) => expr,              // X: a DynTip/TipState
///                Y(p) specs [FORMS] => expr, … } // variant; FORMS: the
///                                                // dispatcher(s) of the
///                                                // step's arc specs
///     }
/// }
/// ```
///
/// The row's `fn` body is the DECLARATION side: it constructs the step
/// and calls the kernel — the pure geometry, which stays in `path.rs`
/// / `family.rs` under its own name. The row records the step itself
/// where the state's `core` is in scope, and HANDS it to the kernel
/// where it is not (the `family` arrival states, whose fields stay
/// private to their module); either way the `Step::` construction is
/// the row's, which is what makes a deleted row break the variant. The `arms` name the
/// concrete [`DynTip`] variants the row's (possibly marker-generic)
/// state covers — by the variant name alone, which [`TipState`]
/// shares, so the same token is the driver's pattern and the row set's
/// entry; a state the row does not name falls through to the table's
/// one lattice-violation arm.
///
/// `begin` and `free` rows are free functions rather than methods on a
/// tip: the `begin` row is the one function that begins a chain
/// ([`start`]), and a `free` row is a complete-loop program form, which
/// is how [`Verb::is_loop_form`] tells the two. `path` re-exports them so
/// their public paths are the module's own.
///
/// `spelled` rows are for a step that another verb's typed method
/// records, told apart from that verb's by its argument's type
/// (`line_to(AtX(c))`): the arms alone, and no method, since the one
/// that spells it is declared on the other verb's row.
macro_rules! transition_table {
    (
        // The witness's identifier comes from the INVOCATION so that the
        // `tol` an arm expression writes and the `tol` the generated
        // `apply` binds share a hygiene context (a name minted inside the
        // macro would be invisible to the arms).
        witness $tolid:ident ;
        guide $guideid:ident ;
        $(
            $(#[doc = $doc:literal])*
            verb $name:ident
                $({ $($(#[doc = $fdoc:literal])* $f:ident : $ft:ty),* $(,)? })?
                $(( $($tt:ty),* ))?
                = $said:literal
            means $means:literal $(closing $closes:literal)?
            bind $bind:tt
            rows {
                $(
                    row {
                        $(#[doc = $mdoc:literal])*
                        on [ $($gen:tt)* ] $self_ty:ty ;
                        fn $mname:ident [ $($sig:tt)* ] $mbody:block
                        arms {
                            $st0:ident $(( $b0:pat ))? $(specs [ $($slot0:ident),* ])? => $arm0:expr
                            $(, $st:ident $(( $b:pat ))? $(specs [ $($slot:ident),* ])? => $arm:expr)*
                            $(,)?
                        }
                    }
                )*
                $(
                    begin {
                        $(#[doc = $bdoc:literal])*
                        fn $bname:ident [ $($bsig:tt)* ] $bbody:block
                        arms { $bst:ident => $barm:expr $(,)? }
                    }
                )*
                $(
                    free {
                        $(#[doc = $fndoc:literal])*
                        fn $fname:ident [ $($fsig:tt)* ] $fbody:block
                        arms {
                            $fst0:ident $(( $fb0:pat ))? => $farm0:expr
                            $(, $fst:ident $(( $fb:pat ))? => $farm:expr)*
                            $(,)?
                        }
                    }
                )*
                $(
                    spelled {
                        arms {
                            $sst0:ident $(( $sb0:pat ))? => $sarm0:expr
                            $(, $sst:ident $(( $sb:pat ))? => $sarm:expr)*
                            $(,)?
                        }
                    }
                )*
            }
        )*
    ) => {
        /// One recorded authoring verb (**authored data only** — every
        /// field is a number or structural tag the author wrote;
        /// derived quantities are re-derived at replay by the same
        /// binders the typed surface calls).
        #[derive(Clone, Copy, Debug)]
        pub enum Step<T: Real> {
            $( #[doc = concat!($means $(, $closes)?)] #[doc = ""] $(#[doc = $doc])* $name $({ $($(#[doc = $fdoc])* $f : $ft),* })? $(( $($tt),* ))? ),*
        }

        tag_projections! {
            /// Which verb a step names — the `verb` half of a
            /// [`ReplayErrorKind::Transition`]. One value per [`Step`]
            /// variant, projected from the same declaration.
            ///
            /// Its `Display` is the AUTHORING SPELLING — the word the
            /// algebra calls the verb (`line_to`, `arc_fillet`), declared
            /// on the row beside the variant so the two cannot disagree
            /// and neither outlives the row. That is the word for a
            /// sentence about the step an API reader wrote (a GUI words
            /// a verb for a person itself); `Debug` is the
            /// variant identifier, for a sentence about the table
            /// coordinate ([`ReplayError`]'s rendering states which is
            /// which).
            ///
            /// The SKETCH program's verb, not the kernel's: those are
            /// `verbs::VerbKind`'s (an operation on a body).
            pub enum Verb { $($name),* }
            /// Every verb the table declares, in declaration order —
            /// the row set, enumerated from the same declaration, so
            /// the replay-coverage census cannot fall behind a verb
            /// the table gains (`tests/path_program.rs`).
            const ALL;
            /// The verb this step names.
            fn verb(&Step);
        }

        /// The word the verb is CALLED — the authoring spelling, which
        /// is the row's own and vanishes with it.
        impl core::fmt::Display for Verb {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(match self {
                    $( Verb::$name => $said ),*
                })
            }
        }

        $($(
            impl< $($gen)* > $self_ty {
                $(#[doc = $mdoc])*
                pub fn $mname $($sig)* $mbody
            }
        )*)*

        $($(
            $(#[doc = $bdoc])*
            pub fn $bname $($bsig)* $bbody
        )*)*

        $($(
            $(#[doc = $fndoc])*
            pub fn $fname $($fsig)* $fbody
        )*)*

        /// Applies ONE step to the tip.
        ///
        /// Every arm is a row of the table above, so it can only call
        /// the typed binder the row declares — the one well-typed at
        /// that state. The trailing arm is the lattice violation: a
        /// (state, verb) pair no row declares, which is therefore a
        /// pair the authoring surface cannot spell.
        #[allow(clippy::too_many_lines)]
        fn apply<T: ArcCarrierScalar>(
            tip: DynTip<T>,
            step: Step<T>,
            $tolid: Tol,
            $guideid: &mut crate::structure::Guide<T>,
        ) -> Applying<T> {
            // The chain's guide belongs to its CORE, which only an
            // ENTRY verb mints; every later state carries it forward
            // with the core it moves. So the driver hands the guide in
            // here, and each arm that takes `Entry` to an open tip
            // installs it, and no other arm. Taking it leaves a fresh
            // recording guide behind, so a second read cannot silently
            // re-install the first one.
            let $guideid = &mut || {
                core::mem::replace($guideid, crate::structure::Guide::recording())
            };
            match (tip, step) {
                $($(
                    (DynTip::$st0 $(($b0))?, Step::$name $bind) => $arm0,
                    $( (DynTip::$st $(($b))?, Step::$name $bind) => $arm, )*
                )*$(
                    (DynTip::$bst, Step::$name $bind) => $barm,
                )*$(
                    (DynTip::$fst0 $(($fb0))?, Step::$name $bind) => $farm0,
                    $( (DynTip::$fst $(($fb))?, Step::$name $bind) => $farm, )*
                )*$(
                    (DynTip::$sst0 $(($sb0))?, Step::$name $bind) => $sarm0,
                    $( (DynTip::$sst $(($sb))?, Step::$name $bind) => $sarm, )*
                )*)*
                (other, unusable) => Err(ReplayErrorKind::Transition {
                    state: other.state(),
                    verb: Some(unusable.verb()),
                }),
            }
        }

        impl Verb {
            /// **What the verb does, in one sentence** — the reader's
            /// gloss on the verb, declared on the verb's row beside its
            /// [`Display`](core::fmt::Display) word so every place that
            /// explains the verb to a person explains it the same way.
            #[must_use]
            pub fn meaning(self) -> &'static str {
                match self {
                    $( Verb::$name => concat!($means $(, $closes)?) ),*
                }
            }

            /// **[`Self::meaning`] to a person writing `read`'s steps**:
            /// a path is told nothing of closing a loop, which its steps
            /// do not do.
            #[must_use]
            pub fn meaning_as(self, read: super::words::ReadAs) -> String {
                let open = match read {
                    super::words::ReadAs::Loops => self.meaning(),
                    super::words::ReadAs::Path => match self {
                        $( Verb::$name => $means ),*
                    },
                };
                format!("{}.", open.trim_end_matches('.'))
            }

            /// **The lattice states this verb has a row at**, in
            /// declaration order — read off the same arms `apply`
            /// is expanded from, so a state is listed here exactly
            /// when the driver has an arm for it.
            ///
            /// A row is where the lattice stops refusing on the VERB;
            /// an arc-carrying verb can still refuse on its spec's
            /// mode, which [`arc_specs_at`] answers.
            #[must_use]
            pub fn states(self) -> &'static [TipState] {
                match self {
                    $( Verb::$name => &[
                        $( TipState::$st0, $( TipState::$st, )* )*
                        $( TipState::$bst, )*
                        $( TipState::$fst0, $( TipState::$fst, )* )*
                        $( TipState::$sst0, $( TipState::$sst, )* )*
                    ], )*
                }
            }

            /// Whether this verb is a **complete-loop program form** —
            /// a `free` row, the whole loop in one step — rather than a
            /// chain step, read off the same row kinds `apply` is
            /// expanded from.
            #[must_use]
            pub fn is_loop_form(self) -> bool {
                match self {
                    $( Verb::$name => {
                        let free: &[&str] = &[$( stringify!($fname) ),*];
                        !free.is_empty()
                    } )*
                }
            }
        }

        /// **Which arc-spec forms `verb` takes at `state`**: one
        /// [`SpecForms`] per [`ArcData`] the step carries, in the
        /// step's field order (`arc_fillet_arc` has two — the incoming
        /// spec, then the arrival). Empty when the verb carries no arc
        /// spec, or has no row at `state` ([`Verb::states`]).
        ///
        /// Each row's arm names the dispatcher its spec goes through
        /// (`specs [..]`), beside the call; the forms themselves are
        /// read off that dispatcher's own arms by `spec_dispatch!`, so
        /// the admitted (mode, target) pairs are written once. That an
        /// arm's `specs` names the dispatcher it actually calls is
        /// pinned by the replay census in `tests/path_program.rs`,
        /// which walks every (verb, state, mode, target) cell.
        #[must_use]
        pub fn arc_specs_at(verb: Verb, state: TipState) -> &'static [&'static SpecForms] {
            match (verb, state) {
                $($(
                    (Verb::$name, TipState::$st0) => &[ $($( &$slot0 ),*)? ],
                    $( (Verb::$name, TipState::$st) => &[ $($( &$slot ),*)? ], )*
                )*)*
                _ => &[],
            }
        }
    };
}

transition_table! {
    witness tol;
    guide guide;
    #[doc = " Spelled `start(p)`: the chain's first step."]
    verb Start(Point2<T>) = "start"
        means "Starts the chain at a point, its first vertex."
        bind (p) rows {
        begin {
            /// **Starts a chain at `p`, its first vertex**: a plain point,
            /// whose junction check happens at the seam. The first side's
            /// direction follows it, by [`angle`](PartialPath::angle) or
            /// [`toward`](PartialPath::toward), or is the one a self-aiming
            /// leg leaves along.
            fn start [<T: Real>(p: Point2<T>) -> PartialPath<T, HasPos<Plain>, NoAng>] {
                super::start_kernel(Step::Start(p), p)
            }
            arms {
                Entry => {
                    let mut p0 = start(p);
                    p0.core.adopt(guide());
                    Ok(Applied::Tip(DynTip::PlainPoint(p0)))
                }
            }
        }
    }

    #[doc = " Spelled `.at(p)`."]
    verb At(Point2<T>) = "at"
        means "Anchors the side that a fillet arrives on at a point."
        bind (p) rows {
        row {
            /// Adds the position bit (`Open → Point`, `Angle → Directed`) —
            /// written once, generic over the angle slot it does not touch.
            ///
            /// On a fillet arrival whose angle is already bound, completing
            /// the position resolves the fillet (both carriers fixed): the
            /// corner construction and anchor-fit gates run here — see
            /// [`PathError`].
            /// `p` is absolute (profile frame), a real on-path point (the
            /// side's anchor).
            on [T: Decide, A: super::AngMarker] PartialPath<T, NoPos, A>;
            fn at [(mut self, p: Point2<T>, tol: Tol)
                -> Result<PartialPath<T, HasPos<Plain>, A>, PathError<T>>] {
                self.core.record(Step::At(p));
                self.at_kernel(p, tol)
            }
            arms {
                Open(p0) => Ok(Applied::Tip(DynTip::PlainPoint(p0.at(p, tol)?))),
                Angle(p0) => Ok(Applied::Tip(DynTip::DirectedPlain(p0.at(p, tol)?))),
            }
        }
        row {
            /// Binds the arrival's anchor — a real on-path point on the
            /// derived carrier.
            on [T: Decide] super::family::RadiusArrival<T>;
            fn at [(self, p: Point2<T>) -> super::family::RadiusArrivalAt<T>] {
                self.at_kernel(Step::At(p), p)
            }
            arms {
                RadiusArrival(p0) => Ok(Applied::Tip(DynTip::RadiusArrivalAt(p0.at(p)))),
            }
        }
        row {
            /// Completes the arrival with its anchor; the fillet resolves.
            on [T: Decide] super::family::RadiusArrivalDir<T>;
            fn at [(self, p: Point2<T>, tol: Tol)
                -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.at_kernel(Step::At(p), p, tol)
            }
            arms {
                RadiusArrivalDir(p0) => Ok(Applied::Tip(DynTip::DirectedPoint(p0.at(p, tol)?))),
            }
        }
    }

    #[doc = " Spelled `.angle(θ)`, in radians."]
    verb Angle(T) = "angle"
        means "Binds the direction the path runs along at the tip, as an angle: the one the next leg departs along, or the one a fillet side or an arc arrives along" closing ", closing the loop where that arrival is at the start."
        bind (theta) rows {
        row {
            /// Adds the angle bit wherever it is missing (`Point → Directed`,
            /// `Open → Angle`) — one generic function; the junction check
            /// reads the flavor's optional incoming tangent at runtime.
            ///
            /// On a directed point this classifies `theta` against the
            /// incoming tangent and its reverse (PATHS-DESIGN §4 item 1):
            /// definitely-sharp proceeds; a turn zero at tolerance refuses
            /// [`PathError::JunctionTurnWithinTolerance`] (one refusal, one recourse:
            /// lengthen the shorter leg if the angle is real; `.tangent()`
            /// makes intended tangency exact by construction);
            /// within ε_input of the reverse refuses
            /// [`PathError::JunctionCusp`] (no declaration door — #131). On a
            /// plain point there is nothing to check (an arrival side meets
            /// its fillet arc tangentially by construction; the entry's check
            /// happens at the seam). On a fillet arrival whose position is
            /// already bound, completing the direction resolves the fillet.
            on [T: Decide, P: super::PosMarker] PartialPath<T, P, NoAng>;
            fn angle [(mut self, theta: T, tol: Tol)
                -> Result<PartialPath<T, P, HasAng>, PathError<T>>] {
                self.core.record(Step::Angle(theta));
                self.director(super::UnitVec2::of_angle(theta), tol)
            }
            arms {
                Open(p0) => Ok(Applied::Tip(DynTip::Angle(p0.angle(theta, tol)?))),
                PlainPoint(p0) => Ok(Applied::Tip(DynTip::DirectedPlain(p0.angle(theta, tol)?))),
                DirectedPoint(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedIncoming(p0.angle(theta, tol)?))),
            }
        }
        row {
            /// Binds the arrival direction (angle-first order).
            on [T: Decide] super::family::RadiusArrival<T>;
            fn angle [(self, theta: T) -> super::family::RadiusArrivalDir<T>] {
                self.angle_kernel(Step::Angle(theta), theta)
            }
            arms {
                RadiusArrival(p0) =>
                    Ok(Applied::Tip(DynTip::RadiusArrivalDir(p0.angle(theta)))),
            }
        }
        row {
            /// Completes the arrival with its direction; the fillet resolves.
            on [T: Decide] super::family::RadiusArrivalAt<T>;
            fn angle [(self, theta: T, tol: Tol)
                -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.angle_kernel(Step::Angle(theta), theta, tol)
            }
            arms {
                RadiusArrivalAt(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedPoint(p0.angle(theta, tol)?))),
            }
        }
        row {
            /// Completes the directed anchor with an angle; the fillet resolves.
            on [T: Decide] super::family::ViaArrival<T>;
            fn angle [(self, theta: T, tol: Tol)
                -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.angle_kernel(Step::Angle(theta), theta, tol)
            }
            arms {
                ViaArrival(p0) => Ok(Applied::Tip(DynTip::DirectedPoint(p0.angle(theta, tol)?))),
            }
        }
        row {
            /// Completes the close with an angle at the entry anchor.
            on [T: Decide] super::family::ViaArrivalStart<T>;
            fn angle [(self, theta: T, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>>] {
                self.angle_kernel(Step::Angle(theta), theta, tol)
            }
            arms {
                ViaArrivalStart(p0) => Ok(Applied::Closed(p0.angle(theta, tol)?)),
            }
        }
    }

    #[doc = " Spelled `.toward(dx, dy)`; only the components' ratio is read."]
    verb Toward {
        #[doc = " x component."]
        dx: T,
        #[doc = " y component."]
        dy: T,
    } = "toward"
        means "Binds the direction the path runs along at the tip, as exact x and y components: the one the next leg departs along, or the one a fillet side or an arc arrives along" closing ", closing the loop where that arrival is at the start."
        bind { dx, dy } rows {
        row {
            /// The direction-valued director (G1 constructor 5): binds the same
            /// angular DOF as [`angle`](Self::angle) — the same lattice slot,
            /// set at most once per side — from exact COMPONENTS instead of an
            /// angle. `(dx, dy)` is normalized and the unit ray stored verbatim,
            /// so the departure never makes a trig round-trip: `.toward(-1, 0)`
            /// gives the ray `(-1, 0)` exactly, where `.angle(PI)` gives
            /// `(-1, 1.2246e-16)` and carries that ulp into every corner and
            /// trim point downstream. Only the components' RATIO is read
            /// (magnitude is not a length and binds nothing).
            ///
            /// `(0, 0)` — and any norm within ε_input of zero — refuses
            /// [`PathError::ZeroDirection`]: it names no direction, and the
            /// recourse is free, since scaling the components changes nothing
            /// else. Junction/fillet semantics are otherwise identical to
            /// [`angle`](Self::angle), including the §4 item 1 check on a
            /// directed point and the fillet resolution on a bound arrival.
            on [T: Decide, P: super::PosMarker] PartialPath<T, P, NoAng>;
            fn toward [(mut self, dx: T, dy: T, tol: Tol)
                -> Result<PartialPath<T, P, HasAng>, PathError<T>>] {
                self.core.record(Step::Toward { dx, dy });
                self.director(super::unit_from_components(dx, dy, tol)?, tol)
            }
            arms {
                Open(p0) => Ok(Applied::Tip(DynTip::Angle(p0.toward(dx, dy, tol)?))),
                PlainPoint(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedPlain(p0.toward(dx, dy, tol)?))),
                DirectedPoint(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedIncoming(p0.toward(dx, dy, tol)?))),
            }
        }
        row {
            /// Binds the arrival direction as exact components.
            on [T: Decide] super::family::RadiusArrival<T>;
            fn toward [(self, dx: T, dy: T, tol: Tol)
                -> Result<super::family::RadiusArrivalDir<T>, PathError<T>>] {
                self.toward_kernel(Step::Toward { dx, dy }, dx, dy, tol)
            }
            arms {
                RadiusArrival(p0) =>
                    Ok(Applied::Tip(DynTip::RadiusArrivalDir(p0.toward(dx, dy, tol)?))),
            }
        }
        row {
            /// Completes the arrival with exact components; the fillet resolves.
            on [T: Decide] super::family::RadiusArrivalAt<T>;
            fn toward [(self, dx: T, dy: T, tol: Tol)
                -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.toward_kernel(Step::Toward { dx, dy }, dx, dy, tol)
            }
            arms {
                RadiusArrivalAt(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedPoint(p0.toward(dx, dy, tol)?))),
            }
        }
        row {
            /// Completes the directed anchor with exact components.
            on [T: Decide] super::family::ViaArrival<T>;
            fn toward [(self, dx: T, dy: T, tol: Tol)
                -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.toward_kernel(Step::Toward { dx, dy }, dx, dy, tol)
            }
            arms {
                ViaArrival(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedPoint(p0.toward(dx, dy, tol)?))),
            }
        }
        row {
            /// Completes the close with exact components at the entry anchor.
            on [T: Decide] super::family::ViaArrivalStart<T>;
            fn toward [(self, dx: T, dy: T, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>>] {
                self.toward_kernel(Step::Toward { dx, dy }, dx, dy, tol)
            }
            arms {
                ViaArrivalStart(p0) => Ok(Applied::Closed(p0.toward(dx, dy, tol)?)),
            }
        }
    }

    #[doc = " Spelled `.tangent()`."]
    verb Tangent = "tangent"
        means "Departs along the arriving leg's end tangent, declaring the joint smooth."
        bind {} rows {
        row {
            /// Consumes a **directed point only**: re-uses the incoming end
            /// tangent as the departure — exact by construction, nothing for
            /// verification to contradict — and constructs the joint on
            /// lowering. Ill-typed on plain points (no direction to inherit),
            /// which is what makes "fillets sit between defined geometry"
            /// structural rather than a rule.
            on [T: Decide] PartialPath<T, HasPos<WithIncoming>, NoAng>;
            fn tangent [(mut self) -> PartialPath<T, HasPos<WithIncoming>, HasAng>] {
                self.core.record(Step::Tangent);
                self.tangent_kernel()
            }
            arms {
                DirectedPoint(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedIncoming(p0.tangent()))),
            }
        }
    }

    #[doc = " Spelled `.cusp()`."]
    verb Cusp = "cusp"
        means "Departs straight back along the arriving leg's end tangent, declaring the joint a cusp."
        bind {} rows {
        row {
            /// Consumes a **directed point only**, exactly as
            /// [`tangent`](Self::tangent) does, and departs along the
            /// REVERSE of the incoming end tangent — the ray negated, so the
            /// junction is exactly reverse-tangent by construction and
            /// nothing is left for verification to contradict — constructing
            /// the joint on lowering as `.tangent()` does.
            ///
            /// This is the wedge-0/2π authoring door (D1's tier-3 ruling):
            /// a solid swept from a loop with such a joint carries a cusp
            /// edge, which is legal at rest exactly where the contact is
            /// declared. A junction merely AUTHORED within ε_input of the
            /// reverse is still [`PathError::JunctionCusp`] — the ladder
            /// never infers a declaration from values, and this verb is what
            /// that refusal now names.
            on [T: Decide] PartialPath<T, HasPos<WithIncoming>, NoAng>;
            fn cusp [(mut self) -> PartialPath<T, HasPos<WithIncoming>, HasAng>] {
                self.core.record(Step::Cusp);
                self.cusp_kernel()
            }
            arms {
                DirectedPoint(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedIncoming(p0.cusp()))),
            }
        }
    }

    #[doc = " Spelled `.turn(δ)`, `δ` in radians."]
    verb Turn(T) = "turn"
        means "Departs at the arriving leg's end tangent turned by an angle."
        bind (delta) rows {
        row {
            /// `.angle(incoming + δ)` sugar on a directed point: turns by `δ`
            /// radians from the incoming tangent. `turn(0)` lands in the
            /// tangent band and refuses (use [`tangent`](Self::tangent));
            /// `turn(±π)` lands in the reverse band and refuses as a cusp.
            on [T: Decide] PartialPath<T, HasPos<WithIncoming>, NoAng>;
            fn turn [(
                mut self,
                delta: T,
                tol: Tol,
            ) -> Result<PartialPath<T, HasPos<WithIncoming>, HasAng>, PathError<T>>] {
                self.core.record(Step::Turn(delta));
                self.turn_kernel(delta, tol)
            }
            arms {
                DirectedPoint(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedIncoming(p0.turn(delta, tol)?))),
            }
        }
    }

    #[doc = " Spelled `line(len)`."]
    verb Line(T) = "line"
        means "Draws a straight leg of a given length along the tip's heading."
        bind (len) rows {
        row {
            /// A straight leg of length `len` along the bound departure,
            /// terminating at a directed point. After a fillet it is emitted
            /// from the fillet arc's end, so the arrival anchor lies inside it.
            ///
            /// After a straight leg, `.tangent().line(len)` runs on along the
            /// same carrier: a straight run said on more vertices than it has
            /// corners. The ray is inherited bitwise, so consecutive legs run
            /// on one ray. After an arc it is a line tangent to that arc.
            ///
            /// `len` must classify definitely positive
            /// ([`PathError::NonpositiveLeg`] otherwise): a negative length
            /// would run the side backward, silently detaching the tip's
            /// anchored points from the final path — the §4 item 3 invariant
            /// is gated here, at the one verb that takes a signed length.
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn line [(
                mut self,
                len: T,
                tol: Tol,
            ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.core.record(Step::Line(len));
                self.line_kernel(len, tol)
            }
            arms {
                DirectedPlain(p0) => Ok(Applied::Tip(DynTip::DirectedPoint(p0.line(len, tol)?))),
                DirectedIncoming(p0) =>
                    Ok(Applied::Tip(DynTip::DirectedPoint(p0.line(len, tol)?))),
            }
        }
    }

    #[doc = " Spelled `line_to(target)`."]
    verb LineTo(Target<T>) = "line_to"
        means "Draws a straight leg to a point" closing ", or to the start to close the loop."
        bind (target) rows {
        row {
            /// `.angle(toward target).line(distance)` in one call
            /// (`Point → Point`, also from arrivals): on a directed point the
            /// junction check runs on the computed direction; on a fillet
            /// arrival this binds the arrival direction toward the target,
            /// resolves the fillet, and ends the side at the target.
            /// `line_to(Start)` is the sharp straight seam (both seam-side
            /// junction checks run; a within-band-tangent straight closer is
            /// the overdetermined tangent line close and refuses always).
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, NoAng>;
            fn line_to [
                <Tgt: super::LineTarget<T, F, NoAng>>(self, target: Tgt, tol: Tol) -> Tgt::Out
            ] {
                <Tgt as super::LineTarget<T, F, NoAng>>::line_from(self, target, tol)
            }
            arms {
                PlainPoint(p0) => do_line_to(p0, target, tol),
                DirectedPoint(p0) => do_line_to(p0, target, tol),
            }
        }
        row {
            /// **The same leg from a bound direction, checked**
            /// (PATHS-DESIGN §2 "Legs"): the target must lie on the ray
            /// that `.tangent()`, `.cusp()`, `.turn(δ)`, `.angle(θ)` or
            /// `.toward(dx, dy)` bound, by its distance from it. It is
            /// `line(len)` with the leg's end written in place of its
            /// length, so the joint is read as that leg's is:
            /// `.tangent().line_to(p)` is a straight continuation, and
            /// `.angle(θ).line_to(p)` a corner whose turn is classified
            /// over the leg drawn.
            ///
            /// The vertex is the written target, never its projection.
            ///
            /// Refusals: a target off the ray
            /// ([`PathError::ContinuationTargetOffRay`]), or behind the
            /// departure ([`PathError::NonpositiveLeg`]); and, closing, a
            /// seam that turns by nothing and is not declared
            /// ([`PathError::SeamTurnWithinTolerance`]).
            ///
            /// A target of one coordinate, [`AtX`](super::AtX) or
            /// [`AtY`](super::AtY), lies on every ray that meets it, so
            /// nothing is checked against the ray: the leg runs to where
            /// they meet ([`Step::LineToCoordinate`]). It refuses a tip on
            /// the coordinate already
            /// ([`PathError::CoordinateAtDeparture`]), and a heading that
            /// does not meet it ahead, inside the session box
            /// ([`PathError::CoordinateUnreached`]).
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn line_to [
                <Tgt: super::LineTarget<T, F, HasAng>>(self, target: Tgt, tol: Tol) -> Tgt::Out
            ] {
                <Tgt as super::LineTarget<T, F, HasAng>>::line_from(self, target, tol)
            }
            arms {
                DirectedPlain(p0) => do_line_to(p0, target, tol),
                DirectedIncoming(p0) => do_line_to(p0, target, tol),
            }
        }
    }

    #[doc = " Spelled `line_to(AtX(c))` or `line_to(AtY(c))`, at a tip whose direction is"]
    #[doc = " bound. The leg's end keeps the written coordinate, and the other one is"]
    #[doc = " where the heading meets it."]
    verb LineToCoordinate {
        #[doc = " Which coordinate of the leg's end is written."]
        axis: super::CoordinateAxis,
        #[doc = " The written coordinate."]
        at: T,
    } = "line_to(coordinate)"
        means "Draws a straight leg along the tip's heading, to where it meets a written x or y."
        bind { axis, at } rows {
        spelled {
            arms {
                DirectedPlain(p0) => do_line_to_coordinate(p0, axis, at, tol),
                DirectedIncoming(p0) => do_line_to_coordinate(p0, axis, at, tol),
            }
        }
    }
    #[doc = " Spelled `arc_to(spec)`, every mode in the one unified [`ArcData`]"]
    #[doc = " record; the mode the author wrote is what is kept, because the VQ"]
    #[doc = " contracts rely on it."]
    verb ArcTo(ArcData<T>) = "arc_to"
        means "Draws an arc leg whose shape its arc spec gives: by bulge, through-point or centre, or along a bound heading by end point, sweep or arc length."
        bind (spec) rows {
        row {
            /// **§2c**: the SHARP arc leg from a point tip — one verb over the
            /// self-aiming `ArcData` modes (`Bulge{p, b}` chord-relative,
            /// `Via{q, p}` through a point, `Center{c, winding, p}` about a
            /// centre). `p: Start` is the sharp arc seam.
            ///
            /// Each mode's authored data is stored VERBATIM and its arc
            /// built by the mode's one conversion: `Bulge` and `Via` lowered
            /// from the chord, `Center` about the authored centre. On a
            /// directed point the §4 item 1 junction check runs on the arc's
            /// START TANGENT.
            ///
            /// Refusals: a through-point within ε_input of the chord LINE
            /// ([`PathError::ArcViaCollinear`] — the whole collinear class);
            /// coincident endpoints ([`PathError::DegenerateArcChord`]); a
            /// centre whose two radii disagree definitely
            /// ([`PathError::ArcCenterNotEquidistant`] — checked, never
            /// repaired: re-projecting would move an authored point, which §4
            /// item 3 forbids) or sits within ε_input of an endpoint
            /// ([`PathError::DegenerateArcCenter`]).
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, NoAng>;
            fn arc_to [<S: super::family::ArcLeg<T, F, NoAng>>(self, spec: S, tol: Tol) -> S::Out] {
                <S as super::family::ArcLeg<T, F, NoAng>>::leg_from(self, spec, tol)
            }
            arms {
                PlainPoint(p0) specs [ARC_TO_POINT] => do_arc_to_point(p0, spec, TipState::PlainPoint, tol),
                DirectedPoint(p0) specs [ARC_TO_POINT] => do_arc_to_point(p0, spec, TipState::DirectedPoint, tol),
            }
        }
        row {
            /// **The arc leg from a bound heading** (PATHS-DESIGN §2
            /// "Legs"). `Sweep`, `ArcLen` and `End` leave along it.
            /// `Bulge`, `Via` and `Center` fix their own departure, which
            /// must be the heading, as an angle over the arc's own arm (its
            /// radius or its chord, the lesser), and after `.tangent()` or
            /// `.cusp()` over no more than the arm of the leg before.
            ///
            /// Refusals, beside the point row's: a departure off the
            /// heading ([`PathError::DepartureOffDirection`]) or in its
            /// reverse ([`PathError::JunctionCusp`]), a tip on a fillet's
            /// bound arrival ([`PathError::ArcLegOnBoundArrival`]), and an
            /// `End` whose target is on the heading's line behind the tip
            /// or at it ([`PathError::DegenerateArcChord`]; ahead, the leg
            /// is the straight segment).
            on [T: ArcCarrierScalar, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn arc_to [<S: super::family::ArcLeg<T, F, HasAng>>(self, spec: S, tol: Tol) -> S::Out] {
                <S as super::family::ArcLeg<T, F, HasAng>>::leg_from(self, spec, tol)
            }
            arms {
                DirectedPlain(p0) specs [ARC_TO_DIRECTED] => do_arc_to_directed(p0, spec, TipState::DirectedPlain, tol),
                DirectedIncoming(p0) specs [ARC_TO_DIRECTED] =>
                    do_arc_to_directed(p0, spec, TipState::DirectedIncoming, tol),
            }
        }
    }

    #[doc = " Spelled `ellipse_to(Stretched { c, along, factor, winding, p })`: the"]
    #[doc = " arc of an ellipse, a circle stretched along one direction."]
    verb EllipseTo {
        #[doc = " The ellipse's centre."]
        c: Point2<T>,
        #[doc = " The direction the circle is stretched along. Only its ratio is read."]
        along: geom_core::Vec2<T>,
        #[doc = " The ellipse's size along `along` over its size across it."]
        factor: T,
        #[doc = " Travel sense about the centre (structural)."]
        winding: ArcSweep,
        #[doc = " The authored endpoint (`Start` closes)."]
        target: Target<T>,
    } = "ellipse_to"
        means "Draws an arc of the ellipse that a circle about a centre, through the tip, becomes when it is stretched along a direction, ending at a point."
        bind { c, along, factor, winding, target } rows {
        row {
            /// **The stretched circle's arc from a point tip**: the circle
            /// about `c` through the tip, stretched by `factor` along
            /// `along`, ending at `p` ([`Stretched`](super::Stretched)).
            /// `p: Start` closes, sharp, and `Start.arrives_tangent()`
            /// closes with the seam's tangency declared and checked.
            ///
            /// Its data fix its own departure, so on a directed point the
            /// §4 item 1 junction check runs on its start tangent, and a
            /// tangent departure refuses
            /// [`PathError::JunctionTurnWithinTolerance`] until `.tangent()`
            /// declares it (the next row).
            ///
            /// **An end that this accepts may still refuse at validation.** It
            /// may stand up to ε off the ellipse, and where the next leg
            /// leaves the arc at a shallow angle the two then cross past the
            /// band of the corner. Validation takes that for the corner's own
            /// where the end is no more than `ε/√2` off and the next leg is no
            /// ellipse arc. An end on the ellipse is accepted (*Not yet* every
            /// end that is accepted here:
            /// `work/ovoid/an-end-that-ellipse-to-accepts-is-refused-at-a-shallow-corner.md`).
            ///
            /// Refusals: a centre within ε_input of either end
            /// ([`PathError::DegenerateArcCenter`]); an `along` that names
            /// no direction ([`PathError::ZeroDirection`]); a `factor`
            /// that is not positive
            /// ([`PathError::NonpositiveStretchFactor`]), or that leaves
            /// the ellipse no size along one of its axes
            /// ([`PathError::DegenerateStretch`]); an end off the ellipse
            /// through the tip ([`PathError::StretchEndOffEllipse`], checked
            /// and never repaired); and coincident ends
            /// ([`PathError::DegenerateEllipseChord`]). Any other `factor`
            /// draws, 1 included: validation stores a nearly round leg as a
            /// circle's arc where one stands in for it.
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, NoAng>;
            fn ellipse_to [<S: super::EllipseLeg<T, F, NoAng>>(self, spec: S, tol: Tol) -> S::Out] {
                <S as super::EllipseLeg<T, F, NoAng>>::ellipse_from(self, spec, tol)
            }
            arms {
                PlainPoint(p0) => do_ellipse_to(p0, super::Stretched { c, along, factor, winding, p: target }, tol),
                DirectedPoint(p0) => do_ellipse_to(p0, super::Stretched { c, along, factor, winding, p: target }, tol),
            }
        }
        row {
            /// **The same leg from a bound direction, checked**
            /// (PATHS-DESIGN §2 "Legs"): the ellipse's own start tangent
            /// must be the direction that `.tangent()`, `.cusp()`,
            /// `.turn(δ)`, `.angle(θ)` or `.toward(dx, dy)` bound, as an
            /// angle levered by the ellipse arc's arm at the tip, and after
            /// `.tangent()` or `.cusp()` by no more than the arm of the leg
            /// before, as every reading of that joint is. So
            /// `.tangent().ellipse_to(…)` is the smooth joint into an
            /// ellipse arc.
            ///
            /// Refusals, beside the point row's: a departure off the
            /// direction ([`PathError::DepartureOffDirection`]), one in its
            /// reverse ([`PathError::JunctionCusp`]), and a tip on a
            /// fillet's bound arrival ([`PathError::ArcLegOnBoundArrival`]).
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn ellipse_to [<S: super::EllipseLeg<T, F, HasAng>>(self, spec: S, tol: Tol) -> S::Out] {
                <S as super::EllipseLeg<T, F, HasAng>>::ellipse_from(self, spec, tol)
            }
            arms {
                DirectedPlain(p0) => do_ellipse_to(p0, super::Stretched { c, along, factor, winding, p: target }, tol),
                DirectedIncoming(p0) => do_ellipse_to(p0, super::Stretched { c, along, factor, winding, p: target }, tol),
            }
        }
    }

    #[doc = " Spelled `arc_onto(target)`: the mirror of `arc_to(End { p })`."]
    verb ArcOnto(DirectedTarget<T>) = "arc_onto"
        means "Draws the arc to a point that arrives there along a given direction" closing ", or to the start to close the loop."
        bind (target) rows {
        row {
            /// **The arc known by how it ARRIVES** (PATHS-DESIGN §2a item 6):
            /// `arc_onto((p, dir))` ends at `p` along `dir`, a
            /// [`Direction`]; `arc_onto(Start.arrives(dir))` closes, the seam
            /// classified; `arc_onto(Start.arrives_tangent())` closes along
            /// `Start`'s own direction, the seam's joint constructed.
            ///
            /// The departure is DERIVED — the arrival reflected across the
            /// chord — and on a leg end it is junction-checked like any arc
            /// leg's start tangent: a tangent departure refuses
            /// [`PathError::JunctionTurnWithinTolerance`], whose spelling is
            /// `.tangent().arc_to(End { p })`. The degeneracies are
            /// [`End`](super::End)'s: an arrival along the chord ahead is a
            /// straight segment, behind it or at the tip
            /// [`PathError::DegenerateArcChord`]. On a fillet arrival's
            /// bare anchor it refuses [`PathError::ArcLegOnOpenFillet`].
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, NoAng>;
            fn arc_onto [<Tgt: super::OntoTarget<T, F, NoAng>>(self, target: Tgt, tol: Tol) -> Tgt::Out] {
                <Tgt as super::OntoTarget<T, F, NoAng>>::onto_from(self, target, tol)
            }
            arms {
                PlainPoint(p0) => do_arc_onto(p0, target, tol),
                DirectedPoint(p0) => do_arc_onto(p0, target, tol),
            }
        }
        row {
            /// **The same arc from a bound direction, checked**
            /// (PATHS-DESIGN §2 "Legs"): the derived departure must be the
            /// direction that `.tangent()`, `.cusp()`, `.turn(δ)`,
            /// `.angle(θ)` or `.toward(dx, dy)` bound, as `arc_to`'s
            /// self-aiming modes are held to it. So an arc may be declared
            /// tangent at both ends,
            /// `.tangent().arc_onto(Start.arrives_tangent())`: its arrival
            /// is constructed and its departure checked.
            ///
            /// Refusals, beside the point row's: a departure off the
            /// direction ([`PathError::DepartureOffDirection`]), one in its
            /// reverse ([`PathError::JunctionCusp`]), and a tip on a
            /// fillet's bound arrival ([`PathError::ArcLegOnBoundArrival`]).
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn arc_onto [<Tgt: super::OntoTarget<T, F, HasAng>>(self, target: Tgt, tol: Tol) -> Tgt::Out] {
                <Tgt as super::OntoTarget<T, F, HasAng>>::onto_from(self, target, tol)
            }
            arms {
                DirectedPlain(p0) => do_arc_onto(p0, target, tol),
                DirectedIncoming(p0) => do_arc_onto(p0, target, tol),
            }
        }
    }

    #[doc = " Spelled `.fillet(r)`: line incoming (the tangent ray), line arrival."]
    verb Fillet {
        #[doc = " The fillet radius."]
        radius: T,
    } = "fillet"
        means "Rounds the corner between the tip's ray and the next straight side with an arc of a given radius."
        bind { radius } rows {
        row {
            /// Opens a corner fillet of radius `radius`: consumes the incoming
            /// Directed (the departure ray) and opens the arrival side Open,
            /// bound in either order (`.at(dd).angle(θ)`, `.angle(θ).at(dd)`,
            /// or `.to(Start)` for the seam). Once the arrival is Directed the
            /// r-arc tangent to both carriers is inserted at their implicit
            /// virtual corner, trimming both — the corner is never authored
            /// (it exists only as the carrier intersection), and authoring a
            /// point then filleting it away is unrepresentable.
            ///
            /// `.tangent().fillet(r)` is RAY EXTENSION: the incoming side is
            /// the ray ahead of the leg end, whatever leg came before, and the
            /// piece of it that the trim leaves is a line leg of its own.
            ///
            /// `radius` must classify definitely positive
            /// ([`PathError::NonpositiveFilletRadius`] otherwise), gated here —
            /// before an arrival can be authored against a fillet that has no
            /// tangent construction to offer.
            on [T: Decide, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn fillet [(
                mut self,
                radius: T,
                tol: Tol,
            ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>>] {
                self.core.record(Step::Fillet { radius });
                self.fillet_kernel(radius, tol)
            }
            arms {
                DirectedPlain(p0) => Ok(Applied::Tip(DynTip::Open(p0.fillet(radius, tol)?))),
                DirectedIncoming(p0) => Ok(Applied::Tip(DynTip::Open(p0.fillet(radius, tol)?))),
            }
        }
    }

    #[doc = " Spelled `fillet_arc(r, spec)`: line incoming, ARC arrival per the spec."]
    verb FilletArc {
        #[doc = " The fillet radius."]
        radius: T,
        #[doc = " The arc-arrival spec."]
        spec: ArcData<T>,
    } = "fillet_arc"
        means "Rounds the corner between the tip's ray and a following arc side with an arc of a given radius."
        bind { radius, spec } rows {
        row {
            /// **§2c**: line incoming, ARC arrival — consumes the directed tip
            /// (the incoming side is its ray) and opens/resolves the arc
            /// arrival per the spec mode's own completion story.
            on [T: ArcCarrierScalar, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn fillet_arc [<S: super::family::ArrivalSpec<T>>(
                mut self,
                radius: T,
                spec: S,
                tol: Tol,
            ) -> S::Out] {
                self.core.record(Step::FilletArc {
                    radius,
                    spec: super::family::ArrivalSpec::to_wire(&spec),
                });
                self.fillet_arc_kernel(radius, spec, tol)
            }
            arms {
                DirectedPlain(p0) specs [ARRIVAL] => do_arrival(
                    recording(p0, Step::FilletArc { radius, spec }).fillet_kernel(radius, tol)?,
                    spec,
                    TipState::DirectedPlain,
                    Verb::FilletArc,
                    tol,
                ),
                DirectedIncoming(p0) specs [ARRIVAL] => do_arrival(
                    recording(p0, Step::FilletArc { radius, spec }).fillet_kernel(radius, tol)?,
                    spec,
                    TipState::DirectedIncoming,
                    Verb::FilletArc,
                    tol,
                ),
            }
        }
    }

    #[doc = " Spelled `arc_fillet(spec, r)`: fused ARC incoming, line arrival."]
    verb ArcFillet {
        #[doc = " The fused incoming-arc spec."]
        spec: ArcData<T>,
        #[doc = " The fillet radius."]
        radius: T,
    } = "arc_fillet"
        means "Draws an arc and rounds the corner where it meets the next straight side with an arc of a given radius."
        bind { spec, radius } rows {
        row {
            /// **§2c, the entry fused verb**: authors the ENTRY side ON an arc
            /// carrier — the spec's `p` is the entry anchor, the direction is
            /// the carrier's tangent there (derived, never authored) — and
            /// opens a fillet of `radius` off that carrier, line arrival.
            ///
            /// The entry's carrier and the fillet that trims it are ONE
            /// authoring act, which is what the axiom demands: a fillet that
            /// needs an arc carrier cannot learn it, so it authors it.
            on [] Open;
            fn arc_fillet [<T: ArcCarrierScalar>(
                self,
                spec: Center<T, Point2<T>>,
                radius: T,
                tol: Tol,
            ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>>] {
                let step = Step::ArcFillet {
                    spec: super::family::PointIncoming::to_wire(&spec),
                    radius,
                };
                self.arc_fillet_kernel(step, spec, radius, tol)
            }
            arms {
                Entry specs [FUSED_ENTRY] => {
                    let mut p0 = do_fused_entry(Step::ArcFillet { spec, radius }, spec, radius, Verb::ArcFillet, tol)?;
                    p0.core.adopt(guide());
                    Ok(Applied::Tip(DynTip::Open(p0)))
                }
            }
        }
        row {
            /// **§2c**: fused arc incoming from a PLAIN point tip — the
            /// self-aiming modes author the incoming side's carrier and its
            /// anchor `p` in one act. Line arrival.
            on [T: ArcCarrierScalar] PartialPath<T, HasPos<Plain>, NoAng>;
            fn arc_fillet [<S: super::family::PointIncoming<T>>(
                mut self,
                spec: S,
                radius: T,
                tol: Tol,
            ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>>] {
                self.core.record(Step::ArcFillet {
                    spec: super::family::PointIncoming::to_wire(&spec),
                    radius,
                });
                self.arc_fillet_kernel(spec, radius, tol)
            }
            arms {
                PlainPoint(p0) specs [FUSED_POINT] => Ok(Applied::Tip(DynTip::Open(do_fused_point(
                    recording(p0, Step::ArcFillet { spec, radius }),
                    spec,
                    radius,
                    TipState::PlainPoint,
                    Verb::ArcFillet,
                    tol,
                )?))),
            }
        }
        row {
            /// **§2c**: fused arc incoming from a DIRECTED POINT — the
            /// self-aiming modes, junction-checked at the tip as the sharp
            /// legs check theirs. Line arrival.
            on [T: ArcCarrierScalar] PartialPath<T, HasPos<WithIncoming>, NoAng>;
            fn arc_fillet [<S: super::family::PointIncoming<T>>(
                mut self,
                spec: S,
                radius: T,
                tol: Tol,
            ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>>] {
                self.core.record(Step::ArcFillet {
                    spec: super::family::PointIncoming::to_wire(&spec),
                    radius,
                });
                self.arc_fillet_kernel(spec, radius, tol)
            }
            arms {
                DirectedPoint(p0) specs [FUSED_LEG_END] => Ok(Applied::Tip(DynTip::Open(do_fused_leg_end(
                    recording(p0, Step::ArcFillet { spec, radius }),
                    spec,
                    radius,
                    TipState::DirectedPoint,
                    Verb::ArcFillet,
                    tol,
                )?))),
            }
        }
        row {
            /// **§2c**: fused ARC incoming from a directed tip — the modes
            /// that leave along the bound heading
            /// ([`DirectedIncoming`](super::DirectedIncoming)). `Sweep` and
            /// `ArcLen` derive the endpoint that anchors the side, `End`
            /// authors it, and `Radius` anchors at the tip, so
            /// `.tangent().arc_fillet(Radius { r, side }, ..)` extends the
            /// last piece along an arc of radius `r`. The arc runs on
            /// past its anchor to the fillet of `radius` that trims it. A
            /// trim that would pass the anchor refuses: with
            /// [`CornerReason::AnchorOutsideTrimmedExtent`](super::CornerReason::AnchorOutsideTrimmedExtent)
            /// where the corner is past the anchor and the fillet is too
            /// large, and where the corner itself is before it with
            /// [`CornerReason::OutsideAnchors`](super::CornerReason::OutsideAnchors)
            /// or, more than half a turn before it,
            /// [`CornerReason::PointOffTrimmedRun`](super::CornerReason::PointOffTrimmedRun).
            /// Line arrival.
            on [T: ArcCarrierScalar, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn arc_fillet [<S: super::family::DirectedIncoming<T>>(
                mut self,
                spec: S,
                radius: T,
                tol: Tol,
            ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>>] {
                self.core.record(Step::ArcFillet {
                    spec: super::family::DirectedIncoming::to_wire(&spec),
                    radius,
                });
                self.arc_fillet_kernel(spec, radius, tol)
            }
            arms {
                DirectedPlain(p0) specs [FUSED_DIRECTED] => Ok(Applied::Tip(DynTip::Open(do_fused_directed(
                    recording(p0, Step::ArcFillet { spec, radius }),
                    spec,
                    radius,
                    TipState::DirectedPlain,
                    Verb::ArcFillet,
                    tol,
                )?))),
                DirectedIncoming(p0) specs [FUSED_DIRECTED] => Ok(Applied::Tip(DynTip::Open(do_fused_directed(
                    recording(p0, Step::ArcFillet { spec, radius }),
                    spec,
                    radius,
                    TipState::DirectedIncoming,
                    Verb::ArcFillet,
                    tol,
                )?))),
            }
        }
    }

    #[doc = " Spelled `arc_fillet_arc(spec, r, spec₂)`: fused arc incoming, arc arrival."]
    verb ArcFilletArc {
        #[doc = " The fused incoming-arc spec."]
        spec: ArcData<T>,
        #[doc = " The fillet radius."]
        radius: T,
        #[doc = " The arc-arrival spec."]
        spec2: ArcData<T>,
    } = "arc_fillet_arc"
        means "Draws an arc and rounds the corner where it meets a following arc side with an arc of a given radius."
        bind { spec, radius, spec2 } rows {
        row {
            /// The entry fused verb with an ARC arrival: `arc_fillet` whose
            /// arrival is the spec₂ mode's own completion (a `Center` interior
            /// anchor resolves at the verb; `Center { p: Start }` would close a
            /// two-sided loop; `Radius`/`Via` await their binders).
            on [] Open;
            fn arc_fillet_arc [<T: ArcCarrierScalar, S2: super::family::ArrivalSpec<T>>(
                self,
                spec: Center<T, Point2<T>>,
                radius: T,
                spec2: S2,
                tol: Tol,
            ) -> S2::Out] {
                let step = Step::ArcFilletArc {
                    spec: super::family::PointIncoming::to_wire(&spec),
                    radius,
                    spec2: super::family::ArrivalSpec::to_wire(&spec2),
                };
                self.arc_fillet_arc_kernel(step, spec, radius, spec2, tol)
            }
            arms {
                // The one entry row that both OPENS and RESOLVES a
                // fillet in a single step (the eye): the guide has to
                // be in the core before the arrival half runs, not
                // after the step lands.
                Entry specs [FUSED_ENTRY, ARRIVAL] => {
                    let mut open = do_fused_entry(
                        Step::ArcFilletArc { spec, radius, spec2 },
                        spec,
                        radius,
                        Verb::ArcFilletArc,
                        tol,
                    )?;
                    open.core.adopt(guide());
                    do_arrival(open, spec2, TipState::Entry, Verb::ArcFilletArc, tol)
                }
            }
        }
        row {
            /// **§2c**: fused arc incoming (point modes) AND arc arrival.
            on [T: ArcCarrierScalar] PartialPath<T, HasPos<Plain>, NoAng>;
            fn arc_fillet_arc [
                <Si: super::family::PointIncoming<T>, S2: super::family::ArrivalSpec<T>>(
                    mut self,
                    spec: Si,
                    radius: T,
                    spec2: S2,
                    tol: Tol,
                ) -> S2::Out
            ] {
                self.core.record(Step::ArcFilletArc {
                    spec: super::family::PointIncoming::to_wire(&spec),
                    radius,
                    spec2: super::family::ArrivalSpec::to_wire(&spec2),
                });
                self.arc_fillet_arc_kernel(spec, radius, spec2, tol)
            }
            arms {
                PlainPoint(p0) specs [FUSED_POINT, ARRIVAL] => do_arrival(
                    do_fused_point(recording(p0, Step::ArcFilletArc { spec, radius, spec2 }), spec, radius, TipState::PlainPoint, Verb::ArcFilletArc, tol)?,
                    spec2,
                    TipState::PlainPoint,
                    Verb::ArcFilletArc,
                    tol,
                ),
            }
        }
        row {
            /// **§2c**: fused arc incoming (directed-point modes) AND arc
            /// arrival.
            on [T: ArcCarrierScalar] PartialPath<T, HasPos<WithIncoming>, NoAng>;
            fn arc_fillet_arc [
                <Si: super::family::PointIncoming<T>, S2: super::family::ArrivalSpec<T>>(
                    mut self,
                    spec: Si,
                    radius: T,
                    spec2: S2,
                    tol: Tol,
                ) -> S2::Out
            ] {
                self.core.record(Step::ArcFilletArc {
                    spec: super::family::PointIncoming::to_wire(&spec),
                    radius,
                    spec2: super::family::ArrivalSpec::to_wire(&spec2),
                });
                self.arc_fillet_arc_kernel(spec, radius, spec2, tol)
            }
            arms {
                DirectedPoint(p0) specs [FUSED_LEG_END, ARRIVAL] => do_arrival(
                    do_fused_leg_end(
                        recording(p0, Step::ArcFilletArc { spec, radius, spec2 }),
                        spec,
                        radius,
                        TipState::DirectedPoint,
                        Verb::ArcFilletArc,
                        tol,
                    )?,
                    spec2,
                    TipState::DirectedPoint,
                    Verb::ArcFilletArc,
                    tol,
                ),
            }
        }
        row {
            /// **§2c**: fused arc incoming AND arc arrival.
            on [T: ArcCarrierScalar, F: Flavor] PartialPath<T, HasPos<F>, HasAng>;
            fn arc_fillet_arc [
                <Si: super::family::DirectedIncoming<T>, S2: super::family::ArrivalSpec<T>>(
                    mut self,
                    spec: Si,
                    radius: T,
                    spec2: S2,
                    tol: Tol,
                ) -> S2::Out
            ] {
                self.core.record(Step::ArcFilletArc {
                    spec: super::family::DirectedIncoming::to_wire(&spec),
                    radius,
                    spec2: super::family::ArrivalSpec::to_wire(&spec2),
                });
                self.arc_fillet_arc_kernel(spec, radius, spec2, tol)
            }
            arms {
                DirectedPlain(p0) specs [FUSED_DIRECTED, ARRIVAL] => do_arrival(
                    do_fused_directed(
                        recording(p0, Step::ArcFilletArc { spec, radius, spec2 }),
                        spec,
                        radius,
                        TipState::DirectedPlain,
                        Verb::ArcFilletArc,
                        tol,
                    )?,
                    spec2,
                    TipState::DirectedPlain,
                    Verb::ArcFilletArc,
                    tol,
                ),
                DirectedIncoming(p0) specs [FUSED_DIRECTED, ARRIVAL] => do_arrival(
                    do_fused_directed(
                        recording(p0, Step::ArcFilletArc { spec, radius, spec2 }),
                        spec,
                        radius,
                        TipState::DirectedIncoming,
                        Verb::ArcFilletArc,
                        tol,
                    )?,
                    spec2,
                    TipState::DirectedIncoming,
                    Verb::ArcFilletArc,
                    tol,
                ),
            }
        }
    }

    #[doc = " Spelled `.fillet_one(from, round, to)`: both sides are the step's own data."]
    verb FilletOne(Rounding<T>) = "fillet_one"
        means "Rounds the corner between the side the path leaves along and the side it arrives on, with an arc of a given radius" closing ", and closes the loop where it arrives at the start."
        bind (rounding) rows {
        row {
            /// **One verb for every corner** (PATHS-DESIGN §2, "Fillet"):
            /// `from` is [`Ahead`], the ray along the bound bearing, or an
            /// arc spec, admitted where `arc_to` of it is
            /// ([`FilletIncoming`]); `to` is [`Line::along`](super::Line::along),
            /// [`Line::ends_at`](super::Line::ends_at),
            /// [`Arc::center`](super::Arc::center),
            /// [`Arc::radius`](super::Arc::radius) or
            /// [`Arc::via`](super::Arc::via) ([`FilletArrival`]). Between two
            /// lines `round` is a length, and beside an arc it is
            /// [`Radius`](super::Radius), whose side is the way the path
            /// turns there ([`Rounds`]).
            ///
            /// The step draws all of its pieces: its run in, its arc, and,
            /// where the arrival has an end, its run out. It ends at a leg
            /// end, for `along` at the fillet's tangent point, or closes.
            ///
            /// The corner is where the two sides' carriers meet, and is
            /// never written: two carriers that cross twice turn the path
            /// left at one crossing and right at the other, so `round`
            /// names it, and the other never answers for it. A trim that would pass a written point of
            /// the path refuses
            /// ([`CornerReason::AnchorOutsideTrimmedExtent`](super::CornerReason::AnchorOutsideTrimmedExtent)):
            /// the incoming arc's own, the arrival's end, a `via`'s
            /// through-point, or the entry.
            on [T: ArcCarrierScalar, F: Flavor, A] PartialPath<T, HasPos<F>, A>;
            fn fillet_one [<I: FilletIncoming<T, F, A>, R: Rounds<T, I::Side, O::Side>, O: FilletArrival<T>>(
                mut self,
                from: I,
                round: R,
                to: O,
                tol: Tol,
            ) -> Result<O::Out, PathError<T>>] {
                let rounding = round.rounding(from.written(), to.written());
                self.core.record(Step::FilletOne(rounding));
                self.fillet_one_kernel(&from, round.round(), to, tol)
            }
            arms {
                PlainPoint(p0) specs [FILLET_FROM_POINT] =>
                    do_fillet_at_point(p0, rounding, TipState::PlainPoint, tol),
                DirectedPoint(p0) specs [FILLET_FROM_POINT] =>
                    do_fillet_at_point(p0, rounding, TipState::DirectedPoint, tol),
                DirectedPlain(p0) specs [FILLET_FROM_DIRECTED] =>
                    do_fillet_ahead(p0, rounding, TipState::DirectedPlain, tol),
                DirectedIncoming(p0) specs [FILLET_FROM_DIRECTED] =>
                    do_fillet_ahead(p0, rounding, TipState::DirectedIncoming, tol),
            }
        }
    }

    #[doc = " Spelled `.to(anchor)` on a bound direction: the far-end anchor."]
    verb FarEndTo(Point2<T>) = "to"
        means "Ends a fillet's straight arrival side at an anchor point on it."
        bind (anchor) rows {
        row {
            /// **The far-end anchor** (G1 constructor 4, the W5 wall): binds an
            /// arrival side's position bit to `anchor` AND ends the side there —
            /// the `to`-family's combined step, read on the arrival side.
            ///
            /// PATHS-DESIGN §3 already says every side is anchored by a real
            /// on-path point plus a direction, and `.angle(θ).at(p)` binds
            /// exactly that pair. What was missing was only the ability for the
            /// side to STOP at its anchor: `.at(p)` leaves the tip Directed at
            /// `p`, and the only continuations run PAST it, so a side whose
            /// natural end is its far vertex had to be authored as a synthetic
            /// mid-side anchor plus a length — a point that is not a vertex, and
            /// a number nobody measured. `.to(p)` says the natural thing: this
            /// side ends at `p`.
            ///
            /// It adds no geometry and no new determination — `.angle(θ).to(p)`
            /// fixes exactly what `.angle(θ).at(p)` fixes (the arrival carrier
            /// is the line through `p` in direction θ; the corner is still the
            /// carrier intersection, never authored). The difference is where
            /// the leg terminates, so the fillet resolution, its corner gates,
            /// and the anchor-fit checks are all `.at(p)`'s, unchanged; `p` is
            /// on the final path either way, authored once. The result is a
            /// directed point (incoming tangent θ), so the next verb's junction
            /// check runs exactly as after any leg.
            ///
            /// The direction must be bound FIRST (`.angle(θ).to(p)` /
            /// `.toward(dx, dy).to(p)`): with the anchor as the terminus, the
            /// side's carrier is what the director supplies.
            ///
            /// **Exact trim fit** — the fillet arc reaching `anchor` with no
            /// straight run left — is not an error. The side simply IS the arc:
            /// no degenerate segment is emitted, the tip carries the arc as its
            /// incoming carrier, the arc's outgoing joint is left unconstructed
            /// (the side ends here, so the next direction is free — a joint
            /// there would be a claim, not a construction), and one vertex ends
            /// the side, not two a hair apart: the authored anchor on an
            /// arc-carrier fillet (a Zero fit lands the fillet there), and on a
            /// straight pair the tangent point the fit gate classified as within
            /// ε of it, as the hand door does.
            ///
            /// Targeting [`Start`] with the far-end form is deliberately NOT
            /// in this surface; see the module docs.
            on [T: Decide] PartialPath<T, NoPos, HasAng>;
            fn to [(
                mut self,
                anchor: Point2<T>,
                tol: Tol,
            ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>] {
                self.core.record(Step::FarEndTo(anchor));
                self.end_side_at(anchor, tol)
            }
            arms {
                Angle(p0) => Ok(Applied::Tip(DynTip::DirectedPoint(p0.to(anchor, tol)?))),
            }
        }
    }

    #[doc = " Spelled `.to(Start)`: the seam-fillet close (entry vertex retrimmed)."]
    verb CloseTo = "to(Start)"
        means "Closes the loop with the open fillet, which rounds the corner onto the chain's first side."
        bind {} rows {
        row {
            /// The combined binder consuming a directed-point VALUE
            /// (`Open → Directed` in one step). [`Start`] is its canonical
            /// argument, and using it is closing: `.angle(θ).fillet(r)
            /// .to(Start)` is the seam fillet — both carriers bound, nothing
            /// pending, loop closed. (Curve-pose arguments — `c.start()` /
            /// `c.end()` — arrive with NURBS legs in v2; see the module docs.)
            on [T: Decide] PartialPath<T, NoPos, NoAng>;
            fn to [(mut self, target: Start, tol: Tol) -> Result<ClosedLoop<T>, PathError<T>>] {
                let Start = target;
                self.core.record(Step::CloseTo);
                self.close_at_seam(tol)
            }
            arms {
                Open(p0) => Ok(Applied::Closed(p0.to(Start, tol)?)),
            }
        }
    }
    #[doc = " Spelled `circle(centre, r)`: the one-step complete-loop program form."]
    verb Circle {
        #[doc = " The circle's centre."]
        centre: Point2<T>,
        #[doc = " The circle's radius (definitely positive)."]
        radius: T,
    } = "circle"
        means "Draws a whole loop: a circle about a centre."
        bind { centre, radius } rows {
        free {
            /// The circle primitive (G1 constructor 1): a **one-step complete-loop
            /// program form**, not a chain — `circle(centre, r)` IS the whole loop,
            /// so it returns the lowered loop ([`ClosedLoop`]) directly and there is
            /// nothing to continue, close, or bind.
            ///
            /// **It authors no seam.** That is the whole point, and it is what
            /// keeps PQ4 (PATHS-DESIGN §6: a chain's seam sits at a junction or
            /// fillet, never mid-carrier) untouched: a chain still cannot close
            /// mid-carrier, because the split this primitive uses is not authored
            /// at all. The conventional split — two semicircles at the ±x poles,
            /// counterclockwise — is the primitive's PRIVATE lowering, exactly the
            /// M2 closed-carrier precedent: a detail of how a closed carrier
            /// reaches a vertex-and-segment document, not a junction anyone said. The two
            /// joints are same-carrier identities the form constructs, so
            /// validation verifies them and records neither (it is one circle).
            ///
            /// `radius` must classify definitely positive
            /// ([`PathError::NonpositiveCircleRadius`]), through the same funnel as
            /// the other sign gates. A circle is one loop among others: profiles
            /// mix circle loops and chain loops freely (per-loop wholesale, which
            /// is the mixed-authoring rule of §6 read at loop granularity).
            fn circle [<T: Decide>(
                centre: Point2<T>,
                radius: T,
                tol: Tol,
            ) -> Result<ClosedLoop<T>, PathError<T>>] {
                let loop_ = super::circle_kernel(centre, radius, tol)?;
                Ok(ClosedLoop {
                    // A closed carrier resolves no fillet: no gate, no
                    // ladder, nothing discrete to record but the one
                    // step's reach, which is the whole loop.
                    structure: ReplayStructure::carrier(super::StepForm::Circle, loop_.len())?,
                    loop_: ConstructedLoop::carrier(loop_),
                    program: vec![Step::Circle { centre, radius }],
                })
                .inspect(|closed| closed.structure.check_role_lists(&closed.program))
            }
            arms {
                Entry => Ok(Applied::Closed(circle(centre, radius, tol)?)),
            }
        }
    }

    #[doc = " Spelled `circle_split(centre, r, n, phase)`: the declared-subdivision"]
    #[doc = " closed carrier."]
    verb CircleSplit {
        #[doc = " The carrier's centre."]
        centre: Point2<T>,
        #[doc = " The carrier's radius (definitely positive)."]
        radius: T,
        #[doc = " The subdivision count (STRUCTURAL, ≥ 2)."]
        n: usize,
        #[doc = " The first vertex's angle from +x (continuous)."]
        phase: T,
    } = "circle_split"
        means "Draws a whole loop: a circle about a centre, split into equal arcs from a phase angle."
        bind { centre, radius, n, phase } rows {
        free {
            /// The declared-subdivision closed carrier (LIB-SWITCH §0 corpus
            /// ruling): one circle, authored WITH its seam structure — `n` arcs of
            /// equal sweep, the first vertex at angle `phase` from the +x axis,
            /// counterclockwise. Like [`circle`] it is a **one-step complete-loop
            /// program form**, not a chain, so PQ4 is untouched: the vertices are
            /// STRUCTURAL subdivisions of one carrier (same-carrier identities
            /// the form constructs, none recorded), not junctions anyone claimed — the
            /// difference from [`circle`] is only that here the subdivision COUNT
            /// and PHASE are authored data rather than a private lowering detail,
            /// for the loops whose downstream naming depends on the seam count
            /// (the boss corpus document is the recorded use case).
            ///
            /// Numerics, stated plainly: vertex `k` sits at
            /// `centre + radius·(cos θ_k, sin θ_k)`, `θ_k = phase + k·2π/n`, and
            /// every arc sweeps `4·atan(tan(π/(2n)))` about the authored centre at
            /// the authored radius — all through the scalar's libm-pure
            /// trig (D9-deterministic; no exactness promise at axis crossings, the
            /// same posture as `.angle(θ)` directors).
            ///
            /// `radius` must classify definitely positive (the [`circle`] gate,
            /// same funnel row); `n` must lie in `2..=u32::MAX` ([`PathError::CircleSplitCount`]
            /// — a one-vertex full turn's quarter-tangent, `tan(π/2)`, is the
            /// pole). `n` is
            /// structural (a count, never a value); `phase` is continuous.
            fn circle_split [<T: Decide>(
                centre: Point2<T>,
                radius: T,
                n: usize,
                phase: T,
                tol: Tol,
            ) -> Result<ClosedLoop<T>, PathError<T>>] {
                let loop_ = super::circle_split_kernel(centre, radius, n, phase, tol)?;
                Ok(ClosedLoop {
                    // Structural subdivisions of one carrier: still no
                    // fillet resolution anywhere in the form, and the
                    // one step reaches every subdivision.
                    structure: ReplayStructure::carrier(super::StepForm::CircleSplit { n }, loop_.len())?,
                    loop_: ConstructedLoop::carrier(loop_),
                    program: vec![Step::CircleSplit {
                        centre,
                        radius,
                        n,
                        phase,
                    }],
                })
                .inspect(|closed| closed.structure.check_role_lists(&closed.program))
            }
            arms {
                Entry => Ok(Applied::Closed(
                    circle_split(centre, radius, n, phase, tol)?,
                )),
            }
        }
    }

    #[doc = " Spelled `ellipse(centre, along, a, b)`: a whole ellipse as one loop."]
    verb Ellipse {
        #[doc = " The ellipse's centre."]
        centre: Point2<T>,
        #[doc = " The direction the semi-axis `a` lies along. Only its ratio is read,"]
        #[doc = " but its length is checked as a length is: one within the tolerance"]
        #[doc = " of zero refuses, so write it near 1."]
        along: geom_core::Vec2<T>,
        #[doc = " The semi-axis along `along` (definitely positive)."]
        a: T,
        #[doc = " The semi-axis across `along` (definitely positive)."]
        b: T,
    } = "ellipse"
        means "Draws a whole loop: an ellipse about a centre, from its semi-axis along a direction and the one across it."
        bind { centre, along, a, b } rows {
        free {
            /// The whole ellipse (PATHS-DESIGN §2a): a **one-step
            /// complete-loop program form**, as [`circle`] is.
            ///
            /// It lowers to one full turn at one vertex,
            /// `centre + a·along`, counterclockwise, which is the step's
            /// [`PieceRole::Piece`](crate::PieceRole::Piece) `0`. Either
            /// semi-axis may be the longer, and the piece keeps its count
            /// and its name as one passes the other. A full turn has no
            /// joint, so the form constructs none.
            ///
            /// `along` is read as [`.toward`](PartialPath::toward) reads a
            /// ray: only the ratio of its components counts, and a zero one
            /// names no direction ([`PathError::ZeroDirection`]). `a` and
            /// `b` must each classify definitely positive
            /// ([`PathError::NonpositiveEllipseSemiAxis`]). They may be equal:
            /// validation stores the loop as a circle where one stands in
            /// for it, as it does an [`ellipse_to`](PartialPath::ellipse_to).
            fn ellipse [<T: Decide>(
                centre: Point2<T>,
                along: geom_core::Vec2<T>,
                a: T,
                b: T,
                tol: Tol,
            ) -> Result<ClosedLoop<T>, PathError<T>>] {
                let loop_ = super::ellipse::whole(centre, along, a, b, tol)?;
                Ok(ClosedLoop {
                    structure: ReplayStructure::carrier(super::StepForm::Ellipse, loop_.len())?,
                    loop_: ConstructedLoop::from_chain(loop_, Vec::new()),
                    program: vec![Step::Ellipse {
                        centre,
                        along,
                        a,
                        b,
                    }],
                })
                .inspect(|closed| closed.structure.check_role_lists(&closed.program))
            }
            arms {
                Entry => Ok(Applied::Closed(ellipse(centre, along, a, b, tol)?)),
            }
        }
    }

    #[doc = " Spelled `rectangle(centre, width, height)`."]
    verb Rectangle {
        #[doc = " The rectangle's centre."]
        centre: Point2<T>,
        #[doc = " The rectangle's extent along x (definitely positive)."]
        width: T,
        #[doc = " The rectangle's extent along y (definitely positive)."]
        height: T,
    } = "rectangle"
        means "Draws a whole loop: an axis-aligned rectangle about a centre."
        bind { centre, width, height } rows {
        free {
            /// The axis-aligned rectangle (PATHS-DESIGN §1a): a **one-step
            /// complete-loop program form**, as [`circle`] is — the step
            /// keeps the centre, width and height its author wrote, and
            /// determines the whole loop.
            ///
            /// It lowers to four straight legs, counterclockwise from the
            /// lower-left corner `centre − (width, height)/2`; its seam sits
            /// at that corner, a junction, so PQ4 is untouched. Its four
            /// sides are the step's [`PieceRole::Piece`](crate::PieceRole::Piece)
            /// `0..3` in that order: bottom, right, top, left. No joint is
            /// tangent, so the form constructs none.
            ///
            /// `width` and `height` must each classify definitely positive
            /// ([`PathError::NonpositiveRectangleSide`]), through the same
            /// funnel as the other sign gates.
            fn rectangle [<T: Decide>(
                centre: Point2<T>,
                width: T,
                height: T,
                tol: Tol,
            ) -> Result<ClosedLoop<T>, PathError<T>>] {
                let loop_ = super::rectangle_kernel(centre, width, height, tol)?;
                Ok(ClosedLoop {
                    structure: ReplayStructure::carrier(super::StepForm::Rectangle, loop_.len())?,
                    loop_: ConstructedLoop::from_chain(loop_, Vec::new()),
                    program: vec![Step::Rectangle {
                        centre,
                        width,
                        height,
                    }],
                })
                .inspect(|closed| closed.structure.check_role_lists(&closed.program))
            }
            arms {
                Entry => Ok(Applied::Closed(rectangle(centre, width, height, tol)?)),
            }
        }
    }
}

impl<T: Real> Step<T> {
    /// **A test's fixture step built at `U`**: every scalar the author
    /// wrote goes through `f`, and every structural field (a target's
    /// form, an arc's winding and side, a split count) is carried
    /// verbatim. A structural map with no arithmetic, exact wherever
    /// `f` is; test builds only.
    #[must_use]
    #[cfg(any(test, feature = "test-support"))]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> Step<U> {
        // Exhaustive over the step vocabulary, and through the two rungs
        // over the arc-spec modes and the target forms, with no wildcard
        // arm: a variant any of the three gains fails to compile here
        // rather than falling through.
        match *self {
            Step::Start(p) => Step::Start(p.map(&f)),
            Step::At(p) => Step::At(p.map(&f)),
            Step::Angle(theta) => Step::Angle(f(theta)),
            Step::Toward { dx, dy } => Step::Toward {
                dx: f(dx),
                dy: f(dy),
            },
            Step::Tangent => Step::Tangent,
            Step::Cusp => Step::Cusp,
            Step::Turn(delta) => Step::Turn(f(delta)),
            Step::Line(len) => Step::Line(f(len)),
            Step::LineTo(t) => Step::LineTo(t.fixture_at(&f)),
            Step::LineToCoordinate { axis, at } => Step::LineToCoordinate { axis, at: f(at) },
            Step::ArcTo(spec) => Step::ArcTo(spec.fixture_at(&f)),
            Step::EllipseTo {
                c,
                along,
                factor,
                winding,
                target,
            } => Step::EllipseTo {
                c: c.map(&f),
                along: geom_core::Vec2::new(f(along.x), f(along.y)),
                factor: f(factor),
                winding,
                target: target.fixture_at(&f),
            },
            Step::ArcOnto(t) => Step::ArcOnto(t.fixture_at(&f)),
            Step::Fillet { radius } => Step::Fillet { radius: f(radius) },
            Step::FilletArc { radius, spec } => Step::FilletArc {
                radius: f(radius),
                spec: spec.fixture_at(&f),
            },
            Step::ArcFillet { spec, radius } => Step::ArcFillet {
                spec: spec.fixture_at(&f),
                radius: f(radius),
            },
            Step::ArcFilletArc {
                spec,
                radius,
                spec2,
            } => Step::ArcFilletArc {
                spec: spec.fixture_at(&f),
                radius: f(radius),
                spec2: spec2.fixture_at(&f),
            },
            Step::FilletOne(rounding) => Step::FilletOne(rounding.fixture_at(&f)),
            Step::FarEndTo(p) => Step::FarEndTo(p.map(&f)),
            Step::CloseTo => Step::CloseTo,
            Step::Circle { centre, radius } => Step::Circle {
                centre: centre.map(&f),
                radius: f(radius),
            },
            Step::CircleSplit {
                centre,
                radius,
                n,
                phase,
            } => Step::CircleSplit {
                centre: centre.map(&f),
                radius: f(radius),
                n,
                phase: f(phase),
            },
            Step::Ellipse {
                centre,
                along,
                a,
                b,
            } => Step::Ellipse {
                centre: centre.map(&f),
                along: geom_core::Vec2::new(f(along.x), f(along.y)),
                a: f(a),
                b: f(b),
            },
            Step::Rectangle {
                centre,
                width,
                height,
            } => Step::Rectangle {
                centre: centre.map(&f),
                width: f(width),
                height: f(height),
            },
        }
    }
}

impl<T: Real> Target<T> {
    /// The same target at another scalar — [`Step::fixture_at`]'s rung
    /// for the target a verb or an arc spec carries. The form is
    /// structural and travels unchanged.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> Target<U> {
        match *self {
            Target::Point(p) => Target::Point(p.map(f)),
            Target::Start => Target::Start,
            Target::StartArriving => Target::StartArriving,
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> Direction<T> {
    /// [`Target::fixture_at`], for a direction.
    pub(crate) fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> Direction<U> {
        match *self {
            Self::Angle(theta) => Direction::Angle(f(theta)),
            Self::Toward { dx, dy } => Direction::Toward {
                dx: f(dx),
                dy: f(dy),
            },
        }
    }
}

impl<T: Real> DirectedTarget<T> {
    /// [`Target::fixture_at`], for a target with a direction.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> DirectedTarget<U> {
        let ray = |dir: Direction<T>| dir.fixture_at(&f);
        match *self {
            Self::Point { p, dir } => DirectedTarget::Point {
                p: p.map(&f),
                dir: ray(dir),
            },
            Self::Start { dir } => DirectedTarget::Start { dir: ray(dir) },
            Self::StartArriving => DirectedTarget::StartArriving,
        }
    }
}

impl<T: Real> ArcData<T> {
    /// The same arc spec at another scalar — [`Step::fixture_at`]'s
    /// rung for the spec an arc verb carries. The mode, winding and
    /// side are structural and travel unchanged.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> ArcData<U> {
        match *self {
            ArcData::Radius { r, side } => ArcData::Radius { r: f(r), side },
            ArcData::Bulge { target, b } => ArcData::Bulge {
                target: target.fixture_at(&f),
                b: f(b),
            },
            ArcData::Via { q, target } => ArcData::Via {
                q: q.map(&f),
                target: target.fixture_at(&f),
            },
            ArcData::Center { c, winding, target } => ArcData::Center {
                c: c.map(&f),
                winding,
                target: target.fixture_at(&f),
            },
            ArcData::Sweep { r, side, angle } => ArcData::Sweep {
                r: f(r),
                side,
                angle: f(angle),
            },
            ArcData::ArcLen { r, side, len } => ArcData::ArcLen {
                r: f(r),
                side,
                len: f(len),
            },
            ArcData::End { target } => ArcData::End {
                target: target.fixture_at(&f),
            },
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> Rounding<T> {
    /// The same sides and round at another scalar: [`Step::fixture_at`]'s
    /// rung for a round corner.
    pub(crate) fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> Rounding<U> {
        let line = |to: LineArrival<T>| match to {
            LineArrival::Along { p, dir } => LineArrival::Along {
                p: p.map(&f),
                dir: dir.fixture_at(&f),
            },
            LineArrival::EndsAt(end) => LineArrival::EndsAt(end.fixture_at(&f)),
        };
        let arc = |to: ArcArrival<T>| match to {
            ArcArrival::Center { c, winding, target } => ArcArrival::Center {
                c: c.map(&f),
                winding,
                target: target.fixture_at(&f),
            },
            ArcArrival::Radius { r, side, p, dir } => ArcArrival::Radius {
                r: f(r),
                side,
                p: p.map(&f),
                dir: dir.fixture_at(&f),
            },
            ArcArrival::Via { q, end } => ArcArrival::Via {
                q: q.map(&f),
                end: end.fixture_at(&f),
            },
        };
        let round = |round: super::Radius<T>| super::Radius {
            r: f(round.r),
            side: round.side,
        };
        match *self {
            Self::Lines { r, to } => Rounding::Lines {
                r: f(r),
                to: line(to),
            },
            Self::OntoArc { round: r, to } => Rounding::OntoArc {
                round: round(r),
                to: arc(to),
            },
            Self::OffArc { from, round: r, to } => Rounding::OffArc {
                from: from.fixture_at(&f),
                round: round(r),
                to: match to {
                    FilletTo::Line(to) => FilletTo::Line(line(to)),
                    FilletTo::Arc(to) => FilletTo::Arc(arc(to)),
                },
            },
        }
    }
}

/// A closing verb's result: the lowered loop AND the program that
/// produced it.
///
/// Closing verbs return this pair so that one chain yields both
/// consumers' values
/// (PROFILES-V2 §V1: "one authoring surface, two consumers"). Kernel-
/// direct call sites that only want the geometry adapt with
/// [`From`]/`.into()` or by reading [`ClosedLoop::loop_`].
#[derive(Clone, Debug)]
pub struct ClosedLoop<T: Real> {
    /// The lowered loop, carrying the provenance of its construction.
    pub loop_: ConstructedLoop<T>,
    /// The recorded program: replaying it reproduces `loop_` exactly.
    pub program: Vec<Step<T>>,
    /// The discrete choices this lowering made — the third value one
    /// chain yields, beside the loop and the program it recorded. A
    /// derived value like the other two: never persisted, and rebuilt
    /// by any replay of the program.
    pub structure: crate::structure::ReplayStructure,
}

impl<T: Real> From<ClosedLoop<T>> for ConstructedLoop<T> {
    fn from(closed: ClosedLoop<T>) -> Self {
        closed.loop_
    }
}

/// The loop, giving up the provenance ([`ConstructedLoop::into_loop`]):
/// a `ProfileLoop` validates as a table.
impl<T: Real> From<ClosedLoop<T>> for ProfileLoop<T> {
    fn from(closed: ClosedLoop<T>) -> Self {
        closed.loop_.into_loop()
    }
}

// ------------------------------------------------------------------
// Replay refusals
// ------------------------------------------------------------------

/// Which lattice state the driver's tip was in — the `state` half of a
/// [`ReplayErrorKind::Transition`], and the vocabulary the driver's
/// match is written over: the four lattice states (with the marker
/// flavors the surface distinguishes), the §2c arc-arrival states, and
/// the two ends of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipState {
    /// Before the first verb.
    Entry,
    /// `Open` = {}: a fillet's freshly opened LINE arrival side.
    Open,
    /// `Angle` = {angle}: a fillet's line arrival side with its direction
    /// bound, its anchor pending.
    Angle,
    /// `Point` = {position}, plain flavor: no incoming carrier.
    PlainPoint,
    /// `Point` = {position}, directed flavor: a leg end, incoming
    /// tangent available.
    DirectedPoint,
    /// `Directed` = {both}, over a plain position.
    DirectedPlain,
    /// `Directed` = {both}, over a leg-end position.
    DirectedIncoming,
    /// **§2c**: a `Radius` arrival awaiting both binders.
    RadiusArrival,
    /// **§2c**: a `Radius` arrival with its anchor bound.
    RadiusArrivalAt,
    /// **§2c**: a `Radius` arrival with its director bound.
    RadiusArrivalDir,
    /// **§2c**: a `Via` arrival awaiting its director.
    ViaArrival,
    /// **§2c**: a `Via` CLOSE awaiting its director.
    ViaArrivalStart,
    /// The loop is closed; no verb may follow.
    Closed,
}

impl TipState {
    /// The state's name as the transition table spells it.
    #[must_use]
    pub const fn identifier(self) -> &'static str {
        match self {
            Self::Entry => "Entry",
            Self::Open => "Open",
            Self::Angle => "Angle",
            Self::PlainPoint => "PlainPoint",
            Self::DirectedPoint => "DirectedPoint",
            Self::DirectedPlain => "DirectedPlain",
            Self::DirectedIncoming => "DirectedIncoming",
            Self::RadiusArrival => "RadiusArrival",
            Self::RadiusArrivalAt => "RadiusArrivalAt",
            Self::RadiusArrivalDir => "RadiusArrivalDir",
            Self::ViaArrival => "ViaArrival",
            Self::ViaArrivalStart => "ViaArrivalStart",
            Self::Closed => "Closed",
        }
    }
}

/// **What a tip offers a step found from the pen** ([`TipState::pen`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenAt {
    /// No position: the tip holds no pen.
    NoPen,
    /// A position with no direction bound.
    Unheaded,
    /// A position and the direction bound there.
    Heading,
}

impl TipState {
    /// **What a tip in this state offers the pen**: the position
    /// states hold one, headed where a direction is bound. A leg's end is
    /// not: no leg departs along its tangent until `.tangent()` binds it,
    /// though [`Pen::heading`] says it.
    #[must_use]
    pub const fn pen(self) -> PenAt {
        match self {
            Self::PlainPoint | Self::DirectedPoint => PenAt::Unheaded,
            Self::DirectedPlain | Self::DirectedIncoming => PenAt::Heading,
            Self::Entry
            | Self::Open
            | Self::Angle
            | Self::RadiusArrival
            | Self::RadiusArrivalAt
            | Self::RadiusArrivalDir
            | Self::ViaArrival
            | Self::ViaArrivalStart
            | Self::Closed => PenAt::NoPen,
        }
    }

    /// **The verbs this state takes**, in declaration order: every
    /// verb with a row at this state — [`Verb::states`] read the other
    /// way, so the set is the one the replay driver has arms for.
    pub fn verbs(self) -> impl Iterator<Item = Verb> {
        Verb::ALL
            .iter()
            .copied()
            .filter(move |verb| verb.states().contains(&self))
    }

    /// **The sentence for `verb` refused at this state** — or, with
    /// `None`, for a program that ends here — said in `vocabulary`.
    #[must_use]
    pub fn refused(self, verb: Option<Verb>, vocabulary: Vocabulary) -> Refused {
        Refused {
            state: self,
            verb,
            vocabulary,
        }
    }
}

/// Which steps a lattice refusal's reader can write, so its recourse
/// offers only those.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vocabulary {
    /// A [`Step`] program: every verb the table declares, the
    /// complete-loop forms among them.
    Program,
    /// A chain's steps: the complete-loop forms ([`Verb::is_loop_form`])
    /// are loops of their own, not steps a chain can take.
    Chain,
    /// A path's program: a chain's steps, ending open at a leg end
    /// rather than at a step that closes the loop ([`crate::replay_open`]).
    Path,
}

impl Vocabulary {
    /// What the steps the reader writes are read as.
    #[must_use]
    pub fn read_as(self) -> super::words::ReadAs {
        match self {
            Self::Program | Self::Chain => super::words::ReadAs::Loops,
            Self::Path => super::words::ReadAs::Path,
        }
    }
}

/// **The one sentence for a step order the lattice refuses** — the
/// [`ReplayErrorKind::Transition`] pair as a clause, with its recourse
/// ([`Self::recourse`]). Every door that reports the pair renders this,
/// and adds only where it was (step and loop indices) and what class
/// of fault it is.
///
/// The pair is a COORDINATE in the transition table — the row a reader
/// looks up next — so both halves render as the identifier the table
/// declares (`identifier()`): the variant spelling is the lookup key,
/// and a prose paraphrase would not find it. Each is introduced by the noun it is ("verb", "tip state") so
/// the identifier reads as a value in the sentence and not as a dump
/// that leaked into one.
#[derive(Clone, Copy, Debug)]
pub struct Refused {
    state: TipState,
    verb: Option<Verb>,
    vocabulary: Vocabulary,
}

impl Refused {
    /// What the state takes instead, as the refusal's recourse.
    #[must_use]
    pub fn recourse(self) -> Takes {
        Takes(self)
    }
}

impl core::fmt::Display for Refused {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let state = self.state.identifier();
        match self.verb {
            Some(verb) => write!(
                f,
                "the {} verb is not a legal continuation of tip state {state}",
                verb.identifier()
            ),
            None => match (self.vocabulary, self.state) {
                (Vocabulary::Path, TipState::Closed) => {
                    f.write_str("the program closes the loop, and a path ends open")
                }
                (Vocabulary::Path, _) => write!(
                    f,
                    "the program ends at tip state {state}, which is not a leg end"
                ),
                _ => write!(
                    f,
                    "the program ends at tip state {state} without closing the loop"
                ),
            },
        }
    }
}

/// [`Refused::recourse`]: what the refused state takes, in the
/// transition table's identifiers.
///
/// A verb the state HAS a row for was refused on its arc spec, so the
/// clause names the arc-spec modes that row admits ([`arc_specs_at`]),
/// each with its target forms, after what a mode that takes a direction
/// needs first ([`super::words::Heading`]); a verb that a direction would
/// admit is told that; otherwise it names the verbs the state
/// takes in the refusal's [`Vocabulary`], and a closed loop takes none.
#[derive(Clone, Copy, Debug)]
pub struct Takes(Refused);

impl core::fmt::Display for Takes {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fn list<I: Iterator<Item = String>>(
            f: &mut core::fmt::Formatter<'_>,
            items: I,
        ) -> core::fmt::Result {
            let items: Vec<String> = items.collect();
            for (i, item) in items.iter().enumerate() {
                let sep = match (i, items.len() - i) {
                    (0, _) => "",
                    (_, 1) => " or ",
                    _ => ", ",
                };
                write!(f, "{sep}{item}")?;
            }
            Ok(())
        }
        let Refused {
            state,
            verb,
            vocabulary,
            ..
        } = self.0;
        let specs = verb.map_or(&[][..], |verb| arc_specs_at(verb, state));
        if let (Some(verb), false) = (verb, specs.is_empty()) {
            if let Some(heading) = super::words::Heading::first(verb, state) {
                write!(f, "{heading}; otherwise ")?;
            }
            write!(f, "write the {} step's arc spec as ", verb.identifier())?;
            for (slot, forms) in specs.iter().enumerate() {
                if slot > 0 {
                    f.write_str(", then ")?;
                }
                let mut modes: Vec<ArcMode> = Vec::new();
                for &(mode, _) in forms.forms() {
                    if !modes.contains(&mode) {
                        modes.push(mode);
                    }
                }
                list(
                    f,
                    modes.into_iter().map(|mode| {
                        let targets: Vec<&str> =
                            forms.targets(mode).map(TargetKind::identifier).collect();
                        if targets.is_empty() {
                            mode.identifier().to_owned()
                        } else {
                            format!("{}({})", mode.identifier(), targets.join("/"))
                        }
                    }),
                )?;
            }
            return Ok(());
        }
        if let Some(heading) = verb.and_then(|verb| super::words::Heading::first(verb, state)) {
            return write!(f, "{heading}");
        }
        let mut takes = state
            .verbs()
            .filter(|verb| {
                verb.is_offered()
                    && !(matches!(vocabulary, Vocabulary::Chain | Vocabulary::Path)
                        && verb.is_loop_form())
            })
            .peekable();
        if takes.peek().is_none() {
            return f.write_str(match vocabulary {
                Vocabulary::Path => {
                    "end the program at a leg end, before any step that targets Start"
                }
                Vocabulary::Program | Vocabulary::Chain => {
                    "end the program at the step that closed the loop"
                }
            });
        }
        f.write_str("continue with ")?;
        list(f, takes.map(|verb| verb.identifier().to_owned()))
    }
}

/// Why a replay refused, and at which step.
///
/// Step indices are into the program slice; for a program that ENDS
/// without closing the step is the length (one past the last step),
/// and the kind's `verb` is then `None`. The error holds the step the
/// replay was applying ([`Self::raised_at`]); the step it is about
/// ([`Self::step`]) is read off the kind, so the two cannot disagree: a
/// refusal a later step raises about an earlier one
/// ([`PathError::Deferred`]: a fillet resolved where its arrival is
/// fixed, a stored form re-read where the loop closes) is about the
/// earlier step.
#[derive(Clone, Debug)]
pub struct ReplayError<T: Real> {
    /// The step being applied when the replay refused.
    applying: usize,
    /// What the replay was reading the program as: a loop's
    /// ([`Vocabulary::Program`]) or a path's ([`Vocabulary::Path`]).
    vocabulary: Vocabulary,
    /// The verb of the step before the one being applied.
    after: Option<Verb>,
    /// The refusal class.
    pub kind: ReplayErrorKind<T>,
}

/// The two classes of replay refusal, deliberately different
/// (PROFILES-V2 §V1).
#[derive(Clone, Debug)]
pub enum ReplayErrorKind<T: Real> {
    /// **A step that does not follow** — the step's verb (or its spec
    /// MODE, for the ArcData-carrying steps) is not well-typed at the
    /// tip's state. The typed surface cannot write one. A list of steps
    /// written one at a time can, on its way to being an outline.
    ///
    /// `verb` is `None` when the program simply ENDED in `state`
    /// without a closing verb ([`ReplayError::is_unfinished`]).
    Transition {
        /// The tip's lattice state.
        state: TipState,
        /// The verb that is ill-typed there, or `None` for
        /// end-of-program.
        verb: Option<Verb>,
    },
    /// **Geometry refusal** — the chain is well-typed but the geometry
    /// refuses. This class CAN exist at rest: once arguments carry
    /// expressions, whether a program elaborates depends on the
    /// parameter binding.
    Path(PathError<T>),
}

impl<T: Real> ReplayError<T> {
    /// What the step at `applying` refused.
    #[must_use]
    pub fn new(applying: usize, kind: ReplayErrorKind<T>) -> Self {
        Self {
            applying,
            vocabulary: Vocabulary::Program,
            after: None,
            kind,
        }
    }

    /// The same refusal, of the program `steps` read in `vocabulary`.
    pub(super) fn read_as(self, vocabulary: Vocabulary, steps: &[Step<T>]) -> Self {
        let after = (self.applying.checked_sub(1)).and_then(|at| steps.get(at));
        Self {
            vocabulary,
            after: after.map(Step::verb),
            ..self
        }
    }

    /// The verb of the step before the one the replay was applying
    /// ([`Self::raised_at`]), the last step's where the program ended;
    /// `None` at the first.
    #[must_use]
    pub fn after(&self) -> Option<Verb> {
        self.after
    }

    /// **The decision's story** ([`PathError::story`]), where the
    /// refusal is the geometry's and its story is written.
    #[must_use]
    pub fn story(&self) -> Option<geom_core::Story<crate::path::PathLever>> {
        match &self.kind {
            ReplayErrorKind::Path(source) => source.story(),
            ReplayErrorKind::Transition { .. } => None,
        }
    }

    /// **Whether the program is only unfinished**: every step follows
    /// the one before it, and it ends before it is the loop, or the
    /// path, it was read as. A path that closed has gone past its end,
    /// and is not.
    #[must_use]
    pub fn is_unfinished(&self) -> bool {
        matches!(
            self.kind,
            ReplayErrorKind::Transition { state, verb: None } if state != TipState::Closed
        )
    }

    /// What the replay read the program as, which a lattice refusal's
    /// sentence is said in ([`TipState::refused`]).
    #[must_use]
    pub fn vocabulary(&self) -> Vocabulary {
        self.vocabulary
    }

    /// The step the refusal is about: the one whose arguments its
    /// recourse edits — [`Self::raised_at`], or the earlier step a
    /// deferred refusal names ([`PathError::step`]).
    #[must_use]
    pub fn step(&self) -> usize {
        match &self.kind {
            ReplayErrorKind::Path(source) => source.step().unwrap_or(self.applying),
            ReplayErrorKind::Transition { .. } => self.applying,
        }
    }

    /// The step the replay was applying when it refused. The replay
    /// got through every step before it, so this, not [`Self::step`],
    /// is how far a replay reached.
    #[must_use]
    pub fn raised_at(&self) -> usize {
        self.applying
    }

    fn transition(step: usize, state: TipState, verb: Verb) -> Self {
        Self::new(
            step,
            ReplayErrorKind::Transition {
                state,
                verb: Some(verb),
            },
        )
    }
}

// The lattice arms are [`Refused`]'s sentence, at the step.
//
// A sentence about the STEP an API reader WROTE in the typed surface's
// vocabulary is the other case and takes the other rendering: `Verb`'s
// own `Display` gives the authoring spelling (the method name the row
// declares). A GUI words a verb for a person itself; the viewer's
// phrases are its own (`profile::Verb::phrase`).
impl<T: Real> core::fmt::Display for ReplayError<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        geom_core::Tell::tell(self, geom_core::Notation::CANONICAL, f)
    }
}

impl<T: Real> geom_core::Tell for ReplayError<T> {
    fn tell(
        &self,
        notation: geom_core::Notation,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        match &self.kind {
            ReplayErrorKind::Transition { state, verb } => {
                let refused = state.refused(*verb, self.vocabulary);
                write!(
                    f,
                    "step {}: {refused}. {}",
                    self.applying,
                    geom_core::Recourse(refused.recourse())
                )
            }
            // A deferred refusal's sentence opens on the step it names.
            ReplayErrorKind::Path(source) if source.step().is_some() => {
                write!(f, "{}", source.told_in(notation))
            }
            ReplayErrorKind::Path(source) => {
                write!(f, "step {}: {}", self.applying, source.told_in(notation))
            }
        }
    }
}

impl<T: Real> std::error::Error for ReplayError<T> {}

// ------------------------------------------------------------------
// The replay driver
// ------------------------------------------------------------------

impl<T: Real> From<PathError<T>> for ReplayErrorKind<T> {
    fn from(source: PathError<T>) -> Self {
        ReplayErrorKind::Path(source)
    }
}

/// The in-flight tip: one variant per lattice state, each carrying the
/// TYPED value for that state — a match arm on (variant, verb) can only
/// call a binder that is well-typed at that state, so an illegal
/// transition cannot be spelled and no binder body is duplicated.
enum DynTip<T: Real> {
    Entry,
    Open(PartialPath<T, NoPos, NoAng>),
    Angle(PartialPath<T, NoPos, HasAng>),
    PlainPoint(PartialPath<T, HasPos<Plain>, NoAng>),
    DirectedPoint(PartialPath<T, HasPos<WithIncoming>, NoAng>),
    DirectedPlain(PartialPath<T, HasPos<Plain>, HasAng>),
    DirectedIncoming(PartialPath<T, HasPos<WithIncoming>, HasAng>),
    RadiusArrival(super::family::RadiusArrival<T>),
    RadiusArrivalAt(super::family::RadiusArrivalAt<T>),
    RadiusArrivalDir(super::family::RadiusArrivalDir<T>),
    ViaArrival(super::family::ViaArrival<T>),
    ViaArrivalStart(super::family::ViaArrivalStart<T>),
}

impl<T: Real> DynTip<T> {
    fn state(&self) -> TipState {
        match self {
            DynTip::Entry => TipState::Entry,
            DynTip::Open(_) => TipState::Open,
            DynTip::Angle(_) => TipState::Angle,
            DynTip::PlainPoint(_) => TipState::PlainPoint,
            DynTip::DirectedPoint(_) => TipState::DirectedPoint,
            DynTip::DirectedPlain(_) => TipState::DirectedPlain,
            DynTip::DirectedIncoming(_) => TipState::DirectedIncoming,
            DynTip::RadiusArrival(_) => TipState::RadiusArrival,
            DynTip::RadiusArrivalAt(_) => TipState::RadiusArrivalAt,
            DynTip::RadiusArrivalDir(_) => TipState::RadiusArrivalDir,
            DynTip::ViaArrival(_) => TipState::ViaArrival,
            DynTip::ViaArrivalStart(_) => TipState::ViaArrivalStart,
        }
    }

    /// The chain's core, which every tip past the entry holds.
    fn core(&self) -> Option<&super::Core<T>> {
        Some(match self {
            DynTip::Entry => return None,
            DynTip::Open(p) => &p.core,
            DynTip::Angle(p) => &p.core,
            DynTip::PlainPoint(p) => &p.core,
            DynTip::DirectedPoint(p) => &p.core,
            DynTip::DirectedPlain(p) => &p.core,
            DynTip::DirectedIncoming(p) => &p.core,
            DynTip::RadiusArrival(p) => p.core(),
            DynTip::RadiusArrivalAt(p) => p.core(),
            DynTip::RadiusArrivalDir(p) => p.core(),
            DynTip::ViaArrival(p) => p.core(),
            DynTip::ViaArrivalStart(p) => p.core(),
        })
    }
}

/// What applying one step produced.
// The tip is the per-step value, moved once a step; boxing it would
// allocate on every step to slim the one that closes.
#[allow(clippy::large_enum_variant)]
enum Applied<T: Real> {
    /// The chain continues at this tip.
    Tip(DynTip<T>),
    /// The step closed the loop, yielding the chain's whole result:
    /// the loop, the program, and the structure its resolutions chose.
    Closed(ClosedLoop<T>),
}

type Applying<T> = Result<Applied<T>, ReplayErrorKind<T>>;

// The flavor-generic target dispatchers. Each branch names exactly ONE
// binder — the one well-typed at that (state, verb, target/mode).

fn do_line_to<T: Decide, F: Flavor, A>(
    p: PartialPath<T, HasPos<F>, A>,
    t: Target<T>,
    tol: Tol,
) -> Applying<T>
where
    PartialPath<T, HasPos<F>, A>: super::sealed::StraightLeg<T>,
{
    use super::LineTarget;
    match t {
        Target::Point(q) => Ok(Applied::Tip(DynTip::DirectedPoint(LineTarget::line_from(
            p, q, tol,
        )?))),
        Target::Start => Ok(Applied::Closed(LineTarget::line_from(p, Start, tol)?)),
        // Every closer takes it: the token declares the seam's JOINT,
        // not the shape of the leg reaching it (Ev, in-chat,
        // 2026-09-02), so a straight leg declares a tangent seam joint
        // exactly as a closing arc does.
        Target::StartArriving => Ok(Applied::Closed(LineTarget::line_from(
            p,
            Start.arrives_tangent(),
            tol,
        )?)),
    }
}

fn do_line_to_coordinate<T: Decide, F: Flavor>(
    p: PartialPath<T, HasPos<F>, HasAng>,
    axis: super::CoordinateAxis,
    at: T,
    tol: Tol,
) -> Applying<T> {
    Ok(Applied::Tip(DynTip::DirectedPoint(
        p.line_to_coordinate(axis, at, tol)?,
    )))
}

fn do_ellipse_to<T: Decide, F: Flavor, A>(
    p: PartialPath<T, HasPos<F>, A>,
    spec: super::Stretched<T, Target<T>>,
    tol: Tol,
) -> Applying<T> {
    use super::EllipseLeg;
    match spec.p {
        Target::Point(q) => Ok(Applied::Tip(DynTip::DirectedPoint(
            EllipseLeg::ellipse_from(p, spec.ending(q), tol)?,
        ))),
        Target::Start => Ok(Applied::Closed(EllipseLeg::ellipse_from(
            p,
            spec.ending(Start),
            tol,
        )?)),
        Target::StartArriving => Ok(Applied::Closed(EllipseLeg::ellipse_from(
            p,
            spec.ending(Start.arrives_tangent()),
            tol,
        )?)),
    }
}

fn do_arc_onto<T: Decide, F: Flavor, A>(
    path: PartialPath<T, HasPos<F>, A>,
    t: DirectedTarget<T>,
    tol: Tol,
) -> Applying<T> {
    use super::OntoTarget;
    match t {
        DirectedTarget::Point { p, dir } => Ok(Applied::Tip(DynTip::DirectedPoint(
            OntoTarget::onto_from(path, (p, dir), tol)?,
        ))),
        DirectedTarget::Start { dir } => Ok(Applied::Closed(OntoTarget::onto_from(
            path,
            Start.arrives(dir),
            tol,
        )?)),
        DirectedTarget::StartArriving => Ok(Applied::Closed(OntoTarget::onto_from(
            path,
            Start.arrives_tangent(),
            tol,
        )?)),
    }
}

// ------------------------------------------------------------------
// The arc-spec dispatchers
// ------------------------------------------------------------------

/// **The arc-spec forms one dispatcher admits** — one (mode, target
/// form) pair per arm it serves, in declaration order. The target form
/// is `None` for the endpoint-free modes (`Radius`, `Sweep`, `ArcLen`),
/// which carry no target.
///
/// Read off the dispatcher's own arms by `spec_dispatch!`, so the set
/// a form offers is the set the replay accepts: a pair is listed here
/// exactly when its arm exists. [`arc_specs_at`] says which dispatcher
/// a (verb, state) cell's spec goes through.
#[derive(Debug)]
pub struct SpecForms {
    forms: &'static [(ArcMode, Option<TargetKind>)],
}

impl SpecForms {
    /// Every admitted (mode, target form) pair, in declaration order.
    #[must_use]
    pub fn forms(&self) -> &'static [(ArcMode, Option<TargetKind>)] {
        self.forms
    }

    /// Whether `mode` is admitted with at least one target form.
    #[must_use]
    pub fn admits_mode(&self, mode: ArcMode) -> bool {
        self.forms.iter().any(|&(m, _)| m == mode)
    }

    /// Whether `mode` is admitted with the target form `target`
    /// (`None` for the endpoint-free modes).
    #[must_use]
    pub fn admits(&self, mode: ArcMode, target: Option<TargetKind>) -> bool {
        self.forms.contains(&(mode, target))
    }

    /// The target forms `mode` is admitted with, in declaration order;
    /// empty for an endpoint-free mode and for a refused one.
    pub fn targets(&self, mode: ArcMode) -> impl Iterator<Item = TargetKind> + 'static {
        self.forms
            .iter()
            .filter(move |&&(m, _)| m == mode)
            .filter_map(|&(_, target)| target)
    }
}

macro_rules! spec_target {
    () => {
        None
    };
    ($tk:ident) => {
        Some(TargetKind::$tk)
    };
}

/// **One arc-spec dispatcher, declared once, projected twice**: the
/// `match` the driver runs and the [`SpecForms`] a form reads.
///
/// ```text
/// forms NAME;                                // the SpecForms const
/// fn name [ <generics>(params) -> Out ]      // the dispatcher
/// match spec refuse <refusal expr>;          // scrutinee; what a
///                                            // refused form raises
/// admit {
///     Mode { fields } @ Form(binding) => expr,   // a mode with a target
///     Mode { fields } => expr,                   // a mode with none
/// }
/// refuse { Mode @ Form, Mode, … }
/// ```
///
/// An `admit` arm is one (mode, target form) pair: it expands into the
/// match arm AND the pair's entry in the forms, so the two cannot
/// disagree. The `refuse` list names every other cell — there is no
/// wildcard, so a mode or target form the vocabulary gains breaks every
/// dispatcher until it is ADJUDICATED at each, and rustc's
/// unreachable-pattern check catches a cell named twice. A refused cell
/// is a lattice violation: unrepresentable on the typed surface, a
/// [`ReplayErrorKind::Transition`] at the wire.
macro_rules! spec_dispatch {
    (
        $(#[doc = $doc:literal])*
        forms $forms:ident;
        fn $name:ident [ $($sig:tt)* ]
        match $spec:ident refuse $refusal:expr;
        admit {
            $(
                $mode:ident { $($f:ident),* } $(@ $tk:ident $(( $bind:ident ))?)? => $arm:expr,
            )*
        }
        refuse { $( $rmode:ident $(@ $rtk:ident)? ),* $(,)? }
    ) => {
        $(#[doc = $doc])*
        pub const $forms: SpecForms = SpecForms {
            forms: &[ $( (ArcMode::$mode, spec_target!($($tk)?)) ),* ],
        };

        $(#[doc = $doc])*
        fn $name $($sig)* {
            match $spec {
                $( ArcData::$mode { $($f,)* $(target: Target::$tk $(($bind))?)? } => $arm, )*
                $( ArcData::$rmode { $(target: Target::$rtk { .. },)? .. } )|* => Err($refusal),
            }
        }
    };
}

// A declared seam ARRIVAL (`StartArriving`) rides the closing verbs'
// TARGET (PATHS-DESIGN §6's revised PQ4), so every leg whose mode
// names a target takes it: its data fix the end direction, and the token CHECKS it.
// Of the arrivals, `Center` fixes its end direction and is checked;
// `Via` leaves it to the director, which the token SUPPLIES, so that
// close completes at the verb.

/// **An `arc_to` dispatcher**: a [`spec_dispatch!`] whose arms are its
/// tip's `own`, then the self-aiming modes at every target form, which each
/// tip admits. `$p` and `$tol` are the names its signature gives the path
/// and the tolerance.
macro_rules! arc_leg_dispatch {
    (
        $(#[doc = $doc:literal])*
        forms $forms:ident;
        fn $name:ident [ $($sig:tt)* ]
        ($p:ident, $spec:ident, $state:ident, $tol:ident)
        own { $($own:tt)* }
        refuse { $($refuse:tt)* }
    ) => {
        spec_dispatch! {
            $(#[doc = $doc])*
            forms $forms;
            fn $name [ $($sig)* ]
            match $spec refuse ReplayErrorKind::Transition {
                state: $state,
                verb: Some(Verb::ArcTo),
            };
            admit {
                $($own)*
                Bulge { b } @ Point(q) => Ok(Applied::Tip(DynTip::DirectedPoint(
                    $p.arc_to(Bulge { p: q, b }, $tol)?,
                ))),
                Bulge { b } @ Start => Ok(Applied::Closed($p.arc_to(Bulge { p: Start, b }, $tol)?)),
                // The sharp arc seam with its tangent joint declared.
                Bulge { b } @ StartArriving => Ok(Applied::Closed($p.arc_to(
                    Bulge {
                        p: Start.arrives_tangent(),
                        b,
                    },
                    $tol,
                )?)),
                Via { q } @ Point(t) => Ok(Applied::Tip(DynTip::DirectedPoint(
                    $p.arc_to(Via { q, p: t }, $tol)?,
                ))),
                Via { q } @ Start => Ok(Applied::Closed($p.arc_to(Via { q, p: Start }, $tol)?)),
                Via { q } @ StartArriving => Ok(Applied::Closed($p.arc_to(
                    Via {
                        q,
                        p: Start.arrives_tangent(),
                    },
                    $tol,
                )?)),
                Center { c, winding } @ Point(t) => Ok(Applied::Tip(DynTip::DirectedPoint(
                    $p.arc_to(Center { c, winding, p: t }, $tol)?,
                ))),
                Center { c, winding } @ Start => Ok(Applied::Closed($p.arc_to(
                    Center {
                        c,
                        winding,
                        p: Start,
                    },
                    $tol,
                )?)),
                Center { c, winding } @ StartArriving => Ok(Applied::Closed($p.arc_to(
                    Center {
                        c,
                        winding,
                        p: Start.arrives_tangent(),
                    },
                    $tol,
                )?)),
            }
            refuse { $($refuse)* }
        }
    };
}

arc_leg_dispatch! {
    /// The sharp arc leg from a Point tip: the self-aiming modes.
    forms ARC_TO_POINT;
    fn do_arc_to_point [<T: ArcCarrierScalar, F: Flavor>(
        p: PartialPath<T, HasPos<F>, NoAng>,
        spec: ArcData<T>,
        state: TipState,
        tol: Tol,
    ) -> Applying<T>]
    (p, spec, state, tol)
    own {}
    refuse { Radius, Sweep, ArcLen, End }
}

arc_leg_dispatch! {
    /// The arc leg from a Directed tip: the modes that leave along the
    /// bound heading, and the self-aiming modes, whose departure is
    /// checked against it.
    forms ARC_TO_DIRECTED;
    fn do_arc_to_directed [<T: ArcCarrierScalar, F: Flavor>(
        p: PartialPath<T, HasPos<F>, HasAng>,
        spec: ArcData<T>,
        state: TipState,
        tol: Tol,
    ) -> Applying<T>]
    (p, spec, state, tol)
    own {
        Sweep { r, side, angle } => Ok(Applied::Tip(DynTip::DirectedPoint(
            p.arc_to(super::Sweep { r, side, angle }, tol)?,
        ))),
        ArcLen { r, side, len } => Ok(Applied::Tip(DynTip::DirectedPoint(
            p.arc_to(super::ArcLen { r, side, len }, tol)?,
        ))),
        End {} @ Point(q) => Ok(Applied::Tip(DynTip::DirectedPoint(
            p.arc_to(super::End { p: q }, tol)?,
        ))),
        End {} @ Start => Ok(Applied::Closed(p.arc_to(super::End { p: Start }, tol)?)),
        End {} @ StartArriving => Ok(Applied::Closed(
            p.arc_to(super::End { p: Start.arrives_tangent() }, tol)?,
        )),
    }
    refuse { Radius }
}

/// **A row that lowers through another verb's kernel records its own
/// step first**, so the walk schedules the pieces of the step the
/// program holds.
fn recording<T: Real, P, A>(mut path: PartialPath<T, P, A>, step: Step<T>) -> PartialPath<T, P, A> {
    path.core.record(step);
    path
}

spec_dispatch! {
    /// An ARC ARRIVAL on an opened fillet — the shared second half of
    /// the `FilletArc` / `ArcFilletArc` rows, each mode through its own
    /// `ArrivalSpec` impl (the typed surface's exact code). `Bulge` is
    /// never an arrival, since no chord exists there, and nor is `End`,
    /// which leaves along a heading.
    forms ARRIVAL;
    fn do_arrival [<T: ArcCarrierScalar>(
        open: PartialPath<T, NoPos, NoAng>,
        spec: ArcData<T>,
        state: TipState,
        verb: Verb,
        tol: Tol,
    ) -> Applying<T>]
    match spec refuse ReplayErrorKind::Transition { state, verb: Some(verb) };
    admit {
        Center { c, winding } @ Point(p) => Ok(Applied::Tip(DynTip::DirectedPoint(
            super::family::ArrivalSpec::apply(open.core, super::Center { c, winding, p }, tol)?,
        ))),
        Center { c, winding } @ Start => Ok(Applied::Closed(super::family::ArrivalSpec::apply(
            open.core,
            super::Center {
                c,
                winding,
                p: Start,
            },
            tol,
        )?)),
        Center { c, winding } @ StartArriving => Ok(Applied::Closed(
            super::family::ArrivalSpec::apply(
                open.core,
                super::Center {
                    c,
                    winding,
                    p: Start.arrives_tangent(),
                },
                tol,
            )?,
        )),
        Radius { r, side } => Ok(Applied::Tip(DynTip::RadiusArrival(
            super::family::ArrivalSpec::apply(open.core, super::Radius { r, side }, tol)?,
        ))),
        Via { q } @ Point(p) => Ok(Applied::Tip(DynTip::ViaArrival(
            super::family::ArrivalSpec::apply(open.core, super::Via { q, p }, tol)?,
        ))),
        Via { q } @ Start => Ok(Applied::Tip(DynTip::ViaArrivalStart(
            super::family::ArrivalSpec::apply(open.core, super::Via { q, p: Start }, tol)?,
        ))),
        Via { q } @ StartArriving => Ok(Applied::Closed(super::family::ArrivalSpec::apply(
            open.core,
            super::Via {
                q,
                p: Start.arrives_tangent(),
            },
            tol,
        )?)),
    }
    refuse { Bulge, Sweep, ArcLen, End }
}

spec_dispatch! {
    /// The fused incoming from a PLAIN point tip: the self-aiming
    /// modes, to an interior anchor.
    forms FUSED_POINT;
    fn do_fused_point [<T: ArcCarrierScalar>(
        p: PartialPath<T, HasPos<Plain>, NoAng>,
        spec: ArcData<T>,
        radius: T,
        state: TipState,
        verb: Verb,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, ReplayErrorKind<T>>]
    match spec refuse ReplayErrorKind::Transition { state, verb: Some(verb) };
    admit {
        Bulge { b } @ Point(q) => Ok(p.arc_fillet_kernel(super::Bulge { p: q, b }, radius, tol)?),
        Via { q } @ Point(t) => Ok(p.arc_fillet_kernel(super::Via { q, p: t }, radius, tol)?),
        Center { c, winding } @ Point(t) => {
            Ok(p.arc_fillet_kernel(super::Center { c, winding, p: t }, radius, tol)?)
        },
    }
    refuse {
        Bulge @ Start, Bulge @ StartArriving,
        Via @ Start, Via @ StartArriving,
        Center @ Start, Center @ StartArriving,
        Radius, Sweep, ArcLen, End,
    }
}

spec_dispatch! {
    /// The fused incoming from a DIRECTED POINT (leg end): the
    /// self-aiming modes, to an interior anchor.
    forms FUSED_LEG_END;
    fn do_fused_leg_end [<T: ArcCarrierScalar>(
        p: PartialPath<T, HasPos<WithIncoming>, NoAng>,
        spec: ArcData<T>,
        radius: T,
        state: TipState,
        verb: Verb,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, ReplayErrorKind<T>>]
    match spec refuse ReplayErrorKind::Transition { state, verb: Some(verb) };
    admit {
        Bulge { b } @ Point(q) => Ok(p.arc_fillet_kernel(super::Bulge { p: q, b }, radius, tol)?),
        Via { q } @ Point(t) => Ok(p.arc_fillet_kernel(super::Via { q, p: t }, radius, tol)?),
        Center { c, winding } @ Point(t) => {
            Ok(p.arc_fillet_kernel(super::Center { c, winding, p: t }, radius, tol)?)
        },
    }
    refuse {
        Bulge @ Start, Bulge @ StartArriving,
        Via @ Start, Via @ StartArriving,
        Center @ Start, Center @ StartArriving,
        Radius, Sweep, ArcLen, End,
    }
}

spec_dispatch! {
    /// The fused incoming from a DIRECTED tip: the modes that leave
    /// along the bound heading, `End` to an interior anchor.
    forms FUSED_DIRECTED;
    fn do_fused_directed [<T: ArcCarrierScalar, F: Flavor>(
        p: PartialPath<T, HasPos<F>, HasAng>,
        spec: ArcData<T>,
        radius: T,
        state: TipState,
        verb: Verb,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, ReplayErrorKind<T>>]
    match spec refuse ReplayErrorKind::Transition { state, verb: Some(verb) };
    admit {
        Sweep { r, side, angle } => {
            Ok(p.arc_fillet_kernel(super::Sweep { r, side, angle }, radius, tol)?)
        },
        ArcLen { r, side, len } => Ok(p.arc_fillet_kernel(super::ArcLen { r, side, len }, radius, tol)?),
        End {} @ Point(q) => Ok(p.arc_fillet_kernel(super::End { p: q }, radius, tol)?),
        Radius { r, side } => Ok(p.arc_fillet_kernel(super::Radius { r, side }, radius, tol)?),
    }
    refuse { End @ Start, End @ StartArriving, Bulge, Via, Center }
}

spec_dispatch! {
    /// The fused incoming at the ENTRY: `Center` alone can seed, to an
    /// interior anchor.
    forms FUSED_ENTRY;
    fn do_fused_entry [<T: ArcCarrierScalar>(
        step: Step<T>,
        spec: ArcData<T>,
        radius: T,
        verb: Verb,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, ReplayErrorKind<T>>]
    match spec refuse ReplayErrorKind::Transition { state: TipState::Entry, verb: Some(verb) };
    admit {
        Center { c, winding } @ Point(t) => {
            Ok(Open.arc_fillet_kernel(step, super::Center { c, winding, p: t }, radius, tol)?)
        },
    }
    refuse {
        Center @ Start, Center @ StartArriving,
        Radius, Bulge, Via, Sweep, ArcLen, End,
    }
}

/// `fillet_one` at a point tip, which has no bearing to run
/// [`Ahead`] along.
fn do_fillet_at_point<T: ArcCarrierScalar, F: Flavor>(
    p: PartialPath<T, HasPos<F>, NoAng>,
    rounding: Rounding<T>,
    state: TipState,
    tol: Tol,
) -> Applying<T> {
    match rounding {
        Rounding::Lines { .. } | Rounding::OntoArc { .. } => Err(ReplayErrorKind::Transition {
            state,
            verb: Some(Verb::FilletOne),
        }),
        Rounding::OffArc { from, round, to } => {
            do_fillet_from_point(p, from, round, to, state, tol)
        }
    }
}

/// `fillet_one` at a directed tip.
fn do_fillet_ahead<T: ArcCarrierScalar, F: Flavor>(
    p: PartialPath<T, HasPos<F>, HasAng>,
    rounding: Rounding<T>,
    state: TipState,
    tol: Tol,
) -> Applying<T> {
    match rounding {
        Rounding::Lines { r, to } => do_fillet_onto_line(p, Ahead, r, to, tol),
        Rounding::OntoArc { round, to } => do_fillet_onto_arc(p, Ahead, round, to, tol),
        Rounding::OffArc { from, round, to } => {
            do_fillet_from_directed(p, from, round, to, state, tol)
        }
    }
}

spec_dispatch! {
    /// `fillet_one`'s incoming arc from a point tip: the self-aiming
    /// modes, to a point.
    forms FILLET_FROM_POINT;
    fn do_fillet_from_point [<T: ArcCarrierScalar, F: Flavor>(
        p: PartialPath<T, HasPos<F>, NoAng>,
        spec: ArcData<T>,
        round: super::Radius<T>,
        to: FilletTo<T>,
        state: TipState,
        tol: Tol,
    ) -> Applying<T>]
    match spec refuse ReplayErrorKind::Transition { state, verb: Some(Verb::FilletOne) };
    admit {
        Bulge { b } @ Point(q) => do_fillet_off(p, Bulge { p: q, b }, round, to, tol),
        Via { q } @ Point(t) => do_fillet_off(p, Via { q, p: t }, round, to, tol),
        Center { c, winding } @ Point(t) =>
            do_fillet_off(p, Center { c, winding, p: t }, round, to, tol),
    }
    refuse {
        Bulge @ Start, Bulge @ StartArriving,
        Via @ Start, Via @ StartArriving,
        Center @ Start, Center @ StartArriving,
        Radius, Sweep, ArcLen, End,
    }
}

spec_dispatch! {
    /// `fillet_one`'s incoming arc from a directed tip: every mode, to a
    /// point where it names one.
    forms FILLET_FROM_DIRECTED;
    fn do_fillet_from_directed [<T: ArcCarrierScalar, F: Flavor>(
        p: PartialPath<T, HasPos<F>, HasAng>,
        spec: ArcData<T>,
        round: super::Radius<T>,
        to: FilletTo<T>,
        state: TipState,
        tol: Tol,
    ) -> Applying<T>]
    match spec refuse ReplayErrorKind::Transition { state, verb: Some(Verb::FilletOne) };
    admit {
        Bulge { b } @ Point(q) => do_fillet_off(p, Bulge { p: q, b }, round, to, tol),
        Via { q } @ Point(t) => do_fillet_off(p, Via { q, p: t }, round, to, tol),
        Center { c, winding } @ Point(t) =>
            do_fillet_off(p, Center { c, winding, p: t }, round, to, tol),
        Sweep { r, side, angle } =>
            do_fillet_off(p, super::Sweep { r, side, angle }, round, to, tol),
        ArcLen { r, side, len } =>
            do_fillet_off(p, super::ArcLen { r, side, len }, round, to, tol),
        End {} @ Point(q) => do_fillet_off(p, super::End { p: q }, round, to, tol),
        Radius { r, side } => do_fillet_off(p, super::Radius { r, side }, round, to, tol),
    }
    refuse {
        Bulge @ Start, Bulge @ StartArriving,
        Via @ Start, Via @ StartArriving,
        Center @ Start, Center @ StartArriving,
        End @ Start, End @ StartArriving,
    }
}

/// `fillet_one` off an arc, onto either kind of side.
fn do_fillet_off<T, F, A, I>(
    p: PartialPath<T, HasPos<F>, A>,
    from: I,
    round: super::Radius<T>,
    to: FilletTo<T>,
    tol: Tol,
) -> Applying<T>
where
    T: ArcCarrierScalar,
    F: Flavor,
    I: FilletIncoming<T, F, A, Side = Curved>,
{
    match to {
        FilletTo::Line(to) => do_fillet_onto_line(p, from, round, to, tol),
        FilletTo::Arc(to) => do_fillet_onto_arc(p, from, round, to, tol),
    }
}

/// `fillet_one` onto each line arrival through its own typed spec.
fn do_fillet_onto_line<T, F, A, I, R>(
    p: PartialPath<T, HasPos<F>, A>,
    from: I,
    round: R,
    to: LineArrival<T>,
    tol: Tol,
) -> Applying<T>
where
    T: ArcCarrierScalar,
    F: Flavor,
    I: FilletIncoming<T, F, A>,
    R: Rounds<T, I::Side, Straight>,
{
    use super::Line;
    let lands = |p| Applied::Tip(DynTip::DirectedPoint(p));
    Ok(match to {
        LineArrival::Along { p: at, dir } => {
            lands(p.fillet_one(from, round, Line::along((at, dir)), tol)?)
        }
        LineArrival::EndsAt(end) => match end {
            DirectedTarget::Point { p: at, dir } => {
                lands(p.fillet_one(from, round, Line::ends_at((at, dir)), tol)?)
            }
            DirectedTarget::Start { dir } => {
                let to = Line::ends_at(Start.arrives(dir));
                Applied::Closed(p.fillet_one(from, round, to, tol)?)
            }
            DirectedTarget::StartArriving => {
                let to = Line::ends_at(Start.arrives_tangent());
                Applied::Closed(p.fillet_one(from, round, to, tol)?)
            }
        },
    })
}

/// `fillet_one` onto each arc arrival through its own typed spec.
fn do_fillet_onto_arc<T, F, A, I, R>(
    p: PartialPath<T, HasPos<F>, A>,
    from: I,
    round: R,
    to: ArcArrival<T>,
    tol: Tol,
) -> Applying<T>
where
    T: ArcCarrierScalar,
    F: Flavor,
    I: FilletIncoming<T, F, A>,
    R: Rounds<T, I::Side, Curved>,
{
    use super::Arc;
    let lands = |p| Applied::Tip(DynTip::DirectedPoint(p));
    Ok(match to {
        ArcArrival::Center { c, winding, target } => match target {
            Target::Point(t) => {
                lands(p.fillet_one(from, round, Arc::center(c, winding, t), tol)?)
            }
            Target::Start => {
                Applied::Closed(p.fillet_one(from, round, Arc::center(c, winding, Start), tol)?)
            }
            Target::StartArriving => {
                let to = Arc::center(c, winding, Start.arrives_tangent());
                Applied::Closed(p.fillet_one(from, round, to, tol)?)
            }
        },
        ArcArrival::Radius {
            r,
            side,
            p: at,
            dir,
        } => lands(p.fillet_one(from, round, Arc::radius(r, side, at, dir), tol)?),
        ArcArrival::Via { q, end } => match end {
            DirectedTarget::Point { p: at, dir } => {
                lands(p.fillet_one(from, round, Arc::via(q, (at, dir)), tol)?)
            }
            DirectedTarget::Start { dir } => {
                let to = Arc::via(q, Start.arrives(dir));
                Applied::Closed(p.fillet_one(from, round, to, tol)?)
            }
            DirectedTarget::StartArriving => {
                let to = Arc::via(q, Start.arrives_tangent());
                Applied::Closed(p.fillet_one(from, round, to, tol)?)
            }
        },
    })
}

/// **The replay driver**: elaborates a recorded program into the loop it
/// describes, through the typed binders and every check they carry —
/// the only path from steps to geometry, and the dynamic mirror of the
/// typestate lattice (every transition the markers forbid statically is
/// a typed [`ReplayErrorKind::Transition`] here).
///
/// A chain program must end in a `Start`-targeting verb; a
/// [`Step::Circle`] program is exactly one step. **The program replay
/// re-records is DISCARDED** — the input program is the authority, and
/// the round-trip is pinned rather than trusted: bit-identity by the
/// blanket differential every closing verb funnels through
/// (`common::pinned`), and per-verb reachability by the
/// replay-coverage census (see the module docs).
///
/// The loop comes back as a [`ConstructedLoop`]: its arcs are the ones
/// this replay constructed, verified at their construction (D1), and
/// [`crate::ConstructedProfile`] validates it without deciding their
/// consistency checks again.
///
/// # Errors
///
/// [`ReplayError`], carrying the offending step index.
pub fn replay<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> Result<ConstructedLoop<T>, ReplayError<T>> {
    drive::<T, ClosedLoop<T>>(steps, tol, Guide::recording()).map(|closed| closed.loop_)
}

/// [`replay`] keeping the STRUCTURE RECORD it built: the discrete
/// choices this elaboration made, ready for another scalar to consume
/// through [`replay_guided`].
///
/// Recording changes nothing about what is computed — no predicate is
/// asked a different question and no arithmetic moves — so this is
/// [`replay`]'s loop, bit for bit, plus the account of how it was
/// chosen.
///
/// # Errors
///
/// [`ReplayError`], exactly as [`replay`].
pub fn replay_recording<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> Result<(ConstructedLoop<T>, ReplayStructure), ReplayError<T>> {
    drive::<T, ClosedLoop<T>>(steps, tol, Guide::recording())
        .map(|closed| (closed.loop_, closed.structure))
}

/// **[`replay_recording`], reporting what the finished loop emitted**
/// ([`PrefixEmission`]): each piece's start and carrier, after the close
/// and any fillet it resolves at the seam. The one walk does all three.
///
/// # Errors
///
/// [`ReplayError`], exactly as [`replay`].
pub fn replay_recording_emitting<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> Result<(ConstructedLoop<T>, ReplayStructure, PrefixEmission<T>), ReplayError<T>> {
    let emitting = Emitting::default();
    let guide = Guide::recording().emitting_into(emitting.clone());
    let closed = drive::<T, ClosedLoop<T>>(steps, tol, guide)?;
    let emitted = whole_emission(steps, &emitting, &closed);
    Ok((closed.loop_, closed.structure, emitted))
}

/// What a replay answers.
type Replaying<T> = Result<ConstructedLoop<T>, ReplayError<T>>;

/// What a recording replay answers: the loop and its structure record.
type Recorded<T> = Result<(ConstructedLoop<T>, ReplayStructure), ReplayError<T>>;

/// What an open recording replay answers: the path and its structure
/// record.
type OpenRecorded<T> = Result<(PlanarChain<T>, ReplayStructure), ReplayError<T>>;

/// **[`replay`], drawing its construction**: the replay's own result,
/// and each fillet step's construction as far as the replay reached it
/// ([`FilletConstruction`]) — a refused step's included, carrying what
/// was bound before it refused. Recording the construction changes
/// nothing about what is computed.
pub fn replay_drawn<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> (Replaying<T>, Vec<FilletConstruction<T>>) {
    let (replayed, built) = replay_drawn_recording(steps, tol);
    (replayed.map(|(loop_, _)| loop_), built)
}

/// **[`replay_drawn`] keeping the structure record** [`replay_recording`]
/// keeps: the one walk draws its construction and records its choices,
/// so a reader that wants both (which step drew which piece, and what
/// each fillet was handed) replays once.
pub fn replay_drawn_recording<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> (Recorded<T>, Vec<FilletConstruction<T>>) {
    let drawing = Drawing::default();
    let replayed = drive::<T, ClosedLoop<T>>(steps, tol, Guide::drawing(drawing.clone()))
        .map(|closed| (closed.loop_, closed.structure));
    (replayed, drawing.take())
}

/// **Guided replay**: elaborate `steps` at this scalar while CONSUMING
/// `structure`'s discrete decisions instead of remaking them.
///
/// Every consumed decision's own predicate re-runs here, at this
/// scalar. Agreement proceeds. A predicate this scalar cannot classify
/// refuses [`PathError::Structure`] with the indeterminate arm — the
/// cue to narrow the parameter box, and never grounds to assume the
/// recorded answer held. A predicate that classifies DEFINITELY
/// otherwise refuses the same way with the flipped arm, naming the
/// decision that moved: this binding provably leaves the recorded
/// elaboration's structure, which is an answer about the geometry and
/// not a failure to paper over.
///
/// What the pass never does is SELECT. The selection ladder is not
/// re-run, the corner gates do not re-populate the joint space, and fit
/// signs are taken from the record — so a scalar whose enclosures
/// cannot separate two valid fillet pockets cannot pick the other one,
/// by construction rather than by luck.
///
/// # Errors
///
/// [`ReplayError`] — the elaboration's own refusals as ever, plus
/// [`PathError::Structure`] for a decision that could not be
/// reproduced. A record describing a different number of resolutions
/// than the program reaches is refused the same way, and so is one
/// whose step count, per-radius emissions or per-segment pieces this
/// pass did not reproduce.
pub fn replay_guided<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    structure: &ReplayStructure,
    tol: Tol,
) -> Result<ConstructedLoop<T>, ReplayError<T>> {
    guided::<T, ClosedLoop<T>>(steps, structure, tol, None).map(|closed| closed.loop_)
}

/// **[`replay_guided`], reporting what the finished loop emitted**, as
/// [`replay_recording_emitting`] does.
///
/// # Errors
///
/// [`ReplayError`], exactly as [`replay_guided`].
pub fn replay_guided_emitting<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    structure: &ReplayStructure,
    tol: Tol,
) -> Result<(ConstructedLoop<T>, PrefixEmission<T>), ReplayError<T>> {
    let emitting = Emitting::default();
    let closed = guided::<T, ClosedLoop<T>>(steps, structure, tol, Some(emitting.clone()))?;
    let emitted = whole_emission(steps, &emitting, &closed);
    Ok((closed.loop_, emitted))
}

/// [`replay_guided`]'s pass, finished as `F`: the drive under the
/// record, and then every part of the record the drive does not consume
/// as it goes held against what the pass reported.
fn guided<T: ArcCarrierScalar, F: Finish<T>>(
    steps: &[Step<T>],
    structure: &ReplayStructure,
    tol: Tol,
    emitting: Option<Emitting<T>>,
) -> Result<F, ReplayError<T>> {
    let want = structure.fillets.len();
    let guide = Guide::guided(structure.clone());
    let guide = match emitting {
        Some(sink) => guide.emitting_into(sink),
        None => guide,
    };
    let finished = drive::<T, F>(steps, tol, guide)?;
    let found = finished.structure();
    // Reaching FEWER resolutions than the record describes is not a
    // per-decision disagreement — no single predicate moved — so it is
    // reported at the record's own shape.
    let got = found.fillets.len();
    let refuse = |r: StructureRefusal| {
        ReplayError::new(steps.len(), ReplayErrorKind::Path(PathError::Structure(r)))
            .read_as(F::VOCABULARY, steps)
    };
    if got != want {
        return Err(refuse(StructureRefusal::shape(want, got)));
    }
    // A record of another step count is not this program's.
    if structure.step_count != found.step_count {
        return Err(refuse(StructureRefusal::shape(
            structure.step_count,
            found.step_count,
        )));
    }
    // The radius emissions, checked here rather than inside the guide
    // because the complete-loop carrier forms never take a guide: this
    // pass reports what IT emitted, so the record is consumed
    // rather than carried along unread, and a pass that emitted an arc
    // from a different authored radius than the record names says so.
    if structure.radii.len() != found.radii.len() {
        return Err(refuse(StructureRefusal::shape(
            structure.radii.len(),
            found.radii.len(),
        )));
    }
    for (at, (recorded, found)) in structure.radii.iter().zip(&found.radii).enumerate() {
        if recorded != found {
            return Err(refuse(StructureRefusal::flipped(
                Decision::RadiusEmission { at },
                DecisionValue::Emission(*recorded),
                DecisionValue::Emission(*found),
            )));
        }
    }
    // The pieces, for the same reason: which of them a pass drew
    // follows from which arm ran — a fit gate that suppresses a
    // zero-length run draws one segment where the record says two — and
    // a pass that drew a different set names every later segment
    // differently.
    if structure.pieces.len() != found.pieces.len() {
        return Err(refuse(StructureRefusal::shape(
            structure.pieces.len(),
            found.pieces.len(),
        )));
    }
    for (segment, (recorded, found)) in structure.pieces.iter().zip(&found.pieces).enumerate() {
        if recorded != found {
            return Err(refuse(StructureRefusal::flipped(
                Decision::Piece { segment },
                DecisionValue::Piece(*recorded),
                DecisionValue::Piece(*found),
            )));
        }
    }
    Ok(finished)
}

/// **[`replay`] as a path**: `steps` end open, at a leg end, and lower
/// to the [`PlanarChain`] they draw (DESIGN `[variables.kinds]`, `Path`).
/// The walk, the lowering and its checks are the loop's; only where the
/// program may stop differs. A program that closes the loop, or that
/// stops anywhere but at a leg end — a fillet's arrival, a director
/// with no leg after it — refuses as the transition class, read as a
/// path's ([`Vocabulary::Path`]).
///
/// # Errors
///
/// [`ReplayError`], as [`replay`].
pub fn replay_open<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> Result<PlanarChain<T>, ReplayError<T>> {
    drive::<T, OpenPath<T>>(steps, tol, Guide::recording()).map(|open| open.chain)
}

/// [`replay_open`] keeping the structure record it built, as
/// [`replay_recording`] does for a loop.
///
/// # Errors
///
/// [`ReplayError`], as [`replay_open`].
pub fn replay_open_recording<T: ArcCarrierScalar>(steps: &[Step<T>], tol: Tol) -> OpenRecorded<T> {
    drive::<T, OpenPath<T>>(steps, tol, Guide::recording()).map(|open| (open.chain, open.structure))
}

/// **[`replay_open_recording`], drawing its construction**, as
/// [`replay_drawn_recording`] does for a loop: each fillet step's
/// construction as far as the replay reached it.
pub fn replay_open_drawn_recording<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
) -> (OpenRecorded<T>, Vec<FilletConstruction<T>>) {
    let drawing = Drawing::default();
    let replayed = drive::<T, OpenPath<T>>(steps, tol, Guide::drawing(drawing.clone()))
        .map(|open| (open.chain, open.structure));
    (replayed, drawing.take())
}

/// [`replay_open`] consuming `structure`'s decisions instead of
/// remaking them, as [`replay_guided`] does for a loop: the pass a lane
/// scalar takes under the record an `f64` pass wrote.
///
/// # Errors
///
/// [`ReplayError`], as [`replay_guided`].
pub fn replay_open_guided<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    structure: &ReplayStructure,
    tol: Tol,
) -> Result<PlanarChain<T>, ReplayError<T>> {
    guided::<T, OpenPath<T>>(steps, structure, tol, None).map(|open| open.chain)
}

/// **Where a chain's prefix leaves the pen**: the tip's position, and
/// the way it heads: the direction bound there, or, at a leg's end, the
/// tangent the leg arrived along, which `.tangent()` would bind.
#[derive(Clone, Copy, Debug)]
pub struct Pen<T: Real> {
    /// The tip's position.
    pub at: Point2<T>,
    /// The unit ray the tip heads along, if any.
    pub heading: Option<geom_core::UnitVec2<T>>,
    /// The tip's lattice state, which says whether a leg may depart
    /// along `heading` as it stands ([`TipState::pen`]).
    pub state: TipState,
}

/// **The pen after `steps`**, a prefix of a chain program: replayed
/// through the same driver as [`replay`], guided by `structure` where
/// one is given (a lane's second pass, so the prefix makes the
/// record's choices rather than its own). `None` where the tip has no
/// position (the entry, a fillet's arrival whose anchor is not bound) or the
/// prefix closed the loop.
///
/// # Errors
///
/// [`ReplayError`], as the replay of the prefix refuses.
pub fn pen<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    structure: Option<&ReplayStructure>,
    tol: Tol,
) -> Result<Option<Pen<T>>, ReplayError<T>> {
    let guide = structure.map_or_else(Guide::recording, |s| Guide::guided(s.clone()));
    let tip = match walk(steps, tol, guide)? {
        Walked::Open(tip) => tip,
        Walked::Closed { .. } => return Ok(None),
    };
    fn of<T: Real, P, A>(p: &PartialPath<T, P, A>, state: TipState) -> Option<Pen<T>> {
        let pos = p.tip.pos.as_ref()?;
        let bound = p.tip.ang.as_ref().map(|b| b.dir);
        let incoming = pos.incoming.as_ref().map(|i| i.ang);
        Some(Pen {
            at: pos.at,
            heading: bound.or(incoming),
            state,
        })
    }
    Ok(match &tip {
        DynTip::PlainPoint(p) => of(p, TipState::PlainPoint),
        DynTip::DirectedPoint(p) => of(p, TipState::DirectedPoint),
        DynTip::DirectedPlain(p) => of(p, TipState::DirectedPlain),
        DynTip::DirectedIncoming(p) => of(p, TipState::DirectedIncoming),
        DynTip::Entry
        | DynTip::Open(_)
        | DynTip::Angle(_)
        | DynTip::RadiusArrival(_)
        | DynTip::RadiusArrivalAt(_)
        | DynTip::RadiusArrivalDir(_)
        | DynTip::ViaArrival(_)
        | DynTip::ViaArrivalStart(_) => None,
    })
}

/// **Where a piece a prefix has emitted starts, and what it runs
/// along** (PATHS-DESIGN §1b): the start the replay constructed for
/// it, and its carrier. A piece the values draw as no segment (a run
/// its fit leaves `Zero`) is reported from its construction: where its
/// run would start, on the carrier it would run along.
#[derive(Clone, Copy, Debug)]
pub struct PieceEmission<T: Real> {
    /// Where the piece starts.
    pub start: Point2<T>,
    /// What it runs along.
    pub carrier: PieceCarrier<T>,
}

impl<T: Real> PieceEmission<T> {
    /// The piece a stored segment is, starting at `start`.
    pub(in crate::path) fn of(start: Point2<T>, segment: ConstructedSegment<T>) -> Self {
        let carrier = match segment {
            ConstructedSegment::Line { stride } => PieceCarrier::Straight {
                ray: stride.director(),
            },
            ConstructedSegment::Arc { arc, .. } => PieceCarrier::Arc { centre: arc.centre },
            ConstructedSegment::Ellipse { ellipse } => PieceCarrier::Ellipse {
                centre: ellipse.centre,
            },
        };
        Self { start, carrier }
    }

    /// The piece a fillet side would run along from `start`, the side
    /// its fit leaves undrawn.
    pub(crate) fn on_side(start: Point2<T>, side: super::arc_fillet::SideCarrier<T>) -> Self {
        let carrier = match side {
            super::arc_fillet::SideCarrier::Ray(ray) => PieceCarrier::Straight { ray },
            super::arc_fillet::SideCarrier::Circle { centre, .. } => PieceCarrier::Arc { centre },
        };
        Self { start, carrier }
    }
}

/// What an emitted piece runs along.
#[derive(Clone, Copy, Debug)]
pub enum PieceCarrier<T: Real> {
    /// A straight piece, along its ray: the director its segment
    /// stores, or the side's own for a run drawn as no segment.
    Straight {
        /// The unit ray the piece runs along.
        ray: geom_core::UnitVec2<T>,
    },
    /// An arc piece, about the centre of its carrier circle.
    Arc {
        /// The carrier circle's centre.
        centre: Point2<T>,
    },
    /// An ellipse arc piece, about the centre of its carrier ellipse.
    Ellipse {
        /// The carrier ellipse's centre.
        centre: Point2<T>,
    },
}

/// **What a prefix reports of one piece**: where it starts and what it
/// runs along once a step of the prefix has emitted it, and
/// `NotYetEmitted` before then: a piece of a step past the prefix, or
/// one its step owns but a later step emits (a fillet's run in and arc,
/// emitted where its arrival is bound).
#[derive(Clone, Copy, Debug)]
pub enum Emission<T: Real> {
    /// The prefix emitted the piece.
    Emitted(PieceEmission<T>),
    /// No step of the prefix emitted it.
    NotYetEmitted,
}

/// **The pieces a prefix of a chain program has emitted**
/// ([`prefix_emission`]), each with its start and carrier, in the order
/// the chain emitted them.
#[derive(Clone, Debug)]
pub struct PrefixEmission<T: Real> {
    pieces: Emitted<T>,
}

impl<T: Real> PrefixEmission<T> {
    /// What the prefix emitted of `piece`.
    #[must_use]
    pub fn of(&self, piece: crate::structure::Piece) -> Emission<T> {
        self.pieces
            .iter()
            .find(|(emitted, _)| *emitted == piece)
            .map_or(Emission::NotYetEmitted, |(_, emission)| {
                Emission::Emitted(*emission)
            })
    }

    /// Every piece the prefix emitted, in the order the chain emitted
    /// them.
    #[must_use]
    pub fn pieces(&self) -> &[(crate::structure::Piece, PieceEmission<T>)] {
        &self.pieces
    }
}

/// **What a prefix of a chain program has emitted**, per piece: where
/// each starts, an arc's centre and a straight's ray, as the replay
/// constructed them after `steps` — the record a read of an earlier
/// piece resolves from (PATHS-DESIGN §1b). Replayed through the same
/// walk as [`replay`] and [`pen`], guided by `structure` where one is
/// given, as [`pen`] is.
///
/// # Errors
///
/// [`ReplayError`], as the replay of the prefix refuses.
pub fn prefix_emission<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    structure: Option<&ReplayStructure>,
    tol: Tol,
) -> Result<PrefixEmission<T>, ReplayError<T>> {
    let emitting = Emitting::default();
    let guide = structure
        .map_or_else(Guide::recording, |s| Guide::guided(s.clone()))
        .emitting_into(emitting.clone());
    let pieces = match walk(steps, tol, guide)? {
        Walked::Open(tip) => match tip.core() {
            Some(core) => core
                .emitted()
                .map_err(|refusal| ReplayError::new(steps.len() - 1, refusal.into()))?,
            None => Vec::new(),
        },
        // A chain reports into the sink as it closes; a complete-loop
        // form mints no chain and draws every piece it names.
        Walked::Closed { at, closed } => closed_emission(&emitting, steps[at].verb(), &closed),
    };
    Ok(PrefixEmission { pieces })
}

/// What the loop `closed`, closed at a step of `verb`, emitted.
fn closed_emission<T: Real>(
    emitting: &Emitting<T>,
    verb: Verb,
    closed: &ClosedLoop<T>,
) -> Emitted<T> {
    match (emitting.take(), verb.is_loop_form()) {
        (Some(pieces), false) => pieces,
        (None, true) => closed
            .structure
            .pieces
            .iter()
            .zip(closed.loop_.vertices.iter().zip(&closed.loop_.segments))
            .map(|(piece, (start, segment))| (*piece, PieceEmission::of(*start, *segment)))
            .collect(),
        (reported, form) => unreachable!(
            "a step of {verb:?} closed the loop: a chain reports as it closes and a \
             complete-loop form does not, yet the sink {} for a step that is {}a complete-loop \
             form",
            if reported.is_some() {
                "holds a report"
            } else {
                "is empty"
            },
            if form { "" } else { "not " }
        ),
    }
}

/// What the whole of `steps`, which closed `closed`, emitted.
fn whole_emission<T: Real>(
    steps: &[Step<T>],
    emitting: &Emitting<T>,
    closed: &ClosedLoop<T>,
) -> PrefixEmission<T> {
    let Some(last) = steps.last() else {
        unreachable!("an empty program closes no loop")
    };
    PrefixEmission {
        pieces: closed_emission(emitting, last.verb(), closed),
    }
}

/// Where a chain closing under an [`prefix_emission`] walk reports the
/// pieces it emitted. Shared with the chain's guide, so the report
/// outlives the core its close consumes.
#[derive(Clone, Debug)]
pub(crate) struct Emitting<T: Real>(std::sync::Arc<std::sync::Mutex<Option<Emitted<T>>>>);

/// Every piece a chain emitted, in its order, with its start and
/// carrier.
pub(crate) type Emitted<T> = Vec<(crate::structure::Piece, PieceEmission<T>)>;

impl<T: Real> Default for Emitting<T> {
    fn default() -> Self {
        Self(std::sync::Arc::default())
    }
}

impl<T: Real> Emitting<T> {
    /// The closing chain emitted `pieces`.
    pub(crate) fn put(&self, pieces: Emitted<T>) {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(pieces);
    }

    fn take(&self) -> Option<Emitted<T>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
    }
}

/// **A side one fillet step fillets between**, whole, as its fit
/// was handed it: the carrier and the on-path point that anchors it.
#[derive(Clone, Copy, Debug)]
pub enum Carrier<T: Real> {
    /// An arc side: the circle about `centre` through `anchor`,
    /// travelled `winding`.
    Circle {
        /// The circle's centre.
        centre: Point2<T>,
        /// The circle's radius, `|anchor − centre|`.
        radius: T,
        /// The side's anchoring on-path point.
        anchor: Point2<T>,
        /// Which way the path travels around the circle.
        winding: ArcSweep,
    },
    /// A line side: the line through `anchor` along `dir`. An incoming
    /// side departs its anchor along it and an arrival arrives at its
    /// anchor along it, so the corner a fillet rounds lies ahead of the
    /// one and behind the other.
    Line {
        /// The side's anchoring on-path point.
        anchor: Point2<T>,
        /// The unit direction of travel.
        dir: geom_core::UnitVec2<T>,
    },
}

impl<T: Real> Carrier<T> {
    fn of(side: super::arc_fillet::FilletSide<T>) -> Self {
        let anchor = side.anchor;
        match side.carrier {
            super::arc_fillet::SideCarrier::Ray(dir) => Self::Line { anchor, dir },
            super::arc_fillet::SideCarrier::Circle { centre, winding } => Self::Circle {
                centre,
                radius: anchor.distance(centre),
                anchor,
                winding,
            },
        }
    }
}

/// **What one fillet step constructs** — every fillet verb's, the bare
/// `fillet(r)` included: the sides its fit was handed, each recorded
/// when it is bound, and the fit's answer once it has one. The record
/// is filed against the fillet step, and so is a refusal of its fit
/// whose levers include the fillet's, though a later binder fixes the
/// arrival and raises it ([`PathError::Deferred`]).
#[derive(Clone, Debug)]
pub struct FilletConstruction<T: Real> {
    /// The fillet step, in program order.
    pub step: usize,
    /// The fillet radius the step authored.
    pub radius: T,
    /// The incoming side, recorded when the step opens it.
    pub incoming: Carrier<T>,
    /// The arrival side, recorded when its binder fixes it — `None`
    /// where the replay stopped before one did.
    pub arrival: Option<Carrier<T>>,
    /// The fit's answer — `None` where the fit has not run, or refused
    /// with no candidate circle to show.
    pub fit: Option<FilletFit<T>>,
}

/// What a fillet's fit answered.
#[derive(Clone, Debug)]
pub enum FilletFit<T: Real> {
    /// The fillet circle it found, anchored at its incoming tangent
    /// point and travelled the corner's turn.
    Fillet(Carrier<T>),
    /// An anchor-fit refusal: at each corner that refused on the
    /// anchor fit, the candidate circle its refusal reports, whose trim
    /// overruns a leg.
    Overrun(Vec<Overrun<T>>),
}

/// The candidate circle an anchor-fit refusal reports at one corner
/// ([`crate::CornerReason::AnchorOutsideTrimmedExtent`]).
#[derive(Clone, Copy, Debug)]
pub struct Overrun<T: Real> {
    /// The corner it rounds (the refusal's [`crate::CornerRefusal::at`]).
    pub corner: Point2<T>,
    /// The circle, anchored at its incoming tangent point and travelled
    /// the corner's turn.
    pub circle: Carrier<T>,
    /// Its `[incoming, outgoing]` tangent points, at least one of them
    /// past its leg's anchor.
    pub tangents: [Point2<T>; 2],
}

impl<T: Real> Overrun<T> {
    /// The candidate about `centre` touching its legs at `tangents`,
    /// rounding `corner` in `sense`.
    pub(crate) fn new(
        corner: Point2<T>,
        centre: Point2<T>,
        radius: T,
        tangents: [Point2<T>; 2],
        sense: ArcSweep,
    ) -> Self {
        Self {
            corner,
            circle: Carrier::Circle {
                centre,
                radius,
                anchor: tangents[0],
                winding: sense,
            },
            tangents,
        }
    }
}

/// Where a drawing pass records each fillet step's construction.
/// Shared with the chain's guide, so what a refused step was handed
/// outlives the core its refusal drops.
#[derive(Clone, Debug)]
pub(crate) struct Drawing<T: Real>(std::sync::Arc<std::sync::Mutex<Vec<FilletConstruction<T>>>>);

impl<T: Real> Default for Drawing<T> {
    fn default() -> Self {
        Self(std::sync::Arc::default())
    }
}

impl<T: Real> Drawing<T> {
    fn with<R>(&self, f: impl FnOnce(&mut Vec<FilletConstruction<T>>) -> R) -> R {
        // Held only across a push or a field write, which cannot leave
        // the list torn.
        f(&mut self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner))
    }

    /// The fillet step `step` opened its incoming side.
    pub(crate) fn opened(
        &self,
        step: usize,
        radius: T,
        incoming: super::arc_fillet::FilletSide<T>,
    ) {
        self.with(|drawn| {
            drawn.push(FilletConstruction {
                step,
                radius,
                incoming: Carrier::of(incoming),
                arrival: None,
                fit: None,
            });
        });
    }

    /// A binder fixed the arrival side of the fillet `step` opened.
    pub(crate) fn arrival(&self, step: usize, arrival: super::arc_fillet::FilletSide<T>) {
        self.on(step, |built| built.arrival = Some(Carrier::of(arrival)));
    }

    /// The fit of the fillet `step` opened answered.
    pub(crate) fn fit(&self, step: usize, fit: FilletFit<T>) {
        self.on(step, |built| built.fit = Some(fit));
    }

    /// The fit of the fillet `step` opened refused on the anchor fit,
    /// reporting these candidates.
    pub(crate) fn overran(&self, step: usize, overruns: Vec<Overrun<T>>) {
        self.on(step, |built| built.fit = Some(FilletFit::Overrun(overruns)));
    }

    /// Writes into the record of the fillet `step` opened. Only one
    /// fillet is open at a time, so it is the last one filed.
    ///
    /// # Panics
    ///
    /// Where the last record filed is not `step`'s, or none is: a
    /// binder or fit writing to a fillet that did not open, which only
    /// a defect in the lattice's recording reaches, never an authoring.
    fn on(&self, step: usize, f: impl FnOnce(&mut FilletConstruction<T>)) {
        self.with(|drawn| match drawn.last_mut() {
            Some(built) if built.step == step => f(built),
            last => unreachable!(
                "kernel defect: fillet step {step} wrote its construction, but the open \
                 record is {:?}",
                last.map(|built| built.step)
            ),
        });
    }

    fn take(&self) -> Vec<FilletConstruction<T>> {
        self.with(core::mem::take)
    }
}

/// A loop the path lattice constructed: its vertices and its
/// [`ConstructedSegment`]s, each holding the directions its
/// construction recorded in the arm of its kind; the fact that every
/// arc in it was verified at its construction, at this scalar (D1) —
/// each by the mode's one conversion that built it, which registers the
/// endpoint identities its algebra proves and decides the rest inline
/// (a `Center` arc's `Gate::PathArcCenterEquidistant`, a fillet's offset
/// tangency or exact fit) — and the joints its constructors made
/// tangent ([`Self::constructed_joints`]).
///
/// Minted at the lattice's closings — a chain's `finish` and the
/// `circle`, `circle_split`, `ellipse` and `rectangle` forms — which the builder
/// and every replay ([`replay`], [`replay_recording`],
/// [`replay_guided`]) go through, and from such a loop by
/// [`Self::reversed`] and [`Self::value_channel`]; under `test` and
/// `test-support`, `fixture` reads a table as one. The fields are
/// private to the `path` module. It crosses scalars by one door, which keeps the points its
/// facts were verified at: [`ConstructedLoop::value_channel`] (its
/// `f64` value channel). It is the loop [`crate::ConstructedProfile`]
/// is built from, so a table cannot reach the validation that consumes
/// those facts. It is not a table: it gives its provenance up only by
/// [`ConstructedLoop::into_loop`].
#[derive(Clone, Debug)]
pub struct ConstructedLoop<T: Real> {
    pub(in crate::path) vertices: Vec<Point2<T>>,
    pub(in crate::path) segments: Vec<ConstructedSegment<T>>,
    pub(in crate::path) joints: Vec<usize>,
}

impl<T: Real> ConstructedLoop<T> {
    /// The loop of `chain`'s (vertex, segment leaving it) pairs, its
    /// constructors having made `joints` tangent.
    pub(in crate::path) fn from_chain(
        chain: impl IntoIterator<Item = crate::Link<T, ConstructedSegment<T>>>,
        joints: Vec<usize>,
    ) -> Self {
        let (vertices, segments) = chain.into_iter().unzip();
        Self {
            vertices,
            segments,
            joints,
        }
    }

    /// A closed carrier's loop (`circle`, `circle_split`): every vertex
    /// is a subdivision of the one carrier the form constructs, so
    /// every joint is constructed, and tangent.
    pub(in crate::path) fn carrier(chain: super::ConstructedChain<T>) -> Self {
        let joints = (0..chain.len()).collect();
        Self::from_chain(chain, joints)
    }

    /// The vertices, in traversal order.
    pub fn vertices(&self) -> &[Point2<T>] {
        &self.vertices
    }

    /// The segments, segment `k` running from vertex `k` to vertex
    /// `k + 1 (mod n)`, each with the directions its construction
    /// recorded.
    pub fn segments(&self) -> &[ConstructedSegment<T>] {
        &self.segments
    }

    /// **The joints this loop's constructors made tangent**, as vertex
    /// indices, ascending: a fillet's two, a tangent continuation's or
    /// `.cusp()`'s one, a declared seam arrival's joint 0, and every
    /// joint of a closed carrier. Validation verifies each
    /// ([`crate::ProfileError::TangencyContradicted`]) and records
    /// none: a constructed tangency is not decided from values.
    pub fn constructed_joints(&self) -> &[usize] {
        &self.joints
    }

    /// The same loop traversed the other way: the chain reindexed as
    /// [`ProfileLoop::reversed`] reindexes a table, each segment
    /// reversed with its directions ([`ConstructedSegment::reversed`]),
    /// and each constructed joint carried to its index there
    /// ([`crate::structure::reversed_joint`]).
    #[must_use]
    pub fn reversed(&self) -> Self {
        let (vertices, segments) = crate::retraced_chain(&self.vertices, &self.segments);
        let n = vertices.len();
        let mut joints: Vec<usize> = self
            .joints
            .iter()
            .map(|&j| crate::structure::reversed_joint(j, n))
            .collect();
        joints.sort_unstable();
        Self {
            vertices,
            segments,
            joints,
        }
    }

    /// **The loop, giving up its provenance**: the table its points
    /// and segments make. The joints its constructors made and the
    /// directions they recorded are not in it, and validation decides
    /// them again.
    #[must_use]
    pub fn into_loop(self) -> ProfileLoop<T> {
        ProfileLoop::from_chain(
            self.vertices
                .into_iter()
                .zip(self.segments.into_iter().map(ConstructedSegment::segment)),
        )
    }
}

impl<T: geom_core::spline::SpanLocate> ConstructedLoop<T> {
    /// This loop's value channel: each value's one `f64`
    /// ([`SpanLocate::value_channel`](geom_core::spline::SpanLocate::value_channel),
    /// NaN where there is none, which validation refuses), each
    /// direction through its own read down
    /// ([`ConstructedSegment::value_channel`]), the constructed joints
    /// kept. The facts were verified at these values' points, so they
    /// hold of the channel as they hold of the loop.
    #[must_use]
    pub fn value_channel(&self) -> ConstructedLoop<f64> {
        ConstructedLoop {
            vertices: self
                .vertices
                .iter()
                .map(|p| p.map(geom_core::spline::SpanLocate::value_channel))
                .collect(),
            segments: self.segments.iter().map(|s| s.value_channel()).collect(),
            joints: self.joints.clone(),
        }
    }
}

/// **The fixture door for a constructed loop**: a table read as if the
/// lattice had built it, its constructors having made `joints` tangent,
/// recorded no arc's radials, and minted each line's stride from its
/// chord as the chain does for a line whose verb measured none
/// (`seg::mint_stride`). It exists for the rows that pin what validation
/// does with a constructor's joint the geometry contradicts, which the
/// lattice itself never builds. Absent from every shipped build.
#[cfg(any(test, feature = "test-support"))]
impl<T: geom_core::Decide> ConstructedLoop<T> {
    /// The fixture (type docs).
    ///
    /// # Panics
    ///
    /// Where a side lies along an axis and which way is undecided over
    /// the box: the mint's refusal, which a fixture does not carry.
    #[must_use]
    #[expect(
        clippy::panic,
        reason = "a fixture door, absent from every shipped build, whose callers hand it tables"
    )]
    pub fn fixture(loop_: ProfileLoop<T>, joints: Vec<usize>) -> Self {
        let vertices = loop_.vertices();
        let n = vertices.len();
        let segments = loop_
            .segments()
            .iter()
            .enumerate()
            .map(|(k, &segment)| match segment {
                crate::Segment::Line => {
                    let chord = vertices[(k + 1) % n] - vertices[k];
                    let Ok(stride) = crate::seg::mint_stride(chord) else {
                        panic!("the fixture's side {k} lies along an axis with its sense undecided")
                    };
                    ConstructedSegment::Line { stride }
                }
                crate::Segment::Arc(arc) => ConstructedSegment::Arc { arc, radials: None },
                crate::Segment::Ellipse(ellipse) => ConstructedSegment::Ellipse { ellipse },
            })
            .collect();
        Self {
            vertices: loop_.vertices().to_vec(),
            segments,
            joints,
        }
    }
}

/// The driver proper: one walk over the steps, one guide, one chain,
/// finished as `F`: a loop closed at its last step, or a path ended
/// open after it.
fn drive<T: ArcCarrierScalar, F: Finish<T>>(
    steps: &[Step<T>],
    tol: Tol,
    guide: Guide<T>,
) -> Result<F, ReplayError<T>> {
    walk(steps, tol, guide)
        .and_then(|walked| F::finish(walked, steps, tol))
        .map_err(|refusal| refusal.read_as(F::VOCABULARY, steps))
}

/// **What a walk finishes as.** The walk, its guide and the record it
/// keeps are one; a loop and a path differ only in where the program
/// may stop and what the stopped chain lowers to.
trait Finish<T: ArcCarrierScalar>: Sized {
    /// What the program is read as, which its lattice refusals are
    /// said in.
    const VOCABULARY: Vocabulary;

    /// The chain's result where the walk stopped, or the refusal of
    /// stopping there.
    fn finish(walked: Walked<T>, steps: &[Step<T>], tol: Tol) -> Result<Self, ReplayError<T>>;

    /// The discrete choices the lowering made.
    fn structure(&self) -> &ReplayStructure;
}

/// The program ends at the step that closed the loop: a step after it
/// refuses, since no verb continues a closed loop.
fn nothing_after_the_close<T: Real>(steps: &[Step<T>], at: usize) -> Result<(), ReplayError<T>> {
    match steps.get(at + 1) {
        Some(extra) => Err(ReplayError::transition(
            at + 1,
            TipState::Closed,
            extra.verb(),
        )),
        None => Ok(()),
    }
}

/// The program ended at `state`, where it may not end.
fn ended_at<T: Real>(steps: &[Step<T>], state: TipState) -> ReplayError<T> {
    ReplayError::new(
        steps.len(),
        ReplayErrorKind::Transition { state, verb: None },
    )
}

impl<T: ArcCarrierScalar> Finish<T> for ClosedLoop<T> {
    const VOCABULARY: Vocabulary = Vocabulary::Program;

    fn finish(walked: Walked<T>, steps: &[Step<T>], _: Tol) -> Result<Self, ReplayError<T>> {
        match walked {
            Walked::Closed { at, closed } => nothing_after_the_close(steps, at).map(|()| closed),
            Walked::Open(tip) => Err(ended_at(steps, tip.state())),
        }
    }

    fn structure(&self) -> &ReplayStructure {
        &self.structure
    }
}

/// A path ends at a leg end and nowhere else: the one tip whose typed
/// value has [`PartialPath::end`]. Its end-of-chain refusals are raised
/// at the last step, the one whose leg the path ends on.
impl<T: ArcCarrierScalar> Finish<T> for OpenPath<T> {
    const VOCABULARY: Vocabulary = Vocabulary::Path;

    fn finish(walked: Walked<T>, steps: &[Step<T>], tol: Tol) -> Result<Self, ReplayError<T>> {
        match walked {
            Walked::Closed { at, .. } => {
                nothing_after_the_close(steps, at)?;
                Err(ended_at(steps, TipState::Closed))
            }
            Walked::Open(DynTip::DirectedPoint(tip)) => tip
                .end(tol)
                .map_err(|refusal| ReplayError::new(steps.len() - 1, refusal.into())),
            Walked::Open(tip) => Err(ended_at(steps, tip.state())),
        }
    }

    fn structure(&self) -> &ReplayStructure {
        &self.structure
    }
}

/// Where a walk over the steps stopped.
// Size skew as `Applied`'s: the tip is what a walk carries.
#[allow(clippy::large_enum_variant)]
enum Walked<T: Real> {
    /// The step at `at` closed the loop.
    Closed {
        /// The closing step.
        at: usize,
        /// What it closed.
        closed: ClosedLoop<T>,
    },
    /// The steps ran out with the chain open at this tip.
    Open(DynTip<T>),
}

/// The one walk every replay and [`pen`] take: each step applied to
/// the tip in turn, until one closes the loop or the steps run out.
fn walk<T: ArcCarrierScalar>(
    steps: &[Step<T>],
    tol: Tol,
    mut guide: Guide<T>,
) -> Result<Walked<T>, ReplayError<T>> {
    // THE INSTALL INVARIANT. Exactly the arms that mint a core put the
    // guide into it, by TAKING it — so after the first step a guide
    // still sitting here is one no row took, and everything downstream
    // would select structure freely while calling itself guided. That
    // is the one way this machinery can fail without saying anything,
    // so it is checked rather than commented: a row added to the table
    // that mints a core and forgets the install fails here, at its
    // first use, instead of quietly degrading a lane pass.
    //
    // The complete-loop forms (`Circle`, `CircleSplit`, `Ellipse`, `Rectangle`) mint no core at
    // all and resolve no fillet, so they are exempt by construction —
    // they close in the same step, and the check runs only where a
    // chain continues.
    let mut tip = DynTip::Entry;
    for (i, step) in steps.iter().enumerate() {
        let applied =
            apply(tip, *step, tol, &mut guide).map_err(|kind| ReplayError::new(i, kind))?;
        if i == 0 && guide.is_guided() && matches!(applied, Applied::Tip(_)) {
            return Err(ReplayError::new(
                0,
                ReplayErrorKind::Path(
                    PathError::Structure(StructureRefusal::guide_not_installed()),
                ),
            ));
        }
        match applied {
            Applied::Tip(next) => tip = next,
            Applied::Closed(closed) => return Ok(Walked::Closed { at: i, closed }),
        }
    }
    Ok(Walked::Open(tip))
}
