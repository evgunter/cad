//! Review probe: covers at a dual against the f64 build's.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use geom::Surface;
use geom_core::{Band, Dual64, Point2, Real, Tol, Vec3};
use sweep::Revolution;
fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let pi = std::f64::consts::PI;
    let t8 = (pi / 8.0).tan();
    let shapes: Vec<(&str, Vec<((f64, f64), f64)>, Option<f64>)> = vec![
        ("ball", vec![((0.0, -1.0), 1.0), ((0.0, 1.0), 0.0)], None),
        (
            "pole wedge",
            vec![((0.0, -1.0), 1.0), ((0.0, 1.0), 0.0)],
            Some(1.1),
        ),
        (
            "cap",
            vec![((0.0, 0.0), 0.0), ((1.0, 0.0), t8), ((0.0, 1.0), 0.0)],
            None,
        ),
        (
            "cap wedge",
            vec![((0.0, 0.0), 0.0), ((1.0, 0.0), t8), ((0.0, 1.0), 0.0)],
            Some(2.0),
        ),
        ("lemon", vec![((0.0, -1.0), 0.4), ((0.0, 1.0), 0.0)], None),
        (
            "lemon wedge",
            vec![((0.0, -1.0), 0.4), ((0.0, 1.0), 0.0)],
            Some(1.1),
        ),
        (
            "dish",
            vec![
                ((0.0, -1.0), 0.0),
                ((2.0, -1.0), 0.0),
                ((2.0, 1.0), 0.0),
                ((0.8, 1.0), -0.25),
                ((0.0, 0.2), 0.0),
            ],
            None,
        ),
    ];
    let mut dirs = vec![];
    for i in -2..=2 {
        for j in -2..=2 {
            for k in -2..=2 {
                let d = Vec3::new(i as f64, j as f64, k as f64);
                if d.norm() > 0.0 {
                    dirs.push(d * (1.0 / d.norm()))
                }
            }
        }
    }
    for (n, p, turn) in shapes {
        // scaled by s, with tangent 1 on the scale
        let s = Dual64::new(1.0, 1.0);
        let vf = p
            .iter()
            .map(|&((x, y), b)| (Point2::new(x, y), b))
            .collect();
        let vd = p
            .iter()
            .map(|&((x, y), b)| {
                (
                    Point2::new(s * Dual64::from_f64(x), s * Dual64::from_f64(y)),
                    Dual64::from_f64(b),
                )
            })
            .collect();
        let bf = sweep::test_support::try_revolved_about_y_at::<f64>(
            vf,
            turn.map_or(Revolution::Full, Revolution::Partial),
            tol,
        )
        .unwrap();
        let bd = match sweep::test_support::try_revolved_about_y_at::<Dual64>(
            vd,
            turn.map_or(Revolution::Full, |t| {
                Revolution::Partial(Dual64::from_f64(t))
            }),
            tol,
        ) {
            Ok(b) => b,
            Err(e) => {
                println!("{n}: {e:?}");
                continue;
            }
        };
        for (f, _) in bf.faces() {
            if !matches!(
                bf.face_surface(f),
                Ok(Surface::Sphere { .. } | Surface::Spindle { .. })
            ) {
                continue;
            }
            let (cf, cd) = (
                topo::face_cover(&bf, f, band).unwrap(),
                topo::face_cover(&bd, f, band).unwrap(),
            );
            let (mut dv, mut bad, mut worst) = (0.0f64, 0, 0.0f64);
            for &d in &dirs {
                let (a, b) = (cf.support(d), cd.support(d.map(Dual64::from_f64)));
                dv = dv.max((a - b.value).abs());
                // the support scales with the body, so its tangent is its value, less the slack's
                if !b.deriv.is_finite() {
                    bad += 1
                } else {
                    worst = worst.max((b.deriv - b.value).abs());
                }
            }
            println!(
                "{n}: value gap {dv:e}, non-finite tangents {bad}, tangent off its scale law by {worst:e}"
            );
        }
    }
}
