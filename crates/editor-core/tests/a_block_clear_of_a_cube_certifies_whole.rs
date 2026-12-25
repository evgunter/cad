//! **A block clear of a cube at every member certifies over the whole box**,
//! though one end of its underside stands in the band's gap over the plane
//! of the cube's top: the end is a metre off the cube, and the other rises
//! with the parameter. The two are assembled, and the assembly is fused by a
//! union of it alone, or has a corner cut off it.
//!
//! Red where the census leaves an end's undecided height on the record of a
//! pair that holds nothing: the drive reads it as a sliver that no smaller
//! box decides, and refuses the box whole.
//!
//! Over a box that reaches down to where the block is in the gap over the
//! cube, the drive divides and certifies the part that is clear.
//!
//! An end that slides out of the gap is decided at the nominal and not over
//! the box. The pair is clear in both runs and leaves nothing in either, so
//! their records agree and the whole box certifies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    RecipeNodeId, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::{Band, Tol};

/// The heights of the block's two ends over the plane of the cube's top, in
/// ε: the one a metre before the cube and the one a metre past it, `None` for
/// the end that slides over the range beside them.
type Ends = ([Option<f64>; 2], (f64, f64));

/// The near end in the gap, and the far end clear at every member.
const CLEAR: Ends = ([Some(5.0), None], (31.0, 60.0));

/// `outline` extruded by `by`, and placed in the world at `at`, turned about
/// its `x` by a quarter where `upright`.
fn solid(
    r: &mut Recorder,
    outline: LoopProgram<Formula>,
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
        slide: editor_core::straight(),
    });
    let quarter = Formula::turn_over(4).expect("a right angle");
    let turns = [(TargetAxis::X, quarter)];
    r.in_world_by(
        solid,
        fixture::turned_to(at, &turns[..usize::from(upright)]),
    )
}

/// A square of side `side` from the origin.
fn square(side: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon(vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]).unwrap()
}

/// The cube and the block, assembled: the block's underside is over the plane
/// of the cube's top by `ends`.
fn assembled(r: &mut Recorder, (ends, (lo, hi)): Ends) -> RecipeNodeId {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let slid = || VarName::from_static("slid");
    r.push(DocEdit::DeclareVar {
        name: slid(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0 + 0.5 * (lo + hi) * eps,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -0.5 * (hi - lo) * eps,
                hi: 0.5 * (hi - lo) * eps,
            }),
        }),
    });
    let cube = solid(r, square(1.0), 1.0, [0.0; 3], false);
    let [near, far] = ends.map(|end| match end {
        Some(up) => len(1.0 + up * eps),
        None => Formula::named(slid(), Dimension::Length),
    });
    let leaning = LoopProgram::polygon_expr([
        [len(-1.0), near],
        [len(2.0), far],
        [len(2.0), len(2.0)],
        [len(-1.0), len(2.0)],
    ]);
    let block = solid(r, leaning, 0.2, [0.0, 0.6, 0.0], true);
    r.insert(Node::Assemble {
        members: Bodies::spelled(vec![cube.into(), block.into()]),
    })
}

fn driven(r: &Recorder, max_depth: u32) -> ParamBoxVerdict {
    drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_depth,
            max_leaves: 8,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs")
}

/// The leaves that the whole box certifies in.
fn certifies_whole(what: &str, r: &Recorder) -> usize {
    let v = driven(r, 3);
    let refused: Vec<_> = v.refused().iter().map(|l| &l.reason).collect();
    assert!(refused.is_empty(), "{what}: {refused:?}");
    v.receipt().certified
}

#[test]
fn a_block_clear_of_a_cube_certifies_whole() {
    let mut fused = Recorder::new();
    let both = assembled(&mut fused, CLEAR);
    fused.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    assert_eq!(certifies_whole("the union", &fused), 1);

    let mut cut = Recorder::new();
    let both = assembled(&mut cut, CLEAR);
    let corner = solid(&mut cut, square(0.2), 0.2, [-0.1; 3], false);
    cut.insert(Node::Subtract {
        from: both.into(),
        tool: Bodies::spelled(vec![corner.into()]),
    });
    assert_eq!(certifies_whole("the cut", &cut), 1);
}

#[test]
fn a_box_that_reaches_the_gap_is_divided_and_its_clear_half_certifies() {
    let mut fused = Recorder::new();
    let both = assembled(&mut fused, ([Some(5.0), None], (2.0, 60.0)));
    fused.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    let v = driven(&fused, 1);
    let certified = v.accounting().certified.clone().expect("a measure");
    assert!(
        (certified - 0.5).abs() < 1e-9,
        "{certified}: {:?}",
        v.receipt()
    );
    assert_eq!(v.refused().len(), 1, "{:?}", v.receipt());
}

/// Red where a pair that is clear leaves its record in the run that decides
/// its heights, or in the one that does not.
#[test]
fn an_end_that_slides_out_of_the_gap_certifies_whole() {
    for ends in [[None, Some(50.0)], [Some(50.0), None]] {
        let mut fused = Recorder::new();
        let both = assembled(&mut fused, (ends, (8.0, 60.0)));
        fused.insert(Node::Union {
            members: Bodies::spelled(vec![both.into()]),
        });
        certifies_whole(&format!("{ends:?}"), &fused);
    }
}
