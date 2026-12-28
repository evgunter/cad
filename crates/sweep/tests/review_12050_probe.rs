//! **Review probe for PR 12050** (never merged): near-parallel and
//! far-apart cylinder walls, turned and moved off the axes, every op in
//! both orders, read three ways (`geom_brep::pair_section::REVIEW_PROBE_MODE`:
//! 0 the head, 1 every traced pair but plane × cone over the operation's
//! region as main read it, 2 two cylinders over their cover's ball), at
//! three tolerances, each in a child process. The parents are always red so
//! their reports print.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use core::sync::atomic::Ordering;

use crate::common::differential::judged;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanResult};

const TAG: &str = "R12050";

fn rod(r: f64, (x, y): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let rod = sweep::test_support::prism_at(
        vec![(Point2::new(x - r, y), 1.0), (Point2::new(x + r, y), 1.0)],
        z0,
        z1 - z0,
        Tol::witness(),
    );
    finished("the rod", rod, Tol::witness())
}

fn moved(b: &AtRestBody<f64>, m: &Affine3<f64>) -> AtRestBody<f64> {
    finished(
        "the moved operand",
        topo::transform_rigid(b, &geom_core::test_support::rigid(m, Tol::witness())).unwrap(),
        Tol::witness(),
    )
}

/// Turned 0.3 about `(1, 2, 3)` and moved by `(0.2, −0.1, 0.3)`.
fn placed(b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let turned = moved(
        b,
        &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), 0.3),
    );
    moved(&turned, &Affine3::translation(Vec3::new(0.2, -0.1, 0.3)))
}

fn lens(c1: (f64, f64), r1: f64, c2: (f64, f64), r2: f64) -> f64 {
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    let h1 = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h2 = d - h1;
    let seg = |r: f64, h: f64| {
        let s = (r * r - h * h).sqrt();
        r * r * (h / r).acos() - h * s
    };
    seg(r1, h1) + seg(r2, h2)
}

struct Pose {
    label: String,
    a: AtRestBody<f64>,
    b: AtRestBody<f64>,
    va: f64,
    vb: f64,
    shared: f64,
}

type Run = (&'static str, Result<BooleanResult<f64>, BooleanError>, f64);

impl Pose {
    fn runs(&self) -> [Run; 6] {
        let tol = Tol::witness();
        let (a, b) = (&self.a, &self.b);
        let (va, vb, s) = (self.va, self.vb, self.shared);
        [
            ("U ab", topo::union(a, b, tol), va + vb - s),
            ("U ba", topo::union(b, a, tol), va + vb - s),
            ("I ab", topo::intersect(a, b, tol), s),
            ("I ba", topo::intersect(b, a, tol), s),
            ("S ab", topo::subtract(a, b, tol), va - s),
            ("S ba", topo::subtract(b, a, tol), vb - s),
        ]
    }
}

/// A drum of radius 1 about `z` over `[−1, 1]` and a rod `r` about
/// `(d, 0)` over `span`, tipped `tip` about `y` through `(d, 0, 0)`, both
/// [`placed`].
fn near_parallel(r: f64, d: f64, span: (f64, f64), k: f64, zero: f64) -> Pose {
    let tip =
        Affine3::rotation_about_axis(Point3::new(d, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), k * zero);
    let a = placed(&rod(1.0, (0.0, 0.0), (-1.0, 1.0)));
    let b = placed(&moved(&rod(r, (d, 0.0), span), &tip));
    let overlap = span.1.min(1.0) - span.0.max(-1.0);
    Pose {
        label: format!("near-parallel r {r} d {d} span {span:?} tip {k}·zero"),
        a,
        b,
        va: PI * 2.0,
        vb: PI * r * r * (span.1 - span.0),
        shared: lens((0.0, 0.0), 1.0, (d, 0.0), r) * overlap,
    }
}

/// A drum of radius 1 over `[−3, 3]` less its middle `[−2, 2]`: two
/// pieces of one carrier four apart, against a rod `0.6` about `(0.8, 0)`
/// over `[−3.5, 3.5]` tipped `k·zero`, both [`placed`].
fn far_apart(k: f64, zero: f64) -> Option<Pose> {
    let tol = Tol::witness();
    let tall = rod(1.0, (0.0, 0.0), (-3.0, 3.0));
    let middle = finished(
        "the middle",
        sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let pieces = match topo::subtract(&tall, &middle, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => {
            println!("{TAG}\tfar-apart pieces do not build: {other:?}");
            return None;
        }
    };
    let tip = Affine3::rotation_about_axis(
        Point3::new(0.8, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        k * zero,
    );
    let b = placed(&moved(&rod(0.6, (0.8, 0.0), (-3.5, 3.5)), &tip));
    Some(Pose {
        label: format!("far-apart pieces tip {k}·zero"),
        a: placed(&pieces),
        b,
        va: PI * 2.0,
        vb: PI * 0.36 * 7.0,
        shared: lens((0.0, 0.0), 1.0, (0.8, 0.0), 0.6) * 2.0,
    })
}

fn poses(zero: f64) -> Vec<Pose> {
    let mut out = Vec::new();
    for k in [0.5, 0.75, 1.0, 1.5, 2.5] {
        out.push(near_parallel(1.0, 1.0, (-1.0, 1.0), k, zero));
        out.push(near_parallel(0.5, 1.2, (-0.5, 2.0), k, zero));
        out.push(near_parallel(1.0, 1.6, (-3.0, 3.0), k, zero));
    }
    for k in [0.5, 1.0, 2.0] {
        out.extend(far_apart(k, zero));
    }
    out
}

/// The child: every pose, op and mode at the process's tolerance.
#[test]
#[ignore = "review probe child, spawned by its parents"]
fn review_12050_child() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    for pose in poses(zero) {
        for mode in [0u8, 1, 2] {
            geom_brep::pair_section::REVIEW_PROBE_MODE.store(mode, Ordering::Relaxed);
            for (op, r, want) in pose.runs() {
                let line = judged(r, Some(want), tol).line.replace(['\n', '\t'], " ");
                println!("{TAG}\t{}\t{op}\t{mode}\t{line}", pose.label);
            }
        }
    }
    geom_brep::pair_section::REVIEW_PROBE_MODE.store(0, Ordering::Relaxed);
}

fn class(line: &str) -> String {
    if line.starts_with("ERR") {
        line.chars().take(60).collect()
    } else {
        line.split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn parent(eps: f64) {
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(&exe)
        .args([
            "review_12050_probe::review_12050_child",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("CAD_TOLERANCE_EPS", format!("{eps:e}"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let rows: Vec<Vec<&str>> = stdout
        .lines()
        .filter_map(|l| l.strip_prefix(TAG))
        .map(|l| l.trim_start_matches('\t').splitn(4, '\t').collect())
        .collect();
    let mut by: std::collections::BTreeMap<(String, String), [String; 3]> = Default::default();
    for row in &rows {
        if let [label, op, mode, line] = row.as_slice() {
            let m: usize = mode.parse().unwrap();
            by.entry(((*label).to_string(), (*op).to_string()))
                .or_default()[m] = (*line).to_string();
        }
    }
    let mut summary: Vec<String> = rows
        .iter()
        .filter(|row| row.len() < 4)
        .map(|row| format!("NOTE | {}", row.join(" ")))
        .collect();
    for ((label, op), lines) in &by {
        let c = lines.each_ref().map(|l| class(l));
        let head_bad = lines[0].starts_with("OK") && !lines[0].contains("SOUND")
            || lines[0].starts_with("EMPTY WRONG");
        let tag = if head_bad {
            "HEAD-NOT-SOUND"
        } else if c[0] != c[1] && c[0] != c[2] {
            "HEAD≠MAIN,HEAD≠BALL"
        } else if c[0] != c[1] {
            "HEAD≠MAIN"
        } else if c[0] != c[2] {
            "HEAD≠BALL"
        } else {
            "same"
        };
        summary.push(format!(
            "{tag} | {label} | {op}\n   head: {}\n   main: {}\n   ball: {}",
            lines[0], lines[1], lines[2]
        ));
    }
    panic!(
        "review probe at eps {eps:e}: child status {:?}, {} rows\n{}\n--- child stderr tail ---\n{}",
        out.status,
        rows.len(),
        summary.join("\n"),
        String::from_utf8_lossy(&out.stderr)
            .chars()
            .rev()
            .take(3000)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>()
    );
}

#[test]
fn review_12050_at_1e_6() {
    parent(1e-6);
}

#[test]
fn review_12050_at_1e_9() {
    parent(1e-9);
}

#[test]
fn review_12050_at_least() {
    parent(1.37e-12);
}
