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
//!   seated on the first rib and copied by [`pncad::pattern::grid`] over
//!   `rib = index(slots + 1)` and `row = index(rows)`, unioned with the
//!   plate.
//!
//! `slots` and `rows` are document parameters. The plate keeps its
//! length, and `pitch`, the distance from slot to slot, is defined so
//! that the `slots + 1` ribs are equally wide, the two at the ends
//! among them. So one edit to `slots` moves the slots, adds the new
//! ribs' pegs and keeps every peg on the middle of its rib. The scene
//! edits `slots`, then `rows`, and holds the dish at each to what the
//! two counts and the dimensions say it is ([`Closed`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use std::collections::BTreeMap;
use std::error::Error;

use pncad::document::{
    Bodies, CancelToken, Coord, Dimension, Doc, DocEdit, EditError, EvalOptions, Evaluation,
    Formula, FreeValue, FreeVar, LoopProgram, Node, Operand, ParseError, Placed, ProfileProgram,
    ProgramTarget, RecipeNodeId, Recording, Spell, TargetAxis, VarDecl, VarId, VarName, apply,
    evaluate, parse_formula, straight,
};
use pncad::geom_core::Tol;
use pncad::pattern::{IndexRead, RowDirection, grid, index_def, yields_edit};
use pncad::profile::ArcSweep;
use pncad::quantity::{MM, WrittenLength};
use pncad::topo::AtRestBody;
use pncad::topo::readback::euler_counts;
use pncad::trace::Chain;

use crate::{SceneBody, TourStop, View};

/// The tray's lengths, in millimetres, each a document parameter.
const LENGTH: f64 = 110.0;
const WIDTH: f64 = 75.0;
const THICKNESS: f64 = 4.0;
/// The slots' width, and the rim of plate left past each end of one.
const SLOT_WIDTH: f64 = 5.0;
const RIM: f64 = 8.0;
/// The pegs' diameter and height.
const PEG_DIAMETER: f64 = 5.0;
const PEG_HEIGHT: f64 = 6.0;

/// The document's named lengths, in millimetres.
const LENGTHS: [(&str, f64); 7] = [
    ("length", LENGTH),
    ("width", WIDTH),
    ("thickness", THICKNESS),
    ("slot_width", SLOT_WIDTH),
    ("rim", RIM),
    ("peg_diameter", PEG_DIAMETER),
    ("peg_height", PEG_HEIGHT),
];

/// The two counts as first built: `slots`, and `rows` of pegs.
const SLOTS: i64 = 4;
const ROWS: i64 = 2;

/// The recipe, and the node that is the whole dish.
pub struct Recipe {
    pub doc: Doc<ProfileProgram>,
    pub dish: RecipeNodeId,
}

/// The dish at `slot_count` slots and `row_count` rows of pegs.
///
/// # Errors
///
/// What the document's doors refuse.
pub fn document(slot_count: i64, row_count: i64, tol: Tol) -> Result<Recipe, Box<dyn Error>> {
    let empty = Doc::empty_derived("soapdish", tol);
    let mut rec = Recording::start(&empty, tol);
    let name = VarName::from_static;

    // The dimensions and the two counts.
    for (length, mm) in LENGTHS {
        let written = FreeVar::written_length(WrittenLength::in_unit(mm, MM));
        rec.declare(name(length), VarDecl::Free(written))?;
    }
    for (count, value) in [("slots", slot_count), ("rows", row_count)] {
        rec.declare(name(count), VarDecl::Free(FreeVar::Count { value }))?;
    }

    // What follows from them: `slots + 1` ribs with a slot between each
    // two fill the length, and an index for each repetition.
    // GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
    // a formula is parsed against a scope taken out of the document by
    // hand, and a binder's first index has to name a type for the index
    // it does not come after (`None::<&VarId>`).
    let given = rec.doc().var_scope();
    let pitch = parse_formula("(length + slot_width) / scalar(slots + 1)", &given)?;
    rec.declare(name("pitch"), VarDecl::defined(pitch))?;
    let slots = parse_formula("slots", &given)?;
    let k = rec.declare(name("k"), index_def(slots, None::<&VarId>))?;
    let ribs = parse_formula("slots + 1", &given)?;
    let rib = rec.declare(name("rib"), index_def(ribs, None::<&VarId>))?;
    let rows = parse_formula("rows", &given)?;
    let row = rec.declare(name("row"), index_def(rows, Some(&rib)))?;
    let scope = rec.doc().var_scope();
    let formula = |text: &str| parse_formula(text, &scope);

    // The plate, its top on the sketch's plane: one outline, and one
    // slot for each `k`.
    let outline = LoopProgram::Rectangle {
        centre: [formula("length / 2")?, formula("width / 2")?].into(),
        width: formula("length")?,
        height: formula("width")?,
    };
    let each_slot = LoopProgram::Each {
        index: k.count_read(),
        body: Box::new(slot(&scope)?),
    };
    let plate = prism(&mut rec, vec![outline, each_slot], formula("-thickness")?)?;

    // One peg about its own origin, seated on the plate's top in the
    // middle of the first rib's first row.
    let foot = LoopProgram::Circle {
        centre: [
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
        ]
        .into(),
        radius: formula("peg_diameter / 2")?,
    };
    let peg = prism(&mut rec, vec![foot], formula("peg_height")?)?;
    let on_plate = Operand::Var(rec.doc().node_space(plate).ok_or("the plate's space")?);
    let seat = Placed::unmated(vec![
        (
            Coord::slide(TargetAxis::X),
            formula("(pitch - slot_width) / 2")?,
        ),
        (
            Coord::slide(TargetAxis::Y),
            formula("width / scalar(rows) / 2")?,
        ),
    ]);
    let seated = rec.insert(Node::place(peg, on_plate.clone(), seat.bundle()))?;

    // That peg for each rib and each row.
    let along = RowDirection::Axis(TargetAxis::X);
    let across = RowDirection::Axis(TargetAxis::Y);
    let pegs = rec.insert(grid(
        (&rib, (along, formula("pitch")?)),
        (&row, (across, formula("width / scalar(rows)")?)),
        seated.into(),
        on_plate,
        None,
    )?)?;
    // GAP (work/demos/the-tours-pattern-scenes-write-their-yields-by-hand.md):
    // the grid's yield and its splice are written by hand.
    let yields = rec.doc().outputs(pegs);
    rec.apply(yields_edit(rib, &yields))?;

    let dish = rec.insert(Node::Union {
        members: Bodies::Spelled(vec![Spell::One(plate.into()), Spell::all(pegs)]),
    })?;
    Ok(Recipe {
        doc: rec.finish()?.doc,
        dish,
    })
}

/// The slot over index `k`: straight sides `slot_width` apart, a rib
/// before it, and a tangent half-circle at each end.
fn slot(scope: &BTreeMap<VarName, Dimension>) -> Result<LoopProgram<Formula>, ParseError> {
    let formula = |text: &str| parse_formula(text, scope);
    let left = formula("pitch * scalar(k + 1) - slot_width")?;
    let middle = formula("pitch * scalar(k + 1) - slot_width / 2")?;
    let right = formula("pitch * scalar(k + 1)")?;
    let low = formula("rim + slot_width / 2")?;
    let high = formula("width - rim - slot_width / 2")?;
    Ok(Chain::start(right.clone(), low.clone())
        .line_to(ProgramTarget::Point([right, high.clone()].into()))
        .tangent()
        .arc_about(
            [middle.clone(), high.clone()],
            ArcSweep::Ccw,
            ProgramTarget::Point([left.clone(), high].into()),
        )
        .tangent()
        .line_to(ProgramTarget::Point([left, low.clone()].into()))
        .tangent()
        .arc_about([middle, low], ArcSweep::Ccw, ProgramTarget::StartArriving)
        .into_loop())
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

/// `recipe` with the count `name` set to `value`: one edit.
///
/// # Errors
///
/// The edit door's refusal.
pub fn with_count(
    recipe: &Recipe,
    name: &'static str,
    value: i64,
    tol: Tol,
) -> Result<Recipe, EditError> {
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static(name).into(),
        value: FreeValue::Count(value),
    };
    let doc = apply(&recipe.doc, &edit, tol)?.doc;
    Ok(Recipe { doc, ..*recipe })
}

/// `recipe` evaluated, reusing what `prior` holds.
///
/// # Errors
///
/// Where the run is stopped, which nothing here does.
pub fn eval(
    recipe: &Recipe,
    prior: Option<&Evaluation<f64>>,
    tol: Tol,
) -> Result<Evaluation<f64>, Box<dyn Error>> {
    evaluate::<f64>(
        &recipe.doc,
        prior.map(|ev| ev as _),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .map_err(|_| "the run was stopped".into())
}

/// The dish as built: the union's one body, finished as the evaluation
/// left it.
///
/// # Errors
///
/// The refusal of the node that did not build.
pub fn dish_of(
    recipe: &Recipe,
    ev: &Evaluation<f64>,
    tol: Tol,
) -> Result<AtRestBody<f64>, Box<dyn Error>> {
    if let Some(error) = ev.node_error(recipe.dish) {
        return Err(error.spoken(&recipe.doc, ev).to_string().into());
    }
    let value = ev.value(recipe.dish).ok_or("the dish has no value")?;
    let body = value.payload.one_body().flatten().ok_or("no one body")?;
    Ok(crate::world::in_its_space(body, tol).at_f64().clone())
}

/// **What a dish of `slots` slots and `rows` rows of pegs is**, from the
/// dimensions alone.
pub struct Closed {
    /// The plate less its slots, and the pegs standing on it, in m³.
    volume: f64,
    /// The plate's six faces; four walls to a slot; and to a peg its
    /// top and its wall's two halves (a `Circle` loop is two arcs).
    faces: i64,
    /// Each slot is one hole through the dish.
    genus: i64,
    /// Where every vertex stands, in mm: the plate's corners, the four
    /// ends of each slot's straight sides on the top and the underside,
    /// and the two ends of each peg's half-circles at its foot and top.
    vertices: Vec<[f64; 3]>,
}

impl Closed {
    #[allow(clippy::cast_precision_loss)]
    pub fn of(slots: i64, rows: i64) -> Self {
        let round = |d: f64| PI * d * d / 4.0;
        let straight = WIDTH - 2.0 * RIM - SLOT_WIDTH;
        let cut = SLOT_WIDTH * straight + round(SLOT_WIDTH);
        let ribs = slots + 1;
        let pegs = ribs * rows;
        let mm3 = THICKNESS * (LENGTH * WIDTH - slots as f64 * cut)
            + pegs as f64 * PEG_HEIGHT * round(PEG_DIAMETER);

        // The ribs share out what the slots leave of the length.
        let rib_width = (LENGTH - slots as f64 * SLOT_WIDTH) / ribs as f64;
        let rib_start = |i: i64| i as f64 * (rib_width + SLOT_WIDTH);
        let mut vertices = Vec::new();
        let mut upright = |x: f64, y: f64, z: [f64; 2]| {
            vertices.extend(z.map(|z| [x, y, z]));
        };
        for x in [0.0, LENGTH] {
            for y in [0.0, WIDTH] {
                upright(x, y, [-THICKNESS, 0.0]);
            }
        }
        for slot in 0..slots {
            let left = rib_start(slot) + rib_width;
            for x in [left, left + SLOT_WIDTH] {
                for y in [(WIDTH - straight) / 2.0, (WIDTH + straight) / 2.0] {
                    upright(x, y, [-THICKNESS, 0.0]);
                }
            }
        }
        for rib in 0..ribs {
            let axis = rib_start(rib) + rib_width / 2.0;
            for row in 0..rows {
                let y = (row as f64 + 0.5) * WIDTH / rows as f64;
                for x in [axis - PEG_DIAMETER / 2.0, axis + PEG_DIAMETER / 2.0] {
                    upright(x, y, [0.0, PEG_HEIGHT]);
                }
            }
        }
        Self {
            volume: mm3 * 1e-9,
            faces: 6 + 4 * slots + 3 * pegs,
            genus: slots,
            vertices,
        }
    }

    /// Holds `body` to these numbers.
    ///
    /// # Panics
    ///
    /// If `body` is anything else.
    pub fn holds(&self, what: &str, body: &AtRestBody<f64>) {
        let volume = body
            .measure(crate::printed())
            .unwrap_or_else(|e| panic!("{what}: the volume is measured: {e}"))
            .enclosure
            .volume;
        assert!(
            (volume - self.volume).abs() <= 1e-9 * self.volume,
            "{what}: V = {volume}, closed form {}",
            self.volume
        );
        let counts = euler_counts(body);
        let genus = counts
            .h()
            .unwrap_or_else(|e| panic!("{what}: the genus: {e}"));
        assert_eq!(
            (counts.f, genus),
            (self.faces, self.genus),
            "{what}: (faces, genus)"
        );
        let stands: Vec<_> = body.vertex_points().map(|(_, p)| p).collect();
        assert_eq!(stands.len(), self.vertices.len(), "{what}: vertices");
        for want in &self.vertices {
            let [x, y, z] = want.map(|mm| mm * 1e-3);
            assert!(
                stands
                    .iter()
                    .any(|p| (p.x - x).hypot(p.y - y).hypot(p.z - z) <= 1e-12),
                "{what}: no vertex stands at {want:?} mm"
            );
        }
    }
}

/// This scene's recipe at its first counts, as a document the GUI can
/// open, the dish placed in the world.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let recipe = document(SLOTS, ROWS, tol).expect("the soap dish is written");
    let placed = crate::world::place_in_world(&recipe.doc, recipe.dish, tol);
    crate::world::set_product(&placed.doc, &[Operand::Node(placed.placement)], tol)
}

/// The dish as first built, drawn, once both edits hold.
pub fn stops(tol: Tol) -> Vec<TourStop> {
    vec![stop(tol).expect("the soap dish is written, edited and built")]
}

fn stop(tol: Tol) -> Result<TourStop, Box<dyn Error>> {
    let first = document(SLOTS, ROWS, tol)?;
    let ev = eval(&first, None, tol)?;
    let body = dish_of(&first, &ev, tol)?;
    let closed = Closed::of(SLOTS, ROWS);
    closed.holds("the dish as first built", &body);

    // More slots: everything is worked out again but the peg, its
    // sketch and its extrude, which read no count.
    let more_slots = with_count(&first, "slots", 6, tol)?;
    let ev_slots = eval(&more_slots, Some(&ev), tol)?;
    assert_eq!((ev_slots.recomputed, ev_slots.reused), (5, 2), "slots -> 6");
    Closed::of(6, ROWS).holds("slots -> 6", &dish_of(&more_slots, &ev_slots, tol)?);

    // More rows: the plate reads no `rows`, so its sketch and its
    // extrude are kept too, and the seat, the grid and the union are not.
    let more_rows = with_count(&more_slots, "rows", 3, tol)?;
    let ev_rows = eval(&more_rows, Some(&ev_slots), tol)?;
    assert_eq!((ev_rows.recomputed, ev_rows.reused), (3, 4), "rows -> 3");
    Closed::of(6, 3).holds("rows -> 3", &dish_of(&more_rows, &ev_rows, tol)?);

    Ok(TourStop {
        name: "soapdish",
        caption: "soap dish — slots in its sketch, pegs in a grid".to_owned(),
        montage: true,
        story: "a draining soap dish from ONE recipe document: the slots are one loop repeated \
                inside the plate's profile, the pegs one body laid out as a grid on the ribs \
                between them, and the same `slots` parameter counts both",
        ops: "Profile(rectangle, each k in 0..slots { slot }) -> Extrude; Profile(circle) -> \
              Extrude -> Place (the first rib's first row) -> pattern::grid(rib in 0..slots + 1, \
              row in 0..rows) -> Union; then DocEdit::SetVarValue on `slots`, and on `rows`",
        delta: 5e-5,
        note: Some(format!(
            "{SLOTS} slots and {ROWS} rows of pegs: V = {:.4} cm^3, {} faces, genus {}, and every \
             vertex where the dimensions put it. slots -> 6 in one edit recomputed {} node(s) and \
             reused {}, rows -> 3 recomputed {} and reused {}, and each holds the same closed forms",
            closed.volume * 1e6,
            closed.faces,
            closed.genus,
            ev_slots.recomputed,
            ev_slots.reused,
            ev_rows.recomputed,
            ev_rows.reused,
        )),
        view: View {
            elev: 38.0,
            azim: -58.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::plain("soapdish", [0.45, 0.68, 0.62], body.into_body())
                .named(&ev, first.dish)
                .of_node(&ev, first.dish, tol),
        ],
    })
}
