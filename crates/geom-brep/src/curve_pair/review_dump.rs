//! Review probe: what the readers answer over a drawn population, for a comparison of two trees.
use std::io::Write as _;

use super::*;
use test_utils::fuzz::Rng;

fn said<T: Decide>(got: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match got {
        Ok(m) => format!("ok {:?} {:?} {:?} {:?}", m.shared, m.points, m.beside, m.undecided),
        Err(r) => format!("no {r:?}"),
    }
}

fn draw(rng: &mut Rng, eps: f64) -> Flat {
    let c = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
    match (rng.unit() * 3.0) as u32 {
        0 => {
            let (t, l) = (rng.range(-3.0, 3.0), rng.log_uniform(0.05, 3.0));
            Flat::Line(c, [c[0] + l * t.cos(), c[1] + l * t.sin()])
        }
        1 => Flat::Arc(c, rng.log_uniform(0.1, 5.0), rng.range(-3.0, 3.0), if rng.unit() < 0.5 { -1.0 } else { 1.0 } * rng.range(0.05, 6.0)),
        _ => {
            let (p, t) = (rng.log_uniform(0.1, 5.0), rng.range(-3.0, 3.0));
            let _ = eps;
            Flat::Ellipse(c, (p, p * rng.range(0.3, 3.0)), rng.range(-3.0, 3.0), (t, t + rng.range(0.05, 6.0)))
        }
    }
}

/// `s` moved so that its point at `share` stands at `to`, off by `off`.
fn moved(s: Flat, share: f64, to: Point3<f64>, off: f64) -> Flat {
    let (c, (t0, t1)) = s.placed(&Place::Flat.frame());
    let at = c.eval(t0 + (t1 - t0) * share);
    let n = c.deriv(t0 + (t1 - t0) * share).normalize();
    let d = [to.x - at.x - n.y * off, to.y - at.y + n.x * off];
    let m = |p: [f64; 2]| [p[0] + d[0], p[1] + d[1]];
    match s {
        Flat::Line(a, b) => Flat::Line(m(a), m(b)),
        Flat::Arc(c, r, a, s) => Flat::Arc(m(c), r, a, s),
        Flat::Ellipse(c, ax, t, s) => Flat::Ellipse(m(c), ax, t, s),
        s => s,
    }
}

#[test]
#[ignore = "writes a file"]
fn dump() {
    let n: u64 = std::env::var("N").unwrap().parse().unwrap();
    let seed: u64 = std::env::var("SEED").unwrap().parse().unwrap();
    let mut rng = Rng::from_seed(seed * 7919 + 1);
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT").unwrap()).unwrap());
    for k in 0..n {
        let (a, mut b) = (draw(&mut rng, Z), draw(&mut rng, Z));
        // A third as drawn; a third with a point of each together, at an end of one or
        // inside; a third the same, off by about the band.
        if k % 3 > 0 {
            let (c, (t0, t1)) = a.placed(&Place::Flat.frame());
            let pick = |rng: &mut Rng| match (rng.unit() * 4.0) as u32 { 0 => 0.0, 1 => 1.0, _ => rng.unit() };
            let (w, x) = (pick(&mut rng), pick(&mut rng));
            let off = if k % 3 == 2 { rng.log_uniform(0.1, 30.0) * Z } else { 0.0 };
            b = moved(b, x, c.eval(t0 + (t1 - t0) * w), off);
        }
        for place in [Place::Flat, Place::Tilted] {
            let e = edges(place, [a, b]);
            writeln!(out, "{k} {place:?} plane {a:?} {b:?} | {}", said(&e.in_one_plane().meet(band()))).unwrap();
            writeln!(out, "{k} {place:?} space {a:?} {b:?} | {}", said(&meet(&e.span(0), &e.span(1), band()))).unwrap();
            if k % 4 == 0 {
                let e = boxed(place, [a, b]);
                writeln!(out, "{k} {place:?} plane-box {a:?} {b:?} | {}", said(&e.in_one_plane().meet(band()))).unwrap();
                writeln!(out, "{k} {place:?} space-box {a:?} {b:?} | {}", said(&meet(&e.span(0), &e.span(1), band()))).unwrap();
            }
        }
    }
}
