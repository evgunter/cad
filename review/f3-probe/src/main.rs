//! `f3-probe bool|ibool` reads one case a line from stdin; `f3-probe conic
//! SEED N` draws edges; `f3-probe iconic SEED N` the same over boxes;
//! `f3-probe side|charge SEED N` (feature `head`).
mod conic;
#[cfg(feature = "head")]
mod head;
mod lane;

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / 2f64.powi(53)
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    pub fn lg(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
    pub fn dir(&mut self) -> geom_core::Vec3<f64> {
        let z = self.r(-1.0, 1.0);
        let t = self.r(0.0, core::f64::consts::TAU);
        let s = (1.0 - z * z).sqrt();
        geom_core::Vec3::new(s * t.cos(), s * t.sin(), z)
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(1);
    match a[1].as_str() {
        "bool" => lane::run::<f64>(),
        "ibool" => lane::run::<geom_core::Interval>(),
        "conic" => conic::run(num(2), num(3)),
        "iconic" => conic::boxes(num(2), num(3)),
        "dconic" => conic::duals(num(2), num(3)),
        #[cfg(feature = "head")]
        "side" => head::side(num(2), num(3)),
        #[cfg(feature = "head")]
        "charge" => head::charge(num(2), num(3)),
        other => println!("no mode {other}"),
    }
}
