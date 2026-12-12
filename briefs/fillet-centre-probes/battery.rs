//! Review battery: bodies on stdin, verdicts on stdout. Public API only.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs, unused_crate_dependencies)]
use geom_core::{Point2, Tol};
use profile::{
    ArcSweep, Center, ConstructedLoop, ConstructedProfile, Open, PathError, Segment, SketchPlane,
    Start,
};
use std::io::{BufRead, Write};

fn f(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn w(s: &str) -> ArcSweep {
    if s == "1" { ArcSweep::Ccw } else { ArcSweep::Cw }
}
fn head_word(s: &str) -> String {
    s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect()
}
fn describe(e: &PathError<f64>) -> String {
    match e.refusal() {
        PathError::Escalated { source, .. } => format!("ESC:{}", source.predicate.unwrap_or("?")),
        PathError::NoCornerOfPair { corners, .. } => {
            let rs: Vec<String> = corners
                .iter()
                .map(|c| {
                    let d = format!("{:?}", c.reason);
                    if d.starts_with("NoTangentCircle") { d.replace(' ', "") } else { head_word(&d) }
                })
                .collect();
            format!("NCP:{}", rs.join("+"))
        }
        other => format!("K:{:?}", other.kind()),
    }
}
fn build(t: &[&str], tol: Tol) -> Result<ConstructedLoop<f64>, PathError<f64>> {
    let p = |i: usize| Point2::new(f(t[i]), f(t[i + 1]));
    match t[0] {
        "AA" => Ok(Open
            .arc_fillet_arc(
                Center { c: p(1), winding: w(t[3]), p: p(4) },
                f(t[6]),
                Center { c: p(7), winding: w(t[9]), p: p(10) },
                tol,
            )?
            .line_to(Start, tol)?
            .loop_),
        "LA" => Ok(Open
            .at(p(1))
            .toward(f(t[3]), f(t[4]), tol)?
            .fillet_arc(f(t[5]), Center { c: p(6), winding: w(t[8]), p: p(9) }, tol)?
            .line_to(Start, tol)?
            .loop_),
        "AL" => Ok(Open
            .arc_fillet(Center { c: p(1), winding: w(t[3]), p: p(4) }, f(t[6]), tol)?
            .toward(f(t[7]), f(t[8]), tol)?
            .to(p(9), tol)?
            .line_to(Start, tol)?
            .loop_),
        other => panic!("kind {other}"),
    }
}
fn main() {
    let tol = Tol::witness();
    let stdin = std::io::stdin();
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() { continue; }
        let res = std::panic::catch_unwind(|| build(&t, tol));
        match res {
            Err(_) => writeln!(out, "PANIC").unwrap(),
            Ok(Err(e)) => { writeln!(out, "ERR {}", describe(&e)).unwrap(); if std::env::var_os("VERBOSE").is_some() { writeln!(out, "  {e}\n  {e:?}").unwrap(); } }
            Ok(Ok(lp)) => {
                let l = lp.clone().into_loop();
                let mut s = format!("OK {}", l.vertices().len());
                for v in l.vertices() {
                    s += &format!(" {:016x} {:016x}", v.x.to_bits(), v.y.to_bits());
                }
                s += " |";
                for seg in l.segments() {
                    match seg {
                        Segment::Line => s += " L",
                        Segment::Arc(a) => {
                            s += &format!(
                                " A {:016x} {:016x} {:016x}",
                                a.centre.x.to_bits(), a.centre.y.to_bits(), a.radius.to_bits()
                            )
                        }
                    }
                }
                let v = match ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol) {
                    Ok(_) => "ok".to_owned(),
                    Err(e) => {
                        let d = format!("{e:?}");
                        let pred = d.find("predicate: Some(\"").map(|i| {
                            let r = &d[i + 17..];
                            r[..r.find('"').unwrap_or(0)].to_owned()
                        });
                        format!("{}:{}", head_word(&d), pred.unwrap_or_default())
                    }
                };
                writeln!(out, "{s} | VAL {v}").unwrap();
            }
        }
    }
}
