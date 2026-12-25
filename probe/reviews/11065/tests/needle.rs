//! Question 2 of the re-run: two pieces of one needle ellipse brought to one vertex by public
//! doors (`split_edge` twice, `fuse`, `kef_minting`), their parameters read off two points.
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use topo::construction::Construct as _;
use topo::{Body, EdgeKey};
fn cert(b: &Body<f64>, e: EdgeKey) -> &geom_brep::EdgeCurve<f64> {
    b.get_curve_geom(b.get_edge(e).unwrap().curve).and_then(topo::CurveGeom::certified).unwrap()
}
fn run(r: f64, psi: f64) -> Result<String, String> {
    let tol = Tol::witness();
    let c = sweep::test_support::prism(vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)], 4.0, tol);
    let c = topo::finish(topo::Built::of(c), tol).map_err(|e| format!("cylinder {e:?}"))?;
    let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, 2.0), Vec3::new(0.0, psi.cos(), psi.sin()), tol);
    let cut = topo::splitting::split(&c, &plane, tol).map_err(|e| format!("cut {e:?}"))?;
    let mut b: Body<f64> = (**cut.above.body().ok_or("no side")?).clone();
    let e = b.edges().map(|(e, _)| e).find(|&e| cert(&b, e).carrier().kind() == geom::CurveKind::Ellipse).ok_or("no ellipse")?;
    let k = cert(&b, e).clone();
    let (t0, t1) = k.params();
    let geom::Curve3::Ellipse(el) = k.carrier() else { unreachable!() };
    let (a, m) = (el.semi_u().max(el.semi_v()), el.semi_u().min(el.semi_v()));
    // The tip: the slowest place of the arc.
    let tip = (0..=20000).map(|i| t0 + (t1 - t0) * f64::from(i) / 20000.0)
        .min_by(|x, y| k.carrier().ders1(*x).1.norm().total_cmp(&k.carrier().ders1(*y).1.norm())).unwrap();
    let d = 0.4e-9 / m;
    let s1 = b.split_edge(e, tip - d, tol).map_err(|e| format!("split 1 {e:?}"))?;
    let e2 = [e, s1.new_edge].into_iter().find(|&x| { let (p, q) = cert(&b, x).params(); p < tip && tip < q }).unwrap();
    let s2 = b.split_edge(e2, tip + d, tol).map_err(|e| format!("split 2 {e:?}"))?;
    let mid = [e, s1.new_edge, s2.new_edge].into_iter().find(|&x| { let (p, q) = cert(&b, x).params(); p < tip && tip < q }).unwrap();
    let ed = b.get_edge(mid).unwrap().clone();
    // On the plane's side: the tip's half and the one after it leave the joint's two ends.
    let mut last = String::new();
    for he in [ed.he_plus, ed.he_minus] {
        let mut x = b.clone();
        let next = x.get_half_edge(he).unwrap().next;
        let joint = topo::Joint::between(&x, he, next).ok_or("no joint")?;
        let keep = x.get_half_edge(he).unwrap().start;
        if let Err(e) = x.fuse(joint, keep, tol) { last = format!("fuse {e:?}"); continue; }
        if let Err(e) = x.kef_minting(he, tol) { last = format!("kef {e:?}"); continue; }
        let left: Vec<_> = [e, s1.new_edge, s2.new_edge].into_iter().filter(|&y| x.get_edge(y).is_some()).collect();
        let (p, q) = (cert(&x, left[0]), cert(&x, left[1]));
        let was = format!("a {a:.2e} b {m:.2e}: pieces {:?} {:?}, one statement {}", p.params(), q.params(), p.stored_carrier().states_as(q.stored_carrier()));
        let j = x.join_edges(Band::linear(tol).unwrap(), tol);
        let joined = j.map(|j| j.iter().map(|j| format!("{:?}", cert(&x, j.kept).params())).collect::<Vec<_>>());
        let spike = k.carrier().eval(tip).distance(k.carrier().eval(tip - d));
        return Ok(format!("{was}\n   join {joined:?}; the tip {tip} stands {spike:.2e} past the vertex"));
    }
    Err(last)
}
#[test]
fn a_needle() {
    for (r, psi) in [(1e-2, 1e-2), (1e-5, 1e-5), (3e-6, 3e-6), (1e-6, 1e-6), (1e-5, 1e-6)] {
        println!("r {r:e} psi {psi:e}: {}", match run(r, psi) { Ok(s) => s, Err(s) => s.chars().take(260).collect() });
    }
}
