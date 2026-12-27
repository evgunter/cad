use geom_core::Tol; use topo::test_support as fx; use topo::{BooleanOp, BooleanResult}; use sweep::test_support as st;
fn tol() -> Tol { Tol::witness() }
fn up(p: &[(f64, f64)], z: (f64, f64)) -> topo::AtRestBody<f64> { st::finished("p", fx::prism_z::<f64>(p, z.0, z.1, tol()).body, tol()) }

type Poly = Vec<((f64, f64), f64)>;
fn arc(p: &Poly, z: (f64, f64)) -> topo::AtRestBody<f64> { st::finished("p", st::prism_at(p.iter().map(|&((x, y), b)| (geom_core::Point2::new(x, y), b)).collect(), z.0, z.1 - z.0, tol()), tol()) }
fn main() {
    let sq = |x: f64, y: f64, w: f64| vec![(x, y), (x + w, y), (x + w, y + w), (x, y + w)];
    let st_ = |p: &[(f64, f64)]| -> Poly { p.iter().map(|&q| (q, 0.0)).collect() };
    let mut arced: Poly = st_(&[(1.5, 0.0), (2.5, 0.0), (2.0, 1.0)]); arced[0].1 = -0.1;
    let mut docs: Vec<(&str, Vec<Poly>)> = vec![("arc", vec![arced]),
        ("two tris", vec![st_(&[(1.0, 0.0), (1.5, 1.0), (0.5, 1.0)]), st_(&[(2.5, 0.0), (3.0, 1.0), (2.0, 1.0)])]),
        ("two tris swapped", vec![st_(&[(2.5, 0.0), (3.0, 1.0), (2.0, 1.0)]), st_(&[(1.0, 0.0), (1.5, 1.0), (0.5, 1.0)])]),
        ("three tris", vec![st_(&[(0.75, 0.0), (1.0, 1.0), (0.5, 1.0)]), st_(&[(2.0, 0.0), (2.25, 1.0), (1.75, 1.0)]), st_(&[(3.0, 0.0), (3.25, 1.0), (2.75, 1.0)])]),
        ("kite", vec![st_(&[(1.5, 0.0), (2.0, -0.25), (2.5, 0.0), (2.0, 1.0)])])];
    for (name, tools) in docs.drain(..) { for start in 0..tools[0].len() { for (zn, z) in [("through", (-1.0, 2.0)), ("half", (0.5, 2.0))] {
        let a = up(&sq(0.0, 0.0, 4.0), (0.0, 1.0));
        let mut lumps = tools.iter().map(|t| { let mut t = t.clone(); let l = t.len(); t.rotate_left(start % l); arc(&t, z) });
        let mut b = lumps.next().unwrap(); for l in lumps { let Ok(BooleanResult::Body(u)) = topo::union(&b, &l, tol()) else { panic!("tool") }; b = u.body; }
        // the kept part as a plate less the tool, met with a wider plate too
        let wide = up(&sq(-1.0, -1.0, 6.0), (0.0, 1.0));
        let Ok(BooleanResult::Body(c)) = topo::subtract(&wide, &b, tol()) else { println!("{name} wide refuses"); continue }; let c = c.body;
        for (on, o, x, y) in [("a-b", BooleanOp::Subtract, &a, &b), ("a*(w-b)", BooleanOp::Intersect, &a, &c), ("(w-b)*a", BooleanOp::Intersect, &c, &a)] {
            let n = fx::boolean_segment_sites(o, x, y, tol()).ok().flatten().map_or(0, |(_, s)| s.len());
            let mut bad = vec![]; let mut why = String::new();
            for by in 0..n.max(1) { topo::join_segments_in_order(Some((0..n).map(|i| (i + by) % n).collect()));
                match topo::boolean_op_with(o, x, y, topo::SweepStrategy::Realized, tol()) { Ok(_) => {} Err(e) => { bad.push(by); why = format!("{e:?}").chars().take(110).collect() } }
                topo::join_segments_in_order(None); }
            println!("{name} start {start} {zn} {on}: {}/{n} refuse {bad:?} {why}", bad.len());
        }
    } } }
    println!("done");
}
