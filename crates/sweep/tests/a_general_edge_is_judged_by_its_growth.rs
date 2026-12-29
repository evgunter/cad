//! **An edge no arm covers is judged by the blend it grows into**, on
//! bodies: a blend that cannot exist refuses with why, one that can refuses
//! as not built, and a request that stops where the edge runs on smoothly
//! is told that before either. The lengths are in metres; what the reading
//! itself proves is `crates/geom-brep/tests/growth.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Point2, Point3, RigidMotion, Sign, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::blend::{
    BlendDecision, BlendError, BlendKind, GrowthEnd, Meet, UnbuiltEnd, Ungrown, UngrownWhy,
    fillet_edges,
};
use sweep::chamfer::chamfer_edges;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, EdgeKey};

fn tol() -> Tol {
    Tol::witness()
}

/// A rod of radius `r`, `h` long from `plane`'s origin along its normal.
fn rod(plane: SketchPlane<f64>, r: f64, h: f64) -> AtRestBody<f64> {
    let ring = RawLoop::new([(
        Point2::new(r, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: r,
            sweep: std::f64::consts::TAU,
        }),
    )]);
    let profile = Profile::new(plane, vec![ring]).validate(tol()).unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let made = extrude(&profile, depth, tol()).unwrap().body;
    topo::test_support::finished("rod", made, tol())
}

/// A 10 mm rod about z.
fn upright() -> AtRestBody<f64> {
    rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040)),
        0.010,
        0.080,
    )
}

/// A 6 mm branch on a 10 mm pipe.
fn tee() -> AtRestBody<f64> {
    let branch = rod(SketchPlane::yz(), 0.006, 0.040);
    let made = topo::union(&upright(), &branch, tol()).unwrap();
    made.body().unwrap().body.clone()
}

/// A 10 mm shaft with a hole of radius `hole` across it.
fn shaft(hole: f64) -> AtRestBody<f64> {
    let back = RigidMotion::translation(Vec3::new(-0.020, 0.0, 0.0)).unwrap();
    let hole = topo::transform_rigid(&*rod(SketchPlane::yz(), hole, 0.040), &back).unwrap();
    let hole = topo::test_support::finished("hole", hole, tol());
    let made = topo::subtract(&upright(), &hole, tol()).unwrap();
    made.body().unwrap().body.clone()
}

/// The edges between two cylinders of unlike radii, on the side of x that
/// `side` names.
fn rim(b: &AtRestBody<f64>, side: f64) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
            let [f, g] = [f, g].map(|f| match b.face_surface(f).unwrap() {
                geom::Surface::Cylinder { radius, .. } => Some(radius.get()),
                _ => None,
            });
            let curve = b.get_edge(e).unwrap().curve;
            let curve = b.get_curve_geom(curve).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            let mid = curve.carrier().eval(0.5 * (t0 + t1));
            f.is_some() && g.is_some() && f != g && mid.x * side > 0.0
        })
        .collect()
}

fn refused(b: &AtRestBody<f64>, on: &[EdgeKey], size: f64, kind: BlendKind) -> BlendError {
    let answer = match kind {
        BlendKind::Fillet => fillet_edges(b, on, size, tol()).map(|_| ()),
        BlendKind::Chamfer => chamfer_edges(b, on, size, tol()).map(|_| ()),
    };
    answer.expect_err("no band is built there").error
}

/// A told length as a sentence writes it.
fn told(x: &geom_core::Told) -> String {
    use geom_core::Tell as _;
    x.told_in(geom_core::Notation::CANONICAL).to_string()
}

/// The refusal's reason, held to the request it is of, and to a sentence
/// that says the size it read.
fn ungrown(b: &AtRestBody<f64>, on: &[EdgeKey], size: f64, kind: BlendKind) -> Ungrown {
    let error = refused(b, on, size, kind);
    let text = error.to_string();
    let BlendError::Ungrown(why) = error else {
        panic!("{size}: {text}");
    };
    assert!(
        matches!(why.meet, Meet::Edge(e) if on.contains(&e)),
        "{why:?}"
    );
    assert_eq!((why.kind, why.size), (kind, size));
    assert!(text.contains(&format!("{size} m")), "{text}");
    *why
}

/// **A 4 mm fillet at a 3 mm hole in a 10 mm shaft is refused because the
/// ball does not fit, at 3.5; a 3.4 mm one because its band folds; and a
/// 1 mm one only because it is not built.** At both of the hole's rims, the
/// one that is a single edge and the one that the seams cut in three.
#[test]
fn a_holes_rim_is_told_what_is_true_of_its_blend() {
    let b = shaft(0.003);
    let mut cut = [0; 2];
    for (side, count) in [-1.0, 1.0].into_iter().zip(&mut cut) {
        let rim = rim(&b, side);
        *count = rim.len();
        let caught = ungrown(&b, &rim, 0.004, BlendKind::Fillet);
        let whole = caught.clone();
        let UngrownWhy::Stops {
            stop,
            margin,
            first,
            by,
            ..
        } = caught.why
        else {
            panic!("{caught:?}");
        };
        assert!(first && told(&by).starts_with("0.0035 "), "{whole:?}");
        assert_eq!(stop, GrowthEnd::BallDoesNotFit);
        assert_eq!(margin.sign, Sign::Negative);
        assert_eq!(margin.predicate, BlendDecision::BallRoom.erased());
        assert!((caught.at.y.abs() - 0.0065).abs() < 5e-5, "{:?}", caught.at);
        let folded = ungrown(&b, &rim, 0.0034, BlendKind::Fillet);
        let UngrownWhy::Folds { margin } = folded.why else {
            panic!("{folded:?}");
        };
        assert_eq!(margin.predicate, BlendDecision::SpineRegularity.erased());
        assert!(matches!(
            refused(&b, &rim, 0.001, BlendKind::Fillet),
            BlendError::SpineUnsupported { .. }
        ));
    }
    assert_eq!(cut, [1, 3], "one rim whole and one that the seams cut");
}

/// A flat at the same rims: 1 mm is not built, and at 25 its two feet would
/// have met at the hole's far mouth, `2·√91` away.
#[test]
fn a_flat_at_a_holes_rim_is_told_what_is_true_of_it() {
    let b = shaft(0.003);
    for side in [-1.0, 1.0] {
        let rim = rim(&b, side);
        assert!(matches!(
            refused(&b, &rim, 0.001, BlendKind::Chamfer),
            BlendError::ChamferArmUnsupported { .. }
        ));
        let out = ungrown(&b, &rim, 0.025, BlendKind::Chamfer);
        let UngrownWhy::Stops {
            stop: GrowthEnd::ContactsMeet,
            by,
            first: true,
            margin,
            ..
        } = out.why
        else {
            panic!("{out:?}");
        };
        // The two rims are each other's mirror, and are told one size.
        assert!(told(&by).starts_with("0.01908 "), "{by:?}");
        assert_eq!(margin.predicate, BlendDecision::ContactsApart.erased());
    }
}

/// **A cut that takes the hole's thin sides away takes their stops with
/// them.** With no more than 1.5 mm of the shaft left either side of the
/// hole's middle, what is left of the rim has room for a 4 mm ball, which
/// the whole rim has not.
#[test]
fn a_rim_cut_short_of_its_thin_sides_is_judged_on_what_is_left() {
    let corner = |x: f64, y: f64| (Point2::new(x, y), Segment::Line);
    let slab = RawLoop::new([
        corner(-0.02, -0.0015),
        corner(0.02, -0.0015),
        corner(0.02, 0.0015),
        corner(-0.02, 0.0015),
    ]);
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.050));
    let slab = Profile::new(plane, vec![slab]).validate(tol()).unwrap();
    let depth = Extrusion::Distance {
        depth: 0.1,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let slab = extrude(&slab, depth, tol()).unwrap().body;
    let slab = topo::test_support::finished("slab", slab, tol());
    let cut = topo::intersect(&shaft(0.003), &slab, tol()).unwrap();
    let cut = cut.body().unwrap().body.clone();
    let arcs = rim(&cut, 1.0);
    assert_eq!(arcs.len(), 2, "one above the hole's middle and one below");
    for arc in arcs {
        let error = refused(&cut, &[arc], 0.004, BlendKind::Fillet);
        assert!(
            matches!(error, BlendError::SpineUnsupported { .. }),
            "{error}"
        );
    }
}

/// A hole nearly as wide as its shaft leaves no room for a 1 mm ball.
#[test]
fn a_ball_beside_a_wide_hole_does_not_fit() {
    let b = shaft(0.0085);
    let caught = ungrown(&b, &rim(&b, 1.0), 0.001, BlendKind::Fillet);
    assert!(
        matches!(
            caught.why,
            UngrownWhy::Stops {
                stop: GrowthEnd::BallDoesNotFit,
                ..
            }
        ),
        "{caught:?}"
    );
}

/// Every proper part of `rim` refuses as the battery refuses a chain that
/// stops where its edge runs on smoothly, naming an edge of the rim that the
/// request leaves out and the vertex it leaves by, at a size that a blend of
/// the whole rim could have and at one that it could not.
fn parts_run_out(b: &AtRestBody<f64>, rim: &[EdgeKey]) {
    let n = rim.len();
    for part in 1..(1u32 << n) - 1 {
        let on: Vec<EdgeKey> = (0..n)
            .filter(|i| part & (1 << i) != 0)
            .map(|i| rim[i])
            .collect();
        for size in [0.001, 0.05] {
            let error = refused(b, &on, size, BlendKind::Fillet);
            let BlendError::UnbuiltEnd(UnbuiltEnd::RunOut {
                vertex,
                unrequested,
                odd: None,
            }) = error
            else {
                panic!("{on:?} at {size}: {error}");
            };
            assert!(rim.contains(&unrequested) && !on.contains(&unrequested));
            let ends = |e: EdgeKey| {
                let (p, q) = b.edge_vertices(e).unwrap();
                p == vertex || q == vertex
            };
            assert!(ends(unrequested) && on.iter().any(|&e| ends(e)));
        }
    }
}

/// **The tee's rim, which its walls' seams cut in three, is judged whole**,
/// whatever else is requested beside it, and part of it is told that it
/// stops short.
#[test]
fn a_tees_rim_is_judged_whole_or_told_that_it_stops_short() {
    let b = tee();
    let rim = rim(&b, 1.0);
    assert_eq!(rim.len(), 3);
    let backwards: Vec<EdgeKey> = rim.iter().rev().copied().collect();
    let all: Vec<EdgeKey> = b.edges().map(|(e, _)| e).collect();
    for on in [&rim, &backwards, &all] {
        assert!(matches!(
            refused(&b, on, 0.001, BlendKind::Fillet),
            BlendError::SpineUnsupported { .. }
        ));
    }
    parts_run_out(&b, &rim);
}
