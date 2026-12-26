//! **The soap dish** — a draining tray whose slots are repeated inside
//! one profile and whose pegs are a grid of bodies (D10
//! `[repetition]`).
//!
//! The tray is a plate with a row of drain slots cut through it, and
//! round pegs standing on the ribs between the slots hold the soap out
//! of the water. The two repetitions are written where a person reaches
//! for each:
//!
//! - **the slots are holes in a sketch**, so they are one loop of the
//!   plate's profile, repeated by [`LoopProgram::Each`] over
//!   `k = index(slots)`: one profile, one extrude, no boolean;
//! - **the pegs are bodies standing on the plate**, so they are one peg
//!   copied by [`pncad::pattern::grid`] over `rib = index(slots + 1)`
//!   and `row = index(rows)`, unioned with the plate.
//!
//! `slots` and `rows` are document parameters, and `pitch`, the distance
//! from slot to slot, is defined by `slots`. A plate with `slots` slots has
//! `slots + 1` ribs, and the document says so, so an edit to `slots`
//! moves the slots, adds the ribs' pegs and keeps every peg on the
//! middle of its rib. The scene edits `slots`, then `rows`, and holds
//! the volume, the face count and the genus at each to their closed
//! forms in the two counts ([`Closed`]).
//!
//! The scene also tries one slot and one row, and more slots than the
//! plate has room for ([`counts_at_their_limits`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use std::error::Error;

use pncad::document::{
    Bodies, CancelToken, Doc, DocEdit, EditError, EvalOptions, Evaluation, Formula, FreeValue,
    FreeVar, LoopProgram, Node, NodeErrorKind, Operand, ParseError, ProfileProgram, ProgramTarget,
    RecipeNodeId, Recording, Spell, TargetAxis, VarDecl, VarId, VarName, apply, evaluate,
    parse_formula, straight,
};
use pncad::geom_core::Tol;
use pncad::pattern::{IndexRead, RowDirection, grid, index_def, yields_edit};
use pncad::profile::ArcSweep;
use pncad::quantity::{MM, WrittenLength};
use pncad::topo::Body;
use pncad::topo::readback::euler_counts;
use pncad::trace::Chain;

use crate::{SceneBody, TourStop, View};

/// The tray's lengths, in millimetres, each a document parameter under
/// its name.
const LENGTH: f64 = 110.0;
const WIDTH: f64 = 75.0;
const THICKNESS: f64 = 4.0;
/// The slots' width, and the rim of plate left past each end of one.
const SLOT: f64 = 5.0;
const RIM: f64 = 8.0;
/// The pegs' diameter and height.
const PEG: f64 = 5.0;
const PEG_HEIGHT: f64 = 6.0;

/// The document's named lengths, in millimetres.
const LENGTHS: [(&str, f64); 7] = [
    ("length", LENGTH),
    ("width", WIDTH),
    ("thickness", THICKNESS),
    ("slot", SLOT),
    ("rim", RIM),
    ("peg", PEG),
    ("peg_height", PEG_HEIGHT),
];

/// The two counts, `(slots, rows)`, at the first build and after each
/// edit: one edit to `slots`, then one to `rows`.
const COUNTS: [(i64, i64); 3] = [(4, 2), (6, 2), (6, 3)];

/// Enough slots that neighbours run into each other: `pitch` is under
/// the width of one.
const MERGED: i64 = 22;

/// The recipe, and its dish: the plate and its pegs, one body.
struct Recipe {
    doc: Doc<ProfileProgram>,
    dish: RecipeNodeId,
}

/// `text` read over the document's named variables, as a person types it.
fn formula(doc: &Doc<ProfileProgram>, text: &str) -> Result<Formula, ParseError> {
    parse_formula(text, &doc.var_scope())
}

/// The slot over index `k`: straight sides `slot` apart about the line
/// `x = pitch·(k + 1)`, a tangent half-circle at each end.
fn slot(doc: &Doc<ProfileProgram>) -> Result<LoopProgram<Formula>, ParseError> {
    let left = formula(doc, "pitch * scalar(k + 1) - slot / 2")?;
    let middle = formula(doc, "pitch * scalar(k + 1)")?;
    let right = formula(doc, "pitch * scalar(k + 1) + slot / 2")?;
    let low = formula(doc, "rim + slot / 2")?;
    let high = formula(doc, "width - rim - slot / 2")?;
    Ok(Chain::at(right.clone(), low.clone())
        .line_to(ProgramTarget::Point([right, high.clone()]))
        .tangent()
        .arc_about(
            [middle.clone(), high.clone()],
            ArcSweep::Ccw,
            ProgramTarget::Point([left.clone(), high]),
        )
        .tangent()
        .line_to(ProgramTarget::Point([left, low.clone()]))
        .tangent()
        .arc_about([middle, low], ArcSweep::Ccw, ProgramTarget::StartArriving)
        .into_loop())
}

/// The dish at `slots` slots and `rows` rows of pegs.
fn document(slots: i64, rows: i64, tol: Tol) -> Result<Recipe, Box<dyn Error>> {
    let empty = Doc::empty_derived("soapdish", tol);
    let mut dish = Recording::start(&empty, tol);
    let name = VarName::from_static;

    for (length, mm) in LENGTHS {
        let written = FreeVar::written_length(WrittenLength::in_unit(mm, MM));
        dish.declare(name(length), VarDecl::Free(written))?;
    }
    for (count, value) in [("slots", slots), ("rows", rows)] {
        dish.declare(name(count), VarDecl::Free(FreeVar::Count { value }))?;
    }
    // `slots` slots leave `slots + 1` ribs, each one pitch of the length.
    let pitch = formula(dish.doc(), "length / scalar(slots + 1)")?;
    dish.declare(name("pitch"), VarDecl::defined(pitch))?;

    // The plate, its top on the sketch's plane: one outline, and one
    // slot for each `k`.
    let count = formula(dish.doc(), "slots")?;
    let k = dish.declare(name("k"), index_def(count, None::<&VarId>))?;
    let outline = LoopProgram::Rectangle {
        centre: [
            formula(dish.doc(), "length / 2")?,
            formula(dish.doc(), "width / 2")?,
        ],
        width: formula(dish.doc(), "length")?,
        height: formula(dish.doc(), "width")?,
    };
    let slots = LoopProgram::Each {
        index: k.count_read(),
        body: Box::new(slot(dish.doc())?),
    };
    let down = formula(dish.doc(), "-thickness")?;
    let plate = prism(&mut dish, vec![outline, slots], down)?;

    // One peg, standing on the plate's top in the middle of the first
    // rib's first row, and its grid over the ribs and the rows.
    let foot = LoopProgram::Circle {
        centre: [
            formula(dish.doc(), "pitch / 2")?,
            formula(dish.doc(), "width / scalar(rows) / 2")?,
        ],
        radius: formula(dish.doc(), "peg / 2")?,
    };
    let up = formula(dish.doc(), "peg_height")?;
    let peg = prism(&mut dish, vec![foot], up)?;
    let ribs = formula(dish.doc(), "slots + 1")?;
    let rib = dish.declare(name("rib"), index_def(ribs, None::<&VarId>))?;
    let rows = formula(dish.doc(), "rows")?;
    let row = dish.declare(name("row"), index_def(rows, Some(&rib)))?;
    let rib_pitch = formula(dish.doc(), "pitch")?;
    let row_pitch = formula(dish.doc(), "width / scalar(rows)")?;
    let on_plate = dish.doc().node_space(plate).ok_or("the plate's space")?;
    let pegs = dish.insert(grid(
        (&rib, (RowDirection::Axis(TargetAxis::X), rib_pitch)),
        (&row, (RowDirection::Axis(TargetAxis::Y), row_pitch)),
        peg.into(),
        Operand::Var(on_plate),
        None,
    )?)?;
    // GAP (work/demos/the-tours-pattern-scenes-write-their-yields-by-hand.md):
    // the grid's yield and its splice are written by hand.
    let yields = dish.doc().outputs(pegs);
    dish.apply(yields_edit(rib, &yields))?;

    let whole = dish.insert(Node::Union {
        members: Bodies::Spelled(vec![Spell::One(plate.into()), Spell::all(pegs)]),
    })?;
    Ok(Recipe {
        doc: dish.finish()?.doc,
        dish: whole,
    })
}

/// `loops` drawn on their own `xy` and extruded by the signed
/// `distance` along `z`.
fn prism(
    rec: &mut Recording<'_, ProfileProgram>,
    loops: Vec<LoopProgram<Formula>>,
    distance: Formula,
) -> Result<RecipeNodeId, EditError> {
    let profile = rec.insert(Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    }))?;
    rec.insert(Node::Extrude {
        profile: profile.into(),
        distance,
        slide: straight(),
    })
}

/// `doc` with the count `name` set to `n`: one edit.
fn with_count(
    doc: &Doc<ProfileProgram>,
    name: &'static str,
    n: i64,
    tol: Tol,
) -> Doc<ProfileProgram> {
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static(name).into(),
        value: FreeValue::Count(n),
    };
    apply(doc, &edit, tol).expect("the count edits").doc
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

/// The dish as built: the union's one body.
fn dish(r: &Recipe, ev: &Evaluation<f64>, tol: Tol) -> Body<f64> {
    let value = ev
        .value(r.dish)
        .unwrap_or_else(|| panic!("the dish builds: {:?}", ev.stand(r.dish).err()));
    match value.payload.one_body() {
        Some(Some(body)) => Body::clone(&crate::world::in_its_space(body, tol)),
        _ => panic!("the dish is one body, got {:?}", value.payload),
    }
}

/// **What a dish of `slots` slots and `rows` rows of pegs is**, from the
/// dimensions alone.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Closed {
    /// The plate less its slots, and the pegs standing on it, in m³.
    volume: f64,
    /// The plate's six faces; four walls to a slot; and to a peg its
    /// top and its wall's two halves (a `Circle` loop is two arcs).
    faces: i64,
    /// Each slot is one hole through the dish.
    genus: i64,
}

impl Closed {
    #[allow(clippy::cast_precision_loss)]
    fn of(slots: i64, rows: i64) -> Self {
        let round = |d: f64| PI * d * d / 4.0;
        let straight = WIDTH - 2.0 * RIM - SLOT;
        let cut = SLOT * straight + round(SLOT);
        let pegs = (slots + 1) * rows;
        let mm3 = THICKNESS * (LENGTH * WIDTH - slots as f64 * cut)
            + pegs as f64 * PEG_HEIGHT * round(PEG);
        Self {
            volume: mm3 * 1e-9,
            faces: 6 + 4 * slots + 3 * pegs,
            genus: slots,
        }
    }

    /// Holds `body` to these numbers, and to tier 3.
    ///
    /// # Panics
    ///
    /// If `body` is anything else.
    fn holds(&self, what: &str, body: &Body<f64>, tol: Tol) {
        let volume = pncad::topo::mass_properties(
            &crate::booleans::at_rest(body, tol),
            tol,
            crate::printed(),
        )
        .expect("the dish has a volume")
        .enclosure
        .volume;
        assert!(
            (volume - self.volume).abs() <= 1e-9 * self.volume,
            "{what}: V = {volume}, closed form {}",
            self.volume
        );
        let counts = euler_counts(body);
        let genus = counts.h().expect("the census balances");
        assert_eq!(
            (counts.f, genus),
            (self.faces, self.genus),
            "{what}: (faces, genus)"
        );
        pncad::topo::validate_geometric(body, tol)
            .unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
    }
}

/// This scene's recipe at its first counts, as a document the GUI can
/// open, the dish placed in the world.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let (slots, rows) = COUNTS[0];
    let r = document(slots, rows, tol).expect("the dish is written");
    let placed = crate::world::place_in_world(&r.doc, r.dish, tol);
    crate::world::set_product(&placed.doc, &[Operand::Node(placed.placement)], tol)
}

/// **The counts a person tries next**: one slot and one row, which is a
/// dish like any other, and so many slots that they run together, which
/// the plate's profile refuses, naming the two slots by their members.
fn counts_at_their_limits(r: &Recipe, tol: Tol) {
    let at = |slots, rows| {
        let doc = with_count(&with_count(&r.doc, "slots", slots, tol), "rows", rows, tol);
        let ev = eval(&doc, None, tol);
        (Recipe { doc, ..*r }, ev)
    };
    let (one, ev) = at(1, 1);
    Closed::of(1, 1).holds("one slot, one row", &dish(&one, &ev, tol), tol);

    let (merged, ev) = at(MERGED, 1);
    let error = ev
        .node_error(merged.dish)
        .expect("slots that overlap build no dish");
    assert!(
        matches!(error.kind, NodeErrorKind::RepeatedProfile { .. }),
        "the refusal is the repeated slots' own: {:?}",
        error.kind
    );
    println!(
        "   one slot and one row build at their closed form; {MERGED} slots do not: {}",
        error.spoken(&merged.doc, &ev)
    );
}

/// The stops: the dish as first built, and after both edits.
pub fn stops(tol: Tol) -> Vec<TourStop> {
    let (slots, rows) = COUNTS[0];
    let mut r = document(slots, rows, tol).expect("the dish is written");
    let mut ev = eval(&r.doc, None, tol);
    Closed::of(slots, rows).holds("the dish as built", &dish(&r, &ev, tol), tol);
    let mut stops = vec![stop(COUNTS[0], &r, &ev, "cold evaluation".to_owned(), tol)];

    let mut story = Vec::new();
    for (name, (slots, rows)) in [("slots", COUNTS[1]), ("rows", COUNTS[2])] {
        let n = if name == "slots" { slots } else { rows };
        r.doc = with_count(&r.doc, name, n, tol);
        ev = eval(&r.doc, Some(&ev), tol);
        // The plate reads `slots` and no `rows`: its profile and its
        // extrude are what the second edit reuses.
        let kept = if name == "slots" { 0 } else { 2 };
        assert_eq!(ev.reused, kept, "what the edit {name} -> {n} reuses");
        let what = format!("{name} -> {n}");
        Closed::of(slots, rows).holds(&what, &dish(&r, &ev, tol), tol);
        story.push(format!(
            "{what} in one edit: recomputed {} node(s), reused {}",
            ev.recomputed, ev.reused
        ));
    }
    counts_at_their_limits(&r, tol);
    stops.push(stop(COUNTS[2], &r, &ev, story.join("; "), tol));
    stops
}

fn stop(
    counts: (i64, i64),
    r: &Recipe,
    ev: &Evaluation<f64>,
    recomputed: String,
    tol: Tol,
) -> TourStop {
    let (slots, rows) = counts;
    let closed = Closed::of(slots, rows);
    let name: &'static str = match counts {
        (4, 2) => "soapdish4x2",
        _ => "soapdish6x3",
    };
    TourStop {
        name,
        caption: format!("soap dish ({slots} slots, {rows} rows of pegs)"),
        // One panel: the dish after the edits.
        montage: counts == COUNTS[2],
        story: "a draining soap dish from ONE recipe document: the slots are one loop repeated \
                inside the plate's profile, the pegs one body laid out as a grid on the ribs \
                between them, and the same `slots` parameter counts both",
        ops: "Profile(rectangle, each k in 0..slots { slot }) -> Extrude; Profile(circle) -> \
              Extrude -> pattern::grid(rib in 0..slots + 1, row in 0..rows) -> Union; then \
              DocEdit::SetVarValue on `slots`, and on `rows`",
        delta: 5e-5,
        note: Some(format!(
            "{recomputed}. V = {:.4} cm^3, {} faces and genus {}, each the closed form in the two \
             counts",
            closed.volume * 1e6,
            closed.faces,
            closed.genus
        )),
        view: View {
            elev: 38.0,
            azim: -58.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::plain(name, [0.45, 0.68, 0.62], dish(r, ev, tol))
                .named(ev, r.dish)
                .of_node(ev, r.dish, tol),
        ],
    }
}
