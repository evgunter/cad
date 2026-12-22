//! R1 review probes for PR 1361 (issue 303, signed_volume recentring).
//! Authored by R1; adopted onto the branch by the fix pass as the
//! permanent record of the review's measurements. Each probe prints
//! its measured digits. The e2e probe reads its L prism at the origin and
//! 900 m out at every ε, and pins the session box's refusal past the box.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use mesh::validate::{check_mesh, signed_volume};
use mesh::{FacePatch, Mesh, tessellate};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::ExtrudeSide;
use sweep::test_support::{corners, prism_on};
use sweep::{Extrusion, extrude};

fn plane_at(offset: f64) -> SketchPlane<f64> {
    SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(offset, offset, offset)))
}

/// The OLD spelling: world-origin-anchored fold (pre-fix behavior).
fn origin_fold(m: &Mesh) -> f64 {
    let mut six_v = 0.0;
    for patch in &m.patches {
        for tri in &patch.triangles {
            let a = m.positions[tri[0] as usize];
            let b = m.positions[tri[1] as usize];
            let c = m.positions[tri[2] as usize];
            let (a, b, c) = (
                a - Point3::origin(),
                b - Point3::origin(),
                c - Point3::origin(),
            );
            six_v += a.dot(b.cross(c));
        }
    }
    six_v / 6.0
}

fn hand_mesh(positions: Vec<Point3<f64>>, triangles: Vec<[u32; 3]>) -> Mesh {
    let body = prism_on(
        SketchPlane::xy(),
        corners(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        1.0,
        Tol::witness(),
    );
    let fk = body.faces().next().unwrap().0;
    Mesh {
        positions,
        patches: vec![FacePatch {
            solid: Default::default(),
            face: fk,
            triangles,
        }],
        boundaries: Vec::new(),
        chordal: 1.0,
    }
}

/// Open tetra (one face removed) at two placements: did the recentring
/// change the open-mesh answer? (Claim 1's premise attack.)
#[test]
fn r1_open_mesh_answer_changed() {
    let open = |ox: f64| {
        hand_mesh(
            vec![
                Point3::new(ox, ox, ox),
                Point3::new(ox + 1.0, ox, ox),
                Point3::new(ox, ox + 1.0, ox),
                Point3::new(ox, ox, ox + 1.0),
            ],
            // Drop face [1,2,3]: mesh has a boundary.
            vec![[0, 2, 1], [0, 1, 3], [0, 3, 2]],
        )
    };
    for ox in [0.0, 100.0] {
        let m = open(ox);
        assert!(check_mesh(&m).is_err(), "must be open");
        println!(
            "open tetra at {ox}: old(origin-anchored) = {:.6}, new(bbox) = {:.6}",
            origin_fold(&m),
            signed_volume(&m)
        );
    }
}

/// A dyadic axis-aligned box under the OLD fold shows no drift at
/// offsets (pairwise-exact cancellation) — the PR's non-dyadic-prism
/// reasoning, measured. (Claim 2.)
#[test]
fn r1_dyadic_box_hides_defect() {
    let poly = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let mesh_at = |plane| {
        let m = tessellate(
            &topo::test_support::finished(
                "the body",
                prism_on(plane, corners(&poly), 1.0, Tol::witness()),
                geom_core::Tol::witness(),
            ),
            1e-2,
            Tol::witness(),
        )
        .expect("tessellate");
        assert_eq!(check_mesh(&m), Ok(()));
        m
    };
    let v0 = origin_fold(&mesh_at(SketchPlane::xy()));
    // Offsets inside the 1 km session box (D4 ¶4), whose gate refuses a
    // body past it at the extrude.
    for offset in [1.0e2, 3.0e2, 5.7e2] {
        let v = origin_fold(&mesh_at(plane_at(offset)));
        println!(
            "dyadic box OLD fold at {offset:e}: v = {v}, drift = {:e}",
            ((v - v0) / v0).abs()
        );
    }
}

/// bbox-centre arithmetic at extreme placements. (Claim 3.)
#[test]
fn r1_bbox_extremes() {
    // Tetra edge 1e90 at 1e100: commensurate, huge magnitudes.
    let t = |o: f64, e: f64| {
        hand_mesh(
            vec![
                Point3::new(o, o, o),
                Point3::new(o + e, o, o),
                Point3::new(o, o + e, o),
                Point3::new(o, o, o + e),
            ],
            vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
        )
    };
    let v = signed_volume(&t(1.0e100, 1.0e90));
    let exact = 1.0e270 / 6.0;
    println!(
        "tetra e=1e90 at 1e100: v = {v:e}, rel err = {:e}",
        ((v - exact) / exact).abs()
    );
    // Mixed-sign extents, extent sum finite: fine.
    let v2 = signed_volume(&t(-0.5e308, 1.0e308));
    println!("tetra spanning -0.5e308..0.5e308: v = {v2:e} (overflow domain)");
    // hi - lo overflows f64: what comes out?
    let m = hand_mesh(
        vec![
            Point3::new(-1.2e308, 0.0, 0.0),
            Point3::new(1.2e308, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 0.0, 1.0),
        ],
        vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    );
    println!("bbox extent > f64::MAX: v = {:e}", signed_volume(&m));
}

/// E2E: my own body (non-convex L prism), public tessellation door,
/// volume read near and far. (The brief's required exercise.) Both the
/// origin and the 900 m placement are read at every ε, a refusal there
/// red; at 1e5 and 2e7 m the box's refusal is pinned.
#[test]
fn r1_e2e_l_prism_near_far() {
    let poly = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let read = |plane, label: &str| -> Option<f64> {
        // Not [`prism_on`]: a refusal is printed with the stage it came
        // from before the caller's `expect` reds on it. The construction
        // is that door's, spelled out because the `Result` is read.
        let lp = ProfileLoop::polygon(poly.iter().map(|&(x, y)| Point2::new(x, y)));
        let vp = match Profile::new(plane, vec![lp]).validate(Tol::witness()) {
            Ok(v) => v,
            Err(e) => {
                println!("L prism {label}: typed refusal at profile validation: {e:?}");
                return None;
            }
        };
        let body = match extrude(
            &vp,
            Extrusion::Distance {
                depth: 0.4,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        ) {
            Ok(x) => x.body,
            Err(e) => {
                println!("L prism {label}: typed refusal at extrude: {e:?}");
                return None;
            }
        };
        let m = match tessellate(&body, 1e-2, Tol::witness()) {
            Ok(m) => m,
            Err(e) => {
                println!("L prism {label}: typed refusal at tessellate: {e:?}");
                return None;
            }
        };
        assert_eq!(check_mesh(&m), Ok(()));
        Some(signed_volume(&m))
    };
    let near = read(SketchPlane::xy(), "near");
    let far = read(plane_at(9.0e2), "far(900)");
    // A metre prism every band resolves, at the origin and 900 m out
    // inside the box: both are read.
    let (near, far) = (
        near.expect("the L prism at the origin meshes"),
        far.expect("the L prism 900 m out meshes"),
    );
    assert!((near - 1.2).abs() < 1e-12, "near volume {near}");
    let rel = ((far - near) / near).abs();
    println!("L prism: near = {near}, far(900) = {far}, rel drift = {rel:e}");
    assert!(rel < 1e-9, "far drift {rel:e}");
    // At 1e5 and 2e7 the prism is past the session box, and the extrude
    // refuses it at its first edge's certification, by the box, never by
    // a residual. Not [`prism_on`]: the refusal is the measurement, and a
    // panicking fixture cannot hand one back.
    for offset in [1.0e5, 2.0e7] {
        let e = extrude(
            &Profile::new(
                plane_at(offset),
                vec![ProfileLoop::polygon(
                    poly.iter().map(|&(x, y)| Point2::new(x, y)),
                )],
            )
            .validate(Tol::witness())
            .expect("profile validation"),
            Extrusion::Distance {
                depth: 0.4,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        );
        let said = format!("{e:?}");
        assert!(
            (said.starts_with("Err(Op { source: DescriptionUncertified {")
                && said.contains("error: OutsideSessionBox {"))
                && !said.contains("ResidualExceeded"),
            "L prism at {offset:e}: refused by the session box at its first edge: {said}"
        );
    }
}
