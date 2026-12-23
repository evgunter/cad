//! **Ops on lumps whose edges share one line, for comparing two trees.**
//! Reports; asserts nothing. The Boolean's joiner orders a ring run that
//! goes back along its own chord by a record (a tie, a glued slit), and the
//! runs that need one come from edges meeting along a line: a slit in a
//! face, two lumps touching along an edge, spans that end inside each
//! other. Four families put such bodies against each other, a seed a scene,
//! six ops a scene, one line an op: its result's volume, whether tier 3′
//! passes and its cell counts, or its refusal.
//!
//! - `slit_slabs_against_touching_lumps`: a slab less up to three wedges
//!   under the line in its top, against two or three lumps touching along
//!   that line. Seeds 5001 to 5147 and 6001 to 6140 were compared at
//!   `05d1cfe405c` and `002fc531f97` (PR 10104's review): 1722 ops, 26 of
//!   them built at the first and refused `JoinDesync` at the second.
//!   Seeds there that hold each kind of run: the operand's own two slit
//!   edges on the run, 5112, 6017, 6061; one place on two point keys, 5022,
//!   5078, 6043; two collinear edges and one chord back, 5086.
//! - `lumps_against_flush_slabs`: wedges and pyramids along the line,
//!   united and subtracted, against a slab with a face through it at any of
//!   eight turns. Fewer of its runs fold back. It was not compared between
//!   the two trees.
//!
//! - `slits_against_ends_and_crossings`: a slab with one slit or two end to
//!   end along the line, against lumps that touch along it and end inside
//!   the slit, inside each half of it or past it, or whose edges lie in the
//!   slab's top square across it. Seeds 7001 to 7300 hold 1800 ops.
//! - `lumps_along_a_drums_ruling`: a cylinder against two lumps touching
//!   along a ruling of its wall. Its runs on the wall are closed by a
//!   carried chord.
//!
//! The seeds are fixed ranges so that two trees read the same scenes. To
//! compare, put this file (and its `mod` line in `all.rs`) in both trees,
//! and in each, with a target directory of its own, run a range of seeds
//! (`TO` is not run; an op takes 0.1 to 0.5 s at opt-level 0):
//!
//! ```text
//! FROM=5001 TO=5148 cargo test -p topo --test all -- --ignored --nocapture \
//!     --exact fuzz_ops_along_one_line::slit_slabs_against_touching_lumps \
//!     2>/dev/null | grep '=>' > /tmp/base.txt
//! diff /tmp/base.txt /tmp/head.txt
//! ```
//!
//! Every line is the same on both where no verdict moved. A line that
//! starts `STEP` is an operand's own op that was refused: that piece is
//! left out, so a tree that refuses one there reads another scene on the
//! seed's later lines.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::meeting::{Pose, posed_pyramid, poses};
use geom_core::{Point3, Tol, Vec3};
use topo::{AtRestBody, Body, BooleanError, BooleanOp, BooleanResult};

type Named = (String, AtRestBody<f64>);

fn t() -> Tol {
    Tol::witness()
}

/// The prism over the `(y, z)` `profile`, counterclockwise, over `x`.
fn prism(pose: &Pose, profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    prism_at(|q| pose.at(q), profile, x)
}

/// [`prism`], each point put where the rigid motion `at` takes it.
fn prism_at(
    at: impl Fn([f64; 3]) -> Point3<f64>,
    profile: &[(f64, f64)],
    x: (f64, f64),
) -> AtRestBody<f64> {
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let mut b = Body::<f64>::new();
    prism_ops(
        &mut b,
        profile,
        x,
        |y, z, x| at([x, y, z]),
        FaceGeometry::Certified,
        t(),
    );
    describe_as_intersections(&mut b, t());
    finished("a prism", b, t())
}

/// Xorshift, seeded by the scene's number.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        let mut r = Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 {
            r.below(2);
        }
        r
    }

    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from((self.0 >> 20) % n as u64).unwrap()
    }

    fn of<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}

/// Eight directions about the line `y = 2, z = 1`, in `(y, z)`.
const DIRS: [(f64, f64); 8] = [
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
];

/// The wedge with its edge on the line over `x`, from direction `a` round
/// to `a + w`, its corners `s` along them.
fn wedge(pose: &Pose, (a, w): (usize, usize), s: f64, x: (f64, f64)) -> Named {
    let (p, q) = (DIRS[a % 8], DIRS[(a + w) % 8]);
    let at = |d: (f64, f64)| (2.0 + s * d.0, 1.0 + s * d.1);
    (
        format!("w{a}+{w}*{s}[{},{}]", x.0, x.1),
        prism(pose, &[(2.0, 1.0), at(p), at(q)], x),
    )
}

/// Spans of the line that meet end to end, nest or overlap.
const SPANS: [(f64, f64); 7] = [
    (0.0, 0.5),
    (0.5, 1.0),
    (1.0, 1.5),
    (0.0, 1.0),
    (0.5, 1.5),
    (0.0, 1.5),
    (1.0, 2.0),
];

/// A wedge, or one in three a pyramid with its apex and an edge on the line.
fn spike(r: &mut Rng, pose: &Pose) -> Named {
    if r.below(3) == 0 {
        let (from, len) = (r.of(&[0.0, 0.5, 1.0]), r.of(&[0.5, 1.0, 1.5]));
        let (a, w) = (r.below(8), 1 + r.below(3));
        let (p, q) = (DIRS[a], DIRS[(a + w) % 8]);
        let apex = [from, 2.0, 1.0];
        let base = [
            [len, 0.0, 0.0],
            [1.0, 0.8 * p.0, 0.8 * p.1],
            [1.0, 0.8 * q.0, 0.8 * q.1],
        ];
        let v = |q: [f64; 3]| Vec3::new(q[0], q[1], q[2]);
        let n = (v(base[1]) - v(base[0])).cross(v(base[2]) - v(base[0]));
        let mut at: Vec<[f64; 3]> = base
            .iter()
            .map(|b| [0, 1, 2].map(|k| apex[k] + b[k]))
            .collect();
        // Counterclockwise seen from the apex.
        if n.dot(v(base[0])) > 0.0 {
            at.reverse();
        }
        (
            format!("p{a}+{w}@{from}:{len}"),
            posed_pyramid(&at, apex, pose, t()),
        )
    } else {
        let (a, w) = (r.below(8), 1 + r.below(3));
        let s = r.of(&[0.5, 1.0, 0.8]);
        let grid = [0.0, 0.5, 1.0, 1.5, 2.0];
        let i = r.below(4);
        let j = i + 1 + r.below(4 - i);
        wedge(pose, (a, w), s, (grid[i], grid[j]))
    }
}

/// A slab with the line in one face, that face's normal any of the eight
/// directions.
fn flush(r: &mut Rng, pose: &Pose) -> Named {
    let k = r.below(8);
    let (n, along) = (DIRS[k], DIRS[(k + 2) % 8]);
    let x = r.of(&[
        (-1.0, 3.0),
        (-1.0, 3.0),
        (-1.0, 1.0),
        (0.5, 3.0),
        (0.0, 2.0),
    ]);
    let h = r.of(&[2.5, 0.6]);
    let at = |a: f64, b: f64| (2.0 + a * along.0 - b * n.0, 1.0 + a * along.1 - b * n.1);
    // `along` is a quarter turn counterclockwise from `n`.
    let profile = [at(2.0, 0.0), at(2.0, h), at(-2.0, h), at(-2.0, 0.0)];
    (format!("f{k}:{h}{x:?}"), prism(pose, &profile, x))
}

fn op(
    o: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> Result<BooleanResult<f64>, BooleanError> {
    topo::boolean_op_with(o, a, b, topo::SweepStrategy::Realized, t())
}

/// `a` with `b` united or subtracted, or `a` where the op does not build.
fn grown(seed: u64, o: BooleanOp, (na, a): Named, (nb, b): &Named) -> Named {
    let sign = if o == BooleanOp::Union { "U" } else { "-" };
    let name = format!("({na} {sign} {nb})");
    match op(o, &a, b) {
        Ok(BooleanResult::Body(r)) => (name, r.body),
        other => {
            println!("{seed} STEP {name} => {}", said(&other));
            (na, a)
        }
    }
}

fn said(r: &Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => {
            let v = topo::test_support::pinned_volume("the result", &b.body, t()).volume;
            let rest = topo::validate_pseudomanifold(&b.body, b.contacts(), t()).is_ok();
            let (vs, es, fs) = (
                b.body.vertices().count(),
                b.body.edges().count(),
                b.body.faces().count(),
            );
            format!("V{v:.7} {rest} {vs}/{es}/{fs}")
        }
        Ok(_) => "empty".into(),
        Err(BooleanError::JoinDesync { what }) => format!("JoinDesync {what}"),
        // The variant's name.
        Err(e) => {
            let e = format!("{e:?}");
            e.split([' ', '(', '{']).next().unwrap_or_default().into()
        }
    }
}

/// The scenes of seeds `FROM..TO`, each op both ways round.
fn report(scene: fn(u64, &mut Rng, &Pose) -> [Named; 2]) {
    let read = |name: &str, or: u64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let poses = poses();
    for seed in read("FROM", 5001)..read("TO", 5011) {
        let ran = std::panic::catch_unwind(|| {
            let mut r = Rng::new(seed);
            let pose = &poses[r.of(&[0, 0, 2])];
            let [(x, bx), (y, by)] = scene(seed, &mut r, pose);
            for (n, o) in [
                ("U", BooleanOp::Union),
                ("-", BooleanOp::Subtract),
                ("^", BooleanOp::Intersect),
            ] {
                println!("{seed} {x} {n} {y} => {}", said(&op(o, &bx, &by)));
                println!("{seed} {y} {n} {x} => {}", said(&op(o, &by, &bx)));
            }
        });
        if ran.is_err() {
            println!("{seed} => PANIC");
        }
    }
}

#[test]
#[ignore = "a comparison of two trees; see the module docs for its run command"]
fn slit_slabs_against_touching_lumps() {
    report(|seed, r, pose| {
        let block = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
        let mut slab = ("slab".to_string(), prism(pose, &block, (-1.0, 3.0)));
        for _ in 0..r.below(4) {
            let turn = r.of(&[(5, 1), (5, 2), (6, 1)]);
            let s = r.of(&[0.5, 1.0]);
            let void = wedge(pose, turn, s, r.of(&SPANS));
            slab = grown(seed, BooleanOp::Subtract, slab, &void);
        }
        let (d, w) = (r.below(8), 1 + r.below(3));
        let (gap, w2) = (1 + r.below(3), 1 + r.below(2));
        let span = r.of(&SPANS);
        let other = if r.below(2) == 0 { span } else { r.of(&SPANS) };
        let mut lumps = grown(
            seed,
            BooleanOp::Union,
            wedge(pose, (d, w), 0.8, span),
            &wedge(pose, (d + w + gap, w2), 0.6, other),
        );
        if r.below(4) == 0 {
            let third = wedge(pose, (r.below(8), 1), 0.7, r.of(&SPANS));
            lumps = grown(seed, BooleanOp::Union, lumps, &third);
        }
        [slab, lumps]
    });
}

#[test]
#[ignore = "a comparison of two trees; see the module docs for its run command"]
fn lumps_against_flush_slabs() {
    report(|seed, r, pose| {
        let grow = |r: &mut Rng, mut body: Named, n: usize| {
            for _ in 0..n {
                let next = spike(r, pose);
                let o = r.of(&[BooleanOp::Subtract, BooleanOp::Union]);
                body = grown(seed, o, body, &next);
            }
            body
        };
        let first = if r.below(3) == 0 {
            flush(r, pose)
        } else {
            spike(r, pose)
        };
        let n = 1 + r.below(3);
        let x = grow(r, first, n);
        let first = flush(r, pose);
        let n = r.of(&[0, 0, 1, 2]);
        [x, grow(r, first, n)]
    });
}

#[test]
#[ignore = "a comparison of two trees; see the module docs for its run command"]
fn slit_slabs_against_slit_slabs() {
    report(|seed, r, pose| {
        // The slab under the line's plane or over it, less a wedge or two.
        let slit = |r: &mut Rng, over: bool| {
            let (from, to) = if over { (1.0, 2.5) } else { (-0.5, 1.0) };
            let block = [(-1.0, from), (5.0, from), (5.0, to), (-1.0, to)];
            let name = if over { "over" } else { "under" };
            let mut slab = (name.to_string(), prism(pose, &block, (-1.0, 3.0)));
            for _ in 0..1 + r.below(2) {
                let (a, w) = r.of(&[(5, 1), (5, 2), (6, 1)]);
                let turn = (if over { a + 4 } else { a }, w);
                let void = wedge(pose, turn, 0.5, r.of(&SPANS));
                slab = grown(seed, BooleanOp::Subtract, slab, &void);
            }
            slab
        };
        let mut first = slit(r, false);
        if r.below(2) == 0 {
            let lump = wedge(pose, (r.below(8), 1), 0.6, r.of(&SPANS));
            first = grown(seed, BooleanOp::Union, first, &lump);
        }
        [first, slit(r, true)]
    });
}

#[test]
#[ignore = "a comparison of two trees; see the module docs for its run command"]
fn slits_against_ends_and_crossings() {
    report(|seed, r, pose| {
        let block = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
        let mut slab = ("slab".to_string(), prism(pose, &block, (-1.0, 3.0)));
        // One slit, or two that meet at `x = 1`.
        let slits: &[(f64, f64)] = r.of(&[
            &[(0.0, 2.0)][..],
            &[(0.0, 1.0), (1.0, 2.0)][..],
            &[(0.0, 1.0), (1.0, 1.5)][..],
        ]);
        for &x in slits {
            let turn = r.of(&[(5, 1), (5, 2), (6, 1)]);
            slab = grown(seed, BooleanOp::Subtract, slab, &wedge(pose, turn, 0.5, x));
        }
        // Two lumps touching along the line over `x`.
        let pair = |r: &mut Rng, s: f64, x: (f64, f64)| {
            let (d, w) = (r.below(8), 1 + r.below(2));
            let second = (d + w + 1 + r.below(3), 1 + r.below(2));
            grown(
                seed,
                BooleanOp::Union,
                wedge(pose, (d, w), s, x),
                &wedge(pose, second, 0.75 * s, x),
            )
        };
        let lumps = match r.below(3) {
            // Both ends inside, or one, or neither.
            0 => {
                let x = r.of(&[
                    (0.5, 1.5),
                    (0.25, 0.75),
                    (0.5, 2.5),
                    (-0.5, 1.5),
                    (0.5, 1.0),
                ]);
                pair(r, 0.8, x)
            }
            // Two pairs, an end inside each half.
            1 => {
                let first = pair(r, 0.4, (-0.5, 0.5));
                let second = pair(r, 0.4, (1.25, 2.5));
                grown(seed, BooleanOp::Union, first, &second)
            }
            // A pair along the line, or none, and two touching along a
            // line square across it at `c`.
            _ => {
                let c = r.of(&[0.5, 1.0, 1.5]);
                let (a, w) = (r.below(8), 1 + r.below(2));
                let across = |(a, w): (usize, usize), s: f64| {
                    let (p, q) = (DIRS[a % 8], DIRS[(a + w) % 8]);
                    let at = |d: (f64, f64)| (2.0 + s * d.0, 1.0 + s * d.1);
                    // A quarter turn about the upright through `(c, 2)`.
                    let turned = |[x, y, z]: [f64; 3]| pose.at([c - (y - 2.0), 2.0 + (x - c), z]);
                    (
                        format!("x{a}+{w}*{s}@{c}"),
                        prism_at(turned, &[(2.0, 1.0), at(p), at(q)], (c - 1.0, c + 1.0)),
                    )
                };
                let lumps = grown(
                    seed,
                    BooleanOp::Union,
                    across((a, w), 0.4),
                    &across((a + w + 1 + r.below(3), 1), 0.3),
                );
                if r.below(2) == 0 {
                    let along = pair(r, 0.4, (c, 2.5));
                    grown(seed, BooleanOp::Union, lumps, &along)
                } else {
                    lumps
                }
            }
        };
        [slab, lumps]
    });
}

/// Two lumps touching along the ruling at `foot` whose unit direction is
/// `along`, their corners in nine directions about it from `out`, the
/// wall's normal there: none of the nine is that normal or its opposite.
fn along_a_ruling(
    seed: u64,
    r: &mut Rng,
    (foot, along, out): (Point3<f64>, Vec3<f64>, Vec3<f64>),
) -> Named {
    let side = along.cross(out);
    let corner = |k: usize, s: f64| {
        let turn = 0.3 + f64::from(u32::try_from(k % 9).unwrap()) * std::f64::consts::TAU / 9.0;
        let (sin, cos) = geom_core::Real::sin_cos(turn);
        (s * cos, s * sin)
    };
    let lump = |(a, w): (usize, usize), s: f64, z: (f64, f64)| {
        let profile = [(0.0, 0.0), corner(a, s), corner(a + w, s)];
        (
            format!("w{a}+{w}*{s}[{},{}]", z.0, z.1),
            prism_at(
                |[z, x, y]| foot + along * z + out * x + side * y,
                &profile,
                z,
            ),
        )
    };
    let z = r.of(&[(0.5, 1.5), (1.0, 2.5), (1.0, 4.0)]);
    let (a, w) = (r.below(9), 1 + r.below(3));
    let first = lump((a, w), 0.4, z);
    let second = lump((a + w + 1 + r.below(3), 1), 0.35, z);
    grown(seed, BooleanOp::Union, first, &second)
}

#[test]
#[ignore = "a comparison of two trees; see the module docs for its run command"]
fn lumps_along_a_drums_ruling() {
    report(|seed, r, _| {
        let drum = topo::test_support::seamless_drum::<f64>(1.0, 3.0, t());
        let drum = topo::test_support::finished("a drum", drum, t());
        let (sin, cos) = geom_core::Real::sin_cos(0.9_f64);
        let ruling = (
            Point3::new(cos, sin, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(cos, sin, 0.0),
        );
        [("drum".to_string(), drum), along_a_ruling(seed, r, ruling)]
    });
}
