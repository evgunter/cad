//! **What the definite-sign branch and main read together**: rows of the
//! review of main's merge into that branch, each on a body that one of
//! the two had refused, and the face-pair door asked in both orders.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, UnitVec3, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{brick, cylinder_of_arcs_at, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::boolean::{PairVerdict, carrier_pair_decided};
use topo::{Body, BooleanResult, SplitPlane, split};

fn tol() -> Tol {
    Tol::witness()
}

/// The body tilted by `rise` per unit of x about the y axis's parallel
/// through `about`.
fn tilted(body: &Body<f64>, rise: f64, about: Point3<f64>) -> Body<f64> {
    let (s, c) = rise.atan().sin_cos();
    let turn = Mat3::from_cols(
        Vec3::new(c, 0.0, s),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(-s, 0.0, c),
    );
    let at = about - Point3::origin();
    let motion = Affine3::from_parts(turn, at - turn * at);
    topo::transform_rigid(body, &geom_core::test_support::rigid(&motion, tol())).unwrap()
}

/// **A plane tilted 2ε across a face, about its middle, lies on it**:
/// every point of the face stands within ε of the plane, its corners at ε
/// exactly. On a block's top and on a rod's cap. Red where the claim over
/// the face is padded by the rounding of points far from the face, or
/// levered at the face's whole width.
#[test]
fn a_plane_tilted_two_eps_about_a_faces_middle_lies_on_it() {
    let rise = 2.0 * tol().eps();
    let unit = (0.0, 1.0);
    let block = finished("the block", brick::<f64>(unit, unit, unit, tol()), tol());
    let rod = cylinder_of_arcs_at(3, 0.5, Point2::new(0.5, 0.5), 0.0, 1.0, tol());
    let rod = finished("the rod", rod, tol());
    for (what, body) in [("the block", &block), ("the rod", &rod)] {
        let plane = SplitPlane {
            origin: Point3::new(0.5, 0.5, 1.0),
            normal: UnitVec3::checked(Vec3::new(rise, 0.0, 1.0).normalize()),
        };
        let cut = split(body, &plane, tol());
        assert!(cut.is_ok(), "{what}: {cut:?}");
    }
}

/// **A long wedge past the band at its far end is a body**: 100 m long and
/// 11ε or 15ε thick there. Its two long faces are two planes by the points
/// known at the thick end, past Kε. Red where the tilt alone is asked.
#[test]
fn a_wedge_past_the_band_at_its_far_end_is_a_body() {
    for widths in [11.0, 15.0] {
        let rise = widths * tol().eps();
        let sketch = bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(100.0, 0.0), 0.0),
            (Point2::new(100.0, rise), 0.0),
        ]);
        let profile = Profile::new(SketchPlane::xy(), vec![sketch])
            .validate(tol())
            .unwrap();
        let depth = Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        };
        let built = extrude(&profile, depth, tol()).unwrap().body.into_body();
        let kept = topo::finish(topo::Built::of(built), tol());
        assert!(kept.is_ok(), "{widths}ε: {kept:?}");
    }
}

/// What the door says of a pair, without its evidence.
fn word(a: &Body<f64>, fa: topo::FaceKey, b: &Body<f64>, fb: topo::FaceKey) -> &'static str {
    match carrier_pair_decided(a, fa, b, fb, Band::linear(tol()).unwrap()) {
        Ok(Ok(PairVerdict::One(one))) if one.aligned() => "one, aligned",
        Ok(Ok(PairVerdict::One(_))) => "one, opposed",
        Ok(Ok(PairVerdict::Two(_))) => "two",
        Ok(Ok(PairVerdict::TwoKinds)) => "two kinds",
        Ok(Ok(_)) => "a spline's",
        Ok(Err(_)) | Err(_) => "refused",
    }
}

/// **The door gives one answer to one pair, in either order of its
/// faces**: blocks and rods beside each other and in each other, lifted
/// and tilted by up to 14ε.
#[test]
fn the_face_pair_door_answers_alike_in_either_order() {
    let eps = tol().eps();
    let unit = (0.0, 1.0);
    let half = (0.2, 0.7);
    let mid = Point2::new(0.5, 0.5);
    let rod = |z0, h| cylinder_of_arcs_at(3, 0.25, mid, z0, h, tol());
    let (block, first) = (brick(unit, unit, unit, tol()), rod(0.0, 1.0));
    let mut seen = std::collections::BTreeMap::new();
    let mut wrong = Vec::new();
    for lift in [0.0, 0.5, 0.9, 1.5, 5.0, 9.5, 11.0] {
        for rise in [0.0, 0.8, 1.7, 4.0, 9.0, 14.0] {
            for about in [0.0, 0.5] {
                let about = Point3::new(about, 0.0, 1.0);
                for (a, b) in [
                    (&block, brick(half, half, (1.0 + lift * eps, 2.0), tol())),
                    (&block, rod(1.0 + lift * eps, 1.0)),
                    (&first, rod(lift * eps, 1.0)),
                    (&first, rod(1.0 + lift * eps, 1.0)),
                ] {
                    let b = tilted(&b, rise * eps, about);
                    for (fa, _) in a.faces() {
                        for (fb, _) in b.faces() {
                            let (there, back) = (word(a, fa, &b, fb), word(&b, fb, a, fa));
                            *seen.entry(there).or_insert(0usize) += 1;
                            if there != back {
                                wrong.push((lift, rise, about.x, there, back));
                            }
                        }
                    }
                }
            }
        }
    }
    for word in [
        "one, aligned",
        "one, opposed",
        "two",
        "two kinds",
        "refused",
    ] {
        assert!(seen.contains_key(word), "no pair reads {word}: {seen:?}");
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
}

/// **A shallow roof on a narrow bar is built**: a wide bar whose top is two
/// planes that fold by 0.2° to 4° along a ridge, met with a bar whose walls
/// stand square to each, `2w` apart at the ridge. Every corner of one top
/// stands 7ε to 9.1ε off the other's plane. The body is held to its volume.
#[test]
fn a_shallow_roof_on_a_narrow_bar_is_built() {
    let eps = tol().eps();
    let long = 2e4 * eps;
    let mut wrong = Vec::new();
    for (w, degrees) in [(100.0, 2.0f64), (100.0, 2.6), (200.0, 1.0), (2000.0, 0.1)] {
        let (w, fold) = (w * eps, degrees.to_radians());
        let (big, deep, t) = (40.0 * w, 5e3 * eps, fold.tan());
        let bar = |corners: &[(f64, f64)], from: f64, length: f64| {
            let sketch = corners.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
            let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, from));
            let profile = Profile::new(plane, vec![bulge_loop(sketch.collect())])
                .validate(tol())
                .unwrap();
            let depth = Extrusion::Distance {
                depth: length,
                side: ExtrudeSide::Along,
            };
            let built = extrude(&profile, depth, tol()).unwrap().body.into_body();
            finished("a bar", built, tol())
        };
        let roof = [
            (-big, -big * t - deep),
            (big, -big * t - deep),
            (big, -big * t),
            (0.0, 0.0),
            (-big, -big * t),
        ];
        // The wall square to the right top through its point at `w`.
        let wall = |z: f64| (w + z * fold.sin(), -w * t + z * fold.cos());
        let (low, high) = (wall(-0.2 * deep), wall(deep));
        let walls = [(-low.0, low.1), low, high, (-high.0, high.1)];
        let (a, b) = (bar(&roof, 0.0, long), bar(&walls, -long, 3.0 * long));
        let section = [(0.0, 0.0), (-w, -w * t), walls[0], low, (w, -w * t)];
        let area: f64 = (0..5)
            .map(|i| {
                let (p, q) = (section[i], section[(i + 1) % 5]);
                (p.0 * q.1 - q.0 * p.1) / 2.0
            })
            .sum();
        match topo::intersect(&a, &b, tol()) {
            Ok(BooleanResult::Body(met)) => {
                let resolution = topo::test_support::pinned_resolution(tol());
                let read = topo::mass_properties(&met.body, tol(), resolution).unwrap();
                let off = read.enclosure.volume / (area * long) - 1.0;
                assert!(off.abs() < 1e-6, "{degrees}°: {off:e} off its volume");
            }
            other => wrong.push(format!("{degrees}°: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
