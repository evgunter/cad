//! Arc-held evaluator vs oracle. Mode `gen`: print stored numbers and f64
//! point/derivative/azimuth-of-own-point at each t. Mode `read` <file>:
//! read rounded-exact points (one per line, matching gen order) and print
//! azimuth(p).near(t).
use geom::{Conic, Ellipse, Frame};
use geom_core::{Point3, Size, Vec3};

fn curves() -> Vec<(Ellipse<f64>, Vec<f64>, (f64, f64))> {
    let mut out = vec![];
    let anchors = [Point3::new(0.6, -0.3, 0.2), Point3::new(3.5e3, -1e3, 2e3), Point3::new(-7e5, 4e5, 1e5), Point3::new(1e9, -3e8, 2e8), Point3::new(4e10, 1e10, -2e10)];
    let normals = [Vec3::new(2.0, 2.0, 1.0), Vec3::new(1e-3, -0.4, 1.0)];
    let toward = Vec3::new(1.0, -2.0, 2.0);
    let phases: Vec<f64> = vec![0.0, 0.45, 0.93, 1.5707963267948966, 1.57, 1.85, 3.0, 3.141592653589793, -3.1, -2.6, -1.5707963267948966, -0.3];
    let mut ts: Vec<f64> = vec![];
    for k in -40..=40 { ts.push(k as f64 * 0.025); } // within 1 rad
    for k in 0..64 { ts.push(-3.2 + k as f64 * 0.1); }      // whole turn incl. wrap
    for d in [1e-12, 1e-9, 1e-6, 1e-3] { ts.push(d); ts.push(-d); }
    ts.extend([3.141592653589793, -3.141592653589793, 6.283185307179586, 4.0, -4.5, 1.5707963267948966]);
    for at in anchors { for n in normals {
        let f = Frame::new(at, n, toward);
        for a in [1.0, 1e2, 1e4, 1e6] { for r in [0.37, 1e-3, 2.7] {
            for th in &phases {
                let (s0, c0) = th.sin_cos();
                let e = Ellipse::anchored_at(f, (Size::fixture(a), Size::fixture(a * r)), (c0, s0));
                out.push((e, ts.clone(), (c0, s0)));
            }
        }}
    }}
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cs = curves();
    if args[1] == "gen" {
        for (i, (e, ts, ph)) in cs.iter().enumerate() {
            let (u, _) = e.plane_basis();
            let ax = e.axis();
            let (a, b) = e.semi_axes();
            let anchor = e.point_at(0.0);
            let mf = e.major_frame();
            // phase recovered: the major frame's phase and stored pair via semi_diameters is derived; print what we built from
            println!("C {i} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                anchor.x, anchor.y, anchor.z, u.x, u.y, u.z, ax.x, ax.y, ax.z, a, b, mf.phase, e.speed_lo(), e.speed_hi());
            println!("P {:?} {:?}", ph.0, ph.1);
            let vv = e.plane_basis().1;
            println!("V {:?} {:?} {:?}", vv.x, vv.y, vv.z);
            if std::env::var("JETS").is_ok() {
                let pos = e.position();
                let n = Vec3::new(0.3, -0.2, 0.9);
                for (oi, o) in [Point3::origin(), anchor + Vec3::new(1.0, 2.0, -1.0)].into_iter().enumerate() {
                    let h = pos.height(o, n);
                    let q = pos.squared_distance(o, None);
                    for t in [-3.0, -1.2, -0.45, -1e-3, 0.0, 2e-7, 0.3, 0.9, 1.6, 2.8, 3.1707963267948966, 0.029203673205103346, -3.1707963267948966, -0.029203673205103346] {
                        let hj = h.jet_at(t); let qj = q.jet_at(t);
                        println!("J {oi} {t:?} {:?} {:?}", hj.map(|r| (r.value, r.error)), qj.map(|r| (r.value, r.error)));
                    }
                    let (lo, hi) = h.range_over((-0.5, 0.8));
                    let (qlo, qhi) = q.range_over((-0.5, 0.8));
                    println!("R {oi} {lo:?} {hi:?} {qlo:?} {qhi:?}");
                }
            }
            for t in ts {
                let p = e.point_at(*t);
                let d = e.derivative_at(*t);
                let dd = e.second_derivative_at(*t);
                let rp = e.running_point(*t);
                let az = e.azimuth(p).near(*t);
                println!("T {t:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {az:?}",
                    p.x, p.y, p.z, d.x, d.y, d.z, dd.x, dd.y, dd.z, rp[0].error, rp[1].error, rp[2].error);
            }
        }
    } else {
        let text = std::fs::read_to_string(&args[2]).unwrap();
        let mut lines = text.lines();
        for (e, ts, _) in &cs {
            for t in ts {
                let v: Vec<f64> = lines.next().unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
                let az = e.azimuth(Point3::new(v[0], v[1], v[2])).near(*t);
                println!("{az:?}");
            }
        }
    }
}
