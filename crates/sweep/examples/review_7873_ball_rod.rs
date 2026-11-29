//! Review probe for PR 7873: the unit ball ∪ / ∩ / − the rod of
//! `the_door_reads_seam_regions_as_tier_3_does.rs` (and the turned rod),
//! wall time per op and the measured volume's enclosure bits, for a
//! main/head diff. `cargo run -p sweep --release --features test-support
//! --example review_7873_ball_rod [reps]`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Instant;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::{at_rest, ball_poled, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;

fn cyl(cx: f64, cy: f64, r: f64, z0: f64, z1: f64) -> Body<f64> {
    let tol = Tol::witness();
    let lp = profile::circle(Point2::new(cx, cy), r, tol).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let profile = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    extrude(&profile, Extrusion::Distance { depth: z1 - z0, side: ExtrudeSide::Along }, tol)
        .unwrap()
        .body
        .into_body()
}

fn main() {
    let tol = Tol::witness();
    let only: Option<String> = std::env::args().nth(1);
    let v = Vec3::new;
    let unit = finished("a", ball_poled(1.0, v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), tol), tol);
    let rod = at_rest(&cyl(0.1, 0.0, 0.3, -2.0, 2.0), tol);
    let rodx = at_rest(
        &topo::transform_rigid(
            &cyl(0.0, 0.1, 0.25, -2.0, 2.0),
            &geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), 0.7),
                tol,
            ),
        )
        .unwrap(),
        tol,
    );
    let b = |x: f64| format!("{:016x}", x.to_bits());
    for (bn, rb) in [("rod", &rod), ("rodx", &rodx)] {
        for op in ["u", "i", "a-b"] {
            let tag = format!("{bn} {op}");
            if only.as_deref().is_some_and(|o| o != tag) {
                continue;
            }
            let t = Instant::now();
            let r = match op {
                "u" => topo::boolean::union(&unit, rb, tol),
                "i" => topo::boolean::intersect(&unit, rb, tol),
                _ => topo::boolean::subtract(&unit, rb, tol),
            };
            let op_s = t.elapsed().as_secs_f64();
            let Some(body) = r.ok().and_then(|r| r.body().map(|b| b.body.clone())) else {
                println!("BALLROD {tag}: op {op_s:.2} s, no body");
                continue;
            };
            let t = Instant::now();
            let m = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol));
            let ms = t.elapsed().as_secs_f64();
            match m {
                Ok(m) => {
                    let e = m.enclosure.enclosure();
                    println!(
                        "BALLROD {tag}: op {op_s:.2} s, measure {ms:.3} s, V [{} {}] A {}",
                        b(e.volume_lo), b(e.volume_hi), b(e.surface_area)
                    );
                }
                Err(e) => println!("BALLROD {tag}: op {op_s:.2} s, measure {ms:.3} s, ERR {e:?}"),
            }
        }
    }
}
