//! **The equal rods' node, by hand** (test fixtures): two unit cylinders
//! whose axes meet at right angles, `A` about `z`, `B` about `y`, their
//! two bisector-plane ellipses, and the top piece of `A ∖ B`, whose wall
//! and lune are a lens at each node. `boolean`'s node probe builds its
//! bodies from these, and the lens's pencil rows ask the top piece.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::Body;

use crate::construction::{FaceSurface, MefSite, MevSite};
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, EqualCylinderSection, SurfacePair};
use geom_core::{Band, Point3, Tol, Vec3};

pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

pub(crate) fn wall(axis: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u_ref),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// The two walls and the table's two ellipses, `e₁` then `e₂`. On `e₁`
/// the nodes stand at `t = ±π/2` (`N₊` at `π/2`), on `e₂` at `t = ∓π/2`.
pub(crate) fn pair() -> (Surface<f64>, Surface<f64>, Curve3<f64>, Curve3<f64>) {
    let (sa, sb) = (
        wall(Vec3::unit_z(), Vec3::unit_x()),
        wall(Vec3::unit_y(), Vec3::unit_z()),
    );
    let reach = geom_brep::Reach::fixture(Point3::origin(), 1.0);
    let Ok(EqualCylinderSection::TwoEllipses { e1, e2, .. }) =
        geom_brep::cylinder_cylinder_section(&sa, &sb, &reach.ball(), band())
    else {
        panic!("the table constructs the two ellipses");
    };
    (sa, sb, e1, e2)
}

/// An arc of `carrier` over `[t0, t1]`, described as the walls' section
/// through its midpoint.
pub(crate) fn arc(
    pair: SurfacePair,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair,
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: carrier.clone(),
        param_start: t0,
        param_end: t1,
    }
}

/// Each boundary edge of `face`: its carrier and its midpoint.
pub(crate) fn arcs(body: &Body<f64>, face: crate::FaceKey) -> Vec<(Curve3<f64>, Point3<f64>)> {
    let view = body.proven_face(face);
    view.boundary()
        .filter_map(|m| match m {
            crate::live::BoundaryMember::Edge { edge, .. } => Some(edge.key()),
            crate::live::BoundaryMember::Isolated { .. } => None,
        })
        .map(|ek| {
            let c = body
                .get_edge(ek)
                .and_then(|e| body.get_curve_geom(e.curve))
                .and_then(crate::null::CurveGeom::certified)
                .expect("a certified arc");
            let (t0, t1) = c.params();
            (c.carrier().clone(), c.carrier().mid_point(t0, t1))
        })
        .collect()
}

/// **The top piece of `A ∖ B`**: `A`'s rod above `z = |y|` up to its
/// cap at `z = 2`. Its faces are `A`'s wall above the ellipses, closed
/// along the ruling `(0, 1, z)` from `P = (0, 1, 1)` on `e₁` to
/// `Q = (0, 1, 2)` on the rim; `B`'s lune `z > 0`, material outside
/// `B`; and the cap. Its nodes are valence-2 vertices: `e₁`'s `hi` arc
/// and `e₂`'s `lo` arc meet there. `flip` mints the seed the other way
/// round.
pub(crate) fn top_piece(flip: bool, rim_axis: Vec3<f64>) -> Body<f64> {
    moved_top_piece(flip, rim_axis, 0.0)
}

/// **The top piece of `A ∖ B` with `B`'s radius moved by `delta`**:
/// its edges are the equal walls' ellipses, so they lie on `A` and off
/// `B` by `delta`. At `0` it is [`top_piece`]; at a `delta` within the
/// tolerance it passes the at-rest gate with `B`'s carrier moved, its
/// nodes no longer `A`'s and `B`'s exact tangency.
fn moved_top_piece(flip: bool, rim_axis: Vec3<f64>, delta: f64) -> Body<f64> {
    let tol = Tol::witness();
    let (sa, sb, e1, e2) = pair();
    let sb = if delta == 0.0 {
        sb
    } else {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0 + delta, tol),
        }
    };
    let mut body = Body::new();
    let (np, nm) = (Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0));
    let (p, q) = (Point3::new(0.0, 1.0, 1.0), Point3::new(0.0, 1.0, 2.0));
    let seed = body.mvfs(np, !flip).unwrap();
    let kb = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: sb,
                sense: true,
            },
        )
        .unwrap();
    let ka = body.add_surface(sa);
    let sp = SurfacePair::new(ka, kb);
    let on_b = || FaceSurface::Shared {
        key: kb,
        sense: true,
    };
    let to_p = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p,
            arc(sp, &e1, (FRAC_PI_2, PI)),
            tol,
        )
        .unwrap();
    let to_nm = body
        .mev(
            MevSite::Fan {
                he1: to_p.he_minus,
                he2: to_p.he_minus,
            },
            nm,
            arc(sp, &e1, (PI, 3.0 * FRAC_PI_2)),
            tol,
        )
        .unwrap();
    let lune = body
        .mef(
            MefSite::Chords {
                he1: to_nm.he_minus,
                he2: to_p.he_plus,
            },
            arc(sp, &e2, (FRAC_PI_2, 3.0 * FRAC_PI_2)),
            on_b(),
            tol,
        )
        .unwrap();
    let wall = if flip { lune.face } else { seed.face };
    body.set_face_surface(
        wall,
        FaceSurface::Shared {
            key: ka,
            sense: true,
        },
    )
    .unwrap();
    let at_p = [to_p.vertex, seed.vertex, to_nm.vertex]
        .into_iter()
        .find_map(|to| body.find_half_edge(wall, to_p.vertex, to))
        .expect("a half from P in the wall face");
    let seam = body
        .mev(
            MevSite::Fan {
                he1: at_p,
                he2: at_p,
            },
            q,
            EdgeCurveSpec::line_between(p, q).at_rest_in_chart(ka, true),
            tol,
        )
        .unwrap();
    let cap = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let kc = body.add_surface(cap);
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, 2.0),
        rim_axis,
        geom_core::Size::fixture(1.0),
        Vec3::unit_y(),
    );
    body.mef(
        MefSite::Chords {
            he1: seam.he_minus,
            he2: seam.he_minus,
        },
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(ka, kc),
                selector: geom_brep::CurveSelector::Witness(rim.mid_point(0.0, 2.0 * PI)),
            },
            carrier: rim,
            param_start: 0.0,
            param_end: 2.0 * PI,
        },
        FaceSurface::Shared {
            key: kc,
            sense: true,
        },
        tol,
    )
    .unwrap();
    // Each face takes its surface and side: the cap's edges are all
    // circles, the wall's carry the ruling, and the lune is B's, its
    // material outside B.
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    for f in faces {
        let kinds: Vec<_> = arcs(&body, f).into_iter().map(|(c, _)| c).collect();
        let (key, sense) = if kinds.iter().all(|c| matches!(c, Curve3::Circle(..))) {
            (kc, true)
        } else if kinds.iter().any(|c| matches!(c, Curve3::Line(_))) {
            (ka, true)
        } else {
            (kb, false)
        };
        if body.get_face(f).expect("the face").surface == key {
            body.set_face_sense(f, sense).unwrap();
        } else {
            body.set_face_surface(f, FaceSurface::Shared { key, sense })
                .unwrap();
        }
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **The lens**, finished: the top piece of `A ∖ B` ([`moved_top_piece`],
/// `B`'s radius moved by `delta`), whose wall and lune are a lens at
/// each node.
pub(crate) fn node_lens(delta: f64) -> crate::AtRestBody<f64> {
    crate::test_support::finished(
        "the lens",
        moved_top_piece(false, Vec3::new(0.0, 0.0, -1.0), delta),
        Tol::witness(),
    )
}
