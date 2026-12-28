//! `pieces <family> <seed>..`: each prism's base and its other edge, a line each.
fn main() {
    let v: Vec<String> = std::env::args().collect();
    for s in &v[2..] {
        let Some((a, b)) = hunt::cases::case(&v[1], s.parse().unwrap()) else { continue };
        for (n, x) in [("a", &a), ("b", &b)] { for p in &x.0 {
            let base: Vec<_> = p.profile.iter().map(|&(x, y)| p.at(x, y, 0.)).collect();
            let far = p.at(p.profile[0].0, p.profile[0].1, 1.);
            let flat: Vec<String> = base.iter().chain([&far]).flatten().map(|x| format!("{x}")).collect();
            println!("{} {s} {n} {}", v[1], flat.join(" "));
        } }
    }
}
