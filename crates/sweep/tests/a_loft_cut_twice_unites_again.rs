//! A loft cut at two heights unites again from its three pieces, in every
//! order, in one n-ary union and two at a time: the two end pieces are on the
//! same walls and share no point.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanResult, NaryEnd, NaryMember, NaryOp, SweepStrategy};

fn tol() -> Tol {
    Tol::witness()
}

/// A loft of the square of half-side one, scaled by `widths` and turned by
/// `turn` a section, at the heights 0, 1 and 2.
#[derive(Clone, Copy)]
struct Shape {
    widths: [f64; 3],
    turn: f64,
}

const BARREL: Shape = Shape {
    widths: [1.0, 1.2, 1.0],
    turn: 0.0,
};
const TWIST: Shape = Shape {
    widths: [1.0; 3],
    turn: 0.2,
};

impl Shape {
    /// Where each section takes the square's unit, as a complex number.
    fn section(self, i: usize) -> (f64, f64) {
        let (s, c) = (self.turn * i as f64).sin_cos();
        (self.widths[i] * c, self.widths[i] * s)
    }

    fn loft(self) -> AtRestBody<f64> {
        let sections = [0, 1, 2].map(|i| {
            let (c, s) = self.section(i);
            let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, y): (f64, f64)| (Point2::new(x * c - y * s, x * s + y * c), 0.0));
            vec![bulge_loop(corners.to_vec())]
        });
        let stack = stacked_at(&[0.0, 1.0, 2.0]);
        let order = sweep::LoftMatch::InOrder;
        let loft = sweep::loft_body::<f64>(&sections, &stack, &order, 2, tol()).unwrap();
        finished("loft", loft.body.into_body(), tol())
    }

    /// The quadratic through the three sections at the height `z`, and its
    /// slope.
    fn at(self, z: f64) -> ((f64, f64), (f64, f64)) {
        let weights = [
            (0.5 * (z - 1.0) * (z - 2.0), z - 1.5),
            (z * (2.0 - z), 2.0 - 2.0 * z),
            (0.5 * z * (z - 1.0), z - 0.5),
        ];
        let mut sum = ((0.0, 0.0), (0.0, 0.0));
        for (i, (w, d)) in weights.into_iter().enumerate() {
            let (x, y) = self.section(i);
            sum.0 = (sum.0.0 + w * x, sum.0.1 + w * y);
            sum.1 = (sum.1.0 + d * x, sum.1.1 + d * y);
        }
        sum
    }

    /// The volume and the area of the part between two heights, integrated
    /// from the sections alone.
    fn measures(self, lo: f64, hi: f64) -> (f64, f64) {
        let face = |z| {
            let ((x, y), _) = self.at(z);
            4.0 * (x * x + y * y)
        };
        // One wall: the side (u, −1) of the square, u from −1 to 1.
        let wall = |z| {
            let ((x, y), (dx, dy)) = self.at(z);
            simpson(-1.0, 1.0, |u| {
                let up = (dx * u + dy, dy * u - dx);
                (x * x + y * y + (x * up.1 - y * up.0).powi(2)).sqrt()
            })
        };
        let area = face(lo) + face(hi) + 4.0 * simpson(lo, hi, wall);
        (simpson(lo, hi, face), area)
    }
}

fn simpson(lo: f64, hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    let n = 200;
    let h = (hi - lo) / f64::from(n);
    let at = |i: i32| f(lo + h * f64::from(i));
    let inner: f64 = (1..n)
        .map(|i| at(i) * if i % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    h / 3.0 * (at(0) + inner + at(n))
}

/// The part of `loft` between two heights.
fn between(loft: &AtRestBody<f64>, lo: f64, hi: f64) -> AtRestBody<f64> {
    let slab = brick::<f64>((-5.0, 5.0), (-5.0, 5.0), (lo, hi), tol());
    match topo::intersect(loft, &finished("slab", slab, tol()), tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{other:?}"),
    }
}

fn nary(members: &[&AtRestBody<f64>]) -> Result<AtRestBody<f64>, NaryEnd> {
    let members: Vec<NaryMember<f64>> = (members.iter().zip(0u32..))
        .map(|(&body, rank)| NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol());
    match run.end {
        NaryEnd::Built => Ok(run.steps.into_iter().last().unwrap().body.body),
        refused => Err(refused),
    }
}

/// Prints `got` beside the solid it should be: `want` its volume and area.
fn show(what: &str, got: Result<AtRestBody<f64>, String>, want: (f64, f64)) {
    let at = std::time::Instant::now();
    match got {
        Ok(b) => {
            let p = topo::test_support::pinned_volume("u", &b, tol());
            let measured = at.elapsed();
            let mesh =
                mesh::tessellate(&b, 1e-2, tol()).map(|m| mesh::validate::check_mesh(&m).is_ok());
            println!(
                "ROW {what}: {}f {}e {}v dv {:e} pad {:e} da {:e} pad {:e} mesh {mesh:?} measured {measured:?} meshed {:?}",
                b.faces().count(),
                b.edges().count(),
                b.vertices().count(),
                p.volume - want.0,
                p.volume_pad,
                p.surface_area - want.1,
                p.area_pad,
                at.elapsed() - measured,
            );
        }
        Err(e) => println!("ROW {what}: {}", e.chars().take(700).collect::<String>()),
    }
}

fn timed(what: &str, run: impl FnOnce() -> Result<AtRestBody<f64>, String>, want: (f64, f64)) {
    let at = std::time::Instant::now();
    let got = run();
    println!("ROW {what}: took {:?}", at.elapsed());
    show(what, got, want);
}

fn orders(shape: Shape, (lo, hi): (f64, f64), order: [usize; 3]) {
    let at = std::time::Instant::now();
    let loft = shape.loft();
    let p = [
        between(&loft, -5.0, lo),
        between(&loft, lo, hi),
        between(&loft, hi, 5.0),
    ];
    println!("ROW cut: took {:?}", at.elapsed());
    timed(
        &format!("{:?} {lo}..{hi} {order:?}", shape.widths),
        || nary(&order.map(|i| &p[i])).map_err(|e| format!("{e:?}")),
        shape.measures(0.0, 2.0),
    );
}

fn ends(shape: Shape, gap: f64) {
    let loft = shape.loft();
    let hi = 0.7 + gap * tol().eps();
    let (low, high) = (between(&loft, -5.0, 0.7), between(&loft, hi, 5.0));
    let ((v, a), (w, b)) = (shape.measures(0.0, 0.7), shape.measures(hi, 2.0));
    let want = if gap < 1.0 {
        shape.measures(0.0, 2.0)
    } else {
        (v + w, a + b)
    };
    for (way, x, y) in [("up", &low, &high), ("down", &high, &low)] {
        let name = format!("{:?} gap {gap} {way}", shape.widths);
        timed(
            &name,
            || match topo::union(x, y, tol()) {
                Ok(BooleanResult::Body(b)) => Ok(b.body),
                other => Err(format!("{other:?}")),
            },
            want,
        );
        timed(
            &format!("{name} n-ary"),
            || nary(&[x, y]).map_err(|e| format!("{e:?}")),
            want,
        );
    }
}

fn whole(shape: Shape) {
    timed("whole", || Ok(shape.loft()), shape.measures(0.0, 2.0));
}

/// Where a union of three spends its time: the cuts, each pair, and the
/// second step of the fold.
fn stages(shape: Shape) {
    let clock =
        |what: &str, from: std::time::Instant| println!("ROW STAGE {what}: {:?}", from.elapsed());
    let at = std::time::Instant::now();
    let loft = shape.loft();
    clock("loft", at);
    let mut p = Vec::new();
    for (lo, hi) in [(-5.0, 0.6), (0.6, 1.3), (1.3, 5.0)] {
        let at = std::time::Instant::now();
        p.push(between(&loft, lo, hi));
        clock(&format!("cut {lo}..{hi}"), at);
    }
    let join = |what: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>| {
        let at = std::time::Instant::now();
        let got = topo::union(x, y, tol());
        clock(what, at);
        match got {
            Ok(BooleanResult::Body(b)) => b.body,
            other => panic!("{what}: {other:?}"),
        }
    };
    let low = join("0 and 1", &p[0], &p[1]);
    join("1 and 2", &p[1], &p[2]);
    let ends = join("0 and 2", &p[0], &p[2]);
    join("01 and 2", &low, &p[2]);
    let last = join("02 and 1", &ends, &p[1]);
    let at = std::time::Instant::now();
    let again = AtRestBody::into_body(last);
    let again = finished("again", again, tol());
    clock("finish of the whole", at);
    drop(again);
    let at = std::time::Instant::now();
    nary(&[&p[0], &p[1], &p[2]]).unwrap();
    clock("n-ary 0 1 2", at);
}

macro_rules! rows {
    ($($name:ident: $run:expr;)*) => { $(#[test] fn $name() { $run; })* };
}

const CUTS: (f64, f64) = (0.6, 1.3);
fn wide(gap: f64) -> (f64, f64) {
    (0.7, 0.7 + gap * tol().eps())
}

rows! {
    whole_barrel: whole(BARREL);
    whole_twist: whole(TWIST);
    stages_barrel: stages(BARREL);
    order_barrel_012: orders(BARREL, CUTS, [0, 1, 2]);
    order_barrel_021: orders(BARREL, CUTS, [0, 2, 1]);
    order_barrel_102: orders(BARREL, CUTS, [1, 0, 2]);
    order_barrel_120: orders(BARREL, CUTS, [1, 2, 0]);
    order_barrel_201: orders(BARREL, CUTS, [2, 0, 1]);
    order_barrel_210: orders(BARREL, CUTS, [2, 1, 0]);
    order_twist_012: orders(TWIST, CUTS, [0, 1, 2]);
    order_twist_021: orders(TWIST, CUTS, [0, 2, 1]);
    order_twist_102: orders(TWIST, CUTS, [1, 0, 2]);
    order_twist_120: orders(TWIST, CUTS, [1, 2, 0]);
    order_twist_201: orders(TWIST, CUTS, [2, 0, 1]);
    order_twist_210: orders(TWIST, CUTS, [2, 1, 0]);
    gap_barrel_0: ends(BARREL, 0.0);
    gap_barrel_03: ends(BARREL, 0.3);
    gap_barrel_05: ends(BARREL, 0.5);
    gap_barrel_09: ends(BARREL, 0.9);
    gap_barrel_11: ends(BARREL, 1.1);
    gap_barrel_3: ends(BARREL, 3.0);
    gap_barrel_9: ends(BARREL, 9.0);
    gap_barrel_110: ends(BARREL, 11.0);
    gap_barrel_30: ends(BARREL, 30.0);
    gap_twist_0: ends(TWIST, 0.0);
    gap_twist_03: ends(TWIST, 0.3);
    gap_twist_05: ends(TWIST, 0.5);
    gap_twist_09: ends(TWIST, 0.9);
    gap_twist_11: ends(TWIST, 1.1);
    gap_twist_3: ends(TWIST, 3.0);
    gap_twist_9: ends(TWIST, 9.0);
    gap_twist_110: ends(TWIST, 11.0);
    gap_twist_30: ends(TWIST, 30.0);
    middle_barrel_30_021: orders(BARREL, wide(30.0), [0, 2, 1]);
    middle_barrel_30_012: orders(BARREL, wide(30.0), [0, 1, 2]);
    middle_barrel_100_021: orders(BARREL, wide(100.0), [0, 2, 1]);
    middle_barrel_1000_021: orders(BARREL, wide(1000.0), [0, 2, 1]);
    middle_twist_30_021: orders(TWIST, wide(30.0), [0, 2, 1]);
    middle_twist_100_021: orders(TWIST, wide(100.0), [0, 2, 1]);
    middle_twist_1000_021: orders(TWIST, wide(1000.0), [0, 2, 1]);
}
