//! **The stool** — a round oak seat screwed onto aluminium legs that
//! splay, with the name of its wood cut into the top. Each leg is tapped
//! for a machine screw, which the metal holds and wood would not.
//!
//! - **A leg leans, and its two ends are level**: it is a disc extruded
//!   down and sideways (`Node::Extrude`'s slide), so its top lies flat
//!   against the seat and its foot flat on the floor, whatever its
//!   splay. One leg is drawn and rung about the seat's axis;
//! - **every screw hole is worked out from one thread's size**
//!   (`VarDecl::Size`): the document holds the table of coarse metric
//!   threads and names a row of it, and the hole that clears the screw,
//!   the pocket for its head, and the hole to be tapped in the leg each
//!   read `screw.diameter` or `screw.pitch`;
//! - **the pockets are one sketch of several regions, and so is the
//!   mark**, so each is one extrude and one cut: a disc for each leg,
//!   and the word's three letters, two of them with a hole.
//!
//! The stool is an assembly of finished parts: the seat and the legs
//! touch, and nothing is fused. Two edits follow: `screw` from M8 to
//! M10, and `legs` from four to three. At each the stool is held to what
//! its dimensions say it is ([`Closed`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::error::Error;

use pncad::document::{
    Bodies, Coord, Dimension, Doc, DocEdit, EditError, Evaluation, Formula, FreeValue, FreeVar,
    LoopEntry, LoopProgram, Node, Operand, ProfileProgram, RecipeNodeId, Recording, Spell,
    TargetAxis, ThreadName, ThreadSize, ThreadTable, VarDecl, VarId, VarName, apply,
};
use pncad::geom_core::Tol;
use pncad::pattern::{IndexRead, RingAxis, bolt_circle, index_def, yields_edit};
use pncad::quantity::{DEG, MM, WrittenAngle, WrittenLength};
use pncad::topo::AtRestBody;
use pncad::topo::readback::euler_counts;

use crate::assembly::at_rest;
use crate::booleans::volume;
use crate::world::{body_of, evaluated, prism, seat, set_in_world};
use crate::{SceneBody, TourStop, View};

/// The seat, and how far from its axis each leg's top is centred, in
/// millimetres.
const SEAT_DIAMETER: f64 = 320.0;
const SEAT_THICKNESS: f64 = 30.0;
const LEG_CIRCLE: f64 = 105.0;
/// A leg, from the seat's underside to the floor.
const LEG_DIAMETER: f64 = 34.0;
const LEG_HEIGHT: f64 = 420.0;
/// How deep the mark is cut.
const MARK_DEPTH: f64 = 2.0;

/// The document's named lengths, in millimetres.
const LENGTHS: [(&str, f64); 6] = [
    ("seat_diameter", SEAT_DIAMETER),
    ("seat_thickness", SEAT_THICKNESS),
    ("leg_circle", LEG_CIRCLE),
    ("leg_diameter", LEG_DIAMETER),
    ("leg_height", LEG_HEIGHT),
    ("mark_depth", MARK_DEPTH),
];

/// How far a leg leans from upright, in degrees.
const SPLAY: f64 = 10.0;
/// The legs as first built.
const LEGS: i64 = 4;

/// A screw as a shop names it, with its row of the coarse series written
/// out again here, in millimetres, so that a hole is not checked against
/// the table that it was worked out from.
#[derive(Clone, Copy)]
pub struct Screw {
    /// Its name in the table.
    pub name: &'static str,
    diameter: f64,
    pitch: f64,
}

/// The screw as first built, and the next size up.
pub const M8: Screw = Screw {
    name: "M8",
    diameter: 8.0,
    pitch: 1.25,
};
/// The next size up.
pub const M10: Screw = Screw {
    name: "M10",
    diameter: 10.0,
    pitch: 1.5,
};

/// One square of the grid that the mark is drawn on, in millimetres, and
/// the grid's middle, which stands on the seat's axis.
const MARK_UNIT: f64 = 9.0;
const MARK_MIDDLE: [f64; 2] = [7.0, 2.5];

/// **The mark, "OAK"**, which is what the seat is made of: each letter's outline and the hole in it, in
/// squares of the grid.
///
/// GAP (work/newverbs/a-sketch-holds-text-in-a-font-that-the-document-carries.md):
/// a document can hold the word and a font, and no sketch draws them yet,
/// so the letters are drawn here corner by corner.
const MARK: [&[(f64, f64)]; 5] = [
    // The O, and its hole.
    &[
        (1.0, 0.0),
        (3.0, 0.0),
        (4.0, 1.0),
        (4.0, 4.0),
        (3.0, 5.0),
        (1.0, 5.0),
        (0.0, 4.0),
        (0.0, 1.0),
    ],
    &[
        (1.5, 1.0),
        (2.5, 1.0),
        (3.0, 1.5),
        (3.0, 3.5),
        (2.5, 4.0),
        (1.5, 4.0),
        (1.0, 3.5),
        (1.0, 1.5),
    ],
    // The A, and its hole.
    &[
        (5.0, 0.0),
        (6.0, 0.0),
        (6.0, 1.5),
        (8.0, 1.5),
        (8.0, 0.0),
        (9.0, 0.0),
        (9.0, 4.0),
        (8.0, 5.0),
        (6.0, 5.0),
        (5.0, 4.0),
    ],
    &[
        (6.0, 2.5),
        (8.0, 2.5),
        (8.0, 3.5),
        (7.5, 4.0),
        (6.5, 4.0),
        (6.0, 3.5),
    ],
    // The K.
    &[
        (10.0, 0.0),
        (11.0, 0.0),
        (11.0, 2.0),
        (12.7, 0.0),
        (14.0, 0.0),
        (11.9, 2.5),
        (14.0, 5.0),
        (12.7, 5.0),
        (11.0, 3.0),
        (11.0, 5.0),
        (10.0, 5.0),
    ],
];
/// Which loops of [`MARK`] are holes.
const MARK_HOLES: [usize; 2] = [1, 3];

/// The recipe, and the nodes that the stop reads.
pub struct Recipe {
    pub doc: Doc<ProfileProgram>,
    /// The seat, drilled and marked.
    seat: RecipeNodeId,
    /// One leg, drilled for its thread, before the ring.
    leg: RecipeNodeId,
}

/// The stool on `legs` legs, held by screws of `screw`'s size.
///
/// # Errors
///
/// What the document's doors refuse.
pub fn document(legs: i64, screw: Screw, tol: Tol) -> Result<Recipe, Box<dyn Error>> {
    let empty = Doc::empty_derived("stool", tol);
    let mut rec = Recording::start(&empty, tol);
    let name = VarName::from_static;

    for (length, mm) in LENGTHS {
        let written = FreeVar::written_length(WrittenLength::in_unit(mm, MM));
        rec.declare(name(length), VarDecl::Free(written))?;
    }
    let splay = FreeVar::written_angle(WrittenAngle::in_unit(SPLAY, DEG));
    rec.declare(name("splay"), VarDecl::Free(splay))?;
    let count = VarDecl::Free(FreeVar::Count { value: legs });
    rec.declare(name("legs"), count)?;
    let table = VarDecl::Threads(ThreadTable::iso_metric_coarse());
    let threads = rec.declare(name("threads"), table)?;
    rec.declare(name("screw"), VarDecl::size(threads, row(screw)?))?;
    let count = rec.doc().parse_formula("legs")?;
    // GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
    // a first index has to name a type for the index it does not come
    // after, and a formula is read from a copy of the document, since one
    // read from the recording cannot be built beside an insert into it.
    let k = rec.declare(name("k"), index_def(count.clone(), None::<&VarId>))?;
    // Every number below is worked out from those.
    let named = rec.doc().clone();
    let formula = |text: &str| named.parse_formula(text);
    let round = |x: &str, y: &str, diameter: &str| -> Result<_, Box<dyn Error>> {
        Ok(LoopProgram::Circle {
            centre: [formula(x)?, formula(y)?],
            radius: Formula::div(formula(diameter)?, Formula::scalar(2.0)?)?,
        })
    };
    // A round hole of this diameter over each leg.
    let over_each_leg = |diameter: &str| -> Result<LoopEntry<Formula>, Box<dyn Error>> {
        Ok(LoopEntry::Each {
            index: k.count_read(),
            body: round(
                "leg_circle * cos(scalar(k) * turn / scalar(legs))",
                "leg_circle * sin(scalar(k) * turn / scalar(legs))",
                diameter,
            )?,
        })
    };

    // The seat, its top on the sketch's plane, with a hole that clears
    // each screw.
    let outline = round("0 mm", "0 mm", "seat_diameter")?;
    let blank = prism(
        &mut rec,
        [outline.into(), over_each_leg("1.1 * screw.diameter")?],
        formula("-seat_thickness")?,
    )?;
    // What is cut into the top: a pocket for each screw's head, and the
    // mark.
    let pockets = prism(
        &mut rec,
        [over_each_leg("1.8 * screw.diameter")?],
        formula("-1.1 * screw.diameter")?,
    )?;
    let mark = prism(&mut rec, mark()?, formula("-mark_depth")?)?;
    let mut cut = blank;
    for tool in [pockets, mark] {
        let tool = seat(&mut rec, tool, blank, Vec::new())?.copy;
        cut = rec.insert(Node::Subtract {
            from: cut.into(),
            tool: tool.into(),
        })?;
    }

    // One leg, drawn about its top's middle and leaning along `x`, with a
    // blind hole for the thread down from there.
    let section = rec.insert(Node::Profile(ProfileProgram {
        loops: vec![round("0 mm", "0 mm", "leg_diameter")?.into()],
        ids: Vec::new(),
        on: None,
    }))?;
    let drawn = rec.insert(Node::Extrude {
        profile: section.into(),
        distance: formula("-leg_height")?,
        slide: [
            formula("leg_height * tan(splay)")?,
            Formula::zero(Dimension::Length),
        ],
    })?;
    let hole = prism(
        &mut rec,
        [round("0 mm", "0 mm", "screw.diameter - screw.pitch")?],
        formula("-2.5 * screw.diameter")?,
    )?;
    let hole = seat(&mut rec, hole, drawn, Vec::new())?.copy;
    let leg = rec.insert(Node::Subtract {
        from: drawn.into(),
        tool: hole.into(),
    })?;

    // The leg against the seat's underside, and a copy of it under each
    // hole.
    let under = vec![
        (Coord::slide(TargetAxis::X), formula("leg_circle")?),
        (Coord::slide(TargetAxis::Z), formula("-seat_thickness")?),
    ];
    let first = seat(&mut rec, leg, blank, under)?;
    let ring = rec.insert(bolt_circle(
        rec.doc(),
        &k,
        count,
        first.copy.into(),
        first.space,
        RingAxis::Target(TargetAxis::Z),
    )?)?;
    // GAP (work/demos/the-tours-pattern-scenes-write-their-yields-by-hand.md):
    // the ring's yield and its splice are written by hand.
    rec.apply(yields_edit(k, &rec.doc().outputs(ring)))?;

    // The seat on its legs, stood on the floor.
    let stool = rec.insert(Node::Assemble {
        members: Bodies::Spelled(vec![Spell::One(cut.into()), Spell::all(ring)]),
    })?;
    let up = formula("leg_height + seat_thickness")?;
    let standing = set_in_world(&mut rec, stool, vec![(Coord::slide(TargetAxis::Z), up)])?;
    rec.apply(DocEdit::SetProduct {
        product: Some(Operand::Node(standing)),
    })?;
    Ok(Recipe {
        doc: rec.finish()?.doc,
        seat: cut,
        leg,
    })
}

/// `screw` as a row of the document's table.
fn row(screw: Screw) -> Result<ThreadSize<Formula>, Box<dyn Error>> {
    Ok(ThreadSize::Row(ThreadName::new(screw.name)?))
}

/// The mark's loops, at their size and about the seat's axis.
fn mark() -> Result<Vec<LoopProgram<Formula>>, pncad::document::DimensionError> {
    let [x0, y0] = MARK_MIDDLE;
    let unit = MARK_UNIT * 1e-3;
    MARK.iter()
        .map(|outline| {
            LoopProgram::polygon(
                outline
                    .iter()
                    .map(|(x, y)| ((x - x0) * unit, (y - y0) * unit)),
            )
        })
        .collect()
}

/// `recipe` held by screws of another size: one edit.
///
/// # Errors
///
/// The edit door's refusal.
pub fn with_screw(recipe: &Recipe, screw: Screw, tol: Tol) -> Result<Recipe, Box<dyn Error>> {
    let name = VarName::from_static;
    let edit = DocEdit::DefineVar {
        var: name("screw").into(),
        def: VarDecl::size(name("threads"), row(screw)?),
        fresh: Vec::new(),
    };
    let doc = apply(&recipe.doc, &edit, tol)?.doc;
    Ok(Recipe { doc, ..*recipe })
}

/// `recipe` on `legs` legs: one edit.
///
/// # Errors
///
/// The edit door's refusal.
pub fn with_legs(recipe: &Recipe, legs: i64, tol: Tol) -> Result<Recipe, EditError> {
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static("legs").into(),
        value: FreeValue::Count(legs),
    };
    let doc = apply(&recipe.doc, &edit, tol)?.doc;
    Ok(Recipe { doc, ..*recipe })
}

/// **What a stool of `legs` legs and `screw`'s size is**, from the
/// dimensions alone.
pub struct Closed {
    legs: i64,
    screw: Screw,
    /// The drilled and marked seat, and one drilled leg, in m³.
    seat: f64,
    leg: f64,
}

impl Closed {
    #[allow(clippy::cast_precision_loss)]
    pub fn of(legs: i64, screw: Screw) -> Self {
        let disc = |d: f64| PI * d * d / 4.0;
        let (d, pitch) = (screw.diameter, screw.pitch);
        let head = 1.1 * d;
        let screws = disc(1.1 * d) * (SEAT_THICKNESS - head) + disc(1.8 * d) * head;
        let seat =
            disc(SEAT_DIAMETER) * SEAT_THICKNESS - legs as f64 * screws - mark_area() * MARK_DEPTH;
        // A leg's level section is its disc at every height, so its lean
        // takes nothing from its volume.
        let leg = disc(LEG_DIAMETER) * LEG_HEIGHT - disc(d - pitch) * 2.5 * d;
        Self {
            legs,
            screw,
            seat: seat * 1e-9,
            leg: leg * 1e-9,
        }
    }

    /// The whole stool, in m³.
    #[allow(clippy::cast_precision_loss)]
    fn stool(&self) -> f64 {
        self.seat + self.legs as f64 * self.leg
    }

    /// Holds `recipe` as `ev` built it to these numbers: both parts, and
    /// the whole stool at rest on the floor, which it answers.
    ///
    /// # Panics
    ///
    /// If anything in it did not build, or is anything else.
    pub fn holds(&self, what: &str, recipe: &Recipe, ev: &Evaluation<f64>, tol: Tol) -> SceneBody {
        let measures = |part: &str, body: &AtRestBody<f64>, want: f64| {
            let got = volume(body);
            assert!(
                (got - want).abs() <= 1e-9 * want,
                "{what}: {part} measures {got}, closed form {want}"
            );
        };
        let seat = body_of(ev, recipe.seat, tol);
        measures("the seat", &seat, self.seat);
        measures("a leg", &body_of(ev, recipe.leg, tol), self.leg);

        // The seat is one solid, with a hole through it for each screw.
        // Its top is the field and, inside the O and the A, an island
        // each. Round each leg's screw stand the hole's wall and the
        // pocket's, two halves each, and the pocket's floor; and the mark
        // has a floor to a letter and a wall to a side.
        let counts = euler_counts(&seat);
        let genus = counts.h().unwrap_or_else(|e| panic!("{what}: {e}"));
        let sides: usize = MARK.iter().map(|outline| outline.len()).sum();
        let letters = MARK.len() - MARK_HOLES.len();
        let mark = i64::try_from(letters + sides + MARK_HOLES.len()).expect("a few faces");
        assert_eq!(
            (counts.s, counts.f, genus),
            (1, 2 + 2 + 5 * self.legs + mark, self.legs),
            "{what}: the seat's (solids, faces, genus)"
        );

        let stool = at_rest(&recipe.doc, ev, tol);
        let whole = &stool.body;
        measures("the stool", whole, self.stool());
        assert_eq!(
            i64::try_from(whole.solids().count()),
            Ok(1 + self.legs),
            "{what}: a seat and its legs"
        );
        self.joints_meet(what, whole);
        self.stands_splayed(what, whole);
        let (body, contacts) = (stool.body.into_body(), stool.contacts);
        SceneBody::at_rest("stool", [0.76, 0.58, 0.38], body, contacts).of_product(
            &recipe.doc,
            ev,
            tol,
        )
    }

    /// In the plane where the seat rests on its legs, every leg's top is
    /// centred under a screw's hole, and the hole to be tapped is centred
    /// in the leg: a circle's two half-arcs end a radius either side of
    /// its centre, along the sketch's `x` for what is drawn in the seat,
    /// and along the leg's own lean for what turns with the leg.
    fn joints_meet(&self, what: &str, stool: &AtRestBody<f64>) {
        let Screw {
            diameter, pitch, ..
        } = self.screw;
        let mut ends = ends_of([0.0, 0.0], [1.0, 0.0], SEAT_DIAMETER).to_vec();
        for along in self.leans() {
            let joint = along.map(|toward| toward * LEG_CIRCLE);
            ends.extend(ends_of(joint, [1.0, 0.0], 1.1 * diameter));
            ends.extend(ends_of(joint, along, LEG_DIAMETER));
            ends.extend(ends_of(joint, along, diameter - pitch));
        }
        holds_at_height(what, stool, LEG_HEIGHT, &ends);
    }

    /// The floor is under the legs' feet and nothing else, and each foot
    /// is a disc of the leg's own size, out from under the seat by what
    /// the splay asks over the leg's height.
    fn stands_splayed(&self, what: &str, stool: &AtRestBody<f64>) {
        let out = LEG_CIRCLE + LEG_HEIGHT * SPLAY.to_radians().tan();
        let ends: Vec<_> = self
            .leans()
            .flat_map(|along| ends_of(along.map(|toward| toward * out), along, LEG_DIAMETER))
            .collect();
        holds_at_height(what, stool, 0.0, &ends);
    }

    /// The level direction that each leg leans in, away from the seat's
    /// axis.
    #[allow(clippy::cast_precision_loss)]
    fn leans(&self) -> impl Iterator<Item = [f64; 2]> {
        let legs = self.legs;
        (0..legs).map(move |k| {
            let (sin, cos) = (TAU * k as f64 / legs as f64).sin_cos();
            [cos, sin]
        })
    }
}

/// The two ends, along `along`, of a circle about `centre`.
fn ends_of([x, y]: [f64; 2], [dx, dy]: [f64; 2], diameter: f64) -> [[f64; 2]; 2] {
    let r = diameter / 2.0;
    [[x - r * dx, y - r * dy], [x + r * dx, y + r * dy]]
}

/// The stool's vertices at `height` are at these places and no others,
/// all in millimetres.
fn holds_at_height(what: &str, stool: &AtRestBody<f64>, height: f64, places: &[[f64; 2]]) {
    let there: Vec<_> = stool
        .vertex_points()
        .map(|(_, p)| [p.x, p.y, p.z].map(|metres| metres * 1e3))
        .filter(|[_, _, z]| (z - height).abs() <= 1e-9)
        .collect();
    assert_eq!(
        there.len(),
        places.len(),
        "{what}: the vertices {height} mm up"
    );
    for [x, y] in places {
        assert!(
            there
                .iter()
                .any(|[px, py, _]| (px - x).hypot(py - y) <= 1e-9),
            "{what}: no vertex stands at ({x}, {y}, {height}) mm"
        );
    }
}

/// The mark's area, in mm²: each loop's by the shoelace formula, its
/// holes taken out.
fn mark_area() -> f64 {
    let loops = MARK.iter().enumerate().map(|(i, outline)| {
        let next = outline.iter().cycle().skip(1);
        let twice: f64 = outline
            .iter()
            .zip(next)
            .map(|((x0, y0), (x1, y1))| x0 * y1 - x1 * y0)
            .sum();
        if MARK_HOLES.contains(&i) {
            -twice / 2.0
        } else {
            twice / 2.0
        }
    });
    loops.sum::<f64>() * MARK_UNIT * MARK_UNIT
}

/// This scene's recipe as first built, as a document the GUI can open.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    document(LEGS, M8, tol)
        .unwrap_or_else(|err| panic!("the stool's document is refused: {err}"))
        .doc
}

/// The stool as first built, drawn, once both edits hold.
pub fn stop(tol: Tol) -> TourStop {
    built(tol).unwrap_or_else(|err| panic!("the stool: {err}"))
}

fn built(tol: Tol) -> Result<TourStop, Box<dyn Error>> {
    let first = document(LEGS, M8, tol)?;
    let closed = Closed::of(LEGS, M8);
    let body = closed.holds("as first built", &first, &evaluated(&first.doc, tol), tol);

    let larger = with_screw(&first, M10, tol)?;
    Closed::of(LEGS, M10).holds("M8 -> M10", &larger, &evaluated(&larger.doc, tol), tol);

    let fewer = with_legs(&first, 3, tol)?;
    Closed::of(3, M8).holds("legs -> 3", &fewer, &evaluated(&fewer.doc, tol), tol);

    Ok(TourStop {
        name: "stool",
        caption: "stool — splayed legs, screwed on, and a mark cut in the seat".to_owned(),
        montage: true,
        story: "an oak seat on aluminium legs, from ONE recipe document: each leg is a disc extruded at a lean, \
                so that it is level at both ends; the holes for its screws are worked out from \
                one size in a table of threads that the document holds; and the pockets for the \
                screws' heads, and the word cut in the seat, are each one sketch of several regions, \
                extruded and cut once",
        ops: "VarDecl::Threads (ISO metric coarse), VarDecl::Size (M8); Profile(circle, each k \
              in 0..legs { circle }) -> Extrude (the seat); Profile(each k { circle }) -> \
              Extrude -> Subtract (the pockets); Profile(three letters) -> Extrude -> Subtract \
              (the mark); Profile(circle) -> Extrude with a slide (a leg) -> Subtract (the hole \
              to be tapped) -> Place (under the seat) -> pattern::bolt_circle(k) -> Assemble -> \
              Place (on the floor); then DocEdit::DefineVar on `screw`, and \
              DocEdit::SetVarValue on `legs`",
        delta: 2e-4,
        note: Some(format!(
            "{LEGS} legs and {}: V = {:.3} cm^3, at rest, each foot {:.1} mm out from under the \
             seat's holes. The screw {} -> {} in one edit, and the legs {LEGS} -> 3 in another, \
             hold the same closed forms",
            M8.name,
            closed.stool() * 1e6,
            LEG_HEIGHT * SPLAY.to_radians().tan(),
            M8.name,
            M10.name,
        )),
        view: View {
            elev: 42.0,
            azim: -68.0,
            up: 'z',
        },
        bodies: vec![body],
    })
}
