//! **Faces that touch at a vertex, tangent there**, in the bodies that
//! tell a tangency tier 3 read from one it did not: each a hand-written
//! file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::hand_written_solid::{Carrier, Curve, P, Solid, X, Y, Z, at_rest, minus};

/// **A rod lying along a floor that touches it at one vertex.** A block's
/// two walls stand square to each other on the floor and meet in a line
/// over the origin; a rod of radius 1 comes out of them, its lowest ruling
/// through the origin at `tilt` over the floor. The walls cut it in two
/// ellipses, each tangent at the origin to its wall's edge on the floor, so
/// both ellipses are tied there. `zero` is where the rod's chart starts its
/// angle.
fn rod(tilt: f64, zero: P) -> Solid<'static> {
    let (cos, sin) = (tilt.cos(), tilt.sin());
    let along = (cos, 0.0, sin);
    let up = (-sin, 0.0, cos);
    // The point of the ruling at the angle whose cosine off the downward
    // ruling is `c` and sine `s`, at `x` from the walls' line.
    let on = |c: f64, s: f64, x: f64| {
        let h = 1.0 - c;
        let run = (x + h * sin) / cos;
        (x, s, run * sin + h * cos)
    };
    // The place on wall `y = side * x`.
    let cut = |c: f64, s: f64| on(c, s, s.abs());
    let (left, right, top) = (cut(0.0, 1.0), cut(0.0, -1.0), cut(-1.0, 0.0));
    let end = |c: f64, s: f64| {
        let h = 1.0 - c;
        (3.5 * cos - h * sin, s, 3.5 * sin + h * cos)
    };
    let end_centre = end(0.0, 0.0);
    let circle = || Curve::Ellipse {
        centre: end_centre,
        axis: along,
        major: Y,
        radii: (1.0, 1.0),
    };
    let s = 0.5f64.sqrt();
    // The wall's cut is `centre + c·p + s·q`, its principal axes a turn of
    // `p` and `q`.
    let ellipse = |side: f64| {
        let (p, q) = ((0.0, 0.0, -1.0 / cos), (side, 1.0, side * sin / cos));
        let (pp, qq) = (p.2 * p.2, 2.0 + q.2 * q.2);
        let turn = 0.5 * (2.0 * p.2 * q.2).atan2(qq - pp);
        let major = (
            q.0 * turn.cos(),
            q.1 * turn.cos(),
            q.2 * turn.cos() + p.2 * turn.sin(),
        );
        let minor = (
            -q.0 * turn.sin(),
            -q.1 * turn.sin(),
            p.2 * turn.cos() - q.2 * turn.sin(),
        );
        let norm = |v: P| (v.0 * v.0 + v.1 * v.1 + v.2 * v.2).sqrt();
        let a = norm(major);
        Curve::Ellipse {
            centre: (0.0, 0.0, 1.0 / cos),
            axis: (s, -side * s, 0.0),
            major: (major.0 / a, major.1 / a, major.2 / a),
            radii: (a, norm(minor)),
        }
    };
    let wall = |outward: bool| Carrier::Cylinder {
        at: up,
        axis: along,
        zero,
        radius: 1.0,
        outward,
    };
    Solid {
        points: vec![
            ("o", (0.0, 0.0, 0.0)),
            ("t", top),
            ("l", left),
            ("r", right),
            ("le", end(0.0, 1.0)),
            ("re", end(0.0, -1.0)),
            ("lo", end(1.0, 0.0)),
            ("hi", end(-1.0, 0.0)),
            ("z", (0.0, 0.0, 3.0)),
            ("fl", (3.0, 3.0, 0.0)),
            ("fr", (3.0, -3.0, 0.0)),
            ("tl", (3.0, 3.0, 3.0)),
            ("tr", (3.0, -3.0, 3.0)),
            ("cl", (4.0, 3.0, 0.0)),
            ("cr", (4.0, -3.0, 0.0)),
            ("dl", (4.0, 3.0, -1.0)),
            ("dr", (4.0, -3.0, -1.0)),
            ("bl", (-2.0, 3.0, -1.0)),
            ("br", (-2.0, -3.0, -1.0)),
            ("al", (-2.0, 3.0, 3.0)),
            ("ar", (-2.0, -3.0, 3.0)),
        ],
        curves: vec![
            ("o", "l", ellipse(1.0)),
            ("l", "t", ellipse(1.0)),
            ("t", "r", ellipse(-1.0)),
            ("r", "o", ellipse(-1.0)),
            ("re", "lo", circle()),
            ("lo", "le", circle()),
            ("le", "hi", circle()),
            ("hi", "re", circle()),
        ],
        faces: vec![
            (vec!["o", "fr", "cr", "cl", "fl"], Carrier::Plane(Z)),
            (vec!["dl", "dr", "br", "bl"], Carrier::Plane(minus(Z))),
            (vec!["tl", "al", "ar", "tr", "z"], Carrier::Plane(Z)),
            (vec!["bl", "br", "ar", "al"], Carrier::Plane(minus(X))),
            (vec!["dr", "dl", "cl", "cr"], Carrier::Plane(X)),
            (vec!["dl", "bl", "al", "tl", "fl", "cl"], Carrier::Plane(Y)),
            (
                vec!["br", "dr", "cr", "fr", "tr", "ar"],
                Carrier::Plane(minus(Y)),
            ),
            (
                vec!["o", "fl", "tl", "z", "t", "l"],
                Carrier::Plane((s, -s, 0.0)),
            ),
            (
                vec!["o", "r", "t", "z", "tr", "fr"],
                Carrier::Plane((s, s, 0.0)),
            ),
            (vec!["re", "lo", "le", "hi"], Carrier::Plane(along)),
            (vec!["o", "l", "le", "lo", "re", "r"], wall(true)),
            (vec!["l", "t", "r", "re", "hi", "le"], wall(true)),
        ],
    }
}

/// **A rod that touches the floor at a vertex and rises from it builds**,
/// at 0.1 rad, wherever its chart starts its angle: at the ruling through the
/// vertex, where the two ellipses' rows lie on two turns of the chart, or
/// across from it. Red if a side tangent to the floor and held to its ties is
/// not read, or if an arc on another turn is not.
#[test]
fn a_rod_that_rises_from_the_vertex_it_touches_the_floor_at_builds() {
    let (tol, tilt) = (Tol::witness(), 0.1f64);
    let up = (-tilt.sin(), 0.0, tilt.cos());
    for (what, zero) in [("up", up), ("down", minus(up))] {
        let errors = at_rest(&rod(tilt, zero), tol);
        assert!(errors.is_empty(), "its zero {what}: {errors:?}");
    }
}

/// **A rod lying along the floor is not certified.** Tilted up by `10` ε a
/// metre, its far rim stands well clear of the band and the embedding question
/// refuses it at the vertex: across the ellipses it is tangent along it rises
/// by less than the band over the run it has there. Tilted by `1e-3` ε a metre, its far
/// rim is within the band of the floor, and the distance of a boundary part
/// refuses the body before the question is asked: that check stops this pose
/// and no other, and the question's own is
/// `a_tangent_pair_is_parted_across_its_edge_past_the_band` in
/// `crates/topo/src/injective.rs`. Red if either body certifies.
#[test]
fn a_rod_lying_along_the_floor_is_not_certified() {
    use topo::ValidationError::{BoundaryMeetsItself, EmbeddingUncertified};
    let tol = Tol::witness();
    let lying = |tilt: f64| at_rest(&rod(tilt, (-tilt.sin(), 0.0, tilt.cos())), tol);
    let clear = lying(10.0 * tol.eps());
    assert!(
        matches!(clear.as_slice(), [EmbeddingUncertified { .. }]),
        "its rim clear of the band: {clear:?}"
    );
    let within = lying(1e-3 * tol.eps());
    assert!(
        matches!(within.as_slice(), [BoundaryMeetsItself { .. }]),
        "its rim in the band: {within:?}"
    );
}
