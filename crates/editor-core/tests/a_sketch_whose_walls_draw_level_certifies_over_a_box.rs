//! **A sketch is read over a box as its members are, wherever its walls
//! draw level**: which reading settles a pair of segments turns there with
//! nothing meeting, and the record holds the pair's answer alone
//! (`profile::Gate::SegmentsMeet`). Each sketch is driven over `s = 0 ± half`,
//! which moves the coordinates written with a `true`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, scl, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopEntry, LoopProgram, Node,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, UnitSym, VarName,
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

fn walls<const N: usize>(corners: [(C, C); N]) -> LoopProgram<Formula> {
    LoopProgram::polygon_expr(corners.map(|(x, y)| [at(x), at(y)]))
}

const fn k(x: f64) -> C {
    (x, false)
}

const fn s(x: f64) -> C {
    (x, true)
}

/// The document of one sketch, `s` at `value`.
fn sketch(
    loops: &[LoopEntry<Formula>],
    value: f64,
    half: f64,
) -> (ProfileDoc, editor_core::RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-sketch-whose-walls-draw-level", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("s"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.to_vec(),
            ids: Vec::new(),
            on: None,
        }),
    )
}

fn driven(loops: &[LoopEntry<Formula>], half: f64) -> ParamBoxVerdict {
    let (doc, _) = sketch(loops, 0.0, half);
    drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 8,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds")
}

/// Whether the member at `value` builds at `f64`.
fn builds(loops: &[LoopEntry<Formula>], value: f64) -> bool {
    let (doc, id) = sketch(loops, value, 1.0);
    editor_core::test_support::evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .node_error(id)
    .is_none()
}

/// The outline with a notch at its upper right, its shelf at `y = 2` and
/// its wall at `x = 4`.
fn notched() -> LoopProgram<Formula> {
    walls([
        (k(0.0), k(0.0)),
        (k(5.0), k(0.0)),
        (k(5.0), k(2.0)),
        (k(4.0), k(2.0)),
        (k(4.0), k(3.0)),
        (k(0.0), k(3.0)),
    ])
}

/// **Each certifies in one leaf, at every width.** Red with a pair's
/// screens on the record: the first two bisect to the budget, where two
/// spans end level by construction, and the rest are refused as flips
/// besides, where one end slides past another.
#[test]
fn a_sketch_whose_walls_draw_level_certifies_whole() {
    let ell = |x: f64| {
        walls([
            (k(0.0), k(0.0)),
            (k(2.0), k(0.0)),
            (k(2.0), k(1.0)),
            (s(x), k(1.0)),
            (s(x), k(2.0)),
            (k(0.0), k(2.0)),
        ])
    };
    let square = |x: f64, y: f64| {
        walls([
            (s(x), k(y)),
            (s(x + 1.0), k(y)),
            (s(x + 1.0), k(y + 0.5)),
            (s(x), k(y + 0.5)),
        ])
    };
    // A slot between `x = s` and `x = 2 + s`, its ends half circles.
    let point = |x: C, y: f64| ProgramTarget::Point([at(x), len(y)].into());
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let bow = |target| ProgramStep::ArcTo(ProgramArcData::End { target });
    let slot = LoopProgram::Chain(vec![
        ProgramStep::Start([at(s(1.0)), len(0.5)].into()),
        toward(1.0, 0.0),
        ProgramStep::Line(len(2.5)),
        ProgramStep::Tangent,
        bow(point(s(3.5), 1.5)),
        ProgramStep::Tangent,
        ProgramStep::Line(len(2.5)),
        ProgramStep::Tangent,
        bow(ProgramTarget::StartArriving),
    ]);
    let sketches: [(&str, Vec<LoopEntry<Formula>>); 7] = [
        (
            "a slot whose end draws level with a wall",
            vec![notched().into(), slot.into()],
        ),
        ("an L's inner wall at 1", vec![ell(1.0).into()]),
        ("an L's inner wall at 1.2", vec![ell(1.2).into()]),
        (
            "an L turned by the 3-4-5 angle",
            vec![
                walls([
                    (k(0.0), k(0.0)),
                    (k(1.6), k(1.2)),
                    (k(1.0), k(2.0)),
                    (s(0.2), k(1.4)),
                    (s(-0.4), k(2.2)),
                    (k(-1.2), k(1.6)),
                ])
                .into(),
            ],
        ),
        (
            "a C whose lips draw level",
            vec![
                walls([
                    (k(0.0), k(0.0)),
                    (k(2.0), k(0.0)),
                    (k(2.0), k(1.0)),
                    (k(1.0), k(1.0)),
                    (k(1.0), k(1.5)),
                    (s(2.0), k(1.5)),
                    (s(2.0), k(2.0)),
                    (k(0.0), k(2.0)),
                ])
                .into(),
            ],
        ),
        (
            "a square hole level with a wall",
            vec![notched().into(), square(3.0, 1.0).into()],
        ),
        (
            "a round hole level with a shelf",
            vec![
                notched().into(),
                LoopProgram::Circle {
                    centre: [len(1.0), at(s(1.6))].into(),
                    radius: len(0.4),
                }
                .into(),
            ],
        ),
    ];
    for (name, loops) in &sketches {
        for half in [0.05, 1e-3, 1e-7] {
            let receipt = driven(loops, half).receipt();
            assert_eq!(
                (receipt.certified, receipt.splits),
                (1, 0),
                "{name}, ±{half:e}: {receipt:?}"
            );
        }
    }
}

/// **Walls that share no corner and touch at the box's low end, or cross
/// inside it, refuse there**: the wall of a slit slides until it stands on the other's, and
/// a hole's side until it stands on the outline's. The box is split, no
/// certified leaf reaches the touch, and the members at the middle and the
/// high end build.
#[test]
fn walls_that_touch_at_one_end_of_the_box_refuse_there() {
    // The second is wide against the band at every tolerance.
    for half in [1e-3, 100.0 * Tol::witness().eps()] {
        // Its walls stand `gap` apart at the nominal.
        let slit = |gap: f64| {
            walls([
                (k(0.0), k(0.0)),
                (k(3.0), k(0.0)),
                (k(3.0), k(3.0)),
                (s(1.0 + gap), k(3.0)),
                (s(1.0 + gap), k(2.0)),
                (k(2.0), k(2.0)),
                (k(2.0), k(1.0)),
                (k(1.0), k(1.0)),
                (k(1.0), k(3.0)),
                (k(0.0), k(3.0)),
            ])
        };
        let hole = walls([
            (s(half), k(1.0)),
            (s(1.0), k(1.0)),
            (s(1.0), k(1.5)),
            (s(half), k(1.5)),
        ]);
        for (name, loops) in [
            ("a slit that closes", vec![slit(half).into()]),
            (
                "a slit whose walls cross inside the box",
                vec![slit(half / 4.0).into()],
            ),
            ("a hole at the side", vec![notched().into(), hole.into()]),
        ] {
            assert!(!builds(&loops, -half), "{name}, ±{half:e}: the low end");
            assert!(builds(&loops, 0.0) && builds(&loops, half), "{name}");
            let verdict = driven(&loops, half);
            let receipt = verdict.receipt();
            assert!(receipt.refused > 0, "{name}, ±{half:e}: {receipt:?}");
            for leaf in verdict.certified() {
                for axis in leaf.box_.axes().values() {
                    let (lo, hi) = axis.span();
                    for at in [lo, 0.5 * (lo + hi), hi] {
                        assert!(
                            builds(&loops, at),
                            "{name}, ±{half:e}: a leaf over [{lo:e}, {hi:e}] certifies, and \
                             its member {at:e} refuses"
                        );
                    }
                }
            }
        }
    }
}

/// **A sketch with an ellipse arc certifies whole**: an ellipse whose long
/// semi-axis moves. Its form was asked where the sketch was drawn, and a
/// replay keeps the ellipse arc with nothing asked. Red where the two do not
/// log alike.
#[test]
fn a_sketch_with_an_ellipse_arc_certifies_whole() {
    let outline = LoopProgram::Ellipse {
        centre: [len(0.0), len(0.0)].into(),
        along: [scl(1.0), scl(0.0)],
        a: at(s(2.0)),
        b: len(1.0),
    };
    for half in [1e-6, 1e-3, 0.1] {
        let verdict = driven(&[outline.clone().into()], half);
        let refused: Vec<_> = verdict.refused().iter().map(|r| &r.reason).collect();
        assert!(refused.is_empty(), "±{half}: {refused:?}");
    }
}

/// **A half ellipse on two walls that lean certifies whole**, its floor moving under it.
/// Its corners are read past a leg that no half plane holds whole. Red where a pair found
/// clear leaves that on the record.
#[test]
fn a_half_ellipse_on_leaning_walls_certifies_whole() {
    let to = |x: C, y: C| ProgramStep::LineTo(ProgramTarget::Point([at(x), at(y)].into()));
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start([len(-2.5), at(s(-1.0))].into()),
        to(k(2.5), s(-1.0)),
        to(k(2.0), k(0.0)),
        ProgramStep::EllipseTo {
            c: [len(0.0), len(0.0)].into(),
            along: [scl(1.0), scl(0.0)],
            factor: scl(2.0),
            winding: geom_core::ArcSweep::Ccw,
            target: ProgramTarget::Point([len(-2.0), len(0.0)].into()),
        },
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    for half in [1e-6, 1e-3, 0.1] {
        let receipt = driven(&[outline.clone().into()], half).receipt();
        assert_eq!(
            (receipt.certified, receipt.splits),
            (1, 0),
            "±{half:e}: {receipt:?}"
        );
    }
}
