use geom::{NurbsSurface, Surface};
use geom_brep::ssi::{self, SsiDomain};
use geom_core::{Band, Point3, Vec3, spline::KnotVector};
// arms <eps> <x0> <x1> <turn> <c0,c1,..>: the wall y = z - f(x), x in [x0, x1], 0<=z<=1,
// f the sum of c_k (x-1/2)^k, cut by y = 0; the locus is z = f(x).
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<f64>().unwrap();
    let (eps, x0, x1, turn) = (n(0), n(1), n(2), n(3));
    let c: Vec<f64> = a[4].split(',').map(|s| s.parse().unwrap()).collect();
    let p = c.len() - 1;
    let f = |x: f64| c.iter().rev().fold(0.0, |s, k| s * (x - 0.5) + k);
    // Power form in s, x = x0 + (x1-x0) s, then Bernstein.
    let (m, w) = (x0 - 0.5, x1 - x0);
    let bin = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
    let q: Vec<f64> = (0..=p).map(|j| (j..=p).map(|k| c[k] * bin(k, j) * m.powi((k - j) as i32)).sum::<f64>() * w.powi(j as i32)).collect();
    let b: Vec<f64> = (0..=p).map(|i| (0..=i).map(|j| bin(i, j) / bin(p, j) * q[j]).sum()).collect();
    let axis = Vec3::new(0.3, 0.5, 0.8) * (1.0 / 0.98f64.sqrt());
    let rot = |v: Vec3<f64>| { let (s, k) = turn.sin_cos(); v * k + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - k)) };
    let place = |x: f64, y: f64, z: f64| if turn == 0.0 { Point3::new(x, y, z) } else { Point3::new(1.7, -2.3, 0.9) + rot(Vec3::new(x, y, z)) };
    let ku = KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut net = vec![];
    for i in 0..=p { for j in 0..2 { net.push(place(x0 + w * i as f64 / p as f64, j as f64 - b[i], j as f64)); } }
    let wall = NurbsSurface::new(ku, kv, net, vec![1.0; 2 * (p + 1)]).unwrap();
    let (ny, nx) = if turn == 0.0 { (Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)) } else { (rot(Vec3::new(0.0, 1.0, 0.0)), rot(Vec3::new(1.0, 0.0, 0.0))) };
    let plane = Surface::Plane { frame: geom::Frame::new(place(0.5, 0.0, 0.5), ny, nx) };
    let dom = SsiDomain { center: place(0.5, 0.0, 0.5), half_extent: 3.0, extent: 1.0, floor_scale: 1.0 };
    let band = Band::new(eps, 10.0 * eps).unwrap();
    match ssi::plane_nurbs_ssi(&plane, &wall, dom, band) {
        Err(e) => println!("  REFUSED {}", e.to_string().chars().take(260).collect::<String>()),
        Ok(out) => {
            println!("  {} branches, boundary {}", out.branches.len(), format!("{:?}", out.boundary).chars().take(200).collect::<String>());
            for br in &out.branches {
                let pc = br.pcurve_b.as_ref().unwrap();
                let (t0, t1) = br.params();
                let (s, e) = (pc.eval(t0), pc.eval(t1));
                let g = |q: geom_core::Point2<f64>| { let x = x0 + w * q.x; format!("x-1/2 {:+.3e} z {:.3e} f {:+.2e}", x - 0.5, q.y, f(x)) };
                let low = (0..=4000).map(|k| f(x0 + w * pc.eval(t0 + (t1 - t0) * k as f64 / 4000.0).x)).fold(1.0, f64::min);
                println!("    {} -> {} | least f on it {low:+.2e}", g(s), g(e));
            }
        }
    }
}
