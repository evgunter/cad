use hunt::*;
// one <family> <seed>: the drawn pieces, the oracle against sampling, and against the kernel piece by piece.
fn main() {
    let v: Vec<String> = std::env::args().collect();
    let (a, b) = hunt::cases::case(&v[1], v[2].parse().unwrap()).unwrap();
    for (n, s) in [("a", &a), ("b", &b)] { for p in &s.0 {
        println!("{n} piece:"); for w in [0., 1.] { println!("   {:?}", p.profile.iter().map(|&(x,y)| p.at(x,y,w)).collect::<Vec<_>>()); } } }
    let mut r = Rng(9); let n = 2_000_000; let mut hit = 0u32;
    let (pa, pb): (Vec<_>, Vec<_>) = (a.0.iter().map(Piece::planes).collect(), b.0.iter().map(Piece::planes).collect());
    let mut f = || (r.next() >> 11) as f64 / (1u64 << 53) as f64;
    let inside = |ps: &Vec<Vec<(V, f64)>>, x: V| ps.iter().any(|p| p.iter().all(|&(m, d)| dot(m, x) < d));
    for _ in 0..n { let x = [f()*4.+2., f()*7.+1., f()*5.]; if inside(&pa, x) && inside(&pb, x) { hit += 1; } }
    println!("meet: oracle {:.6} sampled {:.6}", a.meet(&b), 140. / 64. * f64::from(hit) / n as f64);
    let y = b.body().unwrap();
    let mut sum = 0.;
    for p in &a.0 { let one = Solid(vec![p.clone()]); let g = six(&one.body().unwrap(), &y, (one.vol(), b.vol(), one.meet(&b)));
        println!("  by piece: oracle {:.6} kernel {:?}", one.meet(&b), g); sum += one.meet(&b); }
    println!("sum {sum:.6}");
    let x = a.body().unwrap();
    println!("vols a {} b {}", a.vol(), b.vol());
    for (g, n) in six(&x, &y, (a.vol(), b.vol(), a.meet(&b))).iter().zip(NAMES) { println!("{n} {g}"); }
    for (n, r) in [("a∪b", topo::union(&x, &y, tol())), ("a−b", topo::subtract(&x, &y, tol())), ("a∩b", topo::intersect(&x, &y, tol()))] {
        match r { Err(e) => println!("{n}: {}", format!("{e:?}").chars().take(900).collect::<String>()),
          Ok(topo::BooleanResult::Body(r)) => { println!("{n}: verts {} edges {} faces {}", r.body.vertices().count(), r.body.edges().count(), r.body.faces().count());
            for (_, q) in r.body.points() { println!("    {:?}", [q.x*4., q.y*4., q.z*4.]); } } _ => println!("{n}: empty") }
    }
}
