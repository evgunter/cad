fn why(e: &ProfileError) -> String { let s = format!("{e:?}"); s.split(['{', '(']).next().unwrap().trim().to_string() + if s.contains("Crossing") {":X"} else if s.contains("Overlap") {":O"} else if s.contains("Touch") {":T"} else {""} }
/// leg from corner `c` with heading `h`, length len; curved with curvature k (0: line)
fn leg(c: Point2<f64>, h: f64, len: f64, k: f64) -> (Segment<f64>, Point2<f64>) {
    if k == 0.0 { return (Segment::Line, p(c.x + len * h.cos(), c.y + len * h.sin())); }
    let r = 1.0 / k.abs(); let s = k.signum();
    let ce = p(c.x - s * r * h.sin(), c.y + s * r * h.cos());
    let a = Arc2 { centre: ce, radius: r, sweep: s * len / r };
    (Segment::Arc(a), a.landing(c))
}
/// (deepest excused lobe, any end on, number of crossings past the band) of leg C->E against the host arc
fn judge(h: &Host, c: Point2<f64>, sg: &Segment<f64>, e: Point2<f64>, eps: f64, shared_far: bool) -> (f64, f64, usize) {
    let n = 4000; let mut prev = h.dist(c); let mut run = prev.0.abs(); let mut worst = 0.0; let mut far = 0.0; let mut nx = 0;
    // geometric+uniform sampling
    let mut ss: Vec<f64> = (1..=n).map(|i| i as f64 / n as f64).collect();
    let l = d(c, e).max(1e-300); let mut g = eps / l; while g < 1.0 { ss.push(g); g *= 1.02; }
    ss.sort_by(f64::total_cmp);
    let mut ps = 0.0;
    for s in ss {
        let q = point(sg, c, e, s); let now = h.dist(q);
        if now.0 * prev.0 < 0.0 && now.1 > 0.0 && now.1 < 1.0 && now.0.abs() < 0.2 * h.v.min(h.u) {
            let (mut lo, mut hi) = (ps, s);
            for _ in 0..60 { let m = 0.5 * (lo + hi); if h.dist(point(sg, c, e, m)).0 * prev.0 < 0.0 { hi = m } else { lo = m } }
            let x = point(sg, c, e, lo);
            if d(x, c) > 12.0 * eps && !(shared_far && d(x, e) < 12.0 * eps) { nx += 1; let run = if shared_far { let mut after = 0.0f64; for i in 0..=2000 { let q = point(sg, c, e, lo + (1.0 - lo) * i as f64 / 2000.0); after = after.max(h.dist(q).0.abs()); } run.min(after) } else { run }; if run > worst { worst = run; far = d(x, c); } }
        }
        run = run.max(now.0.abs()); prev = now; ps = s;
    }
    (worst, far, nx)
}
fn run(what: &str, n: usize, mut r: Rng) {
    let eps = Tol::witness().eps();
    println!("eps {eps:e} k {} {what} n {n}", Tol::witness().k());
    match what {
        // 2. outward leaving corners and corners off by up to 0.7
        "mend" => {
            let mut bad: std::collections::BTreeMap<String, usize> = Default::default(); let (mut ok, mut tot) = (0, 0);
            let maxoff: f64 = std::env::var("OFF").map_or(0.7, |s| s.parse().unwrap());
            let mv: f64 = std::env::var("MOVE").map_or(0.0, |s| s.parse().unwrap());
            for _ in 0..n {
                let u = r.lu(0.05, 50.0); let h = { let sw = r.lu(0.05, 3.0); let end = TAU * r.u(); Host { u, v: u * r.lu(0.1, 0.95), t0: end - sw, sw } };
                let end = h.t0 + h.sw; let (tx, ty) = (-h.u * end.sin(), h.v * end.cos()); let sp = tx.hypot(ty);
                let out = (ty / sp, -tx / sp); let off = maxoff * eps * (2.0 * r.u() - 1.0) * if maxoff == 0.0 { 0.0 } else { 1.0 };
                let e0 = h.at(end); let c = p(e0.x + off * out.0, e0.y + off * out.1);
                let back = ty.atan2(tx) + PI; // heading back
                let turn = r.lu(0.3 * eps.sqrt(), 0.2);
                let k = if r.b() { 0.0 } else { (0.2 + 0.5 * r.u()) * (h.u * h.v / sp.powi(3)) };
                // outward is clockwise side when going back?  back rotated so it leans to `out`
                let hd = if maxoff == 0.0 { back - turn } else if r.b() { back - turn } else { back + turn };
                let len = r.lu(0.02, 0.5) * h.u * h.sw.min(1.0);
                let (sg, e) = leg(c, hd, len, k);
                let (w, _, _) = judge(&h, c, &sg, e, eps, false);
                if w > 0.7 * eps { continue; }
                // ends definite
                let de = h.dist(e); if de.0.abs() < 12.0 * eps { continue; }
                let st = h.at(h.t0);
                let lp: L = vec![(st, h.seg()), (c, sg), (e, Segment::Line)];
                // third line must be clean: skip if it meets the host arc past st
                let l3 = judge(&h, st, &Segment::Line, e, eps, false); if l3.2 > 0 { continue; }
                tot += 1;
                let lp = if mv > 0.0 { moved(&lp, TAU * r.u(), (mv * (2.0 * r.u() - 1.0), mv * (2.0 * r.u() - 1.0))) } else { lp };
                let rot: L = { let mut q = lp.clone(); q.rotate_left(1); q };
                let mut good = true;
                for (nm, l) in [("fwd", lp.clone()), ("rot", rot), ("rev", rev(&lp))] {
                    if let Err(e) = val(&l) { good = false; *bad.entry(format!("{nm} {} {}", if k == 0.0 { "line" } else { "circ" }, why(&e))).or_default() += 1; if std::env::var("SHOW").is_ok() { println!("{h:?} off {:.3} turn {turn:e} k {k} len {len} w {:.3} {e:?}", off / eps, w / eps); } }
                }
                ok += good as usize;
            }
            println!("tot {tot} all-ok {ok} {bad:#?}");
        }
        // 1. nothing with a real fault
        "fault" => {
            let (mut ok, mut exc, mut okb, mut viol, mut two) = (0, 0, 0, 0, 0); let mut deepest = 0.0f64; let mut asym = 0;
            for _ in 0..n {
                let u = r.lu(0.05, 20.0); let ratio = if r.u() < 0.2 { r.lu(1e-4, 0.1) } else { r.lu(0.1, 0.95) };
                let sw = if r.u() < 0.2 { TAU - r.lu(1e-6, 1.0) } else { r.lu(1e-3, 6.0) };
                let mut h = Host { u, v: u * ratio, t0: TAU * r.u(), sw }; if r.b() { std::mem::swap(&mut h.u, &mut h.v); }
                let end = h.t0 + h.sw; let (tx, ty) = (-h.u * end.sin(), h.v * end.cos()); let sp = tx.hypot(ty);
                let out = (ty / sp, -tx / sp);
                let off = eps * 0.98 * (2.0 * r.u() - 1.0) * if r.u() < 0.3 { 0.0 } else { 1.0 };
                let e0 = h.at(end); let c = p(e0.x + off * out.0, e0.y + off * out.1);
                let st = h.at(h.t0); let bend = h.u * h.v / sp.powi(3);
                let mode = r.u();
                let (sg, e, closed) = if mode < 0.35 {
                    // through a chosen arc point then on: lobe chosen
                    let sag = eps * r.lu(0.05, 5.0); let k = if r.b() { 0.0 } else { bend * (2.0 * r.u() - 0.5) };
                    let dk = (bend - k).abs().max(1e-9); let l = (8.0 * sag / dk).sqrt(); let turn = 0.5 * dk * l;
                    let len = l * (1.0 + r.lu(1e-3, 20.0)); let sg = leg(c, ty.atan2(tx) + PI + turn * if bend > k { 1.0 } else { -1.0 }, len, -k); (sg.0, sg.1, false)
                } else if mode < 0.6 {
                    let turn = r.lu(0.03 * eps.sqrt(), 0.5) * if r.b() { 1.0 } else { -1.0 }; let k = if r.b() { 0.0 } else { bend * (3.0 * r.u() - 1.5) };
                    let l = r.lu(20.0 * eps, 3.0 * h.u); let base = if r.u() < 0.2 { 0.0 } else { PI };
                    let sg = leg(c, ty.atan2(tx) + base + turn, l.min(if k == 0.0 { 1e9 } else { 5.0 / k.abs() }), -k); (sg.0, sg.1, false)
                } else {
                    // two-segment loop, back to the start (or near it)
                    let ch = d(c, st); let hd = (st.y - c.y).atan2(st.x - c.x);
                    let x = match (4.0 * r.u()) as u8 { 0 => 0.0, 1 => r.lu(1e-9, 0.5), _ => {
                        // circle whose sagitta matches the arc's to within a few eps
                        let m = h.at(h.t0 + 0.5 * h.sw); let mc = p(0.5 * (c.x + st.x), 0.5 * (c.y + st.y));
                        let sgta = (m.x - mc.x) * -hd.sin() + (m.y - mc.y) * hd.cos(); let s = sgta + eps * (4.0 * r.u() - 2.0);
                        // half chord a, sagitta s : curvature, signed
                        let a = 0.5 * ch; -2.0 * s / (a * a + s * s) } };
                    if x == 0.0 || (x * ch * 0.5).abs() >= 0.98 { (Segment::Line, st, true) } else {
                        let half = (0.5 * ch * x).asin(); let rr = 1.0 / x.abs();
                        let q = leg(c, hd - half, 2.0 * half.abs() * rr, x); (q.0, st, true) }
                };
                if d(c, e) < 15.0 * eps { continue; }
                let mut lp: L = vec![(st, h.seg()), (c, sg)]; if !closed { lp.push((e, Segment::Line)); }
                let (w, far, nx) = judge(&h, c, &sg, e, eps, closed);
                let m = |k: usize| -> bool { let mut q = lp.clone(); q.rotate_left(k % lp.len()); val(&q).is_ok() };
                let fwok = val(&lp).is_ok() || m(1); let rvok = val(&rev(&lp)).is_ok(); let any = fwok || rvok;
                // the reversed arc starts at the corner, and the kernel's arc runs from there: moved by the corner's own offset
                let sh = |q: Point2<f64>| p(q.x - (c.x - e0.x), q.y - (c.y - e0.y));
                let sgr = match sg { Segment::Arc(g) => Segment::Arc(Arc2 { centre: sh(g.centre), ..g }), o => o };
                let wr = judge(&h, e0, &sgr, sh(e), eps, closed).0;
                let w = if fwok { w.max(if rvok { wr } else { 0.0 }) } else if rvok { wr } else { w }; asym += (fwok != rvok) as usize;
                let bw = eps * r.lu(1e-6, 0.3); let bx = vali(&lp, bw, &mut r);
                ok += any as usize; okb += bx as usize;
                if closed && any { two += 1; }
                if any && nx > 0 { exc += 1; deepest = deepest.max(w / eps); }
                let de = h.dist(e); let end_on = !closed && de.0.abs() < 0.9 * eps && de.1 > 0.0 && de.1 < 1.0;
                // whole: is the leg within eps of the arc all along in a closed pair
                let whole = closed && { (0..=2000).all(|i| { let q = point(&sg, c, e, i as f64 / 2000.0); let z = h.dist(q); z.0.abs() < 0.9 * eps && z.1 >= 0.0 && z.1 <= 1.0 }) };
                if (any || bx) && (w > eps * (1.0 + 1e-3) + 2.0 * bw * (bx && !any) as u8 as f64 || end_on || whole) {
                    viol += 1; if viol < 12 { println!("VIOL any {any} box {bx} w {:.4} far {far:e} nx {nx} end_on {end_on} whole {whole} {h:?} off {:.3} closed {closed} c {c:?} {sg:?} e {e:?}", w / eps, off / eps); }
                }
            }
            println!("ok {ok} okbox {okb} excused {exc} deepest {deepest:.4} two-seg ok {two} viol {viol} one-way {asym}");
        }
        _ => extra(what, n, r),
    }
}
include!("extra.rs");
