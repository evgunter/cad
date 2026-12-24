//! **Each search of a Boolean names the candidates that stand in it**
//! ([`geom_core::k_stats::read_candidate`]): small operands, with the
//! names their searches leave written out. A candidate that an operation
//! builds from, and whose search answers it clear, would leave a drive's
//! leaf nothing to tell it from a witness that builds otherwise.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::k_stats::{Bracket, MarkItem};
use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::{
    ball_poled_z, brick, corners, extruded, finished, prism_on, sketch_from_axes,
};
use topo::{AtRestBody, BooleanOp};

fn tol() -> Tol {
    Tol::witness()
}

type Range = (f64, f64);

const UNIT: Range = (0.0, 1.0);

fn block(x: Range, y: Range, z: Range) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn ball(r: f64, at: (f64, f64, f64)) -> AtRestBody<f64> {
    let at = Vec3::new(at.0, at.1, at.2);
    finished("a ball", ball_poled_z(r, at, tol()), tol())
}

/// A triangular prism along `y`, its ridge down at `(0.5, z)`.
fn tent(z: f64, y: Range) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(0.0, y.1, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let sides = corners(&[(0.5, z), (0.8, z + 0.5), (0.2, z + 0.5)]);
    finished("a tent", prism_on(plane, sides, y.1 - y.0, tol()), tol())
}

/// A rod of radius `0.5` through the origin, three long, along `x` or `z`.
fn rod(along_x: bool) -> AtRestBody<f64> {
    let (at, u, v) = if along_x {
        ((-1.5, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
    } else {
        ((0.0, 0.0, -1.5), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
    };
    let plane = sketch_from_axes(
        Point3::new(at.0, at.1, at.2),
        Vec3::new(u.0, u.1, u.2),
        Vec3::new(v.0, v.1, v.2),
        tol(),
    );
    let circle = crate::line_contact_support::circle((0.0, 0.0), 0.5, 0.3);
    finished("a rod", extruded(plane, vec![circle], 3.0, tol()), tol())
}

/// The candidates that `run` leaves standing, by search, in the order
/// read.
fn standing(run: impl FnOnce()) -> BTreeMap<&'static str, Vec<[u32; 2]>> {
    let bracket = Bracket::open();
    run();
    let mut out: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for mark in bracket.finish().marks {
        if let MarkItem::Stands(pair) = mark.item {
            out.entry(mark.site.name).or_default().push(pair);
        }
    }
    out
}

#[test]
fn print_what_stands() {
    let base = block(UNIT, UNIT, UNIT);
    let rows = [
        (
            "on top",
            &base,
            block((0.25, 0.75), (0.25, 0.75), (1.0, 2.0)),
        ),
        (
            "across",
            &base,
            block((-1.0, 2.0), (0.25, 0.75), (0.5, 2.0)),
        ),
        ("far", &base, block((5.0, 6.0), UNIT, UNIT)),
        (
            "inside",
            &base,
            block((0.25, 0.75), (0.25, 0.75), (0.25, 0.75)),
        ),
        ("ball on", &base, ball(0.5, (0.5, 0.5, 1.5))),
        ("ball in", &base, ball(0.25, (0.5, 0.5, 1.0))),
        ("tent in", &base, tent(1.0, (0.25, 0.75))),
        ("tent over", &base, tent(1.0, (-0.25, 1.25))),
        ("rods", &rod(true), rod(false)),
    ];
    for (label, a, b) in &rows {
        for op in [BooleanOp::Union, BooleanOp::Subtract] {
            let mut said = String::new();
            let names = standing(|| {
                said = match op {
                    BooleanOp::Union => format!("{:?}", topo::union(a, b, tol()).err()),
                    _ => format!("{:?}", topo::subtract(a, b, tol()).err()),
                }
            });
            println!(
                "== {label} {op:?} {}: {names:?}",
                &said[..said.len().min(80)]
            );
        }
    }
}
