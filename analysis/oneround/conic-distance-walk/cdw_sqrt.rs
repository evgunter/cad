#![allow(clippy::all)]
use geom_brep::curve_face::conic_oracle::exact::Dd;
fn main() {
    let mut s: u64 = 12345;
    let mut rnd = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
    for _ in 0..400 {
        let x = 10f64.powf(-3.0 + 6.0 * rnd());
        let y = 10f64.powf(-3.0 + 6.0 * rnd());
        let d = Dd::of(x).mul(Dd::of(x)).add(Dd::of(y).mul(Dd::of(y))).sqrt();
        let hi = d.to_f64();
        let lo = d.sub(Dd::of(hi)).to_f64();
        println!("{x:e} {y:e} {hi:e} {lo:e}");
    }
}
