//! Review probe: the door's and the union's answers by pose, one line each.
use core::f64::consts::PI;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::AtRestBody;

fn p(x: f64, y: f64, b: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), b)
}
fn q() -> f64 {
    (PI / 8.0).tan()
}
fn rev(what: &str, v: Vec<(Point2<f64>, f64)>, r: Revolution<f64>) -> AtRestBody<f64> {
    finished(what, revolved_about_y(v, r, Tol::witness()), Tol::witness())
}
fn moved(b: &AtRestBody<f64>, m: &Affine3<f64>) -> Option<AtRestBody<f64>> {
    let tol = Tol::witness();
    let r = topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol)).ok()?;
    Some(finished("moved", r, tol))
}
struct L(u64);
impl L {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64) / ((1u64 << 31) as f64)
    }
}

#[test]
fn zz_rev_poses() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let n: usize = std::env::var("ZZ_N").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    let part: u64 = std::env::var("ZZ_PART").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let unions = std::env::var("ZZ_UNION").is_ok();
    let mut d = L(77 + 1000 * part);
    for _ in 0..8 {
        d.u();
    }
    for i in 0..n {
        let r = [1.0, 0.02, 30.0][i % 3];
        let kind = (i / 3) % 4;
        // Sized in zeros: radius, shift, lean, spin.
        let lim = [0.0, 0.5, 0.95][(d.u() * 3.0) as usize % 3];
        let mut s = || (2.0 * d.u() - 1.0) * lim;
        let (dr, dx, dy, dz, lx, lz) = (s(), 0.7 * s(), s(), 0.7 * s(), s(), s());
        let spin_kind = (d.u() * 6.0) as usize % 6;
        let spin = match spin_kind {
            0 => 0.0,
            1 => (2.0 * d.u() - 1.0) * 0.95 * z / r,
            2 => (1.5 + 8.0 * d.u()) * z / r,
            3 => 40.0 * z / r,
            _ => d.u() * 6.28,
        };
        let rb = r + dr * z;
        let rod = rev(
            "rod",
            vec![p(0.0, -2.0 * r, 0.0), p(r, -2.0 * r, 0.0), p(r, 0.0, 0.0), p(0.0, 0.0, 0.0)],
            Revolution::Full,
        );
        let ball = vec![p(0.0, 0.0, 0.0), p(rb, 0.0, q()), p(0.0, rb, 0.0)];
        let bowl = vec![p(0.0, -rb, q()), p(rb, 0.0, 0.0), p(0.0, 0.0, 0.0)];
        let top = match kind {
            0 | 2 if std::env::var("ZZ_BOWL").is_ok() => rev("bowl", bowl, Revolution::Full),
            1 if std::env::var("ZZ_BOWL").is_ok() => rev("bowl", bowl, Revolution::Partial(PI / 2.0)),
            _ if std::env::var("ZZ_BOWL").is_ok() => rev("bowl", bowl, Revolution::Partial(1.6 * PI)),
            0 => rev("ball", ball, Revolution::Full),
            1 => rev("quarter", ball, Revolution::Partial(PI / 2.0)),
            2 => rev(
                "bell",
                vec![p(0.0, 0.0, 0.0), p(rb, 0.0, -q()), p(1.5 * rb, 0.5 * rb, 0.0), p(0.0, 0.5 * rb, 0.0)],
                Revolution::Full,
            ),
            _ => rev("most", ball, Revolution::Partial(1.6 * PI)),
        };
        let o = Point3::origin();
        let ms = [
            Affine3::rotation_about_axis(o, Vec3::unit_y(), spin),
            Affine3::rotation_about_axis(o, Vec3::unit_x(), 0.7 * lx * z / r),
            Affine3::rotation_about_axis(o, Vec3::unit_z(), 0.7 * lz * z / r),
            Affine3::translation(Vec3::new(dx * z, dy * z, dz * z)),
        ];
        let mut t = Some(top);
        for m in &ms {
            t = t.and_then(|b| moved(&b, m));
        }
        let Some(top) = t else {
            println!("POSE {part}.{i} nomove");
            continue;
        };
        let mut line = format!("r={r} kind={kind} lim={lim} spin={spin_kind}");
        if let Ok(only) = std::env::var("ZZ_ONLY") {
            if only.split(',').any(|k| k == i.to_string()) {
                for (what, x, y) in [("rod,top", &rod, &top), ("top,rod", &top, &rod)] {
                    for (op, got) in [
                        ("sub", topo::subtract(x, y, tol)),
                        ("int", topo::intersect(x, y, tol)),
                        ("uni", topo::union(x, y, tol)),
                    ] {
                        let said = match got {
                            Ok(topo::BooleanResult::Body(b)) => { let v = topo::test_support::pinned_volume("v", &b.body, tol).volume; format!("built F{} volume {v} over r^3 pi {}", b.body.face_views().count(), v / (PI * r * r * r)) },
                            Ok(_) => "empty".into(),
                            Err(e) => format!("{:?} {:?}", e.kind(), e.escalated().map(|(_, g)| g.predicate)),
                        };
                        println!("OP {part}.{i} {what} {op} {said}");
                    }
                }
            }
            continue;
        }
        for (x, y) in [(&rod, &top), (&top, &rod)] {
            let door = topo::boolean::rim_door(x, y, tol);
            let mut names: Vec<_> = door.iter().map(|(k, a)| format!("{k:?}:{a:?}")).collect();
            names.sort();
            line += &format!(" | {}", names.join(","));
            if unions {
                line += &match topo::union(x, y, tol) {
                    Ok(topo::BooleanResult::Body(b)) => {
                        format!(" => built F{} V{}", b.body.face_views().count(), b.body.vertices().count())
                    }
                    Ok(_) => " => other".into(),
                    Err(e) => format!(
                        " => {:?} {:?}",
                        e.kind(),
                        e.escalated().map(|(_, g)| format!("{:?}", g.predicate))
                    ),
                };
            }
        }
        println!("POSE {part}.{i} {line}");
    }
}

/// Off the rim only: radially, along the axis, or both; every seam at one angle.
#[test]
fn zz_rev_off_only() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    for r in [0.02, 1.0, 30.0] {
        let rod = rev(
            "rod",
            vec![p(0.0, -2.0 * r, 0.0), p(r, -2.0 * r, 0.0), p(r, 0.0, 0.0), p(0.0, 0.0, 0.0)],
            Revolution::Full,
        );
        for dr in [-0.95, -0.7, 0.0, 0.7, 0.95] {
            for dy in [-0.95, -0.7, 0.0, 0.7, 0.95] {
                let rb = r + dr * z;
                let top = rev("ball", vec![p(0.0, 0.0, 0.0), p(rb, 0.0, q()), p(0.0, rb, 0.0)], Revolution::Full);
                let Some(top) = moved(&top, &Affine3::translation(Vec3::new(0.0, dy * z, 0.0))) else { continue };
                let mut line = String::new();
                for (x, y) in [(&rod, &top), (&top, &rod)] {
                    let d = topo::boolean::rim_door(x, y, tol);
                    let w: Vec<_> = d.iter().filter(|(k, _)| format!("{k:?}").contains("Sphere") && format!("{k:?}").contains("Cylinder")).map(|(_, d)| format!("{d:?}")).collect();
                    line += &format!(" {}", w.join(","));
                    for got in [topo::union(x, y, tol), topo::subtract(x, y, tol), topo::intersect(x, y, tol)] {
                        line += &match got {
                            Ok(topo::BooleanResult::Body(_)) => " built".to_string(),
                            Ok(_) => " empty".into(),
                            Err(e) => format!(" {:?}", e.escalated().and_then(|(_, g)| g.predicate).map_or(format!("{:?}", e.kind()), |p| format!("{p:?}"))),
                        };
                    }
                    line += " |";
                }
                println!("OFF r={r} dr={dr} dy={dy}{line}");
            }
        }
    }
}

#[test]
fn zz_unit() {
    let band = Band::linear(Tol::witness()).unwrap();
    for (r, a) in [([-0.5, 0.6], [0.0; 2]), ([-0.95, 0.95], [0.0; 2]), ([0.0; 2], [-0.95, 0.95]), ([-0.6, 0.6], [0.6, -0.6])] {
        println!("UNIT {r:?} {a:?} on, as points, nearest: {:?}", topo::boolean::zz_places(r, a, band));
    }
}
