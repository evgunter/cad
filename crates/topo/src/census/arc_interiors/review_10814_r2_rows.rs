//! Review rows (PR 10814, reviewer R2).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census/arc_interiors/review_10814_r2_probe.rs",
    "crates/topo/src/touch_arc.rs",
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
/// Red at the PR's head `25974fe15`: every reader says "shared" of the short
/// pair. Main (`95e9e9737`) says "apart" at the corner.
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
