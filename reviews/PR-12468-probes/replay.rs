//! Reads outlines as text, one step a line, and prints each corner drawn.
//! `replay f64|interval [rel half-width]`
use geom_core::{Interval, Point2, Real, Tol};
use profile::path::program::{ArcData, Step, pen};
use profile::{ArcSide, CoordinateAxis};
use std::io::Read;
fn steps<T: Real>(l: &str, f: &dyn Fn(f64) -> T) -> (Vec<Step<T>>, bool) {
    let w: Vec<&str> = l.split_whitespace().collect();
    let n = |k: usize| f(w[k].parse::<f64>().unwrap());
    let side = |k: usize| if w[k] == "L" { ArcSide::Left } else { ArcSide::Right };
    match w[0] {
        "P" => (vec![Step::Start(Point2::new(n(1), n(2)))], false),
        "A" => (vec![Step::Angle(n(1))], false),
        "U" => (vec![Step::Turn(n(1))], false),
        "W" if std::env::var("SWEEP").is_ok() => (vec![Step::Toward { dx: T::from_f64(w[1].parse().unwrap()), dy: T::from_f64(w[2].parse().unwrap()) }], false),
        "W" => (vec![Step::Toward { dx: n(1), dy: n(2) }], false),
        "T" => (vec![Step::Tangent], false),
        "L" => (vec![Step::Line(n(1))], true),
        "X" => (vec![Step::LineToCoordinate { axis: CoordinateAxis::X, at: n(1) }], true),
        "Y" => (vec![Step::LineToCoordinate { axis: CoordinateAxis::Y, at: n(1) }], true),
        // SWEEP=1: the sweep alone is boxed
        "S" => (vec![Step::ArcTo(ArcData::Sweep { r: if std::env::var("SWEEP").is_ok() { T::from_f64(w[1].parse().unwrap()) } else { n(1) }, side: side(2), angle: n(3) })], true),
        "C" => (vec![Step::ArcTo(ArcData::ArcLen { r: n(1), side: side(2), len: n(3) })], true),
        "F" => (vec![Step::Fillet { radius: n(1) }, Step::Toward { dx: n(4), dy: n(5) }, Step::At(Point2::new(n(2), n(3)))], true),
        o => panic!("{o}"),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tol = Tol::witness();
    let every: usize = a.get(2).map_or(1, |s| s.parse().unwrap());
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    for prog in text.split("E\n") {
        if prog.trim().is_empty() { continue; }
        let lines: Vec<&str> = prog.lines().collect();
        if a[1] == "close" {
            // the loop, closed by a line to its start, and validated
            let mut s: Vec<Step<f64>> = lines.iter().flat_map(|l| steps::<f64>(l, &|x| x).0).collect();
            s.push(Step::LineTo(profile::path::program::Target::Start));
            let cut = |s: String| s.replace('\n', " ").chars().take(160).collect::<String>();
            println!("{}", match profile::path::program::replay(&s, tol) {
                Err(e) => format!("R 0 {}", cut(format!("{e}"))),
                Ok(l) => match profile::ConstructedProfile::new(profile::SketchPlane::xy(), vec![l]).validate(tol) { Ok(_) => "0 1".into(), Err(e) => format!("R 1 {}", cut(format!("{e:?}"))) },
            });
            println!("E");
            continue;
        }
        macro_rules! go { ($t:ty, $f:expr, $p:expr) => {{
            let mut s: Vec<Step<$t>> = vec![];
            let mut c = 0;
            for (k, l) in lines.iter().enumerate() {
                let (mut more, draws) = steps::<$t>(l, $f);
                s.append(&mut more);
                if !draws { continue; }
                c += 1;
                if c % every != 0 && k + 1 != lines.len() { continue; }
                match pen(&s, None, tol) {
                    Ok(Some(p)) => $p(k, p),
                    Ok(None) => println!("N {k}"),
                    Err(e) => { println!("R {k} {}", format!("{e}").replace('\n', " ")); break; }
                }
            }
        }}}
        if a[1] == "f64" {
            go!(f64, &|x| x, |k, p: profile::path::program::Pen<f64>| println!("{k} {:e} {:e}", p.at.x, p.at.y));
        } else {
            // BOX=<letters>:<h> boxes the numbers of those steps by ±h.
            let hb = std::env::var("BOX").ok().map(|b| b.parse::<f64>().unwrap());
            go!(Interval, &|x: f64| match hb { Some(h) if x != 0.0 => Interval::from_bounds(x - h, x + h), _ => Interval::from_f64(x) }, |k, p: profile::path::program::Pen<Interval>| {
                use geom_core::Bounds;
                let e = |v: Interval| v.ends().map_or((f64::NEG_INFINITY, f64::INFINITY), |e| (e.lo(), e.hi()));
                let (x, y) = (e(p.at.x), e(p.at.y));
                println!("{k} {:e} {:e} {:e} {:e}", x.0, x.1, y.0, y.1)
            });
        }
        println!("E");
    }
}
