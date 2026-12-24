//! NEVER-MERGE review probe (PR 10137, second review, head c911669b1).
//!
//! `rv_base_against_head_crossings` prints and asserts nothing: base
//! (chord) against head (a stated direction) verdicts of `crossing_reading`,
//! and how far the two enclosures of one reach stand apart.
//! `rv_planes_directions` reads `line_along` on the directions of pairs of
//! planes, shallow ones and far ones, at `f64` and at `Interval`.
use super::*;
use geom_core::{Tol, Vec3};
use test_utils::fuzz;

fn unit(rng: &mut fuzz::Rng) -> UnitVec3<f64> {
    let mut c = || rng.range(-1.0, 1.0);
    UnitVec3::squared(Vec3::new(c(), c(), c() + 1e-3))
}

fn geo(read: geom_brep::StraightEdge<f64>, p1: Point3<f64>) -> EdgeGeo<f64> {
    EdgeGeo {
        p1,
        miss: read.miss,
        ..span_along(read.line.origin, read.line.dir, read.length)
    }
}

/// 0 crossing, 1 none, 2 undecided.
fn verdict(a: &EdgeGeo<f64>, b: &EdgeGeo<f64>, band: Band) -> usize {
    let mut errors = Vec::new();
    match crossing_reading(a, b, band, &mut errors) {
        Some(Some(_)) => 0,
        Some(None) => 1,
        None => 2,
    }
}

/// Pairs of edges about one point: lengths 1e-7 m to 100 m, 0 to 1000 m
/// out, angles down to a milliradian, the lines' gap and the crossing's
/// place along the first edge at, inside and outside the band, vertices
/// rounded where they lie and carried `noise` more roundings.
#[test]
fn rv_base_against_head_crossings() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (zero, esc) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("rv_base_head");
    let outs = [0.0, 1.0, 30.0, 600.0, 1000.0];
    // [base][head] verdicts, per distance class; then the same for the
    // pairs placed clear of every threshold.
    let mut tally = vec![[[0usize; 3]; 3]; outs.len()];
    let mut clear_tally = vec![[[0usize; 3]; 3]; outs.len()];
    let mut held = vec![0usize; outs.len()];
    let mut apart = [0usize; 5];
    let (mut sep_all, mut sep_near, mut sep_over_width) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut lost_by_phi = [0usize; 3];
    let mut lost_width = 0.0_f64;
    let mut shown = 0;
    for _ in 0..fuzz::scaled(400_000) {
        let k = rng.below(outs.len());
        let at = Point3::origin() + unit(&mut rng).get() * outs[k];
        let da = unit(&mut rng);
        let phi = rng.log_uniform(
            std::env::var("RV_PHI")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1e-3),
            std::env::var("RV_PHI_HI")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.5),
        );
        let side = da.get().cross(unit(&mut rng).get()).normalize();
        let db = UnitVec3::squared(da.get() * phi.cos() + side * phi.sin());
        let n = da.get().cross(db.get()).normalize();
        let clear = rng.below(2) == 0;
        let places = [0.0, 0.5 * zero, zero, 0.5 * (zero + esc), esc, 2.0 * esc];
        let clear_places = [0.0, 0.5 * zero, 3.0 * esc];
        let gap = if clear {
            clear_places[rng.below(3)]
        } else {
            places[rng.below(6)] * rng.range(0.999, 1.001)
        };
        let noise = [0.0, 1.0, 4.0][rng.below(3)];
        let mut edge = |dir: UnitVec3<f64>, lift: f64, rng: &mut fuzz::Rng| {
            let len = rng.log_uniform(
                std::env::var("RV_LEN")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1e-6),
                100.0,
            );
            let near = if clear {
                3.0 * esc
            } else {
                places[rng.below(6)] * rng.range(0.999, 1.001)
            };
            let run = match rng.below(3) {
                0 => len * rng.range(0.1, 0.9),
                1 => near,
                _ => len - near,
            };
            let x = at + n * lift;
            let jit = |p: Point3<f64>, rng: &mut fuzz::Rng| {
                let s = noise * f64::EPSILON * 0.5 * (p - Point3::origin()).norm();
                p + Vec3::new(rng.range(-s, s), rng.range(-s, s), rng.range(-s, s))
            };
            let (p0, p1) = (
                jit(x - dir.get() * run, rng),
                jit(x + dir.get() * (len - run), rng),
            );
            let base = geo(geom_brep::line_through(None, (p0, p1)), p1);
            let head = geo(geom_brep::line_through(Some(dir), (p0, p1)), p1);
            (base, head)
        };
        let (a0, a1) = edge(da, 0.0, &mut rng);
        let (b0, b1) = edge(db, gap, &mut rng);
        if a1.miss > 0.0 || b1.miss > 0.0 {
            held[k] += 1;
        }
        let (vb, vh) = (verdict(&a0, &b0, band), verdict(&a1, &b1, band));
        tally[k][vb][vh] += 1;
        if clear {
            clear_tally[k][vb][vh] += 1;
        }
        let (cb, ch) = (ee_lines_closest(&a0, &b0), ee_lines_closest(&a1, &b1));
        let mut widest = 0.0_f64;
        for (i, ([bl, bh], [hl, hh])) in cb
            .reach
            .into_iter()
            .flatten()
            .chain([cb.gap])
            .zip(ch.reach.into_iter().flatten().chain([ch.gap]))
            .enumerate()
        {
            widest = widest.max(hh - hl);
            let sep = (hl - bh).max(bl - hh);
            if sep > 0.0 {
                apart[i] += 1;
                sep_all = sep_all.max(sep / zero);
                if cb.gap[1] <= esc {
                    sep_near = sep_near.max(sep / zero);
                    sep_over_width = sep_over_width.max(sep / (hh - hl).max(1e-300));
                }
            }
        }
        if vb != 2 && vh == 2 {
            lost_by_phi[if phi < 0.01 {
                0
            } else if phi < 0.1 {
                1
            } else {
                2
            }] += 1;
            lost_width = lost_width.max(widest / zero);
            if clear && shown < 6 {
                shown += 1;
                println!(
                    "CLEAR LOST base {vb}: out {} phi {phi:e} gap {gap:e} lens {:e} {:e} miss {:e} {:e} head gap {:?} head reach {:?}",
                    outs[k], a1.len, b1.len, a1.miss, b1.miss, ch.gap, ch.reach
                );
            }
        }
        if vb != vh && vb != 2 && vh != 2 {
            println!(
                "FLIP base {vb} head {vh}: out {} phi {phi:e} gap {gap:e} lens {:e} {:e}",
                outs[k], a1.len, b1.len
            );
        }
    }
    for (k, t) in tally.iter().enumerate() {
        println!(
            "out {:>6}: held {:>6}  [base][head] cross/none/undecided {:?}  clear only {:?}",
            outs[k], held[k], t, clear_tally[k]
        );
    }
    println!(
        "enclosures apart, per reading (4 reaches, gap): {apart:?}; widest apart, zeros: {sep_all:e}; where the gap is within Ke: {sep_near:e}, as a multiple of the head's width {sep_over_width:e}"
    );
    println!(
        "lost by phi (<0.01, <0.1, else): {lost_by_phi:?}; widest head enclosure among them, zeros: {lost_width:e}; zero {zero:e} esc {esc:e}"
    );
}

/// A straight edge of no length, and one a box holds a zero length of.
#[test]
fn rv_an_edge_of_no_length() {
    use geom_core::Interval;
    let dir = UnitVec3::squared(Vec3::new(3.0, 4.0, 1.2));
    let p = Point3::new(301.7, 411.3, 306.1);
    let read = geom_brep::line_through(Some(dir), (p, p));
    println!(
        "f64 a==b: dir {:?} len {:e} miss {:e}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    let o = Point3::origin();
    let read = geom_brep::line_through(Some(dir), (o, o));
    println!(
        "f64 origin: dir {:?} len {:e} miss {:e}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    // one ulp apart, far out
    let q = Point3::new(301.7_f64.next_up(), 411.3, 306.1);
    let read = geom_brep::line_through(Some(dir), (p, q));
    println!(
        "f64 one ulp: dir {:?} len {:e} miss {:e}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    let c = Interval::from_f64;
    let diri = UnitVec3::squared(Vec3::new(c(1.0), c(0.0), c(0.0)));
    let a = Point3::new(c(0.0), c(0.0), c(0.0));
    let b = Point3::new(Interval::from_bounds(-1e-4, 1e-4), c(0.0), c(0.0));
    let read = geom_brep::line_through(Some(diri), (a, b));
    println!(
        "box over zero: dir {:?} len {:?} miss {:?}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    let b = Point3::new(Interval::from_bounds(1e-12, 1e-4), c(0.0), c(0.0));
    let read = geom_brep::line_through(Some(diri), (a, b));
    println!(
        "box near zero: dir {:?} len {:?} miss {:?}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
}

/// Pairs of planes through one line, from a right angle down to 1e-9 rad,
/// and an edge of that line 0 to 1000 m out, its vertices rounded where they
/// lie: where the planes' direction is taken it passes the second vertex
/// within the miss, at `f64` and at `Interval`, and the tally says how often.
#[test]
fn rv_planes_directions() {
    use geom_core::{Interval, test_support::RawEnds as _};
    let mut rng = fuzz::start("rv_planes");
    let i = Interval::from_f64;
    let up = |v: Vec3<f64>| Vec3::new(i(v.x), i(v.y), i(v.z));
    let mut taken = [[0usize; 2]; 5];
    let mut asked = [0usize; 5];
    let (mut worst, mut worst_box, mut disagree) = (0.0_f64, 0.0_f64, 0usize);
    for _ in 0..fuzz::scaled(200_000) {
        let along = unit(&mut rng).get();
        let n1 = along.cross(unit(&mut rng).get()).normalize();
        let k = rng.below(5);
        let angle = [1.5, 1e-2, 1e-5, 1e-7, 1e-9][k] * rng.range(0.5, 1.0);
        let n2 = (n1 * angle.cos() + along.cross(n1) * angle.sin()).normalize();
        let out = [0.0, 1.0, 30.0, 1000.0][rng.below(4)];
        let a = Point3::origin() + unit(&mut rng).get() * out;
        let len = rng.log_uniform(1e-6, 100.0);
        let b = a + along * len;
        asked[k] += 1;
        let dir = UnitVec3::squared(n1.cross(n2));
        let f = geom_brep::line_along(dir, (a, b));
        if let Some(read) = f {
            taken[k][0] += 1;
            let past = (read.line.at(read.length) - b).norm();
            let rounding = f64::EPSILON * ((a - Point3::origin()).norm() + len);
            worst = worst.max((past - read.miss) / rounding.max(1e-300));
        }
        let at = |p: Point3<f64>| Point3::origin() + up(p - Point3::origin());
        let dir = UnitVec3::squared(up(n1).cross(up(n2)));
        let g = geom_brep::line_along(dir, (at(a), at(b)));
        if let Some(read) = g {
            taken[k][1] += 1;
            // the member's own chord direction lies in the enclosure handed out
            let chord = (b - a).normalize();
            let d = read.line.dir.get();
            let outside = [(d.x, chord.x), (d.y, chord.y), (d.z, chord.z)]
                .into_iter()
                .map(|(e, c)| (e.lo() - c).max(c - e.hi()).max(0.0))
                .fold(0.0, f64::max);
            worst_box = worst_box.max(outside);
        }
        if g.is_some() && f.is_none() {
            disagree += 1;
        }
    }
    println!(
        "planes: asked {asked:?} per angle class [1.5, 1e-2, 1e-5, 1e-7, 1e-9]; taken [f64, Interval] {taken:?}"
    );
    println!(
        "worst (past - miss) in roundings of the far vertex: {worst:e}; the chord's direction outside the Interval direction by at most {worst_box:e}; Interval took it where f64 did not: {disagree}"
    );
}
