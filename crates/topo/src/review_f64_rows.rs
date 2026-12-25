//! REVIEW: the f64 answers and refusals, printed one a line, for a diff against the base.
#![allow(clippy::all)]
use geom_core::{Band, Point3, Tol};
fn near(s: &mut u64, at: f64) -> f64 {
    *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17;
    let e = Band::linear(Tol::witness()).unwrap().zero();
    let k = [0.0, 0.3, -0.3, 0.99, 1.01, -1.01, 5.0, -5.0, 9.99, 10.01, -10.01, 30.0, -30.0, 1e6, -1e6, 3e8, -3e8];
    at + k[(*s % 17) as usize] * e
}
#[test]
fn review_f64_answers() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    let u = (0.0, 1.0);
    let brick = crate::test_support_fixtures::brick::<f64>(u, u, u, tol);
    let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.5, 1.0, tol);
    for i in 0..60_000 {
        let at = |s: &mut u64| { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; [0.0, 0.5, 1.0][(*s % 3) as usize] };
        let q = { let mut c = || { let a = at(&mut s); near(&mut s, a) }; [c(), c(), c()] };
        println!("F64 brick {i} {:?}", crate::point_in_solid(&brick, Point3::new(q[0], q[1], q[2]), band, tol));
        let r = if i % 3 == 0 { q[0] } else { q[0] + 0.5 };
        let a = q[1] * 3.0;
        println!("F64 drum {i} {:?}", crate::point_in_solid(&drum, Point3::new(r * a.cos(), r * a.sin(), q[2]), band, tol));
    }
    let whole = crate::test_support::finished("review", brick.clone(), tol);
    for i in 0..400 {
        let mut c = || { let a = [0.0, 0.5, 1.0][i % 3]; near(&mut s, a) };
        let (x, y, z) = (c(), c(), c());
        let other = crate::test_support_fixtures::brick::<f64>((x, x + 1.0), (y, y + 1.0), (z, z + 1.0), tol);
        let other = crate::test_support::finished("review", other, tol);
        for op in 0..3 {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match match op { 0 => crate::union(&whole, &other, tol), 1 => crate::subtract(&whole, &other, tol), _ => crate::intersect(&whole, &other, tol) } {
                Ok(b) => format!("{b:?}").len().to_string(),
                Err(e) => format!("{e:?}"),
            }));
            println!("F64 bool {i} {op} {}", got.unwrap_or("panic".into()));
        }
    }
}
