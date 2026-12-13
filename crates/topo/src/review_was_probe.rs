//! REVIEW PROBE (widths-as-signs): narrow faces built as prisms, each
//! asked tier 3 and the embedding door; prints one line per body and
//! scalar. `cargo nextest run -p topo review_was_probe --no-capture`.
#![allow(clippy::expect_used, clippy::print_stdout, clippy::type_complexity)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::prism;
use geom_core::{Band, Tol};

fn tol() -> Tol {
    Tol::witness()
}

fn turned(p: &[(f64, f64)], angle: f64, (tx, ty): (f64, f64), mirror: bool) -> Vec<(f64, f64)> {
    let (c, s) = (angle.cos(), angle.sin());
    let mut out: Vec<(f64, f64)> = p
        .iter()
        .map(|&(x, y)| {
            let y = if mirror { -y } else { y };
            (c * x - s * y + tx, s * x + c * y + ty)
        })
        .collect();
    if mirror {
        out.reverse();
    }
    out
}

fn bodies() -> Vec<(String, Vec<(f64, f64)>)> {
    let band = Band::linear(tol()).expect("band");
    let (z, k) = (band.zero(), band.escalate());
    let h = 1e-2;
    let mut v: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    for l in [1e-2, 1.0, 100.0] {
        for (wn, w) in [("1.1K", 1.1 * k), ("2K", 2.0 * k), ("20K", 20.0 * k)] {
            v.push((format!("sliver L{l:e} w{wn}"), vec![(0.0, 0.0), (l, 0.0), (l, w)]));
        }
    }
    for (wn, w) in [("0.5z", 0.5 * z), ("3z", 3.0 * z), ("0.5K", 0.5 * k), ("2K", 2.0 * k), ("20K", 20.0 * k)] {
        // a tongue: long sides `w` apart, its end cut shallow so no edge is short
        let (l, c) = (1e-2, 2e-3);
        v.push((
            format!("tongue w{wn}"),
            vec![
                (0.0, 0.0),
                (l, 0.0),
                (l, -h),
                (l + 2.0 * h, -h),
                (l + 2.0 * h, h),
                (l, h),
                (l, w),
                (c, w),
            ],
        ));
        // a V slit cut into a box, mouth `w` wide, no edge across the mouth
        v.push((
            format!("slit w{wn}"),
            vec![
                (0.0, -h),
                (2.0 * h, -h),
                (2.0 * h, h),
                (0.0, h),
                (0.0, w),
                (h, 0.5 * w),
                (0.0, 0.0),
            ],
        ));
        // a parallel slot: walls `w` apart over a length, ends shallow
        v.push((
            format!("slot w{wn}"),
            vec![
                (0.0, -h),
                (2.0 * h, -h),
                (2.0 * h, h),
                (0.0, h),
                (0.0, w),
                (h, w),
                (h + 2e-3, 0.0),
                (0.0, 0.0),
            ],
        ));
        v.push((
            format!("dip w{wn}"),
            vec![(0.0, 0.0), (2.0 * h, 0.0), (2.0 * h, h), (h, w), (0.0, h)],
        ));
        v.push((
            format!("spike w{wn}"),
            vec![
                (0.0, 0.0),
                (h, 0.0),
                (h, -h),
                (3.0 * h, -h),
                (3.0 * h, h),
                (h, h),
                (h, w),
            ],
        ));
    }
    let base = v.clone();
    for (name, p) in &base {
        v.push((format!("{name} turned"), turned(p, 0.3, (37.1, -12.3), false)));
        v.push((format!("{name} mirrored-turned"), turned(p, -1.1, (-3.7, 5.9), true)));
    }
    v
}

fn ask<T>(name: &str, scalar: &str, profile: &[(f64, f64)])
where
    T: geom_core::Decide
        + geom_core::Certifies
        + geom_core::CertifiedBounds
        + crate::props::AtRestPolicy
        + geom_brep::ScalarLanes,
{
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| prism::<T>(profile, 1e-2, tol())));
    let Ok(p) = built else {
        println!("PROBE | {name} | {scalar} | builder-panic");
        return;
    };
    let band = Band::linear(tol()).expect("band");
    match crate::geometric(&p.body, tol()) {
        Err(findings) => {
            let mut kinds: Vec<String> = findings
                .iter()
                .map(|f| format!("{f:?}").split([' ', '{', '(']).next().unwrap_or("").to_owned())
                .collect();
            kinds.sort();
            kinds.dedup();
            println!("PROBE | {name} | {scalar} | tier3 {kinds:?}");
        }
        Ok(g) => {
            let report = embedded(
                &g,
                p.body.faces().map(|(k, _)| k).collect(),
                band,
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            );
            let v = match &report.verdict {
                Embedding::Embedded => "EMBEDDED".to_owned(),
                Embedding::Crosses(c) => format!("Crosses d={:e}", c.distance),
                Embedding::Refused(r) => {
                    let s = format!("{r:?}");
                    format!("Refused {}", &s[..s.len().min(160)])
                }
            };
            println!("PROBE | {name} | {scalar} | {v} | {:?}", report.receipt);
        }
    }
}

#[test]
fn review_was_probe_narrow_faces() {
    let only = std::env::var("WAS_ONLY").unwrap_or_default();
    for (name, p) in bodies() {
        if !only.is_empty() && !name.contains(&only) {
            continue;
        }
        ask::<f64>(&name, "f64", &p);
        ask::<geom_core::interval::Interval>(&name, "Interval", &p);
    }
}

/// Bodies that are not valid by construction: a cap vertex through or on
/// the base (a self-crossing or pinched profile).
#[test]
fn review_was_probe_crossing() {
    let band = Band::linear(tol()).expect("band");
    let (z, k) = (band.zero(), band.escalate());
    let h = 1e-2;
    for (wn, w) in [
        ("0", 0.0),
        ("-1e-15", -1e-15),
        ("-1e-12", -1e-12),
        ("-0.5z", -0.5 * z),
        ("-3z", -3.0 * z),
        ("-2K", -2.0 * k),
        ("-20K", -20.0 * k),
        ("+1e-15", 1e-15),
        ("+1e-12", 1e-12),
    ] {
        let p = vec![(0.0, 0.0), (2.0 * h, 0.0), (2.0 * h, h), (h, w), (0.0, h)];
        for (tag, q) in [
            ("", p.clone()),
            (" turned", turned(&p, 0.3, (37.1, -12.3), false)),
            (" mirrored-turned", turned(&p, -1.1, (-3.7, 5.9), true)),
        ] {
            let name = format!("xdip w{wn}{tag}");
            ask::<f64>(&name, "f64", &q);
            ask::<geom_core::interval::Interval>(&name, "Interval", &q);
        }
    }
}
