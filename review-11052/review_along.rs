//! Reviewer's harness: reads cases on stdin, answers the trimmed lane's
//! flux bracket for each, through the public door.
//!
//! A case is one line: `id first last budget pu pv nku ku.. nkv kv.. width
//! (x y z w).. nloops (nchords (au av bu bv)..)..`, floats as hex bits.
#![allow(clippy::unwrap_used, clippy::cast_precision_loss, clippy::print_stdout)]
use geom_brep::props::quad::{PatchNet, RoundWindow, TrimChord, trimmed_patch_face_rounds};
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::{Band, Tol, test_support::RawEnds as _};
use std::io::BufRead as _;
use std::time::Instant;

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let id = it.next().unwrap().to_owned();
        let mut n = || it.next().unwrap().parse::<usize>().unwrap();
        let (first, last, budget, pu, pv) = (n(), n(), n(), n(), n());
        let mut floats = |k: usize| -> Vec<f64> {
            (0..k)
                .map(|_| f64::from_bits(u64::from_str_radix(it.next().unwrap(), 16).unwrap()))
                .collect()
        };
        let nku = floats(1)[0] as usize;
        let ku = KnotVector::clamped(floats(nku), pu).unwrap();
        let nkv = floats(1)[0] as usize;
        let kv = KnotVector::clamped(floats(nkv), pv).unwrap();
        let width = floats(1)[0];
        let (mut control, mut ws) = (Vec::new(), Vec::new());
        for _ in 0..ku.control_count() * kv.control_count() {
            let c = floats(4);
            control.push([c[0], c[1], c[2]].map(|x| Interval::from_bounds(x - width, x + width)));
            ws.push(c[3]);
        }
        let nl = floats(1)[0] as usize;
        let loops: Vec<Vec<TrimChord>> = (0..nl)
            .map(|_| {
                let nc = floats(1)[0] as usize;
                (0..nc)
                    .map(|_| {
                        let c = floats(4);
                        TrimChord {
                            a: (Interval::from_bounds(c[0], c[0]), Interval::from_bounds(c[1], c[1])),
                            b: (Interval::from_bounds(c[2], c[2]), Interval::from_bounds(c[3], c[3])),
                            piece: None,
                            forward: true,
                            env: Interval::from_bounds(0.0, 0.0),
                        }
                    })
                    .collect()
            })
            .collect();
        let loops: Vec<&[TrimChord]> = loops.iter().map(Vec::as_slice).collect();
        let net = PatchNet::new(&ku, &kv, &control, &ws).unwrap();
        let t = Instant::now();
        if last == 99 {
            let (read, pieces) = geom_brep::props::quad::review_along(&net, loops[0]);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            print!("{id} {ms:.3} {pieces}");
            for r in read {
                match r {
                    Some(f) => print!(" {:016x}:{:016x}", f.lo().to_bits(), f.hi().to_bits()),
                    None => print!(" -"),
                }
            }
            println!();
            continue;
        }
        // `last` 98: a question asked round by round, as the kernel's walk
        // asks it, until the mean displacement is `first`e-13.
        if last == 98 {
            let target = first as f64 * 1e-13;
            let (mut held, mut admitted, mut spent) = (None, 0usize, 0usize);
            for round in 0.. {
                let r = trimmed_patch_face_rounds::<f64>(
                    &net, &loops, band, RoundWindow::at(round), held, &mut |_, _| Ok(false),
                )
                .unwrap();
                spent += r.spent;
                let d = geom_brep::props::quad::mean_boundary_displacement(r.bounds.flux, r.bounds.area).unwrap();
                println!("{id} r{round} admitted {admitted} spent {} total {spent} next {} disp {d:.2e} {:?}", r.spent, r.next_cost, r.end);
                held = r.held;
                admitted = r.next_cost;
                if d <= target { println!("{id} MET"); break; }
                if format!("{:?}", r.end) != "Window" { println!("{id} UNMET, stopped"); break; }
                if spent + admitted > budget { println!("{id} UNMET, budget"); break; }
            }
            continue;
        }
        let run = trimmed_patch_face_rounds::<f64>(
            &net,
            &loops,
            band,
            RoundWindow { first, last, budget },
            None,
            &mut |_, _| Ok(false),
        );
        let ms = t.elapsed().as_secs_f64() * 1e3;
        match run {
            Ok(r) => {
                let f = r.bounds.flux;
                println!(
                    "{id} ok {:016x} {:016x} {:e} {} {} {ms:.3} {:?}",
                    f.lo().to_bits(),
                    f.hi().to_bits(),
                    r.removable,
                    r.spent,
                    r.next_cost,
                    r.end
                );
            }
            Err(e) => println!("{id} err {ms:.3} {:.90}", format!("{e:?}")),
        }
    }
}
