//! Draws cones with a cross hole and writes each: args out_dir first count. A cone of
//! radius 1 and height 3 turned off the axes, a cylinder through it; `.seam` in the
//! name's log line says how far the hole's axis passes from the cone's seam plane.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, prism_at, revolved_about_y};
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn v(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)); if v.norm() < 1. && v.norm() > 0.1 { return v.normalize(); } } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tol::witness();
    let (first, count): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    for id in first..first + count {
        let mut r = R(id.wrapping_mul(0x51_7cc1_b727) ^ 0xC0E);
        // Where about the cone's axis the hole points: half the draw across the seam.
        let over = id % 2 == 0;
        let rad = r.r(0.05, 0.2); let high = r.r(0.4, 2.0); let wide = 1. - high / 3.;
        let azim = if over { r.r(-0.6, 0.6) * (rad / wide).min(1.) } else { r.r(0.6, 2.5) };
        let (lean, off) = (r.r(-0.3, 0.3), r.r(-0.3, 0.3) * rad);
        let spin = r.r(0., 6.28);
        let (wx, wn, wm) = (r.v(), r.r(0.2, 2.9), r.v() * 0.5);
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<String, String> {
            let rigid = |m: &Affine3<f64>| geom_core::test_support::rigid(m, t);
            let cone = revolved_about_y(vec![(Point2::new(0., 0.), 0.), (Point2::new(1., 0.), 0.), (Point2::new(0., 3.), 0.)], sweep::Revolution::Full, t);
            let rod = if std::env::var("HALVES").is_ok() { prism_at(vec![(Point2::new(-rad, 0.), 1.), (Point2::new(rad, 0.), 1.)], -3., 6., t) }
                // One wall with one seam, its axis turned from y to z; `spin` places the seam about the hole.
                else { let b = revolved_about_y(vec![(Point2::new(0., -3.), 0.), (Point2::new(rad, -3.), 0.), (Point2::new(rad, 3.), 0.), (Point2::new(0., 3.), 0.)], sweep::Revolution::Full, t);
                    topo::transform_rigid(&b, &rigid(&(Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), std::f64::consts::FRAC_PI_2) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), spin)))).map_err(|e| format!("{e:?}"))? };
            // The rod along z, leant, then turned about y so that it points at `azim` from +x.
            let m = Affine3::translation(Vec3::new(0., high, 0.)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), std::f64::consts::FRAC_PI_2 - azim) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), lean) * Affine3::translation(Vec3::new(off, 0., 0.));
            let world = Affine3::translation(wm) * Affine3::rotation_about_axis(Point3::origin(), wx, wn);
            let c = topo::transform_rigid(&cone, &rigid(&world)).map_err(|e| format!("{e:?}"))?;
            let d = topo::transform_rigid(&rod, &rigid(&(world * m))).map_err(|e| format!("{e:?}"))?;
            match topo::subtract(&finished("c", c, t), &finished("d", d, t), t) {
                Ok(topo::BooleanResult::Body(x)) => {
                    let text = step_export::step_string(&x.body, &step_export::StepOptions::default(), t).map_err(|e| format!("{e:?}"))?;
                    std::fs::write(format!("{}/c{id}.step", a[1]), text).unwrap();
                    Ok(format!("{}v{}e{}f", x.body.vertices().count(), x.body.edges().count(), x.body.faces().count())) }
                Ok(_) => Err("not one body".into()), Err(e) => Err(format!("{e:?}")) }
        }));
        println!("c{id} over={over} rad={rad:.3} high={high:.2} azim={azim:.3} lean={lean:.2} spin={spin:.2} {}", match res { Ok(Ok(x)) => x, Ok(Err(e)) => format!("REFUSED {}", e.chars().take(160).collect::<String>()), Err(_) => "PANIC".into() });
    }
}
