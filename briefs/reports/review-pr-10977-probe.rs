#![allow(warnings)]
use core::sync::atomic::Ordering::Relaxed;
use geom_core::{Band, Point2, Tol, UnitVec3, Vec3};
use topo::probe_dials as d;
fn lean() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    println!("eps {:e} escalate {:e}", tol.eps(), band.escalate());
    let g3 = |deg: f64| deg.to_radians();
    for (gamma, r0, r1) in [(3.0, 0.2, 1.0), (3.0, 0.05, 1.0), (10.0, 0.05, 1.0), (30.0, 0.05, 1.0), (1.0, 0.05, 1.0)] {
        let g = g3(gamma);
        let h = (r1 - r0) / g.tan();
        let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
        for (what, rev) in [("full", sweep::Revolution::Full), ("sector", sweep::Revolution::Partial(1.0))] {
            let body = sweep::test_support::revolved_about_y(vec![p(0.0, 0.0), p(r0, 0.0), p(r1, h), p(0.0, h)], rev, tol);
            for (f, view) in body.faces() {
                if !matches!(body.get_surface(view.surface), Ok(geom::Surface::Cone { .. })) { continue; }
                for az in [0.0f64, 0.3, 0.9, 1.3, 2.0, 3.14, 4.0, 5.0] {
                    for way in [1.0, -1.0] {
                        for delta in [1e-9, 3e-9, 1e-8] {
                            let b = g + delta;
                            let e = Vec3::new(b.sin() * az.cos(), way * b.cos(), b.sin() * az.sin());
                            let pull = UnitVec3::new(e, geom_core::test_support::StandIn::Reading, band).unwrap();
                            let mut row = vec![];
                            for n in [1u32, 2, 4, 8, 16, 32, 64, 256] {
                                d::BALLS.store(n, Relaxed);
                                let l = topo::query::face_lean(&body, f, pull, band).unwrap();
                                row.push((l.with.below, l.against.below));
                            }
                            d::BALLS.store(8, Relaxed);
                            for (side, vals) in [("with", row.iter().map(|x| x.0).collect::<Vec<_>>()), ("against", row.iter().map(|x| x.1).collect())] {
                                let at8 = vals[3]; let last = vals[7];
                                if at8 > 0.0 && vals.iter().skip(4).any(|&v| v < at8 * 0.999) {
                                    println!("FALLS g{gamma} r{r0}-{r1} {what} {f:?} az{az} way{way} d{delta:e} {side}: {:?}", vals.iter().map(|v| format!("{v:.4e}")).collect::<Vec<_>>());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
fn eight() {
    let tol = Tol::witness();
    // A: right of the origin between y=x and y=-x, edges about 0.2; B its mirror, edges about 0.1.
    let seg = |a: (f64, f64), b: (f64, f64), n: usize| (0..n).map(move |i| { let t = i as f64 / n as f64; (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }).collect::<Vec<_>>();
    for short in [0.0, 5e-10, 1e-9, 2e-9, 1e-6, 1e-3] {
        let (l, m) = (1.0, 1.0 - short);
        let (ca, cb) = (0.15, 0.07);
        let mut pts = vec![];
        pts.extend(seg((l, -l), (l, l), 10));
        pts.extend(seg((l, l), (ca, ca), 6)); pts.push((ca, ca));
        pts.extend(seg((-cb, -cb), (-m, -m), 13));
        pts.extend(seg((-m, -m), (-m, m), 20));
        pts.extend(seg((-m, m), (-cb, cb), 13)); pts.push((-cb, cb));
        pts.extend(seg((ca, -ca), (l, -l), 6));
        let body = topo::test_support::prism_z::<f64>(&pts, 0.0, 1.0, tol).body;
        for n in [16usize, 17, 24, 64, 128] {
            d::GROWN_ON.store(n, Relaxed);
            let errs = match topo::validate_geometric(&body, tol) { Ok(()) => vec![], Err(e) => e };
            let turn: Vec<String> = errs.iter().filter_map(|e| match e {
                topo::ValidationError::LoopTurnUndecided { unread, .. } => Some(format!("{:?}", unread.why)),
                topo::ValidationError::LoopRoleInverted { .. } => Some("RoleInverted".into()), _ => None }).collect();
            println!("eight edges {} short {short:e} GROWN_ON {n}: findings {} of the turn {:?}", pts.len(), errs.len(), turn);
        }
        d::GROWN_ON.store(16, Relaxed);
    }
}


fn rest() {
    use topo::{BooleanOp, SweepStrategy, AtRestBody};
    let tol = Tol::witness();
    let brick = |x, y, z| topo::test_support::brick::<f64>(x, y, z, tol);
    let mut tool = brick((0.0, 10.0), (0.0, 1.0), (0.0, 1.0));
    topo::graft_disjoint_all_keyed(&mut tool, &brick((0.0, 1.0), (0.0, 9.0), (1.0, 2.0))).unwrap();
    let targets = [
        ("all round", brick((-2.0, 12.0), (-2.0, 11.0), (-1.0, 3.0))),
        ("through the seat", brick((-2.0, 12.0), (-2.0, 11.0), (0.5, 1.5))),
        ("inside the seat's column", brick((0.25, 0.75), (0.25, 0.75), (0.5, 1.5))),
        ("over a corner of it", brick((0.5, 3.0), (0.5, 3.0), (0.5, 1.5))),
        ("an L joining the bars elsewhere", topo::test_support::prism_z::<f64>(&[(4.5,0.25),(5.5,0.25),(5.5,5.5),(0.25,5.5),(0.25,4.5),(4.5,4.5)], 0.5, 1.5, tol).body),
        ("a U round the seat", topo::test_support::prism_z::<f64>(&[(4.5,-0.5),(5.5,-0.5),(5.5,5.5),(-0.5,5.5),(-0.5,4.5),(4.5,4.5)], 0.5, 1.5, tol).body),
        ("beside", brick((-2.0, 0.5), (-2.0, 0.5), (0.5, 1.5))),
    ];
    for cap in [128usize, 4] {
        for held in [false, true] {
            d::SEGMENTS.store(cap, Relaxed);
            let got = match topo::finish_assembled(topo::Assembled::<f64>::of_solids(tool.clone()), tol) {
                Ok(c) => c, Err(e) => { println!("cap {cap}: the tool does not finish: {e:?}"); continue }
            };
            println!("== cap {cap} (held through the op: {held}): findings {}, records {}, face pairs {}, bar {:?}", got.findings.len(), got.body.records().rows().len(), got.body.records().face_face().count(), got.body.bar());
            if !held { d::SEGMENTS.store(128, Relaxed); }
            for (what, target) in &targets {
                let target = topo::finish(topo::Built::of(target.clone()), tol).unwrap();
                for op in [BooleanOp::Subtract, BooleanOp::Union, BooleanOp::Intersect] {
                    let out = topo::boolean_op_with(op, &target, &got.body, SweepStrategy::Realized, tol);
                    match out {
                        Err(e) => { let s = format!("{e}"); println!("  {what} {op:?}: refused {:?}: {}", e.kind(), &s[..s.len().min(260)]) }
                        Ok(r) => match r.body() {
                            None => println!("  {what} {op:?}: empty"),
                            Some(b) => {
                                let m = topo::props::mass_properties_structural(&b.body, tol).map(|m| (m.volume, m.surface_area));
                                let again = topo::finish(topo::Built::of((*b.body).clone()), tol).map(|_| ()).map_err(|e| e.as_slice().len());
                                let census = topo::validate_pseudomanifold(&*b.body, &topo::ContactRecords::default(), tol).err().map_or(0, |e| e.len());
                                println!("  {what} {op:?}: finished again {again:?}, census findings with no record {census}, solids {} shells {} faces {} edges {} volume,area {m:?} records {} ff {} bar {:?}", b.body.solids().count(), b.body.shells().count(), b.body.faces().count(), b.body.edges().count(), b.body.records().rows().len(), b.body.records().face_face().count(), b.body.bar());
                            }
                        },
                    }
                }
            }
            d::SEGMENTS.store(128, Relaxed);
        }
    }
}
fn kinds(errs: &[topo::ValidationError]) -> std::collections::BTreeMap<String, usize> {
    let mut m = std::collections::BTreeMap::new();
    for e in errs { let s = format!("{e:?}"); let k: String = s.chars().take_while(|c| c.is_alphanumeric()).collect(); *m.entry(k).or_insert(0) += 1; }
    m
}
fn band_edge() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let g = 3.0f64.to_radians();
    for (r0, delta) in [(0.2, 3.31e-9), (0.05, 3.4e-9), (0.05, 3.45e-9)] {
        let h = (1.0 - r0) / g.tan();
        let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
        let body = sweep::test_support::revolved_about_y(vec![p(0.0, 0.0), p(r0, 0.0), p(1.0, h), p(0.0, h)], sweep::Revolution::Full, tol);
        let (f, _) = body.faces().find(|(_, v)| matches!(body.get_surface(v.surface), Ok(geom::Surface::Cone { .. }))).unwrap();
        let b = g + delta;
        let pull = UnitVec3::new(Vec3::new(b.sin(), -b.cos(), 0.0), geom_core::test_support::StandIn::Reading, band).unwrap();
        for n in [8u32, 16, 32, 64] {
            d::BALLS.store(n, Relaxed);
            let l = topo::query::face_lean(&body, f, pull, band).unwrap();
            let told = geom_brep::extent::decide_between((geom_core::test_support::StandIn::Reading, geom_core::test_support::StandIn::Reading), geom_core::Margin::of(l.against.below), geom_core::Margin::of(l.against.above), band);
            println!("cone 3 deg, r {r0}..1, pull {delta:e} past it, BALLS {n}: against in [{:.5e}, {:.5e}] -> {}", l.against.below, l.against.above, match told { Ok(s) => format!("{s:?}"), Err(_) => "refused, in band".into() });
        }
        d::BALLS.store(8, Relaxed);
    }
}
fn own_cap() {
    use topo::{BooleanOp, SweepStrategy};
    let tol = Tol::witness();
    let prism = |p: &[(f64, f64)], z0: f64, z1: f64| topo::test_support::prism_z::<f64>(p, z0, z1, tol).body;
    for k in [8usize, 40, 60, 61, 64, 80] {
        // A bar along x and one across it along y, the far end of each a
        // round of k chords, flush at x = 0 and y = 0.
        let round = |c: (f64, f64), from: f64| (1..k).map(move |i| { let t = from + std::f64::consts::PI * i as f64 / k as f64; (c.0 + 0.5 * t.cos(), c.1 + 0.5 * t.sin()) }).collect::<Vec<_>>();
        let mut a = vec![(0.0, 0.0), (10.0, 0.0)]; a.extend(round((10.0, 0.5), -std::f64::consts::FRAC_PI_2)); a.extend([(10.0, 1.0), (0.0, 1.0)]);
        let mut b = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 9.0)]; b.extend(round((0.5, 9.0), 0.0)); b.push((0.0, 9.0));
        let mut tool = prism(&a, 0.0, 1.0);
        topo::graft_disjoint_all_keyed(&mut tool, &prism(&b, 1.0, 2.0)).unwrap();
        let target = prism(&[(4.5,-0.5),(5.5,-0.5),(5.5,5.5),(-0.5,5.5),(-0.5,4.5),(4.5,4.5)], 0.5, 1.5);
        let target = topo::finish(topo::Built::of(target), tol).unwrap();
        for cap in [128usize, 1024] {
            d::SEGMENTS.store(cap, Relaxed);
            let got = match topo::finish_assembled(topo::Assembled::<f64>::of_solids(tool.clone()), tol) { Ok(c) => c, Err(e) => { println!("k {k}: the tool does not finish: {:?}", kinds(e.as_slice())); continue } };
            print!("two faces of {}+{} segments, cap {cap}: findings {}, records {}, face pairs {}, bar {:?}; ", a.len(), b.len(), got.findings.len(), got.body.records().rows().len(), got.body.records().face_face().count(), got.body.bar());
            match topo::boolean_op_with(BooleanOp::Union, &target, &got.body, SweepStrategy::Realized, tol) {
                Err(e) => println!("union refused {:?}", e.kind()),
                Ok(r) => { let b = r.body().unwrap(); let m = topo::props::mass_properties_structural(&b.body, tol).map(|m| (m.volume, m.surface_area)); println!("union BUILDS: solids {} shells {} volume,area {m:?} records {} ff {} bar {:?}", b.body.solids().count(), b.body.shells().count(), b.body.records().rows().len(), b.body.records().face_face().count(), b.body.bar());
                    // The middle of the seat, inside the union: which side is it read on?
                    for q in [(0.5, 0.5, 1.0), (0.5, 0.5, 0.9), (0.5, 0.5, 1.1)] {
                        println!("      point {q:?}: {:?}", topo::point_in_solid(&*b.body, geom_core::Point3::new(q.0, q.1, q.2), Band::linear(tol).unwrap(), tol));
                    }
                }
            }
        }
        d::SEGMENTS.store(128, Relaxed);
    }
}
fn reference() {
    use topo::{BooleanOp, SweepStrategy};
    let tol = Tol::witness();
    let k = 64usize;
    let prism = |p: &[(f64, f64)], z0: f64, z1: f64| topo::test_support::prism_z::<f64>(p, z0, z1, tol).body;
    let round = |c: (f64, f64), from: f64| (1..k).map(move |i| { let t = from + std::f64::consts::PI * i as f64 / k as f64; (c.0 + 0.5 * t.cos(), c.1 + 0.5 * t.sin()) }).collect::<Vec<_>>();
    let mut a = vec![(0.0, 0.0), (10.0, 0.0)]; a.extend(round((10.0, 0.5), -std::f64::consts::FRAC_PI_2)); a.extend([(10.0, 1.0), (0.0, 1.0)]);
    let mut b = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 9.0)]; b.extend(round((0.5, 9.0), 0.0)); b.push((0.0, 9.0));
    let fin = |x| topo::finish(topo::Built::of(x), tol).unwrap();
    let (pa, pb) = (prism(&a, 0.0, 1.0), prism(&b, 1.0, 2.0));
    let u = [(4.5,-0.5),(5.5,-0.5),(5.5,5.5),(-0.5,5.5),(-0.5,4.5),(4.5,4.5)];
    let target = fin(prism(&u, 0.5, 1.5));
    let say = |what: &str, r: Result<topo::BooleanResult<f64>, topo::BooleanError>| { match r {
        Err(e) => { let s = format!("{e}"); println!("{what}: refused {:?}: {}", e.kind(), &s[..s.len().min(230)]); None }
        Ok(topo::BooleanResult::Empty) => { println!("{what}: empty"); None }
        Ok(topo::BooleanResult::Body(b)) => { let m = topo::props::mass_properties_structural(&b.body, tol).map(|m| (m.volume, m.surface_area)); println!("{what}: solids {} shells {} faces {} volume,area {m:?} ff {} bar {:?}", b.body.solids().count(), b.body.shells().count(), b.body.faces().count(), b.body.records().face_face().count(), b.body.bar()); Some(b.body) }
    } };
    let op = |o, x: &_, y: &_| topo::boolean_op_with(o, x, y, SweepStrategy::Realized, tol);
    let ab = say("A u B", op(BooleanOp::Union, &fin(pa.clone()), &fin(pb.clone()))).unwrap();
    say("U u (A u B)", op(BooleanOp::Union, &target, &ab));
    let mut tool = pa.clone(); topo::graft_disjoint_all_keyed(&mut tool, &pb).unwrap();
    let held = topo::finish_assembled(topo::Assembled::<f64>::of_solids(tool), tol).unwrap().body;
    let wrong = say("U u (A | B at rest)", op(BooleanOp::Union, &target, &held)).unwrap();
    let slab = fin(prism(&[(-2.0,-2.0),(12.0,-2.0),(12.0,11.0),(-2.0,11.0)], 0.5, 1.5));
    say("slab - (A u B)", op(BooleanOp::Subtract, &slab, &ab));
    say("slab - (A | B at rest)", op(BooleanOp::Subtract, &slab, &held));
    let round_it = fin(prism(&[(-2.0,-2.0),(12.0,-2.0),(12.0,11.0),(-2.0,11.0)], -1.0, 3.0));
    say("block round all - (A | B at rest)", op(BooleanOp::Subtract, &round_it, &held));
    // The wrong body taken on: a block about the seat's middle.
    let bit = fin(prism(&[(0.25,0.25),(0.75,0.25),(0.75,0.75),(0.25,0.75)], 0.5, 1.5));
    say("the union built, n a block over its seat", op(BooleanOp::Intersect, &wrong, &bit));
    say("the union built, - a block over its seat", op(BooleanOp::Subtract, &wrong, &bit));
}
fn arcs() {
    use topo::{BooleanOp, SweepStrategy};
    let tol = Tol::witness();
    let q = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let up = |body: topo::Body<f64>, z: f64| topo::transform_rigid(&body, &geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, z)).unwrap()).unwrap();
    let ex = |p: Vec<(Point2<f64>, f64)>, z0: f64, h: f64| up(sweep::test_support::extruded(profile::SketchPlane::<f64>::xy(), vec![profile::test_support::bulge_loop(p)], h, tol), z0);
    let shapes = [
        ("far ends round, flush sides", vec![q(0.0,0.0,0.0), q(10.0,0.0,1.0), q(10.0,1.0,0.0), q(0.0,1.0,0.0)], vec![q(0.0,0.0,0.0), q(1.0,0.0,0.0), q(1.0,9.0,1.0), q(0.0,9.0,0.0)]),
        ("near ends round, crossing", vec![q(0.0,0.0,0.0), q(10.0,0.0,0.0), q(10.0,1.0,0.0), q(0.0,1.0,1.0)], vec![q(0.0,0.0,1.0), q(1.0,0.0,0.0), q(1.0,9.0,0.0), q(0.0,9.0,0.0)]),
        ("one round corner on a flush side", vec![q(0.0,0.0,0.0), q(10.0,0.0,0.0), q(10.0,1.0,0.0), q(0.0,1.0,0.0)], vec![q(0.5,0.0,0.0), q(1.0,0.0,0.0), q(1.0,9.0,0.0), q(0.0,9.0,0.0), q(0.0,0.5,0.41421356237309503)]),
    ];
    let u = [(4.5,-0.75),(5.5,-0.75),(5.5,5.5),(-0.75,5.5),(-0.75,4.5),(4.5,4.5)];
    let target = topo::finish(topo::Built::of(topo::test_support::prism_z::<f64>(&u, 0.5, 1.5, tol).body), tol).unwrap();
    for (what, a, b) in shapes {
        let mut tool = ex(a, 0.0, 1.0);
        topo::graft_disjoint_all_keyed(&mut tool, &ex(b, 1.0, 1.0)).unwrap();
        let got = match topo::finish_assembled(topo::Assembled::<f64>::of_solids(tool.clone()), tol) { Ok(c) => c, Err(e) => { println!("{what}: the tool does not finish: {:?}", kinds(e.as_slice())); continue } };
        println!("{what}: findings {:?}, records {}, face pairs {}, bar {:?}", kinds(&got.findings), got.body.records().rows().len(), got.body.records().face_face().count(), got.body.bar());
        match topo::boolean_op_with(BooleanOp::Union, &target, &got.body, SweepStrategy::Realized, tol) {
            Err(e) => println!("   union refused {:?}", e.kind()),
            Ok(r) => { let b = r.body().unwrap(); println!("   union BUILDS: solids {} ff {} bar {:?}, seat's middle {:?}", b.body.solids().count(), b.body.records().face_face().count(), b.body.bar(), topo::point_in_solid(&*b.body, geom_core::Point3::new(0.7, 0.7, 1.0), Band::linear(tol).unwrap(), tol)); }
        }
    }
}
fn pinch() {
    let tol = Tol::witness();
    let seg = |a: (f64, f64), b: (f64, f64), n: usize| (0..n).map(move |i| { let t = i as f64 / n as f64; (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }).collect::<Vec<_>>();
    for short in [1e-9, 2e-9] {
        let (l, m) = (1.0, 1.0 - short);
        let mut pts = vec![];
        pts.extend(seg((l, -l), (l, l), 10));
        pts.extend(seg((l, l), (0.0, 0.0), 7));
        pts.extend(seg((0.0, 0.0), (-m, -m), 14));
        pts.extend(seg((-m, -m), (-m, m), 20));
        pts.extend(seg((-m, m), (0.0, 0.0), 14));
        pts.extend(seg((0.0, 0.0), (l, -l), 7));
        let body = topo::test_support::prism_z::<f64>(&pts, 0.0, 1.0, tol).body;
        for n in [16usize, 24, 64] {
            d::GROWN_ON.store(n, Relaxed);
            let errs = match topo::validate_geometric(&body, tol) { Ok(()) => vec![], Err(e) => e };
            println!("pinch edges {} short {short:e} GROWN_ON {n}: {:?}", pts.len(), kinds(&errs));
        }
        d::GROWN_ON.store(16, Relaxed);
    }
}
fn main() {
    let which: Vec<String> = std::env::args().skip(1).collect();
    let on = |w: &str| which.is_empty() || which.iter().any(|x| x == w);
    if on("rest") { rest(); }
    if on("eight") { eight(); }
    if on("lean") { lean(); }
    if on("pinch") { pinch(); }
    if on("arcs") { arcs(); }
    if on("ref") { reference(); }
    if on("own") { own_cap(); }
    if on("edge") { band_edge(); }
}
