
/// A small generator of my own.
struct Lcg(u64);
impl Lcg {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
}

fn random_side(g: &mut Lcg) -> Side {
    let n = 5 + (g.f() * 8.0) as usize;
    let deg = 2 + (g.f() * 4.0) as usize;
    let deg = deg.min(n - 1);
    let mut p = vec![(3.0, 0.0)];
    for i in 1..n - 1 {
        let s = i as f64 / (n - 1) as f64;
        let a = std::f64::consts::PI * s;
        p.push((3.0 * a.cos() + g.r(-2.6, 2.6), 3.0 * a.sin() + 0.6 + g.r(-1.2, 2.2)));
    }
    p.push((-3.0, 0.0));
    let mut side = Side::spline(&p, deg);
    if g.f() < 0.35 { for w in &mut side.w { *w = g.r(0.4, 2.5); } }
    side
}

/// Tier 3 and the doors over random outlines.
#[test]
fn survey() {
    let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let seed: u64 = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7);
    let doors = std::env::var("RV_DOORS").is_ok();
    let mut g = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..50 { g.f(); }
    for k in 0..n {
        let side = random_side(&mut g);
        let own = crossings(&side.offset(0.0, 40000));
        let sides = over(side, &[(0.0, -8.0)]);
        let ts = [g.r(0.05, 0.6), g.r(-0.6, -0.05)];
        if !doors {
            let r = std::panic::catch_unwind(|| { let (b, _) = raw(&sides, 0.8); tier3(&b) }).unwrap_or("PANIC".into());
            println!("t3 {k} true-cross={own} {r}");
            continue;
        }
        if own > 0 { continue; }
        let Ok((body, walls)) = std::panic::catch_unwind(|| prism(&sides, 0.8)) else { println!("{k} NO BODY"); continue };
        for t in ts {
            let truth = crossings(&sides[0].offset(t, 40000));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| offset(&body, Some(&walls[..1]), t).0)).unwrap_or("PANIC".into());
            println!("sv {k} t={t:.4} true-cross={truth} {r}");
        }
    }
}

/// The flat ends on a spline net instead of a plane.
#[test]
fn spline_caps() {
    let tol = Tol::witness();
    for both in [false, true] {
        let sides = over(Side::spline(&BULB, 3), &[(0.0, -2.0)]);
        let (mut body, walls) = raw(&sides, 0.8);
        let s = unit();
        let caps: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(|f| matches!(body.face_surface(*f), Ok(Surface::Plane { frame }) if frame.axis().z.abs() > 0.5)).collect();
        for (i, cap) in caps.into_iter().enumerate() {
            if i == 1 && !both { continue; }
            let he = body.face(cap).unwrap().half_edges()[0];
            let z = body.get_point(body.get_vertex(body.get_half_edge(he).unwrap().start).unwrap().point).unwrap().z;
            let up = if z == 0.0 { -1.0 } else { 1.0 };
            let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let net = vec![(-6.0 * up, -6.0), (-6.0 * up, 6.0), (6.0 * up, -6.0), (6.0 * up, 6.0)];
            let net = net.into_iter().map(|(x, y)| Point3::new(x * s, y * s, z)).collect();
            let srf = NurbsSurface::new(k(), k(), net, vec![1.0; 4]).unwrap();
            let r = body.set_face_surface_unvouched_for_tests(cap, FaceSurface::New { surface: Surface::Nurbs(Arc::new(srf)), sense: FaceSense::ALONG });
            println!("cap {i}: {:?}", r.is_ok());
        }
        let m = topo::mint_pcurves(&mut body, tol);
        println!("both={both} mint {}", short(format!("{m:?}")));
        // The caps' straight edges, stated as sections of the new nets.
        let lines: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
        for e in lines {
            let (a, b) = topo::readback::edge_sides(&body, e).unwrap().surfaces();
            let kind = |k| matches!(body.get_surface(k).unwrap(), Surface::Nurbs(_));
            if kind(a) == kind(b) { continue; }
            let c = body.stored_curve(e).unwrap();
            let (p, q) = (c.carrier().eval(c.params().0), c.carrier().eval(c.params().1));
            if (p.z - q.z).abs() > 1e-9 { continue; }
            if !matches!(c.carrier(), Curve3::Line(_)) { continue; }
            let mut spec = EdgeCurveSpec::line_between(p, q);
            spec.description = EdgeDescriptionSpec::Intersection { pair: geom_brep::SurfacePair::new(a, b), selector: geom_brep::CurveSelector::Witness(p.lerp(q, 0.5)) };
            if let Err(e) = body.set_edge_curve(e, spec, tol) { println!("line edge {}", short(format!("{e:?}"))); }
        }
        let m = topo::mint_pcurves(&mut body, tol);
        println!("both={both} mint again {}", short(format!("{m:?}")));
        println!("both={both} operand {}", tier3(&body));
        if let Ok(b) = std::panic::catch_unwind(|| topo::test_support::finished("capped", body.clone(), tol)) {
            if let Ok(r) = std::panic::catch_unwind(|| read_back(&b)) {
                println!("both={both} read back kinds {:?}", r.faces().map(|(f, _)| short(format!("{:?}", r.face_surface(f).map(|s| s.kind())))).collect::<Vec<_>>());
                for t in [0.1, 0.22] { println!("both={both} read back t={t} all: {}", offset(&r, None, t).0); println!("both={both} read back t={t} shell: {}", shelled(&r, t, false).0); }
            }
        } else { println!("not finished"); }
        for t in [0.1, 0.2, 0.22, 0.3] {
            println!("both={both} t={t} alone: {}", offset(&body, Some(&walls[..1]), t).0);
            println!("both={both} t={t} all: {}", offset(&body, None, t).0);
            if let Ok(b) = std::panic::catch_unwind(|| topo::test_support::finished("capped", body.clone(), tol)) {
                println!("both={both} t={t} shell: {}", shelled(&b, t, false).0);
            }
        }
    }
}

/// A dumbbell closed in one spline, cut into two faces.
#[test]
fn dumbbell() {
    let tol = Tol::witness();
    let s = unit();
    let ring: Vec<P> = vec![
        (2.0, 1.2), (1.2, 1.5), (0.5, 1.0), (0.3, 0.25), (-0.3, 0.25), (-0.5, 1.0), (-1.2, 1.5), (-2.0, 1.2), (-2.5, 0.0),
        (-2.0, -1.2), (-1.2, -1.5), (-0.5, -1.0), (-0.3, -0.25), (0.3, -0.25), (0.5, -1.0), (1.2, -1.5), (2.0, -1.2),
    ];
    // 18 poles, closed at (2.5, 0).
    let mut p = vec![(2.5, 0.0), (2.5, 0.6)]; p.extend(&ring[..8]); p.extend(&ring[8..16]);
    p.truncate(16); p.push((2.5, -0.6)); p.push((2.5, 0.0));
    p[15] = (2.0, -1.2);
    let mut side = Side::spline(&p, 2);
    let net: Vec<_> = p.iter().flat_map(|&(x, y)| [0.0, 0.5, 1.0].map(|z| Point3::new(x * s, y * s, z))).collect();
    println!("poles {} knots {:?}", p.len(), side.knots().len());
    let wall = NurbsSurface::new(KnotVector::clamped(side.knots(), 2).unwrap(), KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(), net, vec![1.0; 54]).unwrap();
    println!("own crossings {}", crossings(&side.offset(0.0, 20000)));
    for cuts in [(0.02, 0.05), (0.25, 0.75), (0.1, 0.6)] {
        let made = std::panic::catch_unwind(|| topo::test_support::finished("d", topo::test_support::barrel_solid(&wall, cuts, tol), tol));
        let Ok(body) = made else { println!("{cuts:?} NO BODY"); continue };
        let walls: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(|f| matches!(body.face_surface(*f), Ok(Surface::Nurbs(_)))).collect();
        println!("{cuts:?} walls {walls:?}");
        for t in [0.05, 0.15, 0.2, 0.23, 0.26, 0.3, 0.35] {
            let truth = crossings(&side.offset(t, 40000));
            let go = |l: &str, f: &dyn Fn() -> String| println!("{cuts:?} t={t} true={truth} {l}: {}", std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or("PANIC".into()));
            go("all", &|| offset(&body, None, t).0);
            go("walls", &|| {
                let mut out = (*body).clone();
                let d = body.get_face(walls[0]).unwrap().sense.signed(-t * s);
                let r = topo::offset_surfaces_together(&mut out, &[topo::ChartMove { faces: walls.clone(), distance: d }], geom_core::Band::linear(tol).unwrap(), tol, WorkAllowance::ONE).map(|_| ());
                match r { Ok(()) => format!("OK edges-crossing={} {}", edges_crossing(&out), tier3(&out)), Err(e) => short(format!("ERR {e:?}")) }
            });
            if t > 0.1 { go("shell", &|| shelled(&body, t, false).0); }
        }
    }
}

/// Two bulbs on one body: which wall is named.
#[test]
fn two_walls() {
    let tol = Tol::witness();
    let wide: Vec<P> = vec![(2.5, 0.0), (-0.6, 1.6), (3.4, 1.6), (1.2, 4.0), (-1.2, 4.0), (-3.4, 1.6), (0.6, 1.6), (-2.5, 0.0)];
    let turn = |p: &[P]| -> Vec<P> { p.iter().map(|&(x, y)| (-x, -3.0 - y)).collect() };
    for (name, a, b) in [("narrow first", BULB.to_vec(), turn(&wide)), ("wide first", wide.clone(), turn(&BULB))] {
        let sides = vec![Side::spline(&a, 3), Side::line((-2.5, 0.0), (-2.5, -3.0)), Side::spline(&b, 3), Side::line((2.5, -3.0), (2.5, 0.0))];
        for back in [false, true] {
            let (body, walls) = prism(&sides, 0.8);
            let body = if back { read_back(&body) } else { body };
            println!("{name} back={back}: walls {walls:?}");
            for f in body.faces().map(|(f, _)| f) {
                if let Ok(Surface::Nurbs(n)) = body.face_surface(f) {
                    println!("   {f:?} second pole {:?} last y", (n.control()[2].x / unit(), n.control()[2].y / unit()));
                }
            }
            println!("  all: {}", offset(&body, None, 0.25).0);
            println!("  all .1: {}", offset(&body, None, 0.1).0);
            println!("  shell: {}", shelled(&body, 0.25, false).0);
            println!("  open: {}", shelled(&body, 0.25, true).0);
        }
    }
}

/// Seconds, the least of three.
#[test]
fn cost() {
    let tol = Tol::witness();
    let bx = sweep::test_support::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
    let bx: AtRestBody<f64> = topo::test_support::finished("box", bx, tol);
    let time = |f: &dyn Fn() -> String| { let mut b = f64::MAX; let mut s = String::new(); for _ in 0..3 { let a = Instant::now(); s = f(); b = b.min(a.elapsed().as_secs_f64()); } format!("{b:.6}s {}", s.chars().take(110).collect::<String>()) };
    let raw_offset = |body: &Body<f64>, f: FaceKey, t: f64| {
        let mut out = body.clone();
        let d = body.get_face(f).unwrap().sense.signed(-t);
        match topo::replace_face_offset(&mut out, f, d, tol, WorkAllowance::ONE) { Ok(_) => "ok".into(), Err(e) => short(format!("{e:?}")) }
    };
    let raw_shell = |body: &AtRestBody<f64>, t: f64| match topo::shell_open(body, t, &[], tol, WorkAllowance::ONE) { Ok(_) => "ok".into(), Err(e) => short(format!("{e:?}")) };
    let f = bx.faces().next().unwrap().0;
    println!("box offset {}", time(&|| raw_offset(&bx, f, 0.1)));
    println!("box shell {}", time(&|| raw_shell(&bx, 0.1)));
    let rb = {
        let lp = sweep::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let _ = lp;
        sweep::test_support::cylinder_of_arcs_at(4, 1.0, geom_core::Point2::new(0.0, 0.0), 0.0, 1.0, tol)
    };
    let rb: AtRestBody<f64> = topo::test_support::finished("rod", rb, tol);
    let f = rb.faces().next().unwrap().0;
    println!("rod offset(all) {}", time(&|| { let mut o = (*rb).clone(); let m: Vec<_> = rb.faces().map(|(f, _)| topo::ChartMove { faces: vec![f], distance: rb.get_face(f).unwrap().sense.signed(-0.1) }).collect(); short(format!("{:?}", topo::offset_surfaces_together(&mut o, &m, geom_core::Band::linear(tol).unwrap(), tol, WorkAllowance::ONE).map(|_| ()))) }));
    println!("rod shell {}", time(&|| raw_shell(&rb, 0.1)));
    let die = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../step-export/tests/fixtures/filleted_die.step")).unwrap();
    let Ok(step_import::StepImport::Solid { body: die, .. }) = step_import::import_step(&die, &step_import::ImportOptions::default(), tol) else { panic!() };
    let f = die.faces().map(|(f, _)| f).find(|f| matches!(die.face_surface(*f), Ok(Surface::Plane { .. }))).unwrap();
    println!("rounded box ({} faces) offset {}", die.faces().count(), time(&|| raw_offset(&die, f, 0.01)));
    println!("rounded box shell {}", time(&|| raw_shell(&die, 0.05)));
    for n in [20usize, 60, 100, 200] {
        let p: Vec<P> = (0..n).map(|i| { let a = std::f64::consts::PI * i as f64 / (n - 1) as f64; let r = 4.0 + 0.1 * (a * 6.0).sin(); (r * a.cos(), r * a.sin()) }).collect();
        let sides = over(Side::spline(&p, 3), &[(0.0, -3.0)]);
        let (body, walls) = prism(&sides, 0.8);
        let u = unit();
        println!("spline{n} offset out {}", time(&|| raw_offset(&body, walls[0], -0.1 * u)));
        if n <= 60 { println!("spline{n} shell {}", time(&|| raw_shell(&body, 0.1 * u))); }
    }
}

/// Bulbs on necks of every width, moved in by about half the neck.
#[test]
fn necks() {
    let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let seed: u64 = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7);
    let back = std::env::var("RV_BACK").is_ok();
    let mut g = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..50 { g.f(); }
    for k in 0..n {
        let (a, b, h, top) = (g.r(-1.85, 0.2), g.r(2.4, 4.0), g.r(1.2, 2.4), g.r(3.5, 5.0));
        let mut half = vec![(2.5, 0.0), (a, h), (b, h + g.r(-0.3, 0.6)), (1.2, top)];
        if g.f() < 0.3 { half.insert(3, (b * 0.8, 0.5 * (h + top))); }
        let mut p = half.clone();
        p.extend(half.iter().rev().map(|&(x, y)| (-x + 0.0, y)));
        for q in &mut p[1..] { q.0 += g.r(-0.05, 0.05); }
        let last = p.len() - 1; p[last] = (-2.5, 0.0);
        let mut side = Side::spline(&p, 3);
        if g.f() < 0.4 { let m = p.len(); for w in &mut side.w[1..m - 1] { *w = g.r(0.6, 1.6); } }
        let pts = side.offset(0.0, 4000);
        if crossings(&pts) > 0 { continue; }
        // Half the neck: the least offset that crosses, by halving.
        let (mut lo, mut hi) = (0.0, 1.5);
        if crossings(&side.offset(hi, 20000)) == 0 { continue; }
        for _ in 0..25 { let m = 0.5 * (lo + hi); if crossings(&side.offset(m, 20000)) > 0 { hi = m } else { lo = m } }
        let sides = over(side, &[(0.0, -2.0)]);
        let Ok((body, walls)) = std::panic::catch_unwind(|| prism(&sides, 0.8)) else { println!("{k} NO BODY"); continue };
        let (body, wall) = if back { let b = read_back(&body); let w = b.faces().map(|(f, _)| f).find(|f| matches!(b.face_surface(*f), Ok(Surface::Nurbs(_)))).unwrap(); (b, w) } else { (body, walls[0]) };
        for s in [0.8, 0.97, 0.999, 1.001, 1.03, 1.1, 1.4] {
            let t = s * lo;
            let truth = crossings(&sides[0].offset(t, 40000));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| offset(&body, Some(&[wall]), t).0)).unwrap_or("PANIC".into());
            println!("nk {k} s={s} t={t:.4} true-cross={truth} {r}");
        }
    }
}
