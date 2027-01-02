use ringlab::*;
fn main() { let a: Vec<f64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let zero = 1e-9;
    let sc = Scene { wall: Wall::BallY, holes: vec![Hole { at: (a[0], a[1]), r: a[2], n: 9, turn: 0.0, back: false }], normal: (0.0, 0.0, -1.0), off: 0.0, op: Op::Less, moves: Moves::Cut };
    let g = if a.len() == 4 { member(&sc, a[3] * zero) } else { boxed(&sc, a[3] * zero, a[4] * zero) };
    match g { Err(e) => println!("{e}"), Ok(g) => { println!("st{} [{}] n{} {:?}", g.stage, sides(&g.log), g.log.verdicts.len(), g.what); for e in &g.log.escalations { println!("   {:?}", e.source); } } } }
