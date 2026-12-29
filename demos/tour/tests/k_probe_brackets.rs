//! The demo K sweep (`demo-tour k-probe`) at each tolerance row: it
//! exits 0, every volume it reads is an honest enclosure, the lily's
//! swept leaves' enclosures hold their closed-form volume to rounding
//! ([`ROUNDING`]), and the bodies it reads as a BRACKET
//! are exactly the ones listed per ε.
//!
//! A body comes back as a bracket when its gate certified the sign and
//! a face's quadrature lane stops (its floor or its budget) short of
//! the reporting target `1024·ε`. At 1e-9 and 1e-6 no body is
//! bracketed: the long lofted leaf `lily_leaf_a` was until PR 6092
//! (QUAD's round-zero schedules per knot span), whose per-span cells
//! narrow its enclosure (width 6.55e-6 to 2.26e-6 at 1e-9, nested in the
//! old one) to meet the target. The least-ε row is pinned red (its test
//! says where it is filed).
//!
//! The sweep writes one stderr record per body (`probe.rs`'s module
//! doc): `k_probe(demo)\tvolume\t<scene>\t<label>\t<kind>\t<lo>\t<hi>`.
//!
//! One process per ε (`Tolerance` is a OnceLock), so each row spawns
//! the binary, as `eps_regression.rs` does.
#![cfg(feature = "probe")]

use std::collections::BTreeSet;
use std::process::Command;

use crate::lily::review_probes::short_leaf_volume;

/// One body's volume reading as the sweep recorded it.
struct Reading {
    label: String,
    bracket: bool,
    lo: f64,
    hi: f64,
}

/// Runs the sweep at `eps`; returns every body's reading.
fn sweep(eps: &str) -> Vec<Reading> {
    let csv = std::env::temp_dir().join(format!(
        "demo-tour-k-probe-brackets-{eps}-{}.csv",
        std::process::id()
    ));
    let out = Command::new(env!("CARGO_BIN_EXE_demo-tour"))
        .arg("k-probe")
        .arg(&csv)
        .env("CAD_TOLERANCE_EPS", eps)
        .output()
        .expect("spawn demo-tour");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = stderr.lines().collect();
    assert!(
        out.status.success(),
        "k-probe at eps {eps} exited {:?}; stderr tail:\n{}",
        out.status.code(),
        lines[lines.len().saturating_sub(20)..].join("\n")
    );
    let readings = lines
        .iter()
        .filter_map(|l| l.strip_prefix("k_probe(demo)\tvolume\t"))
        .map(|rec| {
            let f: Vec<&str> = rec.split('\t').collect();
            let [_scene, label, kind, lo, hi] = f[..] else {
                panic!("a volume record with {} fields: {rec}", f.len());
            };
            let num = |x: &str| {
                x.parse::<f64>()
                    .unwrap_or_else(|e| panic!("{rec}: {x}: {e}"))
            };
            Reading {
                label: label.to_string(),
                bracket: match kind {
                    "number" => false,
                    "bracket" => true,
                    other => panic!("{rec}: unknown reading kind {other}"),
                },
                lo: num(lo),
                hi: num(hi),
            }
        })
        .collect();
    let _ = std::fs::remove_file(&csv);
    readings
}

/// The slack on a swept leaf's Pappus volume, relative: its walls are
/// exact tori, so only the two readings' rounding parts them.
const ROUNDING: f64 = 1e-12;

/// Every reading is an enclosure (`lo ≤ hi`, strictly for a bracket),
/// both leaves are read and hold their Pappus volume to [`ROUNDING`], and the
/// bracketed set is `expect`.
fn check(eps: &str, readings: &[Reading], expect: &[&str]) {
    for r in readings {
        assert!(
            r.lo <= r.hi && (!r.bracket || r.lo < r.hi),
            "eps {eps}: {}: [{:e}, {:e}] is not an enclosure",
            r.label,
            r.lo,
            r.hi
        );
    }
    let v = short_leaf_volume();
    for name in ["lily_leaf_b", "lily_leaf_c"] {
        let r = readings
            .iter()
            .find(|r| r.label == name)
            .unwrap_or_else(|| panic!("eps {eps}: no volume record for {name}"));
        let slack = ROUNDING * v;
        assert!(
            r.lo - slack <= v && v <= r.hi + slack,
            "eps {eps}: {name}: Pappus {v:e} outside [{:e}, {:e}] by more than rounding's {slack:e}",
            r.lo,
            r.hi
        );
    }
    let bracketed: BTreeSet<&str> = readings
        .iter()
        .filter(|r| r.bracket)
        .map(|r| r.label.as_str())
        .collect();
    assert_eq!(
        bracketed,
        expect.iter().copied().collect(),
        "bracketed bodies at eps {eps}"
    );
}

#[test]
fn k_probe_brackets_the_lofted_leaf_and_the_sepals_at_the_least_eps() {
    // Pinned red: at the least ε the lily brackets no body, its enclosures
    // reading what they read at 1e-9
    // (`work/quad/the-lilys-leaves-and-sepals-read-no-bracket-at-1e-12.md`).
    let least = test_utils::least_eps();
    test_utils::pinned_red::row(
        least,
        &[least],
        "the lily's brackets at the least eps",
        &["bracketed bodies at eps least"],
        || {
            let readings = sweep(&least.to_string());
            check(
                "least",
                &readings,
                &[
                    "lily_leaf_a",
                    "lily_sepal_a",
                    "lily_sepal_b",
                    "lily_sepal_c",
                ],
            );
        },
    );
}

#[test]
fn k_probe_brackets_no_body_at_eps_1e_9() {
    let readings = sweep("1e-9");
    check("1e-9", &readings, &[]);
}

#[test]
fn k_probe_brackets_no_body_at_eps_1e_6() {
    let readings = sweep("1e-6");
    check("1e-6", &readings, &[]);
}
