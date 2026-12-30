//! **What a held outline must not do** (`[recipe.doors]`): hide what is
//! wrong with it behind what is only missing, stop an analysis that does
//! not read it, or speak in the transition table's names.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, ang, insert, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node,
    NodeErrorKind, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, UnitSym,
    VarName, load, save,
};
use geom_core::Tol;

type Step = ProgramStep<Formula>;

fn to(x: f64, y: f64) -> Step {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y])))
}

fn start(x: f64, y: f64) -> Step {
    ProgramStep::Start(len2([x, y]))
}

fn home() -> Step {
    ProgramStep::LineTo(ProgramTarget::Start)
}

fn three_sides() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        start(0.0, 0.0),
        to(2.0, 0.0),
        to(2.0, 2.0),
        to(0.0, 2.0),
    ])
}

fn of(loops: Vec<LoopEntry<Formula>>) -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

fn path_of(steps: Vec<Step>) -> editor_core::AuthoredNode {
    Node::Path(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps).into()],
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
        start(10.0, 0.0),
        to(12.0, 2.0),
        to(12.0, 0.0),
        to(10.0, 2.0),
        home(),
    ]);
    let (doc, alone) = insert(empty(), of(vec![bowtie.clone().into()]));
    let ev = eval::<f64>(&doc);
    assert!(
        matches!(
            fixture::own_failure(&ev, alone).map(|e| &e.kind),
            Some(NodeErrorKind::Profile(_))
        ),
        "the control: the bowtie alone is refused"
    );
    let (doc, id) = insert(empty(), of(vec![bowtie.into(), three_sides().into()]));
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
        of(vec![
            LoopProgram::Chain(vec![
                start(0.0, 0.0),
                ProgramStep::LineTo(ProgramTarget::Point([x, len(0.0)])),
                to(2.0, 2.0),
            ])
            .into(),
        ]),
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
            start(0.0, 0.0),
            to(2.0, 0.0),
            ProgramStep::Cusp,
            ProgramStep::Line(len(1.0)),
            ProgramStep::Tangent,
            ProgramStep::Fillet(len(0.1)),
        ],
        vec![
            start(0.0, 0.0),
            to(2.0, 0.0),
            ProgramStep::Cusp,
            ProgramStep::Line(len(1.0)),
        ],
    ] {
        let (doc, profile) = insert(empty(), of(vec![LoopProgram::Chain(steps.clone()).into()]));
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
    let (doc, id) = insert(doc, of(vec![three_sides().into()]));
    assert!(eval::<f64>(&doc).unfinished(id));
    match run(&doc) {
        Ok(measures) => assert_eq!(measures, 1),
        Err(refused) => panic!("the run refuses on the outline: {refused:?}"),
    }
}

/// `doc` with an unfinished outline, whose third corner is at `x` and
/// which nothing reads. At `x = 1.25`, its nominal, the side to it turns
/// off the side before; over the box it crosses that side's line, so a
/// drive that read the outline would find leaves that turn otherwise.
fn beside_an_outline_of_x(doc: ProfileDoc) -> ProfileDoc {
    let x = Formula::named(VarName::from_static("x"), Dimension::Length);
    let third = ProgramStep::LineTo(ProgramTarget::Point([x, len(2.0)]));
    let steps = vec![start(1.2495, 0.0), to(1.2495, 1.0), third, to(0.0, 2.0)];
    let (doc, id) = insert(doc, of(vec![LoopProgram::Chain(steps).into()]));
    assert!(eval::<f64>(&doc).unfinished(id), "{}", said(&doc, id));
    doc
}

/// **Nor the drive** of its assertions over their box, nor does it change
/// what the drive finds, where the outline reads the variable the box
/// varies: the leaves are the control's. Red where the drive reads the
/// outline's own decisions, which differ over a leaf.
#[test]
fn an_unread_unfinished_outline_stops_no_drive() {
    let run = |doc: &ProfileDoc| {
        let report = editor_core::drive::drive(
            doc,
            &analyzed_box(doc, &AnalysisPolicy::default()),
            &editor_core::drive::DriveConfig {
                max_leaves: 4,
                parallel: false,
                ..Default::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap_or_else(|refused| panic!("the drive refuses: {refused:?}"));
        (report.certified().len(), report.refused().len())
    };
    let doc = measured();
    let control = run(&doc);
    assert_eq!(control, (1, 0), "the measure alone certifies whole");
    assert_eq!(run(&beside_an_outline_of_x(doc)), control);
}

/// **Nor the range** of a value beside it, by the caller's build or the
/// search's own.
#[test]
fn an_unread_unfinished_outline_stops_no_range() {
    use editor_core::range::{RangeField, RangeSeed, admit};
    let doc = beside_an_outline_of_x(measured());
    let field = RangeField::Param(doc.var_named("x").expect("declared"));
    let seed = RangeSeed {
        lo: -1e-3,
        hi: 1e-3,
    };
    let ev = eval::<f64>(&doc);
    for built in [None, Some(&ev)] {
        admit(&doc, &field, seed, built).unwrap_or_else(|refused| panic!("{refused}"));
    }
}

/// **Whatever reads an outline makes it loud**, and the reader deleted, it
/// is quiet again: an extrude, a revolve, a loft's first section and a
/// later one, a sweep's profile and its path.
#[test]
fn every_reader_makes_it_loud_until_it_is_deleted() {
    let square = || LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap();
    let (doc, open) = insert(empty(), of(vec![three_sides().into()]));
    let (doc, whole) = insert(doc, of(vec![square().into()]));
    let (doc, path) = insert(
        doc,
        path_of(vec![start(0.0, 0.0), ProgramStep::Angle(ang(0.0))]),
    );
    let (doc, leg) = insert(doc, editor_core::test_support::straight_path(3.0));
    let sweep = |profile: RecipeNodeId, path: RecipeNodeId| Node::Sweep {
        section: profile.into(),
        motion: editor_core::SweepMotion::Path {
            path: path.into(),
            heading: ang(0.0),
        },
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
        points: Default::default(),
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(1),
    };
    for (what, reader, read) in [
        (
            "extrude",
            Node::Extrude {
                profile: open.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
            open,
        ),
        (
            "revolve",
            Node::Revolve {
                profile: open.into(),
                axis: editor_core::Pose2Def::moved(
                    editor_core::SketchAxis::Y,
                    [len(-1.0), len(0.0)],
                    ang(0.0),
                )
                .into(),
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
/// loop (`ProgramStep` has none), so a recourse naming one cannot be
/// followed, and a person reads no name of the table's. Red on the empty
/// chain where evaluation says the refusal in the whole program's
/// vocabulary.
#[test]
fn a_chain_is_offered_no_complete_loop() {
    for steps in [
        vec![start(0.0, 0.0), to(1.0, 0.0)],
        vec![start(0.0, 0.0), ProgramStep::Fillet(len(0.1)), to(1.0, 0.0)],
        vec![],
    ] {
        let (doc, id) = insert(empty(), of(vec![LoopProgram::Chain(steps).into()]));
        let text = said(&doc, id);
        let loaded = load(&save(&doc, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        assert_eq!(said(&loaded, id), text);
        for loop_form in ["ircle", "ectangle"] {
            assert!(!text.contains(loop_form), "{text}");
        }
        for name in ["LineTo", "line_to", "PlainPoint", "DirectedPoint", "Entry"] {
            assert!(!text.contains(name), "{text}");
        }
    }
}
