//! The parametric heat-sink strip (#91 C5): the tour's first M4-layer
//! showcase. ONE editor-core recipe document — base extrude, a fin
//! extrude seated on the base and drafted, a row of the fin — one
//! placement over the index `k = index(5)`, fin `k` slid
//! `scalar(k)·312.5 mm` (D10 `[repetition]`) — a `Union` folding the
//! base and the fin family into one body, and a `Fillet` rounding the
//! base's twelve edges on the unioned part — evaluated three times with the fin count edited
//! 5 → 7 → 9 by redefining the index's count. Each re-eval feeds the
//! PRIOR evaluation as the memo, so the caption's recompute counters are
//! the downstream-only-recompute story: the count edit re-runs the row,
//! the union, the fillet and the count of its solids, and everything
//! upstream of the index — the base, the one fin, its draft and the
//! measure of its lean — is reused by content key. Stable names (each
//! fin's names under its `Member(k)`) survive the edits, counted live.
//!
//! # The fin is drafted once, before the row
//!
//! A cast fin tapers, so that it leaves its mould. The one fin's four
//! walls are found by asking which stand parallel to the pull
//! (`GeomPred::FaceLean`), and a `Draft` leans each by [`DRAFT`] about
//! the plate's top face. So a fin is its drawn size where it leaves the
//! plate, however deep its foot goes, and the row repeats the tapered
//! fin.
//!
//! # What the document claims of itself
//!
//! Two assertions, re-decided at every evaluation: a fin's wall leans at
//! least [`LEAST_DRAFT`], and the finished part is one solid, which is
//! what the fins are sunk for ([`claims_hold`]).
//!
//! # Sunk fins, and flush ones ([`flush_fins`], run live)
//!
//! **The fins sit 1/16 inside the base rather than flush on it** — "the
//! table-leg pattern", a transversal union instead of a face contact.
//! A real extruded heat sink's fins are flush with its base, and the
//! flush document builds: fins sketched ON the base top, the union
//! glues the five base-face contacts on their decided zero (D10,
//! Booleans), and the union against the five-member fin family comes
//! out at the closed-form volume of the rounded base + 5
//! fins.
//!
//! The count EDIT builds in one step too: the edit to 7 leaves
//! `Member(5)` and `Member(6)` flush with the base, and the union
//! glues them alike, at the closed-form volume of 7 fins with the
//! union keeping its id. The
//! scene keeps the sunk fins as its subject, and measures the flush
//! document's edit beside them.
//!
//! # The base is rounded after the union
//!
//! **The fillet is the last node**, so the count edit re-runs it on the
//! part it changed. Its twelve edges are the union's edges that came
//! through from the plate's read, selected once at five fins and
//! stored by name. The fins' feet are rectangular rings of the plate's
//! top face, and the blend meters each ring edge against each band's
//! trimline before it carves: the fins stand 1/8 inside the long edges
//! and 1/4 inside the near end, so at r = 1/32 every foot clears every
//! trimline.
//!
//! The radius is under 1/16 because the ninth fin's outer wall stands
//! 1/16 inside the base's end face: at r = 1/16 that wall's foot lies on
//! the end band's trimline, and the nine-fin fillet refuses
//! `FaceClearanceUncertified` at a margin of zero (the sampled screen
//! answers before the exact ring meter, because the foot's edge runs
//! parallel to the band).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pncad::analysis::AssertionVerdict;
use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::prelude::{AuthoredNode, StableName};
use std::collections::BTreeMap;

use pncad::document::{
    AssertionRelation, Bodies, BodyRead, CancelToken, Claim, Doc, DocEdit, EvalOptions, Evaluation,
    Formula, LoopProgram, MeasurePrimitive, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis, ValuePayload, VarDecl, VarId, VarName, VarRef, apply, evaluate, parse_formula,
};
// `probe_solids` is the only scene door pinned to the recording scalar
// (see its note), and it rides the `probe` feature with it.
#[cfg(feature = "probe")]
use pncad::geom_core::Probe;
use pncad::select::{
    CapEnd, EntityKind, GeomPred, Lean, LeanSet, NamePat, SegPat, SegTag, Selector, select,
    select_where,
};

use crate::scalar::Scalar;

/// The U8a text door, no params in scope: the tour's expressions are
/// authored the way a user would type them (`250 mm`, `5`) and go
/// through the checking parser.
/// **Authored CANONICALLY, deliberately**: this scene and `checks` are
/// the default half of the units exhibit, against `ring` (millimetres
/// and half-turns) and `diefillet` (millimetres and degrees). Nothing
/// here names a unit, so every literal stores the canonical row for
/// its dimension and the panel opens on `m` because the document SAYS
/// `m` — not because a reader had to pick a fallback.
fn pe(src: &str) -> Formula {
    parse_formula(src, &BTreeMap::new()).expect("tour expression")
}
use crate::{SceneBody, TourStop, View};
use pncad::geom_core::Tol;

/// The count-5 name table's size, pinned: the fin family's table is
/// each fin's names under its `Member(k)` and nothing family-wide, so it
/// is five times one seated fin's 27. Moving it is the naming
/// vocabulary moving — see the assertion below.
const HEATSINK_NAMES_AT_5: usize = 135;
/// The base plate, `3 × 1 × 0.25`.
const BASE: [f64; 3] = [3.0, 1.0, 0.25];
/// The base fillet's radius, as authored (`R` below is the same value).
const RADIUS: &str = "31.25 mm";
const R: f64 = 0.03125;
/// The lean of a fin's walls from the pull.
const DRAFT: &str = "3 deg";
/// The least lean the document asks of a fin's walls.
const LEAST_DRAFT: &str = "2 deg";
/// A fin's footprint where it leaves the plate, and how far it stands
/// above the plate's top.
const FIN: [f64; 3] = [0.1875, 0.75, 0.75];

/// How a fin meets the base.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seat {
    /// 1/16 inside the base: a transversal union.
    Sunk,
    /// On the base top, every foot a flush contact the union glues.
    Flush,
}

pub struct Recipe {
    pub doc: Doc<ProfileProgram>,
    /// The placement whose copy is the fin family.
    group: RecipeNodeId,
    /// The index `k = index(n)` the fins are copied over: its count is
    /// the fin count, and what the count edit redefines.
    fins: VarId,
    /// The `Fillet` that rounds the plate's edges on the unioned part:
    /// the document's final body.
    pub solid: RecipeNodeId,
    /// The assertions: the least draft, and the part one solid.
    claims: [RecipeNodeId; 2],
}

fn insert(doc: &mut Doc<ProfileProgram>, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("insert node");
    *doc = applied.doc;
    applied.record.minted.expect("insert mints an id")
}

fn eval(doc: &Doc<ProfileProgram>, prior: Option<&Evaluation<f64>>, tol: Tol) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        prior.map(|ev| ev as _),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run")
}

/// The fin-count edit, the one the tour's story is about: the index
/// redefined at count `n`.
fn set_count(doc: &Doc<ProfileProgram>, fins: VarId, n: usize, tol: Tol) -> Doc<ProfileProgram> {
    apply(
        doc,
        &DocEdit::DefineVar {
            var: VarRef::Id(fins),
            def: VarDecl::Index {
                count: pe(&format!("{n}")),
                after: None,
            },
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("count edit")
    .doc
}

/// The scene's own document: fins sunk.
pub fn scene_doc(tol: Tol) -> Recipe {
    build_doc(tol, Seat::Sunk)
}

/// The face `extrude`'s sweep ends on, as `body` carries it.
fn top_of(ev: &Evaluation<f64>, body: RecipeNodeId, extrude: RecipeNodeId) -> StableName {
    let top = NamePat::of_kind(EntityKind::Face)
        .node(extrude)
        .seg(SegPat::tag(SegTag::Cap).side(CapEnd::End));
    let mut found = select(ev, body, &Selector::of(top));
    assert_eq!(found.len(), 1, "an extrude has one top: {found:?}");
    found.remove(0)
}

/// Builds the heat sink at five fins. Where a stored selection is
/// needed — the fin's walls, the fillet's edges — it is taken
/// from an evaluation of the document so far: evaluate, select, store.
fn build_doc(tol: Tol, seat: Seat) -> Recipe {
    // The base `[0, 3] × [0, 1]`; the fin `[0.25, 0.4375] × [0.125, 0.875]`
    // where it leaves the base.
    let base_loops = vec![LoopProgram::rectangle(1.5, 0.5, 3.0, 1.0).expect("finite sides")];
    let fin_loops =
        vec![LoopProgram::rectangle(0.34375, 0.5, FIN[0], FIN[1]).expect("finite sides")];
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("heatsink", tol);
    let base_p = insert(
        &mut doc,
        Node::Profile(ProfileProgram {
            loops: base_loops,
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let base = insert(
        &mut doc,
        Node::Extrude {
            profile: base_p.into(),
            distance: pe("250 mm"),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (fin_z, fin_height) = match seat {
        Seat::Sunk => (0.1875, "812.5 mm"),
        Seat::Flush => (0.25, "750 mm"),
    };
    let fin_p = insert(
        &mut doc,
        Node::Profile(ProfileProgram {
            loops: fin_loops,
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let fin_e = insert(
        &mut doc,
        Node::Extrude {
            profile: fin_p.into(),
            distance: pe(fin_height),
            slide: pncad::document::straight(),
        },
        tol,
    );
    // The fin is drawn on its own `xy`, and seated `fin_z` up the base, in
    // the base's space.
    let seated = crate::world::against(
        &doc,
        base,
        fin_e,
        crate::world::slides([0.0, 0.0, fin_z]),
        tol,
    );
    doc = seated.doc;
    let seated = seated.placement;

    // The draft: the walls that stand parallel to the way the fin is
    // pulled, which is the way its tip faces, each leaned about the line
    // it meets the plate's top face in.
    let ev = eval(&doc, None, tol);
    let tip = top_of(&ev, seated, fin_e);
    let walls = select_where(
        &ev,
        seated,
        &Selector::of(NamePat::of_kind(EntityKind::Face)),
        &[GeomPred::FaceLean {
            pull: tip.clone(),
            leans: LeanSet::of([Lean::Parallel]),
        }],
        &doc.var_env::<f64>(),
        tol,
    )
    .expect("a box's walls are far from any lean");
    assert_eq!(walls.len(), 4, "the fin's walls: {walls:#?}");
    let wall = walls[0].clone();
    // GAP (work/selfref/a-face-read-as-a-plane-has-no-constructor.md):
    // "this face as a plane" is spelled as its whole operand tree.
    let deck = Operand::Pose(Box::new(PoseDef::Plane {
        face: Operand::select(base, vec![top_of(&ev, base, base)]),
    }));
    let pull = RoleRead::through(deck.clone(), PoseRole::Normal);
    let fin = insert(
        &mut doc,
        Node::draft(seated, walls, deck, pull, pe(DRAFT)),
        tol,
    );

    // The least draft, asserted of the part: a wall stands a quarter turn
    // from the tip, less its lean.
    let to_tip = measured(
        &mut doc,
        &MeasurePrimitive::Angle {
            a: Operand::select(fin, vec![tip]),
            b: Operand::select(fin, vec![wall]),
        },
        tol,
    );
    let lean = Formula::sub(pe("turn/4"), to_tip).expect("two angles");
    let drafted = claim(&mut doc, lean, AssertionRelation::AtLeast, LEAST_DRAFT, tol);

    // One fin per value of `k = index(5)`, fin `k` slid
    // `scalar(k)·312.5 mm` along the base's x.
    let k = VarName::new("k").expect("an index name");
    doc = apply(
        &doc,
        &pncad::pattern::index_decl(k.clone(), pe("5"), None),
        tol,
    )
    .expect("the index declares")
    .doc;
    let fins = doc.var_named("k").expect("the index just declared");
    let space = doc
        .node_space(fin)
        .expect("the drafted fin is in the base's space");
    let group = insert(
        &mut doc,
        pncad::pattern::linear_pattern(
            &k,
            BodyRead::plain(Operand::Node(fin)),
            Operand::Var(space),
            &[(
                pncad::pattern::RowDirection::Axis(TargetAxis::X),
                pe("312.5 mm"),
            )],
            None,
        )
        .expect("the pitch is a length"),
        tol,
    );
    // GAP (work/demos/the-tours-pattern-scenes-write-their-yields-by-hand.md):
    // the yield and the splice are written by hand until the pattern
    // writers write the binder whole.
    // The fins are the binder's yield: what every reader outside
    // `{k in 0..5: …}` reads whole.
    doc = apply(
        &doc,
        &pncad::pattern::yields_edit(fins, &doc.outputs(group)),
        tol,
    )
    .expect("the fins yield")
    .doc;
    let union = insert(
        &mut doc,
        Node::Union {
            members: Bodies::Spelled(vec![Spell::One(base.into()), Spell::all(group)]),
        },
        tol,
    );
    // The plate's twelve edges on the unioned part: the union's edges
    // that came through from the plate's read.
    let edges = select(
        &eval(&doc, None, tol),
        union,
        &Selector::of(
            NamePat::of_kind(EntityKind::Edge)
                .seg(SegPat::tag(SegTag::From).of([NamePat::any().node(base)])),
        ),
    );
    assert_eq!(edges.len(), 12, "the plate's edges: {edges:#?}");
    let solid = insert(&mut doc, Node::fillet(union, pe(RADIUS), edges), tol);
    let pieces = measured(
        &mut doc,
        &MeasurePrimitive::Solids {
            of: Operand::Node(solid),
        },
        tol,
    );
    let one_piece = claim(&mut doc, pieces, AssertionRelation::Equal, "1", tol);
    Recipe {
        doc,
        group,
        fins,
        solid,
        claims: [drafted, one_piece],
    }
}

/// `primitive` measured in the document, read back as the value it
/// defines.
fn measured(
    doc: &mut Doc<ProfileProgram>,
    primitive: &MeasurePrimitive<Operand>,
    tol: Tol,
) -> Formula {
    let dim = primitive.dim();
    let measure = insert(doc, Node::measure(primitive), tol);
    let value = doc.output(measure, 0).expect("a measure defines its value");
    Formula::var(value, dim)
}

/// The assertion that `value` stands in `relation` to `bound`.
fn claim(
    doc: &mut Doc<ProfileProgram>,
    value: Formula,
    relation: AssertionRelation,
    bound: &str,
    tol: Tol,
) -> RecipeNodeId {
    let bound = pe(bound);
    let claim = Claim::Value {
        value,
        bound,
        relation,
    };
    insert(doc, Node::Assertion(claim), tol)
}

/// The document's own two claims, held at this evaluation: the wall's
/// lean, measured, is [`DRAFT`], and the part is one solid. Answers the
/// lean.
fn claims_hold(r: &Recipe, ev: &Evaluation<f64>) -> f64 {
    let [lean, pieces] =
        r.claims.map(
            |at| match &ev.value(at).expect("the assertion evaluated").payload {
                ValuePayload::Assertion(AssertionVerdict::Holds { measured, .. }) => *measured,
                other => panic!("the document's claim holds, got {other:?}"),
            },
        );
    assert!(
        (lean - 3f64.to_radians()).abs() < 1e-12,
        "a fin's wall leans {lean} rad, and it was drafted by {DRAFT}"
    );
    assert_eq!(pieces, 1.0, "the part is one solid");
    lean
}

/// The document's OWN final body, read back, gated on the exact
/// volume: the rounded plate's closed form plus `n` fins.
pub fn solidify<S: Scalar>(
    r: &Recipe,
    ev: &Evaluation<S>,
    n: usize,
    tol: Tol,
) -> pncad::topo::Body<S> {
    let value = ev.value(r.solid).expect("the fillet node evaluated");
    let Some(Some(body)) = value.payload.one_body() else {
        panic!("fillet payload: {:?}", value.payload);
    };
    let body = &pncad::topo::Body::clone(&crate::world::in_its_space(body, tol));
    let want = volume(n);
    let got =
        pncad::topo::mass_properties(&crate::booleans::at_rest(body, tol), tol, crate::printed())
            .expect("mass properties")
            .enclosure
            .volume
            .f();
    assert!(
        (got - want).abs() <= 1e-9,
        "the {n}-fin solid measures {got}, and the rounded base + {n} fins is {want}"
    );
    pncad::topo::validate_geometric(body, tol)
        .unwrap_or_else(|e| panic!("the {n}-fin solid is tier-3 valid, got {e:?}"));
    body.clone()
}

/// The rounded plate's closed form plus `n` fins.
fn volume(n: usize) -> f64 {
    crate::oracles::rounded_box_volume(BASE, R) + n as f64 * fin_gain()
}

/// What one fin adds: its section `s` above the plate's top is its
/// footprint less `s·tan 3°` at each side, `(w − 2ts)(d − 2ts)`,
/// integrated over its height. The part of a sunk fin below the top is
/// inside the plate, so a sunk fin and a flush one add the same.
fn fin_gain() -> f64 {
    let ([w, d, h], t) = (FIN, 3f64.to_radians().tan());
    w * d * h - t * (w + d) * h * h + 4.0 / 3.0 * t * t * h * h * h
}

/// The recipe evaluated + solidified at every fin count the tour
/// shows (5 → 7 → 9, each re-eval fed the prior as memo) — the Probe
/// sweep records the document-evaluation predicates AND the union
/// at every count.
/// Only `crate::probe` calls this, so it rides the `probe` feature with
/// it — otherwise a default build trips `dead_code` under CI's
/// `-D warnings`.
///
/// AT `Probe`, NOT GENERIC OVER [`Scalar`], and the reason is a door
/// that does not exist rather than a preference. `evaluate` requires
/// `EvalScalar`, which since the interval parameter door landed
/// requires `editor_core::analysis::AxisScalar` — a scalar that can
/// bind a widened lane environment. `Scalar` does not imply it, and
/// this crate cannot add it as a bound: `AxisScalar` is deliberately
/// interior to the façade (pncad's own surface census lists it under
/// the E6 driver's vocabulary, NOT carried), so `pncad::` has no
/// spelling for it. The genericity was never exercised either way —
/// `sweep` takes `Vec<ProbeBody>`, so the sole call site could only
/// ever instantiate this at `Probe`, and every other `evaluate` in the
/// demos is concrete at `f64`. Widening the façade so a consumer can
/// name the evaluation contract's own bound is a design question for
/// that census, not something to settle from here.
#[cfg(feature = "probe")]
pub(crate) fn probe_solids(tol: Tol) -> Vec<pncad::topo::Body<Probe>> {
    let r = scene_doc(tol);
    let cancel = CancelToken::new();
    let opts = EvalOptions::default();
    let ev5 = evaluate::<Probe>(&r.doc, None, &cancel, &opts, tol).expect("nothing stops the run");
    let mut out = vec![solidify(&r, &ev5, 5, tol)];
    let mut doc = r.doc.clone();
    let mut prior = ev5;
    for n in [7usize, 9] {
        doc = set_count(&doc, r.fins, n, tol);
        let ev = evaluate::<Probe>(&doc, Some(&prior), &cancel, &opts, tol)
            .expect("nothing stops the run");
        out.push(solidify(&r, &ev, n, tol));
        prior = ev;
    }
    out
}

/// This scene's recipe, as a document the GUI can open: the finished
/// heat sink, placed in the world.
///
/// The same `build_doc` the stops walk — the gallery must not be a
/// second authoring of the scene, or it would stop being evidence
/// about this one.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let r = scene_doc(tol);
    let placed = crate::world::place_in_world(&r.doc, r.solid, tol);
    crate::world::set_product(
        &placed.doc,
        &[pncad::document::Operand::Node(placed.placement)],
        tol,
    )
}

/// Flush fins, measured live — the module docs' first section: the
/// count edit builds the flush document in one edit.
fn flush_fins(tol: Tol) {
    let flush = build_doc(tol, Seat::Flush);
    let ev5 = eval(&flush.doc, None, tol);
    solidify(&flush, &ev5, 5, tol);
    claims_hold(&flush, &ev5);
    println!(
        "   flush fins, 5 Rest contacts: the union glues them and builds, volume {} (gated 1e-9)",
        volume(5)
    );

    let doc7 = set_count(&flush.doc, flush.fins, 7, tol);
    let ev7 = eval(&doc7, Some(&ev5), tol);
    let edited = Recipe { doc: doc7, ..flush };
    solidify(&edited, &ev7, 7, tol);
    claims_hold(&edited, &ev7);
    println!(
        "   flush fins, count edited 5 -> 7: the union glues the two new feet and \
         builds, volume {} (one edit; recomputed {}, reused {}; the union keeps its id)",
        volume(7),
        ev7.recomputed,
        ev7.reused
    );
}

pub fn stops(tol: Tol) -> Vec<TourStop> {
    let r = scene_doc(tol);

    // Evaluate at 5, then EDIT the structural count and re-evaluate
    // against the prior — the memo counters are the demo.
    let ev5 = eval(&r.doc, None, tol);
    assert_eq!(
        ev5.recomputed,
        r.doc.ids().len(),
        "a cold evaluation computes every node"
    );
    let names5 = ev5.table_at(r.group).expect("the fin group @ 5").clone();

    let mut doc = r.doc.clone();
    let mut evs: Vec<(usize, Evaluation<f64>, String)> = Vec::new();
    let cold = format!("cold evaluation: all {} nodes computed", ev5.recomputed);
    evs.push((5, ev5, cold));
    for (prior_idx, n) in [7usize, 9].into_iter().enumerate() {
        doc = set_count(&doc, r.fins, n, tol);
        let ev = eval(&doc, Some(&evs[prior_idx].1), tol);
        let caption = format!(
            "count edit -> {n}: recomputed {} node(s), reused {} (downstream-only recompute)",
            ev.recomputed, ev.reused
        );
        // The fin family, the union that consumes it, the fillet on the
        // union and the count of its solids re-run; the base, the one fin,
        // its draft and the lean read no index, and the assertion on the
        // count reads the same number: they reuse by content key.
        assert_eq!(
            ev.recomputed, 4,
            "a count edit re-runs exactly the fin group, the union, the fillet and the \
             count of its solids"
        );
        assert_eq!(
            ev.reused,
            doc.ids().len() - 4,
            "everything else reuses by content key"
        );
        evs.push((n, ev, caption));
    }

    // Stable names survive the count edits (each fin's under its Member(k)).
    assert_eq!(
        names5.len(),
        HEATSINK_NAMES_AT_5,
        "the count-5 fin-group name table is pinned at {HEATSINK_NAMES_AT_5} entries; a \
         change means the naming emission vocabulary moved - update \
         this pin deliberately"
    );
    let names9 = evs[2].1.table_at(r.group).expect("the fin group @ 9");
    let survived = names5
        .iter()
        .filter(|(name, _)| names9.lookup(name).is_some())
        .count();
    assert_eq!(
        survived,
        names5.len(),
        "every count-5 pattern name must still resolve at count 9"
    );
    println!(
        "   stable names: {survived}/{} of the count-5 pattern names still resolve \
         after both edits (each fin's names under its Member(k))",
        names5.len()
    );
    flush_fins(tol);

    let recipe_ops = "ONE recipe doc: Profile -> Extrude (base), Profile -> Extrude (fin) -> \
         Place on the base -> Draft (the walls parallel to the pull, about the base's top) -> \
         Place over k = index(n) (a row) -> Union -> Fillet (the base's edges); Measure + \
         Assertion (a wall's lean; one solid); count edited by redefining the index";
    let colors = [[0.45, 0.62, 0.62], [0.38, 0.58, 0.68], [0.32, 0.54, 0.74]];
    evs.into_iter()
        .zip(colors)
        .map(|((n, ev, recompute_story), color)| {
            let body = solidify(&r, &ev, n, tol);
            let lean = claims_hold(&r, &ev).to_degrees();
            let name: &'static str = match n {
                5 => "heatsink5",
                7 => "heatsink7",
                _ => "heatsink9",
            };
            TourStop {
                name,
                caption: format!("heat sink ({n} fins)"),
                // Montage cell held by `impeller12`, which makes this
                // scene's claim with a relation rather than one number:
                // its count and its angular step read the SAME
                // parameter. `bench` carries a linear pattern on the
                // sheet already; all three counts here keep their
                // standalone renders.
                montage: false,
                story: "parametric heat-sink strip from ONE recipe document — fin count \
                        is an index's count; this render is one evaluation",
                ops: recipe_ops,
                delta: 1e-2,
                note: Some(format!(
                    "{recompute_story}; the one fin drafted before the row, its walls \
                     measured at {lean:.3} deg to the pull and asserted at least \
                     {LEAST_DRAFT}, and the part asserted one solid; fins sunk 1/16 into \
                     a base rounded at r = 1/32 after the union (volume {} = the rounded plate's closed form + {n} fins, \
                     gated 1e-9); flush fins build too, and a count edit's new feet glue \
                     on their decided zero",
                    volume(n)
                )),
                view: View {
                    elev: 24.0,
                    azim: -62.0,
                    up: 'z',
                },
                bodies: vec![
                    SceneBody::plain(name, color, body)
                        .named(&ev, r.solid)
                        .of_node(&ev, r.solid, tol),
                ],
            }
        })
        .collect()
}
