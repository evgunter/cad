//! Review probes for PR 11796 (reviewer q9). File-driven: `Q9_LOOPS` names a file
//! of drawn loops and `Q9_OUT` where the door's answers go. Not a gate: without
//! `Q9_LOOPS` the row does nothing.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::io::{BufRead, Write as _};

use geom::StoresFoot;
use geom_core::{Arc2, Ellipse2, Interval, Point2, Tol, UnitVec2, Vec2};
use profile::{Profile, ProfileError, RawLoop, Segment, SketchPlane};

fn num(word: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(word, 16).unwrap())
}

type Drawn = Vec<(char, Vec<f64>)>;

fn door<T: StoresFoot>(lp: &Drawn) -> Result<(), ProfileError> {
    let f = T::from_f64;
    let pt = |x: f64, y: f64| Point2::new(f(x), f(y));
    let raw = RawLoop::new(lp.iter().map(|(kind, v)| {
        let segment = match kind {
            'L' => Segment::Line,
            'A' => Segment::Arc(Arc2 {
                centre: pt(v[2], v[3]),
                radius: f(v[4]),
                sweep: f(v[5]),
            }),
            _ => Segment::Ellipse(Ellipse2 {
                centre: pt(v[2], v[3]),
                principal: UnitVec2::normalized(Vec2::new(f(v[4].cos()), f(v[4].sin()))),
                semi_u: f(v[5]),
                semi_v: f(v[6]),
                sweep: f(v[7]),
            }),
        };
        (pt(v[0], v[1]), segment)
    }));
    Profile::new(SketchPlane::<T>::xy(), vec![raw])
        .validate(Tol::witness())
        .map(|_| ())
}

fn said(got: &Result<(), ProfileError>) -> String {
    match got {
        Ok(()) => "ok".into(),
        Err(why) => {
            let mut kind = format!("{why:?}");
            kind.truncate(kind.find([' ', '{', '(']).unwrap_or(kind.len()));
            let smooth = matches!(why, ProfileError::MeetingUndecided { smooth: true, .. });
            let mut text = why.to_string().replace(['\n', '|'], " ");
            text.truncate(400);
            format!("err:{kind}:{}:{text}", u8::from(smooth))
        }
    }
}

#[test]
fn q9_run_loops() {
    let Ok(path) = std::env::var("Q9_LOOPS") else {
        return;
    };
    let out = std::env::var("Q9_OUT").unwrap();
    let boxed = std::env::var("Q9_INTERVAL").is_ok();
    let mut out = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for line in std::io::BufReader::new(std::fs::File::open(path).unwrap()).lines() {
        let line = line.unwrap();
        let mut words = line.split_whitespace();
        let id = words.next().unwrap();
        let mut lp = Drawn::new();
        while let Some(kind) = words.next() {
            let kind = kind.chars().next().unwrap();
            let n = match kind {
                'L' => 2,
                'A' => 6,
                _ => 8,
            };
            lp.push((kind, (0..n).map(|_| num(words.next().unwrap())).collect()));
        }
        let point = said(&door::<f64>(&lp));
        let over = if boxed {
            said(&door::<Interval>(&lp))
        } else {
            "-".into()
        };
        let dual = if std::env::var("Q9_DUAL").is_ok() {
            said(&door::<geom_core::Dual64>(&lp))
        } else {
            "-".into()
        };
        let sym = if std::env::var("Q9_SYM").is_ok() {
            let budget = geom_core::sym::SymBudget {
                max_terms: 512,
                max_degree: 16,
            };
            said(&geom_core::sym::with_session(budget, || door::<geom_core::sym::Sym<Interval>>(&lp)).0)
        } else {
            "-".into()
        };
        writeln!(out, "{id} | {point} | {over} | {dual} | {sym}").unwrap();
    }
    out.flush().unwrap();
}
