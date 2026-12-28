//! **Two overlapping discs certify over a box on where one of them stands.** The
//! rim of each crosses the wall of the other, and where on the rim it does moves
//! with the box. The crossing is stated in closed form, so its point lies on the
//! other wall for every member, and the chord where the walls meet runs along both.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, ang, body_read, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, VerdictVector, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, BodyRead, CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Formula, FreeVar,
    LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// How a disc's rim is drawn: the whole circle, or two arcs that meet on the x axis.
#[derive(Clone, Copy, Debug)]
enum Rim {
    Whole,
    Halves,
}

/// What is made of the two.
#[derive(Clone, Copy, Debug)]
enum Made {
    Union,
    Intersection,
    Difference,
}

/// Two discs of radius 1, the second about `(x, 0.17)` and `tall` high, over the box
/// `± half` of `x`.
fn discs((rim, made): (Rim, Made), tall: f64, x: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("x");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: x,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let mut disc = |centre: [Formula; 2], height: f64| {
        let radius = len(1.0);
        let circle = match rim {
            Rim::Whole => LoopProgram::Circle { centre, radius },
            Rim::Halves => LoopProgram::CircleSplit {
                centre,
                radius,
                n: 2,
                phase: ang(0.0),
            },
        };
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![circle.into()],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        })
    };
    let first = disc([len(0.0), len(0.0)], 1.0);
    let at = Formula::named(name, Dimension::Length);
    let second = disc([at, len(0.17)], tall);
    let space = r.doc.node_space(first).expect("the first disc's space");
    let read = BodyRead::plain(body_read(&r.doc, second.into()));
    let second = r.insert(Node::place(
        read,
        Operand::Var(space),
        editor_core::stand().bundle(),
    ));
    let [a, b] = [first, second].map(|n| BodyRead::plain(body_read(&r.doc, n.into())));
    r.insert(match made {
        Made::Union => Node::Union {
            members: Bodies::spelled(vec![a, b]),
        },
        Made::Intersection => Node::Intersect {
            members: Bodies::spelled(vec![a, b]),
        },
        Made::Difference => Node::Subtract {
            from: a,
            tool: Bodies::spelled(vec![b]),
        },
    });
    r.doc
}

/// The leaves that certify `how` over `± half`, none refused, and that members at
/// the box's ends and beside its middle leave the middle's record.
fn leaves(how: (Rim, Made), tall: f64, half: f64, most: usize) -> usize {
    let doc = discs(how, tall, 1.2, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: most,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let refused = verdict.refused().first().map(|l| &l.reason);
    assert!(refused.is_none(), "{how:?}, {tall} high: {refused:?}");
    let record = |x: f64| {
        let doc = discs(how, tall, x, half);
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        VerdictVector::of(&ev)
    };
    let middle = record(1.2);
    for by in [-half, -1e-2 * half, 1e-2 * half, half] {
        let differ = middle.differing(&record(1.2 + by));
        assert!(
            differ.is_empty(),
            "{how:?}, {tall} high, {by:e}: {differ:?}"
        );
    }
    verdict.receipt().certified
}

/// A thousand bands either way.
fn narrow() -> f64 {
    (Tol::witness().eps() * 1e-3).sqrt()
}

/// One leaf holds the box, ±1e-6 at the default ε, for each way to draw the rims and
/// each way to join the discs, level and with one twice as tall. Red where a rim's
/// crossing is one number for the whole box, and where a magnitude stands in it.
#[test]
fn two_discs_certify_in_one_leaf_however_their_rims_are_drawn() {
    for rim in [Rim::Whole, Rim::Halves] {
        for made in [Made::Union, Made::Intersection, Made::Difference] {
            for tall in [1.0, 2.0] {
                assert_eq!(
                    leaves((rim, made), tall, narrow(), 1),
                    1,
                    "{rim:?} {made:?}"
                );
            }
        }
    }
}

/// **Ten times as wide, a few splits do.** What a leaf leaves open there goes with
/// the square of its width.
#[test]
fn two_discs_over_a_wider_box_certify_in_a_few_leaves() {
    let got = leaves((Rim::Whole, Made::Union), 1.0, 10.0 * narrow(), 8);
    assert!((2..=8).contains(&got), "{got} leaves");
}
