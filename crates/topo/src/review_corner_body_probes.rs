//! REVIEW PROBES (PR 9666, R1): prisms asked `embedded` whole, at `f64` and at point
//! `Interval`s, counting how `sign_on`'s corner read decided. Not for merge as they stand.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom_core::{Band, Point3, Real, Tol};

fn place(turned: bool, p: [f64; 3]) -> [f64; 3] {
    if turned {
        let q = crate::test_support_meeting::Pose::turn("turned", [1.0, 2.0, 3.0], 0.7, [0.0, 0.0, 0.0])
            .at(p);
        [q.x, q.y, q.z]
    } else {
        p
    }
}

macro_rules! asked {
    ($t:ty, $profile:expr, $turned:expr) => {{
        let tol = Tol::witness();
        let mut body = crate::Body::<$t>::new();
        let turned: bool = $turned;
        let _ops = prism_ops(
            &mut body,
            &$profile,
            (0.0, 0.7),
            |x, y, z| {
                let [px, py, pz] = place(turned, [x, y, z]);
                Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
            },
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        let g = crate::geometric(&body, tol).unwrap_or_else(|e| panic!("geometric: {e:?}"));
        let before = crate::injective::review::counts();
        let report = embedded(
            &g,
            body.faces().map(|(k, _)| k).collect(),
            Band::linear(tol).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        let after = crate::injective::review::counts();
        let delta: Vec<usize> = (0..4).map(|i| after[i] - before[i]).collect();
        (format!("{:?}", report.verdict), format!("{:?}", report.receipt), delta)
    }};
}

fn profiles() -> Vec<(&'static str, Vec<(f64, f64)>)> {
    vec![
        ("rect", vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]),
        ("triangle", vec![(0.0, 0.0), (2.0, 0.0), (0.3, 1.0)]),
        (
            "ell",
            vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)],
        ),
    ]
}

#[test]
fn review_prisms_asked_whole_at_f64() {
    let m = crate::injective::review::mutant();
    let mut parts_only = 0;
    for (name, profile) in profiles() {
        for turned in [false, true] {
            let (verdict, receipt, delta) = asked!(f64, profile, turned);
            parts_only += delta[1];
            println!("REVIEW-BODY f64 {name} turned={turned} mut={m:?} verdict={verdict} receipt={receipt} [both, parts_only, value_only, neither]={delta:?}");
        }
    }
    assert_eq!(parts_only, 0, "at f64 the read in parts decided a corner its value did not");
}

#[test]
fn review_prisms_asked_whole_at_interval() {
    let m = crate::injective::review::mutant();
    let mut parts_only = 0;
    for (name, profile) in profiles() {
        for turned in [false, true] {
            let (verdict, receipt, delta) = asked!(geom_core::Interval, profile, turned);
            parts_only += delta[1];
            println!("REVIEW-BODY interval {name} turned={turned} mut={m:?} verdict={verdict} receipt={receipt} [both, parts_only, value_only, neither]={delta:?}");
        }
    }
    println!("REVIEW-BODY interval parts_only total {parts_only}");
}
