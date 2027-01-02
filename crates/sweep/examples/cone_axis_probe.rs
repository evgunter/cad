//! A cone cut by a plane parallel to its axis and near it. `EPS` through
//! `CAD_TOLERANCE_EPS`; args: `size d [moved] [tilt]`, or none for the table.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, try_revolved_about_y_at};
use topo::AtRestBody;

fn askew() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.7, -0.4, 1.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.48, 0.6, 0.64), 0.83)
}

fn run(size: f64, d: f64, moved: bool, tilt: f64) {
    let tol = Tol::witness();
    let place = |b: topo::Body<f64>, by: Affine3<f64>| {
        topo::transform_rigid(&b, &geom_core::test_support::rigid(&by, tol)).unwrap()
    };
    let all = if moved { askew() } else { Affine3::identity() };
    let cone = try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(size, 0.0), 0.0),
            (Point2::new(0.0, size), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .unwrap();
    let cone = finished("cone", cone, tol);
    let cone = if moved {
        finished("cone", place((*cone).clone(), all), tol)
    } else {
        cone
    };
    let bx = finished(
        "box",
        brick::<f64>(
            (d, 2.0 * size),
            (-0.5 * size, 1.5 * size),
            (-2.0 * size, 2.0 * size),
            tol,
        ),
        tol,
    );
    let bx = if moved || tilt != 0.0 {
        let turn =
            Affine3::rotation_about_axis(Point3::new(d, size, 0.0), Vec3::new(0.0, 0.0, 1.0), tilt);
        finished("box", place((*bx).clone(), all * turn), tol)
    } else {
        bx
    };
    type Op = fn(
        &AtRestBody<f64>,
        &AtRestBody<f64>,
        Tol,
    ) -> Result<topo::BooleanResult<f64>, topo::BooleanError>;
    for (o, a, b) in [("cone,box", &cone, &bx), ("box,cone", &bx, &cone)] {
        for (n, f) in [
            ("U", topo::union as Op),
            ("I", topo::intersect),
            ("S", topo::subtract),
        ] {
            let t = std::time::Instant::now();
            let line = match f(a, b, tol) {
                Err(e) => format!(
                    "REFUSED {}",
                    format!("{e:?}").chars().take(300).collect::<String>()
                ),
                Ok(r) => match r.body() {
                    None => "empty".into(),
                    Some(bb) => {
                        let vol = topo::mass_properties(
                            &bb.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .map_or(f64::NAN, |m| m.enclosure.volume);
                        let g = topo::validate_geometric(&bb.body, tol).is_ok();
                        let p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol);
                        let p = match p {
                            Ok(()) => "reads".into(),
                            Err(v) => {
                                let mut s = format!("{} errors: ", v.len());
                                for e in
                                    v.iter()
                                        .take(if std::env::var("ALL").is_ok() { 99 } else { 1 })
                                {
                                    s += &format!("{e:?}").chars().take(400).collect::<String>();
                                }
                                s
                            }
                        };
                        format!("vol {vol:.6e} tier3 {g} 3' {p}")
                    }
                },
            };
            println!(
                "eps {:e} size {size:e} d {d:e} moved {moved} tilt {tilt:e} {o} {n}: {line} [{:?}]",
                tol.eps(),
                t.elapsed()
            );
        }
    }
}

fn main() {
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    if let [size, d, rest @ ..] = args.as_slice() {
        run(
            *size,
            *d,
            rest.first().is_some_and(|&m| m != 0.0),
            rest.get(1).copied().unwrap_or(0.0),
        );
        return;
    }
    let eps = Tol::witness().eps();
    let poses: &[(f64, f64)] = if eps > 1e-7 {
        &[(1.0, 1e-2), (1.0, 1e-3), (1.0, 1e-4), (1.0, 1e-5)]
    } else if eps > 1e-10 {
        &[
            (1.0, 1e-1),
            (1.0, 1e-2),
            (1.0, 1e-3),
            (1.0, 1e-4),
            (1.0, 1e-5),
            (1.0, 1e-6),
            (1.0, 1e-7),
            (1e-4, 1e-5),
            (1e-4, 1e-6),
            (1e-4, 1e-7),
        ]
    } else {
        &[
            (1.0, 1e-1),
            (1.0, 1e-2),
            (1.0, 1e-3),
            (1.0, 1e-5),
            (1.0, 1e-7),
        ]
    };
    for &(s, d) in poses {
        for m in [false, true] {
            run(s, d, m, 0.0);
        }
    }
}
