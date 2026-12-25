//! Each rational end against the definition: its point's foot on the wall it
//! ends lies in the opened plane, its depth runs 0..t, and it holds the
//! wall's normal. Nothing here is read from the shell's own code.
use crate::*;
use geom::Surface;
type V = Vec3<f64>;
/// (depth in from the surface, the unit normal out of it) at `p`.
fn foot(w: &Surface<f64>, p: Point3<f64>) -> Option<(f64, V)> {
    let radial = |f: &geom::Frame<f64>| { let d = p - f.origin(); let h = d.dot(f.axis()); let r = d - f.axis() * h; let l = r.dot(r).sqrt(); (h, l, r * (1.0 / l)) };
    match w {
        Surface::Cylinder { frame, radius } => { let (_, l, r) = radial(frame); Some((radius.get() - l, r)) }
        Surface::Cone { frame, half_angle } => {
            let (h, l, r) = radial(frame); let (s, c) = half_angle.get().sin_cos();
            // distance to the generator in the meridian half plane on h's side
            let up = if h < 0.0 { -1.0 } else { 1.0 };
            Some((h.abs() * s - l * c, r * c - frame.axis() * (s * up)))
        }
        _ => None,
    }
}
pub fn check(name: &str, cup: &AtRestBody<f64>, op: &AtRestBody<f64>, t: f64, o: [f64; 3], n: [f64; 3]) {
    let t = t * 1e-3;
    let l = n.iter().map(|x| x * x).sum::<f64>().sqrt();
    let (o, n) = (Point3::new(o[0] * 1e-3, o[1] * 1e-3, o[2] * 1e-3), Vec3::new(n[0] / l, n[1] / l, n[2] / l));
    for (k, _) in cup.faces() {
        let s = cup.face_surface(k).unwrap();
        let Surface::Nurbs(q) = &s else { continue };
        let (a, b) = (q.knots_u_f64_interim().knots(), q.knots_v_f64_interim().knots());
        let mut best = (f64::MAX, 0.0, 0.0, 0.0, String::new());
        for (w, _) in op.faces() {
            let w = op.face_surface(w).unwrap();
            for turn in [1.0, -1.0] { // a hole's wall is thick outward
                let (mut res, mut lo, mut hi, mut nn) = (0f64, f64::MAX, f64::MIN, 0f64);
                for i in 0..=60 { for j in 0..=12 {
                    let u = a[0] + (a[a.len() - 1] - a[0]) * i as f64 / 60.; let v = b[0] + (b[b.len() - 1] - b[0]) * j as f64 / 12.;
                    let p = s.eval(u, v);
                    let Some((d, m)) = foot(&w, p) else { res = f64::MAX; continue };
                    res = res.max(((p + m * d) - o).dot(n).abs()); lo = lo.min(d * turn); hi = hi.max(d * turn);
                    nn = nn.max(s.normal(u, v).dot(m).abs());
                } }
                if res + (lo.abs() + (hi - t).abs()) < best.0 { best = (res + lo.abs() + (hi - t).abs(), lo, hi, nn, format!("{:?} res {res:.1e}", w.kind())); }
            }
        }
        println!("   patch {name} {k:?}: deg {:?} depth {:.1e}..t{:+.1e} normal.wall {:.1e} against {}", q.control_counts(), best.1, best.2 - t, best.3, best.4);
    }
}
