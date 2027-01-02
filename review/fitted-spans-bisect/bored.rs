//! Writes balls bored by a rod: args out_dir, then ball radius, rod radius, rod axis offset (x), tilt per body.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3}; use topo::BooleanResult;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tol::witness();
    for q in a[2..].iter() {
        let v: Vec<f64> = q.split(',').map(|x| x.parse().unwrap()).collect(); let (r, b, off, tilt) = (v[0], v[1], v[2], v[3]);
        let r1 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<String, String> {
            let ball = sweep::test_support::ball_poled_z(r, Vec3::new(0., 0., 0.), t);
            let rod = sweep::test_support::prism_at(vec![(Point2::new(off - b, 0.), 1.), (Point2::new(off + b, 0.), 1.)], -2. * r, 4. * r, t);
            let rod = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1., 0., 0.), tilt), t)).map_err(|e| format!("{e:?}"))?;
            let w = if v.len() > 4 { Affine3::translation(Vec3::new(v[8], v[9], v[10])) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(v[4], v[5], v[6]).normalize(), v[7]) } else { Affine3::identity() };
            let w = geom_core::test_support::rigid(&w, t); let ball = topo::transform_rigid(&ball, &w).map_err(|e| format!("{e:?}"))?; let rod = topo::transform_rigid(&rod, &w).map_err(|e| format!("{e:?}"))?;
            let s = sweep::test_support::finished("s", ball, t); let d = sweep::test_support::finished("d", rod, t);
            match topo::subtract(&s, &d, t) { Ok(BooleanResult::Body(x)) => { let text = step_export::step_string(&x.body, &step_export::StepOptions::default(), t).map_err(|e| format!("{e:?}"))?; std::fs::write(format!("{}/b{}.step", a[1], q.replace(',', "_")), text).unwrap(); Ok("written".into()) } Ok(_) => Err("not one".into()), Err(e) => Err(format!("{e:?}")) }
        }));
        println!("{q} {}", match r1 { Ok(Ok(x)) => x, Ok(Err(e)) => e.chars().take(200).collect(), Err(_) => "PANIC".into() });
    }
}
