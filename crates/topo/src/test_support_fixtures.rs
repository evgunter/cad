//! **The Euler-op fixture family**: the unit cube, the prism builders,
//! the straddle seat, the §9.3 ring and hole surgery, the
//! cylinder-wall sheet, and the construction steps they share. Generic
//! over the scalar lane (`f64`, `Dual`, `Interval` — every `Decide`
//! scalar) wherever the builder is.
//!
//! **Three families, and what separates them is the boundary they can
//! describe.**
//!
//! The POLYHEDRAL family — [`prism_ops`] and everything grown from it,
//! [`geometric_cube`] and [`straddle_seat`] — puts a certified chord
//! line on every edge, and face geometry is the one axis its doors
//! differ on, as a parameter ([`FaceGeometry`]): the certified doors
//! put a `Plane` on every face and build a body whose mass properties
//! compute, while [`declined_cube`] leaves all `n + 2` faces on the one
//! pending surface slot the seed `mvfs` minted, because the
//! suites it serves read that shared key.
//!
//! [`cyl_wall_sheet`] is the second family, and neither sentence is true
//! of it: its rims are `Curve3::Circle` carriers described as the
//! cylinder cut by a plane, and its faces are on the cylinder its
//! [`CylFrame`] names, so there is no `FaceGeometry` to choose. It has
//! an axis of its own instead, [`CylKey`], and it is not about a
//! face's geometry but about WHICH face carries the cylinder key. Only
//! its two meridian struts are chords. A suite wanting a curved chart
//! comes here; a suite wanting a polyhedron does not.
//!
//! [`bezier_arc_sheet`] and [`spiric_cap`] are a third: a planar sheet
//! bounded by one curved edge and the chord back, for suites that read
//! a carrier which is neither a line nor a circle. The first's arc is a
//! NURBS carrier described by its image in the plane's chart; the
//! second's is a `Curve3::Spiric` described as a torus cut by the
//! sheet's plane. Each is built in a [`fresh_keyed_body`], so a key a
//! refusal names resolves in that body only.
//!
//! # Which home this is, and the one it is not
//!
//! [`crate::test_support_impl`]'s docs state this crate's homes for
//! test vocabulary and the rule that routes an item — and a family —
//! between them. This module is the home for what a `tests/` binary
//! and an in-crate probe must BOTH be able to name, which is the one
//! thing neither `src/fixtures.rs` nor a module under `tests/` can
//! serve. Its consumers are this crate's `tests/` binaries, which
//! reach it as `crate::test_support`, and this crate's own in-crate
//! probes, which reach it by path. It is gated on the test arms alone
//! — nothing the library itself needs lives here, which is why it does
//! not carry `test_support_impl`'s `debug_assertions` arm.
//!
//! The family is here **whole**, which is that rule's family clause and
//! not its narrowest-home clause: `geometric_cube` and
//! `describe_as_intersections` are what
//! `crate::cert_m3r1_probes` names from `src/`, and the builders,
//! bundles and assertions they share a vocabulary with travel with
//! them rather than being split across two homes.
//!
//! **It is not `crate::fixtures`, and the two are not two spellings of
//! one thing.** (Not linked: that module is `#[cfg(test)]` and does not
//! exist in a doc build.) Its RAW family is built through the raw
//! builder — `NaN` NURBS surfaces, self-loop circle carriers,
//! index-derived collinear points standing in for positions nobody
//! reads — for structural tests that never read a coordinate. Every
//! door here builds through the Euler operators instead, with real
//! points and a certified chord on every edge whichever
//! [`FaceGeometry`] it is handed. **A declined face surface does not
//! narrow that difference**: [`declined_cube`]'s corners are the unit
//! cube's corners and its edges are the chords between them, which is
//! what a raw-family body is not, and `crate::fixtures`' own
//! operator-built family grows from this door rather than from a
//! sequence of its own. A raw-family body is not a substitute for one
//! of these at any call site, and
//! `the_two_prism_families_build_different_bodies` below is the
//! assertion that says so in a form a rebinding would break.

// Test-support code: panicking is a test's failure mechanism (L5), and
// fixture unwraps are on keys the fixture itself just minted.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#![allow(dead_code)] // key bundles expose every minted key; a consumer picks what it needs
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

use crate::{Body, EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary};

use crate::construction::{
    FaceSurface, KemrResult, KfmrhResult, MefCreated, MefSite, MevCreated, MevSite, MvfsCreated,
};
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair, newell_plane};
use geom_core::Tol;
use geom_core::{Band, Point3, Real, Vec3};

/// **The two independent at-rest rules a conventional chord breaks**,
/// asserted as a pair over exactly this body's edges — and nothing
/// else reported.
///
/// A body assembled from Euler ops and then grafted with planes holds
/// every chord at the SCAFFOLDING door: `mev_line` and `mef_chord`
/// mint an edge before any face surface exists, so they have no chart
/// to name. At rest that breaks the transience fence (U2 Q2): an edge
/// with two faces has a chart, so a scaffold there is a construction
/// that stopped half-way. The fence fires regardless of dihedral class.
/// Prefer-intrinsic (D2) does not fire as well: it keys on the
/// description's form, and a scaffold is not a conventional form.
///
/// This helper pins one report per edge, over exactly the edge arena,
/// in its order, with no other kind and no cascade, so a rule firing
/// twice on one edge, or missing one, fails here.
pub fn assert_every_chord_named_by_the_fence<T: Real>(
    body: &Body<T>,
    errs: &[crate::ValidationError],
) {
    let edges: Vec<crate::EdgeKey> = body.edges().map(|(k, _)| k).collect();
    let scaffolds: Vec<_> = errs
        .iter()
        .filter_map(|e| match e {
            crate::ValidationError::ScaffoldAtRest { edge } => Some(*edge),
            _ => None,
        })
        .collect();
    assert_eq!(
        scaffolds, edges,
        "the fence names every chord still at the scaffolding door, once: {errs:?}"
    );
    assert_eq!(
        errs.len(),
        edges.len(),
        "and nothing else is reported: {errs:?}"
    );
}

/// The unit cube's [`PrismOps`] at `n = 4` — the same keys in the same
/// construction order, flattened into fixed-length arrays — together
/// with the body they were minted into. Both unit-cube doors return it:
/// [`geometric_cube`] and [`declined_cube`] differ in what their faces
/// carry, never in which keys exist or in what order.
pub struct CubeOps<T: Real> {
    pub body: Body<T>,
    pub seed: MvfsCreated,
    /// [`PrismOps::chain`] then [`PrismOps::struts`], in that order:
    /// `[0..3]` are the bottom rim edges v0→v1, v1→v2, v2→v3 and
    /// `[3..7]` the four struts up from v0, v1, v2, v3.
    pub mevs: [MevCreated; 7],
    /// **The order is the interface.** [`PrismOps::bottom`] then
    /// [`PrismOps::sides`]: `[0]` is the `z = 0` bottom cap and
    /// `[1..5]` are the walls over [`UNIT_SQUARE`]'s segments 0 to 3,
    /// so `[1]` is `y = 0`, `[2]` is `x = 1`, `[3]` is `y = 1` and
    /// `[4]` is `x = 0`. The top cap is the seed face and is in
    /// neither array. Consumers index this — `cert_m3r1_probes` takes
    /// `[1]` as the front wall, `null` takes `[0]` and `[1]` as a face
    /// pair — so a reordering that preserved the lengths would move
    /// them onto other faces silently.
    pub mefs: [MefCreated; 5],
}

/// **A cone cap**: the face on the cone of half-angle `alpha` about
/// `+z` from the origin bounded by its one circle at height `z`, two
/// half-circle edges with no seam, so it holds the apex inside and none
/// of its boundary reaches it.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn cone_cap(alpha: f64, z: f64, tol: Tol) -> (Body<f64>, FaceKey) {
    cone_cap_in::<f64>(alpha, z, tol)
}

/// [`cone_cap`] at any scalar.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn cone_cap_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
    alpha: f64,
    z: f64,
    tol: Tol,
) -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let face = cone_cap_into(&mut body, alpha, z, tol);
    (body, face)
}

/// [`cone_cap_in`]'s cap as another solid of `body`; its wall.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
// pcurve-posture: Maintains — a fixture builder: grows the cap, then runs the pass over the body
// tier1: survives — a test-support fixture builder: grows a cone's cap through `mvfs`, `mev` and
// `mef` (asserting), as `cyl_wall_sheet_tilted` grows its sheet
pub fn cone_cap_into<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    alpha: f64,
    z: f64,
    tol: Tol,
) -> FaceKey {
    cone_cap_on(body, (alpha, z), (Vec3::unit_z(), 0.0), tol)
}

/// [`cone_cap`] with its cone held at the circle at height `h`, on the
/// axis that opens on that side of the apex: the cap lies on the opening
/// nappe from a circle above, and on the mirror nappe from one below.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug), and at
/// `h = 0`, which is no circle.
pub fn cone_cap_held(alpha: f64, z: f64, h: f64, tol: Tol) -> (Body<f64>, FaceKey) {
    assert!(h != 0.0, "a circle off the apex");
    let mut body = Body::new();
    let along = Vec3::unit_z() * h.signum();
    let face = cone_cap_on(&mut body, (alpha, z), (along, h.abs()), tol);
    (body, face)
}

/// [`cone_cap`] on the cone whose axis runs the other way, so that the same
/// face lies on its mirror nappe.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn cone_cap_mirrored(alpha: f64, z: f64, tol: Tol) -> (Body<f64>, FaceKey) {
    let mut body = Body::new();
    let face = cone_cap_on(&mut body, (alpha, z), (-Vec3::unit_z(), 0.0), tol);
    (body, face)
}

/// [`cone_cap_into`] on the cone of axis `along`, `±z`, held `held` along
/// it from its apex.
fn cone_cap_on<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (alpha, z): (f64, f64),
    (along, held): (Vec3<f64>, f64),
    tol: Tol,
) -> FaceKey {
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_brep::CurveSelector;
    let f = geom_core::test_support::fixture::<T>;
    let p = |x: f64, y: f64, z: f64| Point3::new(f(x), f(y), f(z));
    let (unit_z, unit_x) = (
        Vec3::new(f(0.0), f(0.0), f(1.0)),
        Vec3::new(f(1.0), f(0.0), f(0.0)),
    );
    let axis = Vec3::new(f(along.x), f(along.y), f(along.z));
    let cone = || {
        let slope = geom::ConeSlope::fixture_half_angle(f(alpha));
        let frame = geom::Frame::new(p(0.0, 0.0, along.z * held), axis, unit_x);
        Surface::Cone(if held == 0.0 {
            geom::Cone::at_apex(frame, slope)
        } else {
            let radius = f(held * geom_core::Real::tan(alpha));
            geom::Cone::at_circle(frame, geom::Radius::fixture(radius, tol), slope)
        })
    };
    let r = z * geom_core::Real::tan(alpha);
    let on = |u: f64| p(r * geom_core::Real::cos(u), r * geom_core::Real::sin(u), z);
    let seed = body.mvfs(on(0.0), geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(p(0.0, 0.0, z), unit_z, unit_x),
    });
    body.set_face_surface(
        seed.face,
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let carrier = body.add_surface(cone());
    let half = |u0: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(carrier, plane),
            selector: CurveSelector::Witness(on(u0 + FRAC_PI_2)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            p(0.0, 0.0, z),
            unit_z,
            geom_core::Size::fixture(f(r)),
            unit_x,
        )),
        param_start: f(u0),
        param_end: f(u0 + PI),
    };
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            on(PI),
            half(0.0),
            tol,
        )
        .unwrap();
    let face = body
        .lifting_rechart_refusals_for_tests(|body| {
            body.mef(
                MefSite::Chords {
                    he1: e.he_minus,
                    he2: e.he_plus,
                },
                half(PI),
                FaceSurface::Shared {
                    key: carrier,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
        })
        .unwrap()
        .face;
    crate::pcurves::mint_pcurves(body, tol).unwrap();
    face
}

/// The full rim at height `z` of the cone about `z` whose apex stands at
/// `(0, 0, apex)` and whose radius grows `k` per unit of height, as the
/// intersection of `cone` and the rim plane there (normal `normal`), and
/// that plane.
fn cone_rim(
    body: &mut Body<f64>,
    cone: crate::geometry::SurfaceKey,
    (apex, k): (f64, f64),
    z: f64,
    normal: Vec3<f64>,
) -> (EdgeCurveSpec<f64>, crate::geometry::SurfaceKey) {
    let r = k * (z - apex);
    // The rim's axis is `±z` and `x` lies square to it, so the frame is
    // stated about the held axis.
    let held = |axis: Vec3<f64>| {
        geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            Point3::new(0.0, 0.0, z),
            geom_core::UnitVec3::along(axis),
            Vec3::unit_x(),
        ))
    };
    let rim_plane = body.add_surface(Surface::Plane {
        frame: held(normal),
    });
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(cone, rim_plane),
            selector: geom_brep::CurveSelector::Witness(Point3::new(-r, 0.0, z)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::Circle(geom::Circle::new(
            held(-normal),
            geom_core::Size::fixture(r),
        ))),
        param_start: 0.0,
        param_end: core::f64::consts::TAU,
    };
    (spec, rim_plane)
}

/// **A seamless frustum band** of the unit cone about `z` (apex at the
/// origin, half-angle π/4) over `z ∈ [z0, z1]`:
/// one face bounded by its two full rims and no generator edge, so it
/// does not describe. Built as the cylinder's seamless band is: each
/// rim splits off a cap, a strut joins them, and the strut's kill
/// leaves the band two loops.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn seamless_cone_band(z0: f64, z1: f64, tol: Tol) -> (Body<f64>, FaceKey) {
    seamless_cone_band_on((0.0, 1.0), z0, z1, tol)
}

/// [`seamless_cone_band`] on the cone about `z` whose apex stands at
/// `(0, 0, apex)` and whose radius grows `k` per unit of height.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn seamless_cone_band_on(
    (apex, k): (f64, f64),
    z0: f64,
    z1: f64,
    tol: Tol,
) -> (Body<f64>, FaceKey) {
    seamless_cone_band_off(0.0, (apex, k), z0, z1, tol)
}

/// [`seamless_cone_band_on`] whose surface's cone stands `off` along `z`
/// from the one its rims lie on, which the rims' certificates allow within
/// the tolerance.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn seamless_cone_band_off(
    off: f64,
    (apex, k): (f64, f64),
    z0: f64,
    z1: f64,
    tol: Tol,
) -> (Body<f64>, FaceKey) {
    let at = [z0, z1];
    seamless_band_on_cone(
        (apex + off, k),
        at.map(|z| Point3::new(k * (z - apex), 0.0, z)),
        |body, cone, end| {
            let normal = [Vec3::new(0.0, 0.0, -1.0), Vec3::unit_z()][end];
            cone_rim(body, cone, (apex, k), at[end], normal)
        },
        tol,
    )
}

/// **A seamless band cut askew** of the cone about `z` with its apex at the
/// origin and radius `k` per unit of height, between its cuts by
/// `z = lean·x + c`, `c` each of `cuts`: one face on two closed ellipses,
/// whose radii run from `k·c/(1 + k·lean)` to `k·c/(1 − k·lean)`.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug), or a cut is
/// no ellipse (`k·lean ≥ 1`).
pub fn cone_band_cut_askew(k: f64, lean: f64, cuts: [f64; 2], tol: Tol) -> (Body<f64>, FaceKey) {
    let n = (1.0 + lean.powi(2)).sqrt();
    let ends = |c: f64| (k * c / (1.0 - k * lean), -k * c / (1.0 + k * lean));
    let on = |c: f64, x: f64| Point3::new(x, 0.0, lean * x + c);
    seamless_band_on_cone(
        (0.0, k),
        cuts.map(|c| on(c, ends(c).0)),
        |body, cone, end| {
            let c = cuts[end];
            let (x1, x2) = ends(c);
            let centre = on(c, 0.5 * (x1 + x2));
            let semi_v = ((k * centre.z).powi(2) - centre.x.powi(2)).sqrt();
            let frame = |side: f64| {
                geom::Frame::new(
                    centre,
                    Vec3::new(-lean / n, 0.0, 1.0 / n) * side,
                    Vec3::new(1.0 / n, 0.0, lean / n),
                )
            };
            let outward = [-1.0, 1.0][end];
            let plane = body.add_surface(Surface::Plane {
                frame: frame(outward),
            });
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(cone, plane),
                    selector: geom_brep::CurveSelector::Witness(on(c, x2)),
                },
                carrier: geom_brep::StatedCurve::new(Curve3::Ellipse(geom::Ellipse::new(
                    frame(-outward),
                    geom_core::Size::fixture(0.5 * (x1 - x2) * n),
                    geom_core::Size::fixture(semi_v),
                ))),
                param_start: 0.0,
                param_end: core::f64::consts::TAU,
            };
            (spec, plane)
        },
        tol,
    )
}

/// The band both [`seamless_cone_band_off`] and [`cone_band_cut_askew`]
/// build, on the cone about `z` with its apex at `(0, 0, apex)` and radius
/// `k` per unit of height: `rim` states the edge and the plane of each end,
/// `0` and `1`, whose edge starts and ends at its point of `starts`.
fn seamless_band_on_cone(
    (apex, k): (f64, f64),
    starts: [Point3<f64>; 2],
    mut rim: impl FnMut(
        &mut Body<f64>,
        crate::geometry::SurfaceKey,
        usize,
    ) -> (EdgeCurveSpec<f64>, crate::geometry::SurfaceKey),
    tol: Tol,
) -> (Body<f64>, FaceKey) {
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(starts[0], geom_brep::FaceSense::ALONG).unwrap();
    let cone = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                        Point3::new(0.0, 0.0, apex),
                        geom_core::UnitVec3::along(Vec3::unit_z()),
                        Vec3::unit_x(),
                    )),
                    geom::ConeSlope::fixture(k),
                )),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let (bottom, bottom_plane) = rim(&mut body, cone, 0);
    let cap_b = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            bottom,
            FaceSurface::Shared {
                key: bottom_plane,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: cap_b.he_plus,
                he2: cap_b.he_plus,
            },
            starts[1],
            tol,
        )
        .unwrap();
    let (top, top_plane) = rim(&mut body, cone, 1);
    body.mef(
        MefSite::Chords {
            he1: strut.he_minus,
            he2: strut.he_minus,
        },
        top,
        FaceSurface::Shared {
            key: top_plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )
    .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    (body, seed.face)
}

/// **A seamless band between two circles about `z`**, on `carrier`, a
/// surface of revolution about it: one face on two closed rims, the first
/// its ring or its outline as the kernel leaves them, each rim `(radius, z)`
/// from the first below to the second above.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn seamless_round_band_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
    carrier: Surface<T>,
    rims: [(T, T); 2],
    sense: geom_brep::FaceSense,
    tol: Tol,
) -> (Body<T>, FaceKey) {
    let (o, unit_x) = (T::from_f64(0.0), Vec3::<T>::unit_x());
    let mut body = Body::<T>::new();
    let starts = rims.map(|(r, z)| Point3::new(r, o, z));
    let seed = body.mvfs(starts[0], geom_brep::FaceSense::ALONG).unwrap();
    let wall = FaceSurface::New {
        surface: carrier,
        sense,
    };
    let wall = body.set_face_surface(seed.face, wall).unwrap();
    let rim = |body: &mut Body<T>, end: usize| {
        let (r, z) = rims[end];
        let normal = [-Vec3::<T>::unit_z(), Vec3::unit_z()][end];
        let frame = |axis| geom::Frame::new(Point3::new(o, o, z), axis, unit_x);
        let plane = body.add_surface(Surface::Plane {
            frame: frame(normal),
        });
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(wall, plane),
                selector: geom_brep::CurveSelector::Witness(Point3::new(-r, o, z)),
            },
            carrier: geom_brep::StatedCurve::new(Curve3::Circle(geom::Circle::new(
                frame(-normal),
                geom_core::Size::fixture(r),
            ))),
            param_start: o,
            param_end: T::tau(),
        };
        let cap = FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        };
        (spec, cap)
    };
    let (spec, cap) = rim(&mut body, 0);
    let lone = MefSite::Lone {
        r#loop: seed.r#loop,
    };
    let below = body.mef(lone, spec, cap, tol).unwrap();
    let fan = MevSite::Fan {
        he1: below.he_plus,
        he2: below.he_plus,
    };
    let strut = body.mev_line(fan, starts[1], tol).unwrap();
    let (spec, cap) = rim(&mut body, 1);
    let chords = MefSite::Chords {
        he1: strut.he_minus,
        he2: strut.he_minus,
    };
    body.mef(chords, spec, cap, tol).unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    (body, seed.face)
}

/// **A sphere cap**: the face on the unit sphere about the origin
/// (axis `+z`) bounded by its one circle at height `z`, two half-circle
/// edges with no seam, built as [`cone_cap`] builds its cap: the rim
/// plane is the seed face and the cap the face `mef` mints. The cap is
/// the sphere BELOW the rim, holding the south pole, and the body the
/// unit ball below the plane `z`: the plane's outward normal is `+z`.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn sphere_cap(z: f64, tol: Tol) -> (Body<f64>, FaceKey) {
    sphere_cap_framed(
        z,
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        tol,
    )
}

/// **A sphere cap on a sphere charted by `frame`** (about the origin):
/// [`sphere_cap`]'s body, the cap below the rim at height `z`, its
/// sphere's longitude and latitude read in `frame`. With `frame`'s
/// reference direction `−z` the cap's middle lies on the chart's seam at
/// its equator.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn sphere_cap_framed<T: geom_core::Decide + crate::props::AtRestPolicy>(
    z: f64,
    frame: geom::Frame<T>,
    tol: Tol,
) -> (Body<T>, FaceKey) {
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_brep::CurveSelector;
    let c = geom_core::test_support::fixture::<T>;
    let r = (1.0 - z.powi(2)).sqrt();
    let at = |x: f64, y: f64, z: f64| Point3::new(x, y, z).map(c);
    let on = |u: f64| at(r * geom_core::Real::cos(u), r * geom_core::Real::sin(u), z);
    let mut body = Body::<T>::new();
    let seed = body.mvfs(on(0.0), geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(at(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
    });
    body.set_face_surface(
        seed.face,
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let carrier = body.add_surface(Surface::Sphere {
        frame,
        radius: geom::Radius::fixture(T::one(), tol),
    });
    let half = |u0: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(carrier, plane),
            selector: CurveSelector::Witness(on(u0 + FRAC_PI_2)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            at(0.0, 0.0, z),
            Vec3::unit_z(),
            geom_core::Size::fixture(c(r)),
            Vec3::unit_x(),
        )),
        param_start: c(u0),
        param_end: c(u0 + PI),
    };
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            on(PI),
            half(0.0),
            tol,
        )
        .unwrap();
    let face = body
        .lifting_rechart_refusals_for_tests(|body| {
            body.mef(
                MefSite::Chords {
                    he1: e.he_minus,
                    he2: e.he_plus,
                },
                half(PI),
                FaceSurface::Shared {
                    key: carrier,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
        })
        .unwrap()
        .face;
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, face)
}

/// The chord-line spec between two points, with the extrude-flavored
/// pushforward description (the sweep's own form for side struts).
pub fn line<T: Real>(p0: Point3<T>, p1: Point3<T>) -> EdgeCurveSpec<T> {
    EdgeCurveSpec::line_between(p0, p1)
}

/// **The segment between two exact points**, enclosed: the line over
/// their chord, and its span `(0, length)`.
#[cfg(test)]
pub(crate) fn exact_segment(
    a: [f64; 3],
    z: [f64; 3],
) -> (
    Curve3<geom_core::Interval>,
    (geom_core::Interval, geom_core::Interval),
) {
    let p =
        |q: [f64; 3]| Point3::new(q[0], q[1], q[2]).map(|x| geom_core::Interval::from_bounds(x, x));
    let (line, length) = geom::Line::chord(p(a), p(z));
    (
        Curve3::Line(line),
        (geom_core::Interval::from_bounds(0.0, 0.0), length),
    )
}

/// A Newell-certified plane from an outward-CCW-ordered corner list,
/// charted along its first edge.
pub fn plane<T: geom_core::Decide>(corners: &[Point3<T>], tol: Tol) -> Surface<T> {
    newell_plane(corners, corners[1] - corners[0], Band::linear(tol).unwrap()).unwrap()
}

/// **`mef` of a self-loop at `site` on the unit circle stated from `at`**,
/// the site's one vertex's point ([`unit_circle_from`]), on the parent's
/// surface: a circular face whose edge has a carrier.
///
/// # Panics
///
/// Where the `mef` refuses: a fixture's circle certifies.
// pcurve-posture: Maintains — `mef` with a stated circle, already sorted above; it attaches no
// pcurve of its own
// tier1: survives — a test-support fixture builder: one `mef`, which asserts
pub fn mef_unit_circle(
    body: &mut Body<f64>,
    site: crate::euler::MefSite,
    at: Point3<f64>,
    tol: Tol,
) -> crate::euler::MefCreated {
    body.mef(
        site,
        unit_circle_from(at),
        crate::euler::FaceSurface::Inherit,
        tol,
    )
    .expect("a fixture's stated circle certifies")
}

/// **The unit circle about `p + x̂` in the plane through `p` normal to
/// `ẑ`, as a closed edge from `p` round to it**: a whole turn of a
/// stated circle, for a fixture that wants a closed edge at `p` whose
/// geometry it names. The circle runs `p`, `p + x̂ − ŷ`, `p + 2x̂`,
/// `p + x̂ + ŷ` at quarter turns.
pub fn unit_circle_from<T: geom_core::Decide>(p: Point3<T>) -> geom_brep::EdgeCurveSpec<T> {
    let centre = p + geom_core::Vec3::unit_x();
    let circle = geom::Circle::new(
        geom::Frame::of_motion(&geom_core::RigidMotion::half_turn_z().with_origin(centre)),
        geom_core::Size::one(),
    );
    let turn = circle.period().length();
    geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(geom::Curve3::Circle(circle)),
        T::zero(),
        turn,
    )
    .unwrap_or_else(|| unreachable!("a circle carrier states an arc"))
}

/// **A split plane through `origin` with normal direction `normal`**,
/// the length decided and divided out by [`geom_core::UnitVec3::new`]
/// at `tol`'s band.
///
/// # Panics
///
/// If `normal` has no decided length — a fixture with a degenerate
/// plane is a broken fixture, not a case under test.
pub fn split_plane<T: geom_core::Decide>(
    origin: Point3<T>,
    normal: Vec3<T>,
    tol: Tol,
) -> crate::SplitPlane<T> {
    let band = Band::linear(tol).expect("the fixture's tolerance forms a band");
    crate::SplitPlane {
        origin,
        normal: geom_core::UnitVec3::new(normal, geom_core::test_support::StandIn::Reading, band)
            .expect("the fixture's split normal has a length"),
    }
}

/// Whether [`prism_ops`] certifies its faces or declines face geometry.
///
/// **The declined arm is a subject, not a shortcut.** A prism grown
/// with `Declined` is the §9.4.2 sequence written through `mef`'s
/// [`FaceSurface::Inherit`] arm — exactly what `mef_chord` does — so
/// every face it mints, and the seed face it leaves alone, ends on the
/// ONE pending surface slot the opening `mvfs` minted. The
/// suites built on it are operator-count, atomicity, revert and
/// coplanar-merge rows, and they are not merely geometry-indifferent:
/// several READ that single shared key, and `merge_faces`' coincidence
/// rows are about six faces sitting on it. Handing them real planes
/// would change their subject, which is why this is a parameter rather
/// than a defect to be folded away.
///
/// The edge carriers do NOT vary with it: both arms mint the certified
/// chord line between the two endpoints, which is what `mev_line` and
/// `mef_chord` compute too.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FaceGeometry {
    /// Every `mef` supplies its face's outward-CCW Newell plane, and
    /// the seed face — which survives as the top cap — gets its own
    /// through `set_face_surface` at the end (the documented seed-face
    /// path). `n + 2` surface keys for an `n`-corner profile.
    Certified,
    /// Every `mef` inherits, and the seed face is left as `mvfs` made
    /// it: one pending surface key for the whole prism.
    Declined,
}

impl FaceGeometry {
    /// The [`FaceSurface`] this arm hands `mef` for a face whose
    /// outward-CCW corners are `corners`.
    fn of<T: geom_core::Decide>(self, corners: &[Point3<T>], tol: Tol) -> FaceSurface<T> {
        match self {
            // The plane is computed only on this arm: `Declined` is
            // for fixtures that decline geometry, and a profile whose
            // Newell plane does not certify is theirs to build.
            Self::Certified => FaceSurface::New {
                surface: plane(corners, tol),
                sense: geom_brep::FaceSense::ALONG,
            },
            Self::Declined => FaceSurface::Inherit,
        }
    }
}

/// The operator keys [`prism_ops`] mints, in construction order.
pub struct PrismOps {
    /// The `mvfs` that seeds the solid at the profile's first corner.
    pub seed: MvfsCreated,
    /// The bottom rim's chain, `n - 1` of them: corner 0 → 1, … ,
    /// `n - 2` → `n - 1`. The rim's closing chord belongs to
    /// [`PrismOps::bottom`], which mints it.
    pub chain: Vec<MevCreated>,
    /// One strut per profile corner, bottom rim → top rim, in profile
    /// order.
    pub struts: Vec<MevCreated>,
    /// The bottom cap.
    pub bottom: MefCreated,
    /// One side face per profile segment `i → i+1` (cyclic).
    pub sides: Vec<MefCreated>,
}

/// The `map` [`prism_ops`] takes for a prism in its own frame: the
/// coordinates themselves, lifted exactly into the caller's scalar
/// through `map`, the linear types' componentwise door.
pub fn identity_map<T: Real>(x: f64, y: f64, z: f64) -> Point3<T> {
    Point3::new(x, y, z).map(geom_core::test_support::fixture::<T>)
}

/// **The one Euler sequence every box and prism in this file is built
/// by**: a right prism over the simple polygon `profile` (x, y corners,
/// no repeats, reflex corners welcome) spanning `z`, into `body`, with
/// every corner placed through `map`.
///
/// **The winding rule is about `profile` and `map` together.** A
/// counterclockwise-from-+z profile under an orientation-PRESERVING map
/// and a clockwise one under an orientation-REVERSING map both build an
/// outward-facing prism; the two mixed combinations build an inside-out
/// one. Both supported combinations are in use — `review_m3_pr55`'s
/// reflected placements pass reversed profiles on purpose — so "the
/// profile must be counterclockwise", which this doc said until the
/// builders were unified, was never the rule the callers obeyed.
///
/// It is the §9.4.2-minimal sequence: every edge a certified chord-line
/// carrier, and every face's surface whatever `faces` says.
///
/// The three axes the callers differ on are all parameters here, and
/// that is the whole of the difference between them:
///
/// - **`map`** is where the tilted operands live. [`identity_map`]
///   gives the untransformed prism; anything else — a
///   scale, an affine, a shear — is the same body pushed through it.
///   The 2x box and the unit cube are one call apart.
/// - **`faces`** is [`FaceGeometry`]: real Newell planes, or face
///   geometry declined. Declining is a SUBJECT, not a shortcut; that
///   enum's doc is where the reason is written.
/// - **The description step is the CALLER's.** This stops before
///   [`describe_as_intersections`]: run it and every transverse edge
///   trades its conventional chord for the `Intersection` its two faces
///   determine; skip it and all `3n` stay
///   `Scaffold(ExtrudedPoint …)`/`Declared`, which is the state
///   [`assert_every_chord_named_by_the_fence`] is about. So the choice
///   belongs where a reader can see it, not inside a shared body — and
///   it is a line at each call site rather than a `bool` argument,
///   because the risk here is a reader not noticing that step.
///
/// A second call on the same `body` seeds a second solid, so the
/// caller also chooses whether the body is fresh.
///
/// **Only the corner count is checked, and the rest are not
/// preconditions at all** — which is worth stating, because the list
/// above reads like four and is one.
///
/// - The **winding rule is not enforced and must not be**: building an
///   inside-out prism on purpose is a fixture this tree needs.
///   `review_m2_pr7` mirrors a cube through [`mapped_cube`] precisely to
///   assert that tiers 1 and 2 CANNOT see the orientation and that
///   `mass_properties` can. A refusal here would delete that suite's
///   subject. (Measured: a fail-loud winding assertion in this function
///   reds four of its rows and one of `review_m3_pr55`'s.)
/// - **Simplicity and no-repeats are not checked either**: a
///   self-intersecting or repeating profile is undefined behaviour of
///   this builder, and a caller that wants either refused owes the
///   check itself.
///
/// Where the winding rule IS enforced is on the fixtures that claim to
/// be outward-facing, in `tests/cube_doors_agree.rs` — which asserts
/// each face's outward normal against the corners and so reads the
/// composite rule rather than the profile alone.
// pcurve-posture: Neither — grows a prism with `mvfs`/`mev`/`mef` and `set_face_surface`, every one
// of them already sorted above; it attaches no pcurve of its own
// tier1: survives — a test-support fixture builder: grows a prism through `mvfs`, `mev`, `mef` and
// `set_face_surface` and writes no arena itself — every mutation is one of those, each asserting
pub fn prism_ops<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    profile: &[(f64, f64)],
    z: (f64, f64),
    map: impl Fn(f64, f64, f64) -> Point3<T>,
    faces: FaceGeometry,
    tol: Tol,
) -> PrismOps {
    assert!(profile.len() >= 3, "a prism needs at least three corners");
    let n = profile.len();
    let bot: Vec<Point3<T>> = profile.iter().map(|&(x, y)| map(x, y, z.0)).collect();
    let top: Vec<Point3<T>> = profile.iter().map(|&(x, y)| map(x, y, z.1)).collect();

    let seed = body.mvfs(bot[0], geom_brep::FaceSense::ALONG).unwrap();
    // Bottom rim chain v0 → v1 → … → v_{n-1}.
    let mut chain = Vec::new();
    chain.push(
        body.mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            bot[1],
            line(bot[0], bot[1]),
            tol,
        )
        .unwrap(),
    );
    for i in 2..n {
        let at = chain[i - 2].he_minus;
        chain.push(
            body.mev(
                MevSite::Fan { he1: at, he2: at },
                bot[i],
                line(bot[i - 1], bot[i]),
                tol,
            )
            .unwrap(),
        );
    }
    let bottom_vertices: Vec<_> = core::iter::once(seed.vertex)
        .chain(chain.iter().map(|m| m.vertex))
        .collect();
    // Close the bottom face: outward −z ⇒ CCW from below = reversed
    // profile order.
    let he_last = body
        .find_half_edge(seed.face, bottom_vertices[n - 1], bottom_vertices[n - 2])
        .unwrap();
    let rev: Vec<Point3<T>> = core::iter::once(bot[0])
        .chain(bot[1..].iter().rev().copied())
        .collect();
    let bottom = body
        .mef(
            MefSite::Chords {
                he1: he_last,
                he2: chain[0].he_plus,
            },
            line(bot[n - 1], bot[0]),
            faces.of(&rev, tol),
            tol,
        )
        .unwrap();
    // Struts up from each bottom vertex. The chain edge from v_i has
    // he_plus starting at v_i for every i < n−1, `chain[0]` included;
    // the last vertex is reached instead by the closing edge the bottom
    // `mef` minted, whose he_plus starts at v_{n-1}.
    let mut struts = Vec::new();
    for i in 0..n {
        let at = if i < n - 1 {
            chain[i].he_plus
        } else {
            bottom.he_plus
        };
        struts.push(
            body.mev(
                MevSite::Fan { he1: at, he2: at },
                top[i],
                line(bot[i], top[i]),
                tol,
            )
            .unwrap(),
        );
    }
    // Side faces for segments 0..n−1; the last (n−1 → 0) closes against
    // the first side face's top edge. Outward-CCW corner orders
    // (interior-left rule).
    let mut sides = Vec::new();
    let mut first_side_he_plus = None;
    for i in 0..n {
        let j = (i + 1) % n;
        let he2 = if i < n - 1 {
            struts[j].he_minus
        } else {
            first_side_he_plus.unwrap()
        };
        let f = body
            .mef(
                MefSite::Chords {
                    he1: struts[i].he_minus,
                    he2,
                },
                line(top[i], top[j]),
                faces.of(&[bot[i], bot[j], top[j], top[i]], tol),
                tol,
            )
            .unwrap();
        if i == 0 {
            first_side_he_plus = Some(f.he_plus);
        }
        sides.push(f);
    }
    // The seed face survives as the top cap (outward +z ⇒ profile
    // order viewed from above). Under `Declined` it keeps the `mvfs`
    // pending slot every other face inherited, so the whole prism sits on
    // one surface key.
    if faces == FaceGeometry::Certified {
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: plane(&top, tol),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    }

    PrismOps {
        seed,
        chain,
        struts,
        bottom,
        sides,
    }
}

/// A geometric quad prism (profile in x–y, extruded +z): planar Newell
/// surfaces, certified chord-line carriers.
///
/// [`prism_ops`] at `f64` and `n = 4`,
/// into a fresh body, keeping none of the operator keys — which is the
/// whole of what the tests that build one need.
#[cfg(test)]
pub(crate) fn quad_prism(profile: &[(f64, f64); 4], height: f64, tol: Tol) -> Body<f64> {
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        profile,
        (0.0, height),
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    body
}

/// The unit square, counterclockwise viewed from +z — the profile the
/// cube doors spell, and the one at which [`prism_ops`] is the cube
/// sequence.
pub const UNIT_SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The geometric unit cube with its key bundle, at any `Decide` scalar:
/// [`prism_ops`] over [`UNIT_SQUARE`] at the identity map into a fresh
/// body, and **no** description step. So every chord is still at the
/// scaffolding door, named by both at-rest rules — the state this
/// fixture's suites measure, and the one thing that distinguishes it
/// from every other box builder in this file.
pub fn geometric_cube<T: geom_core::Decide + crate::props::AtRestPolicy>(tol: Tol) -> CubeOps<T> {
    unit_cube(FaceGeometry::Certified, tol)
}

/// [`geometric_cube`] with its face geometry **declined**
/// ([`FaceGeometry::Declined`], whose doc is where the reason that arm
/// exists is written): the same operators, the same chord carriers, the
/// same keys in the same order, and all six faces on the one `mvfs`
/// pending slot.
///
/// It is a separate door rather than a `bool` at the call site for the
/// same reason the description step is: a reader must be able to see
/// which body a suite took.
pub fn declined_cube<T: geom_core::Decide + crate::props::AtRestPolicy>(tol: Tol) -> CubeOps<T> {
    unit_cube(FaceGeometry::Declined, tol)
}

/// The shared body of [`geometric_cube`] and [`declined_cube`]: the
/// cube sequence at [`UNIT_SQUARE`], untransformed, bundled.
fn unit_cube<T: geom_core::Decide + crate::props::AtRestPolicy>(
    faces: FaceGeometry,
    tol: Tol,
) -> CubeOps<T> {
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        &UNIT_SQUARE,
        (0.0, 1.0),
        identity_map,
        faces,
        tol,
    );
    // The bundle's arrays are the N-general vectors at N = 4: the rim
    // chain then the struts, the bottom cap then the sides.
    let mevs: Vec<MevCreated> = ops.chain.into_iter().chain(ops.struts).collect();
    let mefs: Vec<MefCreated> = core::iter::once(ops.bottom).chain(ops.sides).collect();
    CubeOps {
        body,
        seed: ops.seed,
        // Infallible: `UNIT_SQUARE` fixes n = 4, so `prism_ops` returns
        // n − 1 = 3 chain plus n = 4 struts and 1 bottom plus n = 4
        // sides. The lengths are decided by a const above, not by any
        // runtime value, which is why these read as conversions rather
        // than as checks.
        mevs: mevs.try_into().expect("7 mevs at a four-corner profile"),
        mefs: mefs.try_into().expect("5 mefs at a four-corner profile"),
    }
}

/// **The straddle seat** — issue 973 part (b)'s configuration,
/// verbatim: a rectangular cap `[0.30, 0.60] x [0.20, 0.42]` (z 0 to
/// 0.5) under a shelf `[0, 0.9] x [0, 0.30]` (z 0.5 to 0.54), contact
/// plane `z = 0.5`, the cap straddling the shelf's `y = 0.30`
/// boundary edge so the two cap side edges cross it properly at
/// `(0.30, 0.30, 0.5)` and `(0.60, 0.30, 0.5)`.
///
/// `mate4a_ef_bound_rung` (the re-blessed (b) fence and its bare
/// byte-pin) and `mate9_crossing_rung` (the crossing rung's rows)
/// assert COMPLEMENTARY things about this same seat, and a copy in
/// either would let a drift silently decouple them. A row that wants a
/// third solid beside the seat grafts it onto this body. A row that
/// wants the post at another height, a solid grafted between the two,
/// or another scalar builds its own.
pub struct StraddleSeat {
    pub body: Body<f64>,
    /// The cap's top face (the resting pair's post side).
    pub post_top: crate::FaceKey,
    /// The cap's `x = 0.30` side face (the perpendicular-pair rows).
    pub post_side_x030: crate::FaceKey,
    /// The shelf's underside (the resting pair's shelf side).
    pub shelf_bottom: crate::FaceKey,
    /// The shelf's `y = 0.30` side face (the perpendicular-pair rows).
    pub shelf_side_y030: crate::FaceKey,
}

/// Builds [`StraddleSeat`] (post grafted first, shelf second — the
/// arena order the fence rows' pinned keys and witnesses assume).
pub fn straddle_seat(tol: Tol) -> StraddleSeat {
    let post: Prism<f64> = prism_z(
        &[(0.30, 0.20), (0.60, 0.20), (0.60, 0.42), (0.30, 0.42)],
        0.0,
        0.5,
        tol,
    );
    let shelf: Prism<f64> = prism_z(
        &[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)],
        0.5,
        0.54,
        tol,
    );
    // side_faces[i] spans profile segment i → i+1: the post's [3] is
    // (0.30, 0.42) → (0.30, 0.20), the plane x = 0.30; the shelf's
    // [2] is (0.9, 0.30) → (0, 0.30), the plane y = 0.30.
    let post_side_x030 = post.side_faces[3];
    let mut body = post.body;
    let keys = crate::graft_disjoint_all_keyed(&mut body, &shelf.body).expect("the straddle graft");
    StraddleSeat {
        post_top: post.top_face,
        post_side_x030,
        shelf_bottom: keys.face(shelf.bottom_face).expect("shelf bottom maps"),
        shelf_side_y030: keys.face(shelf.side_faces[2]).expect("shelf side maps"),
        body,
    }
}

/// A post (z 0 to 0.5) under the shelf `[0, 0.9] x [0, 0.30]` (z 0.5 to
/// 0.54), contact plane `z = 0.5`, as one body: [`overhang_seat`],
/// [`spike_overhang_seat`] and [`flush_seat`].
pub struct ShelfSeat {
    pub body: Body<f64>,
    /// The cap's top face (the resting pair's post side).
    pub post_top: crate::FaceKey,
    /// The post's side faces, one per cap segment `i → i+1` (cyclic).
    pub post_sides: Vec<crate::FaceKey>,
    /// The cap's vertices, one per corner.
    pub post_top_vertices: Vec<crate::VertexKey>,
    /// The shelf's underside (the resting pair's shelf side).
    pub shelf_bottom: crate::FaceKey,
    pub shelf_top: crate::FaceKey,
    /// The shelf's `y = 0.30` side face.
    pub shelf_side_y030: crate::FaceKey,
}

/// **The thin overhang seat**: the cap has positive-area overlap with
/// the shelf's underside on the left alone (the triangle H-A-B, about
/// 7.5e-3 m²), and lies past the shelf's edge elsewhere. Its boundary
/// meets the line `y = 0.30` only at vertices, crossing at H and B and
/// touching at T, so no two edges cross properly, and the shelf's edge
/// dives through the cap's interior over the cell `H..B`, both of whose
/// ends are in that edge's interior.
pub fn overhang_seat(tol: Tol) -> ShelfSeat {
    shelf_over(
        &[
            (0.20, 0.20), // A (below the line)
            (0.40, 0.30), // B (crossing vertex, on the shelf edge)
            (0.60, 0.42), // C1 (above)
            (0.70, 0.30), // T (tangent vertex, on the shelf edge)
            (0.80, 0.42), // C2 (above)
            (0.85, 0.50), // G2 (above, clears the spikes)
            (0.15, 0.50), // G (above)
            (0.25, 0.30), // H (crossing vertex, on the shelf edge)
        ],
        tol,
    )
}

/// **The fat overhang seat**: the cap is mostly under the shelf, with
/// one spike past the shelf's `y = 0.30` edge between two crossing
/// vertices in that edge's interior.
pub fn spike_overhang_seat(tol: Tol) -> ShelfSeat {
    shelf_over(
        &[
            (0.10, 0.10),
            (0.70, 0.10),
            (0.70, 0.20),
            (0.55, 0.30), // crossing vertex, on the shelf edge interior
            (0.45, 0.40), // spike top (overhangs)
            (0.35, 0.30), // crossing vertex, on the shelf edge interior
            (0.10, 0.20),
        ],
        tol,
    )
}

/// **The flush seat**: the cap is under the shelf with its `x = 0` end
/// flush with the shelf's, and inset in y.
pub fn flush_seat(tol: Tol) -> ShelfSeat {
    shelf_over(&[(0.0, 0.09), (0.12, 0.09), (0.12, 0.21), (0.0, 0.21)], tol)
}

/// The post on `cap` (z 0 to 0.5) with the shelf grafted second.
fn shelf_over(cap: &[(f64, f64)], tol: Tol) -> ShelfSeat {
    let post: Prism<f64> = prism_z(cap, 0.0, 0.5, tol);
    let shelf: Prism<f64> = prism_z(
        &[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)],
        0.5,
        0.54,
        tol,
    );
    let mut body = post.body;
    let keys = crate::graft_disjoint_all_keyed(&mut body, &shelf.body).expect("the shelf graft");
    ShelfSeat {
        post_top: post.top_face,
        post_sides: post.side_faces,
        post_top_vertices: post.top,
        shelf_bottom: keys.face(shelf.bottom_face).expect("shelf bottom maps"),
        shelf_top: keys.face(shelf.top_face).expect("shelf top maps"),
        // Segment [2] is (0.9, 0.30) → (0, 0.30), the plane y = 0.30.
        shelf_side_y030: keys.face(shelf.side_faces[2]).expect("shelf side maps"),
        body,
    }
}

/// Key bundle for a [`prism`] fixture.
pub struct Prism<T: Real> {
    pub body: Body<T>,
    /// Bottom-rim vertices, one per profile corner (same order).
    pub bottom: Vec<crate::VertexKey>,
    /// Top-rim vertices, one per profile corner (same order).
    pub top: Vec<crate::VertexKey>,
    pub bottom_face: crate::FaceKey,
    /// One side face per profile segment `i → i+1` (cyclic).
    pub side_faces: Vec<crate::FaceKey>,
    pub top_face: crate::FaceKey,
}

/// Builds a right prism over a simple polygon `profile` (x, y corners,
/// **counterclockwise viewed from +z**, no repeats, reflex corners
/// welcome), extruded from z = 0 to z = `height`: [`prism_ops`]
/// untransformed, then described. Every face gets its outward-CCW
/// Newell plane, every edge a certified chord line.
pub fn prism<T: geom_core::Decide + crate::props::AtRestPolicy>(
    profile: &[(f64, f64)],
    height: f64,
    tol: Tol,
) -> Prism<T> {
    prism_z(profile, 0.0, height, tol)
}

/// [`prism`] with an explicit z-range `[z0, z1]` (M3 PR 4: bricks at
/// arbitrary heights for the boolean fixtures).
pub fn prism_z<T: geom_core::Decide + crate::props::AtRestPolicy>(
    profile: &[(f64, f64)],
    z0: f64,
    z1: f64,
    tol: Tol,
) -> Prism<T> {
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        profile,
        (z0, z1),
        identity_map,
        FaceGeometry::Certified,
        tol,
    );
    // Construction-final description step (D6): prisms are the M3
    // boolean/split operand factories — tier-3-grade by construction.
    describe_as_intersections(&mut body, tol);

    Prism {
        bottom: core::iter::once(ops.seed.vertex)
            .chain(ops.chain.iter().map(|m| m.vertex))
            .collect(),
        top: ops.struts.iter().map(|m| m.vertex).collect(),
        bottom_face: ops.bottom.face,
        side_faces: ops.sides.iter().map(|f| f.face).collect(),
        top_face: ops.seed.face,
        body,
    }
}

/// The wall that a line `r` from the z axis sweeps in one climb of an
/// eighth, over the heights 0 to 3/16, by the door that certifies one: small
/// enough that its coordinates round well under the finest tolerance.
#[cfg(test)]
pub(crate) fn screw_wall(r: f64, tol: Tol) -> crate::geometry::SurfaceSlot<f64> {
    use geom::surfaces::screw_fit;
    let stated = geom::SweptByScrew {
        screw: geom::Screw {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            climb: 0.125,
        },
        curve: geom::Curve3::line(Point3::new(r, 0.0, 0.0), geom_core::UnitVec3::exact_z()),
        span: (0.0, 0.0625),
        rise: 0.125,
    };
    let flat = screw_fit::fit_section(&stated, tol).unwrap();
    let spans = screw_fit::turn_spans(&stated.screw, stated.rise, flat.reach(), tol).unwrap();
    let spec = screw_fit::wall(&stated, &flat, spans).unwrap();
    crate::geometry::SurfaceSlot::certify_screw(spec, geom_brep::ScrewLane::certified(), tol)
        .unwrap()
}

/// The axis-aligned box `[x.0, x.1] x [y.0, y.1] x [z.0, z.1]` — the
/// rectangular case of [`prism_z`], body only; a caller that needs the
/// keys calls `prism_z` and keeps its [`Prism`].
///
/// **Two of the box-or-cube doors here build a different body**, and
/// both stop before [`describe_as_intersections`] so as to keep the
/// conventional chords their rows assert on: [`geometric_cube`], and
/// [`declined_cube`], which declines its face geometry on top of that.
/// Every other one — `brick`, [`prism`], [`prism_z`], [`mapped_cube`],
/// [`cube_into`] — is [`prism_ops`] and then that step, so they agree
/// arena for arena wherever their domains meet, an axis-aligned box,
/// and they differ only in what they vary: an extent on one side, a
/// point map on the other with tilts included. Every one of them is
/// generic in the `Decide` scalar.
///
/// **Both halves of that are pinned by `tests/cube_doors_agree.rs`**,
/// which is where to look before trusting either. A shared core is what
/// makes the agreement half cheap and the OTHER half load-bearing:
/// doors that are one function agree by construction, so what is worth
/// pinning is that the one function still builds the prism its inputs
/// name, and that one door still stops short of the description step.
/// That file's independent row is the first claim and its negative row
/// the second.
pub fn brick<T: geom_core::Decide + crate::props::AtRestPolicy>(
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
    tol: Tol,
) -> Body<T> {
    prism_z::<T>(
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        z.0,
        z.1,
        tol,
    )
    .body
}

/// An empty body whose first sixteen face, loop, vertex, shell and
/// solid slots were each taken and freed three times, so the keys it
/// mints carry a version a body built without as many kills does not
/// reach: a refusal naming one of its faces names a face of this body
/// and of no such partner, and a row can read which operand a key
/// belongs to rather than find it in both. A row relying on it checks
/// the two bodies' face keys are disjoint, or that the key resolves in
/// one body only. Fresh-key one side of a pair, never both: two bodies
/// keyed this way collide again.
pub fn fresh_keyed_body<T: geom_core::Decide>() -> Body<T> {
    let mut body = Body::<T>::new();
    let origin = identity_map::<T>(0.0, 0.0, 0.0);
    for _ in 0..3 {
        let seeds: Vec<_> = (0..16)
            .map(|_| {
                body.mvfs(origin, geom_brep::FaceSense::ALONG)
                    .unwrap()
                    .solid
            })
            .collect();
        for solid in seeds {
            body.kvfs(solid).unwrap();
        }
    }
    body
}

/// [`brick`] built in a [`fresh_keyed_body`].
pub fn brick_with_fresh_keys<T: geom_core::Decide + crate::props::AtRestPolicy>(
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
    tol: Tol,
) -> Body<T> {
    let mut body = fresh_keyed_body::<T>();
    prism_ops(
        &mut body,
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        z,
        identity_map,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// **What an edge computes, by value channel** — for the dual-against-
/// `f64` rows, which compare a dual body with the same construction at
/// `f64`. A dual edge carries no certificate (DL3), and its interval is
/// the vertices' own, so a row comparing those compares input; these are
/// what the edge computes at its own scalar: the carrier (an
/// `Intersection` carrier is derived from its faces' surfaces), the
/// carrier evaluated at the middle of the edge's interval, and the
/// turn check 2 minted at both scalars with the extent it decided (`None`
/// on a carrier with no period). One line per certified edge, the scalar
/// read through `value`; `f64`'s `Debug` round-trips, so equal lines
/// are equal bits.
pub fn computed_edge_channels<T: geom_core::Decide>(
    body: &Body<T>,
    value: impl Fn(T) -> f64 + Copy,
) -> Vec<String> {
    body.curves()
        .filter_map(|(_, c)| c.certified())
        .map(|edge| {
            let (t0, t1) = edge.params();
            let mid = edge.carrier().eval((t0 + t1) * T::from_f64(0.5));
            let turn = edge
                .turn()
                .map(|t| (t.turn(), value(t.extent().get()).to_bits()));
            format!(
                "{:?} | {:?} | {:?}",
                edge.carrier().fixture_at(geom_core::lift::Stated(value)),
                [value(mid.x), value(mid.y), value(mid.z)].map(f64::to_bits),
                turn
            )
        })
        .collect()
}

/// **Construction step** for hand-built planar fixtures (M3 PR 6a,
/// D6): describes every definitely-transverse edge as the
/// `Intersection` of its two adjacent faces' surfaces, witness at the
/// edge midpoint, carrier the straight chord — through the certified
/// `set_edge_curve` path. Called as the LAST construction step of a
/// fixture builder (both surfaces are known — certified-by-
/// construction), never applied to an op result: split and boolean
/// results carry honest descriptions natively (the retired
/// `upgrade_edges_to_intersections` review posture). Smooth edges
/// (coplanar neighbors — collinear profile runs) keep their
/// conventional chord, mirroring the pipeline's D2 split.
// pcurve-posture: Completes — `set_edge_curve` per transverse edge, on that entry's terms
// tier1: survives — a test-support fixture builder: rewrites each transverse edge's description
// through `set_edge_curve` (asserting)
pub fn describe_as_intersections<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    tol: Tol,
) {
    let edges = body.edges().map(|(k, _)| k).collect();
    describe_these_as_intersections(body, edges, tol);
}

/// [`describe_as_intersections`] of `edges` alone.
pub(crate) fn describe_these_as_intersections<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    edges: Vec<EdgeKey>,
    tol: Tol,
) {
    let band = Band::linear(tol).unwrap();
    for edge_key in edges {
        let (s1, s2) = crate::readback::edge_sides(body, edge_key)
            .unwrap()
            .surfaces();
        let (start, end) = crate::query::edge_ends(body, edge_key);
        let p0 = *body
            .get_point(body.get_vertex(start).unwrap().point)
            .unwrap();
        let p1 = *body.get_point(body.get_vertex(end).unwrap().point).unwrap();
        let witness = p0.lerp(p1, T::from_f64(0.5));
        let (surf1, surf2) = (
            body.get_surface(s1).unwrap().clone(),
            body.get_surface(s2).unwrap().clone(),
        );
        let chord = geom_brep::ExtentBall::point(p0).lever_from(p1);
        match geom_brep::classify_dihedral(
            &surf1,
            &surf2,
            witness,
            geom_brep::ReachBounds::exact(chord),
            band,
        )
        .unwrap()
        {
            geom_brep::Dihedral::Tangent(_) => continue,
            geom_brep::Dihedral::Corner(_) => {}
        }
        let mut spec = EdgeCurveSpec::line_between(p0, p1);
        spec.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(witness),
        };
        body.set_edge_curve(edge_key, spec, tol).unwrap();
    }
}

/// **Every chord stated as its pair.** A copy of `body` with each edge
/// restated as the pair its two faces' surfaces under-determine (a
/// straight `OnPair`, derived), and the report tier 3 owes it when
/// every chord reads a corner: `TransverseNotIntrinsic` once per edge,
/// in arena order, and nothing else. The classification an
/// Euler-op-built body's chords hide while they are still scaffolds.
pub fn every_chord_stated_as_its_pair<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    tol: Tol,
) -> (Body<T>, Vec<crate::ValidationError>) {
    let mut body = body.clone();
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for edge_key in &edges {
        let (s1, s2) = crate::readback::edge_sides(&body, *edge_key)
            .unwrap()
            .surfaces();
        let (start, end) = crate::query::edge_ends(&body, *edge_key);
        let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let mut spec = EdgeCurveSpec::line_between(point(start), point(end));
        spec.description = EdgeDescriptionSpec::OnPair {
            pair: SurfacePair::new(s1, s2),
            declared: None,
        };
        body.set_edge_curve(*edge_key, spec, tol).unwrap();
    }
    let want = edges
        .into_iter()
        .map(|edge| crate::ValidationError::TransverseNotIntrinsic { edge })
        .collect();
    (body, want)
}

/// A cube built like [`geometric_cube`] but through an arbitrary point
/// transform — and **with** the description step, so its edges carry
/// `Intersection`/`Derived` where `geometric_cube`'s carry
/// `Scaffold(ExtrudedPoint …)`/`Declared`.
pub fn mapped_cube<T: geom_core::Decide + crate::props::AtRestPolicy>(
    map: impl Fn(f64, f64, f64) -> Point3<T>,
    tol: Tol,
) -> Body<T> {
    let mut body = Body::<T>::new();
    cube_into(&mut body, map, tol);
    body
}

/// **A brick `size[0] × size[1] × size[2]` turned off the axes**: about
/// `(37, −21, 13)` by 0.7 rad, its corner moved to `at`, so every
/// coordinate rounds and no face lies along an axis.
pub fn turned_brick<T: geom_core::Decide + crate::props::AtRestPolicy>(
    size: [f64; 3],
    at: [f64; 3],
    tol: Tol,
) -> Body<T> {
    let (x, y, z) = {
        let n = (37.0_f64.powi(2) + 21.0_f64.powi(2) + 13.0_f64.powi(2)).sqrt();
        (37.0 / n, -21.0 / n, 13.0 / n)
    };
    let (s, c) = geom_core::Real::sin_cos(0.7_f64);
    let k = 1.0 - c;
    let r = [
        [c + x.powi(2) * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y.powi(2) * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z.powi(2) * k],
    ];
    mapped_cube::<T>(
        move |a, b, c| {
            let p = [a * size[0], b * size[1], c * size[2]];
            let at = |i: usize| r[i][0] * p[0] + r[i][1] * p[1] + r[i][2] * p[2] + at[i];
            let f = geom_core::test_support::fixture::<T>;
            Point3::new(f(at(0)), f(at(1)), f(at(2)))
        },
        tol,
    )
}

/// **A wedge cornered on a block's top**: the block `[−1, 3] × [−2, 2.5]
/// × [0, 1]`, and a parallelepiped cornered at `(0.5, 0.2, 1)` by an
/// `opening_deg` wedge angle, its face in the block's top plane tilted
/// about the wedge's `x` edge by `tilt` (m/m). It stands `height` tall,
/// sunk `depth` into the block. Returns `(block, wedge)`.
pub fn wedge_on_a_block_top(
    opening_deg: f64,
    tilt: f64,
    height: f64,
    depth: f64,
    tol: Tol,
) -> (Body<f64>, Body<f64>) {
    let phi = opening_deg.to_radians();
    let (ea, eb) = (
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(
            geom_core::Real::cos(phi),
            geom_core::Real::sin(phi),
            tilt * geom_core::Real::sin(phi),
        ),
    );
    let p = Point3::new(0.5, 0.2, 1.0);
    (
        brick((-1.0, 3.0), (-2.0, 2.5), (0.0, 1.0), tol),
        mapped_cube(
            move |u, v, w| p + ea * u + eb * v + Vec3::new(0.0, 0.0, height * w - depth),
            tol,
        ),
    )
}

/// **A tool cornered on a block's corner, its face near the block's top**
/// (SECTOR's `a-vertex-pair-near-coincidence-refuses-where-its-long-edges-decide`):
/// the block `[0, 20]² × [−20, 0]`, and a parallelepiped cornered at the
/// origin with edges `a = (10, 1, ·)`, `b = (−1e-3, −2e-4, ·)` and
/// `c = (1e-4, 1e-4, −1e-3)`, its `w = 0` face (spanned by `a` and `b`)
/// on the plane `z = θ·(x cos ψ + y sin ψ)`. The short edges make the
/// vertex pair's arm 1 mm; `ψ = 0` is the generic pose, and
/// [`HINGED_ALONG_B`] puts the two faces' crossing line along `b`.
/// Returns `(block, tool)`.
pub fn tool_on_a_block_corner(theta: f64, psi: f64, tol: Tol) -> (Body<f64>, Body<f64>) {
    let rise = |x: f64, y: f64| {
        Vec3::new(
            x,
            y,
            theta * (x * geom_core::Real::cos(psi) + y * geom_core::Real::sin(psi)),
        )
    };
    let (a, b, c) = (
        rise(10.0, 1.0),
        rise(-1e-3, -2e-4),
        Vec3::new(1e-4, 1e-4, -1e-3),
    );
    (
        brick((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol),
        mapped_cube(
            move |u, v, w| Point3::new(0.0, 0.0, 0.0) + a * u + b * v + c * w,
            tol,
        ),
    )
}

/// The `ψ` of [`tool_on_a_block_corner`] whose tilt leaves the short edge
/// `b` in the block's top plane: the two faces cross along it.
pub const HINGED_ALONG_B: f64 = -1.373_400_766_945_016;

/// The one planar face of `body` whose outward normal leans along
/// `facing` in `z` (`+1` up, `−1` down).
///
/// # Panics
///
/// Unless exactly one face does.
pub fn face_facing(body: &Body<f64>, facing: f64) -> crate::entity::FaceKey {
    let hits: Vec<_> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(crate::face_normal::face_carrier_desc(body, k),
                Some(geom_brep::CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) if normal.z * facing > 0.99)
        })
        .collect();
    assert_eq!(hits.len(), 1, "one face faces {facing}");
    hits[0]
}

/// [`mapped_cube`] into an EXISTING body (a second `mvfs` seeds a
/// second solid — the hand-built self-intersection control's door).
// pcurve-posture: Neither — `prism_ops` at the unit square then `describe_as_intersections`
// tier1: survives — a test-support fixture builder: calls `prism_ops` at the unit square, then
// `describe_as_intersections`
pub fn cube_into<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    map: impl Fn(f64, f64, f64) -> Point3<T>,
    tol: Tol,
) {
    prism_ops(
        body,
        &UNIT_SQUARE,
        (0.0, 1.0),
        map,
        FaceGeometry::Certified,
        tol,
    );
    // Construction-final description step (D6) — the whole of what
    // this door does that [`geometric_cube`] does not.
    describe_as_intersections(body, tol);
}

// ---------------------------------------------------------------------
// The §9.3 surgery: a ring face planted in a face, and a hole drilled
// through a body
// ---------------------------------------------------------------------

/// The operator keys [`plant_ring_face`] mints, in construction order.
pub struct RingFaceOps {
    /// The strut from `at`'s start vertex to the rim's first corner.
    /// [`RingFaceOps::kill`] kills its edge; its vertex survives as
    /// that corner.
    pub strut: MevCreated,
    /// The `kemr` that strands the rim's first corner as an empty ring
    /// of the host face.
    pub kill: KemrResult,
    /// The rim chain grown inside the ring, one per corner after the
    /// first: corner 0 → 1, … , `n - 2` → `n - 1`.
    pub rim: Vec<MevCreated>,
    /// The `mef` that closes the rim. Its face is the new face covering
    /// the ring, and the host keeps the ring as the rim's other side.
    pub membrane: MefCreated,
}

/// **Mäntylä §9.3 steps (f)–(i)**: plants the polygon `rim` as a ring
/// of the face whose loop holds `at`, and covers it with a new face.
///
/// A strut from `at`'s start vertex to `rim[0]`, killed by `kemr` so
/// that corner is left as an empty ring of the host; the rest of the
/// rim grown inside that ring; one `mef` closing it. The host face
/// then carries the rim as a ring, and the membrane — the `mef`'s new
/// face — covers it with the same corners the other way round.
///
/// **Face geometry is inherited, not chosen**: `mev_line` and
/// `mef_chord` mint certified chords and put the membrane on the host
/// face's surface key, which is the state [`drill_hole`]'s walls and
/// the ring-face suites start from. A caller wanting a plane per face
/// runs [`plane_every_face`] afterwards.
///
/// `rim` has at least three corners, in the membrane's outward-CCW
/// order, and lies in the host face; nothing checks the order or the
/// placement.
// pcurve-posture: Neither — `mev_line`, `kemr` and `mef_chord`, every one of them already sorted
// above
// tier1: survives — a test-support fixture builder: plants a ring face through `mev_line`, `kemr`
// and `mef_chord` and writes no arena itself — every mutation is one of those, each asserting
pub fn plant_ring_face<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    at: HalfEdgeKey,
    rim: &[Point3<T>],
    tol: Tol,
) -> RingFaceOps {
    assert!(rim.len() >= 3, "a ring face needs at least three corners");
    let strut = body
        .mev_line(MevSite::Fan { he1: at, he2: at }, rim[0], tol)
        .unwrap();
    let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let mut chain = vec![
        body.mev_line(MevSite::Lone { r#loop: kill.ring }, rim[1], tol)
            .unwrap(),
    ];
    for &corner in &rim[2..] {
        let prev = chain.last().unwrap().he_minus;
        chain.push(
            body.mev_line(
                MevSite::Fan {
                    he1: prev,
                    he2: prev,
                },
                corner,
                tol,
            )
            .unwrap(),
        );
    }
    let membrane = body
        .mef_chord(
            MefSite::Chords {
                he1: chain[0].he_plus,
                he2: chain.last().unwrap().he_minus,
            },
            tol,
        )
        .unwrap();
    RingFaceOps {
        strut,
        kill,
        rim: chain,
        membrane,
    }
}

/// **A disc planted in a plane face**: the circle of `radius` about
/// `center`, axis `+z`, closed at its one vertex `center + radius·x̂`,
/// planted as a ring of the face whose loop holds `at` and covered by a
/// new face on a new key holding a copy of that face's surface, with
/// its sense. The circle is one closed edge between the host and the
/// disc: its two ends are one vertex.
///
/// A strut from `at`'s start vertex to the circle's vertex, killed by
/// `kemr` so the vertex is left as an empty ring of the host, then one
/// `mef` at that lone vertex along the circle. The host face is
/// horizontal and holds the circle; nothing checks either.
// pcurve-posture: Neither — `mev_line`, `kemr` and `mef`, every one of them already sorted above
// tier1: survives — a test-support fixture builder: plants a disc face through `mev_line`, `kemr`
// and `mef` and writes no arena itself — every mutation is one of those, each asserting
pub fn plant_disc_face<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    at: HalfEdgeKey,
    center: Point3<T>,
    radius: T,
    tol: Tol,
) -> MefCreated {
    let x = Vec3::new(T::one(), T::zero(), T::zero());
    let host = body
        .get_face(
            body.get_loop(body.get_half_edge(at).unwrap().parent_loop)
                .unwrap()
                .face,
        )
        .unwrap()
        .clone();
    let strut = body
        .mev_line(MevSite::Fan { he1: at, he2: at }, center + x * radius, tol)
        .unwrap();
    let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let carrier = Curve3::circle(
        center,
        Vec3::new(T::zero(), T::zero(), T::one()),
        geom_core::Size::fixture(radius),
        x,
    );
    let spec =
        EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), T::zero(), T::tau())
            .unwrap();
    let surface = body.get_surface(host.surface).unwrap().clone();
    body.mef(
        MefSite::Lone { r#loop: kill.ring },
        spec,
        FaceSurface::New {
            surface,
            sense: host.sense,
        },
        tol,
    )
    .unwrap()
}

/// The operator keys [`drill_hole`] mints, in construction order.
pub struct HoleOps {
    /// Steps (f)–(i): the rim planted in the entry face and its
    /// membrane. The membrane face is dead once [`HoleOps::plug`] has
    /// run; its loop survives as the exit face's ring.
    pub ring: RingFaceOps,
    /// One vertical per rim corner, dropped inside the membrane from
    /// that corner to the matching exit point.
    pub drops: Vec<MevCreated>,
    /// The tube walls, one per rim edge: wall `i` joins drop `i` to
    /// drop `i + 1`, and the last closes onto the first.
    pub walls: Vec<MefCreated>,
    /// The `kfmrh` that kills the membrane into the exit face — the
    /// connected sum that raises the genus by one.
    pub plug: KfmrhResult,
}

/// **Mäntylä §9.3 steps (f)–(l)**: drills a polygonal through-hole
/// from the face whose loop holds `at` to the face `exit`.
///
/// [`plant_ring_face`] over `rim` in the entry face; then one vertical
/// per corner from `rim[i]` to `drops[i]` inside the membrane, the
/// tube walls cut out of the membrane between consecutive verticals,
/// and `kfmrh(exit, membrane)`, which leaves the membrane's loop — by
/// then the polygon `drops` — as a ring of `exit`. The genus rises by
/// one; the shell and solid counts do not change.
///
/// Every face the hole adds inherits the entry face's surface key, as
/// at [`plant_ring_face`]. `drops` has one point per rim corner and
/// lies in `exit`; nothing checks the placement.
// pcurve-posture: Neither — `plant_ring_face`, then `mev_line`, `mef_chord` and `kfmrh`, every one
// of them already sorted above
// tier1: survives — a test-support fixture builder: calls `plant_ring_face`, then `mev_line`,
// `mef_chord` and `kfmrh` (asserting)
pub fn drill_hole<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    at: HalfEdgeKey,
    exit: FaceKey,
    rim: &[Point3<T>],
    drops: &[Point3<T>],
    tol: Tol,
) -> HoleOps {
    assert_eq!(rim.len(), drops.len(), "one drop per rim corner");
    let ring = plant_ring_face(body, at, rim, tol);
    // Corner `i`'s vertical hangs off the half-edge that starts there
    // inside the membrane: `rim[i].he_plus` moved to the membrane as
    // the `mef`'s `he1` side, and the LAST corner is where the
    // membrane's own `he_minus` starts.
    let mut verticals: Vec<MevCreated> = Vec::with_capacity(drops.len());
    for (i, &drop) in drops.iter().enumerate() {
        let anchor = ring
            .rim
            .get(i)
            .map_or(ring.membrane.he_minus, |m| m.he_plus);
        verticals.push(
            body.mev_line(
                MevSite::Fan {
                    he1: anchor,
                    he2: anchor,
                },
                drop,
                tol,
            )
            .unwrap(),
        );
    }
    let mut walls: Vec<MefCreated> = Vec::with_capacity(drops.len());
    for pair in verticals.windows(2) {
        walls.push(
            body.mef_chord(
                MefSite::Chords {
                    he1: pair[0].he_minus,
                    he2: pair[1].he_minus,
                },
                tol,
            )
            .unwrap(),
        );
    }
    // The last wall closes onto the first wall's far edge, which is
    // still in the membrane's loop.
    let first_far = body
        .find_half_edge(ring.membrane.face, verticals[0].vertex, verticals[1].vertex)
        .unwrap();
    walls.push(
        body.mef_chord(
            MefSite::Chords {
                he1: verticals.last().unwrap().he_minus,
                he2: first_far,
            },
            tol,
        )
        .unwrap(),
    );
    let plug = body.kfmrh(exit, ring.membrane.face).unwrap();
    HoleOps {
        ring,
        drops: verticals,
        walls,
        plug,
    }
}

/// Gives every face of `body` the Newell plane of its outer loop,
/// taken in the loop's stored order — so the plane's normal is the
/// face's OUTWARD normal wherever that loop winds CCW about it, which
/// is what `sense: true` claims. Each face gets a fresh surface key.
///
/// For a body whose faces sit on inherited keys — [`declined_cube`],
/// and whatever [`plant_ring_face`] and [`drill_hole`] add — this is
/// the step that makes every face planar in its own right.
///
/// # Panics
///
/// If a face's outer loop is not a cycle, or its corners do not
/// certify a plane at `tol`.
// pcurve-posture: Neither — `set_face_surface` per face, on that entry's terms
// tier1: survives — a test-support fixture builder: places each face's plane through
// `set_face_surface`, which declares the tier-1 postcondition itself
pub fn plane_every_face<T: geom_core::Decide>(body: &mut Body<T>, tol: Tol) {
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    for face in faces {
        let outer = body.get_face(face).unwrap().outer;
        let first = match body.get_loop(outer).unwrap().boundary {
            LoopBoundary::Cycle { first } => Some(first),
            LoopBoundary::Empty { .. } => None,
        }
        .expect("every outer loop is a cycle: an empty one has no polygon to plane");
        let corners: Vec<Point3<T>> = body
            .loop_cycle(first)
            .unwrap()
            .iter()
            .map(|&he| {
                let v = body.get_half_edge(he).unwrap().start;
                *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
            })
            .collect();
        body.set_face_surface(
            face,
            FaceSurface::New {
                surface: plane(&corners, tol),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    }
}

/// **The `w` × 2 × 2 block with square through-holes**: the box over
/// `[0, w] × [0, 2] × [0, 2]` and, for each `cx` in `hole_centres`, a
/// unit-square hole centred on `(cx, 1)` drilled top → bottom; then
/// every face planed ([`plane_every_face`]). The genus is the number of
/// holes.
///
/// [`prism_ops`] with face geometry declined, then one [`drill_hole`]
/// per centre, each entering the top face (through the first side's
/// top edge, which lies in the top face's loop) and leaving through
/// the bottom cap. **No description step**: a caller whose rows need
/// one runs [`describe_as_intersections`].
///
/// The holes must lie inside the top face and clear of one another;
/// nothing checks either.
pub fn holed_block<T: geom_core::Decide + crate::props::AtRestPolicy>(
    w: f64,
    hole_centres: &[f64],
    tol: Tol,
) -> Body<T> {
    let pt = identity_map::<T>;
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        &[(0.0, 0.0), (w, 0.0), (w, 2.0), (0.0, 2.0)],
        (0.0, 2.0),
        pt,
        FaceGeometry::Declined,
        tol,
    );
    let entry = ops.sides[0].he_plus;
    for &cx in hole_centres {
        let (x0, x1, y0, y1) = (cx - 0.5, cx + 0.5, 0.5, 1.5);
        drill_hole(
            &mut body,
            entry,
            ops.bottom.face,
            &[
                pt(x0, y0, 2.0),
                pt(x1, y0, 2.0),
                pt(x1, y1, 2.0),
                pt(x0, y1, 2.0),
            ],
            &[
                pt(x0, y0, 0.0),
                pt(x1, y0, 0.0),
                pt(x1, y1, 0.0),
                pt(x0, y1, 0.0),
            ],
            tol,
        );
    }
    plane_every_face(&mut body, tol);
    body
}

// ---------------------------------------------------------------------
// The cylinder-wall sheet
// ---------------------------------------------------------------------

/// One cylinder description: the frame a [`cyl_wall_sheet`] is
/// authored in.
///
/// **The fields are `f64` at every scalar.** A sheet's corners, rim
/// centres and carrier axes are authored at `f64` and lifted
/// componentwise with `T::from_f64`, the same idiom [`prism_z`]'s point
/// map uses — so the `Interval` lane's points are the `f64` lane's own
/// roundings, enclosed exactly, rather than a second rounding taken in
/// interval arithmetic.
#[derive(Clone, Copy, Debug)]
pub struct CylFrame {
    /// A point on the axis; `v = 0` of the chart.
    pub origin: Point3<f64>,
    /// The axis direction, unit; `v` runs along it.
    pub axis: Vec3<f64>,
    /// The cylinder's radius.
    pub radius: f64,
    /// The seam direction, unit and perpendicular to the axis;
    /// `u = 0` of the chart.
    pub u_ref: Vec3<f64>,
}

impl CylFrame {
    /// The canonical frame: axis +z through the origin, seam at +x.
    pub fn canonical(radius: f64) -> Self {
        Self {
            origin: Point3::origin(),
            axis: Vec3::unit_z(),
            radius,
            u_ref: Vec3::unit_x(),
        }
    }

    /// The canonical frame with its axis TILTED by `theta` about +y
    /// through the same origin, the seam co-rotated so it stays a unit
    /// vector perpendicular to the axis.
    ///
    /// A NEARBY locus, not the same one, and how near depends on where
    /// on the chart you look — which is the whole subject of the rows
    /// that use this frame, so they compute it themselves rather than
    /// reading a bound from here.
    pub fn tilted(radius: f64, theta: f64) -> Self {
        Self {
            origin: Point3::origin(),
            axis: Vec3::new(
                geom_core::Real::sin(theta),
                0.0,
                geom_core::Real::cos(theta),
            ),
            radius,
            u_ref: Vec3::new(
                geom_core::Real::cos(theta),
                0.0,
                -geom_core::Real::sin(theta),
            ),
        }
    }

    /// The unit cylinder about +z described FROM THE OTHER END: the
    /// origin a quarter up the axis, the axis reversed, and the seam
    /// rotated to azimuth `seam`.
    ///
    /// Not one field in common with `CylFrame::canonical(1.0)` and the
    /// SAME locus — every field a real seat's two instances disagree
    /// on, none of it moving the cylinder. A chart window `[u0, u1]` of
    /// the canonical frame is `[seam - u1, seam - u0]` here, and a
    /// height window `[v0, v1]` is `[0.25 - v1, 0.25 - v0]`; the suites
    /// using this frame write that arithmetic at their call sites,
    /// where the reader can check it against the world region the row
    /// names.
    pub fn opposed(seam: f64) -> Self {
        Self {
            origin: Point3::new(0.0, 0.0, 0.25),
            axis: -Vec3::unit_z(),
            radius: 1.0,
            u_ref: Vec3::new(geom_core::Real::cos(seam), geom_core::Real::sin(seam), 0.0),
        }
    }

    /// The radial unit vector at azimuth `u`.
    ///
    /// Read from the frame's own fields — a combination of two
    /// orthogonal unit vectors — rather than by projecting a chart
    /// point back onto the plane through the axis, which subtracts the
    /// point's axial component and carries that subtraction's rounding
    /// into a direction the chart already names exactly.
    pub fn radial(&self, u: f64) -> Vec3<f64> {
        geom::Frame::new(self.origin, self.axis, self.u_ref)
            .radial(u)
            .get()
    }

    /// The chart map `S(u, v) = origin + radial(u)·radius + axis·v`.
    pub fn at<T: Real>(&self, u: f64, v: f64) -> Point3<T> {
        (self.origin + self.radial(u) * self.radius + self.axis * v)
            .map(geom_core::test_support::fixture::<T>)
    }

    /// The axis point at height `v` — the centre of the rim there.
    fn centre(&self, v: f64) -> Point3<f64> {
        self.origin + self.axis * v
    }

    /// This frame's cylinder.
    pub fn surface<T: Real>(&self, tol: Tol) -> Surface<T> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                self.origin.map(geom_core::test_support::fixture::<T>),
                self.axis.map(geom_core::test_support::fixture::<T>),
                self.u_ref.map(geom_core::test_support::fixture::<T>),
            ),
            radius: geom::Radius::fixture_at(self.radius, tol),
        }
    }
}

/// Where a sheet's cylinder surface key lives.
///
/// Not a style choice: the seed face's surface slot is READ, and the
/// two readings want opposite things. A sheet built [`CylKey::OnSeed`]
/// presents TWO faces on the cylinder — the seed and the wall — and a
/// sheet built [`CylKey::Bare`] presents one, leaving the seed face
/// pending since `mvfs`. `crate::census`'s
/// conformal arm pairs coincident cylinder faces and wants the second;
/// the split rows walk the seed face's own chart and want the first.
#[derive(Clone, Copy, Debug)]
pub enum CylKey {
    /// Mint the cylinder into the SEED face's surface slot, so the
    /// sheet is that face's complement and the two share the key.
    OnSeed,
    /// Mint the cylinder as a bare arena key and leave the seed face
    /// pending. The wall face is then the body's
    /// only face on the cylinder.
    Bare,
    /// Share a key an earlier sheet minted; the seed face stays
    /// pending as under [`CylKey::Bare`].
    Shared(crate::geometry::SurfaceKey),
}

/// The cylinder-wall sheet, once, with the axis its callers differ on
/// open: where the cylinder key lives ([`CylKey`]).
///
/// Builds `[u0, u1] x [v0, v1]` of `frame` into `body` and returns the
/// wall face with the cylinder key it is on: two rim arcs on exact
/// circle carriers described as the cylinder cut by the plane at that
/// height, and two meridian struts on certified chord lines.
///
/// The descending rim runs on the REVERSED axis so its own parameter
/// still increases, which is how the split lane mints one.
///
/// **Pcurves are NOT minted here.** A caller growing several sheets on
/// one key mints once at the end, and `crate::chart_region`'s rows
/// read the refusal an UNMINTED chart gives before they mint at all.
/// [`cyl_wall_sheet`] is the door that mints.
///
/// Each rim's plane is inserted with `Body::add_surface`, which makes
/// no validity promise on its own: the plane is an orphan surface
/// until the rim edge naming it exists, and the `mev` that mints that
/// edge is the op whose postcondition covers it.
// pcurve-posture: Neither — a fixture builder composed of `Neither` operators, minting no row of
// its own; `cyl_wall_sheet` is the door that runs the pass over what it grew
// tier1: survives — a test-support fixture builder: calls `cyl_wall_sheet_tilted` at tilt 0, one
// entry down, whose argument it is
pub fn cyl_wall_sheet_keyed<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    frame: CylFrame,
    key: CylKey,
    us: (f64, f64),
    vs: (f64, f64),
    tol: Tol,
) -> (FaceKey, crate::geometry::SurfaceKey) {
    cyl_wall_sheet_tilted(body, frame, key, us, vs, 0.0, tol)
}

/// [`cyl_wall_sheet_keyed`] with its bottom rim cut by the plane through
/// the rim's two ends tilted by `tilt` (rise per unit run across their
/// chord, towards the arc's middle): an ELLIPSE carrier, described as
/// the cylinder cut by that plane, over the azimuth less the window's
/// middle, plus `π`. At `tilt = 0` the sheet is [`cyl_wall_sheet_keyed`]'s.
// pcurve-posture: Neither — `cyl_wall_sheet_keyed` with its bottom rim tilted: the same `Neither`
// operators, minting no row of its own
// tier1: survives — a test-support fixture builder: grows a cylinder-wall sheet through `mvfs`,
// `mev`, `mev_line` and `mef` (asserting) and places the cylinder key through `set_face_surface`,
// on this list below for writing fields tier 1 does not constrain. Its rim planes go in through
// `add_surface`, which is on NEITHER half: crate-internal raw insertion that makes no promise at
// all. What covers it is the `mev` that follows — a plane is an orphan surface until the rim edge
// naming it exists, and that operator's postcondition is taken over a body that holds both
pub fn cyl_wall_sheet_tilted<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    frame: CylFrame,
    key: CylKey,
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
    tilt: f64,
    tol: Tol,
) -> (FaceKey, crate::geometry::SurfaceKey) {
    let (p00, p10, p11, p01) = (
        frame.at(u0, v0),
        frame.at(u1, v0),
        frame.at(u1, v1),
        frame.at(u0, v1),
    );
    let seed = body.mvfs(p00, geom_brep::FaceSense::ALONG).unwrap();
    let cyl = match key {
        CylKey::OnSeed => body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: frame.surface(tol),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap(),
        CylKey::Bare => body.add_surface(frame.surface(tol)),
        CylKey::Shared(cyl) => cyl,
    };
    let rim = |body: &mut Body<T>, v: f64, ccw: bool| {
        let centre = frame.centre(v).map(geom_core::test_support::fixture::<T>);
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(
                centre,
                frame.axis.map(geom_core::test_support::fixture::<T>),
                frame.u_ref.map(geom_core::test_support::fixture::<T>),
            ),
        });
        // Ascending: the frame's own axis and seam, over [u0, u1].
        // Descending: the REVERSED axis with the seam moved to u1, so
        // the parameter still runs forward, over [0, u1 - u0]. One
        // circle either way — the arms pick its axis, its seam and its
        // window, and nothing else about it differs.
        let (axis, seam, t0, t1) = if ccw {
            (frame.axis, frame.u_ref, u0, u1)
        } else {
            (-frame.axis, frame.radial(u1), 0.0, u1 - u0)
        };
        let carrier = Curve3::circle(
            centre,
            axis.map(geom_core::test_support::fixture::<T>),
            geom_core::Size::fixture(geom_core::test_support::fixture::<T>(frame.radius)),
            seam.map(geom_core::test_support::fixture::<T>),
        );
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cyl, plane),
                selector: geom_brep::CurveSelector::Witness(frame.at((u0 + u1) * 0.5, v)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: geom_core::test_support::fixture::<T>(t0),
            param_end: geom_core::test_support::fixture::<T>(t1),
        }
    };
    let bottom = if tilt == 0.0 {
        rim(body, v0, true)
    } else {
        let (half, mid) = (0.5 * (u1 - u0), 0.5 * (u0 + u1));
        let (m, c) = (frame.radial(mid), geom_core::Real::cos(half));
        let reach = libm::hypot(tilt, 1.0);
        let normal = (frame.axis - m * tilt) / reach;
        let u_ref = -(m + frame.axis * tilt) / reach;
        let origin = frame.centre(v0) - frame.axis * (tilt * frame.radius * c);
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(
                origin.map(geom_core::test_support::fixture::<T>),
                normal.map(geom_core::test_support::fixture::<T>),
                u_ref.map(geom_core::test_support::fixture::<T>),
            ),
        });
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(origin, normal, u_ref),
            geom_core::Size::fixture(frame.radius * reach),
            geom_core::Size::fixture(frame.radius),
        ));
        let pi = core::f64::consts::PI;
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cyl, plane),
                selector: geom_brep::CurveSelector::Witness(
                    ellipse.eval(pi).map(geom_core::test_support::fixture::<T>),
                ),
            },
            carrier: geom_brep::StatedCurve::new(ellipse.fixture_at(geom_core::lift::Stated(
                geom_core::test_support::fixture::<T>,
            ))),
            param_start: geom_core::test_support::fixture::<T>(pi - half),
            param_end: geom_core::test_support::fixture::<T>(pi + half),
        }
    };
    let e_b = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p10,
            bottom,
            tol,
        )
        .unwrap();
    let e_r = body
        .mev_line(
            MevSite::Fan {
                he1: e_b.he_minus,
                he2: e_b.he_minus,
            },
            p11,
            tol,
        )
        .unwrap();
    let top = rim(body, v1, false);
    let e_t = body
        .mev(
            MevSite::Fan {
                he1: e_r.he_minus,
                he2: e_r.he_minus,
            },
            p01,
            top,
            tol,
        )
        .unwrap();
    let he = body
        .find_half_edge(seed.face, e_t.vertex, e_r.vertex)
        .unwrap();
    let face = body
        .mef(
            MefSite::Chords {
                he1: he,
                he2: e_b.he_plus,
            },
            EdgeCurveSpec::line_between(p01, p00),
            FaceSurface::Shared {
                key: cyl,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    (face, cyl)
}

/// **A curved sheet face given `sense`, with the loop that agrees with
/// it** (S10: the face lies to the left of its loops under its outward
/// normal, which tier 3's check 6 holds the sense bit to).
///
/// A sheet's two faces bound the same edges from either side. Where the
/// face's own loops encode the other side, the face and its lamina twin
/// — the face across its edges — exchange loops first, and the twin's
/// sense flips with them: each face keeps its key and its region, and
/// each loop agrees with its face's sense. Pcurve rows are keyed by
/// half-edge, so the exchanged ones are dropped and minted again where
/// the body carried any. A loop whose side the flux lanes do not read
/// (one through a cone's apex, or across both nappes) keeps its face.
///
/// # Panics
///
/// Where the face has rings, a loop with no cycle, or no twin across
/// its edges.
// pcurve-posture: Maintains — a fixture setter: flips a sheet's face sense, then runs the pass over
// the sheet
// tier1: survives — a datum write that moves no cell: a test-support door that exchanges a sheet
// face's loop with its lamina twin's, each face's outer and each loop's face back-pointer together,
// which tier 1 reads as the same pairing; it flips two sense bits and re-mints the pcurve rows it
// dropped, and moves no cell
pub fn set_sheet_sense<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    sense: geom_brep::FaceSense,
    tol: Tol,
) {
    let band = Band::linear(tol).expect("the witness band");
    let f = body.get_face(face).expect("the face");
    assert!(f.rings.is_empty(), "a sheet face has no ring");
    let outer = f.outer;
    let surface = body.get_surface(f.surface).expect("the surface").clone();
    let (edges, _) = crate::props::loop_edges(body.cycle_loop(outer).expect("a cycle loop"))
        .expect("the loop's edges");
    let encoded = match geom_brep::props::boundary_material_sign_loops(&surface, &[&edges], band) {
        Ok(geom_brep::props::MaterialSign::Encoded(side)) => {
            Some(side == geom_core::Sign::Positive)
        }
        _ => None,
    };
    if encoded == Some((!sense).same_sense()) {
        let first = cycle_first(body, outer).expect("the face's loop is a cycle");
        let mate = body.mate(first).expect("the face's half-edge has a mate");
        let twin_loop = body.get_half_edge(mate).expect("the mate").parent_loop;
        let twin = body.get_loop(twin_loop).expect("the twin's loop").face;
        let had_pcurves = !body.pcurves.is_empty();
        let halves: Vec<_> = [outer, twin_loop]
            .into_iter()
            .flat_map(|l| {
                let first = cycle_first(body, l).expect("a sheet's loops are cycles");
                body.loop_cycle(first).expect("a cycle")
            })
            .collect();
        for he in halves {
            body.pcurves.remove(he);
        }
        body.get_face_mut(face).expect("the face").outer = twin_loop;
        body.get_face_mut(twin).expect("the twin").outer = outer;
        body.get_loop_mut(twin_loop).expect("the twin's loop").face = face;
        body.get_loop_mut(outer).expect("the face's loop").face = twin;
        let twin_face = body.get_face_mut(twin).expect("the twin");
        twin_face.sense = !twin_face.sense;
        if had_pcurves {
            crate::pcurves::mint_pcurves(body, tol).expect("the turned sheet's pcurves");
        }
    }
    body.get_face_mut(face).expect("the face").sense = sense;
}

/// **A solid cylinder whose wall has no ruling in its boundary**: radius
/// `radius` about `+z` from the origin, between `z = 0` and
/// `z = height`, its wall one face bounded by the bottom circle (its
/// outer loop) and the top circle (a ring), each one closed edge at its
/// one vertex `(radius, 0, z)`. Three faces, two edges, two vertices.
/// Authored at `f64` and lifted, as [`CylFrame`]'s sheets are.
///
/// The seed face is the bottom cap; `mef` at its lone vertex along the
/// bottom circle mints the wall; a strut up the wall killed by `kemr`
/// leaves the top vertex as a ring of the wall, and `mef` there along
/// the top circle mints the top cap. Each circle runs about `−z`, so
/// each face lies to the left of its loops under its outward normal.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
pub fn seamless_drum<T: geom_core::Decide + crate::props::AtRestPolicy>(
    radius: f64,
    height: f64,
    tol: Tol,
) -> Body<T> {
    let c = geom_core::test_support::fixture::<T>;
    let at = |x: f64, z: f64| Point3::new(c(x), c(0.0), c(z));
    let (x, z) = (Vec3::unit_x().map(c), Vec3::unit_z().map(c));
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(at(radius, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let cap = |body: &mut Body<T>, h: f64| {
        body.add_surface(Surface::Plane {
            frame: geom::Frame::new(at(0.0, h), z, x),
        })
    };
    let circle = |wall, plane, h: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(wall, plane),
            selector: geom_brep::CurveSelector::Witness(at(-radius, h)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            at(0.0, h),
            -z,
            geom_core::Size::fixture(c(radius)),
            x,
        )),
        param_start: c(0.0),
        param_end: c(core::f64::consts::TAU),
    };
    let on = |key, sense| FaceSurface::Shared { key, sense };
    // Each surface is added just before the op that gives it a face.
    let bottom = cap(&mut body, 0.0);
    body.set_face_surface(seed.face, on(bottom, geom_brep::FaceSense::AGAINST))
        .unwrap();
    let wall = body.add_surface(Surface::Cylinder {
        frame: geom::Frame::new(at(0.0, 0.0), z, x),
        radius: geom::Radius::fixture(c(radius), tol),
    });
    let rim = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            circle(wall, bottom, 0.0),
            on(wall, geom_brep::FaceSense::ALONG),
            tol,
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: rim.he_minus,
                he2: rim.he_minus,
            },
            at(radius, height),
            tol,
        )
        .unwrap();
    let kill = body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let top = cap(&mut body, height);
    body.mef(
        MefSite::Lone { r#loop: kill.ring },
        circle(wall, top, height),
        on(top, geom_brep::FaceSense::ALONG),
        tol,
    )
    .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **A solid cylinder whose wall is seamed**: [`seamless_drum`] with its
/// strut up the wall kept, a seam edge both of whose uses bound the wall,
/// and the top cap closed from the strut's tip.
///
/// # Panics
///
/// Where the fixture's own construction refuses (a kernel bug).
#[cfg(test)]
pub(crate) fn seamed_drum<T: geom_core::Decide + crate::props::AtRestPolicy>(
    radius: f64,
    height: f64,
    tol: Tol,
) -> Body<T> {
    let c = geom_core::test_support::fixture::<T>;
    let at = |x: f64, z: f64| Point3::new(c(x), c(0.0), c(z));
    let (x, z) = (Vec3::unit_x().map(c), Vec3::unit_z().map(c));
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(at(radius, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let cap = |body: &mut Body<T>, h: f64| {
        body.add_surface(Surface::Plane {
            frame: geom::Frame::new(at(0.0, h), z, x),
        })
    };
    let circle = |wall, plane, h: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(wall, plane),
            selector: geom_brep::CurveSelector::Witness(at(-radius, h)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            at(0.0, h),
            -z,
            geom_core::Size::fixture(c(radius)),
            x,
        )),
        param_start: c(0.0),
        param_end: c(core::f64::consts::TAU),
    };
    let on = |key, sense| FaceSurface::Shared { key, sense };
    // Each surface is added just before the op that gives it a face.
    let bottom = cap(&mut body, 0.0);
    body.set_face_surface(seed.face, on(bottom, geom_brep::FaceSense::AGAINST))
        .unwrap();
    let wall = body.add_surface(Surface::Cylinder {
        frame: geom::Frame::new(at(0.0, 0.0), z, x),
        radius: geom::Radius::fixture(c(radius), tol),
    });
    let rim = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            circle(wall, bottom, 0.0),
            on(wall, geom_brep::FaceSense::ALONG),
            tol,
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: rim.he_minus,
                he2: rim.he_minus,
            },
            at(radius, height),
            tol,
        )
        .unwrap();
    let top = cap(&mut body, height);
    // The strut's half leaving its tip, round which the cap is cut.
    body.mef(
        MefSite::Chords {
            he1: strut.he_minus,
            he2: strut.he_minus,
        },
        circle(wall, top, height),
        on(top, geom_brep::FaceSense::ALONG),
        tol,
    )
    .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// Which arena a scalar [`restate_geometry`] hands its map is stored in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// A vertex point's coordinate.
    Point,
    /// A datum of an edge's carrier.
    Curve,
    /// A datum of a face's surface.
    Surface,
}

/// **`body` with every stored scalar of its points, carriers and
/// surfaces restated through `map`**, its topology, parameters and
/// records kept: the fixture of a row that wants a built body's
/// geometry written in other terms (a radius as a boxed parameter) or
/// written wrong (a rim of another radius than its wall), which no door
/// builds. Nothing is checked and no pcurve is minted again, so the
/// result is a body for the readers that take stored geometry as it
/// stands.
#[cfg(feature = "test-support")]
// pcurve-posture: Neither — a test-support door that restates the stored points, carriers and
// surfaces and leaves every row as found; a row the new data stale is the tier-3 pass's to report
// tier1: survives — a datum write that moves no cell: a test-support door that overwrites stored
// points, carriers and surfaces in place; no vertex, edge, loop, face or shell is touched, so tier
// 1 holds as it found it
pub fn restate_geometry<T: Real>(body: &mut Body<T>, map: impl Fn(Stored, T) -> T) {
    for (_, point) in &mut body.points {
        *point = point.map(|x| map(Stored::Point, x));
    }
    for (_, curve) in &mut body.curves {
        if let crate::CurveGeom::Certified(edge) = curve {
            edge.restate_carrier(|x| map(Stored::Curve, x));
        }
    }
    for (_, slot) in &mut body.surfaces {
        if let Some(surface) = slot.plain_mut_for_tests() {
            *surface = surface.fixture_at(geom_core::lift::Stated(|x| map(Stored::Surface, x)));
        }
    }
}

/// **Each cone of `body` held at the circle `up` along its axis from its
/// apex**, in its place: the same cones, their `v` measured from there, and
/// every face's images minted again. Topology, carriers and what each edge
/// says of its surfaces are kept.
///
/// # Panics
///
/// Where `up` gives no radius, or a held cone's face takes no image (a
/// kernel bug).
#[cfg(feature = "test-support")]
// pcurve-posture: Maintains — a test-support door that restates the cones in place, then runs the
// pass over the body
// tier1: survives — a datum write that moves no cell: a test-support door that overwrites stored
// cones in place; no vertex, edge, loop, face or shell is touched, so tier 1 holds as it found it
pub fn hold_cones_at(body: &mut Body<f64>, up: f64, tol: Tol) {
    for (_, slot) in &mut body.surfaces {
        if let Some(Surface::Cone(cone)) = slot.plain_mut_for_tests() {
            let slope = cone.slope();
            let frame = cone.apex_frame();
            let frame = frame.with_origin(frame.origin() + frame.axis() * up);
            let radius = geom::Radius::fixture(up * slope.get(), tol);
            *cone = geom::Cone::at_circle(frame, radius, slope);
        }
    }
    crate::pcurves::mint_pcurves(body, tol).unwrap();
}

/// **`body` stretched by `ratio` along the unit axis `k` about `o`**, its
/// spheres centred there restated as the spheroids they become, with its
/// topology and its pcurves kept: a sphere's images are its spheroid's, the
/// stretch being affine in the chart's own terms. Its curves are circles
/// and lines, a circle leaning off the axis becoming an ellipse seamed on
/// its level diameter, so its parameter moves; its other surfaces are
/// planes, and cylinders about the axis, whose images are left as found and
/// may be stale. Nothing is certified, so the result is a body for the
/// mesher and the measures and not at rest, until [`certified_again`].
///
/// # Panics
///
/// On a curve or a surface that is none of these.
#[cfg(feature = "test-support")]
#[allow(clippy::panic)] // a fixture's own misuse
pub fn stretched_along<T: geom_core::Decide>(
    body: &Body<T>,
    (o, k): (Point3<f64>, Vec3<f64>),
    ratio: T,
    tol: Tol,
) -> Body<T> {
    use geom::Curve3;
    use geom_core::test_support::RawEnds as _;
    let at = geom_core::test_support::fixture::<T>;
    let o = Point3::new(at(o.x), at(o.y), at(o.z));
    let k = Vec3::new(at(k.x), at(k.y), at(k.z));
    let mut out = body.clone();
    let lift = |p: Point3<T>| k * ((ratio - T::one()) * (p - o).dot(k));
    let off = |x: T, at: f64| (x.lo().abs() - at).abs().max((x.hi().abs() - at).abs());
    let on = |x: T| off(x, 1.0) < 1e-12;
    let square = |x: T| off(x, 0.0) < 1e-12;
    for (_, p) in &mut out.points {
        *p = *p + lift(*p);
    }
    for (_, curve) in &mut out.curves {
        let crate::CurveGeom::Certified(edge) = curve else {
            continue;
        };
        let (t0, t1) = edge.params();
        let restated = match edge.carrier().clone() {
            Curve3::Circle(c) if on(c.axis().dot(k)) => {
                let by = lift(c.frame().origin());
                (Curve3::Circle(c.translated(by)), (t0, t1))
            }
            Curve3::Circle(c) => {
                let (r, n, u) = (c.radius(), c.axis(), c.u_ref());
                // Its level diameter, which keeps its length, and the one
                // square to it, which the stretch keeps square.
                let principal = on(u.dot(k)) || square(u.dot(k));
                let first = if principal { u } else { n.cross(k).normalize() };
                let turn = if principal {
                    T::zero()
                } else {
                    // atan2: turn — the seam's own angle round to the level diameter
                    first.dot(n.cross(u)).atan2(first.dot(u))
                };
                let of = |v: Vec3<T>| v + k * ((ratio - T::one()) * v.dot(k));
                let (first, second) = (of(first), of(n.cross(first)));
                let size = |x| geom_core::Size::fixture(x);
                let center = c.frame().origin();
                let frame = geom::Frame::new(center + lift(center), first.cross(second), first);
                let (long, wide) = (size(r * first.norm()), size(r * second.norm()));
                let ellipse = geom::Ellipse::new(frame, long, wide);
                (Curve3::Ellipse(ellipse), (t0 - turn, t1 - turn))
            }
            Curve3::Line(l) => {
                let dir = l.dir.get();
                let of = dir + k * ((ratio - T::one()) * dir.dot(k));
                let along = of.norm();
                let to = if on(dir.dot(k)) || square(dir.dot(k)) {
                    l.dir
                } else {
                    geom::Frame::new(l.origin, of, of.cross(k)).axis_unit()
                };
                let origin = l.origin + lift(l.origin);
                (Curve3::line(origin, to), (along * t0, along * t1))
            }
            other => panic!("no such curve is stretched: {other:?}"),
        };
        edge.restate_on(restated.0, restated.1);
    }
    let keys: Vec<_> = out.surfaces.keys().collect();
    for key in keys {
        let restated = match *body.get_surface(key).unwrap() {
            Surface::Sphere { frame, radius } => {
                assert!(on(frame.axis().dot(k)) && square((frame.origin() - o).norm()));
                let radii = geom::SpheroidRadii::fixture(radius.get(), ratio * radius.get(), tol);
                Surface::Spheroid { frame, radii }
            }
            Surface::Plane { frame } => {
                let at = frame.origin() + lift(frame.origin());
                let n = frame.axis();
                let axis = if on(n.dot(k)) || square(n.dot(k)) {
                    n
                } else {
                    n - k * (n.dot(k) * (T::one() - T::one() / ratio))
                };
                let u = frame.u_ref();
                let first = u + k * ((ratio - T::one()) * u.dot(k));
                Surface::Plane {
                    frame: geom::Frame::new(at, axis, first),
                }
            }
            // About an axis along the stretch, a cylinder is its own image.
            ref wall @ Surface::Cylinder { frame, .. } => {
                assert!(square(frame.axis().cross(k).norm()));
                wall.clone()
            }
            ref other => panic!("no such surface is stretched: {:?}", other.kind()),
        };
        assert!(crate::test_support::restate_surface(
            &mut out, key, restated
        ));
    }
    out
}

/// **`body` with every edge certified again** on its carrier as it stands, its
/// span read off its two vertices, and every image minted again: what a body
/// needs after [`restate_geometry`] or [`stretched_along`] before tier 3 has
/// anything but its shape to say.
///
/// # Errors
///
/// The first edge that does not certify, in words.
#[cfg(feature = "test-support")]
#[allow(clippy::unwrap_used, clippy::panic)]
pub fn certified_again(mut body: Body<f64>, tol: Tol) -> Result<Body<f64>, String> {
    use geom::{Conic as _, Curve3};
    use geom_brep::{EdgeCurve, EdgeCurveSpec, EdgeDescription as D, EdgeDescriptionSpec as S};
    let edges: Vec<_> = body.edges.iter().map(|(k, e)| (k, e.curve)).collect();
    for (edge, key) in edges {
        let Some(crate::CurveGeom::Certified(old)) = body.curves.get(key).cloned() else {
            continue;
        };
        let (from, to) = body.edge_vertices(edge).unwrap();
        let at = |v| *body.points.get(body.get_vertex(v).unwrap().point).unwrap();
        let (p, q) = (at(from), at(to));
        let carrier = old.carrier().clone();
        let read = |x: geom_core::Point3<f64>, near: f64| {
            let (centre, u, v) = match &carrier {
                Curve3::Line(line) => return (x - line.origin).dot(line.dir.get()),
                Curve3::Circle(c) => {
                    let (u, v) = c.semi_diameters();
                    (c.frame().origin(), u, v)
                }
                Curve3::Ellipse(e) => {
                    let (u, v) = e.semi_diameters();
                    (e.frame().origin(), u, v)
                }
                other => panic!("no such carrier is certified again: {:?}", other.kind()),
            };
            let w = x - centre;
            // period: fixture — a turn to bring that parameter by its old one
            let turn = core::f64::consts::TAU;
            // atan2: turn — a conic's parameter at a vertex, about its own diameters
            let t = Real::atan2(w.dot(v) / v.norm_squared(), w.dot(u) / u.norm_squared());
            t + turn * ((near - t) / turn).round()
        };
        let (t0, t1) = old.params();
        let (t0, t1) = if from == to {
            (t0, t1)
        } else {
            (read(p, t0), read(q, t1))
        };
        let witness = carrier.eval(0.5 * (t0 + t1));
        let description = match old.description() {
            D::Intersection { pair, .. } => S::Intersection {
                pair: *pair,
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            D::TangentIntersection { pair, .. } => S::TangentIntersection {
                pair: *pair,
                witness,
            },
            D::OnPair { pair } => S::OnPair {
                pair: *pair,
                declared: None,
            },
            D::Chart(chart) => S::Chart {
                surface: chart.surface,
                image: None,
                wrap: chart.wrap,
                declared: None,
            },
            D::Scaffold(_) => panic!("a scaffold edge is no part of a finished body"),
        };
        let new = EdgeCurve::certify(
            EdgeCurveSpec {
                description,
                carrier: geom_brep::StatedCurve::new(carrier.clone()),
                param_start: t0,
                param_end: t1,
            },
            p,
            q,
            |k| {
                body.get_surface(k)
                    .cloned()
                    .map_err(|_| crate::SurfaceMiss::Stale)
            },
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            Band::linear(tol).unwrap(),
            geom_brep::NurbsLane::certified(),
        )
        .map_err(|e| format!("edge {edge:?} on {:?}: {e}", carrier.kind()))?;
        *body.curves.get_mut(key).unwrap() = crate::CurveGeom::Certified(new);
    }
    crate::mint_pcurves(&mut body, tol).map_err(|e| e.to_string())?;
    Ok(body)
}

/// The first half-edge of `lk`'s cycle; `None` for a lone vertex.
fn cycle_first<T: Real>(body: &Body<T>, lk: crate::LoopKey) -> Option<crate::HalfEdgeKey> {
    match body.get_loop(lk).expect("the loop").boundary {
        LoopBoundary::Cycle { first } => Some(first),
        LoopBoundary::Empty { .. } => None,
    }
}

/// The canonical unit cylinder's wall sheet over `[u0, u1] x [z0, z1]`
/// on a bare key — `cyl` mints one when `None` and shares one when
/// `Some` — with the wall face's sense set, its loop wound to it
/// ([`set_sheet_sense`]), and no pcurve minted.
///
/// `crate::census` and `crate::chart_region` build their wall-sheet
/// pairs through this spelling — which is what it is for, a window and
/// a sense over the canonical frame. It is not the only in-crate route
/// to a sheet: a fixture wanting another frame calls
/// [`cyl_wall_sheet_keyed`] directly, as `crate::census`'s own
/// divergent-description sheet does.
pub(crate) fn unit_cyl_sheet(
    body: &mut Body<f64>,
    cyl: Option<crate::geometry::SurfaceKey>,
    (u0, u1): (f64, f64),
    (z0, z1): (f64, f64),
    sense: geom_brep::FaceSense,
    tol: Tol,
) -> (FaceKey, crate::geometry::SurfaceKey) {
    let (face, cyl) = cyl_wall_sheet_keyed(
        body,
        CylFrame::canonical(1.0),
        cyl.map_or(CylKey::Bare, CylKey::Shared),
        (u0, u1),
        (z0, z1),
        tol,
    );
    set_sheet_sense(body, face, sense, tol);
    (face, cyl)
}

/// An open cylinder-wall sheet over `[u0, u1] x [v0, v1]` of `frame`,
/// grown into `body` and returned, with every pcurve minted.
///
/// The sheet is the seed face's complement ([`CylKey::OnSeed`]), so the
/// cylinder key lives in the seed face's surface slot and the returned
/// face shares it. The descending rim runs on the REVERSED axis so its
/// own parameter still increases, which is how the split lane mints
/// one.
///
/// [`cyl_wall_sheet_keyed`] is the construction; this door fixes the
/// key placement and runs the pcurve pass over the result. The wall
/// face's sense is left where `mef` put it, `true`, and its loop runs
/// clockwise about the chart normal, so the side its loop bounds is the
/// sense-false one: a row that reads which points the wall holds gives
/// it a side with [`set_sheet_sense`], and [`unit_cyl_sheet`] is the
/// spelling that writes one.
// pcurve-posture: Maintains — a fixture builder: grows the sheet through `cyl_wall_sheet_keyed`,
// then runs the pass over it
// tier1: survives — a test-support fixture builder: fixes `cyl_wall_sheet_keyed`'s key placement
// and then calls `mint_pcurves`, which does not assert and is on this list below. The Euler
// sequence is `cyl_wall_sheet_tilted`'s and so is the argument for it, two entries up
pub fn cyl_wall_sheet<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    frame: CylFrame,
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
    tol: Tol,
) -> FaceKey {
    let (face, _) = cyl_wall_sheet_keyed(body, frame, CylKey::OnSeed, (u0, u1), (v0, v1), tol);
    crate::pcurves::mint_pcurves(body, tol).unwrap();
    face
}

/// The arc of the circle at height `v` around the canonical unit
/// [`CylFrame`]'s axis from azimuth `u0` up to `u1`, its parameter the
/// azimuth.
pub fn cyl_arc_at(v: f64, u0: f64, u1: f64) -> EdgeCurveSpec<f64> {
    let carrier = Curve3::circle(
        Point3::new(0.0, 0.0, v),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), u0, u1).unwrap()
}

/// The minted [`cyl_wall_sheet`] over `[4.2, 5.4] x [0, 1]` of the
/// canonical unit [`CylFrame`] carrying a chain hung off its bottom
/// rim: a strut up the ruling `u = 5.1` to `s`, then two arcs of the
/// circle `v = 0.5` ([`cyl_arc_at`]), `s → q` from `5.1` to `5.25` and
/// `q → t` on to `5.35`. Each arc's image is placed over its own span in
/// the chart's principal window (`geom_brep::ANGLE_WINDOW_START`), whose
/// cut `τ − 1 ≈ 5.283` the chain crosses: the first arc's midpoint is
/// below it, the second's above, so the second is placed a period down
/// and both joints at `q` carry a whole period, one each way.
/// Returns the body, the wall, `[s → q, q → s]` and `[q → t, t → q]`.
pub fn arc_chain_over_the_jump(
    tol: Tol,
) -> (Body<f64>, FaceKey, [HalfEdgeKey; 2], [HalfEdgeKey; 2]) {
    let frame = CylFrame::canonical(1.0);
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(&mut body, frame, (4.2, 5.4), (0.0, 1.0), tol);
    let rim = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(crate::CurveGeom::certified)
                .unwrap();
            matches!(c.carrier(), Curve3::Circle(..)) && c.params() == (4.2, 5.4)
        })
        .unwrap();
    let cycle = |body: &Body<f64>| {
        let f = body.get_face(face).unwrap();
        let LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary else {
            unreachable!("the wall's outer loop is a cycle")
        };
        body.loop_cycle(first).unwrap()
    };
    let leaving = |body: &Body<f64>, v: crate::VertexKey| {
        let hit: Vec<HalfEdgeKey> = cycle(body)
            .into_iter()
            .filter(|&h| body.get_half_edge(h).unwrap().start == v)
            .collect();
        assert_eq!(hit.len(), 1, "one half-edge of the wall leaves {v:?}");
        hit[0]
    };
    let m = body.split_edge(rim, 5.1, tol).unwrap().vertex;
    let he = leaving(&body, m);
    let up = body
        .mev_line(MevSite::Fan { he1: he, he2: he }, frame.at(5.1, 0.5), tol)
        .unwrap();
    let mut chain: Vec<MevCreated> = Vec::new();
    for (u0, u1) in [(5.1, 5.25), (5.25, 5.35)] {
        let from = chain.last().map_or(up.vertex, |last| last.vertex);
        let he = leaving(&body, from);
        let made = body
            .mev(
                MevSite::Fan { he1: he, he2: he },
                frame.at(u1, 0.5),
                cyl_arc_at(0.5, u0, u1),
                tol,
            )
            .unwrap();
        chain.push(made);
    }
    let outward = |made: &MevCreated, from: crate::VertexKey| {
        if body.get_half_edge(made.he_plus).unwrap().start == from {
            [made.he_plus, made.he_minus]
        } else {
            [made.he_minus, made.he_plus]
        }
    };
    let s_q = outward(&chain[0], up.vertex);
    let q_t = outward(&chain[1], chain[0].vertex);
    let halves = cycle(&body);
    assert_eq!(halves.len(), 11, "the wall's loop");
    assert!(
        halves.iter().all(|&h| body.pcurve(h).is_some()),
        "the wall is complete"
    );
    let band = Band::linear(tol).unwrap();
    assert_eq!(crate::pcurves::validate_pcurves(&body, band), vec![]);
    let shift = |u| {
        // chart-branch: maker — a fixture that states a wrong element for tier 3 to refuse
        crate::JointElement(crate::Deck {
            u,
            v: 0,
            twin: false,
        })
    };
    let [into_out, into_back] = [body.joint(q_t[0]), body.joint(s_q[1])];
    assert!(
        into_out.is_some_and(|e| e != shift(0)) && into_back.is_some_and(|e| e != shift(0)),
        "the premise: both joints at `q` carry a period: {into_out:?} {into_back:?}"
    );
    (body, face, s_q, q_t)
}

/// What [`kill_under_a_null_strut`] hands `Body::kev_describing` to
/// re-describe.
pub type NullStrutListing = Vec<(crate::EdgeKey, EdgeCurveSpec<f64>)>;

/// The minted [`cyl_wall_sheet`] over `[0.2, 1.4] x [0, 1]` of the
/// canonical unit [`CylFrame`] with its bottom rim split at the ruling
/// `u = 0.8`, a `mev_line` strut up the ruling to `v = 0.5`, and a
/// `mev_null` strut at its tip: the wall missing the null edge's two
/// rows. Killing the strut toward its tip merges the tip into the rim
/// vertex, and the tip's fan is the null edge alone, so the listing is
/// that edge with the ruling line between its merged ends — the null
/// edge's first description.
///
/// Returns the body, the wall, the null edge, the half that kills the
/// strut toward its tip, and the kill's listing.
pub fn kill_under_a_null_strut(
    tol: Tol,
) -> (
    Body<f64>,
    FaceKey,
    MevCreated,
    HalfEdgeKey,
    NullStrutListing,
) {
    let frame = CylFrame::canonical(1.0);
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), tol);
    // The bottom rim is the one circle edge whose interval is `[0.2,
    // 1.4]`, the ascending one, whose parameter IS the azimuth.
    let rim = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(crate::CurveGeom::certified)
                .unwrap();
            matches!(c.carrier(), Curve3::Circle(..)) && c.params() == (0.2, 1.4)
        })
        .unwrap();
    let m = body.split_edge(rim, 0.8, tol).unwrap().vertex;
    let leaving = |body: &Body<f64>, v: crate::VertexKey| {
        let f = body.get_face(face).unwrap();
        let LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary else {
            unreachable!("the wall's outer loop is a cycle")
        };
        body.loop_cycle(first)
            .unwrap()
            .into_iter()
            .find(|&h| body.get_half_edge(h).unwrap().start == v)
            .unwrap()
    };
    let he = leaving(&body, m);
    let strut = body
        .mev_line(MevSite::Fan { he1: he, he2: he }, frame.at(0.8, 0.5), tol)
        .unwrap();
    let he = leaving(&body, strut.vertex);
    let null = body
        .mev_null(
            MevSite::Fan { he1: he, he2: he },
            crate::construction::NewVertexSide::Above,
        )
        .unwrap();
    let toward_tip = if body.get_half_edge(strut.he_plus).unwrap().start == m {
        strut.he_plus
    } else {
        strut.he_minus
    };
    let members = body.kev_merged_members(toward_tip).unwrap();
    assert_eq!(members.len(), 1, "the tip's fan is the null edge alone");
    assert_eq!(members[0].edge, null.edge, "the tip's fan is the null edge");
    let line = EdgeCurveSpec::line_between(members[0].start, members[0].end);
    let listing = vec![(null.edge, line)];
    (body, face, null, toward_tip, listing)
}

/// **Each solid of `body` as its shells**, in arena order: the pieces a
/// sort left, which a dual's build and its base's are compared on.
#[must_use]
pub fn pieces<T: geom_core::Decide>(body: &Body<T>) -> Vec<Vec<crate::entity::ShellKey>> {
    body.solids().map(|(_, s)| s.shells.clone()).collect()
}

/// **Whether `body`, its shells filed under one solid, holds a shell
/// whose role at a dual its base alone reads**: no aimed ray reads it, so
/// its role is its volume's sign, which a dual reads at its base. A row
/// reading a dual's role at its base is a witness only where this holds.
///
/// # Panics
///
/// Where the body's solids do not merge (a kernel bug).
#[must_use]
pub fn base_alone_reads_a_shell<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    tol: Tol,
) -> bool {
    use crate::side_reader::{SideUnread, side_at_infinity};
    use crate::solid_contain::SolidFaces;
    let band = Band::linear(tol).expect("the fixture's tolerance forms a band");
    let mut merged = body.clone();
    merged.merge_all_solids().expect("the solids merge");
    let no_ray = |shell| {
        matches!(
            side_at_infinity(&SolidFaces::of_shell(&merged, shell), band, || {
                Err::<crate::stands::Strict, _>(crate::side_reader::VolumeUnasked)
            }),
            Ok(Err(SideUnread::Fallback { .. }))
        )
    };
    merged.shells().any(|(shell, _)| no_ray(shell))
}

/// **A needle's width at `tol`**: ten and a half ε, just past the band's
/// `Kε`, so a brick `1 × w × w` builds and no face of it is wide enough to
/// offer an aimed ray (the side reader's needle rows); its role is its
/// volume's sign. The rows that read a dual's role at its base on a
/// needle size it here.
#[must_use]
pub fn needle_width(tol: Tol) -> f64 {
    10.5 * tol.eps()
}

/// **A wall trimmed obliquely, its rim one closed ellipse on one seam
/// vertex**: the unit cylinder about `z` cut by the plane through the
/// origin of normal `(−sin φ, 0, cos φ)`. The rim's centre is the origin,
/// its major semi-axis `1/cos φ` along `(cos φ, 0, sin φ)`, and its one
/// vertex the major end `(1, 0, tan φ)`; the rim reaches `tan φ` either
/// side of the origin along the axis, `2·tan φ` from the vertex: the
/// rim's highest point at `φ > 0`, its lowest at `φ < 0`. Returns
/// the body, one of the two faces the rim bounds (each is bounded by the
/// rim alone) and the vertex.
#[cfg(test)]
pub(crate) fn oblique_rim_wall(phi: f64) -> (Body<f64>, FaceKey, crate::VertexKey) {
    oblique_rim_wall_in::<f64>(phi)
}

/// [`oblique_rim_wall`] at any scalar.
#[cfg(test)]
pub(crate) fn oblique_rim_wall_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
    phi: f64,
) -> (Body<T>, FaceKey, crate::VertexKey) {
    oblique_rim_wall_from(phi, 0.0)
}

/// [`oblique_rim_wall_in`] with the rim's vertex at parameter `t0` of its
/// ellipse: off `t0 = 0` and `π` the rim leaves the vertex across the
/// wall's rulings, not square to them.
#[cfg(test)]
pub(crate) fn oblique_rim_wall_from<T: geom_core::Decide + crate::props::AtRestPolicy>(
    phi: f64,
    t0: f64,
) -> (Body<T>, FaceKey, crate::VertexKey) {
    let tol = Tol::witness();
    let f = T::from_f64;
    let (s, c) = phi.sin_cos();
    let (zero, one) = (T::zero(), T::one());
    let carrier = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::origin(),
            Vec3::new(f(-s), zero, f(c)),
            Vec3::new(f(c), zero, f(s)),
        ),
        geom_core::Size::fixture(f(1.0 / c)),
        geom_core::Size::fixture(one),
    ));
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(carrier.eval(f(t0)), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(zero, zero, one),
                    Vec3::new(one, zero, zero),
                ),
                radius: geom::Radius::fixture(one, tol),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let cyl = body.get_face(seed.face).unwrap().surface;
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(f(-s), zero, f(c)),
            Vec3::new(f(c), zero, f(s)),
        ),
    });
    let tau = T::tau();
    body.mef(
        MefSite::Lone {
            r#loop: seed.r#loop,
        },
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cyl, plane),
                selector: geom_brep::CurveSelector::Witness(carrier.eval(f(t0) + f(0.5) * tau)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: f(t0),
            param_end: f(t0) + tau,
        },
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    (body, seed.face, seed.vertex)
}

/// **A planar cap on an arc of `carrier`** (a circle) over `span`,
/// closed by its chord, built through the public operators: the arc's
/// start corner at the carrier's start, its end corner at the carrier's
/// end plus `off` (certified, so `off` lies within the run's zero band).
/// Returns the body and the cap face.
pub fn arc_cap<T: geom_core::Decide + crate::props::AtRestPolicy>(
    carrier: Curve3<T>,
    span: (T, T),
    off: Vec3<T>,
    tol: Tol,
) -> (Body<T>, FaceKey) {
    try_arc_cap(carrier, span, off, tol).unwrap()
}

/// [`arc_cap`], with the operators' refusal (an arc whose certificate
/// meets the kernel's size limit) handed back.
///
/// # Errors
///
/// The [`crate::EulerOpError`] of the arc's `mev` or the chord's `mef`.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn try_arc_cap<T: geom_core::Decide + crate::props::AtRestPolicy>(
    carrier: Curve3<T>,
    span: (T, T),
    off: Vec3<T>,
    tol: Tol,
) -> Result<(Body<T>, FaceKey), crate::EulerOpError> {
    let Curve3::Circle(conic_k) = carrier else {
        unreachable!("an arc cap is cut from a circle, and the caller passed another curve")
    };
    let radius = conic_k.radius();
    let mut body = Body::<T>::new();
    let (p0, p1) = (carrier.eval(span.0), carrier.eval(span.1) + off);
    let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: conic_k.frame(),
    });
    let wall = body.add_surface(Surface::Cylinder {
        frame: conic_k.frame(),
        radius: geom::Radius::fixture(radius, tol),
    });
    let arc = body.mev(
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
        p1,
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(wall, plane),
                selector: geom_brep::CurveSelector::Witness(
                    carrier.eval(geom::mid_param(span.0, span.1)),
                ),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: span.0,
            param_end: span.1,
        },
        tol,
    )?;
    let cap = body.mef(
        MefSite::Chords {
            he1: arc.he_minus,
            he2: arc.he_plus,
        },
        EdgeCurveSpec::line_between(p1, p0),
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )?;
    Ok((body, cap.face))
}

/// **A planar half-disc cap** ([`arc_cap`]): the unit circle's arc from
/// `(1, 0, 0)` to `(-1, 0, 0)` through `+y`, its end corner stored `off`
/// along `-y` from the carrier's end. Returns the body, the cap face, and
/// the carrier's end at `π`.
pub fn half_disc_cap(off: f64, tol: Tol) -> (Body<f64>, FaceKey, Point3<f64>) {
    let carrier = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let span = (0.0, core::f64::consts::PI);
    let end = carrier.eval(span.1);
    let (body, cap) = arc_cap(carrier, span, -Vec3::unit_y() * off, tol);
    (body, cap, end)
}

/// **A whole-period gap over a box**, for the rows that read a branch
/// decided as structure. Run `f` in a fresh symbolic session at
/// `Sym<Interval>`, handing it `(a, b)` whose difference is the
/// polynomial `periods·τ` in a parameter over `[0.2, 0.4]`, while
/// neither side is a constant: `a = p² + p + periods·τ`, `b = p·(p + 1)`.
/// The value channel of `a − b` is about 0.64 rad wide (the box,
/// with its dependency lost), so a decision on a residual built from
/// the gap is definite only where its form is the zero polynomial.
#[cfg(test)]
pub(crate) fn whole_period_gap_over_a_box<R>(
    periods: f64,
    f: impl FnOnce(geom_core::Sym<geom_core::Interval>, geom_core::Sym<geom_core::Interval>) -> R,
) -> (R, geom_core::sym::SymCounts) {
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let p = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("branch_box")),
            Interval::from_bounds(0.2, 0.4),
            0.2,
            0.4,
        );
        let one = Sym::<Interval>::one();
        let a = p * p + p + Sym::from_f64(periods) * Sym::tau();
        let b = p * (p + one);
        f(a, b)
    })
}

/// `x` crossed with its endpoints intact under `Trv`: the value a scalar
/// that does not certify lifts to through
/// `geom_core::Interval::from_certified`.
pub fn trv(x: f64) -> geom_core::Interval {
    use geom_core::Real;
    use geom_core::test_support::RawEnds as _;
    let refused =
        geom_core::Interval::from_bounds(x, x) + geom_core::Interval::from_bounds(-1.0, 0.0).sqrt();
    assert!(
        !refused.is_certified() && refused.lo() == x && refused.hi() == x,
        "a refused crossing keeps its endpoints: {refused:?}"
    );
    refused
}

/// **A unit box whose top face holds a lone vertex**: a strut grown from
/// a top corner to `(0.5, 0.5, 1)` and killed into an empty ring, so the
/// face bounds its square and a ring that is one vertex. Tier-1 valid.
/// Returns the body, the top face and the lone vertex.
///
/// # Panics
///
/// Where the construction or the validation it asserts fails.
#[must_use]
#[allow(clippy::expect_used)]
pub fn box_with_a_lone_ring(tol: Tol) -> (Body<f64>, FaceKey, crate::VertexKey) {
    use crate::euler::MevSite;
    let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let top = body
        .face_views()
        .find(|f| {
            matches!(f.surface(), Ok(&Surface::Plane { frame }) if frame.axis().z.abs() > 0.5)
                && f.boundary().map(|m| m.vertex()).all(|v| {
                    body.get_vertex(v)
                        .and_then(|v| body.get_point(v.point))
                        .is_some_and(|p| (p.z - 1.0).abs() < 1e-12)
                })
        })
        .expect("the box's top face")
        .key();
    let he = body.proven_face(top).half_edges()[0];
    let strut = body
        .mev_line(
            MevSite::Fan { he1: he, he2: he },
            Point3::new(0.5, 0.5, 1.0),
            tol,
        )
        .expect("a strut into the top face");
    let ring = body
        .kemr(strut.he_plus, strut.he_minus)
        .expect("the strut killed into a ring")
        .ring;
    assert_eq!(
        body.get_loop(ring).expect("the ring").boundary,
        LoopBoundary::Empty {
            vertex: strut.vertex
        },
        "the killed strut strands its far vertex as an empty ring"
    );
    assert_eq!(crate::validate(&body), Ok(()), "the body is tier-1 valid");
    (body, top, strut.vertex)
}

/// The quadratic Bézier arc (a NURBS carrier) in `z = 0` from
/// `(0, 0, 0)` through the control point `(mx, 2h, 0)` to `(2, 0, 0)`.
fn bezier_arc(mx: f64, h: f64) -> Curve3<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            kv,
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(mx, 2.0 * h, 0.0),
                Point3::new(2.0, 0.0, 0.0),
            ],
            vec![1.0; 3],
        )
        .unwrap(),
    ))
}

/// The arc's image in the plane chart (origin `0`, `u_ref = x̂`): the
/// same net, read in `(x, y)`.
fn bezier_arc_image(mx: f64, h: f64) -> geom_brep::Pcurve<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    // A stated net: a fit is made only by the fitted lane's door.
    geom_brep::Pcurve::General(std::sync::Arc::new(
        geom::NurbsCurve2::new(
            kv,
            vec![
                geom_core::Point2::new(0.0, 0.0),
                geom_core::Point2::new(mx, 2.0 * h),
                geom_core::Point2::new(2.0, 0.0),
            ],
            vec![1.0; 3],
        )
        .unwrap(),
    ))
}

/// A planar sheet in `z = 0` bounded by [`bezier_arc`] and the chord
/// back, built fresh-keyed: the sheet, and its arc edge.
pub fn bezier_arc_sheet(mx: f64, h: f64, tol: Tol) -> (Body<f64>, EdgeKey) {
    let chord_back = |plane| EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart(plane),
        carrier: geom_brep::StatedCurve::new(Curve3::line(
            Point3::new(2.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(-1.0, 0.0, 0.0)),
        )),
        param_start: 0.0,
        param_end: 2.0,
    };
    arc_sheet((mx, h), |e| (e.he_minus, e.he_plus), chord_back, tol)
}

/// A planar sheet in `z = 0` bounded by [`bezier_arc`] at `h` and at `−h`,
/// both edges running from `(0, 0, 0)` to `(2, 0, 0)`: no edge but a spline
/// ends at either vertex, and each vertex is the same end of both.
pub fn bezier_lens_sheet(mx: f64, h: f64, tol: Tol) -> Body<f64> {
    let below = |plane| bezier_arc_spec(plane, (mx, -h));
    arc_sheet((mx, h), |e| (e.he_plus, e.he_minus), below, tol).0
}

/// [`bezier_arc`] as an edge of the plane `z = 0`, its image stated.
fn bezier_arc_spec(plane: crate::geometry::SurfaceKey, (mx, h): (f64, f64)) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart {
            surface: plane,
            image: Some(Box::new(bezier_arc_image(mx, h))),
            wrap: false,
            declared: None,
        },
        carrier: geom_brep::StatedCurve::new(bezier_arc(mx, h)),
        param_start: 0.0,
        param_end: 1.0,
    }
}

/// The sheet in `z = 0` of [`bezier_arc`]`(mx, h)` and the edge `close`,
/// run from the first of the halves `ends` picks to the second, and the
/// arc's edge.
fn arc_sheet(
    (mx, h): (f64, f64),
    ends: impl FnOnce(&MevCreated) -> (HalfEdgeKey, HalfEdgeKey),
    close: impl FnOnce(crate::geometry::SurfaceKey) -> EdgeCurveSpec<f64>,
    tol: Tol,
) -> (Body<f64>, EdgeKey) {
    let mut body = fresh_keyed_body::<f64>();
    let (p0, p1) = (Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 0.0, 0.0));
    let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(p0, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p1,
            bezier_arc_spec(plane, (mx, h)),
            tol,
        )
        .unwrap();
    let (he1, he2) = ends(&e);
    body.mef(
        MefSite::Chords { he1, he2 },
        close(plane),
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )
    .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, e.edge)
}

/// Redraws `edge`, a chord from the origin to `(2, 0, 0)` on a face in
/// `z = 0`, along [`bezier_arc`], that face re-charted from the origin
/// along `x` (its sense kept).
///
/// # Panics
///
/// Where the arc does not certify on it.
// pcurve-posture: Neither — `set_face_surface` and `set_edge_curve`, each on that entry's terms
// tier1: survives — a test-support fixture builder: writes through the two entries above, which
// declare the tier-1 postcondition themselves
pub fn draw_on_bezier_arc(body: &mut Body<f64>, edge: EdgeKey, mx: f64, h: f64, tol: Tol) {
    let he = body.get_edge(edge).unwrap().he_plus;
    let face = body.face_of_half_edge(he).unwrap();
    let at = body.get_face(face).unwrap();
    let (sense, normal) = (at.sense, body.get_surface(at.surface).unwrap().clone());
    let Surface::Plane { frame } = normal else {
        unreachable!("a planar face")
    };
    let chart = body
        .set_face_surface(
            face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), frame.axis(), Vec3::unit_x()),
                },
                sense,
            },
        )
        .unwrap();
    body.set_edge_curve(
        edge,
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Chart {
                surface: chart,
                image: Some(Box::new(bezier_arc_image(mx, h))),
                wrap: false,
                declared: None,
            },
            carrier: geom_brep::StatedCurve::new(bezier_arc(mx, h)),
            param_start: 0.0,
            param_end: 1.0,
        },
        tol,
    )
    .unwrap();
}

/// A planar cap in the plane `x = offset`, bounded by one spiric arc
/// (the section of the torus `(big_r, r)` about `ẑ`, over its minor
/// angle `v ∈ [v0, v1]`, described as the torus's intersection with the
/// cap's plane) and the chord back, built fresh-keyed. The sheet, and
/// its arc edge.
pub fn spiric_cap(
    big_r: f64,
    r: f64,
    offset: f64,
    span: (f64, f64),
    tol: Tol,
) -> (Body<f64>, EdgeKey) {
    let (body, arc, _) = spiric_cap_by_way_of(big_r, r, offset, span, &[], tol);
    (body, arc)
}

/// [`spiric_cap`] with its way back running from the arc's stop through
/// `via`, points `(y, z)` of its plane, to the arc's start: with the way's
/// edges in that order.
pub fn spiric_cap_by_way_of(
    big_r: f64,
    r: f64,
    offset: f64,
    span: (f64, f64),
    via: &[(f64, f64)],
    tol: Tol,
) -> (Body<f64>, EdgeKey, Vec<EdgeKey>) {
    spiric_cap_in::<f64>((big_r, r, offset), span, via, tol)
}

/// [`spiric_cap_by_way_of`] at any scalar.
pub fn spiric_cap_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
    (big_r, r, offset): (f64, f64, f64),
    (v0, v1): (f64, f64),
    via: &[(f64, f64)],
    tol: Tol,
) -> (Body<T>, EdgeKey, Vec<EdgeKey>) {
    let k = geom_core::test_support::fixture::<T>;
    let point = |x: f64, y: f64, z: f64| Point3::new(k(x), k(y), k(z));
    let dir = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
    let spiric = Curve3::Spiric {
        frame: geom::Frame::new(point(0.0, 0.0, 0.0), dir(0.0, 0.0, 1.0), dir(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture(k(big_r), k(r), tol),
        offset: k(offset),
    };
    let (p0, p1) = (spiric.eval(k(v0)), spiric.eval(k(v1)));
    let mut body = fresh_keyed_body::<T>();
    let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(
                        point(offset, 0.0, 0.0),
                        dir(1.0, 0.0, 0.0),
                        dir(0.0, 1.0, 0.0),
                    ),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let torus = body.add_surface(Surface::Torus {
        frame: geom::Frame::new(point(0.0, 0.0, 0.0), dir(0.0, 0.0, 1.0), dir(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture(k(big_r), k(r), tol),
    });
    let e = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p1,
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(torus, plane),
                    selector: geom_brep::CurveSelector::Witness(spiric.eval(k(0.5 * (v0 + v1)))),
                },
                carrier: geom_brep::StatedCurve::new(spiric),
                param_start: k(v0),
                param_end: k(v1),
            },
            tol,
        )
        .unwrap();
    let (mut last, mut at, mut way) = (e.he_minus, p1, Vec::new());
    for &(y, z) in via {
        at = point(offset, y, z);
        let on = body
            .mev_line(
                MevSite::Fan {
                    he1: last,
                    he2: last,
                },
                at,
                tol,
            )
            .unwrap();
        last = on.he_minus;
        way.push(on.edge);
    }
    let close = body.mef(
        MefSite::Chords {
            he1: last,
            he2: e.he_plus,
        },
        EdgeCurveSpec::line_between(at, p0),
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    );
    way.push(close.unwrap().edge);
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, e.edge, way)
}

/// The biquadratic net over the unit square (`x = u`, `y = v`) with its
/// boundary rows flat at `z = 1` and its centre control point raised to
/// `1.4`, so the cube's top edges lie on it.
#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::unwrap_used)]
pub(crate) fn dome() -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control: Vec<_> = [0.0, 0.5, 1.0]
        .iter()
        .flat_map(|&x| {
            [0.0, 0.5, 1.0].map(move |y| {
                let z = if x == 0.5 && y == 0.5 { 1.4 } else { 1.0 };
                geom_core::Point3::new(x, y, z)
            })
        })
        .collect();
    geom::NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
}

/// The unit cube with its top on [`dome`], minted, and the top face.
#[cfg(test)]
pub(crate) fn domed_cube() -> (crate::Body<f64>, crate::FaceKey) {
    cube_topped_by(dome())
}

/// The bicubic-by-biquadratic net over the unit square whose boundary
/// rows lie on the unit cube's top edges (`x = u`, `y = v`, `z = 1`)
/// and whose middle row in `v` doubles back along `x`: each iso near
/// `v = ½` loops in its plane `y = v`, so the patch passes through
/// itself along a curve, at two points `u` and `1 − u` of each such iso.
#[cfg(test)]
pub(crate) fn folded_top() -> geom::NurbsSurface<f64> {
    fold_net(3.0, -2.0)
}

/// [`folded_top`]'s net with its middle row's two inner `x` at
/// `5/3 + 2η` and `−2/3 − 2η` ([`folded_top`] is `η = ⅔`): its iso
/// `v = ½` has the controls `x = (0, 1 + η, −η, 1)`, `z = (1, 1.3, 1.3,
/// 1)`, so `x(½ + s) − ½ = −1.5η·s + (4 + 6η)·s³` and the iso passes
/// through itself at `u = ½ ∓ s₀`, `s₀² = 1.5η / (4 + 6η)`, its loop
/// standing `0.9·s₀²` above the crossing. `η ≤ 0` does not loop.
#[cfg(test)]
pub(crate) fn thin_fold(eta: f64) -> geom::NurbsSurface<f64> {
    fold_net(5.0 / 3.0 + 2.0 * eta, -2.0 / 3.0 - 2.0 * eta)
}

/// The net of [`folded_top`] with its middle row's inner `x` at `x1`
/// and `x2`.
#[cfg(test)]
fn fold_net(x1: f64, x2: f64) -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control: Vec<_> = (0..4)
        .flat_map(|i| {
            (0..3).map(move |j| {
                let edge = f64::from(i) / 3.0;
                let (x, z) = match (i, j) {
                    (1, 1) => (x1, 1.6),
                    (2, 1) => (x2, 1.6),
                    _ => (edge, 1.0),
                };
                geom_core::Point3::new(x, f64::from(j) / 2.0, z)
            })
        })
        .collect();
    geom::NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap()
}

/// A biquadratic net over the unit square at `z = 1`, its middle control
/// point `rise` over it.
#[cfg(test)]
pub(crate) fn raised_top(rise: f64) -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..9)
        .map(|k| {
            let z = if k == 4 { 1.0 + rise } else { 1.0 };
            geom_core::Point3::new(f64::from(k / 3) / 2.0, f64::from(k % 3) / 2.0, z)
        })
        .collect();
    geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap()
}

/// The unit cube with its top on `top`, a net whose boundary rows lie on
/// the cube's top edges, minted, and the top face.
#[cfg(test)]
pub(crate) fn cube_topped_by<T: geom_core::Decide + crate::props::AtRestPolicy>(
    top: geom::NurbsSurface<T>,
) -> (crate::Body<T>, crate::FaceKey) {
    cube_topped_at(top, geom_core::Tol::witness())
}

/// The cube whose top face lies on `top`, built at the tolerance `tol`, and
/// that face.
#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::unwrap_used)]
pub(crate) fn cube_topped_at<T: geom_core::Decide + crate::props::AtRestPolicy>(
    top: geom::NurbsSurface<T>,
    tol: geom_core::Tol,
) -> (crate::Body<T>, crate::FaceKey) {
    cube_topped_on(top, geom_brep::FaceSense::ALONG, tol)
}

/// [`cube_topped_at`] with the top's outward normal running as `sense` says
/// against `top`'s own.
#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::unwrap_used)]
pub(crate) fn cube_topped_on<T: geom_core::Decide + crate::props::AtRestPolicy>(
    top: geom::NurbsSurface<T>,
    sense: geom_brep::FaceSense,
    tol: geom_core::Tol,
) -> (crate::Body<T>, crate::FaceKey) {
    let cube = crate::test_support_fixtures::prism::<T>(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1.0,
        tol,
    );
    let mut body = cube.body;
    // Each top edge, re-described on the side plane it keeps.
    let outer = body.get_face(cube.top_face).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        unreachable!("the cube's top is a cycle")
    };
    let redescriptions: Vec<_> = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|he| {
            let h = body.get_half_edge(he).unwrap();
            let edge = body.get_edge(h.edge).unwrap();
            let mate = if edge.he_plus == he {
                edge.he_minus
            } else {
                edge.he_plus
            };
            let side = body
                .get_loop(body.get_half_edge(mate).unwrap().parent_loop)
                .unwrap()
                .face;
            let in_side =
                geom_brep::EdgeDescriptionSpec::chart(body.get_face(side).unwrap().surface);
            (
                h.edge,
                crate::construction::Redescription::KeepsCurve(in_side),
            )
        })
        .collect();
    body.lifting_rechart_refusals_for_tests(|b| {
        b.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                geom::Surface::Nurbs(std::sync::Arc::new(top)),
                cube.top_face,
                sense,
            )],
            &redescriptions,
            tol,
        )
    })
    .unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    (body, cube.top_face)
}

/// **Two blocks driven through each other, their tops on one plane
/// record**: a plus seen from above, whose tops' edges cross at four points.
/// Two solids at rest each by itself.
///
/// # Panics
///
/// Where the graft or the shared record refuses.
#[allow(clippy::expect_used)]
pub fn crossed_blocks_on_one_top(tol: Tol) -> Body<f64> {
    use crate::one_record::{Wearer, mint};
    let block = |[(x0, x1), (y0, y1)]: [(f64, f64); 2]| {
        prism_z::<f64>(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], 0.0, 1.0, tol)
    };
    let (one, two) = (
        block([(0.0, 3.0), (1.0, 2.0)]),
        block([(1.0, 2.0), (0.0, 3.0)]),
    );
    let mut body = one.body;
    let keys = crate::graft_disjoint_all_keyed(&mut body, &two.body).expect("the graft");
    let tops = [one.top_face, keys.face(two.top_face).expect("its top")];
    let class = tops.map(|face| {
        let record = body.proven_face(face).record();
        Wearer {
            record: record.surface,
            face,
            facing: record.sense.same_sense(),
            moves: core::iter::once(face).collect(),
        }
    });
    let band = Band::linear(tol).expect("a band");
    let token = mint(&body, &class, band)
        .expect("one plane holds both")
        .expect("two records");
    body.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)
        .expect("the shared record");
    body
}

/// **Two unit cubes meeting along one vertical edge**, each cube's edge
/// there re-carried as one degree-1 spline between its ends: the body, a
/// shell each, and the two edges, whose carriers are copies on one net.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
pub(crate) fn two_cubes_on_one_spline_edge(tol: Tol) -> (Body<f64>, [EdgeKey; 2]) {
    let cube = |at: (f64, f64)| brick::<f64>(at, at, (0.0, 1.0), tol);
    let mut body = cube((0.0, 1.0));
    crate::instance::graft_disjoint(&mut body, &cube((1.0, 2.0))).unwrap();
    let shared = splined(&mut body, |q| q.x == 1.0 && q.y == 1.0, tol);
    let [(a, a0), (b, b0)] = shared[..] else {
        panic!("an edge of each cube: {}", shared.len())
    };
    assert!(a0.z == b0.z, "both run one way, so on one net");
    (body, [a, b])
}

/// Re-carries each edge of `body` both of whose ends are `on` as a degree-1
/// spline between them: the edges, each with its start.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) fn splined(
    body: &mut Body<f64>,
    on: impl Fn(Point3<f64>) -> bool,
    tol: Tol,
) -> Vec<(EdgeKey, Point3<f64>)> {
    use geom::NurbsCurve3;
    use geom_brep::CurveSelector;
    use geom_core::spline::{KnotVector, Knots};
    let shared: Vec<_> = body
        .edges()
        .filter_map(|(k, e)| {
            let (v0, v1) = body.edge_vertices(k)?;
            let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let (p0, p1): (Point3<f64>, Point3<f64>) = (p(v0), p(v1));
            (on(p0) && on(p1)).then_some((k, [e.he_plus, e.he_minus], p0, p1))
        })
        .collect();
    for &(key, halves, p0, p1) in &shared {
        let [plus, minus] = halves.map(|he| {
            let f = body.face_of_half_edge(he).unwrap();
            body.get_face(f).unwrap().surface
        });
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let spline = NurbsCurve3::new(Knots::from(knots), vec![p0, p1], vec![1.0; 2]).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(plus, minus),
                selector: CurveSelector::Witness(p0.lerp(p1, 0.5)),
            },
            carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(spline))),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(key, spec, tol).unwrap();
    }
    shared.into_iter().map(|(k, _, p0, _)| (k, p0)).collect()
}

/// **What a reading answers, and all that it leaves on the record**: what a
/// certificate compares between a box and its members ([`left`]).
#[derive(Debug, PartialEq)]
pub struct Left<R> {
    /// The answer.
    pub read: R,
    /// Each verdict, in order: its question, its sign and its role.
    pub verdicts: Vec<(
        geom_core::Predicate,
        geom_core::Sign,
        geom_core::k_stats::Role,
    )>,
    /// Whether anything was left open.
    pub open: bool,
}

/// What `read` answers and leaves ([`Left`]).
pub fn left<R>(read: impl FnOnce() -> R) -> Left<R> {
    let bracket = geom_core::k_stats::Bracket::open();
    let read = read();
    let record = bracket.finish();
    Left {
        read,
        verdicts: (record.verdicts.iter())
            .map(|v| (v.predicate, v.sign, v.role))
            .collect(),
        open: !record.escalations.is_empty(),
    }
}

/// The two walls of [`steep_rim_beside_a_walls_end`].
pub struct SteepRim<T: Real> {
    /// The wall of radius 1.
    pub inner: Body<T>,
    /// Its steep rim.
    pub rim: EdgeKey,
    /// Its face.
    pub wall: FaceKey,
    /// The wall of radius 2 round it.
    pub outer: Body<T>,
    /// That wall's face.
    pub face: FaceKey,
}

/// **A steep rim beside the end of a wall that it touches**: a wall of radius 1
/// about the vertical through the origin, whose bottom rim rises `slope` metres
/// a radian, and one of radius 2 round it, tangent to it along the ruling at the
/// azimuth `0.4 + p` and ending at the height `top`. The rim crosses that ruling
/// at the height `slope·p`. Where `vertex`, the outer wall's end has a vertex
/// where the rim passes it at `p = 0`.
pub fn steep_rim_beside_a_walls_end<T: geom_core::Decide + crate::props::AtRestPolicy>(
    p: T,
    slope: f64,
    top: f64,
    vertex: bool,
    tol: Tol,
) -> SteepRim<T> {
    use geom_core::test_support::fixture;
    let (mid, half) = (0.6_f64, 0.3_f64);
    let tilt = slope / Real::sin(0.2_f64);
    // The rim passes height zero at azimuth 0.4.
    let low = -tilt * (Real::cos(0.2_f64) - Real::cos(half));
    let mut body = Body::<T>::new();
    let (inner, _) = cyl_wall_sheet_tilted(
        &mut body,
        CylFrame::canonical(1.0),
        CylKey::OnSeed,
        (mid - half, mid + half),
        (low, 0.3 * slope),
        tilt,
        tol,
    );
    crate::pcurves::mint_pcurves(&mut body, tol).expect("the inner wall's images");
    set_sheet_sense(&mut body, inner, geom_brep::FaceSense::ALONG, tol);
    let carried = |body: &Body<T>, e: EdgeKey, is: fn(&geom::Curve3<T>) -> bool| {
        (body.proven_edge(e).certified()).is_some_and(|curve| is(curve.carrier()))
    };
    let rim = (body.edges().map(|(e, _)| e))
        .find(|&e| carried(&body, e, |c| matches!(c, geom::Curve3::Ellipse(_))))
        .expect("the tilted rim is an ellipse");
    let mut round = Body::<T>::new();
    let frame = CylFrame::canonical(2.0);
    let outer = cyl_wall_sheet(&mut round, frame, (0.1, 0.8), (-50.0, top), tol);
    set_sheet_sense(&mut round, outer, geom_brep::FaceSense::AGAINST, tol);
    if vertex {
        crate::pcurves::mint_pcurves(&mut round, tol).expect("the outer wall's images");
        // The same way along the two walls is half the azimuth on the outer,
        // whose end's parameter runs back from its last azimuth, 0.8.
        let along: T = fixture(0.8 - (0.4 + 0.5 * top / slope));
        let ends = |e: EdgeKey| {
            let curve = round.proven_edge(e).certified().expect("a sheet's edge");
            let at = curve.carrier().eval(along);
            let high = (at.z - fixture(top)).middle();
            curve.carrier().is_curved() && high.is_some_and(|off| off.abs() < 1.0)
        };
        let end = (round.edges().map(|(e, _)| e)).find(|&e| ends(e));
        round
            .split_edge(end.expect("the outer wall's end"), along, tol)
            .expect("the end takes a vertex");
    }
    let at = T::from_f64(0.4) + p;
    let by = geom_core::Affine3::translation(Vec3::new(-at.cos(), -at.sin(), T::zero()));
    let by = geom_core::test_support::rigid(&by, tol);
    let round = crate::transform_rigid(&round, &by).expect("the outer wall moves");
    SteepRim {
        inner: body,
        rim,
        wall: inner,
        outer: round,
        face: outer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// **What a [`cyl_wall_sheet`] IS, held true rather than said.**
    /// Its doc states three facts a caller reasons with — one solid,
    /// the cylinder key shared with the seed face it was cut from, and
    /// the reversed descending rim — and each is a claim a rewrite of
    /// the builder could break silently, because a sheet's consumers
    /// read its faces and its carriers, not its counts.
    #[test]
    fn a_sheet_is_one_solid_with_a_shared_key_and_a_reversed_top_rim() {
        let mut body = Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );

        // The rim planes are bare arena keys, so the sheet is one
        // solid: the seed face and the wall cut from it.
        let counts = crate::test_support::arena_counts(&body);
        assert_eq!(
            (counts.solids, counts.faces, counts.vertices),
            (1, 2, 4),
            "the sheet solid alone, no scaffold: {counts:?}"
        );

        // The wall is on the frame's cylinder.
        let cyl = body.get_face(face).unwrap().surface;
        assert!(
            matches!(body.get_surface(cyl), Ok(Surface::Cylinder { .. })),
            "the returned face is on the frame's cylinder"
        );

        // No lone-vertex face is left behind: every loop this body
        // holds bounds a face of the sheet itself.
        let empty_loops = body
            .loops()
            .filter(|(_, l)| matches!(l.boundary, crate::entity::LoopBoundary::Empty { .. }))
            .count();
        assert_eq!(empty_loops, 0, "no scaffold face survives the build");

        // The two rim carriers run on OPPOSED axes, which is what
        // keeps both parameters increasing.
        let axes: Vec<[f64; 3]> = body
            .edges()
            .filter_map(
                |(_, e)| match body.get_curve_geom(e.curve)?.certified()?.carrier() {
                    Curve3::Circle(the_circle @ geom::Circle { .. }) => {
                        let frame = the_circle.frame();
                        let axis = frame.axis();
                        Some(axis.to_array())
                    }
                    _ => None,
                },
            )
            .collect();
        assert_eq!(axes.len(), 2, "two rim arcs, on circle carriers");
        assert_eq!(
            axes[0],
            [-axes[1][0], -axes[1][1], -axes[1][2]],
            "the descending rim reverses the axis"
        );
    }

    /// **[`CylKey`]'s two minting arms, held rather than said.** Its
    /// doc tells a caller how many of the body's faces stand on the
    /// cylinder, which is what `crate::census`'s conformal arm pairs
    /// and what the split rows walk — and the door-level row above
    /// exercises one arm only, so the other would be prose with
    /// nothing under it.
    #[test]
    fn the_key_arms_put_the_cylinder_on_one_face_or_on_two() {
        let on_cylinder = |body: &Body<f64>| -> usize {
            body.faces()
                .filter(|(_, f)| {
                    matches!(body.get_surface(f.surface), Ok(Surface::Cylinder { .. }))
                })
                .count()
        };

        let mut seeded = Body::<f64>::new();
        cyl_wall_sheet_keyed(
            &mut seeded,
            CylFrame::canonical(1.0),
            CylKey::OnSeed,
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );
        assert_eq!(
            on_cylinder(&seeded),
            2,
            "OnSeed: the seed face and the wall cut from it"
        );

        let mut bare = Body::<f64>::new();
        let (wall, cyl) = cyl_wall_sheet_keyed(
            &mut bare,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );
        assert_eq!(
            on_cylinder(&bare),
            1,
            "Bare: the wall alone, the seed face left pending"
        );
        assert_eq!(
            bare.get_face(wall).unwrap().surface,
            cyl,
            "the returned face is on the key the door reports"
        );
    }

    /// **The two `prism`s in this crate build different artifacts, and
    /// the difference is geometric.** `crate::fixtures::raw_prism`
    /// and this module's [`prism`] take near-identical arguments and
    /// agree on every arena LENGTH, so a call site rebound from one to
    /// the other still compiles and still passes any count assertion.
    /// What separates them is what the arenas hold: a certified solid
    /// against a structural skeleton with placeholder geometry.
    ///
    /// Asserted here rather than left to the names, because the names
    /// are what nearly collided: three readings of the same surface —
    /// a name, a signature and a neighbourhood — do not distinguish
    /// two builders, and a body's surfaces, carriers and volume do.
    #[test]
    fn the_two_prism_families_build_different_bodies() {
        let tol = Tol::witness();
        let euler = prism::<f64>(&UNIT_SQUARE, 1.0, tol);
        let raw = crate::fixtures::raw_prism(4, tol);

        // The lengths agree, which is exactly why the rest of this test
        // exists: a counts-only check cannot tell the two apart.
        assert_eq!(
            crate::test_support::arena_counts(&euler.body),
            crate::test_support::arena_counts(&raw.body),
            "the two families agree on every arena length"
        );

        // Surfaces: six certified Newell planes against six pending
        // slots.
        assert_eq!(euler.body.surface_slots().count(), 6);
        assert!(
            euler
                .body
                .described_surfaces()
                .all(|(_, s)| matches!(s, geom::Surface::Plane { .. })),
            "the Euler-op family carries a real plane on every face"
        );
        // The count is asserted on this side too: `ArenaCounts` covers
        // the seven TOPOLOGY arenas, so nothing above pins the surface
        // arena, and `all` over an empty one is vacuously true.
        assert_eq!(raw.body.surface_slots().count(), 6);
        assert!(
            raw.body.surface_slots().all(|(_, s)| s.is_pending()),
            "the raw family carries no surface at all"
        );

        // Carriers: every edge described as the intersection its two
        // faces determine, against every edge still at the scaffolding
        // door.
        let described = |body: &Body<f64>| {
            body.edges()
                .filter(|(_, e)| {
                    body.get_curve_geom(e.curve)
                        .and_then(crate::CurveGeom::certified)
                        .is_some_and(|c| {
                            matches!(
                                c.description(),
                                geom_brep::EdgeDescription::Intersection { .. }
                            )
                        })
                })
                .count()
        };
        assert_eq!(described(&euler.body), 12, "twelve intrinsic carriers");
        assert_eq!(described(&raw.body), 0, "no intrinsic carrier at all");

        // Mass properties: the unit box's volume against a refusal.
        assert_eq!(
            crate::test_support::pinned_volume(
                "the Euler-op prism has mass properties",
                &crate::test_support::finished("the measured body", euler.body.clone(), tol),
                tol
            )
            .volume,
            1.0
        );
        // Raw door: the measured body is a body whose surface does not certify, which tier 3 refuses (UncertifiableSurface).
        assert!(
            crate::test_support::measure_unvalidated(
                &raw.body,
                tol,
                crate::test_support::pinned_resolution(tol)
            )
            .is_err(),
            "the raw prism's placeholder geometry has no mass properties"
        );
    }
}
