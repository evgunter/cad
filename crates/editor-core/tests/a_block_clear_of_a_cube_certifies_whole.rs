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
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    RecipeNodeId, TargetAxis, UnitSym, VarDecl, VarName,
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
    by: f64,
    at: [f64; 3],
    turned: Option<u64>,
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
    let cube = solid(r, square(1.0), 1.0, [0.0; 3], None);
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
    let block = solid(r, leaning, 0.2, [0.0, 0.6, 0.0], Some(4));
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
    let corner = solid(&mut cut, square(0.2), 0.2, [-0.1; 3], None);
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
    let half = solid(&mut r, half, 1.0, [0.0; 3], None);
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
    let bar = solid(&mut r, bar, 0.2, at, Some(8));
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
fn fused(r: &mut Recorder, [a, b]: [RecipeNodeId; 2], swapped: bool) {
    let members = if swapped { [b, a] } else { [a, b] };
    let both = r.insert(Node::Assemble {
        members: Bodies::spelled(members.map(Into::into).to_vec()),
    });
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into()]),
    });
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
    let low = solid(&mut r, low, 1.0, [0.0; 3], None);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let under = slides(&mut r, heights, eps);
    let block = LoopProgram::polygon_expr([
        [len(x.0), under.clone()],
        [len(x.1), under],
        [len(x.1), len(2.0)],
        [len(x.0), len(2.0)],
    ]);
    // Turned a quarter about `x`, it is extruded to `-y`.
    let block = solid(&mut r, block, y.1 - y.0, [0.0, y.1, 0.0], Some(4));
    fused(&mut r, [low, block], swapped);
    r
}

/// **A block in a notch is not shown clear**, 0.05 off it: no one direction
/// parts the two faces. Pinned at what it gives
/// (`work/boxfinish/a-face-in-anothers-notch-is-not-shown-clear-of-it.md`):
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
    let half = solid(&mut r, half, 1.0, [0.0; 3], None);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let x = slides(&mut r, (lo - 1.0, hi - 1.0), 1.0);
    let foot = len(1.0 + up * eps);
    let block = LoopProgram::polygon_expr([
        [x.clone(), foot.clone()],
        [len(0.95), foot],
        [len(0.95), len(2.0)],
        [x, len(2.0)],
    ]);
    let block = solid(&mut r, block, 0.2, [0.0, 0.7, 0.0], Some(4));
    fused(&mut r, [half, block], false);
    r
}

/// **A box is divided where a smaller one shows the two faces clear**, though
/// their planes' own reading is in the band at every member: a block that
/// slides beside the cut in the gap over the plane of the top certifies whole
/// in parts, and one leaning over the cube from where it is clear. Red where
/// the proof that did not close leaves nothing, so that the planes' reading
/// refuses the box for good.
#[test]
fn a_box_is_divided_where_a_part_shows_the_faces_clear() {
    let r = slid_beside(5.0, (0.6, 0.8));
    assert_eq!(certifies_whole("the slide", &r), 2);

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

/// What a drive certifies of a pose, in words.
fn certified_of(what: &str, r: &Recorder, max_depth: u32) -> f64 {
    let clock = std::time::Instant::now();
    let v = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_depth,
            max_leaves: 512,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let ms = clock.elapsed().as_millis();
    let certified = v.accounting().certified.clone().expect("a measure");
    let refused: Vec<_> = v.refused().iter().take(3).map(|l| format!("{:?}", l.reason)).collect();
    eprintln!("PROBE {what}: certified {certified} {ms}ms {:?} {refused:?}", v.receipt());
    certified
}

#[test]
fn probe_a_split_would_decide() {
    for (lo, hi) in [(21.0, 24.0), (18.0, 24.0), (15.0, 24.0), (12.0, 24.0), (18.0, 22.0)] {
        let mut r = Recorder::new();
        let both = assembled(&mut r, ([Some(5.0), None], (lo, hi)));
        r.insert(Node::Union {
            members: Bodies::spelled(vec![both.into()]),
        });
        certified_of(&format!("over {lo}..{hi}"), &r, 8);
    }
    for up in [5.0, 0.0, 30.0] {
        for range in [(0.6, 0.8), (0.5 + 1e-7, 0.8), (0.5 + 1e-8, 0.8), (0.5 + 1e-8, 0.65), (0.5, 0.8)] {
            certified_of(&format!("beside up {up} x {range:?}"), &slid_beside(up, range), 8);
        }
    }
}

/// The halves of the boxes above, each driven alone.
#[test]
fn probe_the_halves_alone() {
    for range in [(0.6, 0.7), (0.7, 0.8), (0.6, 0.65), (0.55, 0.6), (0.51, 0.52)] {
        certified_of(&format!("half, beside up 5 x {range:?}"), &slid_beside(5.0, range), 8);
    }
    for (lo, hi) in [(20.5, 24.0), (20.1, 22.0)] {
        let mut r = Recorder::new();
        let both = assembled(&mut r, ([Some(5.0), None], (lo, hi)));
        r.insert(Node::Union {
            members: Bodies::spelled(vec![both.into()]),
        });
        certified_of(&format!("half, over {lo}..{hi}"), &r, 8);
    }
}

/// `outline` a metre high, and a block over `x` and `y` whose underside
/// slides through the plane of the other's top.
fn beside_at(outline: &[(f64, f64)], [x, y]: [(f64, f64); 2], heights: (f64, f64)) -> Recorder {
    let mut r = Recorder::new();
    let low = solid(&mut r, LoopProgram::polygon(outline.to_vec()).unwrap(), 1.0, [0.0; 3], None);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let under = slides(&mut r, heights, eps);
    let block = LoopProgram::polygon_expr([
        [len(x.0), under.clone()],
        [len(x.1), under],
        [len(x.1), len(2.0)],
        [len(x.0), len(2.0)],
    ]);
    // Turned a quarter about `x`, it is extruded to -y.
    let block = solid(&mut r, block, y.1 - y.0, [0.0, y.1, 0.0], Some(4));
    fused(&mut r, [low, block], false);
    r
}

/// Blocks beside a solid by centimetres, wherever they stand along it.
#[test]
fn probe_where_the_block_stands() {
    let half = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
    let ell = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.4), (0.4, 0.4), (0.4, 1.0), (0.0, 1.0)];
    for heights in [(-60.0, 60.0), (4.0, 6.0), (-0.5, 0.5), (11.0, 60.0)] {
        for (what, outline, at) in [
            ("the row's place", &half[..], [(0.7, 0.95), (0.75, 0.95)]),
            ("half, 0.027 off", &half[..], [(0.34, 0.476), (0.698, 0.969)]),
            ("half, 0.14 off", &half[..], [(0.3, 0.5), (0.9, 0.95)]),
            ("notch, 0.05 off", &ell[..], [(0.45, 0.8), (0.45, 0.8)]),
            ("notch, 0.3 off", &ell[..], [(0.7, 0.9), (0.7, 0.9)]),
        ] {
            certified_of(&format!("place {what} {heights:?}"), &beside_at(outline, at, heights), 8);
        }
    }
}

/// A cube, and a block hovering `up` ε over its top whose near end slides
/// from `lo` to `hi`, its far end at `far`, over `y`: clear at no member.
fn hovering(outline: &[(f64, f64)], up: f64, (lo, hi): (f64, f64), far: f64, y: (f64, f64)) -> Recorder {
    let mut r = Recorder::new();
    let low = solid(&mut r, LoopProgram::polygon(outline.to_vec()).unwrap(), 1.0, [0.0; 3], None);
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let x = slides(&mut r, (lo - 1.0, hi - 1.0), 1.0);
    let foot = len(1.0 + up * eps);
    let block = LoopProgram::polygon_expr([
        [x.clone(), foot.clone()],
        [len(far), foot],
        [len(far), len(2.0)],
        [x, len(2.0)],
    ]);
    let block = solid(&mut r, block, y.1 - y.0, [0.0, y.1, 0.0], Some(4));
    fused(&mut r, [low, block], false);
    r
}

/// Boxes of which no part is clear: each split of one is spent for nothing.
#[test]
fn probe_splits_spent_for_nothing() {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let e = Band::linear(Tol::witness()).unwrap().zero();
    for (what, outline, range, far, y) in [
        ("over, off the middle", &square[..], (0.2, 0.4), 0.7, (0.1, 0.3)),
        ("over, through the middle", &square[..], (0.2, 0.4), 0.7, (0.4, 0.6)),
        ("over, through the middle off a cut", &square[..], (0.2, 0.37), 0.7, (0.4, 0.6)),
        ("over, near the middle", &square[..], (0.2, 0.4), 0.7, (0.4, 0.6001)),
        ("half, lapping the cut", &HALF[..], (0.3, 0.5), 0.95, (0.5, 0.7)),
        ("half, within the pads of the cut", &HALF[..], (0.5 + 10.0 * e, 0.5 + 30.0 * e), 0.95, (0.5, 0.7)),
        ("notch", &NOTCHED[..], (0.45, 0.6), 0.8, (0.45, 0.8)),
        ("half, partly clear", &HALF[..], (0.3, 0.8), 0.95, (0.5, 0.7)),
    ] {
        certified_of(&format!("spent: {what}"), &hovering(outline, 5.0, range, far, y), 7);
    }
}

/// A block in a notch or beside a rim that slides by a few ε across, its
/// underside leaning through the gap: driven, to see whether each leaf splits.
#[test]
fn probe_slides_by_the_band() {
    let e = Band::linear(Tol::witness()).unwrap().zero();
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    for up in [5.3, 3.7] {
        for (what, outline, range, far, y) in [
            ("on the cube, micro", &square[..], (0.3 - 3.0 * e, 0.3 + 3.0 * e), 0.7, (0.1, 0.3)),
            ("across the cube", &square[..], (0.3, 0.6), 0.7, (0.1, 0.3)),
            ("rim within the pads", &square[..], (1.0 + 12.0 * e, 1.0 + 20.0 * e), 1.5, (0.1, 0.3)),
            ("rim about the pads", &square[..], (1.0 + 20.0 * e, 1.0 + 40.0 * e), 1.5, (0.1, 0.3)),
            ("rim at the pads' edge", &square[..], (1.0 + 13.5 * e, 1.0 + 14.5 * e), 1.5, (0.1, 0.3)),
            ("notch, micro", &NOTCHED[..], (0.45 - 3.0 * e, 0.45 + 3.0 * e), 0.8, (0.45, 0.8)),
        ] {
            certified_of(&format!("band: {what} up {up}"), &hovering(outline, up, range, far, y), 7);
        }
    }
}
