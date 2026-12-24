//! Review probes of the leaning extrusion (PR 10404): the readings its
//! own rows leave open.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Dual, Point2, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeError, Extrusion, extrude};
use topo::test_support::{assert_volume_near, volume_at};

fn tol() -> Tol {
    Tol::witness()
}

fn on(plane: SketchPlane<f64>, corners: &[(f64, f64)]) -> ValidatedProfile<f64> {
    let outline = ProfileLoop::polygon(corners.iter().map(|&(x, y)| Point2::new(x, y)));
    Profile::new(plane, vec![outline]).validate(tol()).unwrap()
}

/// **A closed corner is named by its canonical vertex, on either side of
/// the plane.** Vertex 0 is swept first both ways, so a row on it cannot
/// tell the canonical index from the swept one: this corner is vertex 1,
/// which the reversed traversal reaches third.
#[test]
fn a_closed_corner_past_the_first_is_named_canonically_on_both_sides() {
    let corners = [(0.0, 0.0), (1.0, 0.05), (0.0, 0.1)];
    let low = 1.1 * tol().k() * tol().eps();
    for side in [1.0, -1.0] {
        let err = extrude(
            &on(SketchPlane::xy(), &corners),
            Extrusion::Vector(Vec3::new(0.1, 0.9, side * low)),
            tol(),
        )
        .expect_err("a closed corner");
        assert!(
            matches!(
                err,
                ExtrudeError::SliverJoin {
                    loop_index: 0,
                    vertex_index: 1,
                    ..
                }
            ),
            "side {side}: {err:?}"
        );
    }
}

/// **A leaning box hollows to its closed form**: the cavity is the box
/// scaled in each direction by its walls' own distance apart, so every
/// wall's plane is read by its offset and not only by the volume it
/// bounds.
#[test]
fn a_leaning_box_shells_to_its_closed_form() {
    let (side, wall) = (2.0, 0.1);
    let plane =
        || SketchPlane::from_frame(RigidMotion::rotation(UnitVec3::exact_x(), 0.4).unwrap());
    let square = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
    for (a, b, rise) in [(0.8, 0.5, 1.5), (0.8, -0.5, -1.5), (6.0, 2.0, 1.5)] {
        let v = plane().frame().transform_vec(Vec3::new(a, b, rise));
        let built = extrude(&on(plane(), &square), Extrusion::Vector(v), tol()).unwrap();
        let hollow = topo::shell(&built.body, wall, tol()).unwrap();
        let height: f64 = rise.abs();
        let apart = |lean: f64| side * height / f64::hypot(lean, height);
        let inner = [apart(a), apart(b), height]
            .iter()
            .map(|d| 1.0 - 2.0 * wall / d)
            .product::<f64>();
        let what = format!("({a}, {b}, {rise})");
        let got = volume_at(&what, &hollow.body, tol(), tol().eps());
        let want = side * side * height * (1.0 - inner);
        assert_volume_near(&what, got.volume, got.volume_pad, want, 1e-12);
    }
}

/// **A leaning build's tangents are the build's own derivative**: every
/// wall normal and strut end at `Dual` carries what a centred difference
/// of the `f64` builds reads, along the lean and along the rise, at a
/// zero lean and at a far one.
#[test]
fn a_leaning_builds_tangents_match_its_differences() {
    const H: f64 = 1e-6;
    let corners = [(0.0, 0.0), (3.0, 0.2), (2.8, 1.1), (1.2, 1.0), (1.0, 2.5)];
    fn read<T: geom_core::Decide + topo::AtRestPolicy>(
        body: &topo::Body<T>,
        walls: &[sweep::SideWall],
    ) -> Vec<T> {
        let mut out = Vec::new();
        for wall in walls {
            let geom::Surface::Plane { frame } = body.face_surface(wall.face).unwrap() else {
                panic!("a wall is a plane")
            };
            let n = frame.axis();
            let curve = body
                .get_curve_geom(body.get_edge(wall.strut).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap();
            let far = curve.carrier().eval(curve.params().1);
            out.extend([n.x, n.y, n.z, far.x, far.y, far.z]);
        }
        out
    }
    let at = |v: [f64; 3]| {
        let built = extrude(
            &on(SketchPlane::xy(), &corners),
            Extrusion::Vector(Vec3::new(v[0], v[1], v[2])),
            tol(),
        )
        .unwrap();
        read(&built.body, &built.walls[0])
    };
    for v in [[0.0, 0.0, 1.2], [0.7, -0.4, 1.2], [-3.0, 2.0, -0.65]] {
        for slot in 0..3 {
            let outline = ProfileLoop::polygon(
                corners.map(|(x, y)| Point2::new(Dual::constant(x), Dual::constant(y))),
            );
            let profile = Profile::new(SketchPlane::xy(), vec![outline])
                .validate(tol())
                .unwrap();
            let d = |i: usize| Dual::new(v[i], if i == slot { 1.0 } else { 0.0 });
            let vector = Extrusion::Vector(Vec3::new(d(0), d(1), d(2)));
            let built = extrude(&profile, vector, tol()).unwrap();
            let step = |by: f64| {
                let mut moved = v;
                moved[slot] += by;
                at(moved)
            };
            let (lo, hi) = (step(-H), step(H));
            for (i, x) in read(&built.body, &built.walls[0]).into_iter().enumerate() {
                let slope = (hi[i] - lo[i]) / (2.0 * H);
                assert!(
                    (x.deriv - slope).abs() <= 1e-8 * (1.0 + slope.abs()),
                    "{v:?} along {slot}, read {i}: {} against {slope}",
                    x.deriv
                );
            }
        }
    }
}

/// **A tilted irregular loft's caps are the same bits from every corner
/// and in both senses**, on stations turned about two axes, so no cap
/// coordinate is a short binary number.
#[test]
fn a_tilted_irregular_lofts_caps_hold_from_every_corner_in_both_senses() {
    let pts = [
        (0.0, 0.1),
        (1.3, -0.2),
        (1.7, 0.9),
        (0.6, 1.55),
        (-0.45, 0.8),
    ];
    let turned = RigidMotion::rotation(UnitVec3::exact_x(), 0.37)
        .unwrap()
        .compose(RigidMotion::rotation(UnitVec3::exact_y(), -0.81).unwrap())
        .unwrap();
    let places = [(0.0, 0.0), (0.17, 0.9), (0.4, 2.1)].map(|(x, z)| {
        let at = turned.transform_vec(Vec3::new(x, 0.3 * x, z));
        SketchPlane::from_frame(turned.translated(at).unwrap())
    });
    let caps = |start: usize, reversed: bool| {
        let sections = [1.0, 1.21, 0.83].map(|k| {
            let mut order: Vec<(f64, f64)> = (0..5).map(|i| pts[(i + start) % 5]).collect();
            if reversed {
                order[1..].reverse();
            }
            vec![ProfileLoop::polygon(
                order.into_iter().map(|(x, y)| Point2::new(k * x, k * y)),
            )]
        });
        let built = sweep::loft_body::<f64>(&sections, &places, 2, tol()).unwrap();
        [built.bottom, built.top].map(|face| {
            let geom::Surface::Plane { frame } = built.body.face_surface(face).unwrap() else {
                panic!("a cap is a plane")
            };
            let (o, n, u) = (frame.origin(), frame.axis(), frame.u_ref());
            [o.x, o.y, o.z, n.x, n.y, n.z, u.x, u.y, u.z].map(f64::to_bits)
        })
    };
    let base = caps(0, false);
    for start in 0..5 {
        for reversed in [false, true] {
            assert_eq!(
                caps(start, reversed),
                base,
                "from corner {start}, reversed: {reversed}"
            );
        }
    }
}
