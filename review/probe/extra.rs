fn circ3(a: Point2<f64>, b: Point2<f64>, c: Point2<f64>) -> Arc2<f64> {
    // arc from a through b to c, about a for conditioning
    let (bx, by, cx, cy) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
    let dd = 2.0 * (bx * cy - by * cx); let (b2, c2) = (bx * bx + by * by, cx * cx + cy * cy);
    let (ux, uy) = ((cy * b2 - by * c2) / dd, (bx * c2 - cx * b2) / dd);
    let r = ux.hypot(uy); let half = (0.5 * c2.sqrt() / r).asin();
    Arc2 { centre: p(a.x + ux, a.y + uy), radius: r, sweep: 2.0 * half * if dd > 0.0 { 1.0 } else { -1.0 } }
}
fn seg2(a: Point2<f64>, b: Point2<f64>, o: Point2<f64>) -> f64 { (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x) }
/// twice the areas (lobe, rest) by polylines, split at the crossing past the corner's band
fn areas(h: &Host, c: Point2<f64>, sg: &Segment<f64>, e: Point2<f64>, eps: f64) -> Option<(f64, f64)> {
    let n = 200000; let mut prev = h.dist(c).0; let mut x = None; let mut last = c;
    for i in 1..=n { let q = point(sg, c, e, i as f64 / n as f64); let dq = h.dist(q); if dq.0 * prev < 0.0 && dq.1 > 0.0 && dq.1 < 1.0 && d(q, c) > 12.0 * eps { x = Some((i, q, h.t0 + dq.1 * h.sw)); } prev = dq.0; last = q; }
    let _ = last; let (ix, qx, tx) = x?; let m = 100000;
    let arc = |t0: f64, t1: f64| (0..m).map(|k| { let f = |k: usize| h.at(t0 + (t1 - t0) * k as f64 / m as f64); seg2(f(k), f(k + 1), qx) }).sum::<f64>();
    let lg = |i0: usize, i1: usize| (i0..i1).map(|i| seg2(point(sg, c, e, i as f64 / n as f64), point(sg, c, e, (i + 1) as f64 / n as f64), qx)).sum::<f64>();
    let end = h.t0 + h.sw; let st = h.at(h.t0);
    Some((arc(tx, end) + seg2(h.at(end), c, qx) + lg(0, ix), arc(h.t0, tx) + lg(ix, n) + seg2(e, st, qx)))
}
fn extra(what: &str, n: usize, mut r: Rng) {
    let eps = Tol::witness().eps(); let k = Tol::witness().k();
    match what {
        // orientation: a lobe past the corner with more area than the loop has beyond it
        "orient" => {
            let v: Vec<f64> = std::env::var("V").unwrap_or("0.87695,1.84553,0.0869,0.0003".into()).split(',').map(|s| s.parse().unwrap()).collect();
            let (x, m, g, pp) = (v[0], v[1], v[2], v[3]);
            let top: f64 = std::env::var("TOP").map_or(0.68, |s| s.parse().unwrap());
            let f = |y: f64| (y - x) * ((y - m).powi(2) + g) * (y + x + 2.0 * m);
            let sc = 1.005 * k / f(pp).abs(); let mut y1 = x; while sc * f(y1) < top { y1 += 1e-5; } y1 -= 1e-5;
            let c1 = (m * m + g) * (x + 2.0 * m - x) + 2.0 * m * x * (x + 2.0 * m); // coefficient of y, below by difference
            let _ = c1; let c1 = { let h = 1e-4; let odd = (f(h) - f(-h)) / (2.0 * h); odd };
            let lam = (sc * c1).abs();
            for bb in [0.2, 0.3, 0.4, 0.5, 0.7, 1.0, 2.0, 4.0] {
                let a: f64 = 1.0; let b = (bb * eps * a).sqrt();
                let ph = |y: f64| (lam * y * eps / b).asin();
                let dsg = -c1.signum(); // leg = arc y minus/plus d
                let h = Host { u: a, v: b, t0: ph(pp), sw: ph(y1) - ph(pp) };
                let on = |y: f64| { let q = h.at(ph(y)); p(q.x, q.y + dsg * sc * f(y) * eps) };
                let (c, mid, e) = (on(y1), on(m), on(pp));
                let mut g3 = circ3(c, mid, e); let se: f64 = std::env::var("SE").map_or(3.0, |s| s.parse().unwrap()); g3.sweep += g3.sweep.signum() * se * eps / g3.radius; let e = g3.landing(c); let sg = Segment::Arc(g3);
                let lp: L = vec![(h.at(h.t0), h.seg()), (c, sg), (e, Segment::Line)];
                let j = judge(&h, c, &sg, e, eps, false);
                let ar = areas(&h, c, &sg, e, eps);
                for (nm, l) in [("fwd", lp.clone()), ("rev", rev(&lp))] {
                    match val(&l) { Ok(vp) => { let s = &vp.loops()[0]; println!("{nm} b {bb} OK lobe {:.3} at {:e}; twice areas lobe {:?}; kept order {} ", j.0 / eps, j.1, ar, d(s.vertices()[1], l[1].0) < 1e-3 * eps); } Err(er) => println!("{nm} b {bb} ERR {:?} lobe {:.3} {:?} \n  {er:?}", why(&er), j.0 / eps, ar) }
                }
                if std::env::var("SHOW").is_ok() { println!("   table: {lp:?}"); }
            }
        }
        "orientl" => {
            // a line leg; heights in eps along the parabola at the ellipse's sharp end
            let (kk, top) = (1.02 * std::env::var("KK").map_or(k, |s| s.parse().unwrap()), std::env::var("TOP").map_or(0.69, |s| s.parse().unwrap()));
            let mut best = (0.0, 0.0);
            let mut dl = 0.01; while dl < 60.0 { let x = 0.5 * (dl * dl / (4.0 * top) - dl); if x > 0.0 && x * (x + dl) >= kk * (2.0 * x + dl) { best = (x, dl); break; } dl += 0.001; }
            let (x, dl) = best; println!("x {x} dl {dl}");
            for rho in [0.001f64, 0.1, 0.5] {
                let a: f64 = std::env::var("A").map_or(1.0, |s| s.parse().unwrap()); let b = (rho * eps * a).sqrt();
                let ph = |y: f64| (y * eps / b).asin();
                let h = Host { u: a, v: b, t0: 0.0, sw: ph(x + dl) };
                let (c, q) = (h.at(h.sw), h.at(ph(x)));
                let st = h.at(0.0); let run = (st.x - c.x) + 3.0 * eps; let t = run / (q.x - c.x);
                let e = p(c.x + run, c.y + t * (q.y - c.y)); let sg = Segment::Line;
                let lp: L = vec![(st, h.seg()), (c, sg), (e, Segment::Line)];
                let j = judge(&h, c, &sg, e, eps, false); let ar = areas(&h, c, &sg, e, eps);
                for (nm, l) in [("fwd", lp.clone()), ("rev", rev(&lp))] {
                    let bx = vali(&l, 1e-3 * eps, &mut r);
                    match val(&l) { Ok(vp) => { let s = &vp.loops()[0]; println!("{nm} rho {rho} OK box {bx} lobe {:.3} at {:e}; twice areas (lobe, rest) {:?}; kept order {}", j.0 / eps, j.1, ar, d(s.vertices()[1], l[1].0) < 1e-3 * eps); } Err(er) => println!("{nm} rho {rho} ERR {:?} lobe {:.3} {:?} {er:?}", why(&er), j.0 / eps, ar) }
                }
                if std::env::var("SHOW").is_ok() { println!("   table: {lp:?}"); }
            }
        }
        "inner" => {
            // the corner inside the arc, a leg out across it: a lobe about eps deep
            let (mut tot, mut refused, mut hist, mut worst, mut boxed) = (0, 0, std::collections::BTreeMap::<String, usize>::new(), 0.0f64, 0);
            let mut shown = 0; let (mut aw, mut fwdok) = (0.0f64, 0);
            for _ in 0..n {
                let u = r.lu(0.05, 20.0); let sw = r.lu(0.05, 3.0); let end = TAU * r.u(); let h = Host { u, v: u * r.lu(0.1, 0.95), t0: end - sw, sw };
                let (tx, ty) = (-h.u * end.sin(), h.v * end.cos()); let sp = tx.hypot(ty); let out = (ty / sp, -tx / sp);
                let off = -eps * r.u(); let e0 = h.at(end); let c = p(e0.x + off * out.0, e0.y + off * out.1);
                let bend = h.u * h.v / sp.powi(3); let w = eps * (1.0 + 0.8 * r.u()); let k = if r.b() { 0.0 } else { bend * 0.5 * r.u() };
                // depth(s) = -off + turn s ... deepest w: turn^2/(2 bend') = w + off
                let bk = bend - k; let turn = (2.0 * bk * (w + off).max(0.0)).sqrt();
                let len = (turn + (2.0 * bk * w).sqrt()) / bk * (1.0 + r.lu(0.3, 1e5)); let len = len.min(0.8 * h.u.min(h.v)).min(if k == 0.0 { 1e9 } else { 1.0 / k });
                let (sg, e) = leg(c, ty.atan2(tx) + PI - turn * -1.0 * -1.0, len, -k);
                let (sg, e, wj) = { let (w1, _, _) = judge(&h, c, &sg, e, eps, false); let (s2, e2) = leg(c, ty.atan2(tx) + PI + turn, len, -k); let (w2, _, _) = judge(&h, c, &s2, e2, eps, false); if w1 > w2 { (sg, e, w1) } else { (s2, e2, w2) } };
                if wj < 1.002 * eps || h.dist(e).0.abs() < 12.0 * eps { continue; }
                let st = h.at(h.t0); if judge(&h, st, &Segment::Line, e, eps, false).2 > 0 { continue; }
                let lp: L = vec![(st, h.seg()), (c, sg), (e, Segment::Line)]; let mut q = lp.clone(); q.rotate_left(1);
                let res = [val(&lp).is_ok(), val(&q).is_ok(), val(&rev(&lp)).is_ok(), vali(&rev(&lp), 1e-4 * eps, &mut r)];
                tot += 1; let anch = { let (s3, e3) = (sg, e); let sh = |q: Point2<f64>| p(q.x - (c.x - e0.x), q.y - (c.y - e0.y)); let s3 = match s3 { Segment::Arc(g) => Segment::Arc(Arc2 { centre: sh(g.centre), ..g }), o => o }; judge(&h, e0, &s3, sh(e3), eps, false).0 };
                if res[2] || res[3] { aw = aw.max(anch / eps); } if res[0] || res[1] { fwdok += 1; }
                if res.iter().any(|x| *x) { worst = worst.max(wj / eps); boxed += res[3] as usize; *hist.entry(format!("{} {} {res:?}", if k == 0.0 { "line" } else { "circ" }, (wj / eps * 10.0).floor() / 10.0)).or_default() += 1; if shown < 3 && wj > 1.3 * eps { shown += 1; println!("w {} off {} {lp:?}", wj / eps, off / eps); } } else { refused += 1; }
            }
            println!("validated from the arc ending at the corner {fwdok}; deepest lobe against the arc anchored at its start {aw:.4}"); println!("lobes past eps: {tot}, refused in every order {refused}, box ok {boxed}, deepest validated {worst:.4}\n{hist:#?}");
        }
        "scal" => {
            let mut h1 = std::collections::BTreeMap::<String, usize>::new(); let (mut bx, mut mem, mut memref) = (0, 0, 0); let mut whyr = std::collections::BTreeMap::<String, usize>::new();
            for _ in 0..n {
                let u = r.lu(0.05, 20.0); let sw = r.lu(0.1, 3.0); let end = TAU * r.u(); let h = Host { u, v: u * r.lu(0.2, 0.95), t0: end - sw, sw };
                let (tx, ty) = (-h.u * end.sin(), h.v * end.cos()); let sp = tx.hypot(ty); let out = (ty / sp, -tx / sp);
                let off = 0.95 * eps * (2.0 * r.u() - 1.0); let e0 = h.at(end); let c = p(e0.x + off * out.0, e0.y + off * out.1);
                let turn = r.lu(1.0 * eps.sqrt(), 60.0 * eps.sqrt()) * if r.b() { 1.0 } else { -1.0 };
                let (sg, e) = leg(c, ty.atan2(tx) + PI + turn, r.lu(0.05, 0.5) * h.v, 0.0);
                if h.dist(e).0.abs() < 12.0 * eps { continue; }
                let mut lp: L = vec![(h.at(h.t0), h.seg()), (c, sg), (e, Segment::Line)]; if r.b() { lp = rev(&lp); }
                let row = [val(&lp).is_ok(), valt::<geom_core::Dual<f64>>(&lp), valt::<Interval>(&lp), vals(&lp)];
                *h1.entry(format!("f64 {} dual {} box {} sym {}", row[0], row[1], row[2], row[3])).or_default() += 1;
                let w = eps * r.lu(1e-3, 0.25);
                let bl = Profile::new(SketchPlane::<Interval>::xy(), vec![stated::<Interval>(&lp, w, &mut || 1.0)]).validate(Tol::witness()).is_ok();
                if bl { bx += 1; for _ in 0..6 { let mut q = lp.clone(); for v in q.iter_mut() { v.0 = p(v.0.x + w * (2.0 * r.u() - 1.0), v.0.y + w * (2.0 * r.u() - 1.0)); } mem += 1; if let Err(er) = val(&q) { memref += 1; *whyr.entry(why(&er)).or_default() += 1; } } }
            }
            println!("{h1:#?}\nboxes ok {bx}, members {mem}, refused at a member {memref} {whyr:?}");
        }
        "case" => {
            let e6 = (eps * 1e6).round() == 1.0;
            let (h, c, e) = if e6 { (Host { u: 8.903101037893085, v: 4.114301976244786, t0: 6.150401917684111, sw: 0.24865274988235148 }, p(8.843401703128697, 0.47565529417933927), p(9.502065440231531, -2.1454845191214003)) }
                else { (Host { u: 0.5224618929151434, v: 3.3543350717571596, t0: 4.22657911717841, sw: 0.007451838216386722 }, p(-0.24050077061074313, -2.9778175227778125), p(-0.2463914385013015, -2.9582059042831936)) };
            let st = h.at(h.t0); let lp: L = vec![(st, h.seg()), (c, Segment::Line), (e, Segment::Line)];
            pair(&h, st, c, &Segment::Line, e);
            pairs(&rev(&lp), 2, 0); pairs(&rev(&lp), 1, 2);
            let mut q = lp.clone(); q.rotate_left(1); let mut q2 = lp.clone(); q2.rotate_left(2);
            for (n, l) in [("fwd", &lp), ("rot1", &q), ("rot2", &q2), ("rev", &rev(&lp))] { println!("{n}: {:?}", val(l).map(|_| "OK")); }
        }
        _ => { let _ = (n, &mut r, PI); }
    }
}

fn pair(h: &Host, st: Point2<f64>, c: Point2<f64>, sg: &Segment<f64>, e: Point2<f64>) {
    use geom_brep::curve_pair::{InOnePlane, SketchSpan, SpanEnd};
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let Segment::Ellipse(el) = h.seg() else { return };
    let a = || SketchSpan::ellipse(st, c, el).unwrap();
    let b = || match sg { Segment::Arc(g) => SketchSpan::arc(c, e, *g).unwrap(), _ => { let (dir, len) = UnitVec2::chord(e - c); SketchSpan::line(&geom_brep::SketchLine::along(c, dir, len), e) } };
    for (n, r) in [("arc,leg", InOnePlane::in_sketch(a(), b()).sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band).meet(band)), ("leg,arc", InOnePlane::in_sketch(b(), a()).sharing(&[(SpanEnd::Start, SpanEnd::Stop)], band).meet(band))] {
        match r { Ok(m) => println!("{n}: points {:?}\n   took_in {:?}", m.points, m.took_in), Err(f) => println!("{n}: refused {:?} found {:?}", f.fault, f.found) }
    }
}

/// The reader on segments i and j of a loop, by their stored numbers, j next after i.
fn pairs(l: &L, i: usize, j: usize) {
    use geom_brep::curve_pair::{InOnePlane, SketchSpan, SpanEnd};
    let band = geom_core::Band::linear(Tol::witness()).unwrap(); let n = l.len();
    let span = |k: usize| { let (a, b) = (l[k].0, l[(k + 1) % n].0); match l[k].1 { Segment::Line => { let (dir, len) = UnitVec2::chord(b - a); SketchSpan::line(&geom_brep::SketchLine::along(a, dir, len), b) } Segment::Arc(g) => SketchSpan::arc(a, b, g).unwrap(), Segment::Ellipse(g) => SketchSpan::ellipse(a, b, g).unwrap() } };
    for (nm, r) in [("ij", InOnePlane::in_sketch(span(i), span(j)).sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band).meet(band)), ("ji", InOnePlane::in_sketch(span(j), span(i)).sharing(&[(SpanEnd::Start, SpanEnd::Stop)], band).meet(band))] {
        match r { Ok(m) => println!("{nm} {i} {j}: points {:?}\n   took_in {:?}", m.points, m.took_in), Err(f) => println!("{nm} {i} {j}: refused {:?} found {:?}", f.fault, f.found) }
    }
}
