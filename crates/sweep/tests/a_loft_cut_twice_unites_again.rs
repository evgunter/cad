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

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn show(what: &str, got: Result<AtRestBody<f64>, String>, want: (f64, f64)) {
    match got {
        Ok(b) => {
            let p = topo::test_support::pinned_volume("u", &b, tol());
            let mesh =
                mesh::tessellate(&b, 1e-2, tol()).map(|m| mesh::validate::check_mesh(&m).is_ok());
            println!(
                "{what}: {} faces dv {:e} da {:e} mesh {mesh:?}",
                b.faces().count(),
                p.volume - want.0,
                p.surface_area - want.1
            );
        }
        Err(e) => println!("{what}: {}", e.chars().take(420).collect::<String>()),
    }
}

fn orders(name: &str, shape: Shape) {
    let loft = shape.loft();
    show(
        &format!("{name} whole"),
        Ok(between(&loft, -5.0, 5.0)),
        shape.measures(0.0, 2.0),
    );
    let p = [
        between(&loft, -5.0, 0.6),
        between(&loft, 0.6, 1.3),
        between(&loft, 1.3, 5.0),
    ];
    for order in ORDERS {
        let got = nary(&order.map(|i| &p[i])).map_err(|e| format!("{e:?}"));
        show(&format!("{name} {order:?}"), got, shape.measures(0.0, 2.0));
    }
}

fn ends(name: &str, shape: Shape) {
    let loft = shape.loft();
    let eps = tol().eps();
    for gap in [0.0, 0.3, 0.5, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, 100.0, 1e4] {
        let hi = 0.7 + gap * eps;
        let (low, high) = (between(&loft, -5.0, 0.7), between(&loft, hi, 5.0));
        let ((v, a), (w, b)) = (shape.measures(0.0, 0.7), shape.measures(hi, 2.0));
        let want = if gap < 1.0 {
            shape.measures(0.0, 2.0)
        } else {
            (v + w, a + b)
        };
        for (way, x, y) in [("up", &low, &high), ("down", &high, &low)] {
            let got = match topo::union(x, y, tol()) {
                Ok(BooleanResult::Body(b)) => Ok(b.body),
                other => Err(format!("{other:?}")),
            };
            show(&format!("{name} gap {gap} {way}"), got, want);
            show(
                &format!("{name} gap {gap} {way} n-ary"),
                nary(&[x, y]).map_err(|e| format!("{e:?}")),
                want,
            );
        }
        let middle = std::panic::catch_unwind(|| between(&loft, 0.7, hi)).ok();
        let Some(middle) = middle else {
            println!("{name} gap {gap} middle: not cut");
            continue;
        };
        for order in ORDERS {
            let p = [&low, &middle, &high];
            let got = nary(&order.map(|i| p[i])).map_err(|e| format!("{e:?}"));
            show(
                &format!("{name} middle {gap} {order:?}"),
                got,
                shape.measures(0.0, 2.0),
            );
        }
    }
}

#[test]
fn probe_orders() {
    orders("barrel", BARREL);
    orders("twist", TWIST);
}

#[test]
fn probe_ends_barrel() {
    ends("barrel", BARREL);
}

#[test]
fn probe_ends_twist() {
    ends("twist", TWIST);
}
