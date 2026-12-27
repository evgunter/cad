//! Curved faces that touch themselves (`bin/curved.rs`'s families).
use crate::{Rng, tol};
use geom_core::Point2;
use sweep::{Revolution, test_support as st};
use topo::{AtRestBody, BooleanResult};
pub type B = AtRestBody<f64>;
fn d(a: f64) -> (f64, f64) { let a = a.to_radians(); (a.cos(), a.sin()) }
/// A corner at the origin from tangent angle `lo` to `hi` (degrees), its two
/// edges turning by `t` degrees each (0 a line), out to `r`.
fn sector((lo, hi): (f64, f64), (t0, t1): (f64, f64), r: f64) -> Vec<(Point2<f64>, f64)> {
    let (c0, c1) = (lo + t0 / 2., hi - t1 / 2.);
    let b = |t: f64| (t.to_radians() / 4.).tan();
    let p = |a: f64, r: f64| { let (x, y) = d(a); Point2::new(r * x, r * y) };
    let mut v = vec![(Point2::new(0., 0.), b(t0)), (p(c0, r), 0.)];
    let n = ((c1 - c0) / 80.).floor() as usize;
    for k in 1..=n { v.push((p(c0 + (c1 - c0) * k as f64 / (n + 1) as f64, r * 1.1), 0.)); }
    v.push((p(c1, r), b(t1)));
    v
}
fn put(v: Vec<(Point2<f64>, f64)>, z: (f64, f64)) -> B { st::at_rest(&st::prism_at(v, z.0, z.1 - z.0, tol()), tol()) }
pub fn vol(b: &B) -> f64 { topo::mass_properties_structural(b, tol()).unwrap().volume }
#[track_caller]
pub fn bod(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Option<Option<B>> {
    match r { Ok(BooleanResult::Body(r)) => Some(Some(r.body)), Ok(BooleanResult::Empty) => Some(None), Err(e) => { if std::env::var("WHY").is_ok() { eprintln!("{} {}", std::panic::Location::caller().line(), format!("{e:?}").chars().take(300).collect::<String>()); } None } }
}
/// `a`, `b`, and the parts of `a` that its volume and overlaps are summed by.
pub fn case(fam: &str, seed: u64) -> Option<(B, B, Vec<B>, String)> {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xABCD);
    let turn = |r: &mut Rng| [0., 0., 30., 60., -30., -60.][r.below(6) as usize];
    let mut r2 = Rng(seed ^ 0x77);
    let mut draw = |step: f64, rad: f64| {
        let lo = step * r2.int(0, (360. / step) as i64 - 1);
        let w = step * r2.int(1, (270. / step) as i64);
        let t = (turn(&mut r2), turn(&mut r2));
        (sector((lo, lo + w), t, rad), format!("({lo},{},{t:?})", lo + w))
    };
    match fam {
        "layer" => {
            let ((l, sl), (u, su), (s, ss)) = (draw(45., 1.), draw(45., 0.8), draw(45., 0.6));
            let z = [(0.4, 1.6), (1., 1.6), (0.4, 1.)][r.below(3) as usize];
            let (l, u) = (put(l, (0., 1.)), put(u, (1., 2.)));
            let a = bod(topo::union(&l, &u, tol()))??;
            Some((a, put(s, z), vec![l, u], format!("{sl} {su} {ss} {z:?}")))
        }
        "wall" => {
            // The wall's section, from (r0, -1) to (r1, 1), through (1, 0).
            let (kind, bulge) = [("cyl", 0.), ("cone", 0.), ("sphere", 0.), ("torus", 0.3)][r.below(4) as usize];
            let (q0, q1, bulge) = match kind {
                "cone" => ((1.3, -1.), (0.7, 1.), 0.),
                "sphere" => { let h = 0.6f64; ((0.8, -h), (0.8, h), (h.asin() / 2.).tan()) }
                "torus" => ((0.8, -0.6), (0.8, 0.6), bulge),
                _ => ((1., -1.), (1., 1.), 0.),
            };
            let p = |(x, y): (f64, f64)| Point2::new(x, y);
            let full = st::revolved_about_y(vec![(p((0.3, q0.1)), 0.), (p(q0), bulge), (p(q1), 0.), (p((0.3, q1.1)), 0.)], Revolution::Full, tol());
            let full = st::at_rest(&full, tol());
            let rect = |x: (f64, f64), y: (f64, f64), w: f64| {
                let v = vec![(p((x.0, y.0)), 0.), (p((x.1, y.0)), 0.), (p((x.1, y.1)), 0.), (p((x.0, y.1)), 0.)];
                st::at_rest(&st::revolved_about_y(v, Revolution::Partial(w), tol()), tol())
            };
            let core = bod(topo::subtract(&full, &rect((0.5, 1.6), (0., 0.4), 0.6), tol()))??;
            let ring = rect((0.5, 1.5), (-0.4, 0.), -0.6);
            let pad = bod(topo::subtract(&ring, &full, tol()))??;
            let a = bod(topo::union(&core, &pad, tol()))??;
            let y = [(0., 0.3), (-0.3, 0.), (-0.2, 0.2)][r.below(3) as usize];
            let x = [(0.8, 1.2), (0.6, 1.3)][r.below(2) as usize];
            let w = [0.3, -0.3][r.below(2) as usize];
            let mut b = rect(x, y, w);
            let cut = r.below(3);
            if cut == 1 { b = bod(topo::subtract(&b, &full, tol()))??; }
            if cut == 2 { b = bod(topo::intersect(&b, &full, tol()))??; }
            Some((a, b, vec![core, pad], format!("{kind} {x:?} {y:?} {w} cut {cut}")))
        }
        // On a slab, a piece whose edge runs through the point, a line or an
        // arc, and one or two whose corners stand on that edge. The slab's top
        // passes the point once for each. In `horn` a corner's edge leaves
        // along the first piece's, bent otherwise.
        "through" | "horn" | "thrice" | "horns" | "along" => {
            let half = 0.9f64;
            let bend = [0., 0.3, -0.3][r.below(3) as usize];
            let theta = 2. * f64::asin(half * bend);
            let drop = if bend == 0. { 0. } else { (1. - (1. - (half * bend).powi(2)).sqrt()) / bend };
            let at = |x: f64, y: f64| Point2::new(x, y);
            // Material above y = 0 near the point, its edge bent up or down.
            let u1 = vec![(at(-half, -drop), -(theta / 4.).tan()), (at(half, -drop), 0.), (at(half, 1.2), 0.), (at(-half, 1.2), 0.)];
            let turn = |r: &mut Rng| [0., 30., 60., -30., -60.][r.below(5) as usize];
            let spans: Vec<(f64, f64)> = match fam {
                "horn" => vec![[(180., 270.), (270., 360.), (225., 360.), (180., 315.)][r.below(4) as usize]],
                "horns" => vec![(180., [225., 247.5][r.below(2) as usize]), ([292.5, 315.][r.below(2) as usize], 360.)],
                "along" => vec![[(180., 270.), (270., 360.), (225., 360.), (180., 315.), (225., 315.)][r.below(5) as usize]],
                "through" => vec![[(225., 270.), (270., 315.), (225., 315.)][r.below(3) as usize]],
                _ => vec![(202.5, 247.5), (292.5, 337.5)],
            };
            let mut what = format!("bend {bend}");
            let mut up = put(u1, (1., 2.));
            let mut parts = vec![up.clone()];
            for span in spans {
                let t = (turn(&mut r), turn(&mut r));
                what += &format!(" u ({},{},{t:?})", span.0, span.1);
                let u = put(sector(span, t, 0.5), (1., 2.));
                parts.push(u.clone());
                up = bod(topo::union(&up, &u, tol()))??;
            }
            let slab = put(vec![(at(-0.6, -0.15), 0.), (at(0.6, -0.15), 0.), (at(0.6, 0.6), 0.), (at(-0.6, 0.6), 0.)], (0., 1.));
            parts.push(slab.clone());
            let a = bod(topo::union(&up, &slab, tol()))??;
            let (mut bl, mut bw) = (45. * r.int(0, 7), 45. * r.int(1, 5));
            let fine = |r: &mut Rng| [0., 10., 20., -10., -20., 45., -45.][r.below(7) as usize];
            let bt = if fam == "along" { (fine(&mut r), fine(&mut r)) } else { (turn(&mut r), turn(&mut r)) };
            // One edge of `b` leaves along the first piece's own.
            if fam == "along" {
                let on = 180. * r.int(0, 1);
                bw = 45. * r.int(1, 4);
                bl = if r.below(2) == 0 { on } else { (on - bw).rem_euclid(360.) };
            }
            let b = sector((bl, bl + bw), bt, 0.45);
            let z = [(0.4, 1.6), (1., 1.6), (0.4, 1.)][r.below(3) as usize];
            Some((a, put(b, z), parts, format!("{what} b ({bl},{},{bt:?}) {z:?}", bl + bw)))
        }
        // A round wall with a pocket whose floor runs through the point, and a
        // pad outside whose corner stands under it.
        "wall2" => {
            let (kind, q0, q1, bulge) = match r.below(4) {
                0 | 1 => ("cyl", (1., -0.15), (1., 1.), 0.),
                2 => ("cone", (1.045, -0.15), (0.7, 1.), 0.),
                _ => { let (l, h) = (0.15f64, 0.6f64); ("sphere", ((1. - l * l).sqrt(), -l), (0.8, h), ((h.asin() + l.asin()) / 4.).tan()) }
            };
            let p = |(x, y): (f64, f64)| Point2::new(x, y);
            let full = st::revolved_about_y(vec![(p((0.3, q0.1)), 0.), (p(q0), bulge), (p(q1), 0.), (p((0.3, q1.1)), 0.)], Revolution::Full, tol());
            let full = st::at_rest(&full, tol());
            let k = |v: &[(f64, f64)], x: (f64, f64)| crate::Piece::along_x(&v.iter().map(|q| (4. * q.0, 4. * q.1)).collect::<Vec<_>>(), (4. * x.0, 4. * x.1)).body();
            let core = full.clone();
            let s = [0.1, 0.2][r.below(2) as usize];
            let pad = bod(topo::subtract(&k(&[(0., 0.), (-0.25, s), (-0.25, -s)], (0.7, 1.4)), &full, tol()))??;
            let over = bod(topo::subtract(&k(&[(0., -0.3), (0.3, -0.3), (0.3, 0.3), (0., 0.3)], (0.7, 1.4)), &full, tol()))??;
            let a = match r.below(3) {
                0 => bod(topo::union(&bod(topo::union(&core, &pad, tol()))??, &over, tol()))??,
                1 => bod(topo::union(&bod(topo::union(&core, &over, tol()))??, &pad, tol()))??,
                _ => bod(topo::union(&bod(topo::union(&over, &pad, tol()))??, &core, tol()))??,
            };
            let shapes: [&[(f64, f64)]; 8] = [
                &[(0., 0.), (0.2, 0.), (0.2, 0.2), (0., 0.2)], &[(-0.2, 0.), (0., 0.), (0., 0.2), (-0.2, 0.2)],
                &[(-0.2, -0.2), (0., -0.2), (0., 0.), (-0.2, 0.)], &[(-0.2, 0.), (0.2, 0.), (0.2, 0.2), (-0.2, 0.2)],
                &[(0., 0.), (-0.15, 0.2), (-0.2, 0.1)], &[(0., 0.), (-0.2, 0.), (-0.2, -0.15)],
                &[(0., 0.), (0.2, 0.1), (-0.1, 0.2)], &[(-0.2, -0.3), (0.2, -0.3), (0.2, 0.), (-0.2, 0.)],
            ];
            let n = r.below(8) as usize;
            let x = [(0.8, 1.2), (0.7, 1.3)][r.below(2) as usize];
            let mut b = k(shapes[n], x);
            let cut = r.below(3);
            if cut == 1 { b = bod(topo::subtract(&b, &full, tol()))??; }
            if cut == 2 { b = bod(topo::intersect(&b, &full, tol()))??; }
            Some((a, b, vec![core, pad, over], format!("{kind} pad {s} b {n} {x:?} cut {cut}")))
        }
        _ => None,
    }
}
