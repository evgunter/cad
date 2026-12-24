//! **A tangent profile typed in decimals, by the order of a Boolean's
//! operands**, in all three operations, and whether it extrudes at all.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::validate_geometric;

/// The line `l` long, the arc of radius `r` through `s` radians, and two
/// lines home, turned by `turn` and typed to `decimals`. The arc keeps
/// its radius and runs through its typed ends.
fn typed(l: f64, r: f64, s: f64, turn: f64, decimals: i32) -> Profile<f64> {
    let corners = [
        (0.0, 0.0),
        (0.0, l),
        (r * s.cos() - r, l + r * s.sin()),
        (r * s.cos() - r - 0.3, 0.0),
    ]
    .map(|(x, y): (f64, f64)| {
        let (sin, cos) = turn.sin_cos();
        let places = 10_f64.powi(decimals);
        let to = |v: f64| (v * places).round() / places;
        Point2::new(to(x * cos - y * sin), to(x * sin + y * cos))
    });
    let [a, p, q, z] = corners;
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let chord = dx.hypot(dy);
    let off = (r * r - chord * chord / 4.0).sqrt();
    let arc = Arc2 {
        centre: Point2::new(
            f64::midpoint(p.x, q.x) - dy / chord * off,
            f64::midpoint(p.y, q.y) + dx / chord * off,
        ),
        radius: r,
        sweep: 2.0 * (chord / 2.0 / r).asin(),
    };
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (a, Segment::Line),
            (p, Segment::Arc(arc)),
            (q, Segment::Line),
            (z, Segment::Line),
        ])],
    )
}

const TURNS: [f64; 5] = [0.1, 0.3, 0.7, 1.1, 1.3];
const RADII: [f64; 4] = [0.05, 0.2, 1.0, 5.0];

fn swept(
    l: f64,
    r: f64,
    s: f64,
    turn: f64,
    decimals: i32,
    tol: Tol,
) -> Option<topo::AtRestBody<f64>> {
    let valid = typed(l, r, s, turn, decimals).validate(tol).ok()?;
    let along = Extrusion::Distance {
        depth: 0.5,
        side: ExtrudeSide::Along,
    };
    Some(extrude(&valid, along, tol).ok()?.body)
}

/// **Pins a defect.** At nine decimals every operation builds with the
/// profile first; with it second, a union, a difference and an
/// intersection refuse for the same 78 of the 118 that extrude. All
/// should build.
#[test]
fn every_operation_refuses_by_the_order_of_its_operands() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        return;
    }
    let block = |z| {
        topo::finish(
            topo::Built::of(topo::test_support::brick::<f64>(
                (-9.0, 9.0),
                (-9.0, 9.0),
                z,
                tol,
            )),
            tol,
        )
        .unwrap()
    };
    let (under, over) = (block((-1.0, 0.0)), block((0.25, 1.0)));
    let built = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(b) => {
            validate_geometric(&b.body().unwrap().body, tol).unwrap();
            1
        }
        Err(topo::BooleanError::GraftRecertify(_)) => 0,
        Err(e) => panic!("{e:?}"),
    };
    let mut n = [0; 7];
    for l in [0.02, 0.05, 0.2] {
        for (r, s) in RADII.into_iter().flat_map(|r| [(r, 0.3), (r, 1.2)]) {
            for turn in TURNS {
                let Some(b) = swept(l, r, s, turn, 9, tol) else {
                    continue;
                };
                n[0] += 1;
                n[1] += built(topo::union(&b, &under, tol));
                n[2] += built(topo::subtract(&b, &over, tol));
                n[3] += built(topo::intersect(&b, &over, tol));
                n[4] += built(topo::union(&under, &b, tol));
                n[5] += built(topo::subtract(&over, &b, tol));
                n[6] += built(topo::intersect(&over, &b, tol));
            }
        }
    }
    assert_eq!(n, [118, 118, 118, 118, 40, 40, 40]);
}

/// **Pins a defect.** Typed to 7, 6 and 5 decimals, 0, 0 and 3 of 120
/// profiles extrude.
#[test]
fn a_profile_typed_to_fewer_decimals_does_not_extrude() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        return;
    }
    let built = [7, 6, 5].map(|decimals| {
        let mut n = 0;
        for l in [0.05, 0.2, 1.0] {
            for (r, s) in RADII.into_iter().flat_map(|r| [(r, 0.3), (r, 1.2)]) {
                for turn in TURNS {
                    n += usize::from(swept(l, r, s, turn, decimals, tol).is_some());
                }
            }
        }
        n
    });
    assert_eq!(built, [0, 0, 3]);
}
