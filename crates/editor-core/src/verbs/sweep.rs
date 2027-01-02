//! **The sweep pair's correspondence** — the profile-operand verbs, in
//! the same per-instance-data pattern as the blends'.
//!
//! # What is shared, and what is not
//!
//! `Node::Extrude` and `Node::Revolve` share their OPERAND and their
//! shape downstream of the run: one validated profile in, one body
//! out with a solid for each of its regions, a birth record whose
//! emitter mints a full table in canonical profile numbering, and the
//! same per-edge parameter flow. Everything upstream of the run
//! differs, and it differs in DOCUMENT semantics
//! rather than in literals: an extrude reads its translation, while a revolve
//! resolves an axis node, checks that
//! the axis and the profile are written against the same frame, and
//! classifies the authored angle as full or partial at its own funnel
//! site. None of that is a verb parameter, so none of it is declared
//! here — it stays in the lowering's per-node arms.
//!
//! What that means for the shape below: the correspondence is generic
//! in the ARGUMENT its `build` takes (`A`) and the PAYLOAD it builds
//! (`P`), because the two verbs' payloads are genuinely different — a
//! depth and a slide for one, an axis and a classified revolution for the other
//! — and in the BUNDLE the payload's door hands back (`R`), `Extruded`
//! for one and `Revolved` for the other. `build` is pure construction;
//! `run` is the kernel verb's own `run_profile`, named by path.
//! Each family's door returns its own bundle, so [`ProfileVerb::read`]
//! takes it typed: it calls that family's emitter and hands back the
//! two things the generic lowering needs, the body and the table.

use std::sync::Arc;

use geom_core::{Decide, Tol, Vec2, Vec3};
use profile::ValidatedProfile;
use sweep::{Extruded, Revolution, RevolveAxis, Revolved};
use verbs::{DoorScalar, Extrude, Revolve, VerbError};

use crate::eval::NodeErrorKind;
use crate::names::{self, NameTable};
use crate::node::RecipeNodeId;

/// **What a sweep produced, read out of its bundle**: the body and the
/// names emitted from the birth record.
pub(crate) struct SweptOut<T: topo::AtRestPolicy> {
    /// The swept body, moved out of the bundle: the door's leaf
    /// ([`topo::AtRestPolicy::leaf`]).
    pub(crate) body: T::Leaf,
    /// The names, emitted before the bundle was taken apart.
    pub(crate) table: Arc<NameTable>,
}

/// A profile verb's run: its kernel payload, the operand profile and the
/// tolerance in; the door's bundle, or its refusal verbatim, out.
pub(crate) type ProfileRun<T, P, R> = fn(&P, &ValidatedProfile<T>, Tol) -> Result<R, VerbError<T>>;

/// **One profile-operand verb's correspondence**, as data — everything
/// the generic lowering needs once the node's own semantics have been
/// resolved to the verb's arguments.
///
/// `A` is the argument shape of this verb's payload, `P` the payload
/// itself and `R` the bundle its door returns (module docs). Every field
/// is a function pointer per instance, no match over the kernel's verb
/// vocabulary.
pub(crate) struct ProfileVerb<T: topo::AtRestPolicy + Decide, A, P, R> {
    /// **Resolved arguments → the kernel verb's payload.** The one place
    /// a document's evaluated translation, or its resolved axis and
    /// classified revolution, becomes a payload; it decides nothing.
    pub(crate) build: fn(A) -> P,
    /// **The payload's own door** — the kernel verb's `run_profile`.
    pub(crate) run: ProfileRun<T, P, R>,
    /// This verb's bundle reader: this node's id, the bundle, and the
    /// piece every canonical position of the operand profile is (what
    /// the emitter names by), in; the body and the names out.
    pub(crate) read:
        fn(RecipeNodeId, R, &crate::eval::ProfilePieces) -> Result<SweptOut<T>, NodeErrorKind>,
}

/// The extrude's reader. Names FIRST — the emitter reads the whole
/// bundle — then takes the bundle apart, so nothing is cloned and the
/// body is moved rather than copied.
fn read_extrude<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    built: Extruded<T>,
    pieces: &crate::eval::ProfilePieces,
) -> Result<SweptOut<T>, NodeErrorKind> {
    let table = names::name_extrude(id, &built, pieces).map_err(NodeErrorKind::Naming)?;
    let Extruded { body, .. } = built;
    Ok(SweptOut { body, table })
}

/// The revolve's reader.
fn read_revolve<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    built: Revolved<T>,
    pieces: &crate::eval::ProfilePieces,
) -> Result<SweptOut<T>, NodeErrorKind> {
    let table = names::name_revolve(id, &built, pieces).map_err(NodeErrorKind::Naming)?;
    let Revolved { body, .. } = built;
    Ok(SweptOut { body, table })
}

/// The extrude's correspondence type: the sweep's translation in the
/// profile's coordinates and whether it leans by none
/// (`crate::eval::slots::runs_along_its_normal`), built into an [`Extrude`] along the profile's
/// normal, run to an [`Extruded`].
pub(crate) type ExtrudeVerb<T> = ProfileVerb<T, (Vec3<T>, bool), Extrude<T>, Extruded<T>>;

/// The revolve's correspondence type: an axis and a classified
/// revolution, built into a [`Revolve`], run to a [`Revolved`].
pub(crate) type RevolveVerb<T> =
    ProfileVerb<T, (RevolveAxis<T>, Revolution<T>), Revolve<T>, Revolved<T>>;

/// The extrude's correspondence.
///
/// A function rather than a `const` because the struct is generic in
/// the lane scalar and a module-level const cannot be; the call is
/// monomorphized and inlined.
pub(crate) fn extrude<T: DoorScalar>() -> ExtrudeVerb<T> {
    ProfileVerb {
        build: |(by, straight)| Extrude {
            distance: by.z,
            slide: (!straight).then(|| Vec2::new(by.x, by.y)),
        },
        run: Extrude::run_profile,
        read: read_extrude,
    }
}

/// The revolve's correspondence.
pub(crate) fn revolve<T: DoorScalar>() -> RevolveVerb<T> {
    ProfileVerb {
        build: |(axis, revolution)| Revolve { axis, revolution },
        run: Revolve::run_profile,
        read: read_revolve,
    }
}
