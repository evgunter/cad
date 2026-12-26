//! **The impeller** — the recipe layer's ring, and one parameter that
//! moves both its count and its step.
//!
//! # What this scene is for
//!
//! `heatsink` next door is the tour's recompute story on a row: one
//! document, a fin count edited 5 → 7 → 9, exactly the nodes downstream
//! of the edit re-run. A ring is its sibling — one placement over the
//! index `k = index(blades)`, blade `k` spun
//! `scalar(k)·(360°/scalar(blades))` about the hub's axis (D10
//! `[repetition]`) — and this is the tour's scene that places anything
//! around an axis.
//!
//! It also does something a row cannot, and that is the reason this
//! scene exists rather than a second comb:
//!
//! **A fan has ONE number, and the recipe layer can say so.** A blade
//! count and an angular step are two slots, and on a comb they are
//! genuinely independent — a fin count and a fin spacing say different
//! things. On a wheel they are not: `N` blades that close the circle
//! step by `360°/N`, and authoring the two separately is authoring the
//! same fact twice. So the index's count is `blades` and the step is
//! `turn / scalar(blades)`, both against ONE document parameter, and the
//! tour's 6 → 8 → 12 is a single [`DocEdit::SetVarValue`] each time.
//!
//! `scalar(n)` is what makes that sayable: a bare `blades` is a
//! `Count`, `Div`'s divisor must be `Scalar`, and the grammar's one
//! promotion is the door between them.
//!
//! # The overlap, and why it is here
//!
//! The hub and the blade are both drawn about the axis they share, so
//! the blade is seated by sliding it up the hub, and the ring turns
//! about that space's `z`.
//!
//! Each blade's root reaches inside the hub's wall, so the union is an
//! ordinary transversal intersection, as `heatsink`'s sunk fins are.
//! Its root is flat and the hub is round, so a root that stopped at the
//! wall would leave a gap beside it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use pncad::document::{
    Bodies, BooleanValue, CancelToken, Dimension, Doc, DocEdit, EvalOptions, Evaluation, Formula,
    FreeValue, FreeVar, LoopProgram, Node, Operand, ProfileProgram, RecipeNodeId, TargetAxis,
    ValuePayload, VarName, apply, evaluate, parse_formula,
};
use pncad::geom_core::Tol;
use pncad::topo::Body;

use crate::{SceneBody, TourStop, View};

/// The hub's radius, metres.
pub const HUB_R: f64 = 1.0;
/// The hub's height.
pub const HUB_H: f64 = 0.75;

/// Where a blade's root starts — inside the hub's wall.
const BLADE_R0: f64 = 0.85;
/// Where a blade's tip ends.
pub const BLADE_R1: f64 = 2.4;
/// Half the blade's thickness.
pub const BLADE_T: f64 = 0.11;
/// The blade's height, and its base — sunk into the hub's own slab so
/// the union has material on both sides of every wall it crosses.
pub const BLADE_Z0: f64 = 0.15;
pub const BLADE_H: f64 = 0.45;

/// The blade counts the scene evaluates, in order.
const COUNTS: [i64; 3] = [6, 8, 12];

/// The scene's chordal deviation.
const DELTA: f64 = 4e-3;

/// The document, plus the two node ids the narration reads.
struct Recipe {
    doc: Doc<ProfileProgram>,
    group: RecipeNodeId,
    solid: RecipeNodeId,
}

/// The parameter table every expression in this document resolves
/// against — one entry, which is the scene's whole point.
fn params() -> BTreeMap<VarName, Dimension> {
    [(VarName::from_static("blades"), Dimension::Count)]
        .into_iter()
        .collect()
}

/// Parse against [`params`]: every expression here may name `blades`.
fn pe(src: &str) -> Formula {
    parse_formula(src, &params()).expect("the impeller's expressions parse")
}

/// The impeller's closed form at `blades` blades: the hub's cylinder, and
/// what each blade adds outside it — the strip from the hub's circle out
/// to the tip, `∫ (BLADE_R1 − √(HUB_R² − y²)) dy` across its thickness,
/// times its height. No two blades meet outside the hub.
#[must_use]
pub fn volume(blades: i64) -> f64 {
    let (r, t) = (HUB_R, BLADE_T);
    let inside_the_hub = t * (r * r - t * t).sqrt() + r * r * (t / r).asin();
    let blade = (2.0 * t * BLADE_R1 - inside_the_hub) * BLADE_H;
    #[allow(clippy::cast_precision_loss)]
    let blades = blades as f64;
    std::f64::consts::PI * r * r * HUB_H + blades * blade
}

/// This scene's recipe at its first count, as a document the GUI can
/// open, the impeller placed in the world: one `SetVarValue` on
/// `blades` is the scene's whole edit.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let r = build_doc(tol);
    let placed = crate::world::place_in_world(&r.doc, r.solid, tol);
    crate::world::set_product(
        &placed.doc,
        &[pncad::document::Operand::Node(placed.placement)],
        tol,
    )
}

fn build_doc(tol: Tol) -> Recipe {
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("impeller", tol);
    let insert = |doc: &mut Doc<ProfileProgram>, node| -> RecipeNodeId {
        let applied = apply(
            doc,
            &DocEdit::InsertNode {
                node,
                fresh: Vec::new(),
            },
            tol,
        )
        .expect("insert node");
        *doc = applied.doc;
        applied.record.minted.expect("insert mints an id")
    };

    // The ONE parameter. Declared `Count`, which is what lets it drive
    // a structural slot at all (spec D3: a count is structural
    // material).
    let applied = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("blades"),
            def: pncad::document::VarDecl::Free(FreeVar::Count { value: COUNTS[0] }),
        },
        tol,
    )
    .expect("the blade count declares");
    doc = applied.doc;

    let len = |v: f64| Formula::literal(v, Dimension::Length).expect("finite");

    let hub_p = insert(
        &mut doc,
        Box::new(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::circle(0.0, 0.0, HUB_R).expect("a finite radius")],
            ids: Vec::new(),
            on: None,
        })),
    );
    let hub_e = insert(
        &mut doc,
        Box::new(Node::Extrude {
            profile: hub_p.into(),
            distance: len(HUB_H),
            slide: pncad::document::straight(),
        }),
    );

    // One blade, reaching from inside the hub out to the tip.
    let blade = LoopProgram::rectangle(
        (BLADE_R0 + BLADE_R1) / 2.0,
        0.0,
        BLADE_R1 - BLADE_R0,
        2.0 * BLADE_T,
    )
    .expect("finite sides");
    let blade_p = insert(
        &mut doc,
        Box::new(Node::Profile(ProfileProgram {
            loops: vec![blade],
            ids: Vec::new(),
            on: None,
        })),
    );
    let blade_e = insert(
        &mut doc,
        Box::new(Node::Extrude {
            profile: blade_p.into(),
            distance: len(BLADE_H),
            slide: pncad::document::straight(),
        }),
    );

    // The blade seated `BLADE_Z0` up the hub, so its base sinks into the
    // hub's slab.
    let seated = crate::world::against(
        &doc,
        hub_e,
        blade_e,
        crate::world::slides([0.0, 0.0, BLADE_Z0]),
        tol,
    );
    doc = seated.doc;

    // **The count and the step, one parameter.** The index's count IS
    // `blades`; the step is `turn / scalar(blades)` through the
    // grammar's Count→Scalar promotion. Nothing downstream has to be
    // told the blades moved.
    let k = VarName::new("k").expect("an index name");
    doc = apply(
        &doc,
        &pncad::pattern::index_decl(k.clone(), pe("blades"), None),
        tol,
    )
    .expect("the blade index declares")
    .doc;
    // The ring: blade `k` spun `scalar(k)·turn/scalar(blades)` about the
    // hub's axis, the `z` of the space both stand in.
    let space = doc.node_space(hub_e).expect("the hub is in a space");
    let ring = pncad::pattern::bolt_circle(
        &doc,
        &k,
        pe("blades"),
        pncad::document::BodyRead::plain(Operand::Node(seated.placement)),
        Operand::Var(space),
        pncad::pattern::RingAxis::Target(TargetAxis::Z),
    )
    .expect("the blade count is a count");
    let group = insert(&mut doc, Box::new(ring));
    // GAP (work/demos/the-tours-pattern-scenes-write-their-yields-by-hand.md):
    // the yield and the splice are written by hand until the pattern
    // writers write the binder whole.
    // The blades are the binder's yield: what the union outside
    // `{k in 0..blades: …}` reads whole.
    let blades = doc.var_named("k").expect("the blade index");
    doc = apply(
        &doc,
        &pncad::pattern::yields_edit(blades, &doc.outputs(group)),
        tol,
    )
    .expect("the blades yield")
    .doc;
    let solid = insert(
        &mut doc,
        Box::new(Node::Union {
            members: Bodies::Spelled(vec![
                pncad::document::Spell::One(hub_e.into()),
                pncad::document::Spell::all(group),
            ]),
        }),
    );
    Recipe { doc, group, solid }
}

/// The document's own final body, read back.
fn body_of(ev: &Evaluation<f64>, at: RecipeNodeId) -> Body<f64> {
    match &ev.value(at).expect("the node evaluated").payload {
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body().clone(),
        other => panic!("the impeller's root is a union, got {other:?}"),
    }
}

pub fn stops(tol: Tol) -> Vec<TourStop> {
    let r = build_doc(tol);
    let cancel = CancelToken::new();
    let opts = EvalOptions::default();

    let mut doc = r.doc.clone();
    let mut evs: Vec<(i64, Evaluation<f64>, String)> = Vec::new();
    let first = evaluate::<f64>(&doc, None, &cancel, &opts, tol).expect("nothing stops the run");
    evs.push((
        COUNTS[0],
        first,
        format!("cold evaluation at {} blades", COUNTS[0]),
    ));

    for (prior, &n) in COUNTS.iter().skip(1).enumerate() {
        // **ONE edit.** Not a count edit and a step edit: the two slots
        // read the same parameter, so the document's own arithmetic
        // moves the step when the count moves.
        let applied = apply(
            &doc,
            &DocEdit::SetVarValue {
                var: VarName::from_static("blades").into(),
                value: FreeValue::Count(n),
            },
            tol,
        )
        .expect("the blade count edits");
        doc = applied.doc;
        let ev = evaluate::<f64>(&doc, Some(&evs[prior].1), &cancel, &opts, tol)
            .expect("nothing stops the run");
        let caption = format!(
            "blades -> {n} in ONE parameter edit: recomputed {} node(s), reused {}",
            ev.recomputed, ev.reused
        );
        evs.push((n, ev, caption));
    }

    // **The name table is EXACTLY linear in the count**, which is the
    // readable form of "one blade's names per blade". It is not
    // proportional in general — a name the family carried once rather
    // than once per member would be an intercept. So what is asserted
    // is the shape that claim really has, a slope and an intercept, with
    // the second difference exactly zero.
    let names: Vec<usize> = evs
        .iter()
        .map(|(_, ev, _)| {
            ev.table_at(r.group)
                .expect("the blade group evaluates")
                .len()
        })
        .collect();
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    let (d0, d1) = (COUNTS[1] - COUNTS[0], COUNTS[2] - COUNTS[1]);
    let per_blade_names = (names[1] - names[0]) / usize::try_from(d0).expect("positive");
    assert_eq!(
        (names[2] - names[1]) / usize::try_from(d1).expect("positive"),
        per_blade_names,
        "the group's names are linear in the count: {names:?} over {COUNTS:?}"
    );
    let name_intercept = names[0] - per_blade_names * usize::try_from(COUNTS[0]).expect("positive");

    // Every count is held to its closed form.
    for (n, ev, _) in &evs {
        let got = pncad::topo::mass_properties(
            &crate::booleans::at_rest(&body_of(ev, r.solid), tol),
            tol,
            crate::printed(),
        )
        .expect("the impeller has a volume")
        .enclosure
        .volume;
        let want = volume(*n);
        assert!(
            (got - want).abs() < 1e-9,
            "the impeller at {n} blades measures {got}, and its closed form is {want}"
        );
    }

    // Tier 3 on every one of them.
    for (n, ev, _) in &evs {
        assert_eq!(
            pncad::topo::validate_geometric(&body_of(ev, r.solid), tol),
            Ok(()),
            "the impeller at {n} blades: tier 3"
        );
    }

    let recompute_note = evs
        .iter()
        .skip(1)
        .map(|(_, _, c)| c.clone())
        .collect::<Vec<_>>()
        .join("; ");

    evs.iter()
        .map(|(n, ev, caption)| {
            let body = body_of(ev, r.solid);
            let vol = pncad::topo::mass_properties(
                &crate::booleans::at_rest(&body, tol),
                tol,
                crate::printed(),
            )
            .expect("volume")
            .enclosure
            .volume;
            // Literal, not `format!` into a leaked `&'static str`:
            // the roster scan in `crates/pncad/tests/all.rs` reads
            // every tour stop's NAME out of this source, and a name it
            // cannot resolve statically is a stop the north-star audit
            // never has to carry a row for. `heatsink` next door has
            // the same shape for the same reason.
            let name: &'static str = match n {
                6 => "impeller6",
                8 => "impeller8",
                _ => "impeller12",
            };
            TourStop {
                name,
                caption: caption.clone(),
                montage: *n == COUNTS[2],
                story: "ONE recipe document: a round hub, one blade, and one \
                        placement over an index `k` that rings the blade around the \
                        hub's own axis, its family unioned with the hub into ONE body. \
                        The blade COUNT and the angular STEP read the SAME document \
                        parameter — the index's count is `blades`, the step is \
                        `turn / scalar(blades)` — so \
                        the tour's 6 -> 8 -> 12 is one `SetVarValue` each time \
                        and the blades still close the circle. A comb's count and \
                        spacing are genuinely independent; a wheel's are not, and the \
                        recipe layer can say which it is",
                ops: "Profile(circle) -> Extrude; Profile(rectangle) -> Extrude -> Place \
                      up the hub; k = index(blades); bolt_circle(blades, the seated \
                      blade, about the hub's axis: spin = scalar(k) * turn / \
                      scalar(blades)) -> Union with the hub; then DocEdit::SetVarValue",
                delta: DELTA,
                note: Some(format!(
                    "{recompute_note}. V = {vol:.9} m^3 at {n} blades, the closed form \
                     of a cylinder and {n} blades cut to its wall (gated 1e-9). The group's stable names are \
                     EXACTLY linear in the count — {per_blade_names} per blade plus \
                     {name_intercept} the family carries once rather than once per \
                     member — so the members stay addressable across every edit"
                )),
                view: View {
                    elev: 34.0,
                    azim: -55.0,
                    up: 'z',
                },
                bodies: vec![
                    SceneBody::plain(name, [0.66, 0.58, 0.44], body).of_node(ev, r.solid, tol),
                ],
            }
        })
        .collect()
}
