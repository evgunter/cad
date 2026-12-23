//! Review of PR 10160, part one: what a held outline must not do. Each
//! row says what goes wrong where it is red.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, ang, insert, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, NodeErrorKind,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, UnitSym,
    VarName, load, save,
};
use geom_core::Tol;

type Step = ProgramStep<Formula>;

fn to(x: f64, y: f64) -> Step {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y])))
}

fn at(x: f64, y: f64) -> Step {
    ProgramStep::At(len2([x, y]))
}

fn home() -> Step {
    ProgramStep::LineTo(ProgramTarget::Start)
}

fn three_sides() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![at(0.0, 0.0), to(2.0, 0.0), to(2.0, 2.0), to(0.0, 2.0)])
}

fn of(loops: Vec<LoopProgram<Formula>>) -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

fn path_of(steps: Vec<Step>) -> editor_core::AuthoredNode {
    Node::Path(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps)],
        ids: Vec::new(),
        on: None,
    })
}

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("review-outline-held", Tol::witness())
}

fn said(doc: &ProfileDoc, id: RecipeNodeId) -> String {
    let ev = eval::<f64>(doc);
    fixture::own_failure(&ev, id).map_or_else(|| "a value".to_owned(), |e| e.kind.to_string())
}

/// **A closed loop that crosses itself is said although another loop is
/// unfinished.** A bowtie is wrong whatever is written next. Red where
/// the profile is quiet, and says only that the other loop is not
/// finished.
#[test]
fn a_crossed_loop_beside_an_unfinished_one_is_not_quiet() {
    let bowtie = LoopProgram::Chain(vec![
        at(10.0, 0.0),
        to(12.0, 2.0),
        to(12.0, 0.0),
        to(10.0, 2.0),
        home(),
    ]);
    let (doc, alone) = insert(empty(), of(vec![bowtie.clone()]));
    let ev = eval::<f64>(&doc);
    assert!(
        matches!(
            fixture::own_failure(&ev, alone).map(|e| &e.kind),
            Some(NodeErrorKind::Profile(_))
        ),
        "the control: the bowtie alone is refused"
    );
    let (doc, id) = insert(empty(), of(vec![bowtie, three_sides()]));
    assert!(
        !eval::<f64>(&doc).unfinished(id),
        "loop 0 is wrong, and it says only: {}",
        said(&doc, id)
    );
}

/// A profile of one loop per value of an index of two: closed at none,
/// and at member `wrong` with a side of no length.
fn family(wrong: u32) -> (ProfileDoc, RecipeNodeId) {
    let (doc, k) = fixture::index(empty(), "k", 2);
    // x = |k - wrong|: zero at the wrong member, one at the other.
    let k = fixture::scalar_of(k);
    let x = if wrong == 0 {
        k
    } else {
        Formula::sub(fixture::scl(1.0), k).unwrap()
    };
    let x = Formula::mul(x, len(1.0)).unwrap();
    let (doc, id) = insert(
        doc,
        of(vec![LoopProgram::Chain(vec![
            at(0.0, 0.0),
            ProgramStep::LineTo(ProgramTarget::Point([x, len(0.0)])),
            to(2.0, 2.0),
        ])]),
    );
    // A family is one its binder yields.
    (fixture::yielded(doc, id), id)
}

/// **A family is quiet at no order of its members** where one of them is
/// wrong. Red at member 1 where the first refused member is the one said,
/// whatever its refusal: member 0 is only unfinished, and the zero side at
/// member 1 is said by nobody.
#[test]
fn a_family_with_a_wrong_member_is_not_quiet() {
    for wrong in [0, 1] {
        let (doc, id) = family(wrong);
        assert!(
            !eval::<f64>(&doc).unfinished(id),
            "member {wrong} is wrong, and it says only: {}",
            said(&doc, id)
        );
    }
}

/// **A path and a profile of the same steps are quiet alike**: a cusp
/// that runs back over the side before it is wrong whatever is written
/// after it, and a fillet opened after it changes nothing. Red for the
/// path where only the profile's replay asks what stops the drawing.
#[test]
fn a_path_wrong_before_its_last_step_is_not_quiet() {
    for steps in [
        vec![
            at(0.0, 0.0),
            to(2.0, 0.0),
            ProgramStep::Cusp,
            ProgramStep::Line(len(1.0)),
            ProgramStep::Fillet(len(0.1)),
        ],
        vec![
            at(0.0, 0.0),
            to(2.0, 0.0),
            ProgramStep::Cusp,
            ProgramStep::Line(len(1.0)),
        ],
    ] {
        let (doc, profile) = insert(empty(), of(vec![LoopProgram::Chain(steps.clone())]));
        let (doc, path) = insert(doc, path_of(steps));
        let ev = eval::<f64>(&doc);
        assert_eq!(
            ev.unfinished(path),
            ev.unfinished(profile),
            "the path says {}\nthe profile says {}",
            said(&doc, path),
            said(&doc, profile)
        );
    }
}

/// A document with one toleranced length and a measure that reads it.
fn measured() -> ProfileDoc {
    let mut r = fixture::Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("x"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.25,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -0.001,
                hi: 0.001,
            }),
        }),
    });
    r.measure_of_translation("x");
    r.doc
}

/// **An outline that nothing reads stops no Monte-Carlo run** of the
/// measures beside it. Red where the run asks that every node of the
/// document build.
#[test]
fn an_unread_unfinished_outline_stops_no_monte_carlo() {
    let run = |doc: &ProfileDoc| {
        editor_core::mc::monte_carlo(
            doc,
            &analyzed_box(doc, &AnalysisPolicy::default()),
            &editor_core::mc::McConfig {
                samples: 4,
                parallel: false,
                ..Default::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .map(|report| report.measures.len())
    };
    let doc = measured();
    assert_eq!(run(&doc).expect("the control runs"), 1);
    let (doc, id) = insert(doc, of(vec![three_sides()]));
    assert!(eval::<f64>(&doc).unfinished(id));
    match run(&doc) {
        Ok(measures) => assert_eq!(measures, 1),
        Err(refused) => panic!("the run refuses on the outline: {refused:?}"),
    }
}

/// **Nor the drive** of its assertions over their box.
#[test]
fn an_unread_unfinished_outline_stops_no_drive() {
    let run = |doc: &ProfileDoc| {
        editor_core::drive::drive(
            doc,
            &analyzed_box(doc, &AnalysisPolicy::default()),
            &editor_core::drive::DriveConfig {
                max_leaves: 2,
                parallel: false,
                ..Default::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .map(|_| ())
    };
    let doc = measured();
    run(&doc).expect("the control drives");
    let (doc, id) = insert(doc, of(vec![three_sides()]));
    assert!(eval::<f64>(&doc).unfinished(id));
    if let Err(refused) = run(&doc) {
        panic!("the drive refuses on the outline: {refused:?}");
    }
}

/// **Whatever reads an outline makes it loud**, and the reader deleted, it
/// is quiet again: an extrude, a revolve, a loft's first section and a
/// later one, a sweep's profile and its path.
#[test]
fn every_reader_makes_it_loud_until_it_is_deleted() {
    let square = || LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap();
    let (doc, open) = insert(empty(), of(vec![three_sides()]));
    let (doc, whole) = insert(doc, of(vec![square()]));
    let (doc, path) = insert(
        doc,
        path_of(vec![at(0.0, 0.0), ProgramStep::Angle(ang(0.0))]),
    );
    let (doc, leg) = insert(doc, editor_core::test_support::straight_path(3.0));
    let sweep = |profile: RecipeNodeId, path: RecipeNodeId| Node::Sweep {
        profile: profile.into(),
        path: path.into(),
        heading: ang(0.0),
    };
    let loft = |first: RecipeNodeId, then: RecipeNodeId| Node::Loft {
        first: first.into(),
        first_id: None,
        then: vec![editor_core::LoftSection {
            id: None,
            profile: then.into(),
            station: vec![editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by: len(1.0),
            }],
        }],
        v_degree: Formula::count(1),
    };
    for (what, reader, read) in [
        (
            "extrude",
            Node::Extrude {
                profile: open.into(),
                distance: len(1.0),
            },
            open,
        ),
        (
            "revolve",
            Node::Revolve {
                profile: open.into(),
                axis_through: [len(-1.0), len(0.0)],
                axis_heading: ang(core::f64::consts::FRAC_PI_2),
                angle: ang(1.0),
            },
            open,
        ),
        ("a loft's first section", loft(open, whole), open),
        ("a loft's later section", loft(whole, open), open),
        ("sweep profile", sweep(open, leg), open),
        ("sweep path", sweep(whole, path), path),
    ] {
        let ev = eval::<f64>(&doc);
        assert!(ev.unfinished(open) && ev.unfinished(path), "{what}: before");
        let (with, reader) = insert(doc.clone(), reader);
        let ev = eval::<f64>(&with);
        assert!(!ev.unfinished(read), "{what} reads it");
        assert!(ev.usable(reader).is_err(), "{what} has no value");
        let (without, _) = fixture::step(with, DocEdit::DeleteNode { id: reader });
        assert!(eval::<f64>(&without).unfinished(read), "{what}: deleted");
    }
}

/// **A refused chain is offered only steps a chain can hold**, and says
/// the same once saved and loaded. A chain in a document holds no complete
/// loop (`ProgramStep` has none), so a recourse naming `Circle` cannot be
/// followed. Red on the empty chain where evaluation says the refusal in
/// the whole program's vocabulary.
#[test]
fn a_chain_is_offered_no_complete_loop() {
    for steps in [
        vec![at(0.0, 0.0), to(1.0, 0.0)],
        vec![at(0.0, 0.0), ProgramStep::Fillet(len(0.1)), to(1.0, 0.0)],
        vec![],
    ] {
        let (doc, id) = insert(empty(), of(vec![LoopProgram::Chain(steps)]));
        let text = said(&doc, id);
        let loaded = load(&save(&doc, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        assert_eq!(said(&loaded, id), text);
        assert!(!text.contains("Circle"), "{text}");
    }
}

/// Any step of the document's vocabulary, those found from the pen among
/// them; `traces` where the profile holds a face to read.
fn any_step(r: &mut test_utils::fuzz::Rng, traces: bool) -> Step {
    let p = |r: &mut test_utils::fuzz::Rng| {
        len2([r.below(7) as f64 * 0.3 - 0.9, r.below(7) as f64 * 0.3 - 0.9])
    };
    let on_trace = |r: &mut test_utils::fuzz::Rng| ProgramTarget::OnTrace {
        face: 0,
        crossing: editor_core::TraceCrossing::first(
            [
                editor_core::TracePassage::Leave,
                editor_core::TracePassage::Enter,
            ][r.below(2)],
        ),
    };
    let target = |r: &mut test_utils::fuzz::Rng| match r.below(8) {
        0 => ProgramTarget::Start,
        1 => ProgramTarget::StartArriving,
        2 => ProgramTarget::AtX(len(0.7)),
        3 => ProgramTarget::AtY(len(-0.4)),
        4 | 5 if traces => on_trace(r),
        _ => ProgramTarget::Point(p(r)),
    };
    let side = [profile::ArcSide::Left, profile::ArcSide::Right][r.below(2)];
    let arc = |r: &mut test_utils::fuzz::Rng| match r.below(5) {
        0 => ProgramArcData::Radius { r: len(0.8), side },
        1 => ProgramArcData::Bulge {
            target: target(r),
            b: fixture::scl(0.4),
        },
        2 => ProgramArcData::Via {
            q: p(r),
            target: target(r),
        },
        3 => ProgramArcData::Sweep {
            r: len(0.8),
            side,
            angle: ang(1.0),
        },
        _ => ProgramArcData::Center {
            c: p(r),
            winding: profile::ArcSweep::Ccw,
            target: target(r),
        },
    };
    match r.below(20) {
        0 => ProgramStep::At(p(r)),
        1 => ProgramStep::Angle(ang(r.below(8) as f64 * 0.785)),
        2 => ProgramStep::Toward {
            dx: fixture::scl(r.below(3) as f64 - 1.0),
            dy: fixture::scl(1.0),
        },
        3 => ProgramStep::Tangent,
        4 => ProgramStep::Cusp,
        5 => ProgramStep::Line(len(0.6)),
        6..=9 => ProgramStep::LineTo(target(r)),
        10 => ProgramStep::ContinueTo(target(r)),
        11 => ProgramStep::TangentArcTo(target(r)),
        12 => ProgramStep::ArcOnto(target(r)),
        13 => ProgramStep::ArcTo(arc(r)),
        14 => ProgramStep::Fillet(len(0.1)),
        15 => ProgramStep::FilletArc {
            radius: len(0.1),
            spec: arc(r),
        },
        16 => ProgramStep::FarEndTo(p(r)),
        17 | 18 if traces => ProgramStep::AlongTrace {
            sense: editor_core::TraceSense::Against,
        },
        _ => ProgramStep::CloseTo,
    }
}

/// **Whatever the edit door takes is saved, loaded, evaluated alike and
/// checked, with names on its pieces**: a counterexample search over what
/// `outline_held_random` leaves out, that is steps found from the pen and
/// from a trace, a split circle and a block among the loops, a path, and
/// a shell on a wall of the extrude, named by the structure of the program
/// as it stood. Panics are what it looks for; each document is also said
/// alike after a save and a load.
#[test]
fn whatever_the_edit_door_takes_loads_and_is_said_alike() {
    use crate::intent_s6_c_trace::{cylinder, face};
    let tol = Tol::witness();
    let mut r = test_utils::fuzz::start("review-outline-held");
    let (base, cyl) = cylinder(1.0, None);
    let wall = face(&eval(&base), cyl, geom::SurfaceKind::Cylinder);
    let frame = editor_core::test_support::frame_on(
        &base,
        &editor_core::Operand::output(cyl, 0),
        &editor_core::Frame::IDENTITY,
        tol,
    );
    let (base, k) = fixture::index(base, "k", 2);
    let (mut taken, mut named, mut strands, mut closed) = (0, 0, 0, 0);
    let runs = test_utils::fuzz::scaled(60);
    for _ in 0..runs {
        let traces = r.below(3) > 0;
        let is_path = r.below(4) == 0;
        let on = (traces && !is_path).then(|| editor_core::DrawnOn {
            frame: frame.clone(),
            faces: vec![editor_core::Operand::select(
                editor_core::Operand::output(cyl, 0),
                vec![wall.clone()],
            )],
        });
        let mut steps: Vec<Step> = vec![at(0.0, -0.5), ProgramStep::Angle(ang(1.57)), to(0.9, 0.9)];
        if r.below(2) == 0 {
            steps = vec![at(0.0, -0.9), to(0.6, -0.9), to(0.6, 0.6), home()];
        }
        let loops = |steps: &[Step], extra: usize| {
            let mut loops = vec![LoopProgram::Chain(steps.to_vec())];
            match extra {
                _ if is_path => {}
                1 => loops.push(LoopProgram::CircleSplit {
                    centre: len2([5.0, 5.0]),
                    radius: len(0.5),
                    n: 3,
                    phase: ang(0.0),
                }),
                2 => {
                    loops[0] = LoopProgram::Each {
                        index: Formula::var(k, Dimension::Count),
                        body: Box::new(LoopProgram::Chain(steps.to_vec())),
                    }
                }
                _ => {}
            }
            loops
        };
        let extra = r.below(4);
        let program = ProfileProgram {
            loops: loops(&steps, extra),
            ids: Vec::new(),
            on,
        };
        let node = if is_path {
            Node::Path(program)
        } else {
            Node::Profile(program)
        };
        let (mut doc, id) = insert(base.clone(), node);
        let mut ext = None;
        if !is_path {
            let (with, e) = insert(
                doc,
                Node::Extrude {
                    profile: id.into(),
                    distance: len(1.0),
                },
            );
            (doc, ext) = (with, Some(e));
        }
        for _ in 0..8 {
            // A shell on a wall the structure draws now.
            let Some(Node::Profile(held) | Node::Path(held)) = doc.node(id) else {
                panic!("the outline is held")
            };
            let pieces: Vec<_> = held.structure().unwrap().into_iter().flatten().collect();
            let mut ids = held.kept_in_place();
            if let (Some(ext), true) = (ext, !pieces.is_empty() && r.below(2) == 0) {
                let piece = pieces[r.below(pieces.len())].clone();
                let name = fixture::fname(ext, editor_core::RoleSeg::Lateral(piece.into()));
                let shell = DocEdit::InsertNode {
                    node: Box::new(Node::shell(ext, len(0.01), vec![name])),
                    fresh: Vec::new(),
                };
                if let Ok(applied) = doc.apply(&shell, tol) {
                    (doc, named) = (applied.doc, named + 1);
                }
            }
            let text = save(&doc, tol).expect("the save door");
            let loaded = load(&text, tol)
                .unwrap_or_else(|e| panic!("saved, it does not load: {e}\n{steps:?}"));
            assert_eq!(said(&loaded, id), said(&doc, id), "{steps:?}");
            let ev = eval::<f64>(&doc);
            closed += usize::from(ev.usable(id).is_ok());
            let _ = eval::<geom_core::Interval>(&doc);
            let _ = editor_core::run_checks(
                &doc,
                &ev,
                &editor_core::ChecksConfig::default(),
                &editor_core::Stop::default(),
                tol,
            );
            let put = r.below(steps.len() + 1);
            let at = 0;
            match r.below(4) {
                0 if put < steps.len() => {
                    steps.remove(put);
                    ids[at].remove(put);
                }
                1 if put < steps.len() => steps[put] = any_step(&mut r, traces && !is_path),
                _ => {
                    steps.insert(put, any_step(&mut r, traces && !is_path));
                    ids[at].insert(put, None);
                }
            }
            match doc.apply(
                &DocEdit::SetProgram {
                    node: id,
                    loops: loops(&steps, extra),
                    ids,
                    fresh: Vec::new(),
                },
                tol,
            ) {
                Ok(applied) => {
                    strands += fixture::without_anonymous(&applied.maintenance).len();
                    (doc, taken) = (applied.doc, taken + 1);
                }
                Err(why) => {
                    panic!(
                        "the edit door: {why}\n{steps:?}\n{}",
                        test_utils::fuzz::replay()
                    );
                }
            }
        }
    }
    assert!(taken > 0 && named > 0 && strands > 0 && closed > 0);
}
