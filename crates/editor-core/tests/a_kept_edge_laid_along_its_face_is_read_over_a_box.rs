//! **Two wedges that touch along a line in a slab's top, met with the slab,
//! certify whole over a box in which one slides along the line.** The slab's
//! copy of the shared face is divided along both wedges' edges there, and
//! whether one's end lies on the other's edge, and short of its ends, reads
//! over the box as it does at the nominal (`topo`'s `boolean::fate::part`). Two
//! with a gap between them along the line certify where one slides off it: past
//! the gap no line is asked for.
//!
//! **The slab less the two, a ridge left between them, certifies whole as well**,
//! though the operation is done twice at every member: its gate decides for the
//! whole box that the wedges' edges have to be parted (`topo`'s
//! `boolean::ops::boolean_door`).
//!
//! *Not yet* where the line itself moves
//! (`work/boxfinish/two-solids-reach-for-each-other-is-parted-where-the-line-they-touch-on-moves.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram, RecipeNodeId,
    UnitSym, VarDecl, VarName,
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

/// What `done` with the lump of `wedges` and the slab comes to over `s = 0 ± half`,
/// taken as one leaf: whether it certifies, and why not.
fn in_one_leaf(wedges: &[Wedge; 2], done: Done, half: f64) -> (usize, Vec<String>) {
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
    r.insert(match done {
        Done::Met => Node::Intersect {
            members: Bodies::spelled(vec![lump.into(), slab.into()]),
        },
        Done::Taken => Node::Subtract {
            from: slab.into(),
            tool: Bodies::spelled(vec![lump.into()]),
        },
    });
    let verdict = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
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

/// Two grooves of two lengths, cut side by side, one's end sliding along the line.
#[test]
fn a_ridge_between_two_grooves_certifies_whole() {
    for half in [1e-6, 1e-3] {
        let (certified, refused) = in_one_leaf(&grooves(0.75), Done::Taken, half);
        assert_eq!((certified, refused.len()), (1, 0), "{half:e}: {refused:?}");
    }
}

/// The two end together at `s = 0`, where nothing is parted, and apart at every other
/// member, where the operation is done again. The box answers for neither.
#[test]
fn a_box_across_the_pose_where_the_grooves_end_together_does_not_certify() {
    let (certified, refused) = in_one_leaf(&grooves(1.0), Done::Taken, 1e-3);
    assert_eq!((certified, refused.len()), (0, 1), "{refused:?}");
}
