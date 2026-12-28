#[path = "a_ball_and_a_ring_cross_a_leaned_post.rs"]
mod a_ball_and_a_ring_cross_a_leaned_post;
#[path = "a_box_and_a_leaned_wall_combine_as_their_twins.rs"]
mod a_box_and_a_leaned_wall_combine_as_their_twins;
#[path = "a_plane_splits_a_leaned_wall.rs"]
mod a_plane_splits_a_leaned_wall;
#[path = "a_round_drill_crosses_a_leaned_post.rs"]
mod a_round_drill_crosses_a_leaned_post;
#[path = "a_round_wall_clear_of_a_leaned_one_combines.rs"]
mod a_round_wall_clear_of_a_leaned_one_combines;
#[path = "an_arc_extrudes_along_any_lean.rs"]
mod an_arc_extrudes_along_any_lean;
mod common;
#[path = "two_walls_leaned_one_way_combine.rs"]
mod two_walls_leaned_one_way_combine;

#[test]
fn rd_which_turns_cut_in() {
    use a_box_and_a_leaned_wall_combine_as_their_twins::{OPS, combine};
    use a_plane_splits_a_leaned_wall::{LEAN, tol};
    let (r, z) = (0.15, 0.5 * LEAN[2]);
    let (s, c) = 4.0_f64.sin_cos();
    let at = (LEAN[0] / LEAN[2] * z + c, LEAN[1] / LEAN[2] * z + s);
    for bored in [false, true] {
        let body = a_round_wall_clear_of_a_leaned_one_combines::leaned::<f64>(bored);
        for turn in 0..12_u8 {
            let (s, c) = (0.2 + core::f64::consts::PI / 6.0 * f64::from(turn)).sin_cos();
            let ball = sweep::test_support::finished(
                "b",
                sweep::test_support::ball_poled(
                    r,
                    geom_core::Vec3::new(at.0, at.1, z),
                    geom_core::Vec3::new(c, s, 0.3),
                    tol(),
                ),
                tol(),
            );
            for op in 0..1 {
                match combine(op, &body, &ball) {
                    Ok(_) => println!("bored {bored} turn {turn} {} ok", OPS[op]),
                    Err(e) => println!(
                        "bored {bored} turn {turn} {} REFUSED {}",
                        OPS[op],
                        format!("{e:?}").chars().take(100).collect::<String>()
                    ),
                }
            }
        }
    }
}

/// Poles all round: how often the ball is cut in, and what comes of it.
#[test]
fn rd_cut_in_rate() {
    use std::io::Write;
    let env = |k: &str, d: f64| {
        std::env::var(k)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(d)
    };
    let (r, lean, n, at, out) = (
        env("RB_R", 0.15),
        env("RB_LEAN", 1.0),
        env("RB_N", 40.0) as usize,
        env("RB_AT", 4.0),
        env("RB_OUT", 0.0),
    );
    use a_box_and_a_leaned_wall_combine_as_their_twins::combine;
    use a_plane_splits_a_leaned_wall::tol;
    use geom_core::{Point3, Vec3};
    let post = a_round_wall_clear_of_a_leaned_one_combines::solid::<f64>(
        &[a_round_wall_clear_of_a_leaned_one_combines::disc(
            0.0, 0.0, 1.0,
        )],
        0.0,
        [lean, 0.0, 2.0],
    );
    let c = Point3::new(
        0.5 * lean + (1.0 + out) * f64::cos(at),
        (1.0 + out) * f64::sin(at),
        1.0,
    );
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for k in 0..n {
        let z = 1.0 - 2.0 * (k as f64 + 0.5) / n as f64;
        let (s, co) = (2.399963 * k as f64).sin_cos();
        let q = (1.0 - z * z).sqrt();
        let pole = if env("RB_TAN", 0.0) == 1.0 {
            // square to the wall's normal at the ball's middle
            let nrm = Vec3::new(f64::cos(at), f64::sin(at), 0.0) * 2.0;
            let nrm = Vec3::new(nrm.x, nrm.y, -0.5 * lean * nrm.x).normalize();
            let u = Vec3::unit_z().cross(nrm).normalize();
            let w = nrm.cross(u);
            let a = core::f64::consts::TAU * (k as f64 + 0.3) / n as f64;
            u * a.cos() + w * a.sin()
        } else {
            Vec3::new(q * co, q * s, z)
        };
        let ball = sweep::test_support::finished(
            "b",
            sweep::test_support::ball_poled(r, Vec3::new(c.x, c.y, c.z), pole, tol()),
            tol(),
        );
        if env("RB_VOL", 0.0) == 1.0 {
            let n = 40_000;
            let lens1 = |d: f64, r: f64| -> f64 {
                if r <= 0.0 || d >= 1.0 + r {
                    return 0.0;
                }
                if d <= 1.0 - r {
                    return core::f64::consts::PI * r * r;
                }
                let (a, b) = (
                    ((d * d + r * r - 1.0) / (2.0 * d * r))
                        .clamp(-1.0, 1.0)
                        .acos(),
                    ((d * d + 1.0 - r * r) / (2.0 * d)).clamp(-1.0, 1.0).acos(),
                );
                r * r * (a - a.sin() * a.cos()) + b - b.sin() * b.cos()
            };
            let pi = core::f64::consts::PI;
            let meet: f64 = (0..n)
                .map(|k| {
                    let t = pi * (k as f64 + 0.5) / n as f64;
                    let h = c.z - r * t.cos();
                    lens1((c.x - 0.5 * lean * h).hypot(c.y), r * t.sin()) * r * t.sin() * pi
                        / n as f64
                })
                .sum();
            let (wv, whole) = (2.0 * pi, 4.0 / 3.0 * pi * r.powi(3));
            for (op, want) in [wv + whole - meet, meet, wv - meet, whole - meet]
                .into_iter()
                .enumerate()
            {
                match combine(op, &post, &ball) {
                    Ok(b) => {
                        let h = a_box_and_a_leaned_wall_combine_as_their_twins::held("mine", b);
                        println!("k {k} op {op} off {:.2e}", h.volume.0 - want);
                    }
                    Err(e) => println!(
                        "k {k} op {op} REFUSED {}",
                        format!("{e:?}").chars().take(100).collect::<String>()
                    ),
                }
            }
            continue;
        }
        let got = match combine(1, &post, &ball) {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("{e:?}").chars().take(170).collect(),
        };
        println!("k {k} {:.2} {:.2} {:.2}: {got}", pole.x, pole.y, pole.z);
        std::io::stdout().flush().ok();
        *seen.entry(got.chars().take(60).collect()).or_default() += 1;
    }
    for (k, v) in seen {
        println!("  {v} {k}");
    }
}
#[test]
fn rd_touch_turned() {
    use a_box_and_a_leaned_wall_combine_as_their_twins::{OPS, combine, held};
    use a_plane_splits_a_leaned_wall::LEAN;
    use a_round_wall_clear_of_a_leaned_one_combines::{disc, solid};
    let pi = core::f64::consts::PI;
    for v in [[0.0, 0.0, 1.0], LEAN] {
        for at in [0.0, 0.3, 1.0, 2.0, 4.0f64] {
            for (d, inside) in [(1.5, false), (0.5, true)] {
                for (z0, z1) in [(-0.5, 2.5), (0.6, 1.4)] {
                    let (r, share) = (
                        0.5,
                        if inside {
                            pi * 0.25 * (f64::min(z1, 2.0) - f64::max(z0, 0.0))
                        } else {
                            0.0
                        },
                    );
                    let along = |k: f64| [v[0] * k / v[2], v[1] * k / v[2], k];
                    let post = solid::<f64>(&[disc(0.0, 0.0, 1.0)], 0.0, along(2.0));
                    let b = along(z0);
                    let tool = solid::<f64>(
                        &[disc(d * at.cos() + b[0], d * at.sin() + b[1], r)],
                        z0,
                        along(z1 - z0),
                    );
                    let whole = pi * 0.25 * (z1 - z0);
                    for (op, want) in [
                        2.0 * pi + whole - share,
                        share,
                        2.0 * pi - share,
                        whole - share,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let what = format!(
                            "leaned {} at {at} inside {inside} {z0}..{z1} {}",
                            v[0] != 0.0,
                            OPS[op]
                        );
                        match combine(op, &post, &tool) {
                            Ok(b) => {
                                println!("OK {what} off {:.1e}", held(&what, b).volume.0 - want)
                            }
                            Err(e) => println!(
                                "REF {what} {}",
                                format!("{e:?}").chars().take(110).collect::<String>()
                            ),
                        }
                    }
                }
            }
        }
    }
}
