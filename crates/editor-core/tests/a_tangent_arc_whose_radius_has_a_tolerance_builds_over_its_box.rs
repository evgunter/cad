//! **A sketch whose arc's radius has a tolerance certifies over its box**, the
//! arc typed as the tangent of the side before it: a 3 m square, its corner
//! `(3, 3)` rounded at 1 m ± 1 mm, extruded 1 m.
//!
//! The arc's sweep is read on the side of the tangent that its end was
//! decided on: over any other spelling the extrude's reading of the edge
//! against its mapped source stays open.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::fixture::{self, Recorder, len};

use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, Stand, Stop,
    UnitSym, ValuePayload, VarDecl, VarName,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Sym, Tol};

const HALF: f64 = 1e-3;

/// `base − s`: the radius is `1 + s`.
fn less(base: f64) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    Formula::sub(len(base), s).unwrap()
}

/// The sweep is a quarter turn at every radius. Its enclosure is as wide as
/// that of the slope it is read from, `1 ± 2·HALF`, and no wider.
#[test]
fn a_tangent_arc_a_millimetre_either_way_certifies_whole() {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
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
    let point = |x: Formula, y: Formula| ProgramTarget::Point([x, y].into());
    let square = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::LineTo(point(len(3.0), len(0.0))),
        ProgramStep::LineTo(point(len(3.0), less(2.0))),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: point(less(2.0), len(3.0)),
        }),
        ProgramStep::Tangent,
        ProgramStep::Line(less(2.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![square.into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    let doc = r.doc;
    let s = doc
        .resolve_var(&VarName::from_static("s").into())
        .expect("the radius's variable");
    let axis = BoxAxis::Varying {
        lo: -HALF,
        hi: HALF,
    };
    let options = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(s, axis)])))),
        ..EvalOptions::default()
    };
    fixture::in_session(|| {
        let over: Evaluation<Sym<Interval>> = editor_core::test_support::evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &options,
            Tol::witness(),
        );
        if let Some(error) = over.node_error(solid) {
            let text: String = format!("{:?}", error.kind).chars().take(400).collect();
            panic!("the extrude refuses over the box: {text}");
        }
        let open: usize = over
            .stands()
            .filter_map(|(_, stand)| stand.ok())
            .map(|stand| stand.escalations().len())
            .sum();
        assert_eq!(open, 0, "readings left open over the box");
        let Ok(Stand::Value(value)) = over.stand(profile) else {
            panic!("the profile has a value");
        };
        let ValuePayload::Profile(sketch) = &value.payload else {
            panic!("a profile's value is a profile");
        };
        let sweep = sketch.validated.regions()[0]
            .outer()
            .segments()
            .iter()
            .find_map(|segment| match segment.kind {
                profile::SegmentKind::Arc { arc, .. } => Some(arc.sweep),
                _ => None,
            })
            .expect("the corner's arc");
        let (lo, hi) = (sweep.lo(), sweep.hi());
        assert!(lo <= std::f64::consts::FRAC_PI_2 && std::f64::consts::FRAC_PI_2 <= hi);
        assert!(hi - lo <= 4.1 * HALF, "the sweep is read over [{lo}, {hi}]");
    });
    let verdict = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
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
