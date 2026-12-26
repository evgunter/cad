//! **Placements**: every copy of a body the tour puts somewhere is a
//! `Node::place` of it, its bundle the mates and values the scene
//! means ([`Answer`]) — each number the scene writes, nothing read back
//! off an evaluation:
//!
//! - [`place_in_world`]: the copy in the world where it stands
//!   ([`stand`]: the identity bundle, no mate and the constant `0` on
//!   every freedom), so it follows every variable its body reads;
//! - [`set_in_world`] and [`in_world_by`]: the copy in the world moved
//!   by values on the world's axes, as written;
//! - [`seat`] and [`against`]: the copy placed into another body's space by values
//!   on that space's axes — how a construction combined with another
//!   joins its space;
//! - [`on_axis`]: a revolve's copy mated by its own axis to a frame's
//!   `z`.
//!
//! A placement is one edit, the insert of the placement holding its
//! whole bundle.
//!
//! **Reading a document back**: [`evaluated`] runs it, and [`body_of`]
//! is the one body a node made, where it stands in its space
//! ([`held_of`] keeps the finished body).
//!
//! **The product** is what a document says it is about, and the scene
//! says it: one copy in the world ([`product_in_world`], and
//! [`with_product`] for a document already finished), or a `⊔` of
//! several ([`set_product`]). Nothing is its product until the scene
//! sets it.
//!
//! **Two kinds of helper write to a document.** One that takes a
//! [`Recording`] adds to it, and answers the refusal of an edit for the
//! scene to pass up: [`prism`], [`seat`], [`set_in_world`], [`on_axis`]
//! and [`product_in_world`]. One that takes a [`Doc`] answers a new one, and
//! panics on a refusal, in the refusal's own words.
//!
//! A body placed against another joins the space that one is in. A
//! target in no space is a mistake in the scene and no refusal of the
//! document's, so every helper that has a target panics on it.

use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{
    BodyRead, CancelToken, Coord, Doc, DocEdit, EditError, EvalOptions, Evaluation, Formula,
    LoopEntry, Mate, Node, Operand, Placed as Answer, ProfileProgram, RecipeNodeId, Recording,
    TargetAxis, apply, evaluate, stand, straight,
};
use pncad::geom_core::Tol;
use pncad::prelude::Dimension;
use pncad::topo::Body;

/// What a placement left: the document and the placement it minted.
pub struct Placed {
    pub doc: Doc<ProfileProgram>,
    pub placement: RecipeNodeId,
}

/// **The product set to `bodies`**: the one body itself, or a `⊔` of
/// several in the order given — the "this is what the document makes"
/// gesture.
///
/// # Panics
///
/// If `bodies` is empty or an edit refuses.
pub fn set_product(doc: &Doc<ProfileProgram>, bodies: &[Operand], tol: Tol) -> Doc<ProfileProgram> {
    let mut doc = doc.clone();
    let product = match bodies {
        [] => panic!("a product is at least one body"),
        [one] => one.clone(),
        several => {
            let insert = DocEdit::InsertNode {
                node: Box::new(Node::Assemble {
                    members: pncad::document::Bodies::spelled(
                        several.iter().cloned().map(BodyRead::plain).collect(),
                    ),
                }),
                fresh: Vec::new(),
            };
            let applied = apply(&doc, &insert, tol)
                .unwrap_or_else(|err| panic!("the product's bodies assemble: {err}"));
            doc = applied.doc;
            Operand::Node(applied.record.minted.expect("an insert mints an id"))
        }
    };
    let set = DocEdit::SetProduct {
        product: Some(product),
    };
    apply(&doc, &set, tol)
        .unwrap_or_else(|err| panic!("the product is set: {err}"))
        .doc
}

/// **The product said anew** as `bodies` ([`set_product`]): the `⊔` the
/// product read before is deleted first, so the product is set anew
/// rather than beside it.
///
/// # Panics
///
/// If `bodies` is empty or an edit refuses.
pub fn replace_product(
    doc: &Doc<ProfileProgram>,
    bodies: &[Operand],
    tol: Tol,
) -> Doc<ProfileProgram> {
    let held = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })));
    let mut doc = doc.clone();
    if let Some(id) = held {
        doc = apply(&doc, &DocEdit::DeleteNode { id }, tol)
            .unwrap_or_else(|err| panic!("the old product's `⊔` deletes: {err}"))
            .doc;
    }
    set_product(&doc, bodies, tol)
}

/// **A prism**: the profile `loops` (an outline, and any holes in it)
/// drawn on its own `xy` and swept `distance` along `z`, or down where
/// `distance` is negative. Answers the node whose body the prism is.
///
/// GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
/// neither a profile nor an extrude has a constructor.
///
/// # Errors
///
/// The insert door's refusal.
pub fn prism(
    rec: &mut Recording<'_, ProfileProgram>,
    loops: impl IntoIterator<Item = impl Into<LoopEntry<Formula>>>,
    distance: Formula,
) -> Result<RecipeNodeId, EditError> {
    let profile = rec.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    }))?;
    rec.insert(Node::Extrude {
        profile: profile.into(),
        distance,
        slide: straight(),
    })
}

/// What [`seat`] placed.
pub struct Seated {
    /// The placement: the seated copy is its output.
    pub copy: RecipeNodeId,
    /// The space the copy joined, as a placement's target reads it: what
    /// a pattern of the copy is placed into.
    pub space: Operand,
}

/// **`body` seated on `target`**: a copy of it in the space `target` is
/// in, moved by `values` on that space's axes as written, each freedom
/// no value names written `0`.
///
/// GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
/// placing a body in another's space takes the space, the bundle and the
/// insert, and no one call does.
///
/// # Errors
///
/// The insert door's refusal.
///
/// # Panics
///
/// If `target` is in no space.
pub fn seat(
    rec: &mut Recording<'_, ProfileProgram>,
    body: impl Into<Operand>,
    target: impl Into<Operand>,
    values: Vec<(Coord<Operand>, Formula)>,
) -> Result<Seated, EditError> {
    let space = space_of(rec.doc(), &target.into());
    let copy = rec.insert(Node::place(
        BodyRead::plain(body.into()),
        space.clone(),
        Answer::unmated(values).bundle(),
    ))?;
    Ok(Seated { copy, space })
}

/// **`body` set in the world**: a copy of it moved by `values` on the
/// world's axes as written, each freedom no value names written `0`.
/// The spins are a chain of turns about the world's `x`, `y` and `z`
/// through the copy's origin, and the slides carry it from there.
/// Answers the placement, whose output is the copy.
///
/// # Errors
///
/// The insert door's refusal.
pub fn set_in_world(
    rec: &mut Recording<'_, ProfileProgram>,
    body: impl Into<Operand>,
    values: Vec<(Coord<Operand>, Formula)>,
) -> Result<RecipeNodeId, EditError> {
    rec.insert(Node::place(
        BodyRead::plain(body.into()),
        world(),
        Answer::unmated(values).bundle(),
    ))
}

/// **One copy of `body` in the world, where the body stands
/// ([`stand`]), set as the document's product.**
///
/// GAP (work/pydoor/a-rust-caller-writes-its-own-place-and-make-it-the-product.md):
/// no one call makes a body the product.
///
/// # Errors
///
/// The edit that refuses.
pub fn product_in_world(
    rec: &mut Recording<'_, ProfileProgram>,
    body: impl Into<Operand>,
) -> Result<(), EditError> {
    let copy = rec.insert(Node::place(
        BodyRead::plain(body.into()),
        world(),
        stand().bundle(),
    ))?;
    rec.apply(DocEdit::SetProduct {
        product: Some(Operand::Node(copy)),
    })?;
    Ok(())
}

/// **`doc` with `body` made its product** ([`product_in_world`]): the
/// document a scene's gallery shows, from the recipe its stops
/// evaluate.
///
/// # Panics
///
/// If an edit refuses.
pub fn with_product(
    doc: &Doc<ProfileProgram>,
    body: impl Into<Operand>,
    tol: Tol,
) -> Doc<ProfileProgram> {
    let mut rec = Recording::start(doc, tol);
    let made = product_in_world(&mut rec, body).and_then(|()| rec.finish());
    made.unwrap_or_else(|err| panic!("the body is not made the product: {err}"))
        .doc
}

/// One copy of `body` in the world where it stands ([`stand`]).
///
/// # Panics
///
/// If an edit refuses.
pub fn place_in_world(doc: &Doc<ProfileProgram>, body: impl Into<Operand>, tol: Tol) -> Placed {
    written(doc, body.into(), world(), stand(), tol)
}

/// One copy of `body` in the world placed by `values` on the world's
/// axes as written — the spins a chain of turns about the world's `x`,
/// `y` and `z` through the copy's origin, the slides where they carry
/// it — each freedom no value names written `0`.
///
/// # Panics
///
/// If an edit refuses.
pub fn in_world_by(
    doc: &Doc<ProfileProgram>,
    body: impl Into<Operand>,
    values: Vec<(Coord<Operand>, Formula)>,
    tol: Tol,
) -> Placed {
    written(doc, body.into(), world(), Answer::unmated(values), tol)
}

/// A copy of `body` placed into `target`'s space by `values` on that
/// space's axes, as written ([`in_world_by`]'s rule). The placement's
/// output is the copy, in `target`'s space.
///
/// # Panics
///
/// If `target` is in no space, or an edit refuses.
pub fn against(
    doc: &Doc<ProfileProgram>,
    target: impl Into<Operand>,
    body: impl Into<Operand>,
    values: Vec<(Coord<Operand>, Formula)>,
    tol: Tol,
) -> Placed {
    let (target, body) = (target.into(), body.into());
    let space = space_of(doc, &target);
    written(doc, body, space, Answer::unmated(values), tol)
}

/// **The slides along the space's `x`, `y` and `z`** by `by`, each
/// that is not zero.
pub fn slides(by: [f64; 3]) -> Vec<(Coord<Operand>, Formula)> {
    TargetAxis::ALL
        .into_iter()
        .zip(by)
        .filter(|&(_, by)| by != 0.0)
        .map(|(axis, by)| {
            let by = Formula::literal(by, Dimension::Length).expect("a finite length");
            (Coord::slide(axis), by)
        })
        .collect()
}

/// `turn/den`, negated where `neg`: an exact fraction of a turn.
pub fn turn(den: u64, neg: bool) -> Formula {
    let t = Formula::turn_over(den).expect("a turn is an angle");
    if neg {
        Formula::neg(t).expect("an angle negates")
    } else {
        t
    }
}

/// **A copy of the full revolve `revolve` standing on the `z` of
/// `frame`** — a frame read off the body it joins and stated by exact
/// moves ([`pncad::document::moved_frame`]), so a quarter turn is
/// `turn/4` and the axis is exactly where it is meant: an `Axis` mate
/// from the revolve's own axis, under the orientation `orient` that puts
/// that axis on the frame's `z`, slid along it by `slide` — the target
/// axis the orientation puts the revolve's axis on, and its coordinate
/// there — its spin about it the constant `0`.
///
/// # Errors
///
/// The insert door's refusal.
///
/// # Panics
///
/// If `frame` is in no space.
pub fn on_axis(
    rec: &mut Recording<'_, ProfileProgram>,
    revolve: RecipeNodeId,
    frame: Operand,
    slide: (TargetAxis, Formula),
    orient: pncad::document::Orientation,
) -> Result<RecipeNodeId, EditError> {
    let space = space_of(rec.doc(), &frame);
    let to = Operand::Pose(Box::new(PoseDef::Slide {
        pose: RoleRead::through(frame.clone(), PoseRole::Z),
        along: RoleRead::through(frame, PoseRole::Z),
        by: Formula::zero(Dimension::Length),
    }));
    let mate = Mate {
        on: Operand::Output {
            node: revolve,
            port: 1,
        }
        .into(),
        to: to.into(),
        sensed: Some(pncad::document::Sensed {
            sense: pncad::document::MateSense::Same,
            orient,
        }),
    };
    // The slide an axis mate leaves, written; its spin is the constant 0.
    let placed = Answer::of(
        rec.doc(),
        vec![mate],
        vec![(Coord::slide(slide.0), slide.1)],
    );
    rec.insert(Node::place(
        BodyRead::plain(Operand::output(revolve, 0)),
        space,
        placed.bundle(),
    ))
}

/// The world's space, as a placement's target reads it.
fn world() -> Operand {
    Operand::Var(pncad::document::VarId::WORLD)
}

/// **The space `target` is in**, as a placement's target reads it: a
/// copy placed against a body joins that body's space.
///
/// # Panics
///
/// If `target` is in no space.
fn space_of(doc: &Doc<ProfileProgram>, target: &Operand) -> Operand {
    Operand::Var(
        doc.operand_space(target)
            .unwrap_or_else(|| panic!("the target of a placement is in no space: {target:?}")),
    )
}

/// The placement of `body` into `space` written as one edit: the insert
/// of the placement holding what the door answered
/// ([`pncad::document::stand`] and the rest), its whole bundle.
fn written(
    doc: &Doc<ProfileProgram>,
    body: Operand,
    space: Operand,
    placed: Answer,
    tol: Tol,
) -> Placed {
    let edit = DocEdit::place(BodyRead::plain(body), space, placed.bundle());
    let applied =
        apply(doc, &edit, tol).unwrap_or_else(|err| panic!("the placement applies: {err}"));
    let placement = applied.record.minted.expect("an insert mints an id");
    Placed {
        doc: applied.doc,
        placement,
    }
}

/// **A body where it stands in its space**, as the evaluation holds it:
/// the façade's read-out door ([`pncad::export::body_in_space`]), which
/// composes the value's body into its space's coordinates. A body
/// computed in its space's coordinates is itself. The value reads as its
/// body, and at `f64` it is the finished body
/// ([`pncad::document::Held::at_f64`]) a door that takes one is handed.
pub fn in_its_space<S: crate::scalar::Scalar>(
    body: &pncad::document::Framed<S>,
    tol: Tol,
) -> pncad::document::Held<S> {
    pncad::export::body_in_space(body, tol)
        .unwrap_or_else(|e| panic!("a body composes into its space: {e}"))
}

/// **`doc` evaluated at `f64`**, every node of it.
///
/// # Panics
///
/// If the run is stopped, which nothing here does.
pub fn evaluated(doc: &Doc<ProfileProgram>, tol: Tol) -> Evaluation<f64> {
    evaluate(doc, None, &CancelToken::new(), &EvalOptions::default(), tol)
        .expect("nothing stops the run")
}

/// **The one body that `node` made**, where it stands in its space
/// ([`in_its_space`]), as the evaluation holds it.
///
/// # Panics
///
/// If the node refused, naming its refusal, or made anything but one body.
pub fn held_of<S: crate::scalar::Scalar>(
    ev: &Evaluation<S>,
    node: RecipeNodeId,
    tol: Tol,
) -> pncad::document::Held<S> {
    let value = ev
        .value(node)
        .unwrap_or_else(|| panic!("the node refused: {:?}", ev.node_error(node)));
    match value.payload.one_body() {
        Some(Some(body)) => in_its_space(body, tol),
        _ => panic!("expected one body, got {:?}", value.payload),
    }
}

/// [`held_of`]'s body, a copy of its own.
///
/// # Panics
///
/// As [`held_of`].
pub fn body_of<S: crate::scalar::Scalar>(
    ev: &Evaluation<S>,
    node: RecipeNodeId,
    tol: Tol,
) -> Body<S> {
    Body::clone(&held_of(ev, node, tol))
}
