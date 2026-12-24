//! **An extrude that leans** (D10 `[variables.kinds]`, the `Profile`
//! bullet): its depth the signed distance between the end planes along
//! the profile's normal, its slant how far the far end stands sideways
//! along each of the profile's axes. By closed form: the volume is the
//! area times the depth's size at any slides, and the far end is the
//! profile's copy at `(slide x, slide y, depth)`, on either side of the
//! profile's plane.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len, len2};
use crate::intent_s6_c_trace::{boss_steps, cylinder, eval};
use crate::intent_s6_d_tangency::{by_its_heading, proven, tangency};
use editor_core::coincide::{Proof, Recourse};
use editor_core::{
    Coord, Dimension, DocEdit, DrawnOn, Evaluation, Formula, FreeVar, LoopProgram, Node,
    NodeErrorKind, Operand, Placed, ProfileDoc, ProfileProgram, RecipeNodeId, SlotId, TargetAxis,
    VarDecl, VarId, VarName, all_vertices, extrude_translation, vertex_position,
};
use geom_core::Tol;

/// A triangle of area 3: no two of its corners a slide apart.
const TRIANGLE: [(f64, f64); 3] = [(0.0, 0.0), (3.0, 0.0), (1.0, 2.0)];

fn outline(on: Option<DrawnOn<Operand>>) -> Node<ProfileProgram<Formula>, Formula> {
    Node::Profile(ProfileProgram {
        on,
        ..fixture::desc(vec![TRIANGLE.to_vec()])
    })
}

/// The triangle extruded by `distance` with its far end slid by `slide`.
fn leaning(
    doc: ProfileDoc,
    on: Option<DrawnOn<Operand>>,
    distance: Formula,
    slide: [Formula; 2],
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(doc, outline(on));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance,
            slide,
        },
    )
}

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("a_leaning_extrude", Tol::witness())
}

fn named(name: &'static str, dim: Dimension) -> Formula {
    Formula::named(VarName::from_static(name), dim)
}

fn declare(doc: ProfileDoc, name: &'static str, dim: Dimension, value: f64) -> ProfileDoc {
    let edit = DocEdit::DeclareVar {
        name: VarName::from_static(name),
        def: VarDecl::Free(FreeVar::continuous(dim, value)),
    };
    fixture::step(doc, edit).0
}

/// Where each corner of `node`'s body stands in its space.
fn corners(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<[f64; 3]> {
    all_vertices(ev, node)
        .iter()
        .map(|v| {
            vertex_position(ev, node, v)
                .expect("a corner stands")
                .to_array()
        })
        .collect()
}

/// `node`'s corners are the profile's, and the profile's moved by `by`,
/// each through `at`, and its volume is the area times the depth's size.
fn is_the_prism(
    what: &str,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    by: [f64; 3],
    at: impl Fn([f64; 3]) -> [f64; 3],
) {
    let mut due: Vec<[f64; 3]> = TRIANGLE
        .iter()
        .flat_map(|&(x, y)| [at([x, y, 0.0]), at([x + by[0], y + by[1], by[2]])])
        .collect();
    let got = corners(ev, node);
    for p in &got {
        let near = |q: &[f64; 3]| p.iter().zip(q).all(|(a, b)| (a - b).abs() < 1e-12);
        let held = due.iter().position(near);
        due.swap_remove(held.unwrap_or_else(|| panic!("{what}: no corner is due at {p:?}")));
    }
    assert!(due.is_empty(), "{what}: no corner at {due:?}, of {got:?}");
    let body = ev.value(node).expect("it builds").payload.output_body(0);
    let body = body.expect("one body").body().clone();
    let body = topo::test_support::finished(what, body, Tol::witness());
    let volume = topo::test_support::pinned_volume(what, &body, Tol::witness()).volume;
    let due = 3.0 * by[2].abs();
    assert!((volume - due).abs() < 1e-12, "{what}: {volume} for {due}");
}

/// **A boss and a pocket's tool lean alike**: the far end stands at the
/// same sideways place above the profile's plane and below it. Red
/// where a negative depth lifts by the depth alone, or sweeps back up
/// without its slides reversed.
#[test]
fn the_far_end_stands_where_the_slides_say_on_either_side() {
    for by in [
        [0.0, 0.0, 1.5],
        [0.5, -0.25, 1.5],
        [0.5, -0.25, -1.5],
        [4.0, 3.0, 0.5],
        [0.0, 1.0, -0.5],
    ] {
        let (doc, node) = leaning(empty(), None, len(by[2]), len2([by[0], by[1]]));
        is_the_prism(&format!("{by:?}"), &eval(&doc), node, by, |p| p);
        let read = extrude_translation(doc.node(node).unwrap(), doc.nominal_env());
        assert_eq!(read.map(|v| v.to_array()), Some(by), "the one reading");
    }
}

/// **The slides run along the profile's own axes**: a profile drawn on
/// a datum turned off the world's axes leans in its frame, boss and
/// pocket.
#[test]
fn a_profile_drawn_on_a_frame_leans_along_its_axes() {
    // The world turned a quarter about its own x: x stays, y goes up z,
    // and z to −y.
    let zero = || Formula::zero(Dimension::Length);
    let turned = |doc: ProfileDoc| {
        let values = vec![
            (
                Coord::Spin(Some(TargetAxis::X)),
                Formula::turn_over(4).unwrap(),
            ),
            (
                Coord::Spin(Some(TargetAxis::Y)),
                Formula::zero(Dimension::Angle),
            ),
            (
                Coord::Spin(Some(TargetAxis::Z)),
                Formula::zero(Dimension::Angle),
            ),
            (Coord::slide(TargetAxis::X), zero()),
            (Coord::slide(TargetAxis::Y), zero()),
            (Coord::slide(TargetAxis::Z), zero()),
        ];
        let bundle = Placed::of(&doc, Vec::new(), values).bundle();
        let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
        let frame = doc.output(datum, 0).expect("a datum defines its frame");
        (doc, Operand::Var(frame))
    };
    for by in [[0.5, -0.25, 1.5], [0.5, -0.25, -1.5]] {
        let (doc, frame) = turned(empty());
        let on = DrawnOn {
            frame,
            faces: Vec::new(),
        };
        let (doc, node) = leaning(doc, Some(on), len(by[2]), len2([by[0], by[1]]));
        is_the_prism(&format!("on a frame, {by:?}"), &eval(&doc), node, by, |p| {
            [p[0], -p[2], p[1]]
        });
    }
}

/// **A lean by an angle is a formula over the slides**, `depth *
/// tan(lean)`, which follows both, and a saved document loads as it was
/// and builds the same corners bit for bit.
#[test]
fn a_lean_by_an_angle_is_a_formula_that_saves_and_replays() {
    let doc = declare(empty(), "depth", Dimension::Length, 1.5);
    let doc = declare(doc, "lean", Dimension::Angle, 0.25);
    let slide = [
        Formula::mul(
            named("depth", Dimension::Length),
            Formula::tan(named("lean", Dimension::Angle)).unwrap(),
        )
        .unwrap(),
        Formula::zero(Dimension::Length),
    ];
    let (doc, node) = leaning(doc, None, named("depth", Dimension::Length), slide);
    let at = |doc: &ProfileDoc, depth: f64, lean: f64| {
        is_the_prism(
            &format!("depth {depth}, lean {lean}"),
            &eval(doc),
            node,
            [depth * lean.tan(), 0.0, depth],
            |p| p,
        );
    };
    at(&doc, 1.5, 0.25);
    let text = editor_core::save(&doc, Tol::witness()).expect("it saves");
    let loaded: ProfileDoc = editor_core::load(&text, Tol::witness()).expect("it loads");
    assert!(loaded.bit_eq(&doc), "the document is the one saved");
    assert_eq!(
        corners(&eval(&loaded), node),
        corners(&eval(&doc), node),
        "and it builds the same corners"
    );
    let set = |doc: ProfileDoc, name, value| {
        let var = doc.var_named(name).expect("declared");
        let edit = DocEdit::SetVarValue {
            var: var.into(),
            value: editor_core::FreeValue::Continuous(value),
        };
        fixture::step(doc, edit).0
    };
    let doc = set(loaded, "depth", 2.0);
    let doc = set(doc, "lean", -0.5);
    at(&doc, 2.0, -0.5);
}

/// **A slide is a slot like the depth**: written through the edit door,
/// and a straight extrude's two are the constant zero, no variable of
/// anyone's to vary.
#[test]
fn a_slide_is_written_as_the_depth_is() {
    use editor_core::Axis3::{X, Y};
    let (doc, node) = leaning(empty(), None, len(1.0), editor_core::straight());
    for axis in [X, Y] {
        let slot = SlotId::Slide(axis);
        assert!(doc.lowers_to_constant(doc.slot(node, slot).expect("the slot")));
        assert_eq!(slot.label(), format!("slide {}", axis.label()));
    }
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Slide(Y),
        value: len(0.75).into(),
        fresh: Vec::new(),
    };
    let doc = fixture::step(doc, edit).0;
    is_the_prism("written", &eval(&doc), node, [0.0, 0.75, 1.0], |p| p);
}

/// **A leaning extrude of an arc refuses, and says what to do** in the
/// document's words.
#[test]
fn a_leaning_disc_says_it_takes_straight_segments() {
    let disc = Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Circle {
            centre: len2([0.0, 0.0]),
            radius: len(0.5),
        }],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = fixture::insert(empty(), disc);
    let (doc, node) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(-1.0),
            slide: len2([0.5, 0.0]),
        },
    );
    let ev = eval(&doc);
    let refused = &ev.node_error(node).expect("it refuses").kind;
    assert!(
        matches!(
            refused,
            NodeErrorKind::Extrude(sweep::ExtrudeError::ObliqueExtrusion)
        ),
        "{refused:?}"
    );
    let said = refused.to_string();
    assert!(
        said.contains("this one holds an arc") && said.contains("slide of 0"),
        "{said}"
    );
}

/// The boss that is tangent by construction to the cylinder it traces,
/// drawn on the wall's own axis, its far end slid by `slide`: the proof
/// of its one tangency.
fn boss_slid(slide: impl FnOnce(&ProfileDoc) -> [Formula; 2]) -> Proof {
    let (doc, standing) = cylinder(crate::intent_s6_c_trace::RADIUS, None);
    let doc = declare(doc, "s", Dimension::Length, 0.0);
    let frame = crate::intent_s6_d_tangency::off_the_wall(&doc, standing);
    let slide = slide(&doc);
    let scene = crate::intent_s6_c_trace::boss_on(doc, standing, frame, boss_steps());
    let written = slide.into_iter().zip([
        SlotId::Slide(editor_core::Axis3::X),
        SlotId::Slide(editor_core::Axis3::Y),
    ]);
    let doc = written.fold(scene.doc, |doc, (value, slot)| {
        let edit = DocEdit::SetParam {
            node: scene.boss,
            slot,
            value: value.into(),
            fresh: Vec::new(),
        };
        fixture::step(doc, edit).0
    });
    tangency(
        doc,
        vec![
            Operand::output(scene.cylinder, 0),
            Operand::output(scene.boss, 0),
        ],
    )
}

/// **A wall that may lean is not tangent by construction.** The straight
/// boss is; with its far end slid by a variable that holds `0` today the
/// wall is tangent by that value alone, so the coincidence is left a
/// finding, and the advice is not to draw it elsewhere, which would not
/// settle it. A slide that is zero whatever its variables hold is read
/// off the replay, and proves.
///
/// Red where the door takes an extrude to run along its frame's `z`.
#[test]
fn a_wall_that_may_lean_is_not_tangent_by_construction() {
    let zero = || Formula::zero(Dimension::Length);
    let s = || named("s", Dimension::Length);
    let straight = boss_slid(|_| editor_core::straight());
    assert!(proven(&straight), "{straight:?}");
    for (what, slide) in [("across", [zero(), s()]), ("both", [s(), s()])] {
        let proof = boss_slid(|_| slide);
        assert!(
            matches!(&proof, Proof::Unproven { recourse, .. } if *recourse != Recourse::ReadTheAxis),
            "slid {what} the wall by a variable: {proof:?}"
        );
    }
    let nothing = Formula::sub(s(), s()).unwrap();
    let same = boss_slid(|_| [zero(), nothing]);
    assert!(by_its_heading(&same), "{same:?}");
}
