//! **A wall–arc join a fraction of ε off tangent, by its sizes**: a leg
//! `w` long into an arc of radius `r`, the leg's far end off by `k·ε`, as
//! a rounded coordinate leaves it. Extruded, then put through the Booleans
//! in both orders and through splits.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// A leg `w` up, an arc of radius `r` and length `len` turned `k·ε/w` off
/// it, and home: extruded `depth`. The far wall stands at `x = -2(w+len)`.
fn leg_and_arc((w, r, len, depth): (f64, f64, f64, f64), k: f64, tol: Tol) -> AtRestBody<f64> {
    let h = std::f64::consts::FRAC_PI_2 + k * tol.eps() / w;
    let sweep = len / r;
    let p1 = Point2::new(0.0, w);
    let c = Point2::new(p1.x - r * h.sin(), p1.y + r * h.cos());
    let a0 = (p1.y - c.y).atan2(p1.x - c.x);
    let q = Point2::new(c.x + r * (a0 + sweep).cos(), c.y + r * (a0 + sweep).sin());
    let back = (w + len) * 2.0;
    let arc = Arc2 {
        centre: c,
        radius: r,
        sweep,
    };
    let p = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (Point2::new(0.0, 0.0), Segment::Line),
            (p1, Segment::Arc(arc)),
            (q, Segment::Line),
            (Point2::new(-back, q.y), Segment::Line),
            (Point2::new(-back, 0.0), Segment::Line),
        ])],
    );
    let along = Extrusion::Distance {
        depth,
        side: ExtrudeSide::Along,
    };
    extrude(&p.validate(tol).unwrap(), along, tol).unwrap().body
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    let brick = topo::test_support::brick::<f64>(x, y, z, tol);
    topo::finish(topo::Built::of(brick), tol).unwrap()
}

fn volume(body: &AtRestBody<f64>, tol: Tol) -> f64 {
    topo::validate_geometric(body, tol).expect("at rest");
    topo::test_support::pinned_volume("line hinge review", body, tol).volume
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>, tol: Tol) -> f64 {
    let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
    volume(&r.body().unwrap().body, tol)
}

/// **Pins a defect**: the profile first builds, the profile second refuses,
/// in a union and in the block less the profile. The sizes are ordinary
/// ones, and the leg's end is off tangent by half of ε. All should build.
#[test]
fn the_operand_copied_second_refuses_its_own_tangent_join() {
    let tol = Tol::witness();
    for size in [
        (0.05, 1.0, 0.05, 1.0),
        (0.5, 20.0, 10.0, 5.0),
        (1.0, 5.0, 3.0, 10.0),
        (5.0, 100.0, 50.0, 20.0),
    ] {
        let (w, _, len, depth) = size;
        for k in [0.0, 0.5] {
            let p = leg_and_arc(size, k, tol);
            let back = (w + len) * 2.0;
            // Against the far wall, and over a cap across the join.
            let far = block((-back - 1.0, -back), (0.0, w), (0.0, depth), tol);
            let over = block(
                (-back / 2.0, 1.0),
                (w / 2.0, w + len / 4.0),
                (depth / 2.0, depth * 1.5),
                tol,
            );
            let what = format!("{size:?} off {k}ε");
            built(&what, topo::union(&p, &far, tol), tol);
            let whole = built(&what, topo::union(&p, &over, tol), tol);
            let less = built(&what, topo::subtract(&p, &over, tol), tol);
            let both = built(&what, topo::intersect(&p, &over, tol), tol);
            let (vp, vo) = (volume(&p, tol), volume(&over, tol));
            let near = |a: f64, b: f64| (a - b).abs() < 1e-9 * (vp + vo) + 10.0 * tol.eps();
            assert!(near(less + both, vp), "{what}: {less} + {both}, {vp}");
            assert!(near(whole + both, vp + vo), "{what}: {whole} + {both}");
            for (op, r) in [
                ("far ∪ profile", topo::union(&far, &p, tol)),
                ("over ∪ profile", topo::union(&over, &p, tol)),
                ("over ∖ profile", topo::subtract(&over, &p, tol)),
            ] {
                if k == 0.0 {
                    built(op, r, tol);
                } else {
                    assert!(
                        matches!(r, Err(BooleanError::GraftRecertify(_))),
                        "{what}: {op}: {:?}",
                        r.err()
                    );
                }
            }
        }
    }
}

/// **A split beside, through and across such a join parts the body**: both
/// halves stand at rest and add up to the whole.
#[test]
fn a_split_about_a_join_off_tangent_adds_up() {
    let tol = Tol::witness();
    for size in [(0.05, 1.0, 0.05, 1.0), (1.0, 5.0, 3.0, 10.0)] {
        let (w, _, _, depth) = size;
        for k in [0.25, 0.95] {
            let body = leg_and_arc(size, k, tol);
            let whole = volume(&body, tol);
            for (at, n) in [
                (Point3::new(0.0, 0.0, depth / 3.0), Vec3::new(0.0, 0.0, 1.0)),
                (Point3::new(0.0, w, depth / 3.0), Vec3::new(0.0, 1.0, 1.0)),
                (Point3::new(0.0, w, 0.0), Vec3::new(0.0, 1.0, 0.0)),
                (Point3::new(0.0, w * 0.999, 0.0), Vec3::new(0.0, 1.0, 0.0)),
                (Point3::new(0.0, w, 0.0), Vec3::new(0.3, 1.0, 0.0)),
            ] {
                let plane = topo::test_support::split_plane(at, n, tol);
                let cut = topo::split(&body, &plane, tol)
                    .unwrap_or_else(|e| panic!("{size:?} {k} {n:?}: {e:?}"));
                let sum: f64 = [cut.above, cut.below]
                    .into_iter()
                    .map(|part| match part {
                        topo::SplitPart::Body(half) => volume(&half, tol),
                        _ => 0.0,
                    })
                    .sum();
                assert!(
                    (sum - whole).abs() < 1e-9 * whole + tol.eps(),
                    "{size:?} {k} {n:?}: {sum} against {whole}"
                );
            }
        }
    }
}
