//! The parametric heat-sink strip: one document whose fin count is one
//! number.
//!
//! A plate and one fin, the fin seated on the plate and drafted; a row
//! of it, one copy per value of `k = index(fins)`, fin `k` slid
//! `scalar(k)` pitches (D10 `[repetition]`); a `Union` folding plate and
//! fins into one body; and a `Fillet` rounding the plate's twelve edges
//! on the finished part.
//!
//! **The parameter `fins` goes 5 → 7 → 9**, one [`DocEdit::SetVarValue`]
//! each. Each evaluation is handed the one before it, and only what reads
//! the count runs again: the row, the union, the fillet, whether the part
//! releases and the count of its solids. Each fin's names stand under its
//! own `Member(k)`, so they survive the edits.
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
//! Three claims, decided again at every evaluation: each of the drafted
//! fin's four walls leans at least [`LEAST_DRAFT`]; the finished part
//! releases along the pull, so that a mould in two halves lets it go; and
//! it is one solid. They hold at every count. Two edits of the draft break
//! the first two one at a time, and the part builds at both
//! ([`other_drafts`]): drafted by less than the least, it still releases;
//! drafted the other way, its walls lean as much as was asked, and the
//! fins overhang the plate and hold the part in its mould.
//!
//! # Sunk fins, and flush ones ([`flush_fins`])
//!
//! A fin may stand on the plate's top, where the union glues the faces
//! that touch, or reach [`SINK`] into the plate, where it cuts through
//! the top. Either way the part is one solid of the same volume. The
//! scene draws the sunk fins, and edits the count of the flush ones
//! beside them.
//!
//! # The base is rounded after the union
//!
//! The fillet's twelve edges are the union's edges that came through from
//! the plate, selected once at five fins and stored by name. The fins'
//! feet are rectangular rings of the plate's top face, and the blend
//! meters each ring edge against each band's trimline before it carves:
//! the fins stand 1/8 inside the long edges and 1/4 inside the near end,
//! so every foot clears every trimline.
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
use pncad::pattern::{RowDirection, index_def, linear_pattern, yields_edit};
use pncad::prelude::StableName;
use std::collections::BTreeMap;
use std::error::Error;

use pncad::document::{
    AssertionRelation, Bodies, BodyRead, CancelToken, Claim, Dimension, Doc, DocEdit, DraftVerdict,
    EvalOptions, Evaluation, Formula, FreeValue, FreeVar, LoopProgram, MeasurePrimitive, Node,
    Operand, ProfileProgram, RecipeNodeId, Recording, ReleaseVerdict, SiteName, SlotId, Spell,
    TargetAxis, ValuePayload, VarDecl, VarId, VarName, apply, evaluate, parse_formula,
};
// `probe_solids` is the only scene door pinned to the recording scalar
// (see its note), and it rides the `probe` feature with it.
#[cfg(feature = "probe")]
use pncad::geom_core::Probe;
use pncad::select::{
    CapEnd, EntityKind, GeomPred, Lean, LeanSet, NamePat, SegPat, SegTag, Selector, face_frame,
    select, select_where,
};

use pncad::topo::AtRestBody;

use crate::scalar::Scalar;

/// An expression as a user would type it (`250 mm`, `3 deg`),
/// through the checking parser. A literal keeps the unit it is written
/// in, so the panel opens on millimetres and degrees.
fn pe(src: &str) -> Formula {
    parse_formula(src, &BTreeMap::new()).expect("tour expression")
}

/// `metres`, written in millimetres.
fn mm(metres: f64) -> Formula {
    pe(&format!("{} mm", metres * 1e3))
}

/// `degrees`, written in degrees.
fn deg(degrees: f64) -> Formula {
    pe(&format!("{degrees} deg"))
}

use crate::world::{body_of, prism, seat, slides, with_product};
use crate::{SceneBody, TourStop, View};
use pncad::geom_core::Tol;

/// The count-5 name table's size, pinned: the fin family's table is
/// each fin's names under its `Member(k)` and nothing family-wide, so it
/// is five times one seated fin's 27. Moving it is the naming
/// vocabulary moving — see the assertion below.
const HEATSINK_NAMES_AT_5: usize = 135;
/// The base plate.
const BASE: [f64; 3] = [3.0, 1.0, 0.25];
/// The base fillet's radius.
const R: f64 = 0.03125;
/// A fin's footprint where it leaves the plate, and how far it stands
/// above the plate's top.
const FIN: [f64; 3] = [0.1875, 0.75, 0.75];
/// The first fin's centre on the plate, and the step to the next along
/// the plate's `x`.
const FIRST: [f64; 2] = [0.34375, 0.5];
const PITCH: f64 = 0.3125;
/// How far a sunk fin reaches into the plate.
const SINK: f64 = 0.0625;
/// The lean of a fin's walls from the pull, in degrees.
const DRAFT: f64 = 3.0;
/// The least lean the document asks of them, in degrees.
const LEAST_DRAFT: f64 = 2.0;

/// How a fin meets the base.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seat {
    /// [`SINK`] inside the base: a transversal union.
    Sunk,
    /// On the base top, every foot a flush contact the union glues.
    Flush,
}

pub struct Recipe {
    pub doc: Doc<ProfileProgram>,
    /// The placement whose copy is the fin family.
    group: RecipeNodeId,
    /// The one fin's `Draft`.
    draft: RecipeNodeId,
    /// The `Fillet` that rounds the plate's edges on the unioned part:
    /// the document's final body.
    pub solid: RecipeNodeId,
    /// The fin's least draft.
    drafted: RecipeNodeId,
    /// The part leaves its mould.
    releases: RecipeNodeId,
    /// The part is one solid.
    one_piece: RecipeNodeId,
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

/// `doc` at `n` fins: its one count, given another value.
fn at_count(doc: &Doc<ProfileProgram>, n: usize, tol: Tol) -> Doc<ProfileProgram> {
    let n = i64::try_from(n).expect("a count of fins");
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static("fins").into(),
        value: FreeValue::Count(n),
    };
    apply(doc, &edit, tol).expect("the fin count edits").doc
}

/// The scene's own document: fins sunk.
pub fn scene_doc(tol: Tol) -> Recipe {
    doc_with(tol, Seat::Sunk)
}

/// The document whose fins meet the base as `seat` says.
fn doc_with(tol: Tol, seat: Seat) -> Recipe {
    build_doc(tol, seat).unwrap_or_else(|err| panic!("the heat sink's document is refused: {err}"))
}

/// The face `extrude`'s sweep ends on, as `body` carries it.
fn top_of(ev: &Evaluation<f64>, body: RecipeNodeId, extrude: RecipeNodeId) -> StableName {
    let top = NamePat::of_kind(EntityKind::Face)
        .node(extrude)
        .seg(SegPat::tag(SegTag::Cap).side(CapEnd::End));
    let mut found = select(ev, body, &Selector::of(top)).expect("a pattern that can match here");
    assert_eq!(found.len(), 1, "an extrude has one top: {found:?}");
    found.remove(0)
}

/// Builds the heat sink at five fins. Where a stored selection is
/// needed — the fin's walls, the fillet's edges — it is taken
/// from an evaluation of the document so far: evaluate, select, store.
fn build_doc(tol: Tol, meets: Seat) -> Result<Recipe, Box<dyn Error>> {
    let empty = Doc::empty_derived("heatsink", tol);
    let mut rec = Recording::start(&empty, tol);
    rec.declare(
        VarName::from_static("fins"),
        VarDecl::Free(FreeVar::Count { value: 5 }),
    )?;

    let plate = LoopProgram::rectangle(BASE[0] / 2.0, BASE[1] / 2.0, BASE[0], BASE[1])?;
    let base = prism(&mut rec, [plate], mm(BASE[2]))?;

    let sink = match meets {
        Seat::Sunk => SINK,
        Seat::Flush => 0.0,
    };
    let foot = LoopProgram::rectangle(FIRST[0], FIRST[1], FIN[0], FIN[1])?;
    let drawn = prism(&mut rec, [foot], mm(FIN[2] + sink))?;
    // The fin is drawn on its own `xy`, and seated in the base's space.
    let up = slides([0.0, 0.0, BASE[2] - sink]);
    let seated = seat(&mut rec, drawn, base, up)?;

    // The draft: the walls that stand parallel to the way the fin is
    // pulled, which is the way its tip faces, each leaned about the line
    // it meets the plate's top face in.
    let ev = eval(rec.doc(), None, tol);
    let tip = top_of(&ev, seated.copy, drawn);
    let walls = select_where(
        &ev,
        seated.copy,
        &Selector::of(NamePat::of_kind(EntityKind::Face)),
        &[GeomPred::FaceLean {
            pull: tip.clone(),
            leans: LeanSet::of([Lean::Parallel]),
        }],
        &rec.doc().var_env::<f64>(),
        tol,
    )
    .expect("a box's walls are far from any lean");
    assert_eq!(walls.len(), 4, "the fin's walls: {walls:#?}");
    // GAP (work/selfref/a-face-read-as-a-plane-has-no-constructor.md):
    // "this face as a plane" is spelled as its whole operand tree.
    let deck = Operand::Pose(Box::new(PoseDef::Plane {
        face: Operand::select(base, vec![top_of(&ev, base, base)]),
    }));
    let pull = RoleRead::through(deck.clone(), PoseRole::Normal);
    let fin = rec.insert(Node::draft(
        seated.copy,
        walls.clone(),
        deck,
        pull.clone(),
        deg(DRAFT),
    ))?;
    let drafted = rec.insert(Node::least_draft(
        fin,
        Some(walls),
        pull.clone(),
        deg(LEAST_DRAFT),
    ))?;

    // One fin per value of `k = index(fins)`, fin `k` slid
    // `scalar(k)·PITCH` along the base's x.
    let fins = rec.doc().parse_formula("fins")?;
    // GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
    // a first index has to name a type for the index it does not come after.
    let k = rec.declare(VarName::from_static("k"), index_def(fins, None::<&VarId>))?;
    let group = rec.insert(linear_pattern(
        &k,
        BodyRead::plain(Operand::Node(fin)),
        seated.space,
        &[(RowDirection::Axis(TargetAxis::X), mm(PITCH))],
        None,
    )?)?;
    // GAP (work/demos/the-tours-pattern-scenes-write-their-yields-by-hand.md):
    // the yield and the splice are written by hand until the pattern
    // writers write the binder whole.
    // The fins are the binder's yield: what every reader outside
    // `{k in 0..fins: …}` reads whole.
    rec.apply(yields_edit(k, &rec.doc().outputs(group)))?;
    let union = rec.insert(Node::Union {
        members: Bodies::Spelled(vec![Spell::One(base.into()), Spell::all(group)]),
    })?;
    // The plate's twelve edges on the unioned part: the union's edges
    // that came through from the plate's read.
    let edges = select(
        &eval(rec.doc(), None, tol),
        union,
        &Selector::of(
            NamePat::of_kind(EntityKind::Edge)
                .seg(SegPat::tag(SegTag::From).of([NamePat::any().node(base)])),
        ),
    )
    .expect("a pattern that can match here");
    assert_eq!(edges.len(), 12, "the plate's edges: {edges:#?}");
    let solid = rec.insert(Node::fillet(union, mm(R), edges))?;
    let releases = rec.insert(Node::releases(solid, pull))?;
    let pieces = rec.measure(&[MeasurePrimitive::Solids {
        of: Operand::Node(solid),
    }])?;
    let one_piece = rec.insert(Node::Assertion(Claim::Value {
        value: Formula::var(pieces.outputs[0], Dimension::Count),
        relation: AssertionRelation::Equal,
        bound: pe("1"),
    }))?;
    Ok(Recipe {
        doc: rec.finish()?.doc,
        draft: fin,
        group,
        solid,
        drafted,
        releases,
        one_piece,
    })
}

/// What this evaluation answers the claim at `claim`.
fn verdict(ev: &Evaluation<f64>, claim: RecipeNodeId) -> &AssertionVerdict<f64> {
    match &ev.value(claim).expect("the assertion evaluated").payload {
        ValuePayload::Assertion(verdict) => verdict,
        other => panic!("an assertion's verdict, got {other:?}"),
    }
}

/// Whether the fin's walls have their least draft.
fn draft_verdict(r: &Recipe, ev: &Evaluation<f64>) -> DraftVerdict {
    match verdict(ev, r.drafted) {
        AssertionVerdict::LeastDraft(verdict) => (**verdict).clone(),
        other => panic!("a least draft's verdict, got {other:?}"),
    }
}

/// Whether the part releases.
fn release_verdict(r: &Recipe, ev: &Evaluation<f64>) -> ReleaseVerdict {
    match verdict(ev, r.releases) {
        AssertionVerdict::Releases(verdict) => (**verdict).clone(),
        other => panic!("a release's verdict, got {other:?}"),
    }
}

/// The part is one solid at this evaluation.
fn is_one_solid(r: &Recipe, ev: &Evaluation<f64>) {
    let pieces = verdict(ev, r.one_piece);
    assert!(
        matches!(pieces, AssertionVerdict::Holds { measured, .. } if *measured == 1.0),
        "the part is one solid, got {pieces:?}"
    );
}

/// All three claims hold at this evaluation.
fn claims_hold(r: &Recipe, ev: &Evaluation<f64>) {
    assert_eq!(draft_verdict(r, ev), DraftVerdict::Drafted);
    assert_eq!(release_verdict(r, ev), ReleaseVerdict::Releases);
    is_one_solid(r, ev);
}

/// The draft edited twice. The part builds each time, one solid, and one
/// claim is violated, each time another: at half the least draft it
/// releases, and its walls are short; leaned the other way, its walls are
/// not short, and it does not release.
fn other_drafts(r: &Recipe, ev: &Evaluation<f64>, tol: Tol) {
    let drafted_by = |degrees: f64| {
        let edit = DocEdit::SetParam {
            node: r.draft,
            slot: SlotId::DraftAngle,
            value: deg(degrees).into(),
            fresh: Vec::new(),
        };
        let doc = apply(&r.doc, &edit, tol).expect("the draft edits").doc;
        let ev = eval(&doc, Some(ev), tol);
        is_one_solid(r, &ev);
        (draft_verdict(r, &ev), release_verdict(r, &ev), ev)
    };

    let slight = LEAST_DRAFT / 2.0;
    let (DraftVerdict::Short(short), ReleaseVerdict::Releases, _) = drafted_by(slight) else {
        panic!("fins drafted by {slight} deg are short of {LEAST_DRAFT}, and release")
    };
    let lean = short.lean.to_degrees();
    assert!(
        (lean - slight).abs() < 1e-10,
        "a wall drafted by {slight} deg is found to lean by {lean}"
    );

    let (DraftVerdict::Drafted, ReleaseVerdict::Undercut(under), ev) = drafted_by(-DRAFT) else {
        panic!("fins that widen upward have their draft, and hold the part in its mould")
    };
    // The line leaves by the plate's top and enters a wall of a fin. The
    // wall leans out from the fin's foot on the plate, so a line that
    // stands so far out from the foot meets it where the lean has come
    // that far.
    let SiteName::Named(wall) = &under.enters.cited else {
        panic!("the face that the line enters has a name: {under:?}")
    };
    let wall = face_frame(&ev, r.solid, wall).expect("a fin's wall is a plane");
    let lean = wall.axis.z.abs().asin();
    assert!(
        (lean - DRAFT.to_radians()).abs() < 1e-12,
        "only a fin's walls lean so, and the line enters one: {under:?}"
    );
    let [x, y, z] = under.from;
    let fin = ((x - FIRST[0]) / PITCH).round();
    let [along, across] = [x - FIRST[0] - fin * PITCH, y - FIRST[1]].map(f64::abs);
    let out = (along - FIN[0] / 2.0).max(across - FIN[1] / 2.0);
    assert!(
        (z - BASE[2]).abs() < 1e-12
            && out > 0.0
            && (out - under.gap * DRAFT.to_radians().tan()).abs() < 1e-12,
        "the line leaves the plate's top {out} out from a fin's foot: {under:?}"
    );
    println!(
        "   draft edited {DRAFT} -> {slight} deg: the part builds and releases, and a wall leans \
         {lean:.3} deg where at least {LEAST_DRAFT} is claimed; -> -{DRAFT} deg: the walls lean \
         enough, and the part does NOT release (a line along the pull leaves the plate and \
         enters a fin {:.4} above)",
        under.gap
    );
}

/// The document's OWN final body, read back, gated on the exact
/// volume: the rounded plate's closed form plus `n` fins.
pub fn solidify<S: Scalar>(r: &Recipe, ev: &Evaluation<S>, n: usize, tol: Tol) -> AtRestBody<S> {
    let body = body_of(ev, r.solid, tol);
    let want = volume(n);
    let got = crate::booleans::volume(&body);
    assert!(
        (got - want).abs() <= 1e-9,
        "the {n}-fin solid measures {got}, and the rounded base + {n} fins is {want}"
    );
    body
}

/// The rounded plate's closed form plus `n` fins.
fn volume(n: usize) -> f64 {
    crate::oracles::rounded_box_volume(BASE, R) + n as f64 * fin_gain()
}

/// What one fin adds: its section `s` above the plate's top is its
/// footprint less `s·tan` [`DRAFT`] at each side, `(w − 2ts)(d − 2ts)`,
/// integrated over its height. The part of a sunk fin below the top is
/// inside the plate, so a sunk fin and a flush one add the same.
fn fin_gain() -> f64 {
    let ([w, d, h], t) = (FIN, DRAFT.to_radians().tan());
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
pub(crate) fn probe_solids(tol: Tol) -> Vec<AtRestBody<Probe>> {
    let r = scene_doc(tol);
    let cancel = CancelToken::new();
    let opts = EvalOptions::default();
    let ev5 = evaluate::<Probe>(&r.doc, None, &cancel, &opts, tol).expect("nothing stops the run");
    let mut out = vec![solidify(&r, &ev5, 5, tol)];
    let mut doc = r.doc.clone();
    let mut prior = ev5;
    for n in [7usize, 9] {
        doc = at_count(&doc, n, tol);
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
    with_product(&r.doc, r.solid, tol)
}

/// The flush document at five fins, and edited to seven.
fn flush_fins(tol: Tol) {
    let flush = doc_with(tol, Seat::Flush);
    let ev5 = eval(&flush.doc, None, tol);
    solidify(&flush, &ev5, 5, tol);
    claims_hold(&flush, &ev5);
    println!(
        "   flush fins, 5 Rest contacts: the union glues them and builds, volume {} (gated 1e-9)",
        volume(5)
    );

    let doc7 = at_count(&flush.doc, 7, tol);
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
        doc = at_count(&doc, n, tol);
        let ev = eval(&doc, Some(&evs[prior_idx].1), tol);
        let caption = format!(
            "count edit -> {n}: recomputed {} node(s), reused {} (downstream-only recompute)",
            ev.recomputed, ev.reused
        );
        // The assertion on the count of solids reads the same number
        // again, so it is reused too.
        assert_eq!(
            ev.recomputed, 5,
            "a count edit re-runs exactly the fin group, the union, the fillet, whether it \
             releases and the count of its solids"
        );
        assert_eq!(
            ev.reused,
            doc.ids().len() - 5,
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
    other_drafts(&r, &evs[0].1, tol);
    flush_fins(tol);

    let recipe_ops = "ONE recipe doc: Profile -> Extrude (base), Profile -> Extrude (fin) -> \
         Place on the base -> Draft (the walls parallel to the pull, about the base's top) -> \
         Place over k = index(fins) (a row) -> Union -> Fillet (the base's edges); \
         Node::least_draft (the fin's walls), Node::releases (the part), Measure + Assertion \
         (the part one solid); then DocEdit::SetVarValue";
    let colors = [[0.45, 0.62, 0.62], [0.38, 0.58, 0.68], [0.32, 0.54, 0.74]];
    evs.into_iter()
        .zip(colors)
        .map(|((n, ev, recompute_story), color)| {
            let body = solidify(&r, &ev, n, tol);
            claims_hold(&r, &ev);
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
                story: "parametric heat-sink strip from ONE recipe document — the fin \
                        count is one parameter; this render is one evaluation",
                ops: recipe_ops,
                delta: 1e-2,
                note: Some(format!(
                    "{recompute_story}; the one fin drafted {DRAFT} deg before the row, its \
                     four walls claimed to lean at least {LEAST_DRAFT} deg, and the part \
                     claimed to release along the pull and to be one solid; fins sunk {SINK} \
                     into a base rounded at r = {R} after the union (volume {} = the \
                     rounded plate's closed form + {n} fins, gated 1e-9)",
                    volume(n)
                )),
                view: View {
                    elev: 24.0,
                    azim: -62.0,
                    up: 'z',
                },
                bodies: vec![
                    SceneBody::finished(name, color, body)
                        .named(&ev, r.solid)
                        .of_node(&ev, r.solid, tol),
                ],
            }
        })
        .collect()
}
