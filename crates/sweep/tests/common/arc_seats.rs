//! Two bars at rest across each other whose seat holds an arc, at any
//! scalar.
use geom_core::{Decide, Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::{Assembled, AtRestPolicy, Body, FaceKey};

/// An outline's corners, each with the bulge of the side leaving it.
pub type Outline = &'static [(f64, f64, f64)];

/// `outline` extruded `height` up from `z0`.
pub fn prism<T: Decide + AtRestPolicy>(
    outline: &[(f64, f64, f64)],
    z0: f64,
    height: f64,
) -> Body<T> {
    let at = T::from_f64;
    let corners = (outline.iter())
        .map(|&(x, y, bulge)| (Point2::new(at(x), at(y)), at(bulge)))
        .collect();
    extruded(
        sketch_at(at(z0)),
        vec![bulge_loop(corners)],
        at(height),
        Tol::witness(),
    )
}

/// The bar of outline `a` on the plate `0 ≤ z ≤ 1` and that of `b` on it,
/// by the at-rest census.
pub fn bars<T: Decide + AtRestPolicy>(a: Outline, b: Outline) -> topo::Censused<T> {
    let mut both = prism(a, 0.0, 1.0);
    topo::graft_disjoint_all_keyed(&mut both, &prism(b, 1.0, 1.0)).unwrap();
    topo::finish_assembled(Assembled::of_solids(both), Tol::witness()).unwrap()
}

/// The faces of `body` in the plane `z = height`.
pub fn at_height(body: &Body<f64>, height: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|&(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                (frame.origin().z - height).abs() < 1e-9 && frame.axis().z.abs() > 0.5
            }
            _ => false,
        })
        .map(|(f, _)| f)
        .collect()
}

/// Two bars at rest across each other, by outline.
pub const SEATS: [(&str, Outline, Outline); 3] = [
    (
        "far ends round, flush sides",
        &[
            (0.0, 0.0, 0.0),
            (10.0, 0.0, 1.0),
            (10.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        &[
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 9.0, 1.0),
            (0.0, 9.0, 0.0),
        ],
    ),
    (
        "near ends round, crossing",
        &[
            (0.0, 0.0, 0.0),
            (10.0, 0.0, 0.0),
            (10.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
        ],
        &[
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 0.0),
            (1.0, 9.0, 0.0),
            (0.0, 9.0, 0.0),
        ],
    ),
    (
        "one round corner on a flush side",
        &[
            (0.0, 0.0, 0.0),
            (10.0, 0.0, 0.0),
            (10.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        &[
            (0.5, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 9.0, 0.0),
            (0.0, 9.0, 0.0),
            (0.0, 0.5, core::f64::consts::SQRT_2 - 1.0),
        ],
    ),
];

/// Two bars whose seat the at-rest census finds and does not record: the
/// upper comes back to the lower's side with a round bump, whose rim touches
/// that side's edge at one point away from the seat, and the check does not
/// read such a touch.
pub const OFF_THE_RECORD: (&str, Outline, Outline) = (
    "a round bump touching the side",
    &[
        (0.0, 0.0, 0.0),
        (10.0, 0.0, 0.0),
        (10.0, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ],
    &[
        (0.5, -0.5, 0.0),
        (1.5, -0.5, 0.0),
        (1.5, 2.0, 0.0),
        (3.0, 2.0, 0.0),
        (3.0, 1.5, 1.0),
        (4.0, 1.5, 0.0),
        (4.0, 5.0, 0.0),
        (0.5, 5.0, 0.0),
    ],
);
