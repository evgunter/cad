//! **Two wedges that touch along a line in a slab's top, met with the slab,
//! certify whole over a box in which one slides along the line.** The slab's
//! copy of the shared face is divided along both wedges' edges there, and
//! whether one's end lies on the other's edge, and short of its ends, reads
//! over the box as it does at the nominal (`topo`'s `boolean::fate::part`). Two
//! with a gap between them along the line certify where one slides off it: past
//! the gap no line is asked for. And two whose line itself moves, whose boxes
//! share more over the box than at any member (`topo`'s
//! `boolean::solid_pairs`).
//!
//! **The slab less the two, a ridge left between them, is read over the box as it is
//! at each member**, though the operation is done twice there: its gate decides for
//! the whole box that the wedges' edges have to be parted (`topo`'s
//! `boolean::ops::boolean_door`).
//!
//! *Not yet* certified: `topo::GermOrderRead::Side` is left open at a decided zero, at
//! the nominal as at every member
//! (`work/boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::resolve::VerdictVector;
use editor_core::{
    Bodies, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeValue, FreeVar, LoopProgram,
    Node, NodeErrorKind, ProfileDoc, ProfileProgram, RecipeNodeId, StableName, UnitSym, VarDecl,
    VarName,
};
use geom_core::{RigidMotion, Tol, Vec3};

/// A wedge: its corners, how far along the line it starts, and its length.
struct Wedge {
    corners: [[Formula; 2]; 3],
    from: f64,
    long: Formula,
}

/// `s`, which every document's box is over.
fn s() -> Formula {
    Formula::named(VarName::from_static("s"), Dimension::Length)
}

/// `corners` extruded by `distance`.
fn prism(r: &mut Recorder, corners: Vec<[Formula; 2]>, distance: Formula) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon_expr(corners).into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance,
        slide: editor_core::straight(),
    })
}

/// What is done with the lump of the wedges and the slab.
#[derive(Clone, Copy)]
enum Done {
    /// The part of it inside the slab.
    Met,
    /// The slab less it.
    Taken,
}

/// The lump of `wedges`, met with the slab, certifies in one leaf over `s = 0 ±
/// 1e-3`.
fn certifies_whole(wedges: [Wedge; 2]) {
    let (certified, refused) = in_one_leaf(&wedges, Done::Met, 1e-3);
    assert_eq!((certified, refused.len()), (1, 0), "{refused:?}");
}

/// `done` with the lump of `wedges` and the slab, `s` over `0 ± half`.
fn document(wedges: &[Wedge; 2], done: Done, half: f64) -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
    let top = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    let slab = prism(&mut r, top.map(at).to_vec(), len(6.0));
    let wedges = wedges.each_ref().map(|w| {
        let wedge = prism(&mut r, w.corners.to_vec(), w.long.clone());
        let at = RigidMotion::translation(Vec3::new(0.0, 0.0, 1.0 + w.from)).unwrap();
        r.against(slab, wedge, &at).into()
    });
    let lump = r.insert(Node::Union {
        members: Bodies::spelled(wedges.to_vec()),
    });
    let out = r.insert(match done {
        Done::Met => Node::Intersect {
            members: Bodies::spelled(vec![lump.into(), slab.into()]),
        },
        Done::Taken => Node::Subtract {
            from: slab.into(),
            tool: Bodies::spelled(vec![lump.into()]),
        },
    });
    (r.doc, out)
}

/// What `done` with the lump of `wedges` and the slab comes to over `s = 0 ± half`,
/// taken as one leaf: whether it certifies, and why not.
fn in_one_leaf(wedges: &[Wedge; 2], done: Done, half: f64) -> (usize, Vec<String>) {
    let (doc, _) = document(wedges, done, half);
    let verdict = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let refused = verdict.refused().iter();
    let refused = refused.map(|leaf| format!("{:?}", leaf.reason)).collect();
    (verdict.certified().len(), refused)
}

fn at((x, y): (f64, f64)) -> [Formula; 2] {
    [len(x), len(y)]
}

/// The second wedge runs along the line from a quarter of the first to `0.75 +
/// s`: both of its ends lie inside the first one's edge at every `s`.
#[test]
fn a_wedge_sliding_along_another_on_a_slabs_top_certifies_whole() {
    certifies_whole([
        Wedge {
            corners: [(2.0, 1.0), (1.25, 1.0), (1.5, 0.5)].map(at),
            from: 0.0,
            long: len(1.0),
        },
        Wedge {
            corners: [(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)].map(at),
            from: 0.25,
            long: Formula::add(len(0.5), s()).unwrap(),
        },
    ]);
}

/// The second wedge stands a metre on from the first, its edge on the first one's
/// line at `s = 0` and off it at the others. Red where the line is asked first and
/// refuses.
#[test]
fn a_wedge_past_a_gap_certifies_whole_as_it_leaves_the_line() {
    let flush = [(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)];
    certifies_whole([
        Wedge {
            corners: flush.map(at),
            from: 0.0,
            long: len(0.5),
        },
        Wedge {
            corners: flush.map(|(x, y)| [Formula::add(len(x), s()).unwrap(), len(y)]),
            from: 1.5,
            long: len(0.5),
        },
    ]);
}

/// Both wedges move by `s`, and the line that they touch on with them. Red where
/// the box leaves what it decided of the two solids, whose boxes share a sheet at
/// the nominal and are not read there.
#[test]
fn two_wedges_certify_whole_where_the_line_that_they_touch_on_moves() {
    let moved = |corners: [(f64, f64); 3]| {
        corners.map(|(x, y)| [Formula::add(len(x), s()).unwrap(), len(y)])
    };
    for first in [
        [(2.0, 1.0), (1.25, 1.0), (1.5, 0.5)],
        [(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)],
    ] {
        certifies_whole([
            Wedge {
                corners: moved(first),
                from: 0.0,
                long: len(1.0),
            },
            Wedge {
                corners: moved([(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)]),
                from: 0.25,
                long: len(0.5),
            },
        ]);
    }
}

/// The options of an evaluation over the whole box of `doc`.
fn boxed(doc: &ProfileDoc) -> EvalOptions {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    }
}

/// Two wedges on one line, the first a metre long and through the slab's top, the
/// second flush under it from a quarter of the first to `end + s`.
fn grooves(end: f64) -> [Wedge; 2] {
    [
        Wedge {
            corners: [(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)].map(at),
            from: 0.0,
            long: len(1.0),
        },
        Wedge {
            corners: [(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)].map(at),
            from: 0.25,
            long: Formula::add(len(end - 0.25), s()).unwrap(),
        },
    ]
}

/// **Two grooves of two lengths, cut side by side, one's end sliding along the line:
/// the box takes the decisions of its members**, that the operation is done again
/// among them, and gives their names. That it certifies waits for the question left
/// open there (the module's *Not yet*).
#[test]
fn a_ridge_between_two_grooves_is_read_over_a_box_as_at_its_members() {
    fn read<T: topo::AtRestPolicy + geom_core::Decide>(
        ev: &Evaluation<T>,
        out: RecipeNodeId,
    ) -> (Vec<StableName>, VerdictVector) {
        let [table] = fixture::tables(ev, out)[..] else {
            panic!("one body: {:?}", fixture::own_failure(ev, out));
        };
        let names = table.iter().map(|(name, _)| name.clone()).collect();
        (names, VerdictVector::of(ev))
    }
    for half in [1e-6, 1e-3] {
        let (doc, out) = document(&grooves(0.75), Done::Taken, half);
        let over = fixture::run_over(&doc, &boxed(&doc));
        let (names, record) = read(&over, out);
        let s = doc.var_named("s").expect("declared");
        for value in [-half, half / 3.0, half] {
            let edit = DocEdit::SetVarValue {
                var: s.into(),
                value: FreeValue::Continuous(value),
            };
            let (doc, _) = fixture::step(doc.clone(), edit);
            let member = read(&fixture::run(&doc, &EvalOptions::default()), out);
            assert_eq!(member.0, names, "{half:e}, {value:e}");
            assert!(member.1 == record, "{half:e}, {value:e}: another record");
        }
    }
}

/// The two end together at `s = 0`, where neither end parts the other's edge, and
/// apart at every other member. The box answers for neither: it is undecided at the
/// wedges' own union.
#[test]
fn a_box_across_the_pose_where_the_grooves_end_together_is_undecided() {
    let (doc, out) = document(&grooves(1.0), Done::Taken, 1e-3);
    let over = fixture::run_over(&doc, &boxed(&doc));
    assert!(over.value(out).is_none(), "no body is given");
    let refused = over
        .order
        .iter()
        .filter_map(|&n| fixture::own_failure(&over, n));
    let [NodeErrorKind::Boolean { error, .. }] = refused.map(|e| &e.kind).collect::<Vec<_>>()[..]
    else {
        panic!("one operation refuses");
    };
    assert!(
        matches!(**error, topo::BooleanError::Escalated(_)),
        "{error:?}"
    );
}
