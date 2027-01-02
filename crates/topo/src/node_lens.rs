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

/// A wall of radius `r` about `axis` through the origin.
fn wall_of(axis: Vec3<f64>, u_ref: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u_ref),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The two walls and the table's two ellipses, `e₁` then `e₂`, each held
/// at a node, the reach's pivot being the axes' meeting point: on `e₁`
/// `N₊` stands at `t = 0` and `N₋` at `π`, on `e₂` the other way round.
pub(crate) fn pair() -> (Surface<f64>, Surface<f64>, Curve3<f64>, Curve3<f64>) {
    pair_of(1.0, FRAC_PI_2)
}

/// `B`'s axis and its chart's reference direction, `A`'s axis `z` turned
/// `theta` about `x` (`y` at a right angle).
fn b_axis(theta: f64) -> (Vec3<f64>, Vec3<f64>) {
    let (s, c) = theta.sin_cos();
    (Vec3::new(0.0, s, c), Vec3::new(0.0, -c, s))
}

/// [`pair`] at radius `r`, `B`'s axis turned `theta` from `A`'s about `x`.
fn pair_of(r: f64, theta: f64) -> (Surface<f64>, Surface<f64>, Curve3<f64>, Curve3<f64>) {
    let (b, b_ref) = b_axis(theta);
    let (sa, sb) = (
        wall_of(Vec3::unit_z(), Vec3::unit_x(), r),
        wall_of(b, b_ref, r),
    );
    let reach = geom_brep::Reach::fixture(Point3::origin(), r);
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
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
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
    moved_top_piece(flip, rim_axis, 1.0, FRAC_PI_2, 0.0)
}

/// **The top piece of `A ∖ B` with `B`'s radius moved by `delta`**:
/// its edges are the equal walls' ellipses, so they lie on `A` and off
/// `B` by `delta`. At `0` it is [`top_piece`]; at a `delta` within the
/// tolerance it passes the at-rest gate with `B`'s carrier moved, its
/// nodes no longer `A`'s and `B`'s exact tangency.
fn moved_top_piece(flip: bool, rim_axis: Vec3<f64>, r: f64, theta: f64, delta: f64) -> Body<f64> {
    let tol = Tol::witness();
    let (sa, sb, e1, e2) = pair_of(r, theta);
    let sb = if delta == 0.0 {
        sb
    } else {
        let (b, b_ref) = b_axis(theta);
        wall_of(b, b_ref, r + delta)
    };
    let mut body = Body::new();
    let (np, nm, p) = (e1.eval(0.0), e1.eval(PI), e1.eval(FRAC_PI_2));
    // The rim stands a radius over the highest point of either ellipse.
    let top = (0..=64)
        .map(|k| f64::from(k) * PI / 32.0)
        .flat_map(|t| [e1.eval(t).z, e2.eval(t).z])
        .fold(f64::NEG_INFINITY, f64::max)
        + r;
    let q = Point3::new(p.x, p.y, top);
    let seed = body
        .mvfs(np, geom_brep::FaceSense::of_same_sense(!flip))
        .unwrap();
    let kb = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: sb,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let ka = body.add_surface(sa);
    let sp = SurfacePair::new(ka, kb);
    let on_b = || FaceSurface::Shared {
        key: kb,
        sense: geom_brep::FaceSense::ALONG,
    };
    let to_p = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p,
            arc(sp, &e1, (0.0, FRAC_PI_2)),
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
            arc(sp, &e1, (FRAC_PI_2, PI)),
            tol,
        )
        .unwrap();
    let lune = body
        .mef(
            MefSite::Chords {
                he1: to_nm.he_minus,
                he2: to_p.he_plus,
            },
            arc(sp, &e2, (0.0, PI)),
            on_b(),
            tol,
        )
        .unwrap();
    let wall = if flip { lune.face } else { seed.face };
    body.set_face_surface(
        wall,
        FaceSurface::Shared {
            key: ka,
            sense: geom_brep::FaceSense::ALONG,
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
        frame: geom::Frame::new(Point3::new(0.0, 0.0, top), Vec3::unit_z(), Vec3::unit_x()),
    };
    let kc = body.add_surface(cap);
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, top),
        rim_axis,
        geom_core::Size::fixture(r),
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
            carrier: geom_brep::StatedCurve::new(rim),
            param_start: 0.0,
            param_end: 2.0 * PI,
        },
        FaceSurface::Shared {
            key: kc,
            sense: geom_brep::FaceSense::ALONG,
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
            body.set_face_sense(f, geom_brep::FaceSense::of_same_sense(sense))
                .unwrap();
        } else {
            body.set_face_surface(
                f,
                FaceSurface::Shared {
                    key,
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
            )
            .unwrap();
        }
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **The lens**, finished: the top piece of `A ∖ B` at radius `r`, `B`'s
/// axis turned `theta` from `A`'s about `x` ([`moved_top_piece`], `B`'s
/// radius moved by `delta`), whose wall and lune are a lens at each node
/// `(±r, 0, 0)`.
pub(crate) fn node_lens(r: f64, theta: f64, delta: f64) -> crate::AtRestBody<f64> {
    crate::test_support::finished(
        "the lens",
        moved_top_piece(false, Vec3::new(0.0, 0.0, -1.0), r, theta, delta),
        Tol::witness(),
    )
}
