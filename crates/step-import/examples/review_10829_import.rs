//! REVIEW PROBE of PR 10829: each body written, its numbers rounded, and read
//! back as main and as the PR read a touch.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic, clippy::all)]

#[path = "../../sweep/examples/review_10829_probe.rs"]
#[allow(dead_code)]
mod probe;

use geom_core::Tol;
use std::collections::BTreeMap;

/// Every decimal number of `text` rounded to `places`.
fn rounded(text: &str, places: usize) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(|c: char| c.is_ascii_digit() || c == '-') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest
            .find(|c: char| !(c.is_ascii_digit() || "-+.Ee".contains(c)))
            .unwrap_or(rest.len());
        let (word, tail) = rest.split_at(end.max(1));
        match word.parse::<f64>() {
            Ok(x) if word.contains('.') && x.abs() < 1e6 && !word.contains("E-") => {
                let s = format!("{x:.places$}");
                let s = if s.contains('.') { s } else { format!("{s}.") };
                out.push_str(&s);
            }
            _ => out.push_str(word),
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn main() {
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (name, body) in probe::import_bodies() {
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
        for places in [17, 9, 7] {
            let text = if places == 17 { text.clone() } else { rounded(&text, places) };
            let read = |m: u8| {
                probe::set_mode(m);
                topo::REVIEW_LOG_ON.store(m == 0, std::sync::atomic::Ordering::Relaxed);
                let got = std::panic::catch_unwind(|| {
                    step_import::import_step(&text, &step_import::ImportOptions::default(), tol)
                });
                match got {
                    Ok(Ok(step_import::StepImport::Solid { body, .. })) => {
                        Ok(body.vertex_points().map(|(_, p)| p).collect::<Vec<_>>())
                    }
                    Ok(Ok(_)) => Err("no solid".to_owned()),
                    Ok(Err(e)) => Err(e.render().to_string()),
                    Err(_) => Err("PANIC".to_owned()),
                }
            };
            let (was, is) = (read(1), read(0));
            let touches = topo::REVIEW_LOG
                .lock()
                .unwrap()
                .drain(..)
                .filter(|l| l.contains("TOUCH"))
                .count();
            let class = match (&was, &is) {
                (Ok(a), Ok(b)) => {
                    let far = a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f64::max);
                    if far > 0.0 {
                        println!("MOVED {far:e} {name} places {places} touches {touches}");
                        "moved"
                    } else {
                        "same"
                    }
                }
                (Err(a), Err(b)) if a == b => "same refusal",
                (Err(a), Err(b)) => {
                    println!("REWORDED {name} {places}: {a:.200} -> {b:.200}");
                    "reworded"
                }
                (Ok(_), Err(b)) => {
                    println!("LOST {name} {places} touches {touches}: {b:.300}");
                    "LOST"
                }
                (Err(a), Ok(_)) => {
                    println!("GAINED {name} {places} touches {touches}: {a:.300}");
                    "gained"
                }
            };
            *tally.entry(format!("{places} {class} touches {}", touches > 0)).or_default() += 1;
        }
    }
    println!("{tally:#?}");
}
