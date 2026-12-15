//! Review probe for PR 9340 (never merged): what each side of a split
//! through a straight pinch holds, with the operand's records kept and
//! given up.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::{BooleanResult, SplitPart, split, union};

#[test]
fn review_probe_a_split_along_a_pinch_line() {
    let tol = Tol::witness();
    let at_rest = |b| topo::finish(b, tol).unwrap();
    let brick = |x, y| {
        at_rest(topo::Built::of(topo::test_support::brick::<f64>(
            x,
            y,
            (0.0, 1.0),
            tol,
        )))
    };
    let (a, b) = (brick((0.0, 1.0), (0.0, 1.0)), brick((1.0, 2.0), (1.0, 2.0)));
    let BooleanResult::Body(pinch) = union(&a, &b, tol).unwrap() else {
        panic!("empty");
    };
    let kept = pinch.body;
    let n_kept = topo::FinishedBody::records(&kept).len();
    let bare = at_rest(topo::Built::of(topo::FinishedBody::into_body(kept.clone())));
    let plane = topo::test_support::split_plane(
        Point3::new(1.0, 1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        tol,
    );
    for (what, operand) in [("records kept", &kept), ("records given up", &bare)] {
        let operand_census = topo::validate_pseudomanifold(
            &**operand,
            topo::FinishedBody::records(operand),
            tol,
        );
        println!(
            "REVIEW-PROBE {what}: operand records {} (union held {n_kept}), tier-3' census ok={}",
            topo::FinishedBody::records(operand).len(),
            operand_census.is_ok()
        );
        match split(operand, &plane, tol) {
            Err(e) => println!("REVIEW-PROBE {what}: split refuses {e:?}"),
            Ok(r) => {
                for (side, part) in [("above", r.above), ("below", r.below)] {
                    let SplitPart::Body(body) = part else {
                        println!("REVIEW-PROBE {what} {side}: empty");
                        continue;
                    };
                    let records = topo::FinishedBody::records(&body);
                    let shared = topo::test_support::unrecorded_shared_segments(
                        &*body,
                        records.edge_edge(),
                    );
                    let census = topo::validate_pseudomanifold(&*body, records, tol);
                    println!(
                        "REVIEW-PROBE {what} {side}: records {}, unrecorded shared segments {}, \
                         tier-3' census {}",
                        records.len(),
                        shared.len(),
                        match census {
                            Ok(()) => "ok".to_string(),
                            Err(e) => format!("{e:?}").chars().take(160).collect(),
                        }
                    );
                }
            }
        }
    }
}
