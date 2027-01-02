//! **Two wedges that touch along a line in a slab's top, met with the slab,
//! certify whole over a box in which one slides along the line.** The slab's
//! copy of the shared face is divided along both wedges' edges there, and
//! whether one's end lies on the other's edge, and short of its ends, reads
//! over the box as it does at the nominal (`topo`'s `boolean::fate::part`). Two
//! with a gap between them along the line certify where one slides off it: past
//! the gap no line is asked for. And two whose line itself moves, whose boxes
//! share more over the box than at any member (`topo`'s
//! `boolean::solid_pairs`).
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

/// The lump of `wedges`, met with the slab, certifies in one leaf over `s = 0 ±
/// 1e-3`.
fn certifies_whole(wedges: [Wedge; 2]) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(1e-3)),
        }),
    });
    let top = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    let slab = prism(&mut r, top.map(at).to_vec(), len(6.0));
    let wedges = wedges.map(|w| {
        let wedge = prism(&mut r, w.corners.to_vec(), w.long);
        let at = RigidMotion::translation(Vec3::new(0.0, 0.0, 1.0 + w.from)).unwrap();
        r.against(slab, wedge, &at).into()
    });
    let lump = r.insert(Node::Union {
        members: Bodies::spelled(wedges.to_vec()),
    });
    r.insert(Node::Intersect {
        members: Bodies::spelled(vec![lump.into(), slab.into()]),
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
    let refused: Vec<_> = verdict.refused().iter().map(|l| &l.reason).collect();
    assert_eq!(
        (verdict.certified().len(), refused.len()),
        (1, 0),
        "{refused:?}"
    );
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
