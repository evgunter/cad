//! **An extrude that leans** (D10 `[variables.kinds]`, the `Profile`
//! bullet): its depth the signed distance between the end planes along
//! the profile's normal, its slant how far the far end stands sideways
//! along each of the profile's axes. By closed form: the volume is the
//! area times the depth's size at any slides, and the far end is the
//! profile's copy at `(slide x, slide y, depth)`, on either side of the
//! profile's plane.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len, len2};
use crate::intent_s6_c_trace::{BOSS_H, boss_steps, cylinder, eval};
use crate::intent_s6_d_tangency::{by_its_heading, proven, tangency};
use editor_core::coincide::{Proof, Recourse};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    CancelToken, Coord, Dimension, DocEdit, DrawnOn, EvalOptions, Evaluation, Formula, FreeValue,
    FreeVar, LoopProgram, Node, NodeErrorKind, Operand, Placed, ProfileDoc, ProfileProgram,
    RecipeNodeId, Seeding, SketchAxis, SlotId, TargetAxis, VarDecl, VarId, VarName, all_edges,
    all_faces, all_vertices, extrude_translation, vertex_position,
};
use geom_core::{Dual64, Tol};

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
    let doc = set(loaded, "depth", 2.0);
    let doc = set(doc, "lean", -0.5);
    at(&doc, 2.0, -0.5);
}

/// **A slide is a slot like the depth**: written through the edit door,
/// and a straight extrude's two are the constant zero, no variable of
/// anyone's to vary.
#[test]
fn a_slide_is_written_as_the_depth_is() {
    use editor_core::SketchAxis::{X, Y};
    let (doc, node) = leaning(empty(), None, len(1.0), editor_core::straight());
    for (axis, said) in [(X, "slide x"), (Y, "slide y")] {
        let slot = SlotId::Slide(axis);
        assert!(doc.lowers_to_constant(doc.slot(node, slot).expect("the slot")));
        for read in profile::ReadAs::ALL {
            assert_eq!(slot.label(read), said);
        }
    }
    let doc = write(doc, node, SlotId::Slide(Y), len(0.75));
    is_the_prism("written", &eval(&doc), node, [0.0, 0.75, 1.0], |p| p);
}

/// The disc of radius ½, extruded by `distance` and slid by `slide`.
fn disc(distance: f64, slide: [f64; 2]) -> (ProfileDoc, RecipeNodeId) {
    disc_slid(empty(), distance, len2(slide))
}

/// [`disc`] with its slide written as `slide`, in `doc`.
fn disc_slid(doc: ProfileDoc, distance: f64, slide: [Formula; 2]) -> (ProfileDoc, RecipeNodeId) {
    let disc = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: len2([0.0, 0.0]).into(),
                radius: len(0.5),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = fixture::insert(doc, disc);
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(distance),
            slide,
        },
    )
}

/// **A disc leans as far as its slide says**, a slide in the band included, and
/// one that refuses says which number to change in the document's words: a
/// depth of nothing, which no slide makes up for.
#[test]
fn a_leaning_disc_builds_and_refuses_for_its_depth_alone() {
    use sweep::ExtrudeError as E;
    for slide in [[0.5, 0.0], [0.0, 3.0 * Tol::witness().eps()], [0.0; 2]] {
        for depth in [1.0, -1.0] {
            let (doc, node) = disc(depth, slide);
            let ev = eval(&doc);
            assert!(ev.node_error(node).is_none(), "{depth}, {slide:?}");
        }
    }
    let (doc, node) = disc(0.0, [0.5, 0.0]);
    let ev = eval(&doc);
    let kind = &ev.node_error(node).expect("it refuses").kind;
    assert!(
        matches!(kind, NodeErrorKind::Extrude(E::DegenerateExtrusion)),
        "{kind:?}"
    );
    let said = kind.to_string();
    assert!(said.contains("no definite depth"), "{said}");
}

fn set(doc: ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let var = doc.var_named(name).expect("declared").into();
    let value = FreeValue::Continuous(value);
    fixture::step(doc, DocEdit::SetVarValue { var, value }).0
}

fn write(doc: ProfileDoc, node: RecipeNodeId, slot: SlotId, value: Formula) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node,
        slot,
        value: value.into(),
        fresh: Vec::new(),
    };
    fixture::step(doc, edit).0
}

/// **A slide passing through zero renames nothing**, and moves the far
/// end alone.
#[test]
fn a_slide_through_zero_keeps_every_name() {
    for depth in [1.5, -1.5] {
        let doc = declare(empty(), "s", Dimension::Length, 0.0);
        let slide = [
            named("s", Dimension::Length),
            Formula::zero(Dimension::Length),
        ];
        let (doc, node) = leaning(doc, None, len(depth), slide);
        let read = |s: f64| {
            let ev = eval(&set(doc.clone(), "s", s));
            (
                all_faces(&ev, node),
                all_edges(&ev, node),
                all_vertices(&ev, node),
                corners(&ev, node),
            )
        };
        let (faces, edges, names, still) = read(0.0);
        for s in [-0.75, 1e-13, 1e-8, 0.75, 30.0, 0.0] {
            let (f, e, v, at) = read(s);
            assert_eq!((&f, &e, &v), (&faces, &edges, &names), "at {s}");
            for (p, q) in at.iter().zip(&still) {
                let by = if q[2] == 0.0 { 0.0 } else { s };
                let off = (p[0] - q[0] - by).abs() + (p[1] - q[1]).abs() + (p[2] - q[2]).abs();
                assert!(off < 1e-12, "at {s}: {p:?} from {q:?}");
            }
        }
    }
}

/// **A disc's slide passing through zero keeps its body's cells and names, and
/// at zero is the straight extrude, bit for bit**, though a variable states it.
/// What changes there is the kind that stores the wall: circular within ε of
/// upright, where a circular cylinder holds the wall and its rims, and elliptic
/// past it.
#[test]
fn a_discs_slide_through_zero_is_the_straight_disc_there() {
    use geom::SurfaceKind::{Cylinder, EllipticCylinder};
    let zero = || Formula::zero(Dimension::Length);
    for depth in [1.0, -1.0] {
        let doc = declare(empty(), "s", Dimension::Length, 0.0);
        let (doc, node) = disc_slid(doc, depth, [named("s", Dimension::Length), zero()]);
        let read = |doc: &ProfileDoc, node| {
            let ev = eval(doc);
            let names = (
                all_faces(&ev, node),
                all_edges(&ev, node),
                all_vertices(&ev, node),
            );
            let built = ev.value(node).expect("it builds");
            let body = built.payload.output_body(0).expect("one body").body();
            let surfaces: Vec<_> = body
                .faces()
                .map(|(f, _)| body.face_surface(f).unwrap().clone())
                .collect();
            let points: Vec<_> = body
                .vertices()
                .map(|(_, v)| *body.get_point(v.point).unwrap())
                .collect();
            let round = surfaces.iter().any(|s| s.kind() == Cylinder);
            let oval = surfaces.iter().any(|s| s.kind() == EllipticCylinder);
            (names, format!("{surfaces:?} {points:?}"), (round, oval))
        };
        let (names, still, form) = read(&doc, node);
        assert_eq!(form, (true, false), "upright");
        let (straight, at) = disc(depth, [0.0, 0.0]);
        assert_eq!(still, read(&straight, at).1, "the straight disc's body");
        for s in [-0.75, -1e-3, 1e-3, 0.75, 0.0] {
            let (n, body, form) = read(&set(doc.clone(), "s", s), node);
            assert_eq!(n, names, "at {s}");
            assert_eq!(form, (s == 0.0, s != 0.0), "at {s}");
            assert_eq!(body == still, s == 0.0, "at {s}");
        }
    }
}

/// **A slide's derivative through the wiring is its difference**, at a
/// slide of zero and off it, for a boss and a pocket's tool, one variable
/// on both axes.
#[test]
fn a_slides_derivative_is_its_difference() {
    let s = || named("s", Dimension::Length);
    for (depth, s0) in [(1.5, 0.0), (-1.5, 0.0), (1.5, 0.6), (-1.5, -0.6)] {
        let twice = Formula::add(s(), s()).unwrap();
        let doc = declare(empty(), "s", Dimension::Length, s0);
        let (doc, node) = leaning(doc, None, len(depth), [s(), twice]);
        let opts = EvalOptions {
            seeding: Seeding::one(doc.var_named("s").unwrap()),
            ..EvalOptions::default()
        };
        let seeded = editor_core::test_support::evaluate_any::<Dual64>(
            &doc,
            None,
            &CancelToken::new(),
            &opts,
            Tol::witness(),
        );
        let h = 1e-4;
        let [up, down] = [h, -h].map(|h| eval(&set(doc.clone(), "s", s0 + h)));
        for v in all_vertices(&up, node) {
            let [a, b] = [&up, &down].map(|ev| vertex_position(ev, node, &v).unwrap().to_array());
            let p = vertex_position(&seeded, node, &v).unwrap().to_array();
            for k in 0..3 {
                let due = (a[k] - b[k]) / (2.0 * h);
                let got = p[k].deriv;
                assert!((got - due).abs() < 1e-9, "{depth} {s0}: {got} for {due}");
            }
        }
    }
}

/// **A slide takes a length**, and a save from before it refuses, saying
/// to write it again.
#[test]
fn a_slide_refuses_an_angle_and_a_save_without_one() {
    let (doc, node) = leaning(empty(), None, len(1.0), editor_core::straight());
    for axis in [SketchAxis::X, SketchAxis::Y] {
        let edit = DocEdit::SetParam {
            node,
            slot: SlotId::Slide(axis),
            value: Formula::literal(0.2, Dimension::Angle).unwrap().into(),
            fresh: Vec::new(),
        };
        let refused = doc
            .apply(&edit, Tol::witness())
            .expect_err("an angle is no slide")
            .to_string();
        assert!(refused.contains("needs a length expression"), "{refused}");
    }
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let slide = text.find("\"slide\"").expect("a slide is saved");
    let at = text[..slide].rfind(',').unwrap();
    let end = slide + text[slide..].find(']').unwrap() + 1;
    let old = format!("{}{}", &text[..at], &text[end..]);
    let said = editor_core::load(&old, Tol::witness())
        .expect_err("an older save refuses")
        .to_string();
    assert!(
        said.contains("missing field `slide`") && said.contains("regenerate the file"),
        "{said}"
    );
}

/// **A split and its inline keep each slide on its own axis**: the part a
/// leaning extrude is cut into leans it as it did, and inlined it is the
/// document's extrude again.
#[test]
fn a_split_and_its_inline_keep_each_slide_on_its_axis() {
    use fixture::resolver::{PartStore, with_resolver};
    let by = [0.5, -0.25, 1.5];
    let (doc, node) = leaning(empty(), None, len(by[2]), len2([by[0], by[1]]));
    let (doc, _) = fixture::place(doc, node);
    let read = |doc: &ProfileDoc| {
        doc.ids().iter().find_map(|&id| {
            let by = extrude_translation(doc.node(id)?, doc.nominal_env())?;
            Some(by.to_array())
        })
    };
    let cut = std::collections::BTreeSet::from_iter(doc.ids().iter().copied());
    let id = editor_core::DocumentId::derive("a-leaning-extrudes-part");
    let out = fixture::split_world(&doc, &cut, id, Tol::witness(), None).expect("it splits");
    assert_eq!(read(&out.part), Some(by), "the part's");
    let mut store = PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let resolver = with_resolver(store).resolver.unwrap();
    let back = editor_core::inline(&out.remainder, out.instance, &resolver, Tol::witness());
    assert_eq!(read(&back.expect("it inlines").doc), Some(by), "inlined");
}

/// A boss traced along a cylinder's wall, on the wall's own axis turned by
/// `turned`, `depth` high with its far end slid by `slide`: the proof of
/// its one tangency.
fn boss_slid(
    turned: impl FnOnce(Operand) -> Operand,
    depth: Formula,
    slide: [Formula; 2],
) -> Proof {
    let (doc, standing) = cylinder(crate::intent_s6_c_trace::RADIUS, None);
    let doc = declare(doc, "s", Dimension::Length, 0.0);
    let doc = declare(doc, "h", Dimension::Length, 0.25);
    let frame = turned(crate::intent_s6_d_tangency::off_the_wall(&doc, standing));
    let scene = crate::intent_s6_c_trace::boss_on(doc, standing, frame, boss_steps());
    let [x, y] = slide;
    let slots = [
        (SlotId::Distance, depth),
        (SlotId::Slide(SketchAxis::X), x),
        (SlotId::Slide(SketchAxis::Y), y),
    ];
    let doc = slots.into_iter().fold(scene.doc, |doc, (slot, value)| {
        write(doc, scene.boss, slot, value)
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
    let as_read = |frame| frame;
    let high = || len(BOSS_H);
    let zero = || Formula::zero(Dimension::Length);
    let s = || named("s", Dimension::Length);
    let straight = boss_slid(as_read, high(), editor_core::straight());
    assert!(proven(&straight), "{straight:?}");
    let across = boss_slid(as_read, high(), [zero(), s()]);
    assert!(
        matches!(&across, Proof::Unproven { recourse, .. } if *recourse != Recourse::ReadTheAxis),
        "slid across the wall by a variable: {across:?}"
    );
    let nothing = Formula::sub(s(), s()).unwrap();
    let same = boss_slid(as_read, high(), [zero(), nothing]);
    assert!(by_its_heading(&same), "{same:?}");
}

/// **A wall that leans back along its traced face's axis is tangent for
/// every depth**: the boss drawn on the wall's frame turned an eighth of a
/// turn about its own x, or its own y, and slid back by its depth `h`,
/// runs along the cylinder again, which the replay shows as an identity in
/// `h`. Slid the other way it runs across it.
///
/// Red where the heading's two slides are swapped, or their sign is lost.
#[test]
fn a_wall_that_leans_back_along_its_traced_face_proves_by_its_heading() {
    let zero = || Formula::zero(Dimension::Length);
    let h = || named("h", Dimension::Length);
    let turned = |about: PoseRole| {
        move |frame: Operand| {
            Operand::Pose(Box::new(PoseDef::Spin {
                pose: RoleRead::plain(frame.clone()),
                about: RoleRead::through(frame, about),
                by: Formula::turn_over(8).unwrap(),
            }))
        }
    };
    // The cylinder's axis in the turned sketch runs along `(0, 1, 1)`, or
    // `(−1, 0, 1)`.
    let about_x = boss_slid(turned(PoseRole::X), h(), [zero(), h()]);
    assert!(by_its_heading(&about_x), "about x: {about_x:?}");
    let back = [Formula::neg(h()).unwrap(), zero()];
    let about_y = boss_slid(turned(PoseRole::Y), h(), back);
    assert!(by_its_heading(&about_y), "about y: {about_y:?}");
}
