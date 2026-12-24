//! `probe OLD.wasm NEW.wasm FONT...`: one line for each font.
#[cfg(not(target_family = "wasm"))]
fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let (o, n) = (std::fs::read(&a[0]).unwrap(), std::fs::read(&a[1]).unwrap());
    eprintln!("{} old {}\n{} new {}", std::env::consts::ARCH, probe::hex(&o), std::env::consts::ARCH, probe::hex(&n));
    let mut same = 0;
    for p in &a[2..] {
        let f = std::fs::read(p).unwrap();
        let (x, y) = (probe::interpreted(&o, &f), probe::interpreted(&n, &f));
        same += (x == probe::native(font_old::draw, &f) && y == probe::native(font_new::draw, &f)) as u32;
        println!("{} {} {} {}", probe::hex(&f), probe::hex(&x), probe::hex(&y), p.rsplit('/').next().unwrap());
    }
    eprintln!("{} fonts, interpreted equals native on {same}", a.len() - 2);
}
#[cfg(target_family = "wasm")]
fn main() {}
