//! Bodies aimed at one claim each.
use crate::*;

fn turned(ps: &[(f64, f64, f64)], rev: Revolution<f64>) -> AtRestBody<f64> {
    rest(revolved_about_y(mm(ps, 1.0), rev, Tol::witness())).unwrap()
}
/// The flat faces whose plane is square to `y` at the height `y0` (mm).
fn level(b: &AtRestBody<f64>, axis: usize, h: f64) -> Vec<FaceKey> {
    b.faces().map(|(k, _)| k).filter(|&k| matches!(b.face_surface(k), Ok(Surface::Plane { frame })
        if v3(frame.axis())[axis].abs() > 0.9999 && (p3(frame.origin())[axis] - h * 1e-3).abs() < 1e-9)).collect()
}
pub fn report(what: &str, b: &AtRestBody<f64>, faces: &[FaceKey], t: f64) -> Option<topo::Shelled<f64>> {
    let got = catch_unwind(AssertUnwindSafe(|| open(b, t * 1e-3, faces)));
    match got {
        Err(p) => { println!("T\t{what}\tt{t}\tPANIC {:?}", p.downcast_ref::<String>()); None }
        Ok(Err(e)) => { println!("T\t{what}\tt{t}\tREFUSED {}", e.to_string().replace('\n', " ")); None }
        Ok(Ok(s)) => {
            let c = check(b, &s.body, faces, t * 1e-3, 1.0, 2500, &mut Rng(7));
            println!("T\t{what}\tt{t}\t{}\tvol {:.5} mesh {:.4} tier3 {} twice {} pts {}/{} skip {} mesh {} {:?}", if c.wrong.is_empty() && c.twice == 0 { "OK" } else { "WRONG" }, c.vol.0 * 1e9, c.meshvol * 1e9, topo::validate_geometric(&s.body, Tol::witness()).is_ok(), c.twice, c.wrong.len(), c.tried, c.skipped, c.mesh, c.wrong.iter().take(3).map(|(p, w)| (mul(*p, 1e3), *w)).collect::<Vec<_>>());
            Some(s)
        }
    }
}

/// A flange that hangs over an opening, its tip where the inner side of the
/// leaning wall runs on past the opened face.
#[test]
fn flange() {
    for (tip, under) in [(22.0, 10.1), (22.02, 10.05), (21.99, 10.05), (21.5, 10.1), (22.3, 10.1), (22.0, 10.4)] {
        for t in [1.0] {
            let b = turned(&[(0., 0., 0.), (20., 0., 0.), (23., 10., 0.), (10., 10., 0.), (10., 15., 0.), (tip, under, 0.), (tip, 22., 0.), (0., 22., 0.)], Revolution::Partial(3.0));
            let ledge = level(&b, 1, 10.0);
            report(&format!("flange tip {tip} under {under}"), &b, &ledge, t);
        }
    }
    // Wider: a thick wall and a steep lean.
    for (tip, under) in [(24.0, 10.2), (24.6, 10.2), (25.0, 10.2), (23.0, 10.2)] {
        let b = turned(&[(0., 0., 0.), (20., 0., 0.), (28., 10., 0.), (10., 10., 0.), (10., 18., 0.), (tip, under, 0.), (tip, 30., 0.), (0., 30., 0.)], Revolution::Partial(3.0));
        report(&format!("steep flange tip {tip} under {under}"), &b, &level(&b, 1, 10.0), 3.0);
    }
}

/// The same in flat walls, the arm narrower than the bar.
#[test]
fn arm() {
    let tol = Tol::witness();
    for x in [-2.0, -1.99, -1.0, -2.3] {
        let ps: Vec<_> = [(-3., 10.), (0., 0.), (40., 0.), (40., 20.), (x, 20.), (x, 10.1), (25., 14.), (25., 5.), (20., 5.), (20., 10.)].iter().map(|&(x, y)| (x, y, 0.0)).collect();
        let b = rest(prism(mm(&ps, 1.0), 0.04, tol)).unwrap();
        let mut c = b;
        for z0 in [-10.0, 30.0] {
            let cut = rest(prism_at(mm(&[(-10., 10.0, 0.), (24., 10.0, 0.), (24., 30., 0.), (-10., 30., 0.)], 1.0), z0 * 1e-3, 0.02, tol)).unwrap();
            c = match topo::subtract(&c, &cut, tol) { Ok(b) => b.body().unwrap().body.clone(), Err(e) => { println!("T\tarm {x}\tno body {e}"); return; } };
        }
        report(&format!("arm at {x}"), &c, &level(&c, 1, 10.0), 1.0);
    }
}

/// Leans about the band: the wall leans by `k`, so its end stands `k·t`.
#[test]
fn band() {
    let tol = Tol::witness();
    let eps = tol.eps();
    println!("eps {eps:e}");
    for t in [0.5, 2.0] {
        for f in [0.0, 0.3, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, 100.0, 1e4, -0.9, -3.0, -11.0, -100.0] {
            // The walls' top moves over by `k·h`.
            let k = f * eps / (t * 1e-3);
            let h = 30.0;
            let mut said = Vec::new();
            for start in 0..4 {
                let mut ps = vec![(0., 0., 0.), (40., 0., 0.), (40. + k * h, h, 0.), (0., h, 0.)];
                ps.rotate_left(start);
                let b = match rest(prism(mm(&ps, 1.0), 0.03, tol)) { Ok(b) => b, Err(e) => { said.push(e.chars().take(60).collect()); continue; } };
                let top = b.faces().map(|(q, _)| q).filter(|&q| matches!(b.face_surface(q), Ok(Surface::Plane { frame }) if frame.axis().y.abs() > 0.9999 && (frame.origin().y - h * 1e-3).abs() < 1e-7)).collect::<Vec<_>>();
                said.push(match open(&b, t * 1e-3, &top) { Ok(s) => format!("{} ends {} struts", s.naming.rims[0].ends.len(), s.naming.rims[0].struts.len()), Err(e) => format!("{e:?}").chars().take(70).collect() });
            }
            said.sort(); said.dedup();
            println!("T\tband t{t} lean {f} eps\t{said:?}");
        }
    }
}

/// Points of every spline end against its definition: `d` in from the wall
/// along its normal, with the foot on the cut.
#[test]
fn patches() {
    let tol = Tol::witness();
    let mut worst: f64 = 0.0;
    let mut n = 0;
    for cone in [0.0, 5.0, -5.0, 20.0, -20.0] {
        for deg in [0.5, 10.0, 35.0, 55.0] {
            for shape in 0..3 {
                let ps: Vec<(f64, f64, f64)> = match shape { 0 => vec![(-15., 0., 1.0), (15., 0., 1.0)], 1 => vec![(-15., 0., 1.0), (15., 0., 0.)], _ => vec![(-15., 0., f64::tan(0.35)), (10., -5., 0.), (0., 15., 0.)] };
                let b = rest(prism(mm(&ps, 1.0), 0.1, tol)).unwrap();
                let b = if cone == 0.0 { b } else if shape == 0 { frustum(15.0, 15.0 + 100.0 * f64::tan(f64::to_radians(cone * 0.4)), 100.0, [0.; 3], 1.0).unwrap() } else { continue };
                let k = f64::tan(f64::to_radians(deg));
                let nn = unit([k * 0.6, k * 0.8, 1.0]);
                let at = [0.0, 0.0, 0.05];
                let Ok(c) = below(&b, at, nn) else { continue };
                let mouth: Vec<FaceKey> = c.faces().map(|(f, _)| f).filter(|&f| matches!(c.face_surface(f), Ok(Surface::Plane { frame }) if norm(cross(v3(frame.axis()), nn)) < 1e-9)).collect();
                let t = 2.0e-3;
                let what = format!("patch cone {cone} cut {deg} shape {shape}");
                let s = match open(&c, t, &mouth) { Ok(s) => s, Err(e) => { println!("T\t{what}\tREFUSED {}", e.to_string().chars().take(110).collect::<String>()); continue; } };
                let sk = skin(&s.body, 1e-5).unwrap();
                for end in &s.naming.rims[0].ends {
                    let surf = s.body.face_surface(end.face).unwrap();
                    let Surface::Nurbs(net) = surf else { continue };
                    n += 1;
                    let wall = { let rec = s.body.get_edge(end.edges[0]).unwrap(); [rec.he_plus, rec.he_minus].map(|he| { let l = s.body.get_half_edge(he).unwrap().parent_loop; s.body.get_loop(l).unwrap().face }).into_iter().find(|f| *f != end.face).unwrap() };
                    let wall = s.body.face_surface(wall).unwrap().clone();
                    let mut bad: f64 = 0.0;
                    for i in 0..=40 { for j in 0..=4 {
                        let (u, v) = (i as f64 / 40.0, j as f64 / 4.0);
                        let p = p3(net.eval(u, v));
                        let (d, foot) = chart(&wall, p).unwrap();
                        bad = bad.max((d.abs() - v * t).abs()).max(dot(sub(foot, at), nn).abs());
                    } }
                    // The mesh of the end turns out of the wall: up.
                    let up = sk.tris[&end.face].iter().filter(|[a, b, c]| dot(cross(sub(*b, *a), sub(*c, *a)), nn) <= 0.0).count();
                    worst = worst.max(bad);
                    if bad > 1e-12 || up > 0 { println!("T\t{what}\tBAD off {bad:e}, {up} turned"); }
                }
            }
        }
    }
    println!("T\tpatches {n}, worst {worst:e} m");
}

/// The cost of named shells, the least of a few runs.
#[test]
fn cost() {
    let tol = Tol::witness();
    let rect = [(0., 0., 0.), (60., 0., 0.), (60., 40., 0.), (0., 40., 0.)];
    let block = || rest(prism(mm(&rect, 1.0), 0.03, tol)).unwrap();
    let round = |b: &AtRestBody<f64>, e: Vec<EdgeKey>, r: f64| fillet_edges(b, &e, r * 1e-3, tol).unwrap().body;
    let plain = block();
    let cup = round(&plain, verticals(&plain), 4.0);
    let top_only = { let at: BTreeMap<_, _> = plain.vertex_points().collect(); let e = plain.edges().map(|(k, _)| k).filter(|&e| { let (p, q) = plain.edge_vertices(e).unwrap(); at[&p].z + at[&q].z < 0.05 }).collect(); round(&plain, e, 4.0) };
    let all = round(&plain, plain.edges().map(|(k, _)| k).collect(), 4.0);
    let lean = |b: &AtRestBody<f64>| drafted(b, &sides(b), 5.0, 0.0).unwrap();
    let rows = [("plain box", plain.clone()), ("upright cup, r4 corners", cup.clone()), ("box, floor and corners r4", top_only), ("box, all r4", all), ("drafted 5, sharp", lean(&plain)), ("drafted 5, r4 corners", lean(&cup))];
    for (what, b) in rows {
        let top = level(&b, 2, 30.0);
        let mut best = f64::INFINITY;
        let mut how = String::new();
        let start = Instant::now();
        for _ in 0..7 {
            let c = Instant::now();
            how = match open(&b, 2e-3, &top) { Ok(_) => "opens".into(), Err(e) => format!("refuses {}", e.to_string().chars().take(60).collect::<String>()) };
            best = best.min(c.elapsed().as_secs_f64());
            if start.elapsed().as_secs_f64() > 10.0 { break; }
        }
        println!("COST\t{what}\t{:.4} s\t{how}", best);
    }
}
