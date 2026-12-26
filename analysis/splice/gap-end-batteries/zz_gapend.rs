//! The gap-end unit's battery reader: the
//! reviewer's 182,160-arc end battery (`zz_probe::rows`, list from
//! `zz_ends_gen`) and the splice row's 864-arc battery (`rows864`), read
//! through `cross`. `GAPEND_IN=<list>` `GAPEND_OUT=<file>`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::panic
)]

use super::cross::{OnSpan, Place};
use super::zz_probe::Row;
use crate::curve_pair::{Span, SpanEnd};
use geom_core::{Band, Point3, Vec3};

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn circle(c: [f64; 3], n: [f64; 3], r: f64) -> geom::Curve3<f64> {
    let n = Vec3::from_array(n).normalize();
    let frame = geom::Frame::new(Point3::from_array(c), n, n.orthonormal_basis().0);
    geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)))
}
fn torus(o: [f64; 3], big: f64, r: f64) -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(
            Point3::from_array(o),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
    }
}

/// The 864-arc battery's rows: `cdw_edge_pos.rs`'s near Villarceau rows
/// on closed100, closed300, t1 and thin, at each ε.
pub fn rows864() -> Vec<Row> {
    let offs = [-1e-5, -1e-6, -1e-7, 1e-7, 1e-6, 1e-5];
    let tori = [
        ("t1", 1.0, 0.25),
        ("thin", 100.0, 0.01),
        ("closed100", 100.0, 99.9),
        ("closed300", 300.0, 299.99),
    ];
    let o = [0.0f64, 0.0, 0.0];
    let mut out = Vec::new();
    for eps in [1e-8, 1e-9, 1e-12] {
        for &(tl, big, r) in &tori {
            let s = torus(o, big, r);
            for &sd in &offs {
                let th = (r / big).asin();
                out.push(Row {
                    label: format!("near {tl} villarceau {sd:e}"),
                    carrier: circle(add(o, [0.0, r, 0.0]), [th.sin(), 0.0, th.cos()], big + sd),
                    surface: s.clone(),
                    eps,
                });
            }
        }
    }
    out
}

#[test]
fn zz_gapend_gen864() {
    use std::io::Write;
    let Ok(out) = std::env::var("GAPEND_GEN864") else {
        return;
    };
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for (i, row) in rows864().iter().enumerate() {
        let t = super::conic_oracle::exact::truth(&row.carrier, &row.surface);
        let speed = row.carrier.conic().unwrap().speed_hi();
        for &root in &t.roots {
            for &dm in &[1e-5, 1e-6, 10.0 * row.eps] {
                for &sg in &[-1.0f64, 1.0] {
                    let t0 = root + sg * dm / speed;
                    writeln!(
                        f,
                        "E\t{i}\t{:016x}\t{:016x}\t{:016x}\t0\t{:e}",
                        t0.to_bits(),
                        (t0 + 2.0).to_bits(),
                        root.to_bits(),
                        -sg * dm
                    )
                    .unwrap();
                }
            }
        }
    }
}

pub fn row_of<'a>(tag: &str, i: usize, r: &'a [Row], e: &'a [Row]) -> &'a Row {
    if tag == "E" { &e[i] } else { &r[i] }
}

#[test]
fn zz_gapend_read() {
    use std::io::Write;
    let (Ok(list), Ok(out)) = (std::env::var("GAPEND_IN"), std::env::var("GAPEND_OUT")) else {
        return;
    };
    let (r, e) = (super::zz_probe::rows(), rows864());
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let started = std::time::Instant::now();
    for (n, line) in std::fs::read_to_string(list).unwrap().lines().enumerate() {
        let p: Vec<&str> = line.split('\t').collect();
        let (tag, i): (&str, usize) = if p[0] == "E" {
            ("E", p[1].parse().unwrap())
        } else {
            ("R", p[0].parse().unwrap())
        };
        let q = if tag == "E" { &p[2..] } else { &p[1..] };
        let bits = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
        let (t0, t1) = (bits(q[0]), bits(q[1]));
        let row = row_of(tag, i, &r, &e);
        let band = Band::new(row.eps, 10.0 * row.eps).unwrap();
        let got = std::panic::catch_unwind(|| {
            super::cross(&Span::new(&row.carrier, (t0, t1)), &row.surface, band)
        });
        let (meetings, class, why) = match got {
            Ok(Ok(found)) => (found.meetings, "ans", String::new()),
            Ok(Err(refusal)) => {
                let w: Vec<String> = refusal
                    .windows
                    .iter()
                    .map(|w| {
                        let s = format!("{:?}", w.why);
                        let pred = s
                            .find("predicate: Some(\"")
                            .map(|k| s[k + 17..].split('"').next().unwrap().to_string());
                        let head: String = s
                            .chars()
                            .filter(|c| c.is_alphanumeric() || *c == '{' || *c == '_')
                            .take(60)
                            .collect();
                        pred.map_or(head.clone(), |p| format!("{head}:{p}"))
                    })
                    .collect();
                (refusal.found, "ref", w.join("|"))
            }
            Err(_) => (vec![], "panic", String::new()),
        };
        let ms: Vec<String> = meetings
            .iter()
            .map(|m| {
                let kind = match m.on_span {
                    OnSpan::Inside => "I",
                    OnSpan::End(SpanEnd::Start) => "E0",
                    OnSpan::End(SpanEnd::Stop) => "E1",
                    OnSpan::Joined {
                        end: SpanEnd::Start,
                        ..
                    } => "J0",
                    OnSpan::Joined {
                        end: SpanEnd::Stop, ..
                    } => "J1",
                };
                let t = match &m.place {
                    Place::Solved { t, .. } => *t,
                    Place::Proposed(p) => p.candidate(),
                };
                format!("{kind}:{:016x}", t.to_bits())
            })
            .collect();
        writeln!(f, "{line}\t{class}\t{}\t{why}", ms.join(",")).unwrap();
        if n % 10000 == 0 {
            eprintln!("GAPEND {n} {:?}", started.elapsed());
        }
    }
}
