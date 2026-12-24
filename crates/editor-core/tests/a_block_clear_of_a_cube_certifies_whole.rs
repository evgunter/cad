//! **A block clear of a cube at every member certifies over the whole box**,
//! though one end of its underside stands in the band's gap over the plane
//! of the cube's top: the end is a metre off the cube, and the other rises
//! with the parameter. The two are assembled, and the assembly is fused by a
//! union of it alone, or has a corner cut off it.
//!
//! Red where the census leaves an end's undecided height on the record of a
//! pair that holds nothing: the drive reads it as a sliver that no smaller
//! box decides, and refuses the box whole.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    RecipeNodeId, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::{Band, Tol};

/// `outline` extruded by `by`, and placed in the world at `at`, turned about
/// its `x` by a quarter where `upright`.
fn solid(
    r: &mut Recorder,
    outline: LoopProgram,
    by: f64,
    at: [f64; 3],
    upright: bool,
) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![outline],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(by),
    });
    let quarter = Formula::turn_over(4).expect("a right angle");
    let turns = [(TargetAxis::X, quarter)];
    r.in_world_by(
        solid,
        fixture::turned_to(at, &turns[..usize::from(upright)]),
    )
}

/// A square of side `side` from the origin.
fn square(side: f64) -> LoopProgram {
    LoopProgram::polygon(vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]).unwrap()
}

/// The cube and the block, assembled: the block's underside is `5ε` over the
/// plane of the cube's top a metre before the cube, and `31ε` to `60ε` over
/// it a metre past it.
fn assembled(r: &mut Recorder) -> RecipeNodeId {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let far = || VarName::from_static("far");
    r.push(DocEdit::DeclareVar {
        name: far(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0 + 45.5 * eps,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -14.5 * eps,
                hi: 14.5 * eps,
            }),
        }),
    });
    let cube = solid(r, square(1.0), 1.0, [0.0; 3], false);
    let leaning = LoopProgram::polygon_expr([
        [len(-1.0), len(1.0 + 5.0 * eps)],
        [len(2.0), Formula::named(far(), Dimension::Length)],
        [len(2.0), len(2.0)],
        [len(-1.0), len(2.0)],
    ]);
    let block = solid(r, leaning, 0.2, [0.0, 0.6, 0.0], true);
    r.insert(Node::Assemble {
        members: Bodies::spelled(vec![cube.into(), block.into()]),
    })
}

fn certifies_whole(what: &str, r: &Recorder) {
    let v = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 8,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let refused: Vec<_> = v.refused().iter().map(|l| &l.reason).collect();
    assert!(refused.is_empty(), "{what}: {refused:?}");
    assert_eq!(v.receipt().certified, 1, "{what}: {:?}", v.receipt());
}

#[test]
fn a_block_clear_of_a_cube_certifies_whole() {
    let mut fused = Recorder::new();
    let both = assembled(&mut fused);
    fused.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    certifies_whole("the union", &fused);

    let mut cut = Recorder::new();
    let both = assembled(&mut cut);
    let corner = solid(&mut cut, square(0.2), 0.2, [-0.1; 3], false);
    cut.insert(Node::Subtract {
        from: both.into(),
        tool: Bodies::spelled(vec![corner.into()]),
    });
    certifies_whole("the cut", &cut);
}
