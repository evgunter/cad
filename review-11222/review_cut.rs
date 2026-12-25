//! Reviewer's harness: `seed count`: random lofts cut by random boxes, each
//! outcome printed to the bit, with a hash of what the operation recorded.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::cast_precision_loss)]
use geom_brep::{Certified, locus_certificate::counts};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, k_stats};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

struct Draw(u64);
impl Draw {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize
    }
}

fn hash(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

fn case(seed: u64, tol: Tol) {
    let mut d = Draw(seed);
    let size = [1.0, 1.0, 1.0, 1e-2, 1e2, 1e3, 1e-3][d.pick(7)];
    let n = 2 + d.pick(2);
    let kind = d.pick(3);
    let sections: Vec<_> = (0..n)
        .map(|_| {
            let r = size * d.of(0.8, 1.3);
            vec![profile::test_support::bulge_loop(match kind {
                0 | 1 => vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)],
                _ => vec![(Point2::new(r, -r), 0.3), (Point2::new(r, r), 0.0), (Point2::new(-r, r), 0.3), (Point2::new(-r, -r), 0.0)],
            })]
        })
        .collect();
    let zs: Vec<f64> = (0..n).map(|k| k as f64 * size).collect();
    let loft = match sweep::loft_body::<f64>(&sections, &sweep::test_support::stacked_at(&zs), &sweep::LoftMatch::InOrder, n - 1, tol) {
        Ok(l) => l.body.into_body(),
        Err(e) => return println!("{seed} noloft {:.80}", format!("{e:?}")),
    };
    let loft = sweep::test_support::finished("loft", loft, tol);
    let top = zs[n - 1];
    let half = [d.of(0.2, 0.6), d.of(0.2, 0.6), d.of(0.2, 0.6)].map(|x| x * size);
    let at = [d.of(0.5, 1.1) * size, d.of(-0.4, 0.4) * size, d.of(0.3, 1.0) * top];
    let brick = sweep::test_support::brick::<f64>((at[0] - half[0], at[0] + half[0]), (at[1] - half[1], at[1] + half[1]), (at[2] - half[2], at[2] + half[2]), tol);
    let brick = sweep::test_support::finished("box", brick, tol);
    let turn = [0.0, 0.13, d.of(-0.6, 0.6), 1e-9, f64::EPSILON][d.pick(5)];
    let axis = [Vec3::unit_y(), Vec3::unit_z(), Vec3::new(0.36, 0.48, 0.8)][d.pick(3)];
    let laid = Affine3::rotation_about_axis(Point3::origin(), axis, turn);
    let laid = geom_core::test_support::rigid(&laid, tol);
    let Ok(tool) = topo::transform_rigid(&brick, &laid) else { return println!("{seed} nomove") };
    let tool = sweep::test_support::finished("tool", tool, tol);
    let op = d.pick(3);
    let before = counts::of(Certified::Locus);
    let t = std::time::Instant::now();
    let bracket = k_stats::Bracket::open();
    let made = match op {
        0 => topo::boolean::subtract(&loft, &tool, tol),
        1 => topo::boolean::intersect(&loft, &tool, tol),
        _ => topo::boolean::subtract(&tool, &loft, tol),
    };
    let recorded = bracket.finish();
    let ms = t.elapsed().as_millis();
    let after = counts::of(Certified::Locus);
    let (read, derived) = (after.0 - before.0, after.1 - before.1);
    let names: Vec<String> = recorded.verdicts.iter().map(|v| format!("{v:?}")).collect();
    if std::env::var_os("RV_HIST").is_some() {
        let mut h = std::collections::BTreeMap::new();
        for v in &names { *h.entry(v.split(", ").next().unwrap_or("").to_owned()).or_insert(0) += 1; }
        for (k, n) in h { println!("HIST {n} {k}"); }
    }
    let rec = format!("{} {:016x} esc {}", names.len(), hash(&names.join("\n")), recorded.escalations.len());
    let what = format!("{seed} size {size} kind {kind} n {n} turn {turn:e} op {op}");
    match made {
        Err(e) => println!("CASE {what} | ERR {:.160} | rec {rec} | counts {read} {derived} ms {ms}", format!("{e:?}").replace('|', "/")),
        Ok(r) => match r.body() {
            None => println!("CASE {what} | EMPTY | rec {rec} | counts {read} {derived} ms {ms}"),
            Some(b) => {
                let b = &b.body;
                let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol));
                let v = m.map_or_else(|e| format!("{e:.60?}"), |m| format!("{:016x} {:016x} {:016x}", m.enclosure.volume.to_bits(), m.enclosure.volume_pad.to_bits(), m.enclosure.surface_area.to_bits()));
                let pts: String = b.vertices().map(|(k, v)| format!("{k:?}{:?}", v)).collect();
                println!("CASE {what} | V {v} f {} e {} pts {:016x} | rec {rec} | counts {read} {derived} ms {ms}", b.faces().count(), b.edges().count(), hash(&pts));
            }
        },
    }
}

/// A cut body cut again: by the same tool slid in its own faces' planes, and
/// moved by a rigid motion, then cut by the tool moved with it.
fn again(seed: u64, tol: Tol) {
    let mut d = Draw(seed);
    let sections: Vec<_> = (0..3).map(|_| {
        let r = d.of(0.8, 1.3);
        vec![profile::test_support::bulge_loop(vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)])]
    }).collect();
    let loft = sweep::loft_body::<f64>(&sections, &sweep::test_support::stacked_at(&[0.0, 1.0, 2.0]), &sweep::LoftMatch::InOrder, 2, tol).unwrap().body.into_body();
    let loft = sweep::test_support::finished("loft", loft, tol);
    let brick = sweep::test_support::finished("box", sweep::test_support::brick::<f64>((0.5, 3.0), (-0.21, 0.17), (1.6, 2.5), tol), tol);
    let turn = [0.0, 0.13, d.of(-0.4, 0.4)][d.pick(3)];
    let laid = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn);
    let place = |b: &topo::Body<f64>, m: &Affine3<f64>| sweep::test_support::finished("laid", topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol)).unwrap(), tol);
    let tool = place(&brick, &laid);
    let (y, _, _) = (Vec3::unit_y(), 0, 0);
    let slid = place(&tool, &Affine3::translation(y * d.of(0.1, 0.3)));
    let motion = Affine3::translation(Vec3::new(d.of(-3.0, 3.0), d.of(-3.0, 3.0), 0.7)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.36, 0.48, 0.8), d.of(-1.0, 1.0));
    let show = |what: &str, r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r {
        Err(e) => println!("CASE {seed}{what} turn {turn} | ERR {:.160} | rec - - - - | counts - -", format!("{e:?}").replace('|', "/")),
        Ok(r) => {
            let b = &r.body().unwrap().body;
            let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol));
            println!("CASE {seed}{what} turn {turn} | V {} f {} e {} | rec - - - - | counts - -", m.map_or_else(|e| format!("{e:.60?}"), |m| format!("{:016x} {:016x}", m.enclosure.volume.to_bits(), m.enclosure.volume_pad.to_bits())), b.faces().count(), b.edges().count());
        }
    };
    let first = topo::boolean::subtract(&loft, &tool, tol).unwrap();
    let cut = &first.body().unwrap().body;
    show("-slid", topo::boolean::subtract(cut, &slid, tol));
    show("-both", topo::boolean::intersect(cut, &slid, tol));
    let (moved, tool2) = (place(cut, &motion), place(&slid, &motion));
    show("-moved", topo::boolean::subtract(&moved, &tool2, tol));
}

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let tol = Tol::witness();
    for seed in a[0]..a[0] + a[1] {
        let run = std::panic::catch_unwind(|| if std::env::var_os("RV_AGAIN").is_some() { again(seed, tol) } else { case(seed, tol) });
        if let Err(e) = run {
            println!("CASE {seed} | PANIC {:.300} | rec - | counts - -", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default());
        }
    }
}
