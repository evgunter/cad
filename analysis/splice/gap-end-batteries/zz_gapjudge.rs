//! The gap-end unit's judge: each read line of
//! `zz_gapend_read` judged against the exact oracle. The reviewer's rules
//! (`zz_ends_judge`), and C5's gap-end rule: an end within `Kε` (not
//! within 1e-3 of `Kε`) of the surface holds a meeting or has one whose
//! point lies within `Kε` of it. `GAPJUDGE_IN` → `GAPJUDGE_OUT`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::panic
)]

use super::conic_oracle::exact::truth;
use core::f64::consts::TAU;

#[test]
fn zz_gapend_judge() {
    use std::io::Write;
    let (Ok(input), Ok(out)) = (std::env::var("GAPJUDGE_IN"), std::env::var("GAPJUDGE_OUT")) else {
        return;
    };
    let (r, e) = (super::zz_probe::rows(), super::zz_gapend::rows864());
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let mut cache: Option<((String, usize), super::conic_oracle::exact::Truth)> = None;
    for line in std::fs::read_to_string(input).unwrap().lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let (tag, i, q) = if p[0] == "E" {
            ("E", p[1].parse::<usize>().unwrap(), &p[2..])
        } else {
            ("R", p[0].parse::<usize>().unwrap(), &p[1..])
        };
        // q: t0 t1 root end past class meetings why
        let bits = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
        let (t0, t1) = (bits(q[0]), bits(q[1]));
        let row = super::zz_gapend::row_of(tag, i, &r, &e);
        let (eps, gap) = (row.eps, 10.0 * row.eps);
        let key = (tag.to_string(), i);
        if cache.as_ref().is_none_or(|c| c.0 != key) {
            let Ok(t) = std::panic::catch_unwind(|| truth(&row.carrier, &row.surface)) else {
                writeln!(f, "{line}\tNOTRUTH").unwrap();
                continue;
            };
            cache = Some((key, t));
        }
        let t = &cache.as_ref().unwrap().1;
        let d = |x: f64| t.distance_at(x).abs();
        let class = |x: f64| {
            if x <= eps {
                "on"
            } else if x <= gap {
                "gap"
            } else {
                "off"
            }
        };
        let ends_class = format!("ends={},{}", class(d(t0)), class(d(t1)));
        if q[5] != "ans" {
            writeln!(f, "{line}\t{}\t{ends_class}", q[5].to_uppercase()).unwrap();
            continue;
        }
        let run_max = |a: f64, b: f64| {
            (0..=64)
                .map(|k| d(a + (b - a) * f64::from(k) / 64.0))
                .fold(0.0, f64::max)
        };
        let mid = 0.5 * (t0 + t1);
        let near = |x: f64, at: f64| x - ((x - at) / TAU).round() * TAU;
        let meetings: Vec<(&str, f64)> = q
            .get(6)
            .map(|s| {
                s.split(',')
                    .filter(|m| !m.is_empty())
                    .map(|m| {
                        let (k, b) = m.split_once(':').unwrap();
                        (k, bits(b))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let ends = [t0, t1];
        let at_end = |e: usize| {
            meetings
                .iter()
                .any(|(k, _)| *k == ["E0", "E1"][e] || *k == ["J0", "J1"][e])
        };
        let mut why = Vec::new();
        for e in 0..2 {
            if at_end(e) && d(ends[e]) > gap {
                why.push(format!("end{e}-meeting-off d={:.2e}", d(ends[e])));
            }
        }
        for (k, m) in &meetings {
            if *k == "I" && d(*m) > eps {
                why.push(format!("inside-meeting-off d={:.2e}", d(*m)));
            }
        }
        let mut inside_roots = 0usize;
        for &rt in &t.roots {
            let rt = near(rt, mid);
            if rt > t0 && rt < t1 {
                inside_roots += 1;
                let by_inside = meetings
                    .iter()
                    .any(|(k, m)| *k == "I" && run_max(near(*m, mid), rt) <= eps);
                let by_end = (0..2).any(|e| at_end(e) && run_max(rt, ends[e]) <= gap);
                if !by_inside && !by_end {
                    why.push(format!("inside-root-unmet r={rt}"));
                }
            } else {
                for e in 0..2 {
                    let rr = if e == 0 { near(rt, t0) } else { near(rt, t1) };
                    let outside = if e == 0 {
                        rr <= t0 && rr > t1 - TAU
                    } else {
                        rr >= t1 && rr < t0 + TAU
                    };
                    if !outside {
                        continue;
                    }
                    let m = run_max(rr, ends[e]);
                    if m <= 0.5 * eps && !at_end(e) {
                        why.push(format!("end{e}-unmet run_max={m:.2e}"));
                    }
                }
            }
        }
        let inside_meetings = meetings.iter().filter(|(k, _)| *k == "I").count();
        if inside_meetings > inside_roots {
            why.push(format!("inside-count {inside_meetings}>{inside_roots}"));
        }
        // C5: an end within the band is held or ringed.
        for e in 0..2 {
            if d(ends[e]) > gap * (1.0 - 1e-3) || at_end(e) {
                continue;
            }
            let pe = row.carrier.eval(ends[e]);
            let ringed = meetings
                .iter()
                .any(|(_, m)| (row.carrier.eval(*m) - pe).norm() <= gap);
            if !ringed {
                why.push(format!(
                    "end{e}-{}-unowned d={:.2e}",
                    class(d(ends[e])),
                    d(ends[e])
                ));
            }
        }
        writeln!(
            f,
            "{line}\t{}\t{ends_class}",
            if why.is_empty() {
                "OK".to_string()
            } else {
                format!("WRONG {}", why.join("; "))
            }
        )
        .unwrap();
    }
}
