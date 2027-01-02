//! **A hole drilled beside a rounding leaves no pair of walls unread**, though
//! the boxes of the two walls meet: the rounding lies on a torus and the hole
//! about another axis, and the glue door says that they touch along no curve.
//! A drive certifies no leaf over a pair that nobody read.
//!
//! One hole's edge lies on the outer circle of the rounding's whole torus, so
//! the two surfaces touch at a point where neither face is. Their gap closes
//! there, and the hole's radius tells that it is no curve.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, along_y, ang, len, scl, turned_to};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive, witness_options};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    ProgramStep as Step, ProgramTarget, RecipeNodeId, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// `steps` turned fully about `y` and placed in the world at `(x, z)`.
fn turned(r: &mut Recorder, steps: Vec<Step<Formula>>, [x, z]: [f64; 2]) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps).into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(fixture::revolve_about(
        profile,
        (0.0, 0.0),
        along_y(),
        ang(TAU),
    ));
    r.in_world_by(solid, turned_to([x, 0.0, z], &[]))
}

fn to(x: f64, y: f64) -> Step<Formula> {
    Step::LineTo(ProgramTarget::Point([len(x), len(y)].into()))
}

fn toward(dx: f64, dy: f64) -> Step<Formula> {
    Step::Toward {
        dx: scl(dx),
        dy: scl(dy),
    }
}

/// A hub of radius 1 on a disc of radius 3, a rounding of radius 0.5 between
/// them about `(1.5, 0.5)`, and the disc's thickness free over `±half`; less a
/// hole of radius `hole` whose axis is `off` from the hub's, between the axes.
fn drilled(half: f64, hole: f64, off: f64) -> Recorder {
    let mut r = Recorder::new();
    let name = VarName::from_static("thick");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.5,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let under = Formula::neg(Formula::named(name, Dimension::Length)).unwrap();
    let flange = vec![
        Step::Start([len(0.0), under.clone()].into()),
        Step::LineTo(ProgramTarget::Point([len(3.0), under].into())),
        to(3.0, 0.0),
        toward(-1.0, 0.0),
        Step::Fillet(len(0.5)),
        toward(0.0, 1.0),
        Step::FarEndTo([len(1.0), len(2.0)].into()),
        to(0.0, 2.0),
        Step::LineTo(ProgramTarget::Start),
    ];
    let flange = turned(&mut r, flange, [0.0; 2]);
    let pin = vec![
        Step::Start([len(0.0), len(-2.0)].into()),
        to(hole, -2.0),
        to(hole, 1.0),
        to(0.0, 1.0),
        Step::LineTo(ProgramTarget::Start),
    ];
    let pin = turned(&mut r, pin, [off * FRAC_1_SQRT_2; 2]);
    r.insert(Node::Subtract {
        from: flange.into(),
        tool: Bodies::spelled(vec![pin.into()]),
    });
    r
}

/// The holes: one clear of the rounding's torus, and one whose edge is on the
/// torus's outer circle, of radius 2.
const HOLES: [(&str, f64, f64); 2] = [("clear", 0.2, 1.84), ("touching", 0.25, 2.25)];

/// Red where the glue door answers unread for a torus and a rod of another
/// axis, and for the second hole where it asks their gap alone.
#[test]
fn a_hole_beside_a_rounding_leaves_no_pair_unread() {
    for (what, hole, off) in HOLES {
        let r = drilled(1e-3, hole, off);
        let analyzed = analyzed_box(&r.doc, &AnalysisPolicy::default());
        let stop = editor_core::Stop::default();
        let built = editor_core::test_support::evaluate::<f64>(
            &r.doc,
            None,
            &stop.cancel,
            &witness_options(&analyzed, &stop),
            Tol::witness(),
        );
        for (id, stand) in built.stands() {
            let stand = stand.unwrap_or_else(|e| panic!("{what}: {id:?} builds: {e:?}"));
            let unread: Vec<_> = (stand.marks().iter())
                .filter_map(|m| Some((m.site.name, m.candidate()?)))
                .filter(|(_, (read, _))| !read.answered())
                .collect();
            assert!(unread.is_empty(), "{what}: {id:?} leaves {unread:?}");
        }
    }
}

/// **The hole that touches the whole torus certifies**, over a micrometre and
/// over a millimetre of the disc's thickness.
#[test]
fn a_hole_that_touches_the_roundings_whole_torus_certifies() {
    let (_, hole, off) = HOLES[1];
    for half in [1e-6, 1e-3] {
        let r = drilled(half, hole, off);
        let analyzed = analyzed_box(&r.doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 4,
            ..DriveConfig::default()
        };
        let stop = editor_core::Stop::default();
        let driven = drive(&r.doc, &analyzed, &config, &stop, Tol::witness()).expect("it drives");
        let refused: Vec<_> = driven.refused().iter().map(|l| &l.reason).collect();
        assert!(refused.is_empty(), "±{half:e}: {refused:?}");
        assert!(!driven.certified().is_empty(), "±{half:e}");
    }
}
