//! Level chords of slightly tapered cones through the line × cone door: the
//! bits of each pose and the door's answer, judged in exact arithmetic by
//! `probe/rv-12440/door.py`.
//!
//! `rv12440_door <seed> <chords a cell> <frame>`, a cell a half decade of
//! slope from 1e-6, sunk or clear.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]

use geom_brep::curve_face::line_quadric::{ConeRoots, line_cone_roots};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use test_utils::fuzz::Rng;

trait Root {
    fn at(self) -> f64;
}
impl Root for f64 {
    fn at(self) -> f64 {
        self
    }
}
impl Root for (f64, f64) {
    fn at(self) -> f64 {
        self.0
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    let arg: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = arg[0].parse().unwrap();
    let count: usize = arg[1].parse().unwrap();
    let frame = arg[2].as_str();
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let mut rng = Rng::from_seed(seed);
    for half in 0..8usize {
        for sunk in [true, false] {
            for _ in 0..count {
                let from = 1e-6 * 10f64.powf(half as f64 / 2.0);
                let slope = rng.log_uniform(from, from * 10f64.sqrt());
                let radius = rng.range(0.5, 5.0);
                let deep = rng.log_uniform(11.0, 1e4);
                let axis = match frame {
                    "x" => Vec3::unit_x(),
                    "y" => Vec3::unit_y(),
                    "z" => Vec3::unit_z(),
                    _ => Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize(),
                };
                let (u, v) = axis.orthonormal_basis();
                let (s, c) = rng.range(0.0, core::f64::consts::TAU).sin_cos();
                let (out, side) = (u * c + v * s, v * c - u * s);
                let foot = Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                let apex = foot - axis * (radius / slope);
                let signed = if sunk { deep } else { -deep };
                let middle = foot + out * (radius - signed * eps);
                // The chord's middle is on the run; the run's ends at random about it.
                let half_chord = (2.0 * radius * deep * eps).sqrt();
                let reach = |rng: &mut Rng| if rng.unit() < 0.5 { rng.log_uniform(1e-3, 1.0) } else { half_chord * rng.range(0.0, 3.0) };
                let (back, fore) = (reach(&mut rng), reach(&mut rng));
                let line = geom::Line { origin: middle - side * back, dir: UnitVec3::along(side) };
                let run = (0.0, back + fore);
                let cone = geom::Line { origin: apex, dir: UnitVec3::along(axis) };
                let held = geom::ConeSlope::fixture(slope);
                let read = catch_unwind(AssertUnwindSafe(|| line_cone_roots(line, (cone, held), run, band)));
                let said = match read {
                    Err(_) => "panic".to_string(),
                    Ok(Err(e)) => format!("escalates {}", format!("{e:?}").chars().filter(|c| !c.is_whitespace()).take(90).collect::<String>()),
                    Ok(Ok(Err(why))) => format!("unsettled {}", format!("{why:?}").chars().filter(|c| !c.is_whitespace()).take(90).collect::<String>()),
                    Ok(Ok(Ok(ConeRoots::Two([a, b])))) => format!("two {:016x} {:016x}", a.at().to_bits(), b.at().to_bits()),
                    Ok(Ok(Ok(ConeRoots::One(a)))) => format!("one {:016x}", a.at().to_bits()),
                    Ok(Ok(Ok(ConeRoots::Apex(_)))) => "apex".to_string(),
                    Ok(Ok(Ok(ConeRoots::Miss))) => "miss".to_string(),
                };
                let (q, d, a) = (line.origin, line.dir.get(), cone.dir.get());
                let bits: Vec<String> = [q.x, q.y, q.z, d.x, d.y, d.z, apex.x, apex.y, apex.z, a.x, a.y, a.z, slope, run.1]
                    .iter()
                    .map(|x| format!("{:016x}", x.to_bits()))
                    .collect();
                println!("{half} {} {signed:.3} {eps:e} {radius:.4} | {} | {said}", u8::from(sunk), bits.join(" "));
            }
        }
    }
}
