//! Review probes: not for merging.
use super::*;
use std::collections::HashMap as Map;
use std::fmt::Write as _;
use std::rc::Rc;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn n(&mut self, k: usize) -> usize { (self.next() >> 20) as usize % k }
}

#[derive(Clone, Debug)]
enum X {
    P(usize), C(f64), Pi,
    Add(Rc<X>, Rc<X>), Sub(Rc<X>, Rc<X>), Mul(Rc<X>, Rc<X>), Div(Rc<X>, Rc<X>),
    Neg(Rc<X>), Sqrt(Rc<X>), Sin(Rc<X>), Cos(Rc<X>), Asin(Rc<X>), Atan(Rc<X>),
    A2(Rc<X>, Rc<X>), Da(Rc<X>, Rc<X>), Abs(Rc<X>), Sq(Rc<X>),
}
use X::*;
fn b(x: X) -> Rc<X> { Rc::new(x) }
fn add(x: X, y: X) -> X { Add(b(x), b(y)) }
fn sub(x: X, y: X) -> X { Sub(b(x), b(y)) }
fn mul(x: X, y: X) -> X { Mul(b(x), b(y)) }
fn div(x: X, y: X) -> X { Div(b(x), b(y)) }
fn sqrt(x: X) -> X { Sqrt(b(x)) }
fn sq(x: X) -> X { Sq(b(x)) }

const VAL: [f64; 3] = [0.3, 0.4, 0.55];
fn build(x: &X) -> Sym<f64> {
    match x {
        P(i) => p(["p", "q", "r"][*i], VAL[*i]),
        C(c) => Sym::from_f64(*c),
        Pi => Sym::pi(),
        Add(x, y) => build(x) + build(y),
        Sub(x, y) => build(x) - build(y),
        Mul(x, y) => build(x) * build(y),
        Div(x, y) => build(x) / build(y),
        Neg(x) => -build(x),
        Sqrt(x) => build(x).sqrt(),
        Sin(x) => build(x).sin_cos().0,
        Cos(x) => build(x).sin_cos().1,
        Asin(x) => build(x).asin(),
        Atan(x) => build(x).atan(),
        A2(y, x) => build(y).atan2(build(x)),
        Da(y, x) => build(y).direction_angle(build(x)),
        Abs(x) => build(x).abs(),
        Sq(x) => build(x).powi(2),
    }
}
fn py(x: &X) -> String {
    match x {
        P(i) => ["p", "q", "r"][*i].into(),
        C(c) => format!("M({c:?})"),
        Pi => "PI".into(),
        Add(x, y) => format!("({}+{})", py(x), py(y)),
        Sub(x, y) => format!("({}-{})", py(x), py(y)),
        Mul(x, y) => format!("({}*{})", py(x), py(y)),
        Div(x, y) => format!("DIV({},{})", py(x), py(y)),
        Neg(x) => format!("(-{})", py(x)),
        Sqrt(x) => format!("SQRT({})", py(x)),
        Sin(x) => format!("SIN({})", py(x)),
        Cos(x) => format!("COS({})", py(x)),
        Asin(x) => format!("ASIN({})", py(x)),
        Atan(x) => format!("ATAN({})", py(x)),
        A2(y, x) => format!("ATAN2({},{})", py(y), py(x)),
        Da(y, x) => format!("DIRA({},{})", py(y), py(x)),
        Abs(x) => format!("ABS({})", py(x)),
        Sq(x) => format!("SQ({})", py(x)),
    }
}

/// An operand: roots, quotients, sines, other inverse functions. `d` levels of nesting.
fn operand(r: &mut R, d: usize) -> X {
    let v = |r: &mut R| P(r.n(3));
    let one = || C(1.0);
    match r.n(if d == 0 { 13 } else { 22 }) {
        0 | 1 => v(r),
        2 => mul(v(r), v(r)),
        3 => div(v(r), add(one(), sq(v(r)))),
        4 => sqrt(div(add(one(), v(r)), C(2.0))),
        5 => { let q = v(r); sqrt(div(sq(q.clone()), add(one(), sq(q)))) }
        6 => Neg(b(sq(v(r)))),
        7 => sub(one(), sq(v(r))),
        8 => Abs(b(v(r))),
        9 => sqrt(v(r)),
        10 => C([0.0, 1.0, -1.0, 0.5, -0.6][r.n(5)]),
        11 => { let (h, q) = (v(r), v(r)); sqrt(div(add(h, q.clone()), mul(C(2.0), q))) }
        12 => { let (h, q) = (v(r), v(r)); div(h.clone(), sqrt(add(sq(h), sq(q)))) }
        13 => Sin(b(v(r))),
        14 => Cos(b(v(r))),
        15 => mul(Sin(b(v(r))), v(r)),
        16 => { let t = operand(r, d - 1); div(Atan(b(t)), C(2.0)) }
        17 => { let t = operand(r, d - 1); div(Asin(b(t)), C([2.0, 3.0][r.n(2)])) }
        18 => { let t = angle(r, d - 1, 2); Cos(b(t)) }
        19 => { let t = angle(r, d - 1, 2); Sin(b(t)) }
        20 => mul(operand(r, d - 1), operand(r, d - 1)),
        _ => mul(Sin(b(v(r))), Cos(b(v(r)))),
    }
}
static WITH_DA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
fn term(r: &mut R, d: usize) -> X {
    let k = [1.0, 2.0, 3.0, 4.0, 5.0, -1.0, -2.0, -3.0, -4.0][r.n(9)];
    let m = [1.0, 1.0, 1.0, 2.0, 4.0, 3.0][r.n(6)];
    let da = WITH_DA.load(std::sync::atomic::Ordering::Relaxed);
    let base = match r.n(12) {
        0..=4 => Asin(b(operand(r, d))),
        5 => Atan(b(operand(r, d))),
        6 | 7 if da => Da(b(operand(r, d)), b(operand(r, d))),
        6 | 7 | 8 => A2(b(operand(r, d)), b(operand(r, d))),
        9 => A2(b(operand(r, d)), b(add(C(1.0), sq(operand(r, d))))),
        10 => {
            let s = operand(r, d);
            let y = match r.n(5) {
                0 => add(C(0.25), sq(s)), 1 => Neg(b(add(C(0.25), sq(s)))),
                2 => sqrt(add(C(1.0), sq(s))), 3 => sq(s), _ => sqrt(s),
            };
            if r.n(4) == 0 { A2(b(C(0.0)), b(y)) } else { A2(b(y), b(C(0.0))) }
        }
        _ => return P(r.n(3)),
    };
    div(mul(C(k), base), C(m))
}
fn angle(r: &mut R, d: usize, most: usize) -> X {
    let n = 1 + r.n(most);
    let mut a = term(r, d);
    for _ in 1..n {
        // one term twice, sometimes
        let t = if r.n(5) == 0 { a.clone() } else { term(r, d) };
        a = if r.n(2) == 0 { add(a, t) } else { sub(a, t) };
    }
    if r.n(4) == 0 {
        a = add(a, div(mul(Pi, C([1.0, -1.0, 2.0, 5.0, 3.0][r.n(5)])), C([1.0, 2.0, 3.0, 4.0, 6.0, 9.0][r.n(6)])));
    }
    a
}
fn trig(r: &mut R, a: X) -> X { if r.n(2) == 0 { Sin(b(a)) } else { Cos(b(a)) } }

fn rat(c: &Rat) -> String {
    let e = c.exp2;
    let base = format!("M({})/M({})", c.num, c.den);
    format!("({base}*M(2)**({e}))")
}
struct Pr { defs: Vec<String>, seen: Map<u128, String>, frozen: usize }
impl Pr {
    fn poly(&mut self, f: &Poly, s: &Session) -> String {
        if f.terms().is_empty() { return "M(0)".into(); }
        let mut out = String::new();
        for (m, c) in f.terms() {
            if !out.is_empty() { out.push('+'); }
            let _ = write!(out, "{}", rat(c));
            for (id, e) in m {
                let n = self.indet(*id, s);
                let _ = write!(out, "*{n}**{e}");
            }
        }
        format!("({out})")
    }
    fn form(&mut self, f: &Form, s: &Session) -> String {
        if f.poisoned { return "POISON()".into(); }
        let (n, d) = (self.poly(&f.num, s), self.poly(&f.den, s));
        if f.den.as_constant().is_some() { format!("({n}/{d})") } else { format!("DIV({n},{d})") }
    }
    fn indet(&mut self, id: u128, s: &Session) -> String {
        if let Some(n) = self.seen.get(&id) { return n.clone(); }
        let def = if id == INDET_PI { "PI".to_string() }
        else if let Some(i) = (0..3).find(|i| indet_param(test_utils::symbol_id(["p", "q", "r"][*i])) == id) {
            ["p", "q", "r"][i].to_string()
        } else if let Some(a) = s.atoms.get(&id) {
            let args: Vec<String> = a.args.iter().flatten().cloned().collect::<Vec<_>>().iter().map(|f| self.form(f, s)).collect();
            let f = match a.op {
                SymOp::Sqrt => "SQRT", SymOp::Abs => "ABS", SymOp::Sin => "SIN", SymOp::Cos => "COS",
                SymOp::Asin => "ASIN", SymOp::Atan => "ATAN", SymOp::Atan2 => "ATAN2",
                o => panic!("{o:?}"),
            };
            format!("{f}({})", args.join(","))
        } else { self.frozen += 1; self.node(SymId(id), s) };
        let name = format!("a{}", self.defs.len());
        self.defs.push(def);
        self.seen.insert(id, name.clone());
        name
    }
    fn node(&mut self, id: SymId, s: &Session) -> String {
        let n = s.node_of(id).unwrap();
        if n.op == SymOp::Reading { return self.node(n.kids[0], s); }
        let k: Vec<String> = n.kids().to_vec().into_iter().map(|k| self.node(k, s)).collect();
        match n.op {
            SymOp::Param => self.indet(indet_param(n.payload), s),
            SymOp::Lit => format!("M({:?})", f64::from_bits(n.payload)),
            SymOp::Pi => "PI".into(),
            SymOp::Add => format!("({}+{})", k[0], k[1]), SymOp::Sub => format!("({}-{})", k[0], k[1]),
            SymOp::Mul => format!("({}*{})", k[0], k[1]), SymOp::Quotient => format!("DIV({},{})", k[0], k[1]),
            SymOp::Neg => format!("(-{})", k[0]), SymOp::Powi => format!("({})**{}", k[0], n.payload as u32 as i32),
            SymOp::Sqrt => format!("SQRT({})", k[0]), SymOp::Abs => format!("ABS({})", k[0]),
            SymOp::Sin => format!("SIN({})", k[0]), SymOp::Cos => format!("COS({})", k[0]),
            SymOp::Asin => format!("ASIN({})", k[0]), SymOp::Atan => format!("ATAN({})", k[0]),
            SymOp::Atan2 => format!("ATAN2({},{})", k[0], k[1]),
            o => panic!("{o:?}"),
        }
    }
}
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d) }

/// Every early form beside its expression, to be valued elsewhere.
#[test]
#[ignore]
fn rv_dump_forms() {
    use std::io::Write as _;
    let seed = env("RV_SEED", 1) as u64;
    let secs = env("RV_SECS", 25) as u64;
    let t0 = std::time::Instant::now();
    let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("RV_OUT").unwrap()).unwrap());
    let mut r = R(seed.wrapping_mul(0x1234_5678_9abc_def1));
    let (mut n, mut worst, mut skipped) = (0, 0u128, 0);
    while t0.elapsed().as_secs() < secs {
        let a = { let d = r.n(3); let most = 1 + r.n(4); angle(&mut r, d, most) };
        let mut e = trig(&mut r, a);
        match r.n(6) {
            0 => { let t = P(r.n(3)); e = mul(e, trig(&mut r, t)); }
            1 => { let a = angle(&mut r, 0, 1); e = add(e.clone(), mul(e, trig(&mut r, a))); }
            _ => {}
        }
        let s = py(&e);
        with_session(budget(), || {
            let x = build(&e);
            SESSION.with(|c| {
                let mut c = c.borrow_mut();
                let sess = c.as_mut().unwrap();
                let t = std::time::Instant::now();
                let form = early_form(sess, x.node());
                let ms = t.elapsed().as_millis();
                if ms > worst { worst = ms; println!("{ms} ms, {} over {} terms: {s}", form.num.terms().len(), form.den.terms().len()); }
                if form.num.terms().len() + form.den.terms().len() > 150 { skipped += 1; return; }
                let mut pr = Pr { defs: vec![], seen: Map::new(), frozen: 0 };
                let top = pr.form(&form, sess);
                if pr.defs.iter().map(String::len).sum::<usize>() > 60_000 { skipped += 1; return; }
                writeln!(f, "{}\t{}\t{}\t{}\t{}", n, pr.frozen, s, pr.defs.join(";"), top).unwrap();
            });
        });
        n += 1;
    }
    println!("{n} drawn, {skipped} too long to write, worst {worst} ms, seed {seed}");
}

/// `x` written another way, the same real wherever both have a value.
fn rewrite(x: &X, r: &mut R) -> X {
    let w = |y: &Rc<X>, r: &mut R| rewrite(y, r);
    match x {
        P(_) | C(_) | Pi => x.clone(),
        Add(x, y) => { let (x, y) = (w(x, r), w(y, r)); if r.n(2) == 0 { add(y, x) } else { sub(x, Neg(b(y))) } }
        Sub(x, y) => { let (x, y) = (w(x, r), w(y, r)); if r.n(2) == 0 { add(Neg(b(y)), x) } else { sub(x, y) } }
        Mul(x, y) => match (&**x, r.n(3)) {
            (Add(u, v), 0) => { let y = w(y, r); add(mul(w(u, r), y.clone()), mul(y, w(v, r))) }
            _ => mul(w(y, r), w(x, r)),
        },
        Div(x, y) => { let (x, y) = (w(x, r), w(y, r)); if r.n(2) == 0 { mul(x, div(C(1.0), y)) } else { div(x, y) } }
        Neg(x) => mul(C(-1.0), w(x, r)),
        Sqrt(x) => sqrt(w(x, r)),
        Asin(x) => Asin(b(w(x, r))),
        Atan(x) => Atan(b(w(x, r))),
        Abs(x) => Abs(b(w(x, r))),
        A2(y, x) => A2(b(w(y, r)), b(w(x, r))),
        Da(y, x) => Da(b(w(y, r)), b(w(x, r))),
        Sq(x) => { let y = w(x, r); match (&**x, r.n(2)) {
            (Sin(a), 0) => sub(C(1.0), sq(Cos(b(w(a, r))))),
            (Sqrt(a), 0) => w(a, r),
            _ => mul(y, w(x, r)) } }
        Sin(a) => match (&**a, r.n(2)) {
            (Add(u, v), 0) => { let (u, v) = (b(w(u, r)), b(w(v, r))); add(mul(Sin(u.clone()), Cos(v.clone())), mul(Cos(u), Sin(v))) }
            (Sub(u, v), 0) => { let (u, v) = (b(w(u, r)), b(w(v, r))); sub(mul(Sin(u.clone()), Cos(v.clone())), mul(Cos(u), Sin(v))) }
            _ => Neg(b(Sin(b(Neg(b(w(a, r))))))),
        },
        Cos(a) => match (&**a, r.n(2)) {
            (Add(u, v), 0) => { let (u, v) = (b(w(u, r)), b(w(v, r))); sub(mul(Cos(u.clone()), Cos(v.clone())), mul(Sin(u), Sin(v))) }
            (Sub(u, v), 0) => { let (u, v) = (b(w(u, r)), b(w(v, r))); add(mul(Cos(u.clone()), Cos(v.clone())), mul(Sin(u), Sin(v))) }
            _ => Cos(b(Neg(b(w(a, r))))),
        },
    }
}
/// Identities by rewriting, asked at several budgets: one line a case, to compare two trees.
#[test]
#[ignore]
fn rv_identities() {
    use std::io::Write as _;
    WITH_DA.store(false, std::sync::atomic::Ordering::Relaxed);
    let seed = env("RV_SEED", 1) as u64;
    let secs = env("RV_SECS", 40) as u64;
    let t0 = std::time::Instant::now();
    let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("RV_OUT").unwrap()).unwrap());
    let retry = SymRetry { bits: Some(1024), ..SymRetry::kept_atom() };
    let most = env("RV_N", 100_000);
    for i in 0..most {
        if t0.elapsed().as_secs() >= secs { break; }
        let mut r = R((seed << 32) ^ (i as u64).wrapping_mul(0x5851_f42d_4c95_7f2d));
        let (d, k) = (r.n(2), 1 + r.n(3));
        let a = angle(&mut r, d, k);
        let mut e = trig(&mut r, a);
        for _ in 0..r.n(4) {
            let o = { let d = r.n(2); operand(&mut r, d) };
            e = match r.n(4) {
                0 => add(e, o), 1 => mul(e, o), 2 => sq(add(e, o)),
                _ => { let t = angle(&mut r, 0, 1); mul(add(e, o), trig(&mut r, t)) }
            };
        }
        let e2 = rewrite(&e, &mut r);
        let mut line = format!("{i}");
        for (terms, degree) in [(4096, 128), (256, 128), (64, 128), (24, 32)] {
            let b = SymBudget { max_terms: terms, max_degree: degree };
            let t = std::time::Instant::now();
            let (ok, counts) = with_session_retry(b, SymRules::shipped(), retry, || {
                let x = build(&e) - build(&e2);
                discharge_in(x.node(), Path::Decision)
            });
            let _ = counts;
            let _ = write!(line, "\t{}\t{}", ok.map_or("-".into(), |(g, a)| format!("{g:?}{a}")), t.elapsed().as_millis());
        }
        writeln!(f, "{line}\t{}\t{}", py(&e), py(&e2)).unwrap();
    }
    println!("done in {:?}", t0.elapsed());
}
/// One drawn case (`RV_SEED`, `RV_CASE`) with a rule shut at a time, and each rung's clock.
#[test]
#[ignore]
fn rv_one() {
    WITH_DA.store(false, std::sync::atomic::Ordering::Relaxed);
    let (seed, i) = (env("RV_SEED", 1) as u64, env("RV_CASE", 0) as u64);
    let mut r = R((seed << 32) ^ i.wrapping_mul(0x5851_f42d_4c95_7f2d));
    let (d, k) = (r.n(2), 1 + r.n(3));
    let a = angle(&mut r, d, k);
    let mut e = trig(&mut r, a);
    for _ in 0..r.n(4) {
        let o = { let d = r.n(2); operand(&mut r, d) };
        e = match r.n(4) {
            0 => add(e, o), 1 => mul(e, o), 2 => sq(add(e, o)),
            _ => { let t = angle(&mut r, 0, 1); mul(add(e, o), trig(&mut r, t)) }
        };
    }
    let e2 = rewrite(&e, &mut r);
    let kept = SymRetry::kept_atom();
    let b = SymBudget { max_terms: env("RV_TERMS", 4096), max_degree: env("RV_DEG", 128) as u32 };
    let sh = SymRules::shipped();
    for (name, rules, retry) in [
        ("shipped, no retry", sh, SymRetry::none()),
        ("shipped, kept atoms", sh, kept),
        ("shipped, ring alone", sh, SymRetry { bits: Some(1024), ..SymRetry::none() }),
        ("asin shut, no retry", SymRules { trig_of_asin: false, ..sh }, SymRetry::none()),
        ("asin shut, all", SymRules { trig_of_asin: false, ..sh }, SymRetry { bits: Some(1024), ..kept }),
    ] {
        let t = std::time::Instant::now();
        let ((ok, sizes), _) = with_session_retry(b, rules, retry, || {
            let (x, y) = (build(&e), build(&e2));
            let ok = discharge_in((x - y).node(), Path::Decision);
            let n = SESSION.with(|c| { let mut c = c.borrow_mut(); let s = c.as_mut().unwrap();
                [x, y].map(|v| { let f = early_form(s, v.node()); (f.num.terms().len(), f.den.terms().len()) }) });
            (ok, n)
        });
        println!("{name}: {ok:?} in {} ms, early terms {sizes:?}", t.elapsed().as_millis());
    }
}
/// What the split of a sum costs, by shape: one session a shape, the first attempt alone.
#[test]
#[ignore]
fn rv_parts() {
    type S = Sym<f64>;
    let n = S::from_f64;
    let sh = SymRules::shipped();
    let shapes: Vec<(&str, Box<dyn Fn(S, S, S) -> S>)> = vec![
        ("sin(4 asin(p sin p))", Box::new(move |p, _, _| (n(4.0) * (p * p.sin_cos().0).asin()).sin_cos().0)),
        ("sin(asin(cos(5/4 asin(r/(1+p2))))*3/2)", Box::new(move |p, _, r| (n(1.5) * (n(1.25) * (r / (n(1.0) + p * p)).asin()).sin_cos().1.asin()).sin_cos().0)),
        ("sin(asin(cos(atan2(p,|p|)-5/4 asin(r/(1+p2))))*3/2)", Box::new(move |p, _, r| (n(1.5) * (p.atan2(p.abs()) - n(1.25) * (r / (n(1.0) + p * p)).asin()).sin_cos().1.asin()).sin_cos().0)),
        ("sin(4 asin(p sin p) - 3/2 asin(cos(q-5/4 asin r)))", Box::new(move |p, q, r| (n(4.0) * (p * p.sin_cos().0).asin() - n(1.5) * (q - n(1.25) * r.asin()).sin_cos().1.asin()).sin_cos().0)),
        ("cos(q + 2 asin sqrt((p + r sin q)/(2r)))", Box::new(move |p, q, r| (q + n(2.0) * ((p + r * q.sin_cos().0) / (n(2.0) * r)).sqrt().asin()).sin_cos().1)),
        ("cos(q + 1/2 asin(sin p cos r))", Box::new(move |p, q, r| (q + n(0.5) * (p.sin_cos().0 * r.sin_cos().1).asin()).sin_cos().1)),
        ("sin(q + 1/4 asin(p sin q))", Box::new(move |p, q, _| (q + n(0.25) * (p * q.sin_cos().0).asin()).sin_cos().0)),
        ("sin(asin p + asin q)", Box::new(move |p, q, _| (p.asin() + q.asin()).sin_cos().0)),
        ("sin(3/4 asin p + 3/4 asin q)", Box::new(move |p, q, _| (n(0.75) * p.asin() + n(0.75) * q.asin()).sin_cos().0)),
        ("sin(3/4 asin p + 3/4 asin q + 3/4 asin r)", Box::new(move |p, q, r| (n(0.75) * p.asin() + n(0.75) * q.asin() + n(0.75) * r.asin()).sin_cos().0)),
        ("sin(5/4 asin p + 5/4 asin q + 5/4 asin r + 5/4 asin pq)", Box::new(move |p, q, r| (n(1.25) * p.asin() + n(1.25) * q.asin() + n(1.25) * r.asin() + n(1.25) * (p * q).asin()).sin_cos().0)),
        ("sin(16 asin p + 16 asin q)", Box::new(move |p, q, _| (n(16.0) * p.asin() + n(16.0) * q.asin()).sin_cos().0)),
        ("sin(32 atan2(p, q)da + 32 asin(r/(1+p2)))", Box::new(move |p, q, r| (n(32.0) * p.direction_angle(q) + n(32.0) * (r / (n(1.0) + p * p)).asin()).sin_cos().0)),
    ];
    for (name, f) in shapes {
        for rules in [sh, SymRules { trig_of_asin: false, ..sh }] {
            let t = std::time::Instant::now();
            let ((num, den), c) = with_session_rules(budget(), rules, || {
                let x = f(p("p", 0.3), p("q", 0.4), p("r", 0.55));
                SESSION.with(|c| { let mut c = c.borrow_mut(); let fo = early_form(c.as_mut().unwrap(), x.node()); (fo.num.terms().len(), fo.den.terms().len()) })
            });
            let hwm = std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with("VmHWM")).unwrap().to_string();
            println!("{:>7} ms  {num}/{den} terms  asin {}  {name}  {hwm} {}", t.elapsed().as_millis(), rules.trig_of_asin, c.frozen);
        }
    }
}
