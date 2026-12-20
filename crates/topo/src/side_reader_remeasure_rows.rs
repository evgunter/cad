//! Measurement rows: BOXFINISH's open P1 rows re-taken after the read
//! door and the reader door. They print and assert nothing; run with
//! `cargo nextest run -p topo -E 'test(/::remeasure::/)' --run-ignored all --no-capture`.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use super::super::*;
use super::*;

/// A face's label by its stated plane normal's middle.
fn label<T: Decide + geom_core::Bounds>(body: &Body<T>, face: FaceKey) -> String {
    let Some(plane) = crate::face_normal::face_plane(body, face) else {
        return format!("{face:?}");
    };
    let n = plane.normal.map(|x| {
        let (lo, hi) = (geom_core::Bounds::lo(x), geom_core::Bounds::hi(x));
        0.5 * (lo + hi)
    });
    let name = if n.z > 0.5 {
        "top"
    } else if n.z < -0.5 {
        "bottom"
    } else {
        "wall"
    };
    format!("{name}({:.2},{:.2},{:.2})", n.x, n.y, n.z)
}

fn short(s: &str) -> String {
    s.chars().take(1400).collect()
}

fn print_aims(what: &str, body: &Body<Boxed>, band: Band) {
    let labels: std::collections::BTreeMap<String, String> = body
        .faces()
        .map(|(f, _)| (format!("{f:?}"), label(body, f)))
        .collect();
    for r in each_aim_report(body, band) {
        let key = r.split(':').next().unwrap_or("").to_owned();
        let l = labels.get(&key).cloned().unwrap_or_default();
        println!("REMEASURE {what} | {l} | {}", short(&r));
    }
    println!(
        "REMEASURE {what} | reader | {}",
        short(&format!("{:?}", aimed_rays_report(body, band)))
    );
}

const HALVES: [f64; 15] = [
    0.025, 0.04, 0.05, 0.06, 0.09, 0.1, 0.12, 0.15, 0.2, 0.25, 0.3, 0.45, 0.46, 0.5, 0.6,
];

/// Rows 1 and 2: each aim of the lined brick (the door's way of stating
/// lines) and of the tilted bricks, per face, over widening boxes.
#[test]
#[ignore = "measurement: cargo nextest run -p topo -E 'test(/::remeasure::/)' --run-ignored all --no-capture"]
fn remeasure_each_aim_per_face() {
    for half in HALVES {
        over_lined(half, |b, band| {
            print_aims(&format!("lined ±{half}"), b, band)
        });
    }
    for tilt in TILTS {
        for half in [0.01, 0.025, 0.05, 0.1, 0.25, 0.45] {
            over_tilted(half, tilt, false, |b, band| {
                print_aims(&format!("tilt {tilt:?} ±{half}"), b, band);
            });
        }
    }
}

/// Row 5: tier 3′'s census by itself on each body, no contact records.
#[test]
#[ignore = "measurement: cargo nextest run -p topo -E 'test(/::remeasure::/)' --run-ignored all --no-capture"]
fn remeasure_census_by_itself() {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for (name, kind) in [
        ("brick", 0),
        ("lined", 1),
        ("tilt(0.3,0.2)", 2),
        ("tilt(-0.45,0.6)", 3),
    ] {
        for w in [0.0, 0.05, 0.1, 0.25, 0.45] {
            let (_, counts) = geom_core::sym::with_session(budget, || {
                let top = Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id("remeasure_top")),
                    Interval::from_bounds(1.0 - w, 1.0 + w),
                    1.0 - w,
                    1.0 + w,
                );
                let body = match kind {
                    0 => brick_at(top, Boxed::from_f64(1.0), false, tol),
                    1 => lined_brick(top, tol),
                    2 => tilted(top, TILTS[1], false, tol),
                    _ => tilted(top, TILTS[2], false, tol),
                };
                let band = Band::linear(tol).expect("the witness band");
                let errors = crate::census::census_and_certify(
                    &body,
                    &crate::boolean::ContactRecords::default(),
                    band,
                    tol,
                    None,
                );
                println!("REMEASURE census {name} ±{w} | {} findings", errors.len());
                for e in errors {
                    println!(
                        "REMEASURE census {name} ±{w} | {}",
                        short(&format!("{e:?}"))
                    );
                }
            });
            println!("REMEASURE census {name} ±{w} | counts {counts:?}");
        }
    }
}
