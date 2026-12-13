//! REVIEW PROBE (PR 9120's review; not for merge as is): narrow faces
//! that might reach the certificate's leans, each printed with what
//! refuses it or that it reads `Embedded`. Asserts nothing; run with
//! `--no-capture` and read the `PROBE` lines. `WAS_MUTANT=all:lever`
//! restores main's levers at the nine sites.
#![allow(clippy::expect_used, clippy::print_stdout)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::prism;
use geom_core::{Band, Tol};

type Profile = Vec<(f64, f64)>;

fn turned(p: &Profile, angle: f64) -> Profile {
    let (s, c) = angle.sin_cos();
    p.iter().map(|&(x, y)| (c * x - s * y, s * x + c * y)).collect()
}

/// Mirrored in `x`, the winding kept counterclockwise.
fn mirrored(p: &Profile) -> Profile {
    p.iter().rev().map(|&(x, y)| (-x, y)).collect()
}

fn profiles(w: f64) -> Vec<(&'static str, Profile)> {
    let mut out: Vec<(&'static str, Profile)> = vec![
        ("sliver_triangle_L1e-2", vec![(0.0, 0.0), (1e-2, 0.0), (1e-2, w)]),
        ("sliver_triangle_L1", vec![(0.0, 0.0), (1.0, 0.0), (1.0, w)]),
        ("isosceles_sliver_L1e-2", vec![(0.0, 0.0), (1e-2, -0.5 * w), (1e-2, 0.5 * w)]),
        (
            "slanted_strip",
            vec![(0.0, 0.0), (1e-2, 0.0), (1e-2 + 1e-3, w), (1e-3, w)],
        ),
        (
            "steep_slanted_strip",
            vec![(0.0, 0.0), (1e-2, 0.0), (1e-2 + 1e-6, w), (1e-6, w)],
        ),
        (
            "dip_to_base",
            vec![(0.0, 0.0), (2e-2, 0.0), (2e-2, 1e-2), (1e-2, w), (0.0, 1e-2)],
        ),
        (
            "spike_into_box",
            vec![
                (0.0, 0.0),
                (1e-2, 0.0),
                (1e-2, -1e-2),
                (3e-2, -1e-2),
                (3e-2, 1e-2),
                (1e-2, 1e-2),
                (1e-2, w),
            ],
        ),
        (
            "spike_out_of_box",
            vec![
                (0.0, 0.0),
                (2e-2, 0.0),
                (2e-2, 1e-2),
                (1e-2 + w, 1e-2),
                (1e-2 + 1e-3, 2e-2),
                (1e-2, 1e-2),
                (0.0, 1e-2),
            ],
        ),
        (
            "slit_into_box",
            vec![
                (0.0, 0.0),
                (2e-2, 0.0),
                (2e-2, 1e-2),
                (1e-2 + w, 1e-2),
                (1e-2 + 1e-3, 2e-3),
                (1e-2, 1e-2),
                (0.0, 1e-2),
            ],
        ),
    ];
    let base = out.clone();
    for (name, p) in &base {
        let t: &'static str = Box::leak(format!("{name}/turned").into_boxed_str());
        out.push((t, turned(p, 0.3)));
        let m: &'static str = Box::leak(format!("{name}/mirrored").into_boxed_str());
        out.push((m, mirrored(p)));
        let tm: &'static str = Box::leak(format!("{name}/mirrored+turned").into_boxed_str());
        out.push((tm, turned(&mirrored(p), -1.1)));
    }
    out
}

fn short(s: String) -> String {
    let s = s.replace('\n', " ");
    s.chars().take(260).collect()
}

macro_rules! outcome_at {
    ($t:ty, $profile:expr, $height:expr) => {{
        let profile: Profile = $profile;
        let height: f64 = $height;
        let r = std::panic::catch_unwind(move || {
            let tol = Tol::witness();
            let p = prism::<$t>(&profile, height, tol);
            match crate::geometric(&p.body, tol) {
                Err(findings) => {
                    let kinds: Vec<String> = findings
                        .iter()
                        .map(|f| {
                            let d = format!("{f:?}");
                            d.split(|c: char| !c.is_alphanumeric())
                                .next()
                                .unwrap_or("")
                                .to_string()
                        })
                        .collect();
                    format!("TIER3 {kinds:?}")
                }
                Ok(geometric) => {
                    let band = Band::linear(tol).expect("band");
                    let report = embedded(
                        &geometric,
                        p.body.faces().map(|(k, _)| k).collect(),
                        band,
                        Budgets {
                            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                            max_cell_pairs: 65_536,
                        },
                    );
                    match &report.verdict {
                        Embedding::Embedded => "EMBEDDED".to_string(),
                        v => format!("DOOR {}", short(format!("{v:?}"))),
                    }
                }
            }
        });
        match r {
            Ok(s) => s,
            Err(e) => {
                let m = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                format!("BUILDER {}", short(m))
            }
        }
    }};
}

#[test]
fn review_probe_narrow_faces() {
    let band = Band::linear(Tol::witness()).expect("band");
    let (eps, k) = (band.zero(), band.escalate());
    std::panic::set_hook(Box::new(|_| {}));
    for (label, w) in [
        ("0.5eps", 0.5 * eps),
        ("3eps", 3.0 * eps),
        ("0.7K", 0.7 * k),
        ("1.2K", 1.2 * k),
        ("1.9K", 1.9 * k),
        ("3K", 3.0 * k),
        ("30K", 30.0 * k),
    ] {
        let wanted = std::env::var("REVIEW_W").unwrap_or_default();
        if !wanted.is_empty() && !wanted.split(',').any(|x| x == label) {
            continue;
        }
        let base_only = std::env::var("REVIEW_BASE_ONLY").is_ok();
        for (name, p) in profiles(w) {
            if base_only && name.contains('/') && !name.contains("mirrored+turned") {
                continue;
            }
            for height in [1e-2] {
                let f = outcome_at!(f64, p.clone(), height);
                let i = outcome_at!(geom_core::interval::Interval, p.clone(), height);
                println!("PROBE {name} w={label} mutant={:?}\n    f64: {f}\n    Interval: {i}", crate::injective::review_mutant());
            }
        }
    }
}
