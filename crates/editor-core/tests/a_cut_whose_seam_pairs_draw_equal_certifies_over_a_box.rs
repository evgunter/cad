//! **A body cut through walls that draw equal is read over a box as its
//! members are**: the cut's seam is joined from pairs of ends, and which of
//! two pairs is the shorter turns inside the box while the body does not.
//! Each sketch is extruded 1 m, and its lower half is cut off by a slab. `s =
//! 0 ± half` moves the coordinates written with [`s`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len, scl};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// A coordinate: a base, and whether `s` is added to it.
type C = (f64, bool);

fn at((base, moves): C) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    if moves {
        Formula::add(len(base), s).unwrap()
    } else {
        len(base)
    }
}

const fn k(x: f64) -> C {
    (x, false)
}

const fn s(x: f64) -> C {
    (x, true)
}

/// A corner's coordinate with `s` taken from it.
fn less(x: f64) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    Formula::sub(len(x), s).unwrap()
}

fn walls<const N: usize>(corners: [(C, C); N]) -> LoopProgram<Formula> {
    LoopProgram::polygon_expr(corners.map(|(x, y)| [at(x), at(y)]))
}

/// `loops` extruded 1 m, less a slab over the lower half.
fn cut(loops: Vec<LoopProgram<Formula>>, half: f64) -> ProfileDoc {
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
    let slab_of = |r: &mut Recorder, loops, height| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        })
    };
    let body = slab_of(&mut r, loops, 1.0);
    let wide = [(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)];
    let slab = LoopProgram::polygon_expr(wide.map(|(x, y)| [len(x), len(y)]));
    let slab = slab_of(&mut r, vec![slab], 0.5);
    let origin = editor_core::Frame::translation([0.0, 0.0, 0.0]);
    let slab = r.against(body, slab, &origin);
    r.insert(Node::Subtract {
        from: body.into(),
        tool: slab.into(),
    });
    r.doc
}

/// The L whose inner corner is filleted, its wall at `x = 1 + s`: the two
/// straight runs that meet the fillet draw equal at `s = 0`.
fn filleted() -> LoopProgram<Formula> {
    let to = |x: C, y: C| ProgramStep::LineTo(ProgramTarget::Point([at(x), at(y)]));
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    LoopProgram::Chain(vec![
        ProgramStep::At([at(k(0.0)), at(k(0.0))]),
        to(k(2.0), k(0.0)),
        to(k(2.0), k(1.0)),
        toward(-1.0, 0.0),
        ProgramStep::Fillet(len(0.2)),
        toward(0.0, 1.0),
        ProgramStep::FarEndTo([at(s(1.0)), at(k(2.0))]),
        to(k(0.0), k(2.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// Sketches with walls that draw equal or level where `s = 0`.
fn level() -> Vec<(&'static str, Vec<LoopProgram<Formula>>)> {
    let ell = |x: f64, xs: bool, ys: bool| {
        walls([
            (k(0.0), k(0.0)),
            (k(2.0), k(0.0)),
            (k(2.0), (1.0, ys)),
            ((x, xs), (1.0, ys)),
            ((x, xs), k(2.0)),
            (k(0.0), k(2.0)),
        ])
    };
    // Mirrored about `x = 0`, the left side's corners moving the other way.
    let mirrored = |right: &[(C, f64)]| {
        let left = right.iter().rev().map(|&((x, moves), y)| {
            let x = if moves { less(-x) } else { len(-x) };
            [x, len(y)]
        });
        let corners: Vec<_> = right
            .iter()
            .map(|&(x, y)| [at(x), len(y)])
            .chain(left)
            .collect();
        LoopProgram::polygon_expr(corners)
    };
    let square = walls([
        (k(0.0), k(0.0)),
        (k(3.0), k(0.0)),
        (k(3.0), k(3.0)),
        (k(0.0), k(3.0)),
    ]);
    vec![
        ("an L by its wall", vec![ell(1.0, true, false)]),
        ("an L by its shelf", vec![ell(1.0, false, true)]),
        ("an L by both", vec![ell(1.0, true, true)]),
        (
            "an L turned by the 3-4-5 angle",
            vec![walls([
                (k(0.0), k(0.0)),
                (k(1.6), k(1.2)),
                (k(1.0), k(2.0)),
                (s(0.2), k(1.4)),
                (s(-0.4), k(2.2)),
                (k(-1.2), k(1.6)),
            ])],
        ),
        (
            "a T by its stem's width",
            vec![mirrored(&[
                (s(0.5), 0.0),
                (s(0.5), 1.0),
                (k(1.5), 1.0),
                (k(1.5), 2.0),
            ])],
        ),
        (
            "a T by its stem's place",
            vec![walls([
                (s(-0.5), k(0.0)),
                (s(0.5), k(0.0)),
                (s(0.5), k(1.0)),
                (k(1.5), k(1.0)),
                (k(1.5), k(2.0)),
                (k(-1.5), k(2.0)),
                (k(-1.5), k(1.0)),
                (s(-0.5), k(1.0)),
            ])],
        ),
        (
            "a U by its slot's width",
            vec![mirrored(&[
                (k(1.5), 0.0),
                (k(1.5), 2.0),
                (s(0.5), 2.0),
                (s(0.5), 1.0),
            ])],
        ),
        (
            "a U by its slot's depth",
            vec![walls([
                (k(0.0), k(0.0)),
                (k(3.0), k(0.0)),
                (k(3.0), k(2.0)),
                (k(2.0), k(2.0)),
                (k(2.0), s(1.0)),
                (k(1.0), s(1.0)),
                (k(1.0), k(2.0)),
                (k(0.0), k(2.0)),
            ])],
        ),
        (
            "a step of two treads",
            vec![walls([
                (k(0.0), k(0.0)),
                (k(3.0), k(0.0)),
                (k(3.0), k(1.0)),
                (s(2.0), k(1.0)),
                (s(2.0), k(2.0)),
                (k(1.0), k(2.0)),
                (k(1.0), k(3.0)),
                (k(0.0), k(3.0)),
            ])],
        ),
        (
            "a cross by its arm's width",
            vec![mirrored(&[
                (s(0.5), -2.0),
                (s(0.5), -0.5),
                (k(2.0), -0.5),
                (k(2.0), 0.5),
                (s(0.5), 0.5),
                (s(0.5), 2.0),
            ])],
        ),
        (
            "a C with level lips",
            vec![walls([
                (k(0.0), k(0.0)),
                (k(2.0), k(0.0)),
                (k(2.0), k(1.0)),
                (k(1.0), k(1.0)),
                (k(1.0), k(1.5)),
                (s(2.0), k(1.5)),
                (s(2.0), k(2.0)),
                (k(0.0), k(2.0)),
            ])],
        ),
        (
            "a square hole by one side",
            vec![
                square,
                walls([
                    (k(1.0), k(1.0)),
                    (s(2.0), k(1.0)),
                    (s(2.0), k(2.0)),
                    (k(1.0), k(2.0)),
                ]),
            ],
        ),
    ]
}

/// **Each certifies in one leaf.** Red with the order of a mutual round's
/// pairs on the record: each is refused as a flip of
/// `topo::GermJoinRead::Nearest`.
#[test]
fn a_cut_whose_seam_pairs_draw_equal_certifies_whole() {
    let round = ("an L with its inner corner round", vec![filleted()]);
    let all = core::iter::once((round, 1e-5)).chain(level().into_iter().map(|l| (l, 1e-3)));
    let mut open = Vec::new();
    for ((name, loops), half) in all {
        let doc = cut(loops, half);
        let v = drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &DriveConfig {
                max_leaves: 2,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{name}: the drive runs: {e:?}"));
        let refused: Vec<String> = v
            .refused()
            .iter()
            .map(|l| format!("{:?}", l.reason).chars().take(300).collect())
            .collect();
        if (v.certified().len(), refused.len()) != (1, 0) {
            open.push((name, half, v.receipt(), refused));
        }
    }
    assert!(open.is_empty(), "not whole in one leaf: {open:#?}");
}
