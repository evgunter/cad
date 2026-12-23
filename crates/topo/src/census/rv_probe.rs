//! NEVER-MERGE review probe (PR 10137, head d476e6996).
//!
//! - `rv_keep_*`: three rows worth keeping, each red with the mutant its
//!   doc names and green at the head. They belong beside `line_through`'s
//!   own row in `geom-brep`'s `certify`.
//! - `rv_base_against_head_crossings`: the search behind the review's
//!   findings. It prints and asserts nothing: base (chord) against head
//!   (held line) verdicts of `crossing_reading`, and how far the two
//!   enclosures of one reach stand apart.
//! - `rv_one_line_tilt`, `rv_an_edge_of_no_length`: prints.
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
        let phi = rng.log_uniform(1e-3, 1.5);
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
            let len = rng.log_uniform(1e-6, 100.0);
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
            let base = geo(read_through(None, (p0, p1)), p1);
            let head = geo(geom_brep::line_through(dir, (p0, p1)), p1);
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
    let read = geom_brep::line_through(dir, (p, p));
    println!(
        "f64 a==b: dir {:?} len {:e} miss {:e}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    let o = Point3::origin();
    let read = geom_brep::line_through(dir, (o, o));
    println!(
        "f64 origin: dir {:?} len {:e} miss {:e}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    // one ulp apart, far out
    let q = Point3::new(301.7_f64.next_up(), 411.3, 306.1);
    let read = geom_brep::line_through(dir, (p, q));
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
    let read = geom_brep::line_through(diri, (a, b));
    println!(
        "box over zero: dir {:?} len {:?} miss {:?}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
    let b = Point3::new(Interval::from_bounds(1e-12, 1e-4), c(0.0), c(0.0));
    let read = geom_brep::line_through(diri, (a, b));
    println!(
        "box near zero: dir {:?} len {:?} miss {:?}",
        read.line.dir.get(),
        read.length,
        read.miss
    );
}

/// `on_one_line`'s charge against the move of a projection between the
/// chord's axis and the held one, for a second span a band's zero off the
/// first's line.
#[test]
fn rv_one_line_tilt() {
    let band = Band::linear(Tol::witness()).unwrap();
    let zero = band.zero();
    let mut rng = fuzz::start("rv_one_line");
    let mut worst = (0.0_f64, 0.0, 0.0, 0.0, 0.0);
    let mut held = 0;
    for _ in 0..fuzz::scaled(200_000) {
        let out = [1.0, 30.0, 600.0, 1000.0][rng.below(4)];
        let at = Point3::origin() + unit(&mut rng).get() * out;
        let dir = unit(&mut rng);
        let len = rng.log_uniform(1e-6, 1.0);
        let (a0, a1) = (at, at + dir.get() * len);
        let read = geom_brep::line_through(dir, (a0, a1));
        if read.miss == 0.0 {
            continue;
        }
        held += 1;
        let (chord, _) = geom::Line::chord(a0, a1);
        let side = dir.get().cross(unit(&mut rng).get()).normalize() * (0.9 * zero);
        let (b0, b1) = (
            a0 + dir.get() * (0.3 * len) + side,
            a0 + dir.get() * (0.8 * len) - side,
        );
        let by_held = on_one_line(read.line.dir.get(), (a0, a1), (b0, b1), 0.0);
        let by_chord = on_one_line(chord.dir.get(), (a0, a1), (b0, b1), 0.0);
        let moved = (by_held.b.0 - by_chord.b.0)
            .abs()
            .max((by_held.b.1 - by_chord.b.1).abs());
        let ratio = moved / by_held.noise;
        if ratio > worst.0 {
            worst = (ratio, moved, by_held.noise, len, out);
        }
    }
    println!(
        "held {held}; worst projection move over the charge: {:e} (moved {:e}, charge {:e}, len {:e}, out {})",
        worst.0, worst.1, worst.2, worst.3, worst.4
    );
}

/// **A box that leaves the miss open reads the chord** (F60's tie): an edge
/// along x a metre and a half long whose far vertex is a box 1e-4 wide
/// ACROSS it. No one direction passes every member's second vertex, so the
/// reading is the chord's, as wide as the box over the length, and it
/// charges no miss. Red with a tie taking the held direction.
#[test]
fn rv_keep_a_box_that_leaves_the_miss_open_is_read_on_its_chord() {
    use geom_core::{Bounds, Interval, Real};
    let c = Interval::from_f64;
    let a = Point3::new(c(0.0), c(0.0), c(0.0));
    let b = Point3::new(c(1.5), Interval::from_bounds(-5e-5, 5e-5), c(0.0));
    let read = geom_brep::line_through(UnitVec3::exact_x(), (a, b));
    let across = read.line.dir.get().y;
    assert!(
        across.lo() <= -3e-5 && across.hi() >= 3e-5,
        "the direction holds every member's chord: {across:?}"
    );
    assert!(
        read.miss.hi() == 0.0,
        "a chord misses nothing: {:?}",
        read.miss
    );
}

/// **The held direction is not taken past `HELD_TILT` of the length**: a
/// micron edge 600 m out whose second vertex stands 5e-14 m off the held
/// direction, under the rounding of its coordinates (2e-13) and 5e-8 of
/// its length. Red with the bound the rounding charge alone.
#[test]
fn rv_keep_a_short_edge_tilted_past_the_cap_is_read_on_its_chord() {
    let held = UnitVec3::squared(Vec3::new(3.0, 4.0, 1.2));
    let side = UnitVec3::squared(Vec3::new(4.0, -3.0, 0.0)).get();
    let far = Point3::new(301.7, 411.3, 306.1);
    let b = far + held.get() * 1e-6 + side * 5e-14;
    let read = geom_brep::line_through(held, (far, b));
    let off = (b - far).cross(held.get()).norm();
    assert!(off > 2e-14 && off < 1e-13, "the premise: {off:e}");
    assert!(read.miss == 0.0, "the chord: {:e}", read.miss);
    assert!(read.line.dir.get().cross(held.get()).norm() > 1e-8);
}

/// **Vertices off the held direction past their rounding read the chord,
/// however long the edge**: 2 m long near the origin, its second vertex
/// 1e-11 m across, a thousand roundings and a thousandth of `HELD_TILT`.
/// Red with the bound `HELD_TILT` of the length alone.
#[test]
fn rv_keep_a_long_edge_off_past_rounding_is_read_on_its_chord() {
    let held = UnitVec3::squared(Vec3::new(3.0, 4.0, 1.2));
    let side = UnitVec3::squared(Vec3::new(4.0, -3.0, 0.0)).get();
    let a = Point3::new(0.3, 0.7, 0.2);
    let read = geom_brep::line_through(held, (a, a + held.get() * 2.0 + side * 1e-11));
    assert!(read.miss == 0.0, "the chord: {:e}", read.miss);
}
