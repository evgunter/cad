#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{OPS, combine, held};
use crate::a_round_wall_clear_of_a_leaned_one_combines::{Loop, solid};
use core::f64::consts::PI;

/// A disc of two arcs, its seams at `turn`.
fn disc(x: f64, y: f64, r: f64, turn: f64) -> Loop {
    let (s, c) = turn.sin_cos();
    vec![(x + r * c, y + r * s, 1.0), (x - r * c, y - r * s, 1.0)]
}

#[test]
fn zz_probe() {
    let lens = |d: f64| {
        if d >= 2.0 {
            0.0
        } else {
            2.0 * (d / 2.0).acos() - d / 2.0 * (4.0 - d * d).sqrt()
        }
    };
    for (what, l1, l2, z0) in [
        ("foot shared", [0.0, 0.0], [0.5, 0.0], 0.0),
        ("foot shared, turned", [0.0, 0.0], [0.3, 0.4], 0.0),
        ("through", [0.0, 0.0], [0.5, 0.0], -1.5),
        ("through, turned", [0.0, 0.0], [0.3, 0.4], -1.5),
        ("both leaned", [-0.3, 0.2], [0.5, 0.1], -1.5),
        ("both leaned, foot", [-0.3, 0.2], [0.5, 0.1], 0.0),
    ] {
        for (t1, t2) in [(0.7, 1.1), (0.2, 2.0)] {
            let h = 2.0 - z0;
            let post = |l: [f64; 2], t| {
                solid::<f64>(
                    &[disc(l[0] * z0, l[1] * z0, 1.0, t)],
                    z0,
                    [l[0] * h, l[1] * h, h],
                )
            };
            let (a, b) = (post(l1, t1), post(l2, t2));
            let d = f64::hypot(l1[0] - l2[0], l1[1] - l2[1]);
            let n = 20_000;
            let shared: f64 = (0..n)
                .map(|k| lens(d * (z0 + h * (k as f64 + 0.5) / n as f64).abs()) * h / n as f64)
                .sum();
            let whole = PI * h;
            for (op, want) in [2.0 * whole - shared, shared, whole - shared, whole - shared]
                .into_iter()
                .enumerate()
            {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    match combine(op, &a, &b) {
                        Ok(g) => {
                            let v = held(what, g).volume.0;
                            format!("ok off {:.1e}", v - want)
                        }
                        Err(e) => format!("{e:?}").chars().take(260).collect::<String>(),
                    }
                }));
                println!(
                    "PROBE {what} seams {t1} {t2} {}: {}",
                    OPS[op],
                    r.unwrap_or_else(|p| format!(
                        "PANIC {}",
                        p.downcast_ref::<String>()
                            .map(|s| s.chars().take(200).collect::<String>())
                            .unwrap_or_default()
                    ))
                );
            }
        }
    }
}

/// Two round rods mitred at the plane that bisects them, on its one side.
#[test]
fn zz_round_foot() {
    use geom_core::Vec3;
    let tol = crate::a_plane_splits_a_leaned_wall::tol();
    let half = 0.4f64;
    let rod = |sign: f64, turn: f64| {
        let r = crate::common::germ_pair::spin(&crate::common::germ_pair::cyl(1.0, 4.0), Vec3::unit_z(), turn);
        let r = crate::common::germ_pair::spin(&r, Vec3::unit_y(), sign * half);
        let r = sweep::test_support::finished("r", r, tol);
        let b = sweep::test_support::finished("b", sweep::test_support::brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.0, 2.0), tol), tol);
        match topo::intersect(&r, &b, tol) { Ok(topo::BooleanResult::Body(b)) => b.body, other => panic!("{other:?}") }
    };
    for (t1, t2) in [(0.7, 1.1), (0.0, 0.0)] {
        let (a, b) = (rod(1.0, t1), rod(-1.0, t2));
        for op in 0..4 {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match combine(op, &a, &b) {
                Ok(g) => format!("ok {:?}", held("round", g).volume),
                Err(e) => format!("{e:?}").chars().take(260).collect::<String>(),
            }));
            println!("ROUND seams {t1} {t2} {}: {}", OPS[op], r.unwrap_or("PANIC".into()));
        }
    }
}
