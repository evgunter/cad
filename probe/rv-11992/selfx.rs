// Two walls sharing a moving rim; the second comes back through the first near the rim for members with c+s<0.
// Needs RV_MUT=NOCROSS (the profile's simplicity check off) to get bodies that meet themselves past every door before the question.
use rv11992lab::*;
type V<T> = Vec<(Point2<T>, T)>;
// disc y=yb+lift to rim RIM, torus arc (bulge 2) over it, crossing the disc again at RIM-2l where a=.75l
fn disc_torus<T: Decide>(l: f64, c: T, lift: T) -> V<T> {
    let f = T::from_f64; let z = T::zero(); let q = |n: f64| f(n) / f(25.0);
    let (l, yb, rim) = (f(l), f(0.3125) + lift, f(4.125)); let a = f(0.75) * l + c; let cx = rim - l;
    let (xe, ye) = (cx - q(7.0) * l - q(24.0) * a, yb + a - q(24.0) * l + q(7.0) * a);
    let p = |x: T, y: T| Point2::new(x, y);
    vec![(p(z, yb), z), (p(rim, yb), f(2.0)), (p(xe, ye), z), (p(f(1.0625), ye), z), (p(f(1.0625), f(4.0)), z), (p(z, f(4.0)), z)]
}
// a cylinder of radius cx+r0, and a sphere (cx=0) or torus arc of bulge 1/n that leaves its foot and comes back
fn cyl_arc<T: Decide>(cx: f64, r0: f64, n: f64, c: T) -> V<T> {
    let f = T::from_f64; let z = T::zero(); let u = T::one() / f(n); let m = f(2.0) * u / (T::one() - u * u); let d = T::one() + m * m;
    let (co, si) = ((T::one() - m * m) / d, f(2.0) * m / d); let (r0, cx) = (f(r0), f(cx)); let k = m * r0 + c;
    let (xe, ye) = (cx + r0 * co + k * si, r0 * si - k * co); let top = f(3.0); let p = |x: T, y: T| Point2::new(x, y);
    vec![(p(cx + r0, top), z), (p(cx + r0, z - k), u), (p(xe, ye), z), (p(xe + f(1.0), ye), z), (p(xe + f(1.0), top), z)]
}
fn run<T: Decide + AtRestPolicy + CertifiedBounds + topo::CertifiedPolicy>(v: V<T>, turn: Option<T>) -> String {
    let b = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_revolved_about_y_at(v, Revolution::Full, tol()))) { Ok(Ok(b)) => b, Ok(Err(e)) => return format!("revolve {}", format!("{e:?}").chars().take(200).collect::<String>()), Err(_) => return "PANIC".into() };
    let b = match turn { None => b, Some(t) => topo::transform_rigid(&b, &RigidMotion::rotation(UnitVec3::new(Vec3::new(T::from_f64(1.0), T::from_f64(2.0), T::from_f64(3.0)), topo::InjectiveRead::Corner, Band::linear(tol()).unwrap()).unwrap(), t).unwrap()).unwrap() };
    let g = match topo::geometric(&b, tol()) { Ok(g) => g, Err(e) => return format!("tier3 {}", format!("{e:?}").chars().take(200).collect::<String>()) };
    // the arc's wall and the face across its first rim
    let arc = b.faces().find(|(_, f)| matches!(b.get_surface(f.surface).unwrap(), geom::Surface::Torus { .. } | geom::Surface::Sphere { .. })).unwrap().0;
    let on = held(&b, g.facts()).iter().map(BTreeSet::len).sum::<usize>();
    let mut out = format!("held {on}");
    for (f, _) in b.faces() { if f != arc { let r = embedded(&g, vec![arc, f], Band::linear(tol()).unwrap(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 1200 });
        out += &format!(" | {} {}", match r.verdict { Embedding::Embedded => "EMB".to_string(), ref v => format!("{v:?}").chars().filter(|c| c.is_alphanumeric() || *c == '(').take(34).collect() }, r.receipt.splits); } }
    out
}
fn main() {
    std::panic::set_hook(Box::new(|i| eprintln!("PANICMSG {}", i.to_string().chars().take(400).collect::<String>())));
    let a: Vec<String> = std::env::args().collect(); let turned = a.get(2).is_some();
    let fams: Vec<(String, f64, u8, f64)> = match a[1].as_str() { "disc" => [1.0, 0.0625, 0.0078125].iter().map(|&l| (format!("disc-torus l {l}"), l, 0, 0.0)).collect(),
        "sphere" => [3.0, 16.0, 256.0].iter().map(|&n| (format!("cyl-sphere n {n}"), n, 1, 0.0)).collect(), _ => [3.0, 16.0, 256.0].iter().map(|&n| (format!("cyl-torus n {n}"), n, 1, 1.5)).collect() };
    for (name, p, fam, cx) in fams { let _ = big(move || {
        println!("{name}");
        for c in [1e-2, 1e-4, 1e-6, -1e-6, -1e-4, -1e-2] { let t = if turned { Some(0.7) } else { None }; println!("  f64 c {c:e}: {}", run::<f64>(if fam == 0 { disc_torus(p, c, 0.0) } else { cyl_arc(cx, 1.0, p, c) }, t)); }
        for h in [1e-9, 1e-7, 1e-6] { for c in [3e-2, 1e-2, 0.9 * h, -1e-3, -1e-2] { let k = c / h;
            let r = over(h, |s| { let cc = Boxed::from_f64(c) + s; let t = if turned { Some(Boxed::from_f64(0.7)) } else { None }; run(if fam == 0 { disc_torus(p, cc, s) } else { cyl_arc(cx, 1.0, p, cc) }, t) });
            println!("  box h {h:e} c {k}h: {r}"); } }
    }); }
}
