//! Review probes for PR 11796 (reviewer q9). File-driven: `Q9_CASES` names a file
//! of drawn pairs, `Q9_OUT` where the readings go. The oracle is outside
//! (`review/q9/*.py`). Not a gate: without `Q9_CASES` the row does nothing.

use std::fmt::Write as _;
use std::io::{BufRead, Write as _};

use geom::{Curve3, Frame, StoresFoot};
use geom_core::{Arc2, Band, Ellipse2, Interval, Point2, Point3, Real, Size, UnitVec2, Vec2, Vec3};

use super::plane::{InOnePlane, SketchSpan};
use super::{Hit, MeetRefusal, Meeting, Meetings, Span, SpanEnd};
use crate::SketchLine;

fn num(word: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(word, 16).unwrap())
}

/// One drawn segment: its kind and its numbers.
#[derive(Clone, Debug)]
struct Drawn {
    kind: char,
    v: Vec<f64>,
}

fn span<T: StoresFoot>(d: &Drawn, f: &dyn Fn(f64) -> T) -> Option<SketchSpan<T>> {
    let p = |i: usize| Point2::new(f(d.v[i]), f(d.v[i + 1]));
    let (a, b) = (p(0), p(2));
    match d.kind {
        'L' => Some(SketchSpan::line(&SketchLine::through(a, b).ok()?, b)),
        'A' => SketchSpan::arc(
            a,
            b,
            Arc2 {
                centre: p(4),
                radius: f(d.v[6]),
                sweep: f(d.v[7]),
            },
        )
        .ok(),
        'E' => {
            let tilt = d.v[6];
            SketchSpan::ellipse(
                a,
                b,
                Ellipse2 {
                    centre: p(4),
                    principal: UnitVec2::normalized(Vec2::new(f(tilt.cos()), f(tilt.sin()))),
                    semi_u: f(d.v[7]),
                    semi_v: f(d.v[8]),
                    sweep: f(d.v[9]),
                },
            )
            .ok()
        }
        _ => None,
    }
}

fn said<T: Real>(got: &Result<Meetings<T>, MeetRefusal<T>>, vertices: &[(SpanEnd, SpanEnd)]) -> String {
    let shared = |m: &Meeting<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => vertices.contains(&(a, b)),
        _ => false,
    };
    match got {
        Ok(m) => {
            if m.shared.is_none()
                && m.took_in.is_empty()
                && m.beside.is_empty()
                && m.undecided.is_none()
                && m.points.iter().all(shared)
            {
                format!("clear:{}", m.points.len())
            } else {
                format!(
                    "meets:{}:{}:{}",
                    m.points.iter().filter(|m| !shared(m)).count(),
                    m.took_in.len(),
                    u8::from(m.shared.is_some())
                )
            }
        }
        Err(r) => {
            let mut why = format!("{:?}", r.fault);
            why.retain(|c| !c.is_whitespace());
            why.truncate(60);
            format!(
                "refused:{}:{}:{why}",
                r.found.iter().filter(|m| !shared(m)).count(),
                u8::from(r.unplaced)
            )
        }
    }
}

fn read<T: StoresFoot>(
    a: &Drawn,
    b: &Drawn,
    vertices: &[(SpanEnd, SpanEnd)],
    band: Band,
    f: &dyn Fn(f64) -> T,
) -> String {
    let (Some(sa), Some(sb)) = (span(a, f), span(b, f)) else {
        return "nospan - 0".into();
    };
    let pair = InOnePlane::in_sketch(sa, sb).sharing(vertices, band);
    let alone = pair.meet_by_carriers(band);
    let t = std::time::Instant::now();
    let met = pair.meet(band);
    let took = t.elapsed().as_micros();
    format!("{} {} {took}", said(&met, vertices), said(&alone, vertices))
}

/// The segment as a carrier and its parameters, as an edge of the plane z = 0 has
/// them, and its two vertices.
fn placed(d: &Drawn) -> (Curve3<f64>, (f64, f64), [Point3<f64>; 2]) {
    let at = |i: usize| Point3::new(d.v[i], d.v[i + 1], 0.0);
    let ends = [at(0), at(2)];
    let z = Vec3::new(0.0, 0.0, 1.0);
    match d.kind {
        'L' => {
            let (line, length) = geom::Line::chord(ends[0], ends[1]);
            (Curve3::Line(line), (0.0, length), ends)
        }
        'A' => {
            let (c, r, sweep) = (at(4), d.v[6], d.v[7]);
            let on = Frame::new(c, z * sweep.signum(), ends[0] - c);
            let circle = geom::Circle::new(on, Size::fixture(r));
            (Curve3::Circle(circle), (0.0, sweep.abs()), ends)
        }
        _ => {
            let (c, tilt, sweep) = (at(4), d.v[6], d.v[9]);
            let u = Vec3::new(tilt.cos(), tilt.sin(), 0.0);
            let v = Vec3::new(-tilt.sin(), tilt.cos(), 0.0);
            let la = ends[0] - c;
            let e0 = (la.dot(v) / d.v[8]).atan2(la.dot(u) / d.v[7]);
            let on = Frame::new(c, z * sweep.signum(), u);
            let ellipse = geom::Ellipse::new(on, Size::fixture(d.v[7]), Size::fixture(d.v[8]));
            let t0 = e0 * sweep.signum();
            (Curve3::Ellipse(ellipse), (t0, t0 + sweep.abs()), ends)
        }
    }
}

/// What the census's reading and the plane reader's say of the two spans, alone.
fn beside(a: &Drawn, b: &Drawn, vertices: &[(SpanEnd, SpanEnd)], band: Band) -> String {
    let (pa, pb) = (placed(a), placed(b));
    let (sa, sb) = (
        Span::new(&pa.0, pa.1)
            .joined(SpanEnd::Start, pa.2[0], band)
            .joined(SpanEnd::Stop, pa.2[1], band),
        Span::new(&pb.0, pb.1)
            .joined(SpanEnd::Start, pb.2[0], band)
            .joined(SpanEnd::Stop, pb.2[1], band),
    );
    let up = Some(Vec3::new(0.0, 0.0, 1.0));
    let census = super::apart_past_ends(&sa, &sb, vertices, up, band);
    let t = std::time::Instant::now();
    let parted = super::beside::parted_past_ends(&sa, &sb, vertices, up, 1 << 12, band);
    let took = t.elapsed().as_micros();
    format!("census:{census} parted:{parted} {took}")
}

#[test]
fn q9_run_cases() {
    let Ok(path) = std::env::var("Q9_CASES") else {
        return;
    };
    let lanes = std::env::var("Q9_LANES").unwrap_or_else(|_| "f".into());
    let out = std::env::var("Q9_OUT").unwrap();
    let mut out = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    for line in file.lines() {
        let line = line.unwrap();
        let mut words = line.split_whitespace();
        let id = words.next().unwrap();
        let eps = num(words.next().unwrap());
        let shared = words.next().unwrap();
        let end = |c: char| if c == 'S' { SpanEnd::Start } else { SpanEnd::Stop };
        let vertices: Vec<(SpanEnd, SpanEnd)> = if shared == "-" {
            Vec::new()
        } else {
            shared
                .split('+')
                .map(|w| {
                    let mut c = w.chars();
                    (end(c.next().unwrap()), end(c.next().unwrap()))
                })
                .collect()
        };
        let mut segs = Vec::new();
        while let Some(kind) = words.next() {
            let kind = kind.chars().next().unwrap();
            let n = match kind {
                'L' => 4,
                'A' => 8,
                _ => 10,
            };
            let v = (0..n).map(|_| num(words.next().unwrap())).collect();
            segs.push(Drawn { kind, v });
        }
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let swapped: Vec<_> = vertices.iter().map(|&(x, y)| (y, x)).collect();
        let mut row = String::new();
        let wide = |w: f64| move |x: f64| Interval::from_bounds(x - w * eps, x + w * eps);
        for lane in lanes.split(',') {
            let got = match lane {
                "f" => read::<f64>(&segs[0], &segs[1], &vertices, band, &|x| x),
                "fs" => read::<f64>(&segs[1], &segs[0], &swapped, band, &|x| x),
                "i0" => read::<Interval>(&segs[0], &segs[1], &vertices, band, &|x| {
                    <Interval as Real>::from_f64(x)
                }),
                "i0s" => read::<Interval>(&segs[1], &segs[0], &swapped, band, &|x| {
                    <Interval as Real>::from_f64(x)
                }),
                "iw" => read::<Interval>(&segs[0], &segs[1], &vertices, band, &wide(1e-3)),
                "iW" => read::<Interval>(&segs[0], &segs[1], &vertices, band, &wide(0.3)),
                "c" => beside(&segs[0], &segs[1], &vertices, band),
                other => panic!("no lane {other}"),
            };
            write!(row, " | {lane} {got}").unwrap();
        }
        writeln!(out, "{id}{row}").unwrap();
    }
    out.flush().unwrap();
}
