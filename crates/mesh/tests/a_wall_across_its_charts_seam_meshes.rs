//! **A solid whose spline wall runs across its chart's seam** measures and
//! meshes as the same solid cut elsewhere. The wall is a round-cornered
//! tube, one net closed in `u` and C1 all round, its seam in the middle of a
//! curved arc, cut into two faces by straight generators at two `u`s. The
//! chart past the seam is the net a period back (C4), so where the
//! generators stand, and so whether a face lies across the seam, is no fact
//! of the solid.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Tol, Vec3};
use mesh::{signed_volume, tessellate};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};
use topo::{AtRestBody, Body, SurfaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The wall: a quadratic ring of four corners, C1 at its seam `(1, 0)`
/// too, from `z = 0` to `z = 1`.
fn wall() -> NurbsSurface<f64> {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let knots = vec![
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    NurbsSurface::new(
        KnotVector::clamped(knots, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        ring.iter()
            .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
            .collect(),
        vec![1.0; 18],
    )
    .unwrap()
}

/// The wall's point at `u` in its cover.
fn at(u: f64, z: f64) -> Point3<f64> {
    wall().eval(u - (u - 1.0).ceil().max(0.0), z)
}

/// The rim from `u = a` to `u = b`, `a < b`, at height `z`, stated as one
/// edge: the wall's own arcs, joined at its knots, and the row it is.
fn rim(key: SurfaceKey, (a, b): (f64, f64), z: f64) -> EdgeCurveSpec<f64> {
    let mut cuts = vec![a];
    cuts.extend(
        (1..8)
            .map(|k| f64::from(k) * 0.25)
            .filter(|&k| a < k && k < b),
    );
    cuts.push(b);
    let mut knots = vec![a; 3];
    let mut control = vec![at(a, z)];
    for cut in cuts.windows(2) {
        let (p, m, q) = (at(cut[0], z), at(0.5 * (cut[0] + cut[1]), z), at(cut[1], z));
        control.push(p + (m - p) * 2.0 - (q - p) * 0.5);
        control.push(q);
        knots.extend([cut[1]; 2]);
    }
    knots.push(b);
    let weights = vec![1.0; control.len()];
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![a, a, b, b], 1).unwrap(),
        vec![Point2::new(a, z), Point2::new(b, z)],
        vec![1.0; 2],
    )
    .unwrap();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(image))),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap(),
        )),
        param_start: a,
        param_end: b,
    }
}

/// The solid between `z = 0` and `z = 1`, its wall cut by the generators at
/// `a` and `b`, `0 ≤ a < b < 1`: one wall face over `[a, b]` and one over
/// `[b, a + 1]`.
fn tube(a: f64, b: f64) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(a, 0.0), FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(wall())),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(b, 0.0),
            rim(key, (a, b), 0.0),
            tol(),
        )
        .unwrap();
    let floor = body
        .mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: first.he_plus,
            },
            rim(key, (b, a + 1.0), 0.0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    // The seed face keeps the side the generators rise on.
    let up_a = body
        .mev_line(fan(first.he_plus), at(a, 1.0), tol())
        .unwrap();
    let up_b = body
        .mev_line(fan(floor.he_plus), at(b, 1.0), tol())
        .unwrap();
    let wall_ab = body
        .mef(
            MefSite::Chords {
                he1: up_a.he_minus,
                he2: up_b.he_minus,
            },
            rim(key, (a, b), 1.0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: up_b.he_minus,
            he2: wall_ab.he_plus,
        },
        rim(key, (b, a + 1.0), 1.0),
        FaceSurface::Inherit,
        tol(),
    )
    .unwrap();
    let plane = |z: f64, n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -Vec3::unit_z()), floor.face, FaceSense::ALONG),
            Rechart::new(plane(1.0, Vec3::unit_z()), seed.face, FaceSense::ALONG),
        ],
        &[],
        tol(),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    topo::validate_geometric(&body, tol()).unwrap()
}

#[test]
fn explore() {
    for (a, b) in [(0.0, 0.5), (0.2, 0.7), (0.3, 0.7), (0.3, 0.95), (0.1, 0.5)] {
        let r = std::panic::catch_unwind(|| {
            let body = tube(a, b);
            let m = topo::mass_properties(&body, tol());
            eprintln!("{a} {b} props {:?}", m.map(|m| (m.volume, m.surface_area)));
            match tessellate(&body, 1e-2, tol()) {
                Ok(mesh) => eprintln!("{a} {b} mesh {}", signed_volume(&mesh)),
                Err(e) => eprintln!("{a} {b} mesh {e:?}"),
            }
        });
        eprintln!("{a} {b} {}", r.is_ok());
    }
}
