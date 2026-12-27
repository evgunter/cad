//! **What a tree answers of random curved bodies**, one line a result, so that
//! two trees can be held against each other scene by scene (`compare.py`).
//!
//! `sides <from> <to>`: the scenes of those seeds. A scene is one revolved
//! solid, whole or part, less or with up to two tools, and then with a last
//! tool in all four ops. Tools are drawn where a face's boundary passes a pole
//! or an apex, or where the revolve's seam (azimuth 0) runs into them.
//!
//! A line is `seed step op outcome`: `ok <volume>`, `empty`, `refused <why>` or
//! `panic`. A volume stands only if both validators pass the body.

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use std::sync::atomic::{AtomicU64, Ordering};
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult};

type Solid = AtRestBody<f64>;
type Outline = Vec<(Point2<f64>, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

/// splitmix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn of<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
    /// One of 41 even steps from `lo` to `hi`.
    fn step(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.below(41) as f64 / 40.0
    }
}

fn at(r: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(r, y), bulge)
}

/// A solid of revolution about `y`: its name, and its half section.
fn section(rng: &mut Rng) -> (&'static str, Outline) {
    let quarter = std::f64::consts::FRAC_PI_8.tan();
    // Half the kinds are balls, whose poles are what is asked about.
    match rng.below(20) {
        0..=7 => ("ball", vec![at(0.0, -1.0, 1.0), at(0.0, 1.0, 0.0)]),
        8 => (
            "ball of two arcs",
            vec![at(0.0, -1.0, quarter), at(1.0, 0.0, quarter), at(0.0, 1.0, 0.0)],
        ),
        9 | 10 => ("lemon", vec![at(0.0, -1.0, 0.6), at(0.0, 1.0, 0.0)]),
        11 | 12 => ("apple", vec![at(0.0, -0.6, 1.6), at(0.0, 0.6, 0.0)]),
        13 => ("dome", vec![at(0.0, 0.0, 0.0), at(1.0, 0.0, quarter), at(0.0, 1.0, 0.0)]),
        14 => ("spinner", vec![at(0.0, -1.0, 0.0), at(1.0, 0.0, 0.0), at(0.0, 1.0, 0.0)]),
        15 => ("cone", vec![at(0.0, -0.8, 0.0), at(1.0, -0.8, 0.0), at(0.0, 1.0, 0.0)]),
        16 => (
            "capsule",
            vec![
                at(0.0, -1.0, quarter),
                at(0.6, -0.4, 0.0),
                at(0.6, 0.4, quarter),
                at(0.0, 1.0, 0.0),
            ],
        ),
        17 => ("rod", vec![at(0.0, -0.8, 0.0), at(0.9, -0.8, 0.0), at(0.9, 0.8, 0.0), at(0.0, 0.8, 0.0)]),
        18 => ("pipe", vec![at(0.5, -0.8, 0.0), at(1.0, -0.8, 0.0), at(1.0, 0.8, 0.0), at(0.5, 0.8, 0.0)]),
        _ => ("donut", vec![at(0.4, 0.0, 1.0), at(1.0, 0.0, 1.0)]),
    }
}

/// The prism of `outline`, `(x, -z)` in the plane at the height `y[0]`, up to
/// `y[1]`.
fn upright(outline: Outline, y: [f64; 2]) -> Solid {
    let floor = Point3::new(0.0, y[0], 0.0);
    let sketch = sketch_from_axes(floor, Vec3::unit_x(), -Vec3::unit_z(), tol());
    let made = extruded(sketch, vec![bulge_loop(outline)], y[1] - y[0], tol());
    at_rest(&made, tol())
}

/// The part of azimuths `from` to `from + width` past the radius `inner`, the
/// axis where that is zero, over the heights `y`.
fn sector(from: f64, width: f64, inner: f64, y: [f64; 2]) -> Solid {
    let spoke = |r: f64, degrees: f64| {
        let (s, c) = degrees.to_radians().sin_cos();
        at(r * c, r * s, 0.0)
    };
    let steps = (width / 50.0).ceil() as u32;
    let along = |k: u32| from + width * f64::from(k) / f64::from(steps);
    let mut outline: Outline = (0..=steps).map(|k| spoke(3.0, along(k))).collect();
    if inner > 0.0 {
        outline.extend((0..=steps).rev().map(|k| spoke(inner, along(k))));
    } else {
        outline.push(at(0.0, 0.0, 0.0));
    }
    upright(outline, y)
}

/// A round radial peg at the azimuth `degrees` and the height `y`, from the
/// radius `inner` out.
fn peg(degrees: f64, y: f64, radius: f64, inner: f64) -> Solid {
    let (s, c) = degrees.to_radians().sin_cos();
    let along = Vec3::new(c, 0.0, -s);
    let up = Vec3::unit_y();
    let start = Point3::origin() + along * inner + up * y;
    let sketch = sketch_from_axes(start, up.cross(along), up, tol());
    let round = vec![at(-radius, 0.0, 1.0), at(radius, 0.0, 1.0)];
    at_rest(&extruded(sketch, vec![bulge_loop(round)], 3.0, tol()), tol())
}

/// A tool, and what it is.
fn tool(rng: &mut Rng) -> (String, Solid) {
    let azimuth = |rng: &mut Rng| match rng.below(3) {
        0 => 0.0,
        1 => rng.of(&[-10.0, 5.0, 180.0, 90.0]),
        _ => rng.step(-177.0, 163.0),
    };
    let width = |rng: &mut Rng| rng.of(&[20.0, 30.0, 40.0, 90.0, 150.0, 200.0]);
    let heights = |rng: &mut Rng| {
        let low = rng.step(-0.8, 0.6);
        [low, low + rng.of(&[0.07, 0.15, 0.3])]
    };
    match rng.below(10) {
        0..=2 => {
            let (a, w) = (azimuth(rng), width(rng));
            (format!("wedge({a},{w})"), sector(a, w, 0.0, [-3.0, 3.0]))
        }
        3 | 4 => {
            // A notch at one pole.
            let (a, w, from) = (azimuth(rng), width(rng), rng.step(-0.3, 0.7));
            let up = rng.below(2) == 0;
            let y = if up { [from, 3.0] } else { [-3.0, -from] };
            (format!("notch({a},{w},{y:?})"), sector(a, w, 0.0, y))
        }
        5 | 6 => {
            let (a, y) = (azimuth(rng), heights(rng));
            let w = rng.of(&[8.0, 20.0]);
            // About its azimuth, so that a seam there runs into it.
            let from = a - w * rng.of(&[0.5, 0.3, 0.0]);
            (format!("window({from},{w},{y:?})"), sector(from, w, 0.3, y))
        }
        7 | 8 => {
            let (a, y) = (azimuth(rng), rng.step(-0.7, 0.7));
            let (r, inner) = (rng.of(&[0.05, 0.1, 0.2]), rng.of(&[0.2, 0.25]));
            (format!("peg({a},{y},{r},{inner})"), peg(a, y, r, inner))
        }
        _ => {
            // An upright post, over a pole or beside it.
            let (x, z, r) = (rng.of(&[0.0, 0.1, 0.3, 0.5]), rng.of(&[0.0, 0.15]), rng.of(&[0.1, 0.2]));
            let y = rng.of(&[[-3.0, 3.0], [0.1, 3.0], [-3.0, 0.2]]);
            let round = vec![at(x - r, z, 1.0), at(x + r, z, 1.0)];
            (format!("post({x},{z},{r},{y:?})"), upright(round, y))
        }
    }
}

/// `a op b` in one line, and the body where one is returned.
fn ask(op: BooleanOp, a: &Solid, b: &Solid) -> (String, Option<Solid>) {
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
            Ok(BooleanResult::Empty) => ("empty".to_owned(), None),
            Err(refused) => (format!("refused {refused}").replace('\n', " "), None),
            Ok(BooleanResult::Body(out)) => {
                let found = topo::validate_geometric(&out.body, tol())
                    .and_then(|_| topo::validate_pseudomanifold(&out.body, out.contacts(), tol()));
                if let Err(found) = found {
                    return (format!("unsound {found:?}").replace('\n', " "), None);
                }
                let volume = topo::test_support::pinned_volume("a result", &out.body, tol()).volume;
                (format!("ok {volume:.9}"), Some(out.body))
            }
        }
    }));
    made.unwrap_or_else(|_| ("panic".to_owned(), None))
}

fn scene(seed: u64) -> String {
    let mut rng = Rng(seed.wrapping_mul(0x5851_f42d_4c95_7f2d) ^ 0x1405_7b7e_f767_814f);
    let (name, outline) = section(&mut rng);
    let part = rng.below(8) == 0;
    let turn = rng.of(&[1.0, 2.5, 4.0]);
    let how = if part { Revolution::Partial(turn) } else { Revolution::Full };
    let mut solid = at_rest(&revolved_about_y(outline, how, tol()), tol());
    let mut told = format!("{name}{}", if part { format!(" part {turn}") } else { String::new() });
    let mut lines = String::new();
    let mut say = |step: usize, op: &str, told: &str, a: &Solid, b: &Solid, line: &str| {
        let own = |s: &Solid| topo::test_support::pinned_volume("an operand", s, tol()).volume;
        lines += &format!("{seed}\t{step}\t{op}\t{told}\t{:.9}\t{:.9}\t{line}\n", own(a), own(b));
    };
    let steps = 1 + rng.below(3);
    for step in 0..steps {
        let (what, by) = tool(&mut rng);
        if step + 1 < steps {
            let union = rng.below(5) == 0;
            let op = if union { BooleanOp::Union } else { BooleanOp::Subtract };
            told += &format!(" {} {what}", if union { "+" } else { "-" });
            let (line, made) = ask(op, &solid, &by);
            say(step, "chain", &told, &solid, &by, &line);
            let Some(made) = made else { return lines };
            solid = made;
            continue;
        }
        told += &format!(" ? {what}");
        for (op, a, b) in [
            (BooleanOp::Subtract, &solid, &by),
            (BooleanOp::Intersect, &solid, &by),
            (BooleanOp::Union, &solid, &by),
            (BooleanOp::Subtract, &by, &solid),
        ] {
            let name = if std::ptr::eq(a, &solid) { format!("{op:?}") } else { "Reverse".to_owned() };
            let (line, _) = ask(op, a, b);
            say(step, &name, &told, a, b, &line);
        }
    }
    lines
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<u64> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    let (next, to) = (AtomicU64::new(args[0]), args[1]);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let run = || {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= to {
                        break;
                    }
                    let lines = std::panic::catch_unwind(|| scene(seed));
                    print!("{}", lines.unwrap_or_else(|_| format!("{seed}\t-\tscene\t-\t0\t0\tpanic\n")));
                }
            };
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, run).unwrap();
        }
    });
}
