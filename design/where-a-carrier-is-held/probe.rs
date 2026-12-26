//! Probes for round-1.md: `CAD_TOLERANCE_EPS=<eps> cargo test -p sweep
//! --test carrier_probe -- --nocapture --test-threads 1`.
#![allow(clippy::all, missing_docs)]
use geom_core::{Affine3, Point2, Point3, Tol, UnitVec3, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, try_revolved_about_y_at};

fn short(s: String) -> String {
    s.chars().take(330).collect()
}

fn frustum(r0: f64, y0: f64, r1: f64, y1: f64, tol: Tol) -> Option<topo::AtRestBody<f64>> {
    let b = try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, y0), 0.0),
            (Point2::new(r0, y0), 0.0),
            (Point2::new(r1, y1), 0.0),
            (Point2::new(0.0, y1), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .map_err(|e| println!("whole r0={r0} r1={r1}: REFUSED {}", short(format!("{e}"))))
    .ok()?;
    Some(finished("frustum", b, tol))
}

fn apex(b: &topo::Body<f64>) -> Option<Point3<f64>> {
    b.faces().find_map(|(k, _)| match b.face(k)?.surface().ok()? {
        geom::Surface::Cone { frame, .. } => Some(frame.origin()),
        _ => None,
    })
}

/// One slender wall minted in two halves that share their middle ring.
#[test]
fn a_two_halves_of_one_wall() {
    let tol = Tol::witness();
    for (r, taper, h) in [
        (1.0, 0.0, 2.0), (10.0, 0.0, 10.0), (1.0, 0.1, 2.0), (1.0, 1e-2, 2.0), (1.0, 1e-3, 2.0), (1.0, 1e-4, 2.0),
        (10.0, 1e-3, 10.0), (10.0, 1e-4, 10.0), (100.0, 3e-4, 10.0),
    ] {
        let mid = r - 0.5 * taper;
        let (Some(lo), Some(hi)) = (frustum(r, 0.0, mid, 0.5 * h, tol), frustum(mid, 0.5 * h, r - taper, h, tol)) else { continue };
        let gap = match (apex(&lo), apex(&hi)) {
            (Some(p), Some(q)) => format!("{:.3e}", (p - q).norm()),
            _ => "no cone".into(),
        };
        let u = topo::union(&lo, &hi, tol);
        let told = match &u {
            Ok(res) => match res.body() {
                Some(b) => {
                    let cones = b.body.faces().filter(|(k, _)| matches!(
                        b.body.face(*k).unwrap().surface(), Ok(geom::Surface::Cone { .. }))).count();
                    format!("built, {} faces, {cones} conical", b.body.faces().count())
                }
                None => "empty".into(),
            },
            Err(e) => format!("REFUSED {}", short(format!("{e}"))),
        };
        println!("halves r={r} taper={taper} h={h}: apex off {:.3e}, two apexes part by {gap}: {told}", r * h / taper);
    }
}

/// A slender wall cut by a plane through its axis.
#[test]
fn b_halved_through_axis() {
    let tol = Tol::witness();
    for (r, taper, h) in [(100.0, 3e-4, 10.0), (1.0, 1e-3, 2.0), (10.0, 1e-4, 10.0), (0.5, 2e-3, 5.0)] {
        let Some(w) = frustum(r, 0.0, r - taper, h, tol) else { continue };
        let s = 2.0 * r + 1.0;
        for turn in [0.0f64, 0.3] {
            let half = brick::<f64>((0.0, s), (-1.0, h + 1.0), (-s, s), tol);
            let m = geom_core::RigidMotion::rotation(UnitVec3::exact_y(), turn).unwrap();
            let half = topo::transform_rigid(&half, &m).unwrap();
            let cut = topo::intersect(&w, &finished("half", half, tol), tol);
            println!("halved r={r} taper={taper} h={h} turn={turn}: {}", match cut {
                Ok(c) => format!("built {}", c.body().is_some()),
                Err(e) => format!("REFUSED {}", short(format!("{e}"))),
            });
        }
    }
}

/// A plane stated as the editor states it, at its foot from the world's
/// origin, cutting a brick near an edge of the box.
#[test]
fn c_split_at_the_foot() {
    let tol = Tol::witness();
    let b = finished("b", brick::<f64>((980.0, 990.0), (980.0, 990.0), (0.0, 1.0), tol), tol);
    for deg in [45.0f64, 30.0, 20.0] {
        let (s, c) = deg.to_radians().sin_cos();
        let n = Vec3::new(c, s, 0.0);
        let through = Point3::new(985.0, 985.0, 0.0);
        let foot = Point3::origin() + n * (through - Point3::origin()).dot(n);
        for (what, o) in [("foot of the world's origin", foot), ("a point of the piece", through)] {
            let p = topo::test_support::split_plane(o, n, tol);
            println!("split at {deg} deg, origin {what} ({:.0}, {:.0}): {}", o.x, o.y, match topo::split(&b, &p, tol) {
                Ok(_) => "built".into(),
                Err(e) => format!("REFUSED {}", short(format!("{e}"))),
            });
        }
    }
}

/// A slab whose caps are stored at the sketch's origin, 900 m off it, moved
/// across the box.
#[test]
fn d_moved_off_its_sketch() {
    let tol = Tol::witness();
    let lp = profile::test_support::bulge_loop(vec![
        (Point2::new(900.0, 0.0), 0.0), (Point2::new(901.0, 0.0), 0.0),
        (Point2::new(901.0, 1.0), 0.0), (Point2::new(900.0, 1.0), 0.0),
    ]);
    let pf = profile::Profile::new(profile::SketchPlane::xy(), vec![lp]).validate(tol).unwrap();
    let e = sweep::extrude(&pf, sweep::Extrusion::Distance { depth: 1.0, side: sweep::ExtrudeSide::Along }, tol).unwrap();
    let body = e.body.into_body();
    for (k, _) in body.faces() {
        if let Ok(geom::Surface::Plane { frame }) = body.face(k).unwrap().surface() {
            println!("  extruded plane stored at {:?}", frame.origin());
        }
    }
    for dx in [0.0, -200.0, -1800.0] {
        let moved = topo::transform_rigid(&body, &geom_core::test_support::rigid(
            &Affine3::translation(Vec3::new(dx, 0.0, 0.0)), tol)).unwrap();
        println!("moved {dx}: {}", short(format!("{:?}", topo::validate_geometric(&moved, tol))));
    }
}
