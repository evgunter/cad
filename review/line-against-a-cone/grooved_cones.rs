//! Random cones with 1 to 3 grooves (faces of one cone), each turned so that the schedule's first ray passes one of
//! their rims, or a place of a wall, from a point of known side.
use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{BooleanResult, subtract};
fn inside(poly: &[(f64, f64)], p: (f64, f64)) -> (bool, f64) {
    let (mut c, mut d) = (false, f64::MAX);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
        if a.0 == 0.0 && b.0 == 0.0 {
            continue;
        }
        let (e, w) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
        let t = ((e.0 * w.0 + e.1 * w.1) / (e.0 * e.0 + e.1 * e.1)).clamp(0.0, 1.0);
        d = d.min((w.0 - t * e.0).hypot(w.1 - t * e.1));
    }
    (c, d)
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let (bodies, points) = (a[1] as usize, a[2] as usize);
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut s = (a[0] as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut u = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let t = |o: &[(f64, f64)]| {
        finished(
            "t",
            revolved_about_y(
                o.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
                Revolution::Full,
                tol,
            ),
            tol,
        )
    };
    let (mut n, mut wrong, mut refused, mut built, mut wb) = (0, 0, 0, 0, 0);
    for b in 0..bodies {
        let k = f64::exp((0.05f64).ln() + u() * (3.0f64 / 0.05).ln());
        let h = 1.5;
        let from = if u() < 0.5 {
            0.0
        } else {
            h * 0.02 * 20f64.powf(u())
        };
        let whole: Vec<(f64, f64)> = if from == 0.0 {
            vec![(0.0, 0.0), (k * h, h), (0.0, h)]
        } else {
            vec![(0.0, from), (k * from, from), (k * h, h), (0.0, h)]
        };
        let mut cuts: Vec<f64> = (0..1 + (u() * 3.0) as usize)
            .map(|_| from + (h - from) * 0.02 * 45f64.powf(u()))
            .collect();
        cuts.sort_by(f64::total_cmp);
        let mut body = t(&whole);
        let (mut rings, mut rims, mut last) = (Vec::new(), vec![h], from);
        let mut ok = true;
        for i in 0..cuts.len() {
            let y0 = cuts[i];
            let end = cuts.get(i + 1).copied().unwrap_or(h);
            let y1 = y0 + (end - y0) * (0.05 + 0.6 * u());
            if y0 < last + 0.01 || y1 - y0 < 0.005 || end - y1 < 0.01 {
                continue;
            }
            let deep = k * y0 * (0.2 + 0.7 * u());
            let ring = vec![
                (deep, y0),
                (2.0 * k * h + 1.0, y0),
                (2.0 * k * h + 1.0, y1),
                (deep, y1),
            ];
            match subtract(&body, &t(&ring), tol) {
                Ok(BooleanResult::Body(m)) => body = finished("c", m.body, tol),
                _ => {
                    ok = false;
                    break;
                }
            }
            rings.push(ring);
            rims.push(y0);
            rims.push(y1);
            last = y1;
        }
        if !ok || rings.is_empty() {
            continue;
        }
        built += 1;
        let before = wrong;
        for _ in 0..points {
            let th = 6.283_185_307_179_586 * u();
            let y = if u() < 0.8 {
                rims[(u() * rims.len() as f64) as usize]
            } else {
                from + (h - from) * u()
            };
            let j = [0.0, 0.0, 0.3, 3.0, 30.0, 1e4][(u() * 6.0) as usize]
                * tol.eps()
                * (2.0 * u() - 1.0);
            let x = Point3::new((k * y + j) * th.cos(), y, (k * y + j) * th.sin());
            let mut g = || 2.0 * u() - 1.0;
            let w = Vec3::new(g(), g(), g()).normalize();
            let e0 = if w.y.abs() < 0.9 {
                Vec3::unit_y()
            } else {
                Vec3::unit_z()
            };
            let e = w.cross(e0).normalize();
            let f = w.cross(e);
            let rot = Affine3 {
                linear: Mat3::from_cols(w, e, f).transpose(),
                translation: Vec3::new(0.0, 0.0, 0.0),
            };
            let m = geom_core::test_support::rigid(&rot, tol);
            let q = x - w * (h * 10f64.powf(-2.5 + 3.0 * u()));
            let p = (q.x.hypot(q.z), q.y);
            let (mut is, mut clear) = inside(&whole, p);
            for g in &rings {
                let (i, d) = inside(g, p);
                is &= !i;
                clear = clear.min(d);
            }
            if clear < 1e-5 {
                continue;
            }
            n += 1;
            let moved = finished("moved", topo::transform_rigid(&body, &m).unwrap(), tol);
            match topo::point_in_solid(&moved, m.transform_point(q), band, tol) {
                Ok(z) => {
                    if (format!("{z:?}") == "In") != is {
                        wrong += 1;
                        if wrong <= 3 {
                            println!(
                                "WRONG body {b} k {k} from {from} rings {rings:?} rim {y} ray {w:?} q {q:?} clear {clear:.3e}: {z:?}"
                            );
                        }
                    }
                }
                Err(_) => refused += 1,
            }
        }
        wb += usize::from(wrong > before);
    }
    println!(
        "eps {:e} seed {}: {built} bodies, {n} points, {wrong} wrong on {wb} bodies, {refused} refused",
        tol.eps(),
        a[0]
    );
}
