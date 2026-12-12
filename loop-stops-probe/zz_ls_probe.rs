//! loop-stops lane probe: NOT committed.
#![allow(clippy::all, clippy::pedantic, unused)]
use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};
use std::time::Instant;

fn bump(t: (f64, f64, f64)) -> NurbsSurface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let mut control = Vec::with_capacity(25);
    for i in 0..5 {
        for j in 0..5 {
            let (s, r) = (i as f64 / 4.0, j as f64 / 4.0);
            let up = (s - 0.5).abs() < 0.3 && (r - 0.5).abs() < 0.3;
            control.push(Point3::new(s + t.0, r + t.1, if up { 0.6 } else { 0.0 } + t.2));
        }
    }
    NurbsSurface::new(k.clone(), k, control, vec![1.0; 25]).unwrap()
}

fn short<E: core::fmt::Debug>(e: &E) -> String {
    let s = format!("{e:?}");
    s.chars().take(160).collect()
}

#[test]
fn zz_ls_far_rows() {
    let dirs: [(&str, (f64, f64, f64)); 2] = [("x", (1.0, 0.0, 0.0)), ("diag", (-0.6, 0.48, 0.64))];
    for (dn, d) in dirs {
        for off in [300.0, 520.0] {
            for eps in [1e-12] {
                let t = (d.0 * off, d.1 * off, d.2 * off);
                let b = Band::new(eps, 10.0 * eps).unwrap();
                let plane = Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(0.5 + t.0, 0.5 + t.1, 0.15 + t.2),
                        Vec3::new(0.0, 0.0, 1.0),
                        Vec3::new(1.0, 0.0, 0.0),
                    ),
                };
                let domain = crate::ssi::SsiDomain {
                    center: Point3::new(0.5 + t.0, 0.5 + t.1, 0.2 + t.2),
                    half_extent: 2.0,
                    extent: 1.0,
                    floor_scale: 1.0,
                };
                let at = Instant::now();
                let r = crate::ssi::plane_nurbs_ssi(&plane, &bump(t), domain, b);
                let secs = at.elapsed().as_secs_f64();
                let what = match &r {
                    Ok(o) => format!("Ok {} branches", o.branches.len()),
                    Err(e) => format!("Err {}", short(e)),
                };
                eprintln!("PROBE\tfar\t{dn}\t{off}\t{eps:e}\t{secs:.2}\t{what}");
            }
        }
    }
}

fn span(p: usize) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

fn strip(o: (f64, f64, f64)) -> NurbsSurface<f64> {
    let (x, y, z) = ([-2.0, 0.0, 2.0], [0.5, -0.5], [0.5, 0.1, 0.5]);
    let control = (0..=1usize)
        .flat_map(|i| (0..=2usize).map(move |j| (i, j)))
        .map(|(i, j)| Point3::new(x[j] + o.0, y[i] + o.1, z[j] + o.2))
        .collect();
    NurbsSurface::new(span(1), span(2), control, vec![1.0; 6]).unwrap()
}

#[test]
fn zz_ls_foot_row() {
    let b = Band::linear(geom_core::Tol::witness()).unwrap();
    for k in [10.0, 100.0, 300.0, 1000.0, 2000.0, 4000.0] {
        let o = (k, -k, 0.5 * k);
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(o.0, o.1, o.2), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let domain = crate::ssi::SsiDomain {
            center: Point3::new(o.0, o.1, o.2 + 0.3),
            half_extent: 3.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let at = Instant::now();
        let r = crate::ImplicitSection::of(&sphere, &strip(o), domain, b).and_then(|s| s.all());
        let secs = at.elapsed().as_secs_f64();
        let what = match &r {
            Ok(o) => format!("Ok {} branches", o.branches.len()),
            Err(e) => format!("Err {}", short(e)),
        };
        eprintln!("PROBE\tfoot\t{k}\t{:e}\t{secs:.2}\t{what}", b.zero());
    }
}

#[test]
fn zz_ls_sibling() {
    for s in [100.0, 1000.0, 2000.0] {
        let w = super::wall(s);
        let at = Instant::now();
        let r = super::listed_at(&w, &super::ball(s, (0.0, 1.1, 0.0), 0.4));
        let secs = at.elapsed().as_secs_f64();
        let what = match &r {
            Ok(p) => format!("Ok read whole"),
            Err(e) => format!("Err {}", short(e)),
        };
        eprintln!("PROBE\tsibling\t{s}\t{:e}\t{secs:.2}\t{what}", super::band().zero());
    }
}

#[test]
fn zz_ls_frontier() {
    let b = Band::new(1e-6, 1e-5).unwrap();
    for t in [1000.0, 2000.0, 4000.0] {
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.5 + t, 0.5, 0.15), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        };
        let domain = crate::ssi::SsiDomain { center: Point3::new(0.5 + t, 0.5, 0.2), half_extent: 2.0, extent: 1.0, floor_scale: 1.0 };
        let at = Instant::now();
        let r = crate::ssi::plane_nurbs_ssi(&plane, &bump((t, 0.0, 0.0)), domain, b);
        let secs = at.elapsed().as_secs_f64();
        let what = match &r { Ok(o) => format!("Ok {} branches", o.branches.len()), Err(e) => format!("Err {}", short(e)) };
        eprintln!("PROBE\tfrontier\t{t}\t1e-6\t{secs:.2}\t{what}");
    }
}
