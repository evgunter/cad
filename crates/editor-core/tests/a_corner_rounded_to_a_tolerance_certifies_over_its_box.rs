//! **A round whose radius has an everyday tolerance certifies**: a corner of
//! 45° between a flat side and a sloped one, filleted at 500 mm ± 1 mm, and
//! extruded 1 m.
//!
//! The round's wall is tangent to each side's. At a point the bound of the
//! touch reads it; a millimetre either way it is wider than the band, and the
//! touch is proved by its form. The leaf has to record what its member does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len, scl};

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    ProgramStep, ProgramTarget, Stop, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

const HALF: f64 = 1e-3;

#[test]
fn a_round_a_millimetre_either_way_certifies_whole() {
    let back = [len(1.0), len(3.0)];
    certifies(
        scl(-3.0),
        scl(3.0),
        vec![ProgramStep::FarEndTo(back.into())],
        1.0,
    );
}

/// **So does one no shorter in radius than its walls reach**: the round's
/// walls end `k` radii from the middle of its seam. The wedge there is read at
/// the walls' reach, bounded from above by what holds their vertices, and no
/// longer by the round's own radius. Red where which bound was taken, or that
/// the wall holds its vertices, is on the record.
fn beside_short_walls(k: f64) {
    let (radius, high) = (0.5_f64, 0.2);
    let flat = ((k * radius).powi(2) - (high / 2.0_f64).powi(2)).sqrt();
    let corner = flat + radius * std::f64::consts::FRAC_PI_8.tan();
    let steps = vec![
        ProgramStep::FarEndTo([len(corner + 1.2), len(1.2)].into()),
        ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(1.2)].into())),
    ];
    certifies(scl(1.0), scl(1.0), steps, high);
}

#[test]
fn a_round_beside_walls_half_its_radius_long_certifies_whole() {
    beside_short_walls(0.5);
}

#[test]
fn a_round_beside_walls_just_short_of_its_radius_certifies_whole() {
    beside_short_walls(0.9);
}

#[test]
fn a_round_beside_walls_as_long_as_its_radius_certifies_whole() {
    beside_short_walls(1.0);
}

/// The sketch from the origin along `x`, rounded at 0.5 m ± [`HALF`] toward
/// `(dx, dy)`, on by `then` and back to its start, extruded `high`: one leaf
/// certifies it.
fn certifies(dx: Formula, dy: Formula, then: Vec<ProgramStep<Formula>>, high: f64) {
    let mut r = Recorder::new();
    let s = VarName::from_static("s");
    r.push(DocEdit::DeclareVar {
        name: s.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -HALF,
                hi: HALF,
            }),
        }),
    });
    let radius = Formula::add(len(0.5), Formula::named(s, Dimension::Length)).unwrap();
    let mut steps = vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Fillet(radius),
        ProgramStep::Toward { dx, dy },
    ];
    steps.extend(then);
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let sketch = LoopProgram::Chain(steps);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![sketch.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(high),
        slide: editor_core::straight(),
    });
    let verdict = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let refused: Vec<String> = (verdict.refused().iter())
        .map(|leaf| format!("{:?}", leaf.reason).chars().take(400).collect())
        .collect();
    assert!(refused.is_empty(), "{refused:?}");
}
