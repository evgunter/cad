//! **What a loft's two sections hold in common moves with neither where a
//! parameter parts them**: a corner that both hold is one vertex here and
//! two beside it, and a side that both hold is one edge here and two
//! beside it. So a measurement that reads either has no slope along that
//! parameter, where the cell's first section would give one with nothing to
//! say so, and a measurement of the rest of the body keeps its own.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::fixture::{self, Recorder};
use editor_core::stackup::{SensitivityOutcome, sensitivities};
use editor_core::test_support::evaluate;
use editor_core::*;
use geom_core::Tol;

/// A 2 × 2 square lofted to itself turned by `spins` about its corner at
/// the origin and slid by `slide` along `x`, and the gap from the top of a
/// block on the same square to each rim of the loft, by the rim's name.
fn gaps(slide: f64, spins: &[(Axis3, f64)]) -> (ProfileDoc, BTreeMap<String, VarId>) {
    let name = VarName::from_static("slide");
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: slide,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Normal { sigma: 1e-4 }),
        }),
    });
    let mut square = || {
        let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon(corners).unwrap().into()],
            ids: Vec::new(),
            on: None,
        }))
    };
    let (lower, upper, under) = (square(), square(), square());
    let mut station = vec![StationMove::Slide {
        along: Axis3::X,
        by: Formula::named(name, Dimension::Length),
    }];
    station.extend(spins.iter().map(|&(about, by)| StationMove::Spin {
        about,
        by: Formula::angle_in(by, quantity::RAD).unwrap(),
    }));
    let loft = r.insert(Node::Loft {
        first: lower.into(),
        first_id: None,
        then: vec![LoftSection {
            id: None,
            profile: upper.into(),
            station,
        }],
        matching: LoftMatch::InOrder,
        v_degree: Formula::count(1),
    });
    let block = r.insert(Node::Extrude {
        profile: under.into(),
        distance: fixture::len(1.0),
        slide: straight(),
    });
    let run = evaluate::<f64>(
        &r.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let top = (all_faces(&run, block).into_iter())
        .find(|f| format!("{:?}", f.path).contains("End"))
        .expect("the block's top");
    let rims = all_edges(&run, loft).into_iter().filter_map(|rim| {
        let name = format!("{:?}", rim.path);
        (name.contains("Start") || name.contains("End")).then_some((name, rim))
    });
    let (doc, block) = fixture::place(r.doc, block);
    let (mut doc, loft) = fixture::place(doc, loft);
    let mut read = BTreeMap::new();
    for (name, rim) in rims {
        let of = vec![SitedRef::new(block, top.clone()), SitedRef::new(loft, rim)];
        let gap = MeasurePrimitive::Gap { outer: 0, inner: 1 };
        let (grown, gap) = fixture::measure_node(&doc, gap, of);
        read.insert(name, fixture::output(&grown, gap));
        doc = grown;
    }
    (doc, read)
}

/// Each of the `rims` rims' gaps has the slope of the differences or none,
/// and `unknown` of them have none.
fn slopes_are_right_or_unknown(spins: &[(Axis3, f64)], rims: usize, unknown: usize) {
    let values = |slide: f64| -> BTreeMap<String, f64> {
        let (doc, read) = gaps(slide, spins);
        let run = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        (read.into_iter())
            .map(|(rim, gap)| (rim, fixture::reading(&doc, &run, gap).expect("a gap")))
            .collect()
    };
    let (here, beside) = (values(0.0), values(1e-4));
    let (doc, read) = gaps(0.0, spins);
    assert_eq!(read.len(), rims, "the rims: {:?}", read.keys());
    let mut lost = 0;
    for (rim, gap) in read {
        let (doc, stop) = (&doc, Stop::default());
        let got = sensitivities(doc, gap, None, None, false, None, &stop, Tol::witness()).unwrap();
        match got[0].outcome {
            SensitivityOutcome::Derivative { value, .. } => {
                let slope = (beside[&rim] - here[&rim]) / 1e-4;
                assert!(
                    (value - slope).abs() < 1e-3,
                    "{rim}: the slope reads {value}, and the gap moves by {slope}"
                );
            }
            SensitivityOutcome::TangentDegraded { .. } => lost += 1,
            ref other => panic!("{rim}: {other:?}"),
        }
    }
    assert_eq!(lost, unknown, "the rims with no slope");
}

/// The corner at the origin is both sections', and ends two rims
/// of each. The gap to one of the still section's two is read at its other
/// end, and keeps its slope of zero.
#[test]
fn a_gap_to_a_rim_at_the_shared_corner_has_no_slope() {
    slopes_are_right_or_unknown(&[(Axis3::Y, -0.4), (Axis3::X, 0.4)], 8, 3);
}

/// The side along `y` is both sections', one rim of the two, and at its
/// ends meet two more of each, one of the still
/// section's read at its other end.
#[test]
fn a_gap_to_the_shared_side_has_no_slope() {
    slopes_are_right_or_unknown(&[(Axis3::Y, -0.5)], 7, 4);
}
