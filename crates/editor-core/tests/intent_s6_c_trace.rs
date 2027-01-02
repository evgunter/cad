//! **INTENT stage 6 PR C — a sketch continues tangent to a surface's
//! trace** (`docs/INTENT-STAGE6-SPEC.md` §4, as ruled on PR #6006): a
//! profile drawn on a frame of a body's space reads the trace of a face
//! of that space, runs to a crossing of it, and continues along its
//! tangent; every sweep of it stands in that space.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use crate::fixture::{self, len, len2, scl};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, Dimension, Distribution, DocEdit, DrawnOn, EvalOptions, Evaluation, Formula,
    FreeVar, LoopProgram, Node, NodeErrorKind, Operand, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, StableName, TraceCrossing, TracePassage, TraceSense,
    TraceStepFault, UnitSym, ValuePayload, VarDecl, VarName, all_faces, face_carrier_kind,
};
use geom::SurfaceKind;
use geom_core::Tol;
use topo::boolean::trace::TraceFault;

pub(crate) fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// The cylinder's radius, meters, as the boss scene of stage 6 A types
/// it (`corpus/boss_tangent_by_value.rs`).
pub(crate) const RADIUS: f64 = 0.5;

/// **The radius's half-width over a box: 0.1 mm on a 0.5 m radius**, a
/// tolerance at the part's scale. It was ε/4096 while the `Interval` half
/// of the dual row ran over the box; at the pair the `Sym` row holds to
/// about 1 mm and fails at about 4 mm (measured 2026-12-13). The dual row
/// binds no box (it seeds at a point); the width only declares the
/// radius's distribution, the same document as the `Sym` row's.
pub(crate) const RADIUS_HALF_WIDTH: f64 = 1.0e-4;
/// The cylinder's height.
const HEIGHT: f64 = 1.0;
/// The boss's reach along `x`, and its back wall.
const REACH: f64 = 1.0;
const BACK: f64 = -0.25;
/// The boss's height.
pub(crate) const BOSS_H: f64 = 0.5;

/// A document holding the free variable `r` at `radius`, and a cylinder
/// of radius `r` standing on its own xy plane: the document, the
/// cylinder.
pub(crate) fn cylinder(radius: f64, width: Option<f64>) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("s6c_cylinder", Tol::witness());
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new("r").expect("a name"),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: radius,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: width.map(|w| Distribution::Uniform { lo: -w, hi: w }),
            }),
        },
    );
    let (doc, disc) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(0.0), len(0.0)].into(),
                radius: r(),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(HEIGHT),
            slide: editor_core::straight(),
        },
    )
}

/// The cylinder's radius, read by name.
fn r() -> Formula {
    Formula::named(VarName::new("r").expect("a name"), Dimension::Length)
}

/// The name of `node`'s face on a carrier of `kind`.
pub(crate) fn face(ev: &Evaluation<f64>, node: RecipeNodeId, kind: SurfaceKind) -> StableName {
    all_faces(ev, node)
        .into_iter()
        .find(|n| face_carrier_kind(ev, node, n) == Ok(kind))
        .unwrap_or_else(|| panic!("a {kind:?} face"))
}

/// A frame read off `body`'s geometry, standing at its own origin.
fn frame_at_origin(doc: &ProfileDoc, body: RecipeNodeId) -> Operand {
    editor_core::test_support::frame_on(
        doc,
        &Operand::output(body, 0),
        &editor_core::Frame::IDENTITY,
        Tol::witness(),
    )
}

/// The boss's footprint, drawn on the cylinder's base and running onto
/// the trace of its wall: up from `(0, BACK)` until it leaves the disc,
/// then against the trace (its tangent there is `+x`) to `x = REACH`,
/// down to `BACK` and home.
pub(crate) fn boss_steps() -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, BACK]).into()),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first(TracePassage::Leave),
        }),
        ProgramStep::AlongTrace {
            sense: TraceSense::Against,
        },
        ProgramStep::LineTo(ProgramTarget::AtX(len(REACH))),
        ProgramStep::LineTo(ProgramTarget::Point(len2([REACH, BACK]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// The cylinder, and a boss drawn on its base tracing its wall:
/// `(doc, cylinder, boss profile, boss extrude)`.
pub(crate) fn traced_boss(
    radius: f64,
    width: Option<f64>,
    steps: Vec<ProgramStep<Formula>>,
) -> Scene {
    let (doc, cylinder) = cylinder(radius, width);
    let frame = frame_at_origin(&doc, cylinder);
    boss_on(doc, cylinder, frame, steps)
}

/// A boss drawn on `frame` tracing `cylinder`'s wall, extruded
/// `BOSS_H`.
pub(crate) fn boss_on(
    doc: ProfileDoc,
    cylinder: RecipeNodeId,
    frame: Operand,
    steps: Vec<ProgramStep<Formula>>,
) -> Scene {
    let ev = eval(&doc);
    let wall = face(&ev, cylinder, SurfaceKind::Cylinder);
    let (doc, footprint) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame,
                faces: vec![Operand::select(Operand::output(cylinder, 0), vec![wall])],
            }),
        }),
    );
    let (doc, boss) = fixture::insert(
        doc,
        Node::Extrude {
            profile: footprint.into(),
            distance: len(BOSS_H),
            slide: editor_core::straight(),
        },
    );
    Scene {
        doc,
        cylinder,
        footprint,
        boss,
    }
}

pub(crate) struct Scene {
    pub(crate) doc: ProfileDoc,
    pub(crate) cylinder: RecipeNodeId,
    pub(crate) footprint: RecipeNodeId,
    pub(crate) boss: RecipeNodeId,
}

/// `node`'s body where it stands in its space: each vertex.
fn vertices<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<[T; 3]> {
    let body = match &ev.value(node).expect("the node evaluated").payload {
        ValuePayload::Body(b) => fixture::in_space(b),
        other => panic!("expected a body, got {other:?}"),
    };
    body.vertices()
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(&body, v).expect("a live vertex");
            [p.x, p.y, p.z]
        })
        .collect()
}

/// The largest coordinate `axis` of `node`'s vertices.
pub(crate) fn max_at(ev: &Evaluation<f64>, node: RecipeNodeId, axis: usize) -> f64 {
    vertices(ev, node)
        .into_iter()
        .map(|p| p[axis])
        .fold(f64::NEG_INFINITY, f64::max)
}

fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-12, "{what}: {a} against {b}");
}

/// The trace's refusal at `node`.
fn trace_refusal(ev: &Evaluation<f64>, node: RecipeNodeId) -> editor_core::TraceRefusal {
    match ev.node_error(node).map(|e| &e.kind) {
        Some(NodeErrorKind::Trace(refusal)) => refusal.clone(),
        other => panic!("expected a trace refusal at {node:?}, got {other:?}"),
    }
}

/// **The boss runs onto the cylinder's trace and along its tangent**:
/// its wall stands at the cylinder's radius, in the cylinder's space,
/// and is the boss the value-typed scene types by hand.
#[test]
fn a_boss_drawn_on_the_cylinder_continues_tangent_to_its_wall() {
    let scene = traced_boss(RADIUS, None, boss_steps());
    let ev = eval(&scene.doc);
    assert!(
        ev.node_error(scene.footprint).is_none() && ev.node_error(scene.boss).is_none(),
        "the traced boss builds: {:?}",
        ev.node_error(scene.footprint)
            .or_else(|| ev.node_error(scene.boss))
            .map(|e| e.kind.to_string())
    );
    near(
        max_at(&ev, scene.boss, 1),
        RADIUS,
        "the boss's wall is at the radius",
    );
    near(max_at(&ev, scene.boss, 0), REACH, "the boss reaches REACH");
    near(
        max_at(&ev, scene.boss, 2),
        BOSS_H,
        "the boss stands on the base",
    );
    assert_eq!(
        scene.doc.node_space(scene.boss),
        scene.doc.node_space(scene.cylinder),
        "a sweep of a profile drawn on a frame is in the frame's space"
    );
}

/// **A moved radius moves the boss**: the trace is read again at every
/// evaluation, so the boss's wall follows the cylinder's.
#[test]
fn moving_the_cylinders_radius_moves_the_boss_with_it() {
    let scene = traced_boss(RADIUS, None, boss_steps());
    let (doc, _) = fixture::step(
        scene.doc,
        DocEdit::SetVarValue {
            var: VarName::new("r").expect("a name").into(),
            value: editor_core::FreeValue::Continuous(0.625),
        },
    );
    let ev = eval(&doc);
    near(
        max_at(&ev, scene.boss, 1),
        0.625,
        "the wall follows the radius",
    );
    near(
        max_at(&ev, scene.cylinder, 0),
        0.625,
        "the cylinder's radius",
    );
}

/// **The wall moves with the radius, to first order**: its derivative
/// by the radius is one at `Dual` (over a box,
/// [`the_traced_wall_reads_the_radius_atom_at_sym`]). The value-typed
/// boss's wall (stage 6 A) has derivative zero.
#[test]
fn the_traced_wall_moves_with_the_radius_at_dual() {
    use geom_core::Dual;
    let width = RADIUS_HALF_WIDTH;
    let scene = traced_boss(RADIUS, Some(width), boss_steps());
    let r = scene.doc.var_named("r").expect("the radius");

    let seeded = EvalOptions {
        seeding: editor_core::Seeding::one(r),
        ..EvalOptions::default()
    };
    let ev = editor_core::test_support::evaluate_bound::<Dual<f64>>(
        &scene.doc,
        None,
        &CancelToken::new(),
        &seeded,
        Tol::witness(),
    );
    assert!(
        ev.node_error(scene.boss).is_none(),
        "the boss builds at Dual: {:?}",
        ev.node_error(scene.boss).map(|e| e.kind.to_string())
    );
    let wall = vertices(&ev, scene.boss)
        .into_iter()
        .map(|p| p[1])
        .max_by(|a, b| a.value.total_cmp(&b.value))
        .expect("vertices");
    near(wall.value, RADIUS, "the wall at the radius");
    near(
        wall.deriv,
        1.0,
        "the wall moves one for one with the radius",
    );
}

/// **The wall is the radius at `Sym` too**: over a box on the radius,
/// the boss's wall's symbolic form reads the radius's own atom (the
/// cylinder's wall, `1/2 + ?r`), so the trace is read in the shape's
/// algebra at the symbolic tier, not frozen at the nominal; and its
/// interval encloses the box.
#[test]
fn the_traced_wall_reads_the_radius_atom_at_sym() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Sym};
    let width = RADIUS_HALF_WIDTH;
    let scene = traced_boss(RADIUS, Some(width), boss_steps());
    let boxed = EvalOptions {
        param_box: Some(std::sync::Arc::new(editor_core::analysis::ParamBox::of(
            &editor_core::analysis::analyzed_box(
                &scene.doc,
                &editor_core::analysis::AnalysisPolicy::default(),
            ),
        ))),
        ..EvalOptions::default()
    };
    let budget = geom_core::SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    let (forms, _) = geom_core::sym::with_session(budget, || {
        let ev = evaluate::<Sym<Interval>>(
            &scene.doc,
            None,
            &CancelToken::new(),
            &boxed,
            Tol::witness(),
        );
        assert!(
            ev.node_error(scene.boss).is_none(),
            "the boss builds at Sym: {:?}",
            ev.node_error(scene.boss).map(|e| e.kind.to_string())
        );
        let highest = |node, axis: usize| {
            vertices(&ev, node)
                .into_iter()
                .map(|p| p[axis])
                .max_by(|a, b| a.value().hi().total_cmp(&b.value().hi()))
                .expect("vertices")
        };
        let wall = highest(scene.boss, 1);
        let rim = highest(scene.cylinder, 0);
        (
            wall.value(),
            geom_core::sym::report::render_of(wall.node()).expect("the wall's form"),
            geom_core::sym::report::render_of(rim.node()).expect("the rim's form"),
        )
    });
    let (wall, wall_form, rim_form) = forms;
    assert!(
        wall.lo() <= RADIUS - width * 0.99 && wall.hi() >= RADIUS + width * 0.99,
        "the wall encloses the radius's box: {wall:?}"
    );
    let atoms = |form: &str| -> std::collections::BTreeSet<String> {
        form.split("?#")
            .skip(1)
            .map(|rest| rest.chars().take_while(char::is_ascii_hexdigit).collect())
            .collect()
    };
    let radius = atoms(&rim_form);
    assert_eq!(
        radius.len(),
        1,
        "the rim reads the radius alone: {rim_form}"
    );
    assert_eq!(
        atoms(&wall_form),
        radius,
        "the wall reads the radius's atom: {wall_form}"
    );
}

/// **A written coordinate reads no trace**: a free profile runs
/// `line_to(AtX(1))` along its director and builds, its leg ending at
/// `x = 1`.
#[test]
fn a_free_profile_runs_to_a_written_coordinate() {
    let doc = ProfileDoc::empty_derived("s6c_free_at_x", Tol::witness());
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::Toward {
                    dx: scl(1.0),
                    dy: scl(1.0),
                },
                ProgramStep::LineTo(ProgramTarget::AtX(len(1.0))),
                ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]).into())),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let ev = eval(&doc);
    assert!(
        ev.node_error(profile).is_none(),
        "a free profile reaches a written x: {:?}",
        ev.node_error(profile).map(|e| e.kind.to_string())
    );
    near(
        swept_max(doc.clone(), profile, 0),
        1.0,
        "the leg ends at x = 1",
    );
    near(
        swept_max(doc, profile, 1),
        1.0,
        "and at y = 1, along (1, 1)",
    );

    // It reads no prefix either, so a form previewing the loop outside an
    // evaluation reads the leg as the evaluation does.
    let written = vec![LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(1.0),
        },
        ProgramStep::LineTo(ProgramTarget::AtX(len(1.0))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])];
    let loops = editor_core::resolve_written_loops(&written, Tol::witness())
        .expect("a preview reads the leg");
    assert!(
        matches!(
            loops[0][2],
            profile::Step::LineToCoordinate {
                axis: profile::CoordinateAxis::X,
                at: 1.0,
            }
        ),
        "{:?}",
        loops[0][2]
    );
}

/// **A nearly level leg runs to a written height**, and ends where the
/// same corner typed as a point does: 1 cm long, its rise so small that
/// the heading's lean over it is under ε.
#[test]
fn a_nearly_level_leg_runs_to_a_written_height() {
    let slope = (Tol::witness().eps() / 0.02).sqrt();
    let rise = 0.01 * slope;
    let ends = [
        ProgramTarget::AtY(len(rise)),
        ProgramTarget::Point(len2([0.01, rise]).into()),
    ]
    .map(|target| {
        let doc = ProfileDoc::empty_derived("s6c_level_leg", Tol::witness());
        let (doc, profile) = fixture::insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(vec![
                    ProgramStep::Start(len2([0.0, 0.0]).into()),
                    ProgramStep::Toward {
                        dx: scl(1.0),
                        dy: scl(slope),
                    },
                    ProgramStep::LineTo(target),
                    ProgramStep::LineTo(ProgramTarget::Point(len2([0.005, 0.01]).into())),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])],
                ids: Vec::new(),
                on: None,
            }),
        );
        swept_max(doc, profile, 0)
    });
    near(ends[0], 0.01, "the leg ends 1 cm along");
    near(ends[0], ends[1], "where the typed corner is");
}

/// **A loft's first section may be drawn; a later one may not**: a
/// loft from a boss drawn on the cylinder's top, its frame turned so
/// sketch `x` runs along world `y` and sketch `y` along world `-x`,
/// stands in the frame — from the top up one, its far side at the
/// wall's trace `x = -1/2` — and in the cylinder's space. One whose
/// later section is drawn refuses typed: a later section stands where
/// the loft's station carries the first's plane, which a frame of its
/// own would contradict.
#[test]
fn a_lofts_first_section_stands_in_its_frame_and_a_later_one_refuses() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let wall = face(&ev, cylinder, SurfaceKind::Cylinder);
    let top =
        editor_core::test_support::axes_at([0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    let (doc, drawn) = drawn_on(doc, cylinder, &top, wall, boss_steps());
    let (doc, quad) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, -0.25), (0.0, 0.25), (0.5, 0.25), (0.5, -0.25)])
                    .expect("a quad"),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let loft = |first: RecipeNodeId, then: RecipeNodeId| Node::Loft {
        first: first.into(),
        then: vec![editor_core::LoftSection {
            id: None,
            profile: then.into(),
            station: vec![editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by: len(1.0),
            }],
        }],
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(1),
        first_id: None,
    };
    let (framed, lofted) = fixture::insert(doc.clone(), loft(drawn, quad));
    let ev = eval(&framed);
    assert!(
        ev.node_error(lofted).is_none(),
        "the loft builds: {:?}",
        ev.node_error(lofted).map(|e| e.kind.to_string())
    );
    let points = vertices(&ev, lofted);
    let span = |axis: usize| {
        points
            .iter()
            .map(|p| p[axis])
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            })
    };
    let (z_lo, z_hi) = span(2);
    near(z_lo, HEIGHT, "the loft starts on the top");
    near(z_hi, HEIGHT + 1.0, "and runs one up");
    near(span(0).0, -RADIUS, "its far side is the wall's trace");
    assert_eq!(
        framed.node_space(lofted),
        framed.node_space(cylinder),
        "the loft is in the cylinder's space"
    );

    let (later, lofted) = fixture::insert(doc, loft(quad, drawn));
    let ev = eval(&later);
    assert!(
        matches!(
            ev.node_error(lofted).map(|e| &e.kind),
            Some(&NodeErrorKind::WrongOperand {
                input,
                expected: "free profile",
                found: "drawn profile",
            }) if input == drawn
        ),
        "a later section may not be drawn: {:?}",
        ev.node_error(lofted).map(|e| e.kind.to_string())
    );
}

/// **The union glues the constructed tangency**: the boss's wall and
/// the cylinder's meet in one `SurfaceTangent` row at `TangentWitness`.
/// This frame's `z` is read off a rim, which no statement the door reads
/// makes the wall's axis; the replay reads the wall's axis along the
/// sketch's `z` for every value, so the door proves it by the symbolic
/// tier (`intent_s6_d_tangency` walks the heading's cases).
#[test]
fn the_union_records_the_constructed_tangency_proven_by_its_heading() {
    use editor_core::coincide::{self, Proof, Rung};
    let scene = traced_boss(RADIUS, None, boss_steps());
    let (doc, union) = fixture::insert(
        scene.doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![scene.cylinder.into(), scene.boss.into()]),
        },
    );
    let ev = eval(&doc);
    assert!(
        ev.node_error(union).is_none(),
        "the union builds: {:?}",
        ev.node_error(union).map(|e| e.kind.to_string())
    );
    let rows = &ev.value(union).expect("the union").coincidences;
    let proofs = coincide::prove(
        &doc,
        &[(union, &rows[..])],
        None,
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door");
    let tangent: Vec<_> = rows
        .iter()
        .zip(&proofs[0])
        .filter(|(row, _)| row.relation == topo::Relation::SurfaceTangent)
        .collect();
    assert_eq!(tangent.len(), 1, "one tangency: {rows:?}");
    let (row, proof) = tangent[0];
    assert_eq!(row.site, topo::DecisionSite::TangentWitness);
    assert_eq!(
        *proof,
        Proof::Structural(Rung::MarginIdentity),
        "the frame is read off a rim"
    );
}

/// The sphere's radius, the cone's base height and its apex, as stage
/// 6 A's `cone_on_sphere` types them by hand.
const SPHERE_R: f64 = 1.25;
const BASE: f64 = -1.0;
const APEX: f64 = -1.5625;

/// A sphere of radius `SPHERE_R`, a half disc revolved about its own
/// `y`, and its revolve.
fn sphere() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("s6c_sphere", Tol::witness());
    let (doc, half) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, -SPHERE_R]).into()),
                ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([0.0, SPHERE_R]).into()),
                    b: scl(1.0),
                }),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        fixture::revolve_about(
            half,
            (0.0, 0.0),
            fixture::along_y(),
            fixture::ang(std::f64::consts::TAU),
        ),
    )
}

/// **Ev's cone on a sphere, constructed**: drawn on the plane through
/// the sphere's axis, the cone's base runs out along `y = BASE` until it
/// leaves the sphere, then back along the sphere's trace to the axis,
/// and revolves about it.
fn traced_cone() -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, BASE]).into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first(TracePassage::Leave),
        }),
        ProgramStep::AlongTrace {
            sense: TraceSense::Against,
        },
        ProgramStep::LineTo(ProgramTarget::AtX(len(0.0))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// A profile drawn on `body`'s own axes, tracing `face` of it, and
/// inserted: the document and the profile.
fn drawn_on(
    doc: ProfileDoc,
    body: RecipeNodeId,
    at: &editor_core::Frame,
    face: StableName,
    steps: Vec<ProgramStep<Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
    let frame =
        editor_core::test_support::frame_on(&doc, &Operand::output(body, 0), at, Tol::witness());
    fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame,
                faces: vec![Operand::select(Operand::output(body, 0), vec![face])],
            }),
        }),
    )
}

/// **The cone builds tangent to the sphere along its base rim**, and
/// its union with the sphere refuses where the value-typed cone's does
/// (stage 6 A): the boolean has no closed-form arm for the pair
/// (`work/germ/`, cone × sphere), or, where the cone's roots read the
/// rim's touch in the band's gap, escalates there, at the rim and the
/// face (`CurvedPierceEscalated`).
#[test]
fn a_cone_drawn_on_a_sphere_runs_tangent_to_it_along_its_rim() {
    let (doc, sphere) = sphere();
    let ev = eval(&doc);
    let wall = face(&ev, sphere, SurfaceKind::Sphere);
    let (doc, section) = drawn_on(
        doc,
        sphere,
        &editor_core::Frame::IDENTITY,
        wall,
        traced_cone(),
    );
    let (doc, cone) = fixture::insert(
        doc,
        fixture::revolve_about(
            section,
            (0.0, 0.0),
            fixture::along_y(),
            fixture::ang(std::f64::consts::TAU),
        ),
    );
    let ev = eval(&doc);
    assert!(
        ev.node_error(cone).is_none(),
        "the cone builds: {:?}",
        ev.node_error(cone).map(|e| e.kind.to_string())
    );
    // The apex on the axis where the hand-typed scene puts it, and the
    // rim on the sphere: the generator from one to the other passes
    // the centre at the sphere's radius.
    let points = vertices(&ev, cone);
    let apex = points
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .expect("an apex");
    near(apex[1], APEX, "the apex where the tangent meets the axis");
    let rim = points
        .iter()
        .max_by(|a, b| a[0].total_cmp(&b[0]))
        .expect("a rim vertex");
    let along = [rim[0] - apex[0], rim[1] - apex[1], rim[2] - apex[2]];
    let to_centre = [-apex[0], -apex[1], -apex[2]];
    let cross = [
        along[1] * to_centre[2] - along[2] * to_centre[1],
        along[2] * to_centre[0] - along[0] * to_centre[2],
        along[0] * to_centre[1] - along[1] * to_centre[0],
    ];
    let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    near(
        norm(cross) / norm(along),
        SPHERE_R,
        "the generator's distance from the centre is the radius",
    );
    let (doc, union) = fixture::insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![
                Operand::output(sphere, 0).into(),
                Operand::output(cone, 0).into(),
            ]),
        },
    );
    let ev = eval(&doc);
    assert!(
        matches!(
            ev.node_error(union).map(|e| &e.kind),
            Some(NodeErrorKind::Boolean { error: e, .. })
                if matches!(
                    e.kind(),
                    topo::BooleanErrorKind::CurvedPierceUnsupported
                        | topo::BooleanErrorKind::CurvedPierceEscalated
                )
        ),
        "the cone × sphere union refuses as the hand-typed one does: {:?}",
        ev.node_error(union).map(|e| e.kind.to_string())
    );
}

/// **A leg that does not reach its written coordinate is refused by the
/// profile's own replay, at its step.**
#[test]
fn a_leg_that_misses_its_coordinate_refuses_at_its_step() {
    use profile::PathErrorKind as K;
    let tol = Tol::witness();
    let mid = tol.eps() * (1.0 + tol.k()) / 2.0;
    let sine = (REACH - mid) / geom_core::tolerance::SESSION_BOX_DIAGONAL;
    let edge = sine / (1.0 - sine * sine).sqrt();
    let x = || ProgramTarget::AtX(len(REACH));
    for (what, lean, target, kind) in [
        ("level with it", 0.0, x(), K::CoordinateUnreached),
        ("a few eps toward it", mid, x(), K::CoordinateUnreached),
        ("away from it", -1.0, x(), K::CoordinateUnreached),
        ("toward it at the box's reach", edge, x(), K::Escalated),
        (
            "on it already",
            0.0,
            ProgramTarget::AtY(len(BACK)),
            K::CoordinateAtDeparture,
        ),
    ] {
        let steps = vec![
            ProgramStep::Start(len2([0.0, BACK]).into()),
            ProgramStep::Toward {
                dx: scl(lean),
                dy: scl(1.0),
            },
            ProgramStep::LineTo(target),
            ProgramStep::LineTo(ProgramTarget::Point(len2([REACH, BACK]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ];
        let doc = ProfileDoc::empty_derived("s6c_missed_coordinate", tol);
        let (doc, drawn) = fixture::insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps)],
                ids: Vec::new(),
                on: None,
            }),
        );
        let ev = eval(&doc);
        let Some(NodeErrorKind::ProfileReplay {
            loop_: 0, error, ..
        }) = ev.node_error(drawn).map(|e| &e.kind)
        else {
            panic!("{what}: {:?}", ev.node_error(drawn))
        };
        assert_eq!(error.step(), 2, "{what}: {error}");
        assert!(
            matches!(&error.kind, profile::ReplayErrorKind::Path(e) if e.kind() == kind),
            "{what}: {error}"
        );
    }
}

/// **Each refusal names its step and its face**, at the scalar that
/// decides it.
#[test]
fn a_step_reading_a_trace_refuses_typed() {
    use TraceStepFault as F;
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let on = |passage, nth| {
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing { passage, nth },
        })
    };
    let closing = |mut steps: Vec<ProgramStep<Formula>>| {
        steps.extend([
            ProgramStep::LineTo(ProgramTarget::Point(len2([REACH, BACK]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        steps
    };
    let start = || ProgramStep::Start(len2([0.0, BACK]).into());
    type Row = (&'static str, Vec<ProgramStep<Formula>>, u32, Option<u32>, F);
    let rows: Vec<Row> = vec![
        (
            "a second leave of a disc the line leaves once",
            closing(vec![start(), toward(0.0, 1.0), on(TracePassage::Leave, 2)]),
            2,
            Some(0),
            F::NoSuchCrossing {
                crossing: TraceCrossing {
                    passage: TracePassage::Leave,
                    nth: 2,
                },
                found: 1,
            },
        ),
        (
            "an entry the line, starting inside, never makes",
            closing(vec![start(), toward(0.0, 1.0), on(TracePassage::Enter, 1)]),
            2,
            Some(0),
            F::NoSuchCrossing {
                crossing: TraceCrossing::first(TracePassage::Enter),
                found: 0,
            },
        ),
        (
            "a line grazing the cylinder",
            closing(vec![
                ProgramStep::Start(len2([RADIUS, BACK]).into()),
                toward(0.0, 1.0),
                on(TracePassage::Leave, 1),
            ]),
            2,
            Some(0),
            F::Carrier(topo::boolean::trace::TraceFault::Grazing),
        ),
    ];
    for (what, steps, step, face_at, fault) in rows {
        let scene = traced_boss(RADIUS, None, steps);
        let ev = eval(&scene.doc);
        let refusal = trace_refusal(&ev, scene.footprint);
        assert_eq!(
            (refusal.loop_, refusal.step, refusal.face, &refusal.fault),
            (0, step, face_at, &fault),
            "{what}: {refusal}"
        );
    }
}

/// **A pen step out of order is held, and refuses when evaluated**, as a
/// trace refusal at its step: what it reads is a heading, a run or a piece
/// that an earlier step may yet be written to bind.
#[test]
fn a_pen_step_out_of_order_refuses_when_evaluated() {
    use TraceStepFault as F;
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let on = |passage, nth| {
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing { passage, nth },
        })
    };
    let closing = |mut steps: Vec<ProgramStep<Formula>>| {
        steps.extend([
            ProgramStep::LineTo(ProgramTarget::Point(len2([REACH, BACK]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        steps
    };
    let start = || ProgramStep::Start(len2([0.0, BACK]).into());
    type Row = (&'static str, Vec<ProgramStep<Formula>>, u32, Option<u32>, F);
    let rows: Vec<Row> = vec![
        (
            "a line to a crossing with no heading bound",
            closing(vec![start(), on(TracePassage::Leave, 1)]),
            1,
            None,
            F::NoHeading,
        ),
        (
            "a heading along a trace no piece ran onto",
            closing(vec![
                start(),
                toward(0.0, 1.0),
                ProgramStep::Line(len(0.5)),
                ProgramStep::AlongTrace {
                    sense: TraceSense::With,
                },
            ]),
            3,
            None,
            F::OffTrace,
        ),
        (
            "a trace target on a tangent arc",
            closing(vec![
                start(),
                toward(0.0, 1.0),
                ProgramStep::ArcTo(ProgramArcData::End {
                    target: ProgramTarget::OnTrace {
                        face: 0,
                        crossing: TraceCrossing::first(TracePassage::Leave),
                    },
                }),
            ]),
            2,
            None,
            F::NotARun,
        ),
        (
            "a trace target on an arc known by its end",
            closing(vec![
                start(),
                toward(0.0, 1.0),
                ProgramStep::ArcTo(editor_core::ProgramArcData::End {
                    target: ProgramTarget::OnTrace {
                        face: 0,
                        crossing: TraceCrossing::first(TracePassage::Leave),
                    },
                }),
            ]),
            2,
            None,
            F::NotARun,
        ),
        (
            "a direction bound on a fillet's arrival, which has no pen",
            closing(vec![
                start(),
                toward(1.0, 0.0),
                ProgramStep::Fillet(len(0.1)),
                toward(0.0, 1.0),
                ProgramStep::LineTo(ProgramTarget::OnTrace {
                    face: 0,
                    crossing: TraceCrossing::first(TracePassage::Leave),
                }),
            ]),
            4,
            None,
            F::NoPen,
        ),
    ];
    let (doc, cylinder) = cylinder(RADIUS, None);
    let wall = face(&eval(&doc), cylinder, SurfaceKind::Cylinder);
    for (what, steps, step, face_at, fault) in rows {
        let (doc, profile) = drawn_on(
            doc.clone(),
            cylinder,
            &editor_core::Frame::IDENTITY,
            wall.clone(),
            steps,
        );
        let refusal = trace_refusal(&eval(&doc), profile);
        assert_eq!(
            (refusal.loop_, refusal.step, refusal.face, &refusal.fault),
            (0, step, face_at, &fault),
            "{what}: {refusal}"
        );
    }
}

/// The door's refusal of a boss drawn on the cylinder's base with `steps`.
fn door_trace_refusal(steps: Vec<ProgramStep<Formula>>) -> editor_core::TraceRefusal {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let frame = frame_at_origin(&doc, cylinder);
    let wall = face(&eval(&doc), cylinder, SurfaceKind::Cylinder);
    let node = Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps)],
        ids: Vec::new(),
        on: Some(DrawnOn {
            frame,
            faces: vec![Operand::select(Operand::output(cylinder, 0), vec![wall])],
        }),
    });
    match fixture::insert_refused(&doc, node) {
        editor_core::EditError::ProfileProgramRefused { refusal, .. } => match *refusal {
            editor_core::ProgramRefusal::Trace(t) => t,
            other => panic!("expected a trace refusal at the door, got {other:?}"),
        },
        other => panic!("expected the profile door to refuse, got {other:?}"),
    }
}

/// **A trace of a face the profile does not trace refuses at the door**:
/// the step names a place in the profile's list that holds nothing, and
/// writing more steps gives it none.
#[test]
fn a_trace_of_a_face_not_traced_refuses_at_the_door() {
    let refusal = door_trace_refusal(vec![
        ProgramStep::Start(len2([0.0, BACK]).into()),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 1,
            crossing: TraceCrossing::first(TracePassage::Leave),
        }),
    ]);
    assert_eq!(
        (refusal.loop_, refusal.step, refusal.face, &refusal.fault),
        (0, 2, Some(1), &TraceStepFault::NoSuchFace { traced: 1 })
    );
}

/// **The refusals a document reaches beyond the table's**, each at its
/// step and face: a piece lying on the carrier (a frame in the cylinder's own
/// base, tracing that base), a heading whose reach of a written `x` the
/// band cannot call, and a face with no closed-form carrier (a twisted
/// loft's spline wall).
#[test]
fn the_carrier_and_the_band_refuse_typed() {
    use topo::boolean::trace::TraceFault;
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let leave = || {
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first(TracePassage::Leave),
        })
    };
    // On the carrier: the frame stands in the base's plane, so a piece
    // in it lies on the base; the top, parallel and off it, has no trace.
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let mut caps: Vec<(u32, Option<u32>, TraceStepFault)> = all_faces(&ev, cylinder)
        .into_iter()
        .filter(|n| face_carrier_kind(&ev, cylinder, n) == Ok(SurfaceKind::Plane))
        .map(|cap| {
            let (doc, profile) = drawn_on(
                doc.clone(),
                cylinder,
                &editor_core::Frame::IDENTITY,
                cap,
                boss_steps(),
            );
            let refusal = trace_refusal(&eval(&doc), profile);
            (refusal.step, refusal.face, refusal.fault)
        })
        .collect();
    caps.sort_by_key(|(_, _, fault)| matches!(fault, TraceStepFault::NoTrace));
    assert_eq!(
        caps,
        vec![
            (2, Some(0), TraceStepFault::Carrier(TraceFault::OnCarrier)),
            (2, Some(0), TraceStepFault::NoTrace),
        ],
        "the base is under the piece, the top off its plane"
    );

    // No closed form: a loft twisted a half radian has spline walls.
    let doc = ProfileDoc::empty_derived("s6c_twisted", Tol::witness());
    let square = || {
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)])
                    .expect("a square"),
            ],
            ids: Vec::new(),
            on: None,
        })
    };
    let (doc, first) = fixture::insert(doc, square());
    let (doc, then) = fixture::insert(doc, square());
    let (doc, twisted) = fixture::insert(
        doc,
        Node::Loft {
            first: first.into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: then.into(),
                station: vec![
                    editor_core::StationMove::Spin {
                        about: editor_core::Axis3::Z,
                        by: fixture::ang(0.5),
                    },
                    editor_core::StationMove::Slide {
                        along: editor_core::Axis3::Z,
                        by: len(1.0),
                    },
                ],
            }],
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    let ev = eval(&doc);
    let spline = face(&ev, twisted, SurfaceKind::Nurbs);
    let half_up =
        editor_core::test_support::axes_at([0.0, 0.0, 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, profile) = drawn_on(
        doc,
        twisted,
        &half_up,
        spline,
        vec![
            ProgramStep::Start(len2([0.0, 0.0]).into()),
            toward(1.0, 0.0),
            leave(),
            ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 1.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let refusal = trace_refusal(&eval(&doc), profile);
    assert_eq!(
        (refusal.step, refusal.face, &refusal.fault),
        (
            2,
            Some(0),
            &TraceStepFault::Carrier(TraceFault::Unsupported {
                carrier: SurfaceKind::Nurbs
            })
        ),
        "{refusal}"
    );
}

/// A line from `pen` along the sketch's `x` onto the first crossing of
/// the traced face, closed back through a point off it.
fn line_onto(pen: [f64; 2], passage: TracePassage) -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2(pen).into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first(passage),
        }),
        ProgramStep::LineTo(ProgramTarget::Point(len2([pen[0], pen[1] + 1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// `body`'s planar face at the least height along the world's `z`.
fn base_of(doc: &ProfileDoc, body: RecipeNodeId) -> StableName {
    let ev = eval(doc);
    all_faces(&ev, body)
        .into_iter()
        .filter(|n| face_carrier_kind(&ev, body, n) == Ok(SurfaceKind::Plane))
        .find(|cap| {
            let (doc, profile) = drawn_on(
                doc.clone(),
                body,
                &editor_core::Frame::IDENTITY,
                cap.clone(),
                boss_steps(),
            );
            trace_refusal(&eval(&doc), profile).fault
                == TraceStepFault::Carrier(TraceFault::OnCarrier)
        })
        .expect("the base, on the plane it is drawn on")
}

/// **A plane barely leant is traced from any origin**, by a line and by
/// an arc. A frame leant `√(2.5ε)` stands `0.2` of that lean above the
/// cylinder's base and cuts it in a line `0.2` along; the same plane,
/// stated from an origin slid along that line, cuts it in the same line,
/// and a sketch on either runs onto it.
///
/// *Breaks if* the lean is levered at the distance to the base's stored
/// origin, where it is half of ε and the plane is read as parallel.
#[test]
fn a_plane_barely_leant_is_traced_from_any_origin() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let base = base_of(&doc, cylinder);
    let lean = (2.5 * Tol::witness().eps()).sqrt();
    let (sin, cos) = lean.sin_cos();
    for slid in [0.0, 1.0, -300.0] {
        let at = editor_core::test_support::axes_at(
            [0.0, slid, 0.2 * lean],
            [cos, 0.0, -sin],
            [0.0, 1.0, 0.0],
        );
        for (piece, steps) in [
            ("line", line_onto([-0.25, -slid], TracePassage::Leave)),
            ("arc", arc_from([-0.25, -slid], [0.0, -slid])),
        ] {
            let (doc, profile) = drawn_on(doc.clone(), cylinder, &at, base.clone(), steps);
            let ev = eval(&doc);
            assert!(
                ev.node_error(profile).is_none(),
                "{piece}, slid {slid}: {:?}",
                ev.node_error(profile).map(|e| e.kind.to_string())
            );
            // The sweep runs along the leant normal, so its far end stands
            // the sweep's depth times `sin` past the profile's own.
            let x = swept_max(doc, profile, 0);
            assert!((x - 0.2).abs() < lean, "{piece}, slid {slid}: x = {x}");
        }
    }
}

/// **A sketch above a wall traces it**: the trace is the carrier's, past
/// the face's edges, so a frame a metre over the cylinder's top runs onto
/// its wall as one in its base does.
#[test]
fn a_sketch_above_a_wall_traces_it() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let wall = face(&eval(&doc), cylinder, SurfaceKind::Cylinder);
    let above = editor_core::test_support::axes_at(
        [0.0, 0.0, HEIGHT + 1.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
    );
    let (doc, profile) = drawn_on(doc, cylinder, &above, wall, boss_steps());
    let ev = eval(&doc);
    assert!(
        ev.node_error(profile).is_none(),
        "{:?}",
        ev.node_error(profile).map(|e| e.kind.to_string())
    );
    near(swept_max(doc, profile, 1), RADIUS, "the wall it runs onto");
}

/// **What a sketch beside a parallel face reads, by how far it stands
/// off**: a line and an arc on a plane `k·ε` over the cylinder's base.
/// Within ε both lie on it, in the band the piece's own reading escalates,
/// and past it the face has no trace.
#[test]
fn a_piece_beside_a_parallel_face_reads_its_distance_and_not_a_trace() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let base = base_of(&doc, cylinder);
    let eps = Tol::witness().eps();
    for k in [0.0, 0.5, 5.0, 20.0, 1e4] {
        let at = editor_core::test_support::axes_at(
            [0.0, 0.0, -k * eps],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        for (piece, steps) in [
            ("line", line_onto([-0.25, 0.0], TracePassage::Enter)),
            ("arc", arc_from([2.0, 0.0], [1.0, 0.0])),
        ] {
            let (doc, profile) = drawn_on(doc.clone(), cylinder, &at, base.clone(), steps);
            let refusal = trace_refusal(&eval(&doc), profile);
            println!("{k}ε off, {piece}: {refusal}");
            let read = match &refusal.fault {
                TraceStepFault::Carrier(TraceFault::OnCarrier) => "on",
                TraceStepFault::Carrier(TraceFault::Escalated(_)) => "in band",
                TraceStepFault::NoTrace => "no trace",
                _ => "another",
            };
            let want = match k {
                k if k <= 1.0 => "on",
                k if k <= 10.0 => "in band",
                _ => "no trace",
            };
            assert_eq!(read, want, "{k}ε off, {piece}: {refusal}");
        }
    }
}

/// **A frame whose plane misses the face has no trace**, and a profile
/// with a trace step drawn on no frame has none to read: the door
/// refuses it.
#[test]
fn no_plane_no_trace() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let wall = face(&ev, cylinder, SurfaceKind::Cylinder);
    // A plane along the axis, beyond the wall.
    let beyond = editor_core::test_support::axes_at(
        [2.0 * RADIUS, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    );
    let (doc, profile) = drawn_on(doc, cylinder, &beyond, wall, boss_steps());
    let ev = eval(&doc);
    let refusal = trace_refusal(&ev, profile);
    assert_eq!(
        (refusal.step, refusal.face, refusal.fault),
        (2, Some(0), TraceStepFault::NoTrace)
    );

    let free = Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(boss_steps())],
        ids: Vec::new(),
        on: None,
    });
    assert!(
        matches!(
            fixture::insert_refused(&doc, free),
            editor_core::EditError::ProfileProgramRefused { refusal, .. }
                if matches!(
                    &*refusal,
                    editor_core::ProgramRefusal::Trace(t) if t.fault == TraceStepFault::Undrawn
                )
        ),
        "a free profile reads no trace, refused at the door"
    );
}

/// **A piece running onto a cone's apex finds no tangent there.**
#[test]
fn a_crossing_at_a_cones_apex_has_no_tangent() {
    let (doc, sphere) = sphere();
    let ev = eval(&doc);
    let wall = face(&ev, sphere, SurfaceKind::Sphere);
    let (doc, section) = drawn_on(
        doc,
        sphere,
        &editor_core::Frame::IDENTITY,
        wall,
        traced_cone(),
    );
    let (doc, cone) = fixture::insert(
        doc,
        fixture::revolve_about(
            section,
            (0.0, 0.0),
            fixture::along_y(),
            fixture::ang(std::f64::consts::TAU),
        ),
    );
    let ev = eval(&doc);
    let side = face(&ev, cone, SurfaceKind::Cone);
    // Up the cone's axis, through its apex.
    let up = vec![
        ProgramStep::Start(len2([0.0, -2.0]).into()),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first(TracePassage::Enter),
        }),
        ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let (doc, profile) = drawn_on(doc, cone, &editor_core::Frame::IDENTITY, side, up);
    let ev = eval(&doc);
    let refusal = trace_refusal(&ev, profile);
    assert_eq!(
        (refusal.step, refusal.face, refusal.fault),
        (2, Some(0), TraceStepFault::NoTangent)
    );
}

/// **A line past a cone's apex finds no crossing; the face's own nappe
/// still finds its**: the triangle `(0,0)-(1,1)-(0,1)` revolved about
/// `y`, its cone face traced on the plane through its axis, where the
/// carrier's trace is the lines `y = ±x` and the face holds `y > 0`.
/// From `(−2, 1/2)` along `+x` the piece enters at `x = −1/2`; from
/// `(−2, −1/2)`, past the apex, it crosses only the nappe the face does
/// not hold, and finds no entry.
#[test]
fn a_line_past_a_cones_apex_finds_no_crossing() {
    let doc = ProfileDoc::empty_derived("s6c_apex_cone", Tol::witness());
    let (doc, triangle) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 1.0]).into())),
                ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 1.0]).into())),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, cone) = fixture::insert(
        doc,
        fixture::revolve_about(
            triangle,
            (0.0, 0.0),
            fixture::along_y(),
            fixture::ang(std::f64::consts::TAU),
        ),
    );
    let side = face(&eval(&doc), cone, SurfaceKind::Cone);
    let from = |y: f64| {
        vec![
            ProgramStep::Start(len2([-2.0, y]).into()),
            ProgramStep::Toward {
                dx: scl(1.0),
                dy: scl(0.0),
            },
            ProgramStep::LineTo(ProgramTarget::OnTrace {
                face: 0,
                crossing: TraceCrossing::first(TracePassage::Enter),
            }),
            ProgramStep::LineTo(ProgramTarget::Point(len2([-2.0, y + 0.5]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    // One evaluation reads both pieces, and the sweep of the one that
    // builds.
    let at = &editor_core::Frame::IDENTITY;
    let (doc, above) = drawn_on(doc, cone, at, side.clone(), from(0.5));
    let (doc, past) = drawn_on(doc, cone, at, side, from(-0.5));
    let (doc, swept) = fixture::insert(
        doc,
        Node::Extrude {
            profile: above.into(),
            distance: len(0.125),
            slide: editor_core::straight(),
        },
    );
    let ev = eval(&doc);
    assert!(
        ev.node_error(swept).is_none(),
        "the face's nappe: {:?}",
        ev.node_error(swept).map(|e| e.kind.to_string())
    );
    near(
        max_at(&ev, swept, 0),
        -0.5,
        "the entry above the apex, at x = -1/2",
    );
    let refusal = trace_refusal(&ev, past);
    assert_eq!(
        (refusal.step, refusal.face, refusal.fault),
        (
            2,
            Some(0),
            TraceStepFault::NoSuchCrossing {
                crossing: TraceCrossing::first(TracePassage::Enter),
                found: 0,
            }
        ),
        "past the apex, the phantom nappe"
    );
}

/// **A traced profile survives the wire**: saved and loaded, it is the
/// same document and builds the same boss.
#[test]
fn a_traced_profile_round_trips() {
    let scene = traced_boss(RADIUS, None, boss_steps());
    let text = editor_core::persist::save(&scene.doc, Tol::witness()).expect("saves");
    let loaded = editor_core::persist::load(&text, Tol::witness()).expect("loads");
    assert_eq!(loaded, scene.doc, "the same document");
    let ev = eval(&loaded);
    near(max_at(&ev, scene.boss, 1), RADIUS, "the same boss");
}

/// **The same boss typed by value stays where it was typed** when the
/// radius moves: only the traced boss follows the cylinder.
#[test]
fn a_boss_typed_by_value_stays_when_the_radius_moves() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let (doc, footprint) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, BACK),
            (REACH, BACK),
            (REACH, RADIUS),
            (0.0, RADIUS),
        ]])),
    );
    let (doc, boss) = fixture::insert(
        doc,
        Node::Extrude {
            profile: footprint.into(),
            distance: len(BOSS_H),
            slide: editor_core::straight(),
        },
    );
    let (doc, _) = fixture::step(
        doc,
        DocEdit::SetVarValue {
            var: VarName::new("r").expect("a name").into(),
            value: editor_core::FreeValue::Continuous(0.625),
        },
    );
    let ev = eval(&doc);
    near(max_at(&ev, cylinder, 0), 0.625, "the cylinder moved");
    near(max_at(&ev, boss, 1), RADIUS, "the typed wall did not");
}

/// The largest coordinate `axis` of `node`'s vertices, at `f64`, of a
/// profile's sweep `up` along its own `z`.
fn swept_max(doc: ProfileDoc, profile: RecipeNodeId, axis: usize) -> f64 {
    let (doc, swept) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.125),
            slide: editor_core::straight(),
        },
    );
    let ev = eval(&doc);
    assert!(
        ev.node_error(swept).is_none(),
        "the swept profile builds: {:?}",
        ev.node_error(swept).map(|e| e.kind.to_string())
    );
    max_at(&ev, swept, axis)
}

/// **An arc about a centre runs to a crossing**: from `(2, 0)` about
/// `(1, 0)` counter-clockwise, it enters the disc of the cylinder's
/// radius at `(1/8, √(1/4 − 1/64))`.
#[test]
fn an_arc_about_a_centre_runs_onto_the_trace() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let wall = face(&ev, cylinder, SurfaceKind::Cylinder);
    let steps = vec![
        ProgramStep::Start(len2([2.0, 0.0]).into()),
        ProgramStep::ArcTo(editor_core::ProgramArcData::Center {
            c: len2([1.0, 0.0]).into(),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::OnTrace {
                face: 0,
                crossing: TraceCrossing::first(TracePassage::Enter),
            },
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let (doc, profile) = drawn_on(doc, cylinder, &editor_core::Frame::IDENTITY, wall, steps);
    let ev = eval(&doc);
    assert!(
        ev.node_error(profile).is_none(),
        "{:?}",
        ev.node_error(profile)
    );
    let (doc, swept) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.125),
            slide: editor_core::straight(),
        },
    );
    let ev = eval(&doc);
    let corner = vertices(&ev, swept)
        .into_iter()
        .min_by(|a, b| a[0].total_cmp(&b[0]))
        .expect("vertices");
    near(corner[0], 0.125, "the arc's end x");
    near(corner[1], (0.25_f64 - 1.0 / 64.0).sqrt(), "the arc's end y");
}

/// **An arc whose pen stands on its centre refuses at its frame**:
/// about `(2, 0)` from `(2, 0)` its seam has no direction, which the
/// circle's frame decides before any radius is minted, and the trace
/// refuses typed at the arc's step (`TraceFault::Frame`, the seam
/// degenerate), in one sentence and one recourse.
#[test]
fn an_arc_from_its_own_centre_refuses_at_its_frame() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let wall = face(&ev, cylinder, SurfaceKind::Cylinder);
    let steps = arc_from([2.0, 0.0], [2.0, 0.0]);
    let (doc, profile) = drawn_on(doc, cylinder, &editor_core::Frame::IDENTITY, wall, steps);
    let refusal = trace_refusal(&eval(&doc), profile);
    assert!(
        matches!(
            &refusal.fault,
            TraceStepFault::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error: geom_core::UnitVec3Error::Degenerate,
            }))
        ),
        "{refusal}"
    );
    let said = refusal.fault.to_string();
    assert_eq!(said.matches("Recourse").count(), 1, "one recourse: {said}");
    assert!(said.contains("pen stands on its centre"), "{said}");
}

/// The steps of an arc about `centre` from `pen` onto the first entry
/// of the face's trace, closed back to the start.
fn arc_from(pen: [f64; 2], centre: [f64; 2]) -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2(pen).into()),
        ProgramStep::ArcTo(editor_core::ProgramArcData::Center {
            c: len2(centre).into(),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::OnTrace {
                face: 0,
                crossing: TraceCrossing::first(TracePassage::Enter),
            },
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// **An arc whose pen lies past the range from its centre refuses at
/// its frame**: about `(−1.7e308, 0)` from `(1.7e308, 0)` the drawn
/// radial is not finite, and about the origin from `(1.5e308, 0)` its
/// square is not, so the circle's frame refuses its seam
/// (`TraceFault::Frame`, a length not finite) before any radius is
/// minted, where `Circle::new` panicked; in one sentence and one
/// recourse.
#[test]
fn an_arc_past_the_range_refuses_at_its_frame() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let wall = face(&ev, cylinder, SurfaceKind::Cylinder);
    for (pen, centre) in [
        ([1.7e308, 0.0], [-1.7e308, 0.0]),
        ([1.5e308, 0.0], [0.0, 0.0]),
    ] {
        let (doc, profile) = drawn_on(
            doc.clone(),
            cylinder,
            &editor_core::Frame::IDENTITY,
            wall.clone(),
            arc_from(pen, centre),
        );
        let refusal = trace_refusal(&eval(&doc), profile);
        assert!(
            matches!(
                &refusal.fault,
                TraceStepFault::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                    axis: geom_core::OrthoAxis::V,
                    error: geom_core::UnitVec3Error::NonFiniteLength,
                }))
            ),
            "{refusal}"
        );
        let said = refusal.fault.to_string();
        assert_eq!(said.matches("Recourse").count(), 1, "one recourse: {said}");
        assert!(said.contains("not a finite length"), "{said}");
    }
}

/// **A line runs onto a planar face's trace**: the cylinder's top cap,
/// cut by a plane through its axis.
#[test]
fn a_line_runs_onto_a_planes_trace() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let ev = eval(&doc);
    let caps: Vec<StableName> = all_faces(&ev, cylinder)
        .into_iter()
        .filter(|n| face_carrier_kind(&ev, cylinder, n) == Ok(SurfaceKind::Plane))
        .collect();
    assert_eq!(caps.len(), 2, "two caps");
    // Sketch x along the world's x, sketch y up the axis; the line runs
    // up from below both caps. It enters the bottom cap's material and
    // leaves the top's, so a `leave` finds the top cap alone.
    let upright =
        editor_core::test_support::axes_at([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let up = || {
        vec![
            ProgramStep::Start(len2([0.25, -0.5]).into()),
            ProgramStep::Toward {
                dx: scl(0.0),
                dy: scl(1.0),
            },
            ProgramStep::LineTo(ProgramTarget::OnTrace {
                face: 0,
                crossing: TraceCrossing::first(TracePassage::Leave),
            }),
            ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.5]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let mut tops = Vec::new();
    for cap in caps {
        let (doc, profile) = drawn_on(doc.clone(), cylinder, &upright, cap, up());
        let ev = eval(&doc);
        match ev.node_error(profile) {
            None => tops.push(swept_max(doc, profile, 2)),
            Some(_) => assert_eq!(
                trace_refusal(&ev, profile).fault,
                TraceStepFault::NoSuchCrossing {
                    crossing: TraceCrossing::first(TracePassage::Leave),
                    found: 0,
                },
                "the bottom cap is entered, never left"
            ),
        }
    }
    assert_eq!(tops.len(), 1, "one cap is left: {tops:?}");
    near(tops[0], HEIGHT, "the line leaves the top cap at its height");
}

/// **A `tangent` binds the heading a line runs onto the trace along**,
/// and a line to a written point, or to the start, is a leg of its own
/// after any director: the wall traced is the one the side drawn in one
/// piece reaches.
#[test]
fn a_line_after_a_tangent_runs_along_it() {
    let leave = || {
        ProgramStep::LineTo(ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first(TracePassage::Leave),
        })
    };
    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()));
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    // Up from the entry in one side, then in three; and home by a leg
    // whose heading is written.
    let sides = [
        vec![leave()],
        vec![
            ProgramStep::Line(len(0.1)),
            ProgramStep::Tangent,
            to(0.0, 0.0),
            ProgramStep::Tangent,
            leave(),
        ],
    ];
    let mut heights = Vec::new();
    for side in sides {
        let mut steps = vec![
            ProgramStep::Start(len2([0.0, BACK]).into()),
            toward(0.0, 1.0),
        ];
        steps.extend(side);
        steps.extend([
            ProgramStep::AlongTrace {
                sense: TraceSense::Against,
            },
            ProgramStep::LineTo(ProgramTarget::AtX(len(REACH))),
            to(REACH, BACK),
            toward(-1.0, 0.0),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let scene = traced_boss(RADIUS, None, steps);
        let ev = eval(&scene.doc);
        assert!(
            ev.node_error(scene.boss).is_none(),
            "{:?}",
            ev.node_error(scene.boss)
        );
        heights.push(max_at(&ev, scene.boss, 1));
    }
    near(heights[1], heights[0], "the wall both sides reach");
    near(heights[0], RADIUS, "the traced wall");
}

/// **A line across a torus finds each crossing by its passage and its
/// place**, in the torus's midplane (its trace two circles about the
/// axis, of radii 3/2 and 5/2) and in a plane through its axis (Ev's:
/// two circles of radius 1/2 about `(±2, 0)`). From `(−3, 0)` along `+x`
/// the line enters at `−5/2`, leaves at `−3/2`, enters at `3/2` and
/// leaves at `5/2` in both, and enters no third time. The chain closes
/// behind the pen, at `(−3, 1)`, so the crossing alone is the profile's
/// largest `x`.
#[test]
fn a_line_across_a_torus_finds_each_crossing_in_either_plane() {
    let (doc, ring) = torus();
    let ev = eval(&doc);
    let tube = face(&ev, ring, SurfaceKind::Torus);
    let axial =
        editor_core::test_support::axes_at([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let across = |crossing| {
        vec![
            ProgramStep::Start(len2([-3.0, 0.0]).into()),
            ProgramStep::Toward {
                dx: scl(1.0),
                dy: scl(0.0),
            },
            ProgramStep::LineTo(ProgramTarget::OnTrace { face: 0, crossing }),
            ProgramStep::LineTo(ProgramTarget::Point(len2([-3.0, 1.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let nth = |passage, nth| TraceCrossing { passage, nth };
    for (plane, frame) in [("midplane", editor_core::Frame::IDENTITY), ("axial", axial)] {
        for (crossing, x) in [
            (nth(TracePassage::Enter, 1), -2.5),
            (nth(TracePassage::Leave, 1), -1.5),
            (nth(TracePassage::Enter, 2), 1.5),
            (nth(TracePassage::Leave, 2), 2.5),
        ] {
            let (doc, profile) =
                drawn_on(doc.clone(), ring, &frame, tube.clone(), across(crossing));
            near(
                swept_max(doc, profile, 0),
                x,
                &format!("{plane}: {crossing:?}"),
            );
        }
        let third = nth(TracePassage::Enter, 3);
        let (doc, profile) = drawn_on(doc.clone(), ring, &frame, tube.clone(), across(third));
        assert_eq!(
            trace_refusal(&eval(&doc), profile).fault,
            TraceStepFault::NoSuchCrossing {
                crossing: third,
                found: 2
            },
            "{plane}: the line enters twice"
        );
    }
}

/// **A traced face that vanishes is unresolved, typed**: the cylinder
/// recut as a square has no round wall, and the profile tracing it
/// refuses at its selection.
#[test]
fn a_vanished_traced_face_is_unresolved() {
    let scene = traced_boss(RADIUS, None, boss_steps());
    let disc = scene.doc.ids()[0];
    let (doc, _) = fixture::step(
        scene.doc,
        DocEdit::SetProgram {
            node: disc,
            loops: vec![
                LoopProgram::polygon([(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)])
                    .expect("a square"),
            ],
            ids: vec![vec![None; 5]],
            fresh: Vec::new(),
        },
    );
    let ev = eval(&doc);
    assert!(
        matches!(
            ev.node_error(scene.footprint).map(|e| &e.kind),
            Some(NodeErrorKind::SelectResolve { .. })
        ),
        "the traced face's selection is unresolved: {:?}",
        ev.node_error(scene.footprint).map(|e| e.kind.to_string())
    );
}

/// **A `SetProgram` that keeps a named step of a traced boss is
/// admitted**: the strand report compares what each program's
/// structure can draw (REFERENCES.md DM7), which reads no trace, so a
/// boss whose wall a shell names is rewritten with every step kept and
/// its far corner moved, and nothing refuses or strands. Red if the
/// report resolves the program outside an evaluation
/// (`TraceStepFault::Unevaluated`).
#[test]
fn a_traced_boss_rewritten_with_a_named_step_kept_is_admitted() {
    let scene = traced_boss(RADIUS, None, boss_steps());
    let Some(Node::Profile(program)) = scene.doc.node(scene.footprint) else {
        panic!("the footprint is a profile")
    };
    let keep = program.kept_in_place();
    let corner = program.ids[0][5];
    let wall = fixture::fname(
        scene.boss,
        editor_core::RoleSeg::Lateral(
            editor_core::ProfileEdgeRef::Piece {
                step: corner,
                role: editor_core::PieceRole::Leg,
                member: Vec::new(),
            }
            .into(),
        ),
    );
    let (doc, _shell) = fixture::insert(scene.doc, Node::shell(scene.boss, len(0.01), vec![wall]));
    let mut steps = boss_steps();
    steps[5] = ProgramStep::LineTo(ProgramTarget::Point(len2([REACH, 0.9 * BACK]).into()));
    let applied = doc
        .apply(
            &DocEdit::SetProgram {
                node: scene.footprint,
                loops: vec![LoopProgram::Chain(steps)],
                ids: keep,
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the reshaping reads no trace");
    assert_eq!(
        fixture::without_anonymous(&applied.maintenance),
        vec![],
        "a kept step's leg stays drawable, so nothing strands"
    );
}

/// **A traced boss that never closes is held, and unfinished when
/// evaluated**: its loop runs from the pen, and the walk takes the pen
/// steps as the verbs their trace lowering gives them. The `SetProgram`
/// drops the closing `line_to(Start)`. Red if the door refuses it, or
/// evaluation says another step.
#[test]
fn a_traced_boss_that_never_closes_is_held_as_unfinished() {
    let scene = traced_boss(RADIUS, None, boss_steps());
    let Some(Node::Profile(program)) = scene.doc.node(scene.footprint) else {
        panic!("the footprint is a profile")
    };
    let mut steps = boss_steps();
    steps.pop();
    let mut keep = program.kept_in_place();
    keep[0].pop();
    let applied = scene
        .doc
        .apply(
            &DocEdit::SetProgram {
                node: scene.footprint,
                loops: vec![LoopProgram::Chain(steps)],
                ids: keep,
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the door holds an outline that has not closed");
    let ev = eval(&applied.doc);
    let kind = fixture::own_failure(&ev, scene.footprint).map(|e| &e.kind);
    assert!(
        matches!(
            kind,
            Some(NodeErrorKind::ProfileReplay { loop_: 0, error, .. })
                if error.is_unfinished() && error.raised_at() == 6
        ),
        "the chain ends unclosed after its six steps: {kind:?}"
    );
}

/// **(f) A traced loop past the failing one is re-resolved aside.** Two
/// profiles on the cylinder's base, tracing its wall, each refused at
/// resolve by loop 0 (a circle reading a variable the document then
/// deletes). In one, loop 1 is the traced boss, which resolves once the
/// refusal re-resolves each loop (its pen walk crosses the trace); in
/// the twin, loop 1 is the same chain with its start reading the
/// deleted variable, so it resolves nothing. Same frame, same faces,
/// same refusal: the two nodes' logs must be equal. Red if the traced
/// loop's re-resolve logs its pen walk into the node's frame.
#[test]
fn a_resolve_refusal_re_resolves_a_traced_loop_past_it_aside() {
    use editor_core::WrittenLoop;
    let (doc, cylinder) = cylinder(RADIUS, None);
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new("hr").expect("a name"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.05)),
        },
    );
    let hr = || Formula::named(VarName::new("hr").expect("a name"), Dimension::Length);
    let frame = frame_at_origin(&doc, cylinder);
    let wall = face(&eval(&doc), cylinder, SurfaceKind::Cylinder);
    let faces = vec![Operand::select(Operand::output(cylinder, 0), vec![wall])];
    let circle = LoopProgram::Circle {
        centre: len2([3.0, 3.0]).into(),
        radius: hr(),
    };
    let mut unresolved_start = boss_steps();
    unresolved_start[0] = ProgramStep::Start([hr(), len(BACK)].into());
    let on = |chain: Vec<ProgramStep<Formula>>| {
        Node::Profile(ProfileProgram {
            loops: vec![circle.clone(), LoopProgram::Chain(chain)],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: frame.clone(),
                faces: faces.clone(),
            }),
        })
    };
    let (doc, traced) = fixture::insert(doc, on(boss_steps()));
    let (doc, twin) = fixture::insert(doc, on(unresolved_start));
    let var = doc.var_named("hr").expect("declared");
    let (doc, _) = fixture::step(doc, DocEdit::DeleteVar { var: var.into() });
    let ev = eval(&doc);
    let failed = |node| match crate::fixture::own_failure(&ev, node) {
        Some(err) => err.clone(),
        None => panic!(
            "the premise: {node:?} refuses at resolve, got {:?}",
            ev.stand(node)
        ),
    };
    let (traced_err, twin_err) = (failed(traced), failed(twin));
    println!("traced kind: {:?}", traced_err.kind);
    let written = ev
        .written(traced)
        .expect("the traced profile's loops are kept");
    assert!(
        matches!(
            written.loops[..],
            [WrittenLoop::Unresolved { .. }, WrittenLoop::Closed(_)]
        ),
        "the premise: the traced chain resolves and replays aside: {:?}",
        written.loops
    );
    let twin_written = ev.written(twin).expect("the twin's loops are kept");
    assert!(
        matches!(
            twin_written.loops[..],
            [
                WrittenLoop::Unresolved { .. },
                WrittenLoop::Unresolved { .. }
            ]
        ),
        "the premise: the twin's chain resolves nothing: {:?}",
        twin_written.loops
    );
    println!(
        "traced verdicts {} escalations {}; twin verdicts {} escalations {}",
        traced_err.verdicts.len(),
        traced_err.escalations.len(),
        twin_err.verdicts.len(),
        twin_err.escalations.len()
    );
    assert_eq!(
        (traced_err.verdicts.len(), traced_err.escalations.len()),
        (twin_err.verdicts.len(), twin_err.escalations.len()),
        "the traced loop's re-resolve logged into the node's frame"
    );
}

/// **A traced loop whose replay refuses still draws the legs before the
/// refusal** beside a loop that does not resolve, and is not named as one.
#[test]
fn review_11664_a_traced_loop_that_refuses_beside_an_unresolved_one() {
    let (doc, cylinder) = cylinder(RADIUS, None);
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new("hr").expect("a name"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.05)),
        },
    );
    let hr = Formula::named(VarName::new("hr").expect("a name"), Dimension::Length);
    let frame = frame_at_origin(&doc, cylinder);
    let wall = face(&eval(&doc), cylinder, SurfaceKind::Cylinder);
    let mut chain = boss_steps();
    chain.truncate(5);
    // Straight back over the leg before: an undeclared cusp.
    chain.push(ProgramStep::LineTo(ProgramTarget::Point(
        len2([REACH, BACK]).into(),
    )));
    chain.push(ProgramStep::LineTo(ProgramTarget::Point(
        len2([REACH, 0.0]).into(),
    )));
    chain.push(ProgramStep::Toward {
        dx: scl(0.0),
        dy: scl(1.0),
    });
    chain.push(ProgramStep::LineTo(ProgramTarget::OnTrace {
        face: 0,
        crossing: TraceCrossing::first(TracePassage::Leave),
    }));
    chain.push(ProgramStep::LineTo(ProgramTarget::Start));
    let node = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: len2([3.0, 3.0]).into(),
                radius: hr,
            },
            LoopProgram::Chain(chain),
        ],
        ids: Vec::new(),
        on: Some(DrawnOn {
            frame,
            faces: vec![Operand::select(Operand::output(cylinder, 0), vec![wall])],
        }),
    });
    let (doc, p) = fixture::insert(doc, node);
    let var = doc.var_named("hr").expect("declared");
    let (doc, _) = fixture::step(doc, DocEdit::DeleteVar { var: var.into() });
    let ev = eval(&doc);
    let written = ev.written(p).expect("kept");
    assert!(
        matches!(
            written.loops[..],
            [
                editor_core::WrittenLoop::Unresolved { .. },
                editor_core::WrittenLoop::Cut { drawn: Some(_), .. }
            ]
        ),
        "{:?}",
        written.loops
    );
    assert_eq!(written.named, [editor_core::eval::WrittenPlace::Stop(0)]);
}

/// **A traced piece builds wherever the same piece typed by value does**,
/// on a body its map has moved: the body stands `900` along the world's
/// `x`, its axis that way, and a sketch leant `1/met` over its wall meets
/// it `met` back, at the world's `900 − met`. The traced profile is drawn
/// however far that is: past the box, where the plane is shown to miss the
/// carrier, too. What refuses is the sweep, past the box from its sketch's
/// origin, and in the words the typed piece's is refused in.
///
/// *Breaks if* the miss is asked before the piece's crossings are read.
#[test]
fn a_trace_far_across_the_box_from_a_moved_body() {
    let (doc, seat) = cylinder(RADIUS, None);
    let across = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(seat, 0),
        &editor_core::test_support::axes_at([900.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        Tol::witness(),
    );
    let (doc, disc) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(0.0), len(0.0)].into(),
                radius: len(RADIUS),
            }],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: across,
                faces: Vec::new(),
            }),
        }),
    );
    let (doc, pin) = fixture::insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(HEIGHT),
            slide: editor_core::straight(),
        },
    );
    let wall = face(&eval(&doc), pin, SurfaceKind::Cylinder);
    for met in [100.0, 900.0, 990.0, 1500.0, 1700.0, 1750.0, 1850.0] {
        for back in [0.0, 950.0] {
            // The plane falls 1 over `met`, from its point `back` along it.
            let (s, c) = (1.0_f64 / met).atan().sin_cos();
            let up = 1.0 - back / met;
            let at = editor_core::test_support::axes_at(
                [0.0, RADIUS + up, -back],
                [0.0, -s, -c],
                [1.0, 0.0, 0.0],
            );
            let pen = (met - back) - 10.0;
            let traced = line_onto([pen, 0.0], TracePassage::Enter);
            let mut typed = traced.clone();
            typed[1] =
                ProgramStep::LineTo(ProgramTarget::Point(len2([(met - back) / c, 0.0]).into()));
            typed.remove(2);
            let refused = [traced, typed].map(|steps| {
                let (doc, profile) = drawn_on(doc.clone(), pin, &at, wall.clone(), steps);
                let (doc, swept) = fixture::insert(
                    doc,
                    Node::Extrude {
                        profile: profile.into(),
                        distance: len(0.125),
                        slide: editor_core::straight(),
                    },
                );
                let ev = eval(&doc);
                assert!(
                    ev.node_error(profile).is_none(),
                    "met {met} from {back}: {:?}",
                    ev.node_error(profile).map(|e| e.kind.to_string())
                );
                ev.node_error(swept).map(|e| e.kind.to_string())
            });
            assert_eq!(
                refused[0].is_none(),
                met - back < 1e3,
                "met {met} from {back}: {refused:?}"
            );
            let past = |r: &Option<String>| r.as_ref().map(|r| r.contains("session box"));
            assert_eq!(past(&refused[0]), past(&refused[1]), "{refused:?}");
            assert_ne!(past(&refused[0]), Some(false), "{refused:?}");
        }
    }
}

/// **A trace that is read asks no miss**: a profile that runs onto a
/// plane, a cylinder and a sphere has no `PlaneMisses` in its record, no
/// reading and no escalation, the plane barely leant among them, where the
/// miss's own reading is in the band. A piece that makes no crossing asks
/// it off the record, so its refusal keeps none either.
///
/// *Breaks if* the miss is decided on the log.
#[test]
fn a_trace_that_is_read_asks_no_miss() {
    let misses = topo::boolean::trace::TraceRead::PlaneMisses.erased();
    let lean = (2.5 * Tol::witness().eps()).sqrt();
    let (sin, cos) = lean.sin_cos();
    let (doc, pin) = cylinder(RADIUS, None);
    let wall = face(&eval(&doc), pin, SurfaceKind::Cylinder);
    let base = base_of(&doc, pin);
    let leant = editor_core::test_support::axes_at(
        [0.0, 0.0, 0.2 * lean],
        [cos, 0.0, -sin],
        [0.0, 1.0, 0.0],
    );
    let level = editor_core::Frame::IDENTITY;
    let across = line_onto([-0.25, 0.0], TracePassage::Leave);
    let (ball_doc, ball) = sphere();
    let round = face(&eval(&ball_doc), ball, SurfaceKind::Sphere);
    let onto_ball = line_onto([-3.0, 0.0], TracePassage::Enter);
    for (what, doc, body, at, face, steps) in [
        ("plane", &doc, pin, &leant, base, across.clone()),
        ("cylinder", &doc, pin, &level, wall, across),
        ("sphere", &ball_doc, ball, &level, round, onto_ball),
    ] {
        let (doc, profile) = drawn_on(doc.clone(), body, at, face, steps);
        let ev = eval(&doc);
        assert!(
            ev.node_error(profile).is_none(),
            "{what}: {:?}",
            ev.node_error(profile).map(|e| e.kind.to_string())
        );
        let log = &ev.value(profile).expect("built").verdicts;
        assert!(!log.is_empty(), "{what}: the trace decides its crossing");
        assert!(
            log.iter().all(|v| v.predicate != misses),
            "{what}: the miss is on the record"
        );
    }
}

/// A torus of ring 2 and tube 1/2 about the world's `z`.
fn torus() -> (ProfileDoc, RecipeNodeId) {
    fixture::insert(
        ProfileDoc::empty_derived("s6c_torus", Tol::witness()),
        Node::Tube {
            major_radius: len(2.0),
            window: editor_core::TubeWindow::Full,
            minor_radius: len(0.5),
        },
    )
}

/// **A piece in a plane past a carrier says that the plane misses it**,
/// whatever the piece's own reading makes of the gap: a line over the
/// carrier's highest point, one beside it, and an arc about that point, in
/// a plane from `20ε` past the carrier to a length past it. A line past a
/// torus reads a graze, or a sign in the band, thousands of ε past it (its
/// root count is read off a discriminant, which is no distance:
/// `work/germ/the-line-torus-ladders-band-is-scaled-to-the-ring-not-the-tube.md`),
/// and is told of the miss all the same. The marks of a display say it too.
///
/// *Breaks if* a graze or a reading in the band is given as the reason
/// before the miss is asked.
#[test]
fn a_piece_in_a_plane_past_a_carrier_says_the_plane_misses_it() {
    let eps = Tol::witness().eps();
    let (pin_doc, pin) = cylinder(RADIUS, None);
    let (ball_doc, ball) = sphere();
    let (ring_doc, ring) = torus();
    let base = base_of(&pin_doc, pin);
    let kind = |doc: &ProfileDoc, body, kind| face(&eval(doc), body, kind);
    // Each carrier's highest point along the frame's normal, and the frame.
    let level = |h: f64| {
        editor_core::test_support::axes_at([0.0, 0.0, h], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
    };
    let under = |h: f64| {
        editor_core::test_support::axes_at([0.0, 0.0, -h], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
    };
    let beside = |h: f64| {
        editor_core::test_support::axes_at([RADIUS + h, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
    };
    type At<'a> = &'a dyn Fn(f64) -> editor_core::Frame;
    let over_ball = |h: f64| level(SPHERE_R + h);
    let over_ring = |h: f64| level(0.5 + h);
    let faces: [(&str, &ProfileDoc, RecipeNodeId, StableName, At<'_>); 4] = [
        ("plane", &pin_doc, pin, base, &under),
        (
            "cylinder",
            &pin_doc,
            pin,
            kind(&pin_doc, pin, SurfaceKind::Cylinder),
            &beside,
        ),
        (
            "sphere",
            &ball_doc,
            ball,
            kind(&ball_doc, ball, SurfaceKind::Sphere),
            &over_ball,
        ),
        (
            "torus",
            &ring_doc,
            ring,
            kind(&ring_doc, ring, SurfaceKind::Torus),
            &over_ring,
        ),
    ];
    let mut told = Vec::new();
    for (name, doc, body, face, at) in &faces {
        for gap in [20.0 * eps, 1e2 * eps, 1e4 * eps, 1.0] {
            for (piece, steps) in [
                ("line over", line_onto([-3.0, 0.0], TracePassage::Enter)),
                ("line beside", line_onto([-3.0, 0.25], TracePassage::Enter)),
                ("arc", arc_from([2.0, 0.0], [0.0, 0.0])),
            ] {
                let (doc, profile) = drawn_on((*doc).clone(), *body, &at(gap), face.clone(), steps);
                let refusal = trace_refusal(&eval(&doc), profile);
                if refusal.fault != TraceStepFault::NoTrace {
                    told.push(format!("{name}, {gap:e} past, {piece}: {refusal}"));
                }
            }
        }
    }
    assert!(told.is_empty(), "{}", told.join("\n"));
}
