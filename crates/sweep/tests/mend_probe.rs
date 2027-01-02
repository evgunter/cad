//! Probes of the mends (the second reading).
use super::*;

fn vol(b: &B) -> Option<(f64, f64, f64)> {
    let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).ok()?;
    let m = m.met().ok()?.enclosure();
    let (lo, hi) = m.volume?.pair();
    Some((0.5 * (lo + hi), 0.5 * (hi - lo) + tol().eps() / 3.9 * m.surface_area, m.surface_area))
}
fn both(id: &str, a: &B, b: &B, want: f64) {
    for (o, x, y) in [("ab", a, b), ("ba", b, a)] {
        guard(&format!("{id} {o}"), || say(&format!("{id} {o}"), run(|| topo::union(x, y, tol())), want, 1, false));
    }
}
fn un(a: &B, b: &B) -> Option<B> { run(|| topo::union(a, b, tol())).ok().flatten() }

/// Item 1: unions, cuts and shared parts where a bar or a hole is as wide as the crest or the root.
#[test]
fn mend_joins() {
    let p = 1.0e-3; let c = 3.0e-3;
    let many: Vec<(usize, usize, f64, f64)> = [1usize, 2, 3, 4].iter().flat_map(|&s| [(s, 0, 1.0, 1.3), (s, 1, -1.0, 1.3), (s, 1, 1.0, 0.7)]).collect();
    many.par_iter().for_each(|&(starts, at, hand, turns)| {
        let pose = if at == 0 { Pose::upright() } else { Pose::random(&mut Rng(3 + starts as u64), 0.1) };
        let sec = Sec::iso(c, p, 0.1, starts);
        let (len, all, root) = (turns * sec.climb, turns * sec.full(), sec.min());
        let id = format!("s{starts} p{at} h{hand} t{turns}");
        let t = sec.thread(&pose, hand, (0.0, len)).unwrap();
        for (nm, r) in [("crest", c), ("root", root)] {
            let id = format!("{id} {nm}");
            let (l, v) = (2.0e-3, bar_v(r, 2.0e-3));
            let (top, foot) = (pose.bar(r, (len, len + l)), pose.bar(r, (-l, 0.0)));
            let head = pose.bar(1.6 * c, (len + l, len + 2.0 * l)); let hv = bar_v(1.6 * c, l);
            both(&format!("{id} U top"), &t, &top, all + v);
            both(&format!("{id} U foot"), &t, &foot, all + v);
            if let Some(hs) = un(&head, &top) { both(&format!("{id} U head+shank,thread"), &hs, &t, all + v + hv); }
            if let Some(ts) = un(&top, &t) {
                both(&format!("{id} U thread+top,foot"), &ts, &foot, all + 2.0 * v);
                both(&format!("{id} U thread+top,head"), &ts, &head, all + v + hv);
                // another thread past the shank
                let t2 = sec.thread(&pose, hand, (len + l, len + l + len)).unwrap();
                both(&format!("{id} U thread+shank,thread"), &ts, &t2, 2.0 * all + v);
            }
            // both bars at once, a body of two solids
            if let Some(two) = un(&top, &foot) { both(&format!("{id} U both at once"), &two, &t, all + 2.0 * v); }
            // cuts out of a block: a tapped hole with a plain bore as wide
            let a = 4.0 * c; let block = pose.plate(a, (-l, len + l)); let bv = 4.0 * a * a * (len + 2.0 * l);
            let face = pose.plate(a, (0.0, len)); let fv = 4.0 * a * a * len;
            let cut = |x: &B, y: &B| run(|| topo::subtract(x, y, tol()));
            for (o, x, y) in [("tap,bore", &t, &top), ("bore,tap", &top, &t)] {
                if let Ok(Some(one)) = cut(&block, x) { say(&format!("{id} C {o}"), cut(&one, y), bv - all - v, 1, false); }
            }
            if let Ok(Some(one)) = cut(&block, &top) { if let Ok(Some(two)) = cut(&one, &foot) { say(&format!("{id} C bores,tap"), cut(&two, &t), bv - all - 2.0 * v, 1, false); } }
            if let Ok(Some(one)) = cut(&block, &t) { if let Ok(Some(two)) = cut(&one, &foot) { say(&format!("{id} C tap,foot,top"), cut(&two, &top), bv - all - 2.0 * v, 1, false); } }
            if let Some(ts) = un(&t, &top) { say(&format!("{id} C bolt at once"), cut(&block, &ts), bv - all - v, 1, false); }
            // a bar as wide all along, grooved or shared
            let long = pose.bar(r, (-l, len + l)); let lv = bar_v(r, len + 2.0 * l);
            let inr = turns * if r == c { sec.full() } else { bar_v(r, sec.climb) };
            say(&format!("{id} C bar-thread"), cut(&long, &t), lv - inr, if r == c { 1 } else { 2 }, false);
            say(&format!("{id} C thread-bar"), cut(&t, &long), all - inr, if r == c { 0 } else { starts }, false);
            say(&format!("{id} I thread,bar"), run(|| topo::intersect(&t, &long, tol())), inr, 1, false);
            say(&format!("{id} I bar,thread"), run(|| topo::intersect(&long, &t, tol())), inr, 1, false);
            both(&format!("{id} U bar all along"), &t, &long, all + lv - inr);
        }
        // one end as wide as the crest, the other as the root
        let (l, top, foot) = (2.0e-3, pose.bar(c, (len, len + 2.0e-3)), pose.bar(root, (-2.0e-3, 0.0)));
        let want = all + bar_v(c, l) + bar_v(root, l);
        if let Some(ts) = un(&top, &t) { both(&format!("{id} mixed shank first"), &ts, &foot, want); }
        if let Some(ts) = un(&foot, &t) { both(&format!("{id} mixed neck first"), &ts, &top, want); }
        if let Some(two) = un(&top, &foot) { both(&format!("{id} mixed at once"), &two, &t, want); }
    });
}

/// Item 3, the reading itself: `comes_within` against the distance measured densely.
#[test]
fn mend_within() {
    let eps = tol().eps();
    let pose = Pose::random(&mut Rng(5), 0.1);
    let (c, p) = (3.0e-3, 1.0e-3);
    let sec = Sec::iso(c, p, 0.1, 1);
    let mut bodies: Vec<(String, B, f64)> = vec![];
    for (i, n) in [3usize, 5, 8, 13].into_iter().enumerate() {
        let mut g = Rng(40 + i as u64);
        let at: Vec<(f64, f64)> = (0..n).map(|k| { let (th, r) = (TAU * (k as f64 + 0.6 * g.n()) / n as f64, g.r(0.5e-3, 4e-3)); (r * th.cos(), r * th.sin()) }).collect();
        let v = pose.poly(&at, pose.square(0.0));
        let b = sweep::extrude(&v, Extrusion::straight(p, ExtrudeSide::Along), tol()).unwrap().body;
        bodies.push((format!("poly{n}"), b, 4e-3));
    }
    let plate = pose.plate(3.0 * c, (0.0, p));
    bodies.push(("plate".into(), pose.plate(3.0 * c, (0.0, p)), 6e-3));
    bodies.push(("disc".into(), pose.bar(c, (0.0, p)), 4e-3));
    bodies.push(("pin".into(), pose.bar(40.0 * eps.max(1e-8), (0.0, p)), 400.0 * eps.max(1e-8)));
    for (k, r) in [0.3e-3, 1.0e-3, 3.6e-3].into_iter().enumerate() {
        let mut off = Pose::random(&mut Rng(5), 0.1); off.o = pose.o + pose.u * (0.7e-3 * k as f64 * 0.5);
        if let Ok(Some(b)) = run(|| topo::subtract(&plate, &off.bar(r, (-p, 2.0 * p)), tol())) { bodies.push((format!("washer{r}"), b, 6e-3)); }
    }
    let a = pose.bar(c, (0.0, p)); let mut o = Pose::random(&mut Rng(5), 0.1); o.o = pose.o + pose.u * (1.3 * c);
    if let Ok(Some(b)) = run(|| topo::subtract(&a, &o.bar(c, (-p, 2.0 * p)), tol())) { bodies.push(("moon".into(), b, 4e-3)); }
    // a section of the thread itself, whose outline is its walls' cuts
    let t = sec.thread(&pose, 1.0, (0.0, 2.0 * p)).unwrap();
    if let Ok(Some(b)) = run(|| topo::subtract(&t, &pose.plate(3.0 * c, (0.77 * p, 3.0 * p)), tol())) { bodies.push(("thread section".into(), b, 4e-3)); }
    if let Ok(Some(b)) = run(|| topo::subtract(&pose.plate(3.0 * c, (0.2 * p, 0.83 * p)), &t, tol())) { bodies.push(("tapped".into(), b, 6e-3)); }
    println!("# {} bodies", bodies.len());
    bodies.par_iter().for_each(|(name, b, wide)| {
        let mut g = Rng(77);
        for (f, _) in b.faces() {
            let geom::Surface::Plane { frame, .. } = b.face_surface(f).unwrap() else { continue };
            let (o, n, u, v) = (frame.origin(), frame.axis(), frame.u_ref(), frame.v_ref());
            if n.dot(pose.w).abs() < 0.99 { continue; }
            let mut loops: Vec<Vec<(f64, f64)>> = vec![]; let mut segs = vec![];
            for e in b.edge_views() {
                let s = topo::readback::edge_sides(b, e.key()).unwrap();
                if s.plus.face != f && s.minus.face != f { continue; }
                let cu = e.certified().unwrap(); let (t0, t1) = cu.params();
                let m = 4000;
                let at = |k: usize| { let q = cu.carrier().eval(t0 + (t1 - t0) * k as f64 / m as f64) - o; (q.dot(u), q.dot(v)) };
                let pts: Vec<_> = (0..=m).map(at).collect();
                for w in pts.windows(2) { segs.push((w[0], w[1])); }
            }
            let (mut wrong, mut loose, mut n_near, mut n_far) = (0, 0, 0, 0); let mut first = String::new();
            for i in 0..3000usize {
                let reach = match i % 4 { 0 => 198.0 * eps, 1 => 10.5 * eps, 2 => 10f64.powf(g.r(-1.0, 0.3)) * 1e-3, _ => 2000.0 * eps };
                // a foot at a chosen distance from a boundary point, either side
                let ((ax, ay), (bx, by)) = segs[(g.n() * segs.len() as f64) as usize % segs.len()];
                let l = (bx - ax).hypot(by - ay).max(1e-300);
                let d = reach * g.of(&[0.0, 0.3, 0.9, 0.99, 1.01, 1.5, 2.0, 2.2, 5.0]) * if g.n() < 0.5 { 1.0 } else { -1.0 };
                let (x, y) = if i % 7 == 0 { (g.r(-wide, *wide), g.r(-wide, *wide)) } else { (ax - (by - ay) / l * d, ay + (bx - ax) / l * d) };
                let mut dist = f64::MAX; let mut inside = false;
                for &((ax, ay), (bx, by)) in &segs {
                    let (ex, ey) = (bx - ax, by - ay); let t = (((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey).max(1e-300)).clamp(0.0, 1.0);
                    dist = dist.min((ax + t * ex - x).hypot(ay + t * ey - y));
                    if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * ex { inside = !inside; }
                }
                let nrm = if g.n() < 0.5 { n } else { n * -1.0 };
                let says = topo::boolean::review_comes_within(b, f, o + u * x + v * y, nrm, reach);
                let near = inside || dist < reach * 0.999 - 1e-10f64.min(0.01 * reach);
                if near { n_near += 1 } else if dist > 2.01 * reach { n_far += 1 }
                if near && !says { wrong += 1; if first.is_empty() { first = format!("at ({x:e},{y:e}) dist {dist:e} inside {inside} reach {reach:e}"); } }
                if !inside && dist > 2.01 * reach && says { loose += 1 }
            }
            println!("@ within {name} | {} near {n_near} far {n_far} said-near-when-far {loose} {first}", if wrong == 0 { "ok  ".into() } else { format!("BAD {wrong} wrongly clear") });
        }
    });
}

/// Item 3, whole operations: a tool with one flat end beside the vertices of a thread's edges and its rim at a chosen
/// distance from one, against closed forms: rings and bars about the axis, and prisms inside the root and outside the crest.
#[test]
fn mend_clear() {
    let eps = tol().eps();
    let (c, p) = (3.0e-3, 1.0e-3);
    let n = var("N", 60); let from = var("FROM", 0);
    (from..from + n).into_par_iter().for_each(|i| {
        let mut g = Rng(9000 + 7 * i as u64);
        for _ in 0..5 { g.n(); }
        let hand = if i % 2 == 0 { 1.0 } else { -1.0 };
        let starts = if i % 5 == 4 { 2 } else { 1 };
        let sec = Sec::iso(c, p, 0.1, starts); let root = sec.min();
        let base = if i % 3 == 0 { Pose::upright() } else { Pose::random(&mut g, 0.05) };
        let len = 2.0 * p;
        let t = sec.thread(&base, hand, (0.0, len)).unwrap();
        let vs: Vec<(Point3<f64>, f64, f64)> = t.vertices().filter_map(|(k, _)| topo::readback::vertex_point(&t, k).ok()).map(|q| { let h = (q - base.o).dot(base.w); (q, h, (q - base.o - base.w * h).norm()) }).filter(|q| q.1 > 0.1 * p && q.1 < 1.9 * p).collect();
        let (w0, hv, rv) = vs[(g.n() * vs.len() as f64) as usize % vs.len()];
        let off = g.of(&[0.0, 0.02, 0.06, 0.3, 0.8, 1.0, 1.5, 2.0, 5.0, 9.0, 10.0, 10.3, 10.45, 10.6, 15.0]) * if g.n() < 0.5 { eps } else { -eps };
        let steep = sec.climb / TAU / rv; let rise = steep / (1.0 + steep * steep).sqrt();
        let reach = 10.5 * eps / rise;
        let d = reach * g.of(&[0.2, 0.9, 0.99, 1.01, 1.1, 1.9, 2.05, 3.0, 10.0]);
        let up = g.n() < 0.5; // the tool stands above its end, or hangs below it
        let h = hv + off;
        let past = g.n() < 0.6;
        let other = match (up, past) { (true, true) => 2.8 * p, (false, true) => -0.8 * p, (true, false) => hv + 0.31 * p, (false, false) => hv - 0.31 * p };
        let z = if up { (h, other) } else { (other, h) };
        let inz = z.1.min(len) - z.0.max(0.0);
        let per = |r: f64| sec.within(r) / sec.climb;
        let bar = |r: f64| base.bar(r, z);
        let ring = |a: f64, b: f64| run(|| topo::subtract(&base.bar(b, z), &base.bar(a, (z.0 - p, z.1 + p)), tol())).ok().flatten();
        let kind = [0, 1, 2, 0, 1, 2, 3, 4, 5, 6, 7, 2][i % 12]; let d = if kind >= 5 { d.max(0.0) + g.of(&[0.05e-3, 0.15e-3, 0.3e-3, 0.5e-3]) } else { d }; let ann = |a: f64, b: f64| PI * (b * b - a * a) * (z.1 - z.0);
        let mid = 0.5 * (root + c);
        // the rim on the side that the kind needs, off the crest or the root by d
        let made: Option<(&str, B, f64, f64)> = match kind {
            0 => ring(c + d, 1.5 * c).map(|b| ("ring outside", b, ann(c + d, 1.5 * c), 0.0)),
            1 => { let r = root - d; (r > 1e-4).then(|| ("bore inside", bar(r), bar_v(r, z.1 - z.0), bar_v(r, inz))) }
            2 => { let (a, b) = (root + d, c - d); if a + 0.05e-3 < b { ring(a, b).map(|x| ("ring in the flank", x, ann(a, b), (per(b) - per(a)) * inz)) } else { None } }
            3 => { let a = root + d; if a < mid { ring(a, 1.5 * c).map(|x| ("sleeve over the root", x, ann(a, 1.5 * c), (per(c) - per(a)) * inz)) } else { None } }
            4 => { let b = c - d; if b > mid { Some(("bar under the crest", bar(b), bar_v(b, z.1 - z.0), per(b) * inz)) } else { None } }
            5 => { // a prism inside the root with a corner at the vertex's angle
                let out = (w0 - base.o - base.w * hv).normalize(); let r = root - d; if r < 2e-4 { None } else {
                let a = r / 2f64.sqrt() * 2.0; let q = Pose { o: base.o, u: (out + base.w.cross(out)).normalize(), v: (base.w.cross(out) - out).normalize(), w: base.w };
                let b = q.plate(0.5 * a, z); Some(("square bore, a corner", b, a * a * (z.1 - z.0), a * a * inz)) } }
            6 => { // a block outside, its side or its corner nearest the vertex
                let out = (w0 - base.o - base.w * hv).normalize(); let side = base.w.cross(out); let l = 2.0e-3;
                let (u, v) = if g.n() < 0.5 { (out, side) } else { ((out + side).normalize(), (side - out).normalize()) };
                let half = if (u - out).norm() < 0.1 { 0.5 * l } else { 0.5 * l * 2f64.sqrt() };
                let q = Pose { o: base.o + out * (c + d + half), u, v, w: base.w };
                Some(("block outside", q.plate(0.5 * l, z), l * l * (z.1 - z.0), 0.0)) }
            _ => { // a tilted end, inside the root or outside the crest
                let out = (w0 - base.o - base.w * hv).normalize(); let side = base.w.cross(out); let tilt: f64 = g.of(&[0.01, 0.1, 0.4, 0.9, 1.3]) * if g.n() < 0.5 { 1.0 } else { -1.0 };
                let w = (base.w * tilt.cos() + side * tilt.sin()).normalize(); let v = w.cross(out).normalize();
                let inside = g.n() < 0.5; let l = 0.25e-3;
                // its near side is the plane square to `out`, off the vertex by d
                let gap = if inside { rv - root + d } else { c - rv + d };
                let o = w0 + w * off + out * if inside { -(gap + 0.5 * l) } else { gap + 0.5 * l };
                let q = Pose { o, u: out, v, w }; let zz = if up { (0.0, 0.3e-3) } else { (-0.3e-3, 0.0) };
                Some((if inside { "tilted inside" } else { "tilted outside" }, q.plate(0.5 * l, zz), l * l * 0.3e-3, if inside { l * l * 0.3e-3 } else { 0.0 })) }
        };
        let Some((nm, b, vb, vi)) = made else { return };
        let id = format!("clear {i} {nm} s{starts} h{hand} off{:.2} d{:.2}", off / eps, d / reach);
        let va = sec.full() * len / sec.climb;
        let apart = vi == 0.0;
        for (o, r, want, solids) in [
            ("union", run(|| topo::union(&t, &b, tol())), va + vb - vi, if apart { 2 } else { 1 }), ("union rev", run(|| topo::union(&b, &t, tol())), va + vb - vi, if apart { 2 } else { 1 }),
            ("shared", run(|| topo::intersect(&t, &b, tol())), vi, 0), ("t-b", run(|| topo::subtract(&t, &b, tol())), va - vi, 0), ("b-t", run(|| topo::subtract(&b, &t, tol())), vb - vi, 0)] {
            guard(&id, || {
                let solids = if solids == 0 { r.as_ref().ok().and_then(|x| x.as_ref()).map_or(0, |x| x.solids().count()) } else { solids };
                say(&format!("{id} {o}"), r, want, solids, false) });
        }
    });
}

/// The same thread, turned in its sketch by an angle added up in intervals (its crest a fit) and at `f64` (a cylinder): cut alike, and asked of the same points.
#[test]
fn last_lanes() {
    use geom_core::{Decide, Interval, Real};
    use topo::test_support::Finishing as _;
    let (r0, p) = (3.0e-3, 1.0e-3); let low = r0 - 0.541_265_877e-3;
    fn thread<T: Decide + topo::AtRestPolicy>(angle: T, r0: f64, low: f64, p: f64) -> sweep::ScrewSwept<T> {
        let (sin, cos) = angle.sin_cos();
        let at = |(r, h): (f64, f64)| { let (r, h) = (T::from_f64(r), T::from_f64(h * p)); Point2::new(cos * r - sin * h, sin * r + cos * h) };
        let mut path = profile::start(at((r0, 0.0))).line_to(at((r0, 0.125)), tol()).unwrap();
        for to in [(low, 0.4375), (low, 0.6875), (r0, 1.0)] { path = path.line_to(at(to), tol()).unwrap(); }
        let outline = path.end(tol()).unwrap().chain;
        let section = ScrewSection::Around { outline: &outline, plane: SketchPlane::zx(), axis: RevolveAxis { origin: p2(0.0, 0.0).map(T::from_f64), dir: Vec2::new(T::zero() - sin, cos) } };
        screw_sweep(section, T::from_f64(p), ScrewExtent::Turns(T::from_f64(1.3)), tol()).unwrap_or_else(|e| panic!("{e}"))
    }
    macro_rules! lane { ($t:ty, $nm:expr, $angle:expr) => {{
        let swept = thread::<$t>($angle, r0, low, p);
        let cyl = swept.walls.iter().flatten().flatten().filter(|&&f| matches!(swept.body.face_surface(f).unwrap(), geom::Surface::Cylinder { .. })).count();
        let body = swept.body.finished($nm, tol());
        let f = |x: f64| <$t>::from_f64(x);
        let (sn, cs) = (-2.447_000_726_673_077_8f64).sin_cos();
        let (w, u) = (Vec3::new(cs, 0.0, -sn), Vec3::new(sn, 0.0, cs)); let v = w.cross(u);
        let g = |p: Vec3<f64>| Vec3::new(f(p.x), f(p.y), f(p.z));
        let o = w * (0.7 * p); let plane = sweep::test_support::sketch_from_axes(Point3::new(f(o.x), f(o.y), f(o.z)), g(u), g(v), tol());
        let sq = |a: f64| ConstructedProfile::new(plane, vec![{ let q = |x: f64, y: f64| Point2::new(f(x), f(y)); profile::start(q(-a, -a)).line_to(q(a, -a), tol()).unwrap().line_to(q(a, a), tol()).unwrap().line_to(q(-a, a), tol()).unwrap().line_to(profile::Start, tol()).unwrap().into() }]).validate(tol()).unwrap();
        let plate = sweep::extrude(&sq(5e-3), Extrusion::straight(f(3.0 * p), ExtrudeSide::Along), tol()).unwrap().body.finished("plate", tol());
        let mut out = vec![];
        for (nm, r) in [("cut", topo::subtract(&body, &plate, tol())), ("shared", topo::intersect(&body, &plate, tol()))] {
            out.push((nm, match r { Ok(BooleanResult::Body(b)) => { let m = topo::mass_properties(&b.body.finished(nm, tol()), tol(), topo::test_support::resolution(tol().eps())).unwrap().enclosure.enclosure(); format!("{:?}", m.volume.unwrap().pair()) } Ok(_) => "empty".into(), Err(e) => format!("refused {}", short(e)) }));
        }
        let band = Band::linear(tol()).unwrap(); let mut says = vec![];
        for (r, h) in [(r0 - 20.0 * tol().eps(), 0.05), (r0 + 20.0 * tol().eps(), 0.05), (low - 20.0 * tol().eps(), 0.5), (low + 20.0 * tol().eps(), 0.5), (r0, 0.05)] { for k in 0..7 {
            let th = 0.3 + 0.9 * k as f64; for s in [1.0, -1.0] { let z = s * (h + th / TAU) * p;
            says.push(match topo::point_in_solid(&body, { let q = u * (r * th.cos()) + v * (r * th.sin()) + w * (z.rem_euclid(p) + 0.1 * p); Point3::new(f(q.x), f(q.y), f(q.z)) }, band, tol()) { Ok(x) => format!("{x:?}"), Err(_) => "refused".into() }); } } }
        println!("@ lane {} cylinders {cyl} inside {} outside {} {out:?}", $nm, says.iter().filter(|x| *x == "Inside" || *x == "In").count(), says.iter().filter(|x| x.starts_with("Out")).count());
        says
    }} }
    let angle = -2.447_000_726_673_077_8f64; let step = Interval::from_f64(0.01 * angle);
    let a = lane!(f64, "f64", angle);
    let b = lane!(Interval, "added up", (0..100).fold(Interval::zero(), |s, _| s + step));
    let c = lane!(Interval, "written", Interval::from_f64(angle));
    for (nm, x) in [("added up", b), ("written", c)] {
        let ex = a.iter().zip(&x).filter(|(a, x)| a != x && *a != "refused" && *x != "refused").count(); let re = a.iter().zip(&x).filter(|(a, x)| a != x).count();
        println!("@ lane points {nm} against f64: of {} exclude each other {ex}, differ by a refusal {}", a.len(), re - ex);
    }
}
