//! **A scheduled ray set aside leaves nothing on the record**
//! (ERROR-DESIGN E6): a point's side of a solid is one question, its
//! scheduled rays the attempts, so the record holds the side once and
//! no step of any ray, whichever ray answers.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{AtRestPolicy, Body, SolidContainment};

/// A heat sink's fin, `0.1875 × 0.75 × 0.8125`, one corner of its foot's
/// side wall moved `off` along `y`, which tilts that wall by
/// `off / 0.1875`.
fn fin<T: geom_core::Decide + AtRestPolicy>(off: T, tol: Tol) -> Body<T> {
    let mut body = Body::<T>::new();
    let corners = [
        (0.25, 0.125),
        (0.4375, 0.125),
        (0.4375, 0.875),
        (0.25, 0.875),
    ];
    let map = |x: f64, y: f64, z: f64| {
        let at = |v: f64| T::from_f64(v);
        let y = if (x, y) == corners[1] {
            at(y) + off
        } else {
            at(y)
        };
        Point3::new(at(x), y, at(z))
    };
    prism_ops(
        &mut body,
        &corners,
        (0.1875, 1.0),
        map,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// What placing `q` against the fin answers and records.
fn placed<T: geom_core::Decide + AtRestPolicy>(
    off: T,
    q: [f64; 3],
) -> (SolidContainment, Recorded) {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let body = fin(off, tol);
    let q = Point3::new(T::from_f64(q[0]), T::from_f64(q[1]), T::from_f64(q[2]));
    let scope = Bracket::open();
    let side = topo::point_in_solid(&body, q, band, tol).expect("the point is placed");
    (side, scope.finish())
}

#[test]
fn a_tilt_over_the_box_moves_no_step_onto_the_record() {
    let half = Tol::witness().eps() / 16.0;
    let mut parted = Vec::new();
    for q in [[0.3, 0.5, 0.5], [3.0, 1.0, 0.25], [0.0, 0.0, 0.0]] {
        let (side, witness) = placed(0.0_f64, q);
        let lanes = [
            ("box", placed(Interval::from_bounds(-half, half), q)),
            ("low", placed(-half, q)),
            ("high", placed(half, q)),
        ];
        for (lane, (over, log)) in lanes {
            assert_eq!(side, over, "{q:?} {lane}: the side");
            assert!(log.escalations.is_empty(), "{q:?} {lane}");
            let (a, b) = (&witness.verdicts, &log.verdicts);
            println!("{q:?} {lane}: {side:?} {} / {}", a.len(), b.len());
            if a != b {
                let k = a.iter().zip(b).take_while(|(x, y)| x == y).count();
                parted.push(format!(
                    "{q:?} {lane}: {} / {} at {k}: {:?} | {:?}",
                    a.len(),
                    b.len(),
                    a.get(k),
                    b.get(k)
                ));
            }
        }
    }
    assert!(parted.is_empty(), "{parted:#?}");
}
