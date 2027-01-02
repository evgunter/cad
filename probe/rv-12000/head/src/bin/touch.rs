// A ring the cut reaches at some members alone: a closed edge at its middle, a sector's straight edge, a corner.
use ringlab::*;
fn main() { std::panic::set_hook(Box::new(|_| {})); let e = 1e-9; let only: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let cap = { let m = { let l = (1.0f64 + 0.09 + 0.04).sqrt(); [1.0 / l, 0.3 / l, 0.2 / l] }; (1.0f64 - 0.01).sqrt() * m[2] + 0.1 * (1.0 - m[2] * m[2]).sqrt() };
    let h = |at, r, n, turn| Hole { at, r, n, turn, back: false }; let mut i = 0;
    for (wall, hole, normal, off) in [(Wall::BallY, h((0.3, 0.2), 0.1, 9, 0.0), (0.0, 0.0, 1.0), cap), (Wall::Ball, h((0.3, 0.2), 0.1, 9, 0.0), (0.0, 0.0, 1.0), cap), (Wall::Cone, h((0.25, 0.0), 0.125, 8, 0.0), (0.0, 1.0, 0.0), 0.375), (Wall::Torus, h((0.125, 0.0), 0.125, 8, 0.0), (0.0, 1.0, 0.0), 0.25), (Wall::Rod(0.4), h((0.0, 0.25), 0.125, 4, 0.0), (0.0, 0.0, 1.0), 0.375)] {
        for op in [Op::Less, Op::Meet] { for (lo, hi) in [(0.0, 1e3), (-1e3, 0.0), (-0.5, 0.5), (-1e3, 1e3), (-1e4, 12.0), (0.0, 15.0), (20.0, 1e3)] {
            i += 1; if i % 4 != only { continue }
            let sc = Scene { wall, holes: vec![hole], normal, off, op, moves: Moves::Cut };
            let b = boxed(&sc, lo * e, hi * e); let ms: Vec<String> = [lo, 0.5 * (lo + hi), hi].iter().map(|m| member(&sc, m * e).map_or_else(|e| e, |g| format!("st{}[{}]{}", g.stage, sides(&g.log), if g.what.is_ok() { "" } else { "ref" }))).collect();
            println!("{wall:?} {op:?} {lo}..{hi}: {} members {ms:?}", match b { Err(e) => e, Ok(g) => format!("{} [{}] open{} {:?}", if g.what.is_ok() { "BUILT" } else { "ref" }, sides(&g.log), g.log.escalations.len(), g.log.escalations.first().map(|e| e.source.predicate.to_string())) });
    } } } }
