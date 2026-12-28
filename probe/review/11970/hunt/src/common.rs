use geom_core::{Point3, Tol, Vec3};
use topo::{AtRestBody, splitting::{SplitPart, SplitResult, SplitError}};
use std::panic::{catch_unwind, AssertUnwindSafe};
pub type V = Vec3<f64>;
pub fn tol() -> Tol { Tol::witness() }
pub struct Rng(pub u64);
impl Rng {
    pub fn new(s: u64) -> Self { let mut r = Rng(s.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03); for _ in 0..4 { r.u(); } r }
    pub fn u(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    pub fn f(&mut self) -> f64 { (self.u() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    pub fn n(&mut self, k: usize) -> usize { (self.f() * k as f64) as usize }
    pub fn pick<T: Copy>(&mut self, v: &[T]) -> T { v[self.n(v.len())] }
}
pub fn short(s: String) -> String {
    let mut o = String::new(); let mut depth = 0;
    for c in s.chars() { if c == '{' { depth += 1; break } if c.is_alphanumeric() || c == '(' { o.push(c) } if o.len() > 70 { break } }
    let _ = depth; o
}
pub fn vol(p: &SplitPart<f64>) -> f64 { match p { SplitPart::Empty => 0.0, SplitPart::Body(b) => volume(b) } }
pub fn volume(b: &AtRestBody<f64>) -> f64 {
    match catch_unwind(AssertUnwindSafe(|| topo::mass_properties_structural(b, tol()).map(|m| m.volume))) { Ok(Ok(v)) => v, _ => f64::NAN }
}
pub fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}
pub enum Out { Ok(SplitResult<f64>), Err(String), Panic(String) }
pub fn split(b: &AtRestBody<f64>, o: Point3<f64>, n: V) -> Out {
    let plane = topo::test_support::split_plane(o, n.normalize(), tol());
    match catch_unwind(AssertUnwindSafe(|| topo::split(b, &plane, tol()))) {
        Ok(Ok(r)) => Out::Ok(r),
        Ok(Err(e)) => { let _: &SplitError = &e; Out::Err(short(format!("{e:?}"))) }
        Err(p) => Out::Panic(panic_text(p).chars().take(200).collect()),
    }
}
pub fn valid(r: &SplitResult<f64>) -> String {
    let mut s = String::new();
    for (k, p) in [("a", &r.above), ("b", &r.below)] {
        if let SplitPart::Body(b) = p {
            match catch_unwind(AssertUnwindSafe(|| topo::validate_pseudomanifold(b, &topo::ContactRecords::default(), tol()))) {
                Ok(Ok(())) => {}
                Ok(Err(e)) => { s += k; s += &short(format!("{:?}", e[0])); }
                Err(p) => { s += k; s += "PANIC"; s += &panic_text(p).chars().take(60).collect::<String>(); }
            }
        }
    }
    if s.is_empty() { "valid".into() } else { s }
}
