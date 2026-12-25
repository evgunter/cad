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
    let rows = [("plain box", plain.clone()), ("upright cup, r4 corners", cup.clone()), ("box, floor and corners r4", top_only), ("box, all r4", all), ("drafted 5, sharp", lean(&plain)), ("drafted 5, r4 corners", { let l = lean(&plain); let e = climbing(&l, 1e-3); round(&l, e, 4.0) })];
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

/// A round bar cut on a slant, made two ways and cut at every azimuth.
#[test]
fn bars() {
    let tol = Tol::witness();
    for (made, b) in [
        ("two arcs", rest(prism(mm(&[(-15., 0., 1.0), (15., 0., 1.0)], 1.0), 0.08, tol)).unwrap()),
        ("three arcs", rest(prism(mm(&[(15., 0., f64::tan(std::f64::consts::PI / 6.0)), (-7.5, 12.990381056766578, f64::tan(std::f64::consts::PI / 6.0)), (-7.5, -12.990381056766578, f64::tan(std::f64::consts::PI / 6.0))], 1.0), 0.08, tol)).unwrap()),
        ("turned", frustum(15.0, 15.0, 80.0, [0.; 3], 1.0).unwrap()),
    ] {
        for deg in [2.0, 20.0, 45.0] {
            for az in [0.0, 30.0, 90.0, 210.0f64] {
                let k = f64::tan(f64::to_radians(deg));
                let n = [k * az.to_radians().cos(), k * az.to_radians().sin(), 1.0];
                let c = match below(&b, [0., 0., 0.035], n) { Ok(c) => c, Err(e) => { println!("T\tbar {made} {deg} {az}\tNOBODY {e}"); continue; } };
                let nn = unit(n);
                let mouth: Vec<FaceKey> = c.faces().map(|(f, _)| f).filter(|&f| matches!(c.face_surface(f), Ok(Surface::Plane { frame }) if norm(cross(v3(frame.axis()), nn)) < 1e-9)).collect();
                for t in [0.5, 2.0] {
                    let s = match open(&c, t * 1e-3, &mouth) { Ok(s) => { let v = vol(&s.body).unwrap(); format!("opens {:.4} faces {}", v.0 * 1e9, s.body.faces().count()) } Err(e) => format!("REFUSED {}", e.to_string().chars().take(200).collect::<String>()) };
                    println!("T\tbar {made} edges {} slant {deg} az {az} t{t}\t{s}", c.edges().count());
                }
            }
        }
    }
}

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    rest(prism_at(mm(&[(x.0, y.0, 0.), (x.1, y.0, 0.), (x.1, y.1, 0.), (x.0, y.1, 0.)], 1.0), z.0 * 1e-3, (z.1 - z.0) * 1e-3, Tol::witness())).unwrap()
}
fn joined(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    Ok(topo::union(a, b, Tol::witness()).map_err(|e| format!("{e}"))?.body().ok_or("empty")?.body.clone())
}

/// [`arm`] at a lean of 45 degrees and a 3 mm wall: the wall's end stops
/// short of the arm's tip and its inner side runs on through it.
#[test]
fn arm_steep() {
    let tol = Tol::witness();
    for (x, y) in [(-7.7, 10.2), (-7.0, 10.2), (-6.5, 10.5), (-5.0, 10.2), (-8.5, 10.2)] {
        let ps: Vec<_> = [(-10., 10.), (8., -8.), (40., -8.), (40., 40.), (x, 40.), (x, y), (25., 14.), (25., 5.), (14., 5.), (14., 10.)].iter().map(|&(x, y)| (x, y, 0.0)).collect();
        let mut c = rest(prism(mm(&ps, 1.0), 0.06, tol)).unwrap();
        for z0 in [-10.0, 40.0] {
            let cut = rest(prism_at(mm(&[(-20., 10.0, 0.), (24., 10.0, 0.), (24., 50., 0.), (-20., 50., 0.)], 1.0), z0 * 1e-3, 0.03, tol)).unwrap();
            c = match topo::subtract(&c, &cut, tol) { Ok(b) => b.body().unwrap().body.clone(), Err(e) => { println!("T\tarm_steep {x}\tno body {e}"); return; } };
        }
        if let Some(s) = report(&format!("arm_steep tip ({x},{y})"), &c, &level(&c, 1, 10.0), 3.0) {
            // A point just inside the tip's corner.
            let sk = skin(&s.body, 1e-5).unwrap();
            for d in [0.1, 0.3] { println!("T\t  winding at ({:.1},{:.1},30): {:?}", x + d, y + 2.0 * d, sk.read([(x + d) * 1e-3, (y + 2.0 * d) * 1e-3, 0.03])); }
            println!("T\t  union with a far block: {:?}", topo::union(&s.body, &boxed((60., 70.), (0., 10.), (0., 10.)), tol).map(|_| ()).map_err(|e| e.to_string()));
        }
    }
}

/// A block that hangs over the high side of a slanted round mouth, so the
/// rational end there runs up into it.
#[test]
fn overhang() {
    let tol = Tol::witness();
    for (reach, gap) in [(13.0, 0.2), (12.2, 0.2), (13.0, 1.0), (11.0, 0.2)] {
        let bar = below(&frustum(15.0, 15.0, 80.0, [0.; 3], 1.0).unwrap(), [0., 0., 0.035], [-1., 0., 1.]).unwrap();
        // z >= 35 + x + gap, x in 0..reach
        let peg = rest(prism(mm(&[(0., 0., 0.), (reach, 0., 0.), (reach, 60., 0.), (0., 60., 0.)], 1.0), 0.012, tol)).unwrap();
        let m = RigidMotion::squared(Point3::new(0.0, 0.006, 0.02), Vec3::new(0.0, -1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let peg = peg.moved_by(&topo::Isometry::Proper(m), tol).unwrap();
        let s = skin(&peg, 1e-5).unwrap();
        let peg = { let p = topo::split(&peg, &topo::SplitPlane { origin: Point3::new(reach * 1e-3, 0., (35.0 + reach + gap) * 1e-3), normal: UnitVec3::squared(Vec3::new(0.9, 0., -1.)) }, tol).unwrap(); match p.below { topo::SplitPart::Body(b) => b, _ => panic!() } };
        let gantry = joined(&boxed((-0.0, 32.), (-8., 8.), (70., 82.)), &boxed((20., 32.), (-8., 8.), (2., 75.))).unwrap();
        let foot = boxed((5., 30.), (-7., 7.), (3., 14.));
        let made = joined(&peg, &gantry).and_then(|b| joined(&b, &foot)).and_then(|b| joined(&b, &bar));
        let b = match made { Ok(b) => b, Err(e) => { println!("T\toverhang {reach} {gap}\tNOBODY {e} {:?}", (s.lo, s.hi)); continue; } };
        let nn = unit([-1., 0., 1.]);
        let mouth: Vec<FaceKey> = b.faces().map(|(f, _)| f).filter(|&f| matches!(b.face_surface(f), Ok(Surface::Plane { frame }) if norm(cross(v3(frame.axis()), nn)) < 1e-9 && dot(sub(p3(frame.origin()), [0., 0., 0.035]), nn).abs() < 1e-8)).collect();
        println!("T\toverhang mouths {}", mouth.len());
        if let Some(s) = report(&format!("overhang reach {reach} gap {gap}"), &b, &mouth, 3.0) {
            let sk = skin(&s.body, 1e-5).unwrap();
            println!("T\t  winding at the end {:?}", sk.read([0.0125, 0.0, 0.0499]));
        }
    }
}

/// Every set of faces of some small bodies, opened.
#[test]
fn subsets() {
    std::panic::set_hook(Box::new(|_| {}));
    let pi = std::f64::consts::PI;
    let bodies = [
        ("box", boxed((0., 40.), (0., 30.), (0., 20.))),
        ("wedge prism", rest(prism(mm(&[(0., 0., 0.), (40., 0., 0.), (20., 30., 0.)], 1.0), 0.02, Tol::witness())).unwrap()),
        ("half cylinder, turned", turned(&[(0., 0., 0.), (20., 0., 0.), (20., 25., 0.), (0., 25., 0.)], Revolution::Partial(pi))),
        ("quarter cylinder, turned", turned(&[(0., 0., 0.), (20., 0., 0.), (20., 25., 0.), (0., 25., 0.)], Revolution::Partial(pi / 2.0))),
        ("half cone, turned", turned(&[(0., 0., 0.), (20., 0., 0.), (15., 25., 0.), (0., 25., 0.)], Revolution::Partial(pi))),
        ("half ring, turned", turned(&[(8., 0., 0.), (20., 0., 0.), (20., 25., 0.), (8., 25., 0.)], Revolution::Partial(pi))),
        ("half ball zone", turned(&[(0., 0., 0.), (20., 0., 0.2), (20., 20., 0.), (0., 20., 0.)], Revolution::Partial(pi))),
        ("D bar", rest(prism(mm(&[(-15., 0., 1.0), (15., 0., 0.0)], 1.0), 0.03, Tol::witness())).unwrap()),
        ("cylinder", turned(&[(0., 0., 0.), (20., 0., 0.), (20., 25., 0.), (0., 25., 0.)], Revolution::Full)),
        ("round-cornered box", { let b = boxed((0., 40.), (0., 30.), (0., 20.)); let e = verticals(&b); fillet_edges(&b, &e, 5e-3, Tol::witness()).unwrap().body }),
    ];
    for (what, b) in bodies {
        let ch = charts(&b);
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for set in 1u32..(1 << ch.len()) - 1 {
            if set.count_ones() > 4 { continue; }
            let pick: Vec<usize> = (0..ch.len()).filter(|i| set >> i & 1 == 1).collect();
            let faces: Vec<FaceKey> = pick.iter().flat_map(|&i| ch[i].clone()).collect();
            let got = catch_unwind(AssertUnwindSafe(|| open(&b, 2e-3, &faces)));
            let how = match &got {
                Err(_) => "PANIC".to_string(),
                Ok(Err(e)) => { let e = e.to_string(); format!("REFUSED {}", e.split(": ").nth(1).unwrap_or(&e).chars().take(70).collect::<String>()) }
                Ok(Ok(s)) => { let c = catch_unwind(AssertUnwindSafe(|| check(&b, &s.body, &faces, 2e-3, 1.0, 60, &mut Rng(9)))); match c { Err(_) => "CHECKPANIC".into(), Ok(c) if c.wrong.is_empty() && c.twice == 0 && c.mesh == "ok" => "OK".into(), Ok(c) => format!("WRONG {} {}/{}", c.mesh, c.wrong.len(), c.tried) } }
            };
            if how.starts_with("PANIC") || how.starts_with("WRONG") || how == "CHECKPANIC" {
                let kinds: Vec<_> = pick.iter().map(|&i| { let f = ch[i][0]; let c = b.face_surface(f).unwrap(); format!("{:?}", c.kind()) + &match c { Surface::Plane { frame } => format!("{:.1?}", v3(frame.axis())), _ => String::new() } }).collect();
                println!("T\tsubsets {what}\t{how}\t{pick:?} {}", kinds.join(" "));
            }
            *count.entry(how).or_default() += 1;
        }
        println!("T\tsubsets {what}: {} surfaces\t{count:?}", ch.len());
    }
}

/// Ordinary bodies that the survey says opened before.
#[test]
fn losses() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    let pi = std::f64::consts::PI;
    let ex = |p: &[(f64, f64, f64)], h: f64| rest(prism(mm(p, 1.0), h * 1e-3, tol)).unwrap();
    let side = |b: &AtRestBody<f64>, at: V, n: V| -> Vec<FaceKey> {
        let n = unit(n);
        b.faces().map(|(f, _)| f).filter(|&f| matches!(b.face_surface(f), Ok(Surface::Plane { frame }) if norm(cross(v3(frame.axis()), n)) < 1e-9 && dot(sub(p3(frame.origin()), mul(at, 1e-3)), n).abs() < 1e-9)).collect()
    };
    let mut rows: Vec<(String, AtRestBody<f64>, Vec<FaceKey>)> = Vec::new();
    for bulge in [0.1, 0.4, -0.2] {
        let b = ex(&[(0., 0., 0.), (40., 0., bulge), (40., 40., 0.), (0., 40., 0.)], 30.0);
        for (w, at, n) in [("a side beside the bow", [0., 0., 0.], [0., 1., 0.]), ("the side across", [0., 0., 0.], [1., 0., 0.]), ("the top", [0., 0., 30.], [0., 0., 1.])] {
            let f = side(&b, at, n);
            rows.push((format!("box, one side bowed by {bulge}, open at {w}"), b.clone(), f));
        }
    }
    let seg = ex(&[(-15., 0., f64::tan(pi / 8.0)), (15., 0., 0.)], 30.0);
    rows.push(("circular segment bar, open at its flat".into(), seg.clone(), side(&seg, [0.; 3], [0., 1., 0.])));
    for (w, r) in [("half", pi), ("quarter", pi / 2.0), ("1.2 rad", 1.2)] {
        for (name, a, z) in [("widening", 20.0, 26.0), ("narrowing", 26.0, 20.0)] {
            let b = turned(&[(0., 0., 0.), (a, 0., 0.), (z, 25., 0.), (0., 25., 0.)], Revolution::Partial(r));
            rows.push((format!("{w} cone, {name} to the opened top"), b.clone(), level(&b, 1, 25.0)));
        }
        let b = turned(&[(0., 0., 0.), (20., 0., 0.), (24., 25., 0.), (16., 30., 0.), (16., 50., 0.), (0., 50., 0.)], Revolution::Partial(r));
        rows.push((format!("{w} bottle with a straight neck, open at the neck"), b.clone(), level(&b, 1, 50.0)));
    }
    let bar = ex(&[(-15., 0., 1.0), (15., 0., 0.0)], 80.0);
    for deg in [2.0, 20.0] {
        let k = f64::tan(f64::to_radians(deg));
        let c = below(&bar, [0., 0., 0.035], [0.0, k, 1.0]).unwrap();
        rows.push((format!("half-round bar cut at {deg}, open at its flat side"), c.clone(), side(&c, [0.; 3], [0., 1., 0.])));
        rows.push((format!("half-round bar cut at {deg}, open at the cut"), c.clone(), side(&c, [0., 0., 35.], [0., k, 1.0])));
        rows.push((format!("half-round bar cut at {deg}, open at its round side"), c.clone(), sides(&c).into_iter().filter(|&f| matches!(c.face_surface(f), Ok(Surface::Cylinder { .. }))).collect()));
    }
    // A block with one shallow facet beside its top.
    for (deg, w) in [(10.0, 3.0), (20.0, 3.0), (20.0, 6.0), (30.0, 3.0), (45.0, 3.0), (60.0, 3.0)] {
        let k = f64::tan(f64::to_radians(deg));
        let c = below(&boxed((0., 60.), (0., 40.), (0., 30.)), [(60.0 - w) * 1e-3, 0., 0.03], [k, 0., 1.]).unwrap();
        rows.push((format!("block with a facet of {deg} deg, {w} mm wide, along one top edge, open at the top"), c.clone(), level(&c, 2, 30.0)));
        let c = below(&boxed((0., 60.), (0., 40.), (0., 30.)), [(60.0 - w) * 1e-3, 0.04, 0.03], [k * 0.8, k * 0.6, 1.]).unwrap();
        rows.push((format!("block with a corner facet of {deg} deg, {w} mm, open at the top"), c.clone(), level(&c, 2, 30.0)));
    }
    for (what, b, faces) in rows {
        for t in [0.5, 2.0] {
            let got = catch_unwind(AssertUnwindSafe(|| open(&b, t * 1e-3, &faces)));
            let how = match got { Err(_) => "PANIC".into(), Ok(Err(e)) => format!("REFUSED {}", e.to_string().replace('\n', " ").chars().take(260).collect::<String>()), Ok(Ok(s)) => format!("opens {:.3}", vol(&s.body).map(|v| v.0 * 1e9).unwrap_or(f64::NAN)) };
            println!("T\t{what} ({} faces)\tt{t}\t{how}", faces.len());
        }
    }
}

/// A half-round bar cut on a slant at every azimuth: shard `I` of 4.
#[test]
fn dcut() {
    let bar = rest(prism(mm(&[(-15., 0., 1.0), (15., 0., 0.0)], 1.0), 0.08, Tol::witness())).unwrap();
    let (shard, deg, t): (usize, f64, f64) = (env("I", 0), env("DEG", 1.0), env("T", 3.0));
    let (from, step, n): (f64, f64, usize) = (env("AZ", 0.0), env("BY", 0.17453292519943295), env("N", 36));
    for i in (0..n).filter(|i| i % 4 == shard) {
        let az = from + step * i as f64;
        let k = f64::tan(f64::to_radians(deg));
        let n = [k * az.cos(), k * az.sin(), 1.0];
        let c = below(&bar, [0., 0., 0.035], n).unwrap();
        let mouth: Vec<FaceKey> = c.faces().map(|(f, _)| f).filter(|&f| matches!(c.face_surface(f), Ok(Surface::Plane { frame }) if norm(cross(v3(frame.axis()), unit(n))) < 1e-9)).collect();
        let clock = Instant::now();
        let how = match open(&c, t * 1e-3, &mouth) { Ok(s) => format!("opens {:.3}", vol(&s.body).unwrap().0 * 1e9), Err(e) => e.to_string().chars().take(230).collect() };
        println!("T\tdcut {deg} t{t} az {az:.3}\t{:.2} s\t{how}", clock.elapsed().as_secs_f64());
    }
}
