//! Review probe: `cone_apex_plane` at `Interval`, narrow and wide cones,
//! the germ a common ruling held to several widths. Prints a table.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use super::*;
use geom_core::Interval;

fn cone(axis: Vec3<f64>, h: f64) -> geom::Surface<Interval> {
    geom::Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), axis, Vec3::new(0.0, 0.0, 1.0)),
        half_angle: geom::HalfAngle::fixture(h),
    }
    .map_scalar(geom_core::lift::Stated(|x: f64| {
        Interval::from_bounds(x, x)
    }))
}

pub(super) fn table() -> Vec<String> {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let t = 1e-3f64;
    let (a1, a2) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(t.sin(), t.cos(), 0.0));
    let mut out = Vec::new();
    for off in [1.56, 1e-2, 1e-4, 1e-6, 1e-8, 1e-10, 1e-12, 1e-14, 4e-16] {
        let h = core::f64::consts::FRAC_PI_2 - off;
        // A common unit ruling: c along the axes' bisector, the rest along z.
        let b = (a1 + a2).normalize();
        let c = h.cos() / (t / 2.0).cos();
        let r = b * c + Vec3::new(0.0, 0.0, 1.0) * (1.0 - c * c).sqrt();
        for w in [0.0, 1e-15, 1e-12, 1e-9] {
            let g = r.map(|x| Interval::from_bounds(x - w, x + w));
            let reach = geom_brep::ExtentBall::fixture(
                Point3::origin().map(|x: f64| Interval::from_bounds(x, x)),
                Interval::from_bounds(1.0, 1.0),
            );
            let (fa, fb) = (FaceKey::default(), FaceKey::default());
            let got = cone_apex_plane((fa, &cone(a1, h)), (fb, &cone(a2, h)), g, reach, band);
            let what = match &got {
                Ok(_) => "Ok".to_owned(),
                Err(e) => {
                    let s = format!("{e:?}");
                    s.chars().take(110).collect()
                }
            };
            out.push(format!("pi/2-h={off:e} cos={:e} w={w:e}: {what}", h.cos()));
        }
    }
    out
}

#[test]
fn rv_cone_apex_plane_at_interval_table() {
    for line in table() {
        println!("RVCONE {line}");
    }
}
