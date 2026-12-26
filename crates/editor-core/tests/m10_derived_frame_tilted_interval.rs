//! **A body placed on a pose whose AXES carry the parameter** — SYM-5's
//! second document class, and the one the item
//! `derived-frame-placement-freezes-on-the-symbolic-lane` was filed
//! on. `m10_derived_frame_interval`'s document is a pure
//! z-TRANSLATION: every normalised quantity in it is constant in the
//! parameter. Tilt the pose a boss rests on, so its AXES carry the
//! parameter, and the boss's placement carries a turn that is a
//! function of it.
//!
//! The rows that measured a profile lifted onto a tilted datum frame
//! and a face frame derived from it went with the datum; the
//! acceptance row stays, on the restated document.
//!
//! The preamble this file shares with its siblings — `failures`, the
//! `budget()` constants — is copied across the `m10_*` family; the
//! class is `work/tier/interval-test-preamble-is-copied-across-the-m10-files`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::fixture::{self, Recorder, len, scl};

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, CapEnd, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula,
    FreeVar, Node, NodeStanding, ProfileDoc, UnitSym, VarName,
};
use geom_core::{Interval, SymBudget, SymRules, Tol};

fn budget() -> SymBudget {
    SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    }
}

fn failures<T: topo::AtRestPolicy + geom_core::Decide>(ev: &Evaluation<T>) -> Vec<String> {
    ev.order
        .iter()
        .filter_map(|id| match ev.usable(*id) {
            Err(NodeStanding::Failed { .. }) => {
                let e = crate::fixture::own_failure(ev, *id)?;
                Some(format!("node {} — {} — {:?}", id.0, e.kind, e.kind))
            }
            Err(NodeStanding::Poisoned { through, .. }) => {
                Some(format!("node {} poisoned through {}", id.0, through.0))
            }
            _ => None,
        })
        .collect()
}

fn opts(doc: &editor_core::ProfileDoc) -> EvalOptions {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    }
}

fn sym(
    doc: &ProfileDoc,
    rules: SymRules,
    budget: SymBudget,
) -> (Vec<String>, geom_core::SymCounts) {
    let o = opts(doc);
    geom_core::sym::with_session_rules(budget, rules, || {
        let ev: Evaluation<geom_core::Sym<Interval>> =
            evaluate(doc, None, &CancelToken::new(), &o, Tol::witness());
        failures(&ev)
    })
}

/// **The tilted boss**: a boss whose copy rests on a pose turned
/// `atan2(t, 1)` about its own x — the turn that takes `y` to
/// `(0, 1, t)` — with `t` the widened parameter. `derived`: the pose is
/// a unit cube's top cap, turned about its front rim (the stored unit
/// vectors read off the cube). Otherwise it is the boss's own start
/// cap, turned about its own front rim and faced up.
pub(crate) fn boss_on_tilted(half: f64, derived: bool) -> ProfileDoc {
    use editor_core::pose::{PoseDef, RoleRead};
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("t"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Scalar,
            value: 0.25,
            display_unit: UnitSym::canonical_for(Dimension::Scalar),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let t = Formula::named(VarName::from_static("t"), Dimension::Scalar);
    let tilt = Formula::atan2(t, scl(1.0)).expect("an angle");
    let boss_p = r.insert(Node::Profile(fixture::desc(vec![fixture::square(
        0.0, 0.0, 0.5,
    )])));
    let boss = r.insert(Node::Extrude {
        profile: boss_p.into(),
        distance: len(0.25),
        slide: editor_core::straight(),
    });
    let (under, end) = if derived {
        let p = r.insert(Node::Profile(fixture::desc(vec![fixture::square(
            0.0, 0.0, 1.0,
        )])));
        let cube = r.insert(Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        });
        (cube, CapEnd::End)
    } else {
        (boss, CapEnd::Start)
    };
    let face = editor_core::Operand::select(
        under,
        vec![fixture::fname(
            under,
            editor_core::test_support::cap_role(&r.doc, under, end, geom_core::Tol::witness()),
        )],
    );
    let rim = editor_core::Operand::select(
        under,
        vec![fixture::rim_edge(
            under,
            end,
            fixture::piece(&r.doc, under, 0, 0),
        )],
    );
    let tilted = editor_core::Operand::Pose(Box::new(PoseDef::Spin {
        pose: RoleRead::plain(fixture::plane(face)),
        about: RoleRead::plain(fixture::axis(rim)),
        by: tilt,
    }));
    // The boss's own start cap faces down, so it is rested on opposed;
    // the cube's end cap faces up, the start cap's way.
    let sense = if derived {
        editor_core::MateSense::Same
    } else {
        editor_core::MateSense::Opposed
    };
    let placement = r.insert(crate::fixture::stood(editor_core::BodyRead::plain(
        editor_core::Operand::from(boss),
    )));
    let start = editor_core::Operand::select(
        boss,
        vec![fixture::fname(
            boss,
            editor_core::test_support::cap_role(
                &r.doc,
                boss,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    );
    r.constrain(
        placement,
        editor_core::Mate {
            on: fixture::plane(start).into(),
            to: tilted.into(),
            // The start cap faces the plane's normal as the sense reads
            // it: the copy stands upended, its `z` along `−z`.
            sensed: Some(editor_core::Sensed {
                sense,
                orient: editor_core::Orientation::new(
                    editor_core::SignedAxis::PlusX,
                    editor_core::SignedAxis::MinusZ,
                )
                .expect("x and z lie along two axes"),
            }),
        },
        vec![
            (
                editor_core::Coord::slide(editor_core::TargetAxis::X),
                Formula::zero(Dimension::Length),
            ),
            (
                editor_core::Coord::slide(editor_core::TargetAxis::Y),
                Formula::zero(Dimension::Length),
            ),
            (editor_core::Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    );
    r.doc
}

/// **SYM-5's pin: the derived boss on a tilted frame certifies where
/// its authored twin does.** The acceptance row of the unit, at the
/// widths the twin certifies at on the symbolic lane.
///
/// What carried it was SYM-5's rule E (the quotient's common factor):
/// at M10-10's tier the derived boss refused under `Guided` on the
/// carrier's end endpoint while the twin certified. Rule E is now the
/// normal form's lowest terms, which has no dial, so no tier turns it
/// off. Under D's placement solve the tilted copy's map is composed from
/// its charts' frames, and the derived boss certifies at M10-10's other
/// rules too — rules F, G, H and the decision read shut,
/// `without_rules_f_g_h_and_the_read` — which is asserted here so the
/// row says what those rules do not have to do.
///
/// At a half-width of `5e-2` the derived boss used to refuse on the
/// stored interval's own span (`geom_brep::IntervalSpan::Forward`, the class
/// `work/frame/a-widened-derived-placement-normalises-a-straddling-newell-sum`
/// carries); it certifies there now, and the width joins the parity
/// list.
#[test]
fn m10_the_tilted_derived_boss_certifies_where_its_authored_twin_does() {
    let eps = Tol::witness().eps();
    for half in [eps / 8.0, 1.0e-3, 5.0e-2] {
        let authored = sym(&boss_on_tilted(half, false), SymRules::shipped(), budget()).0;
        let derived = sym(&boss_on_tilted(half, true), SymRules::shipped(), budget()).0;
        assert!(
            authored.is_empty(),
            "half={half:e}: the authored twin certifies: {authored:?}"
        );
        assert!(
            derived.is_empty(),
            "half={half:e}: the derived boss must certify where its twin does — this is rule \
             E's acceptance row: {derived:?}"
        );
    }

    // Rules F, G, H and the read do not carry it: with them shut the
    // derived boss certifies where the twin does too.
    let off = SymRules::without_rules_f_g_h_and_the_read();
    let (derived_off, _) = sym(&boss_on_tilted(1.0e-3, true), off, budget());
    let (authored_off, _) = sym(&boss_on_tilted(1.0e-3, false), off, budget());
    assert!(
        authored_off.is_empty(),
        "the twin certifies with rules F, G, H and the read off too: {authored_off:?}"
    );
    assert!(
        derived_off.is_empty(),
        "the derived boss certifies with rules F, G, H and the read off too: {derived_off:?}"
    );
}

/// Where the in-plane turn of [`boss_on_spun`] is written.
#[derive(Clone, Copy, Debug)]
enum SpunBy {
    /// On the cube's copy, a spin about the world's `z` with no mate:
    /// the cap the boss rests on is read off the turned cube. A cap
    /// read as a plane carries no direction in it, so the boss does not
    /// turn with the cube.
    Cube,
    /// On the boss's own mate onto the unturned cube's cap.
    Mate,
}

/// **The in-plane spin**: a unit cube, and a boss resting on its top
/// cap turned about the cap's normal by `atan2(t, 1)` (`turned`) or by
/// nothing, with `t` the widened parameter — the turn written where
/// `by` says. The document, the boss's placement and the cube's (its
/// extrude, under [`SpunBy::Mate`]).
fn boss_on_spun(
    half: f64,
    by: SpunBy,
    turned: bool,
) -> (
    ProfileDoc,
    editor_core::RecipeNodeId,
    editor_core::RecipeNodeId,
) {
    use editor_core::{Coord, TargetAxis};
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("t"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Scalar,
            value: 0.25,
            display_unit: UnitSym::canonical_for(Dimension::Scalar),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let zero_angle = || Formula::zero(Dimension::Angle);
    let zero_length = || Formula::zero(Dimension::Length);
    let turn = if turned {
        let t = Formula::named(VarName::from_static("t"), Dimension::Scalar);
        Formula::atan2(t, scl(1.0)).expect("an angle")
    } else {
        zero_angle()
    };
    let p = r.insert(Node::Profile(fixture::desc(vec![fixture::square(
        0.0, 0.0, 1.0,
    )])));
    let cube = r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    let (under, cube_at, mate_spin) = match by {
        SpunBy::Cube => {
            let copy = r.insert(crate::fixture::stood(editor_core::BodyRead::plain(
                editor_core::Operand::from(cube),
            )));
            r.write(
                copy,
                editor_core::Placed {
                    mates: Vec::new(),
                    values: vec![
                        (Coord::slide(TargetAxis::X), zero_length()),
                        (Coord::slide(TargetAxis::Y), zero_length()),
                        (Coord::slide(TargetAxis::Z), zero_length()),
                        (Coord::Spin(Some(TargetAxis::X)), zero_angle()),
                        (Coord::Spin(Some(TargetAxis::Y)), zero_angle()),
                        (Coord::Spin(Some(TargetAxis::Z)), turn),
                    ],
                },
            );
            (editor_core::Operand::output(copy, 0), copy, zero_angle())
        }
        SpunBy::Mate => (editor_core::Operand::from(cube), cube, turn),
    };
    let boss_p = r.insert(Node::Profile(fixture::desc(vec![fixture::square(
        0.0, 0.0, 0.5,
    )])));
    let boss = r.insert(Node::Extrude {
        profile: boss_p.into(),
        distance: len(0.25),
        slide: editor_core::straight(),
    });
    let top = editor_core::Operand::select(
        under,
        vec![fixture::fname(
            cube,
            editor_core::test_support::cap_role(
                &r.doc,
                cube,
                CapEnd::End,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let placement = r.insert(crate::fixture::stood(editor_core::BodyRead::plain(
        editor_core::Operand::from(boss),
    )));
    let start = editor_core::Operand::select(
        boss,
        vec![fixture::fname(
            boss,
            editor_core::test_support::cap_role(
                &r.doc,
                boss,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    );
    r.constrain(
        placement,
        editor_core::Mate {
            on: fixture::plane(start).into(),
            to: fixture::plane(top).into(),
            sensed: Some(editor_core::Sensed {
                sense: editor_core::MateSense::Same,
                orient: editor_core::Orientation::new(
                    editor_core::SignedAxis::PlusX,
                    editor_core::SignedAxis::MinusZ,
                )
                .expect("x and z lie along two axes"),
            }),
        },
        vec![
            (Coord::slide(TargetAxis::X), zero_length()),
            (Coord::slide(TargetAxis::Y), zero_length()),
            (Coord::SPIN, mate_spin),
        ],
    );
    (r.doc, placement, cube_at)
}

/// The vertices of each of `nodes`' bodies at the document's nominal
/// values, sorted.
fn nominal_vertices<const N: usize>(
    doc: &ProfileDoc,
    nodes: [editor_core::RecipeNodeId; N],
) -> [Vec<[f64; 3]>; N] {
    let ev = evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    nodes.map(|node| body_vertices(&ev, node))
}

fn body_vertices(ev: &Evaluation<f64>, node: editor_core::RecipeNodeId) -> Vec<[f64; 3]> {
    let Ok(value) = ev.usable(node) else {
        panic!("{node} evaluates: {:?}", ev.stand(node));
    };
    let editor_core::ValuePayload::Body(body) = &value.payload else {
        panic!("{node} is a body: {:?}", value.payload);
    };
    let body = crate::fixture::in_space(body);
    let mut points: Vec<[f64; 3]> = body
        .vertices()
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(&body, v).expect("a vertex point");
            [p.x, p.y, p.z]
        })
        .collect();
    points.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    points
}

/// **A boss turned in the plane of the cap it rests on certifies on
/// the symbolic lane**, at a half-width of `1e-3`, and with rules F, G,
/// H and the decision read off:
/// the mate's turn reaches the boss, and a turn of the cube under it
/// reaches the cap's plane but not the boss.
#[test]
fn m10_the_spun_boss_certifies_on_the_symbolic_lane() {
    let half = 1.0e-3;
    let (by_cube, at_cube, turned_cube) = boss_on_spun(half, SpunBy::Cube, true);
    let (by_mate, at_mate, _) = boss_on_spun(half, SpunBy::Mate, true);
    let (unturned, at_unturned, unturned_cube) = boss_on_spun(half, SpunBy::Mate, false);

    let [cube_corners, turned_cube] = nominal_vertices(&by_cube, [at_cube, turned_cube]);
    let [mate_corners] = nominal_vertices(&by_mate, [at_mate]);
    let [unturned_corners, unturned_cube] =
        nominal_vertices(&unturned, [at_unturned, unturned_cube]);
    let near = |a: &[[f64; 3]], b: &[[f64; 3]]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(p, q)| p.iter().zip(q).all(|(x, y)| (x - y).abs() < 1e-9))
    };
    assert!(
        !near(&mate_corners, &unturned_corners),
        "the mate's turn reaches the boss: {mate_corners:?}"
    );
    assert!(
        !near(&turned_cube, &unturned_cube),
        "the cube's turn reaches the cube: {turned_cube:?}"
    );
    assert!(
        near(&cube_corners, &unturned_corners),
        "a plane carries no direction in it, so the cube's turn leaves the boss unturned: \
         {cube_corners:?}"
    );

    for (name, doc) in [("the cube's turn", &by_cube), ("the mate's turn", &by_mate)] {
        let (refused, _) = sym(doc, SymRules::shipped(), budget());
        assert!(refused.is_empty(), "{name} certifies: {refused:?}");
    }
    let (refused, _) = sym(
        &by_mate,
        SymRules::without_rules_f_g_h_and_the_read(),
        budget(),
    );
    assert!(
        refused.is_empty(),
        "the mate's turn certifies with rules F, G, H and the read off: {refused:?}"
    );
}
