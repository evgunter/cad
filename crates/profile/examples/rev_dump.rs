// Fixed-seed random chains in what the BASE admits; prints a running hash per block.
use geom_core::{Interval, Point2, Tol, Vec2};
use profile::*;
use std::hash::{Hash, Hasher};
struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 >> 12; self.0 ^= self.0 << 25; self.0 ^= self.0 >> 27; self.0.wrapping_mul(0x2545F4914F6CDD1D) }
    fn b(&mut self, k: usize) -> usize { ((self.n() >> 33) as usize) % k }
    fn f(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * ((self.n() >> 11) as f64 / (1u64 << 53) as f64) }
}
fn pt(r: &mut R) -> Point2<f64> { Point2::new(r.b(11) as f64 - 5.0, r.b(11) as f64 - 5.0) }
fn tg(r: &mut R) -> Target<f64> { match r.b(5) { 0 => Target::Start, 1 => Target::StartArriving, _ => Target::Point(pt(r)) } }
fn side(r: &mut R) -> ArcSide { if r.b(2) == 0 { ArcSide::Left } else { ArcSide::Right } }
fn wind(r: &mut R) -> ArcSweep { if r.b(2) == 0 { ArcSweep::Ccw } else { ArcSweep::Cw } }
fn spec(r: &mut R, aim: bool, take: bool) -> ArcData<f64> {
    loop {
        match r.b(7) {
            0 if aim => { let b = if r.b(6) == 0 { 0.0 } else { r.f(-1.5, 1.5) }; return ArcData::Bulge { target: tg(r), b } }
            1 if aim => return ArcData::Via { q: pt(r), target: tg(r) },
            2 if aim => {
                // a centre level between the tip and a point is rare by chance; leave to grid
                return ArcData::Center { c: pt(r), winding: wind(r), target: tg(r) } }
            3 if take => return ArcData::Sweep { r: r.f(0.5, 3.0), side: side(r), angle: r.f(0.2, 5.5) },
            4 if take => return ArcData::ArcLen { r: r.f(0.5, 3.0), side: side(r), len: r.f(0.3, 3.0) },
            5 if take => return ArcData::End { target: tg(r) },
            6 => return ArcData::Radius { r: r.f(0.5, 3.0), side: side(r) },
            _ => {}
        }
    }
}
fn cand(r: &mut R, directed: bool, leg_end: bool) -> Step<f64> {
    let (aim, take) = (!directed, directed);
    match r.b(17) {
        0 => Step::Angle(r.b(8) as f64 * std::f64::consts::FRAC_PI_4),
        1 => Step::Toward { dx: r.b(3) as f64 - 1.0, dy: r.b(3) as f64 - 0.5 },
        2 | 3 => Step::Tangent,
        4 => Step::Cusp,
        5 => Step::Turn(r.f(-2.0, 2.0)),
        6 => Step::Line(r.f(0.5, 5.0)),
        7 => Step::LineTo(tg(r)),
        8 => Step::EllipseTo { c: pt(r), along: Vec2::new(0.6, 0.8), factor: 0.5, winding: wind(r), target: tg(r) },
        9 => Step::TangentArcTo(tg(r)),
        10 => Step::ArcOnto(tg(r)),
        11 => Step::Fillet { radius: r.f(0.2, 1.5) },
        12 => Step::At(pt(r)),
        13 => if r.b(2) == 0 { Step::ArcFillet { spec: spec(r, aim, take), radius: r.f(0.2, 1.0) } } else { Step::CloseTo },
        _ => { let _ = leg_end; Step::ArcTo(spec(r, aim, take)) }
    }
}
fn main() {
    let tol = Tol::witness();
    let mut r = R(0x1234_5678_9abc_def1);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let (mut n, mut okl, mut oko, mut aimed_ok, mut taken_ok) = (0u64, 0, 0, 0, 0);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for chain in 0..60_000 {
        let mut steps = vec![Step::At(pt(&mut r))];
        if chain % 2 == 0 { steps = vec![Step::At(pt(&mut r)), Step::LineTo(Target::Point(pt(&mut r)))]; }
        for _ in 0..7 {
            let mut grew = false;
            for _ in 0..5 {
                let directed = matches!(steps.last(), Some(Step::Angle(_) | Step::Toward { .. } | Step::Tangent | Step::Cusp | Step::Turn(_)))
                    || (matches!(steps.last(), Some(Step::At(_))) && steps.len() > 1);
                let c = cand(&mut r, directed, false);
                let mut next = steps.clone(); next.push(c);
                let a = replay(&next, tol); let b = replay_open(&next, tol);
                let i: Vec<Step<Interval>> = next.iter().map(|s| s.fixture_at(geom_core::Real::from_f64)).collect();
                let ib = if n % 3 == 0 { format!("{:?}{:?}", replay(&i, tol).map_err(|e| e.to_string()), replay_open(&i, tol).map_err(|e| e.to_string())) } else { String::new() };
                { let mut l = format!("{a:?}|{b:?}|{ib}"); while let Some(i) = l.find("arc spec as ") { let j = l[i..].find('"').map_or(l.len(), |j| i + j); l.replace_range(i..j, ""); } l.hash(&mut h); n += 1; if let Ok(k) = std::env::var("K") { let k: u64 = k.parse().unwrap(); if n <= k { let mut g = std::collections::hash_map::DefaultHasher::new(); l.hash(&mut g); println!("#{n} {:016x} {next:?} => {}", g.finish(), l.chars().take(700).collect::<String>()); } } }
                for e in [a.as_ref().err(), b.as_ref().err()].into_iter().flatten() {
                    let k = match &e.kind { ReplayErrorKind::Path(p) => format!("{:?}", p.kind()), _ => "Transition".into() };
                    *kinds.entry(k).or_default() += 1;
                }
                if a.is_ok() || b.is_ok() { if let Step::ArcTo(s) = c { if directed { taken_ok += 1 } else { let _ = s; aimed_ok += 1 } } }
                if a.is_ok() { okl += 1; break; }
                let grows = b.is_ok() || matches!(&b.as_ref().err().unwrap().kind, ReplayErrorKind::Transition { verb: None, .. });
                if b.is_ok() { oko += 1 }
                if grows { steps = next; grew = true; break; }
            }
            if !grew { break }
        }
        if chain % 6000 == 5999 { println!("{chain} {:016x} n={n}", h.finish()); }
    }
    println!("loops {okl} open {oko} aimed {aimed_ok} taken {taken_ok} {kinds:?}");
}
