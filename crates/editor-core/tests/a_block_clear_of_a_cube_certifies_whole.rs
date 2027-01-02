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
//! So it does beside a cut cube, where one end is in the gap at every member
//! and the other comes to lie on the plane: only the second need be decided.
//!
//! An end that slides out of the gap is decided at the nominal and not over
//! the box. The pair is clear in both runs and leaves nothing in either, so
//! their records agree and the whole box certifies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula,
    FreeVar, LoopProgram, Node, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarDecl,
    VarName,
};
use geom_core::{Band, Tol};
use std::f64::consts::{FRAC_1_SQRT_2, SQRT_2};

/// The heights of the block's two ends over the plane of the cube's top, in
/// ε: the one a metre before the cube and the one a metre past it, `None` for
/// the end that slides over the range beside them.
type Ends = ([Option<f64>; 2], (f64, f64));

/// The near end in the gap, and the far end clear at every member.
const CLEAR: Ends = ([Some(5.0), None], (31.0, 60.0));

/// `outline` extruded by `by`, and placed in the world at `at`, turned about
/// its `x` by one part in `turned` of a full turn.
fn solid(
    r: &mut Recorder,
    outline: LoopProgram<Formula>,
    by: Formula,
    at: [f64; 3],
    turned: Option<u64>,
) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: by,
        slide: editor_core::straight(),
    });
    let part = |n| Formula::turn_over(n).expect("a part of a turn");
    let turns: Vec<_> = turned
        .map(|n| (TargetAxis::X, part(n)))
        .into_iter()
        .collect();
    r.in_world_by(solid, fixture::turned_to(at, &turns))
}

/// A square of side `side` from the origin.
fn square(side: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon(vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]).unwrap()
}

/// A length that slides from `lo` to `hi` times `up` over a metre.
fn slides(r: &mut Recorder, (lo, hi): (f64, f64), up: f64) -> Formula {
    let name = VarName::from_static("slid");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0 + 0.5 * (lo + hi) * up,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -0.5 * (hi - lo) * up,
                hi: 0.5 * (hi - lo) * up,
            }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

/// The cube and the block, assembled: the block's underside is over the plane
/// of the cube's top by `ends`.
fn assembled(r: &mut Recorder, (ends, (lo, hi)): Ends) -> RecipeNodeId {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let slid = slides(r, (lo, hi), eps);
    let cube = solid(r, square(1.0), len(1.0), [0.0; 3], None);
    let [near, far] = ends.map(|end| match end {
        Some(up) => len(1.0 + up * eps),
        None => slid.clone(),
    });
    let leaning = LoopProgram::polygon_expr([
        [len(-1.0), near],
        [len(2.0), far],
        [len(2.0), len(2.0)],
        [len(-1.0), len(2.0)],
    ]);
    let block = solid(r, leaning, len(0.2), [0.0, 0.6, 0.0], Some(4));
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
            max_leaves: 64,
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
    let corner = solid(&mut cut, square(0.2), len(0.2), [-0.1; 3], None);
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

/// A bar on its edge beside a cube halved along a diagonal: the edge is off
/// the half's top, and its near end is in the gap over the plane of the top at
/// every member. The pair is clear where the far end comes to lie on the
/// plane, from `-ε` up. Red where the end that is never decided makes the
/// refusal final: the box is then not divided.
#[test]
fn a_box_whose_other_end_comes_to_lie_on_the_plane_certifies_from_there() {
    let (lo, hi) = (-2.4, 1.9);
    let mut r = Recorder::new();
    let half = LoopProgram::polygon(vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]).unwrap();
    let half = solid(&mut r, half, len(1.0), [0.0; 3], None);
    // An eighth of a turn lifts the bar's edge by its height over `SQRT_2`.
    let up = Band::linear(Tol::witness()).unwrap().zero() * SQRT_2;
    let far = slides(&mut r, (lo, hi), up);
    let bar = LoopProgram::polygon_expr([
        [len(0.5), len(1.0 + 5.5 * up)],
        [len(0.9), far],
        [len(0.9), len(1.3)],
        [len(0.5), len(1.3)],
    ]);
    let at = [0.0, 0.8 - FRAC_1_SQRT_2, 1.0 - FRAC_1_SQRT_2];
    let bar = solid(&mut r, bar, len(0.2), at, Some(8));
    let both = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![half.into(), bar.into()]),
    });
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    let v = driven(&r, 6);
    let certified = v.accounting().certified.clone().expect("a measure");
    let clear = (hi + 1.0) / (hi - lo);
    assert!(
        clear - 0.02 < certified && certified < clear + 1e-9,
        "{certified} of {clear}: {:?}",
        v.receipt()
    );
}

/// The solids `a` and `b` assembled and fused, in the order given or the other.
fn fused(r: &mut Recorder, [a, b]: [RecipeNodeId; 2], swapped: bool) -> RecipeNodeId {
    let members = if swapped { [b, a] } else { [a, b] };
    let both = r.insert(Node::Assemble {
        members: Bodies::spelled(members.map(Into::into).to_vec()),
    });
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    })
}

/// **Two faces that stand clear of each other certify, though their planes
/// are in the gap**: the block over the cube, leaning so little that whether
/// the two planes are parallel is undecided, and a block beside a cube halved
/// along a diagonal, whose underside slides through the plane of its top. Red
/// where the planes' undecided reading stays on the record of a pair that
/// holds nothing.
#[test]
fn two_faces_that_stand_clear_certify_whatever_their_planes_do() {
    let mut r = Recorder::new();
    let both = assembled(&mut r, ([Some(5.0), None], (21.0, 24.0)));
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    certifies_whole("over", &r);

    for heights in [(-60.0, 60.0), (-3.0, 3.0)] {
        for swapped in [false, true] {
            let r = beside(&HALF, [(0.7, 0.95), (0.75, 0.95)], heights, swapped);
            certifies_whole(&format!("beside, {heights:?}, {swapped}"), &r);
        }
    }
    // Near the end of the cut, 0.03 and 0.14 off it.
    for at in [[(0.34, 0.476), (0.698, 0.969)], [(0.3, 0.5), (0.9, 0.95)]] {
        for heights in [(-60.0, 60.0), (4.0, 6.0)] {
            let r = beside(&HALF, at, heights, false);
            certifies_whole(&format!("beside at {at:?}, {heights:?}"), &r);
        }
    }
}

/// A cube halved along a diagonal, and one with a square notch.
const HALF: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
const NOTCHED: [(f64, f64); 6] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 0.4),
    (0.4, 0.4),
    (0.4, 1.0),
    (0.0, 1.0),
];

/// `outline` a metre high, and a block over `x` and `y` whose underside
/// slides over `heights`, in ε, about the plane of the other's top.
fn beside(
    outline: &[(f64, f64)],
    [x, y]: [(f64, f64); 2],
    heights: (f64, f64),
    swapped: bool,
) -> Recorder {
    let mut r = Recorder::new();
    let low = LoopProgram::polygon(outline.to_vec()).unwrap();
    let low = solid(&mut r, low, len(1.0), [0.0; 3], None);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let under = slides(&mut r, heights, eps);
    let block = LoopProgram::polygon_expr([
        [len(x.0), under.clone()],
        [len(x.1), under],
        [len(x.1), len(2.0)],
        [len(x.0), len(2.0)],
    ]);
    // Turned a quarter about `x`, it is extruded to `-y`.
    let block = solid(&mut r, block, len(y.1 - y.0), [0.0, y.1, 0.0], Some(4));
    fused(&mut r, [low, block], swapped);
    r
}

/// **A block in a notch is not shown clear**, 0.05 off it: no one direction
/// parts the two faces. Pinned at what it gives
/// (`work/selftouch/a-face-in-anothers-notch-is-not-shown-clear-of-it.md`):
/// the parts whose heights are past the gap certify, and the rest is refused.
#[test]
fn a_block_in_a_notch_certifies_outside_the_gap_alone() {
    let r = beside(&NOTCHED, [(0.45, 0.8), (0.45, 0.8)], (-60.0, 60.0), false);
    let v = driven(&r, 6);
    let certified = v.accounting().certified.clone().expect("a measure");
    assert!(
        (certified - 0.8125).abs() < 1e-9,
        "{certified}: {:?}",
        v.receipt()
    );
    let r = beside(&NOTCHED, [(0.45, 0.8), (0.45, 0.8)], (4.0, 6.0), false);
    let receipt = driven(&r, 6).receipt();
    assert_eq!((receipt.certified, receipt.splits), (0, 0), "{receipt:?}");
}

/// A block beside the halved cube, its underside `up` ε over the plane of the
/// top at every member and its corner nearest the cut sliding in `x` from `lo`
/// to `hi`, where the cut stands at 0.5.
fn slid_beside(up: f64, (lo, hi): (f64, f64)) -> Recorder {
    let mut r = Recorder::new();
    let half = LoopProgram::polygon(vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]).unwrap();
    let half = solid(&mut r, half, len(1.0), [0.0; 3], None);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let x = slides(&mut r, (lo - 1.0, hi - 1.0), 1.0);
    let foot = len(1.0 + up * eps);
    let block = LoopProgram::polygon_expr([
        [x.clone(), foot.clone()],
        [len(0.95), foot],
        [len(0.95), len(2.0)],
        [x, len(2.0)],
    ]);
    let block = solid(&mut r, block, len(0.2), [0.0, 0.7, 0.0], Some(4));
    fused(&mut r, [half, block], false);
    r
}

/// **A box is divided where a smaller one shows the two faces clear**, though
/// their planes' own reading is in the band at every member: a block that
/// leans over the cube, from where it is clear, certifies over the parts that are.
/// Red where the proof that did not close leaves nothing, so that the planes'
/// reading refuses the box for good. One that slides beside the cut, in the
/// gap over the plane of the top, is clear at every member, and is shown so over the
/// whole box in one leaf. Without the read door's early form (`geom_core`'s
/// `sym::read`, its third method) it takes two.
#[test]
fn a_box_is_divided_where_a_part_shows_the_faces_clear() {
    let r = slid_beside(5.0, (0.6, 0.8));
    assert_eq!(certifies_whole("the slide", &r), 1);

    let mut r = Recorder::new();
    let both = assembled(&mut r, ([Some(5.0), None], (18.0, 24.0)));
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    let v = driven(&r, 6);
    let certified = v.accounting().certified.clone().expect("a measure");
    assert!(
        (certified - 0.656_25).abs() < 1e-9,
        "{certified}: {:?}",
        v.receipt()
    );
    assert_eq!(v.receipt().splits, 6, "{:?}", v.receipt());
}

/// **A box of which no part shows them clear is refused at once**: the block
/// in the gap over the cube itself, its far end sliding inside the gap. Red
/// where a proof that no smaller box closes asks for a split.
#[test]
fn a_box_that_no_part_shows_clear_is_not_divided() {
    let mut r = Recorder::new();
    let both = assembled(&mut r, ([Some(5.0), None], (4.0, 6.0)));
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
    let receipt = driven(&r, 6).receipt();
    assert_eq!((receipt.certified, receipt.splits), (0, 0), "{receipt:?}");
}

/// **So does a curved face beside a flat one**: a round post standing beside
/// the halved cube, whose top slides through the plane of the post's foot.
/// Red where the gap along the world's `z` stays on the record of two faces
/// that another direction parts.
#[test]
fn a_post_beside_a_cut_cube_certifies_as_the_top_slides_through_its_foot() {
    for (lo, hi) in [(-60.0, 60.0), (4.0, 6.0)] {
        for swapped in [false, true] {
            let mut r = Recorder::new();
            let eps = Band::linear(Tol::witness()).unwrap().zero();
            let top = slides(&mut r, (lo, hi), eps);
            let half = LoopProgram::polygon(vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]).unwrap();
            let half = solid(&mut r, half, top, [0.0; 3], None);
            let round = LoopProgram::circle(0.85, 0.85, 0.12).unwrap();
            let post = solid(&mut r, round, len(0.5), [0.0, 0.0, 1.0], None);
            fused(&mut r, [half, post], swapped);
            certifies_whole(&format!("{lo}..{hi}, {swapped}"), &r);
        }
    }
}

/// **A box is divided where a smaller one shows the curved pair apart**,
/// though the gap along the world's `z` is in the band at every member: the
/// post stands 5ε over the plane of the top, and the cut slides under it from
/// where the two are apart. It reaches the post's rim at 0.84 of the box, and
/// the drive divides three times, so six eighths are all that can certify. Red
/// where the axis's gap speaks alone, and says that no split helps, and where
/// a direction left undecided stays beside the gap that parts the two (five
/// eighths).
#[test]
fn a_box_is_divided_where_a_part_shows_a_post_apart() {
    let mut r = Recorder::new();
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    // The cut reaches the post's rim at 1.53.
    let side = slides(&mut r, (-0.1, 0.65), 1.0);
    let half = LoopProgram::polygon_expr([
        [len(0.0), len(0.0)],
        [side.clone(), len(0.0)],
        [len(0.0), side],
    ]);
    let half = solid(&mut r, half, len(1.0), [0.0; 3], None);
    let round = LoopProgram::circle(0.85, 0.85, 0.12).unwrap();
    let post = solid(&mut r, round, len(0.5), [0.0, 0.0, 1.0 + 5.0 * eps], None);
    fused(&mut r, [half, post], false);
    let v = driven(&r, 3);
    let certified = v.accounting().certified.clone().expect("a measure");
    assert!(
        (certified - 0.75).abs() < 1e-9,
        "{certified}: {:?}",
        v.receipt()
    );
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

/// The outline of a cube and a part in its notch or beside its cut, of which
/// the part's foot is a quarter over the cube's and its top slides over
/// `proud`, in metres, about the plane of the cube's top. They touch nowhere.
fn standing_in(outline: &[(f64, f64)], part: LoopProgram<Formula>, proud: (f64, f64)) -> Recorder {
    let mut r = Recorder::new();
    let low = LoopProgram::polygon(outline.to_vec()).unwrap();
    let low = solid(&mut r, low, len(1.0), [0.0; 3], None);
    let high = slides(&mut r, (proud.0 - 0.25, proud.1 - 0.25), 1.0);
    let part = solid(&mut r, part, high, [0.0, 0.0, 0.25], None);
    fused(&mut r, [low, part], false);
    r
}

/// **A part whose top slides through flush with its neighbour's certifies on
/// both sides of it**, whichever side the nominal is on or flush: the part's
/// corners are in the neighbour's box on one side and not on the other, and
/// the two are apart throughout. A post beside a cut certifies whole; a block
/// in a notch, but for the eighth on each side of flush, where the two tops
/// are in the band of one plane and no direction parts them
/// (`work/selftouch/a-face-in-anothers-notch-is-not-shown-clear-of-it.md`).
/// Red where the box says whether the pair leaves a name.
#[test]
fn a_part_whose_top_slides_through_flush_certifies_on_both_sides() {
    for proud in [(-1e-3, 1e-3), (-1.5e-3, 5e-4), (-5e-4, 1.5e-3)] {
        let post = LoopProgram::circle(0.85, 0.85, 0.12).unwrap();
        let r = standing_in(&HALF, post, proud);
        certifies_whole(&format!("a post, {proud:?}"), &r);
    }
    let block = LoopProgram::polygon(vec![(0.6, 0.6), (0.8, 0.6), (0.8, 0.8), (0.6, 0.8)]).unwrap();
    let v = driven(&standing_in(&NOTCHED, block, (-1e-3, 1e-3)), 3);
    let certified = v.accounting().certified.clone().expect("a measure");
    assert!(
        (certified - 0.75).abs() < 1e-9,
        "{certified}: {:?}",
        v.receipt()
    );
}

/// **Two parts that touch on record are not shown apart, though the touch is
/// at a crossing of two edges**, with every corner of each outside the other
/// and the pin within the hole's reach: a pin hangs in a hole, and its ridge
/// crosses the edge of a tooth of it. The union's record names the pair, and
/// not where the ridge is off the tooth. Red where a touch on record counts
/// only at a corner or over a face.
#[test]
fn a_ridge_that_crosses_a_tooth_is_not_shown_apart() {
    for (off, touch) in [(0.0, true), (1e-3, false)] {
        let mut r = Recorder::new();
        let tooth = [(-0.5, 0.2), (-0.3, 0.0), (-0.5, -0.2)];
        let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
        let hole = LoopProgram::polygon([&corners[..], &tooth[..]].concat()).unwrap();
        let square = vec![(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let frame = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon(square).unwrap().into(), hole.into()],
            ids: Vec::new(),
            on: None,
        }));
        let frame = r.insert(Node::Extrude {
            profile: frame.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        });
        let frame = r.in_world_by(frame, fixture::turned_to([0.0; 3], &[]));
        let ridge = vec![(-0.3 + off, 0.0), (-0.1, -0.1), (-0.1, 0.1)];
        let ridge = LoopProgram::polygon(ridge).unwrap();
        let pin = solid(&mut r, ridge, len(0.2), [0.0, 0.1, 0.5], Some(4));
        let union = fused(&mut r, [frame, pin], false);
        let ev: Evaluation<f64> = evaluate(
            &r.doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let held = ev.stand(union).expect("the union builds");
        let named: Vec<_> = (held.marks().iter())
            .filter(|m| m.candidate().is_some())
            .map(|m| m.site.name)
            .collect();
        // Named by the census that finds the touch, and by the one that holds
        // it on record.
        let both = ["census_edge_edge", "census_backstop_solids"].repeat(2);
        let expected = if touch { both } else { vec![] };
        assert_eq!(named, expected, "{off} off the tooth");
    }
}

/// **Two parts that rest on one another certify as one slides past the
/// other's end**: a block on the top of an angle, over its notch, whose end
/// passes the level of the point of the angle's arm. The touch is one at every
/// member, and the two ends are nowhere near. Red where the extents of two
/// parts that touch on record are compared: the levels are open over the box,
/// and nothing rests on them.
#[test]
fn a_block_that_rests_certifies_as_its_end_slides_past_the_others() {
    let pointed = [
        (0.0, 0.0),
        (0.9, 0.0),
        (1.0, 0.2),
        (0.9, 0.4),
        (0.4, 0.4),
        (0.4, 1.0),
        (0.0, 1.0),
    ];
    for swapped in [false, true] {
        let mut r = Recorder::new();
        let low = LoopProgram::polygon(pointed.to_vec()).unwrap();
        let low = solid(&mut r, low, len(1.0), [0.0; 3], None);
        let end = slides(&mut r, (-1e-3, 1e-3), 1.0);
        let block = LoopProgram::polygon_expr([
            [len(0.2), len(0.6)],
            [end.clone(), len(0.6)],
            [end, len(0.9)],
            [len(0.2), len(0.9)],
        ]);
        let block = solid(&mut r, block, len(0.5), [0.0, 0.0, 1.0], None);
        fused(&mut r, [low, block], swapped);
        assert_eq!(certifies_whole(&format!("swapped {swapped}"), &r), 1);
    }
}
