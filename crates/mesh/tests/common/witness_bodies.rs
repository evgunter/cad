//! **The iso-bounded witnesses no public construction mints**,
//! assembled through the Euler doors, the one route fronted by no
//! certification. The integration suites mesh them through the public
//! `tessellate`. Uses nothing from `mesh`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::Tol;
use geom_core::{Point3, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{Body, FaceKey};

/// The arc of `circle` from parameter `t0` to `t1`, as the scaffolding
/// spec the Euler doors certify against the arc's own endpoints.
fn arc(circle: Curve3<f64>, t0: f64, t1: f64) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), t0, t1)
        .expect("a circle carrier has an arc spec")
}

/// `body` with its chart images minted and certified
/// (`topo::mint_pcurves`), as every door that finishes a body stores
/// them: the Euler doors that assemble these witnesses store none, and
/// the chart lane reads a face's domain from them.
#[allow(clippy::expect_used)]
pub fn minted(mut body: Body<f64>) -> Body<f64> {
    topo::mint_pcurves(&mut body, Tol::witness()).expect("the witness's images mint");
    body
}

/// **The keyway**: the unit cylinder about +Z carrying ONE face whose
/// loop is the U-shaped iso domain below, and a second face (the
/// complement, on the same surface) closing the cylinder. Vertices
/// in `(u, v)`:
///
/// ```text
///   (0,1) ── (0.5,1)      (1,1) ── (1.5,1)
///     │         │            │        │
///     │      (0.5,0.6) ── (1,0.6)     │
///     │                               │
///   (0,0) ─────────────────────── (1.5,0)
/// ```
///
/// Rims at `v = 1` and the notch floor at `v = 0.6`: the interior rim
/// is what makes it a U and not a rectangle. Returns the body and the
/// U-domain face.
pub fn keyway() -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let on = |u: f64, v: f64| Point3::new(u.cos(), u.sin(), v);
    // A rim at height `v`, walked in DECREASING `u`: the circle about
    // −Z has `u = −t`, so the certified forward interval is increasing.
    let rim_back = |v: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, v),
            Vec3::new(0.0, 0.0, -1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let rim_fwd = |v: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, v),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let line = EdgeCurveSpec::line_between;
    let (v0, v1, v2, v3_, v4, v5, v6, v7) = (
        on(0.0, 0.0),
        on(1.5, 0.0),
        on(1.5, 1.0),
        on(1.0, 1.0),
        on(1.0, 0.6),
        on(0.5, 0.6),
        on(0.5, 1.0),
        on(0.0, 1.0),
    );
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(v0, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let e01 = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            v1,
            arc(rim_fwd(0.0), 0.0, 1.5),
            tol,
        )
        .unwrap();
    let strut = |body: &mut Body<f64>, at, to, spec| {
        body.mev(MevSite::Fan { he1: at, he2: at }, to, spec, tol)
            .unwrap()
    };
    let e12 = strut(&mut body, e01.he_minus, v2, line(v1, v2));
    let e23 = strut(&mut body, e12.he_minus, v3_, arc(rim_back(1.0), -1.5, -1.0));
    let e34 = strut(&mut body, e23.he_minus, v4, line(v3_, v4));
    let e45 = strut(&mut body, e34.he_minus, v5, arc(rim_back(0.6), -1.0, -0.5));
    let e56 = strut(&mut body, e45.he_minus, v6, line(v5, v6));
    let e67 = strut(&mut body, e56.he_minus, v7, arc(rim_back(1.0), -0.5, 0.0));
    body.mef(
        MefSite::Chords {
            he1: e67.he_minus,
            he2: e01.he_plus,
        },
        line(v7, v0),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    (body, seed.face)
}

/// **The oblique lens**: the unit sphere about +Z split into two faces
/// by a loop of two plane-section arcs whose planes are tilted 0.6 rad
/// off the polar axis and offset 0.3 from the centre — so each circle
/// is neither a coaxial rim nor a great circle, and the two meet at
/// `(0, ±y0, z0)`, well off the axis. Returns the body and the seed
/// face (the arcs' `A → B` side).
pub fn oblique_lens() -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let (a, d) = (0.6_f64, 0.3_f64);
    let z0 = d / a.cos();
    let y0 = (1.0 - z0 * z0).sqrt();
    let (p, q) = (Point3::new(0.0, y0, z0), Point3::new(0.0, -y0, z0));
    let r = (1.0 - d * d).sqrt();
    // The section circle through `from` and `to` in the plane with
    // unit normal `n`, oriented so the arc `from → to` has increasing
    // parameter, with `from` at parameter 0.
    let section = |n: Vec3<f64>, from: Point3<f64>, to: Point3<f64>| {
        let center = Point3::new(0.0, 0.0, 0.0) + n * d;
        let u_ref = (from - center) * (1.0 / r);
        let mut circle = Curve3::circle(center, n, geom_core::Size::fixture(r), u_ref);
        let mut t1 = circle.param_near(to, 0.0).unwrap();
        if t1 < 0.0 {
            circle = Curve3::circle(center, n * -1.0, geom_core::Size::fixture(r), u_ref);
            t1 = -t1;
        }
        arc(circle, 0.0, t1)
    };
    let n_a = Vec3::new(a.sin(), 0.0, a.cos());
    let n_b = Vec3::new(-a.sin(), 0.0, a.cos());
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(p, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let ea = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            q,
            section(n_a, p, q),
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: ea.he_minus,
            he2: ea.he_plus,
        },
        section(n_b, q, p),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    (body, seed.face)
}

/// **The zero-width slit**: the cylinder rectangle `[0, 1.5] × [0, 1]`
/// with a spur edge from the bottom rim's midpoint `(0.75, 0)` up one
/// column to `(0.75, 0.5)`, traversed up and back down by the one
/// loop. Every rim sits at an extreme, every edge's carrier is a rim
/// circle or an axial line, so the shape door admits it — and the
/// walk's polygon carries the slit's tip a feature width inside its own
/// box, which is the case the walk-consistency check keeps. Returns
/// the body and the slit face.
pub fn slit() -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let on = |u: f64, v: f64| Point3::new(u.cos(), u.sin(), v);
    let rim = |v: f64, axis_z: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, v),
            Vec3::new(0.0, 0.0, axis_z),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let line = EdgeCurveSpec::line_between;
    let (v0, v1, v3_, v2, v7, tip) = (
        on(0.0, 0.0),
        on(0.75, 0.0),
        on(1.5, 0.0),
        on(1.5, 1.0),
        on(0.0, 1.0),
        on(0.75, 0.5),
    );
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(v0, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let e01 = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            v1,
            arc(rim(0.0, 1.0), 0.0, 0.75),
            tol,
        )
        .unwrap();
    let strut = |body: &mut Body<f64>, at, to, spec| {
        body.mev(MevSite::Fan { he1: at, he2: at }, to, spec, tol)
            .unwrap()
    };
    let e13 = strut(&mut body, e01.he_minus, v3_, arc(rim(0.0, 1.0), 0.75, 1.5));
    let e32 = strut(&mut body, e13.he_minus, v2, line(v3_, v2));
    let e27 = strut(&mut body, e32.he_minus, v7, arc(rim(1.0, -1.0), -1.5, 0.0));
    body.mef(
        MefSite::Chords {
            he1: e27.he_minus,
            he2: e01.he_plus,
        },
        line(v7, v0),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    // The spur, inside the seed face's loop: `e13.he_plus` starts at
    // the bottom rim's midpoint and is the only half-edge of that loop
    // to do so, so the spur's two half-edges are spliced before it.
    strut(&mut body, e13.he_plus, tip, line(v1, tip));
    (body, seed.face)
}

/// **The pole-crossing half-cap**: the unit sphere about +Z split into
/// two faces by a rim half-circle at latitude `asin 0.5` and ONE
/// great-circle arc that runs from the rim's `u = π` end OVER THE
/// NORTH POLE to its `u = 0` end. The seed face is the half-cap
/// `[0, π] × [asin 0.5, π/2]`; the second is the rest of the sphere.
///
/// Both faces' boundaries are the SAME two edges traversed opposite
/// ways, which is what makes this body the two things it witnesses:
/// the traversed arc lies on two chart meridians (`u` jumps by π at
/// the pole), and the parse hands both faces the same levels, so their
/// fluxes are equal and opposite and `mass_properties` answers 0.0 on
/// a closed sphere (issue 1598).
///
/// Returns the body, the half-cap face and the complement face.
pub fn pole_crossing_half_cap() -> (Body<f64>, FaceKey, FaceKey) {
    let tol = Tol::witness();
    let z = 0.5_f64;
    let r = (1.0 - z * z).sqrt();
    let a = Point3::new(r, 0.0, z);
    let b = Point3::new(-r, 0.0, z);
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, z),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(r),
        Vec3::new(1.0, 0.0, 0.0),
    );
    // The great circle in the plane y = 0 anchored at `b`, oriented so
    // the arc `b → a` climbs over the north pole.
    let great = |axis: Vec3<f64>| {
        Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            axis,
            geom_core::Size::fixture(1.0),
            Vec3::new(-r, 0.0, z),
        )
    };
    let mut g = great(Vec3::new(0.0, 1.0, 0.0));
    if g.eval(core::f64::consts::FRAC_PI_2).z < z {
        g = great(Vec3::new(0.0, -1.0, 0.0));
    }
    let t_end = g.param_near(a, 0.0).expect("the arc's far end");
    // The arc's own shape, stated where it is built: `b → a` over the
    // pole is the long way round, 120° of the great circle.
    assert!(
        t_end > 0.0 && (t_end - 2.0 * core::f64::consts::FRAC_PI_3).abs() < 1e-9,
        "the over-the-pole arc spans 120 degrees, got {t_end}"
    );
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let e_rim = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            arc(rim, 0.0, core::f64::consts::PI),
            tol,
        )
        .unwrap();
    let made = body
        .mef(
            MefSite::Chords {
                he1: e_rim.he_minus,
                he2: e_rim.he_plus,
            },
            arc(g, 0.0, t_end),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    (body, seed.face, made.face)
}

/// **The apex-crossing bow tie**: the 45° cone about +Z with its apex
/// at the origin, cut into two faces by rims at signed slant ∓1 and
/// two generator segments that run THROUGH the apex. Every carrier is
/// a certified generator or coaxial rim and both rims sit at the
/// extremes, so the shape door admits it; the traversed segments leave
/// their chart branch at the apex, where `u` jumps to the mirror
/// nappe.
///
/// The cone's sibling of [`pole_crossing_half_cap`], and the reason
/// this unit's class sweep does not read "the cone is immune".
pub fn apex_crossing_bowtie() -> (Body<f64>, FaceKey, FaceKey) {
    let tol = Tol::witness();
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let (a, b, c, d) = (
        Point3::new(s, 0.0, -s),
        Point3::new(-s, 0.0, -s),
        Point3::new(-s, 0.0, s),
        Point3::new(s, 0.0, s),
    );
    let rim = |z: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, z),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(s),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let line = EdgeCurveSpec::line_between;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
            )),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let e_ab = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            arc(rim(-s), 0.0, core::f64::consts::PI),
            tol,
        )
        .unwrap();
    let strut = |body: &mut Body<f64>, at, to, spec| {
        body.mev(MevSite::Fan { he1: at, he2: at }, to, spec, tol)
            .unwrap()
    };
    // `b → d` and `c → a` are the two lines through the apex.
    let e_bd = strut(&mut body, e_ab.he_minus, d, line(b, d));
    let e_dc = strut(
        &mut body,
        e_bd.he_minus,
        c,
        arc(rim(s), 0.0, core::f64::consts::PI),
    );
    let made = body
        .mef(
            MefSite::Chords {
                he1: e_dc.he_minus,
                he2: e_ab.he_plus,
            },
            line(c, a),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    (body, seed.face, made.face)
}

/// **The one-circle cut**: a closed two-face body whose faces share ONE
/// circle, stated as two half arcs between the circle's `t = 0` and
/// `t = π` points — so each face's single loop is those two arcs and
/// nothing else. With the circle a rim of a curved `seed` or `made`
/// surface this is the meridian-free face: a sphere cap, a cone's apex
/// cap or a cylinder's one-rim face, closed by a disc (`made` a plane)
/// or by its own complement (`made` absent, both faces on `seed`).
///
/// With two surfaces the edges are described as their intersection,
/// each with a witness point on its own arc; with one they are
/// described at rest on it.
pub fn one_circle_cut(
    circle: &Curve3<f64>,
    seed: Surface<f64>,
    made: Option<Surface<f64>>,
) -> Body<f64> {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let start = body
        .mvfs(circle.eval(0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        start.face,
        FaceSurface::New {
            surface: seed,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: start.r#loop,
            },
            circle.eval(PI),
            arc(circle.clone(), 0.0, PI),
            tol,
        )
        .unwrap();
    let transverse = made.is_some();
    let second = body
        .mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: first.he_plus,
            },
            arc(circle.clone(), PI, TAU),
            made.map_or(FaceSurface::Inherit, |surface| FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            }),
            tol,
        )
        .unwrap();
    let s_seed = body.get_face(start.face).unwrap().surface;
    let s_made = body.get_face(second.face).unwrap().surface;
    for (edge, mid) in [(first.edge, FRAC_PI_2), (second.edge, PI + FRAC_PI_2)] {
        if transverse {
            let curve = body.get_edge(edge).unwrap().curve;
            let spec = body
                .get_curve_geom(curve)
                .unwrap()
                .certified()
                .unwrap()
                .restated_spec();
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(s_seed, s_made),
                    selector: geom_brep::CurveSelector::Witness(circle.eval(mid)),
                },
                ..spec
            };
            body.set_edge_curve(edge, spec, tol).unwrap();
        } else {
            body.describe_at_rest(edge, tol).unwrap();
        }
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}
