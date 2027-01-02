// A ball cut along its own seam, a hair off it: a ring near the seam, its side by a path that arrives aslant.
use ringlab::*;
fn es(l: &geom_core::k_stats::Recorded) -> String { let mut c = std::collections::BTreeMap::new(); for e in &l.escalations { *c.entry(format!("{}{}", e.source.predicate.to_string().replace("topo::", ""), if e.source.terminal_sliver { "!" } else { "" })).or_insert(0) += 1; } format!("{c:?}") }
fn main() {
    std::panic::set_hook(Box::new(|_| {})); let zero = geom_core::Band::linear(tol()).unwrap().zero(); println!("zero {zero:e}");
    let boxes = std::env::args().nth(1).is_some();
    for wall in [Wall::BallY] { for op in [Op::Less, Op::Meet] { for n in [(0.0, 0.0, 1.0), (0.0, 0.0, -1.0)] { for (y, z, r) in [(0.95, 0.07, 0.03), (1.2, 0.07, 0.03), (1.6, 0.08, 0.03), (0.95, -0.07, 0.03)] {
        let sc = Scene { wall, holes: vec![Hole { at: (y, z), r, n: 9, turn: 0.0, back: false }], normal: n, off: 0.0, op, moves: Moves::Cut };
        let show = |g: Result<Got, String>| match g { Err(e) => e, Ok(g) => format!("st{} [{}] open{} {} n{} v{:.9} {}", g.stage, sides(&g.log), g.log.escalations.len(), es(&g.log), g.log.verdicts.len(), g.vol, match g.what { Ok(s) => s, Err(e) => e.chars().take(150).collect() }) };
        println!("== {op:?} {n:?} {y} {z}");
        for d in [0.0, 0.1, 0.45, 0.8, -0.1, -0.45, -0.8] { println!("  {d:5} {}", show(member(&sc, d * zero))); }
        if boxes { for (a, b) in [(0.0, 0.8), (-0.8, 0.8), (-0.1, 0.1)] { println!("  box {a}..{b} {}", show(boxed(&sc, a * zero, b * zero))); } }
    } } } }
}
