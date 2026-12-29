//! A curved slot whose two round ends face each other across its open side: their bands meet where the size passes half the room between the ends.
#![allow(warnings)]
use super::band_round_turn::{edges_where, prism, tol, volume, Outline, VERBS};
use sweep::blend::{ZHIT, ZZ};
use geom_core::{Point3, Vec3};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{validate_geometric, validate_pseudomanifold, ContactRecords};
pub fn zz_ends() {
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let sq: Outline = vec![(-9., -9., 0.), (9., -9., 0.), (9., 9., 0.), (-9., 9., 0.)];
    let at = |z: f64| sketch_from_axes(Point3::new(0., 0., z), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.), tol());
    for rad in [1.0f64, 1.7, 2.5] { for w in [0.2f64, 0.5] { for deg in [200.0f64, 230., 260., 285., 300., 315.] { for boss in [false, true] {
        let t = deg.to_radians(); let q = |r: f64, t: f64| (r * t.cos(), r * t.sin()); let (p1, p2, p3, p4) = (q(rad + w / 2., 0.), q(rad + w / 2., t), q(rad - w / 2., t), q(rad - w / 2., 0.)); let b = (t / 4.).tan();
        let o: Outline = vec![(p1.0, p1.1, b), (p2.0, p2.1, 1.), (p3.0, p3.1, -b), (p4.0, p4.1, 1.)];
        let ends = 2. * rad * (t / 2.).sin(); let room = (ends - w) / 2.; // the two bands touch at this size
        let inner = rad - w / 2.; if room < 0.03 { continue }
        let slab = |o: &Outline, a: f64, b: f64| at_rest(&prism::<f64>(o, at(a), b - a), tol());
        let made = if boss { topo::boolean::union(&slab(&sq, -4., 0.), &slab(&o, -1., 2.5), tol()) } else { topo::boolean::subtract(&slab(&sq, -4., 0.), &slab(&o, -5., 1.), tol()) };
        let body = at_rest(&made.unwrap().body().unwrap().body, tol()); let es = edges_where(&body, |p| p.z.abs() < 1e-9 && p.x.abs() < 8. && p.y.abs() < 8.);
        for verb in VERBS { for over in [-1e-3, -1e-6, -1e-8, 1e-10, 1e-9, 5e-9, 2e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 3e-3, 1e-2, 3e-2] {
            let size = room + over / 2.; if size >= inner * 0.999 { continue }
            let go = |f: u8| { ZZ.store(f, core::sync::atomic::Ordering::Relaxed); verb.apply::<f64>(&body, &es, size) };
            let (old, new) = (go(8), go(0)); let say = |r: &Result<_, sweep::blend::BlendError>| match r { Ok(_) => "built".to_string(), Err(e) => format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() };
            let mut v = String::new(); if let Ok(o) = &new { v = format!(" valid {} pseudo {}", validate_geometric(&o.body, tol()).is_ok(), validate_pseudomanifold(&o.body, &ContactRecords::default(), tol()).is_ok()); }
            *tally.entry(format!("{verb:?} overlap {over:+.0e}: main {} | here {}{v}", say(&old), say(&new))).or_default() += 1;
            if new.is_ok() && over > 0. { println!("OVER rad {rad} w {w} deg {deg} boss {boss} {verb:?} size {size:?} overlap {over:e}{v}"); }
        } }
    } } } }
    for (k, v) in tally { println!("{v:4} {k}"); }
}
