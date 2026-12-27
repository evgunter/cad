//! Reviewer's harness for PR 11816: uncut lofts against closed forms.
//! `review_vol closed`: truth, volume, pad, miss in pads and in ulps, the
//! interval bracket's miss, and the time.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::print_stdout, clippy::disallowed_methods)]
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::{LoftMatch, loft_body};
use geom_core::Bounds;
fn circle(r: f64, c: (f64, f64), start: f64, arcs: usize) -> ProfileLoop<f64> {
    if arcs == 1 {
        let arc = Arc2 { centre: Point2::new(c.0, c.1), radius: r, sweep: TAU };
        return <ProfileLoop<f64> as RawLoop<f64>>::new(vec![(Point2::new(c.0 + r * start.cos(), c.1 + r * start.sin()), Segment::Arc(arc))]);
    }
    let s = TAU / arcs as f64;
    bulge_loop((0..arcs).map(|k| { let t = start + s * k as f64; (Point2::new(c.0 + r * t.cos(), c.1 + r * t.sin()), (s / 4.0).tan()) }).collect())
}
fn main() {
    let tol = Tol::witness();
    let (mut n, mut out, mut worst) = (0, 0, 0.0f64);
    for arcs in 1..=4 {
        for (name, rs, zs, deg) in [
            ("cylinder", vec![1.0, 1.0], vec![0.0, 1.0], 1),
            ("frustum", vec![1.0, 0.4], vec![0.0, 1.0], 1),
            ("frustum down", vec![0.4, 1.0], vec![0.0, 1.0], 1),
            ("two slabs", vec![1.0, 0.5, 0.8], vec![0.0, 1.0, 2.0], 1),
            ("thin wall", vec![1.0, 0.999], vec![0.0, 1e-4], 1),
            ("needle", vec![1e-3, 0.7e-3], vec![0.0, 50.0], 1),
            ("huge", vec![1000.0, 700.0], vec![0.0, 2000.0], 1),
            ("small", vec![1e-3, 0.7e-3], vec![0.0, 2e-3], 1),
        ] {
            for start in [0.0, 0.7] {
                for (at, off) in [("home", 0.0), ("10", 10.0), ("1e3", 1e3), ("1e5", 1e5)] {
                    for lean in [0.0, 0.4] {
                        let l: Vec<Vec<ProfileLoop<f64>>> = rs.iter().map(|&r| vec![circle(r, (0.0, 0.0), start, arcs)]).collect();
                        // `lean` turns the whole stack about the x axis; the volume does not change.
                        let m = Affine3::translation(Vec3::new(off, -0.7 * off, 0.3 * off)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), lean);
                        let ms: Vec<Affine3<f64>> = zs.iter().map(|&z| m * Affine3::translation(Vec3::new(0.0, 0.0, z))).collect();
                        let places = sweep::test_support::rigid_places(&ms, tol);
                        // The section is a circle's to the arc's own rounding.
                        let want: f64 = (0..rs.len() - 1).map(|k| PI / 3.0 * (zs[k + 1] - zs[k]) * (rs[k] * rs[k] + rs[k] * rs[k + 1] + rs[k + 1] * rs[k + 1])).sum();
                        let body = match loft_body::<f64>(&l, &places, &LoftMatch::InOrder, deg, tol) { Ok(b) => b.body, Err(e) => { println!("VOL {arcs} {name} {at} {lean} ERR {:.90}", format!("{e:?}")); continue } };
                        let t = std::time::Instant::now();
                        match topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)) {
                            Ok(p) => {
                                let ms = t.elapsed().as_secs_f64() * 1e3;
                                let (v, pad) = (p.enclosure.volume, p.enclosure.volume_pad);
                                let (lo, hi) = p.enclosure.volume_bracket().ends().unwrap().pair();
                                let miss = (v - want).abs();
                                n += 1;
                                if miss > pad { out += 1; worst = worst.max((miss - pad) / want) }
                                println!("VOL {arcs} {name} {at} {start} {lean} want {want:.17e} got {v:.17e} pad {pad:.1e} relpad {:.1e} miss {:.1e} {} bracketmiss {:.1e} {ms:.1}ms", pad / want, (v - want) / want, if miss > pad { "OUT" } else { "in" }, (lo - want).max(want - hi).max(0.0) / want);
                            }
                            Err(e) => println!("VOL {arcs} {name} {at} {start} {lean} ERR {:.90}", format!("{e:?}")),
                        }
                    }
                }
            }
        }
    }
    println!("ALL {n} outside volume±pad {out}, by at most {worst:.1e} of the volume");
}
