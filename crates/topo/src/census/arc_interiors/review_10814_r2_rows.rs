//! Review rows (PR 10814, reviewer R2).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census/arc_interiors/review_10814_r2_probe.rs",
    "crates/topo/src/touch_arc.rs",
    "crates/topo/src/ray_order.rs",
    "crates/topo/src/validate.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
];

use super::review_10814_r2_probe::{add_loop, pieces};
use super::*;

/// **Two faces that abut along edges which never leave their touch's arc share
/// nothing.** The unit circle and one `1000ε` smaller that touches it from
/// inside at its top, where both edges start and run the same way for `0.3`
/// of the reach over which the two stand `ε` apart. One face lies under the
/// unit arc and the other over the smaller one, so what is between the two
/// arcs is all that they could share: at most `0.09ε` deep. With the edges
/// thirty reaches long the crescent between them is `900ε` deep, and is
/// shared.
///
/// The touch says that the smaller arc runs on the first face's side of the
/// unit one. That is so, and within the band. It is material of both only
/// where an edge runs on out of the arc.
///
/// Red at the PR's first head `25974fe15`: every reader says "shared" of the
/// short pair. Main (`95e9e9737`) says "apart" at the corner. Green at
/// `029e32609`.
#[test]
fn faces_that_abut_within_a_touchs_arc_share_nothing() {
    let eps = Tol::witness().eps();
    let d = 1e3 * eps;
    let reach = (2.0 * eps / d).sqrt();
    let quarter = 0.5 * PI;
    let read = |long: f64| {
        let (len, r) = (long * reach, 1.0 - d);
        let h = 0.5 * len;
        let under = format!("C 0 -1 1 {} {quarter} S 0 {} S 0 0", quarter - len, -h);
        let over = format!(
            "C 0 {} {r} {quarter} {} S {len} {h} S 0 0",
            -r,
            quarter - len / r
        );
        let tokens = |text: &str| pieces(&text.split_whitespace().collect::<Vec<_>>());
        let mut body = Body::<f64>::new();
        let (fa, va, _) = add_loop(&mut body, &tokens(&under));
        let (fb, vb, _) = add_loop(&mut body, &tokens(&over));
        let geo = snapshot(&body);
        let (c, ..) = frame();
        let pair = [
            (fa, FaceContainment::OnVertex(va[1])),
            (fb, FaceContainment::OnVertex(vb[0])),
        ];
        let axis = crate::face_normal::face_outward_normal(&body, fa)
            .unwrap()
            .vec();
        let at = (c, Angles::Asked);
        let cones = cones_meet(
            &body,
            &geo,
            pair,
            at,
            axis,
            Facing::Same,
            band(),
            &mut Vec::new(),
        );
        let cells = (EntityId::Face(fa), EntityId::Face(fb));
        let spot = Spot::Corner(c);
        let closure =
            in_overlap_closure(&body, &geo, (fa, fb), cells, spot, band(), &mut Vec::new());
        let faces = face_interiors_meet(&body, &geo, fa, fb, Facing::Same, band());
        (cones, closure, faces)
    };
    let (cones, closure, faces) = read(30.0);
    assert_eq!(cones, Ok(true), "a crescent 900ε deep");
    assert_eq!(closure, Some(true), "a crescent 900ε deep");
    assert_eq!(faces, Ok(true), "a crescent 900ε deep");
    let (cones, closure, faces) = read(0.3);
    assert_ne!(cones, Ok(true), "the corner, the two 0.09ε apart at most");
    assert_ne!(closure, Some(true), "the overlap's closure");
    assert_ne!(faces, Ok(true), "the faces' search");
}

/// **A kiss beside a corner of sixty degrees shares nothing.** One face is the
/// wedge between the line `a` along `+x` and the line `b` sixty degrees
/// clockwise of it. The other is all the rest about the point: from the unit
/// circle `c`, which touches `a` from above at `(s0, 0)` and passes the point
/// half an `ε` over it, round to `b`. The two share the line `b` and kiss
/// along `a`, so they share no material.
///
/// The circle's direction at the point leans towards `b` by `s0`, so `c`
/// leaves within sixty degrees of `b` and `a` does not. The order then puts
/// `b` after `c` by their directions, though `c` stands just past `a` and `b`
/// sixty degrees short of it (`ray_order::Pairs::places`, the pair of one ray
/// far round from the first and one beside it).
///
/// Red at `029e32609`: the corner says "shared" one way round and "apart" the
/// other, and the overlap's closure says that the point is in the overlap, so
/// the contact is dropped. With `b` a degree further round all say "apart".
#[test]
fn a_kiss_beside_a_corner_of_sixty_degrees_shares_nothing() {
    let eps = Tol::witness().eps();
    let s0 = eps.sqrt();
    let l = 0.5;
    let read = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let wedge = format!("S {} {} S {l} 0 S 0 0", l * cos, -l * sin);
        let yq = 1.0 - (1.0 - s0 * s0).sqrt();
        let tq = (yq - 1.0).atan2(-s0);
        let rest = format!(
            "C {s0} 1 1 {tq} {} S {} {l} S {} {} S {} {} S 0 {yq}",
            tq + 0.3,
            -l,
            -l,
            -l,
            1.5 * l * cos,
            -1.5 * l * sin
        );
        let tokens = |text: &str| pieces(&text.split_whitespace().collect::<Vec<_>>());
        let mut body = Body::<f64>::new();
        let (fa, va, _) = add_loop(&mut body, &tokens(&wedge));
        let (fb, vb, _) = add_loop(&mut body, &tokens(&rest));
        let geo = snapshot(&body);
        let (c, ..) = frame();
        let on = [
            (fa, FaceContainment::OnVertex(va[0])),
            (fb, FaceContainment::OnVertex(vb[0])),
        ];
        let cones = |pair: [(FaceKey, FaceContainment); 2]| {
            let axis = crate::face_normal::face_outward_normal(&body, pair[0].0)
                .unwrap()
                .vec();
            let at = (c, Angles::Asked);
            cones_meet(
                &body,
                &geo,
                pair,
                at,
                axis,
                Facing::Same,
                band(),
                &mut Vec::new(),
            )
        };
        let closure = |x: FaceKey, y: FaceKey| {
            let cells = (EntityId::Face(x), EntityId::Face(y));
            let spot = Spot::Corner(c);
            in_overlap_closure(&body, &geo, (x, y), cells, spot, band(), &mut Vec::new())
        };
        // How each two of the four edges leave, as the first order reads them.
        let leaves = {
            let axis = crate::face_normal::face_outward_normal(&body, fa)
                .unwrap()
                .vec();
            let leaving = Leaving {
                body: &body,
                geo: &geo,
                axis,
                angles: Angles::Asked,
                band: band(),
                escalated: core::cell::Cell::default(),
            };
            let corner = |(f, at): (FaceKey, FaceContainment)| match face_cone(
                &body,
                &geo,
                f,
                at,
                c,
                band(),
            ) {
                Ok(Cone::Corner(corner)) => corner,
                _ => panic!("no corner"),
            };
            let (x, y) = (corner(on[0]), corner(on[1]));
            let rays = [x.from, x.to, y.from, y.to];
            let mut said = String::new();
            for i in 0..4 {
                for j in i + 1..4 {
                    said += &format!("({i},{j})={:?} ", leaving.of(rays[i], rays[j]));
                }
            }
            said
        };
        (
            [cones(on), cones([on[1], on[0]])],
            [closure(fa, fb), closure(fb, fa)],
            leaves,
        )
    };
    let (cones, closure, leaves) = read(61.0);
    assert_eq!(cones, [Ok(false); 2], "a degree past sixty: {leaves}");
    assert_eq!(closure, [Some(false); 2], "a degree past sixty");
    let (cones, closure, leaves) = read(60.0);
    eprintln!("sixty degrees: cones {cones:?}, closure {closure:?}, the pairs {leaves}");
    assert!(
        !cones.contains(&Ok(true)),
        "a kiss reads as shared at the corner: {cones:?}; the pairs {leaves}"
    );
    assert!(
        !closure.contains(&Some(true)),
        "the point reads as in the overlap: {closure:?}"
    );
}
