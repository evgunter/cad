// shells whose cavity inverts or meets itself at some members of the box
use rv11992lab::*;
fn holed_rod<T: Decide + AtRestPolicy>(gap: f64) -> Body<T> { // rod r=.5, hole r=.1 centred so the web is `gap`
    let c = 0.5 - gap - 0.1; let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y)); let one = T::one();
    let lp = |v: Vec<(Point2<T>, T)>| profile::test_support::bulge_loop(v);
    sweep::test_support::extruded(profile::SketchPlane::xy(), vec![lp(vec![(p(-0.5, 0.0), one), (p(0.5, 0.0), one)]), lp(vec![(p(c - 0.1, 0.0), T::zero() - one), (p(c + 0.1, 0.0), T::zero() - one)])], T::from_f64(0.9), tol())
}
fn body<T: Decide + AtRestPolicy>(k: &str) -> Body<T> { match k { "dome" => round(Round::Dome, T::zero()), "rod" => round(Round::Rod, T::zero()), "holed" => holed_rod(0.125), _ => panic!() } }
fn shell<T: Decide + CertifiedBounds + topo::CertifiedPolicy>(k: &str, t: T) -> Result<String, String> {
    let b = finished("b", body::<T>(k), tol());
    match topo::shell(&b, t, tol(), WorkAllowance::ONE) { Ok(s) => Ok(format!("faces {}", s.body.faces().count())), Err(e) => Err(format!("{e:?}").chars().take(170).collect()) }
}
fn main() {
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    let a: Vec<String> = std::env::args().collect(); let k = a[1].clone();
    let crit = match k.as_str() { "dome" => (14f64.sqrt() - 3.0) / 64.0, "rod" => 0.45, "holed" => 0.0625, _ => panic!() };
    let widths: Vec<f64> = a[2].split(',').map(|x| x.parse().unwrap()).collect();
    for w in widths { for f in [-3.0, -1.05, -0.95, -0.5, 0.0, 0.95, 1.05, 3.0] {
        let c = crit + f * w; let k2 = k.clone(); let t0 = std::time::Instant::now();
        let members: Vec<&str> = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|m| { let k2 = k.clone(); match big(move || shell::<f64>(&k2, c + m * w)) { Ok(Ok(_)) => "ok", Ok(Err(_)) => "no", Err(_) => "PANIC" } }).to_vec();
        let r = big(move || over(w, move |s| shell(&k2, Boxed::from_f64(c) + s)));
        let bad = matches!(&r, Ok(Ok(_))) && (members.contains(&"no") || c + w >= crit);
        println!("{}{k} w {w:e} f {f}: members {members:?} boxed {r:?} {:.0}s", if bad { "*** FALSE " } else { "" }, t0.elapsed().as_secs_f64());
    } }
}
