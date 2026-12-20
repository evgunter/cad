//! Review probe (PR 9639): `CertifiedEnclosure::door_bracket` at `Sym<Interval>`
//! encloses every member of the family. Each shape is rebuilt at dense
//! point members (zero-width `Interval`, outside any bracket), and the
//! member's point enclosure must meet the box's door bracket.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session_rules;
use geom_core::{Bounds, CertifiedEnclosure, Interval, ParamSymbol, Real, Sym, SymBudget, SymRules};

type S = Sym<Interval>;

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

fn lit(v: f64) -> S {
    Sym::from_f64(v)
}

fn param(name: &str, lo: f64, hi: f64) -> S {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn point(v: f64) -> S {
    Sym::from_f64(v)
}

type Shape = fn(S, S) -> S;

/// Dense member check of one shape over x in [xl, xh], y in [yl, yh].
fn check(name: &str, f: Shape, (xl, xh): (f64, f64), (yl, yh): (f64, f64)) -> (bool, f64) {
    let (b, v) = with_session_rules(budget(), SymRules::shipped(), || {
        let s = f(param("x", xl, xh), param("y", yl, yh));
        (s.door_bracket(), s.value())
    })
    .0;
    let Some(b) = b else {
        println!("{name}: no door bracket (value {v:?}); the value's own read stands");
        return (true, 0.0);
    };
    const N: usize = 400;
    let mut worst: f64 = f64::INFINITY;
    for i in 0..=N {
        for j in 0..=N {
            let x = xl + (xh - xl) * (i as f64) / (N as f64);
            let y = yl + (yh - yl) * (j as f64) / (N as f64);
            let m = f(point(x), point(y)).value();
            // slack: how far inside the bracket the member's enclosure reaches
            let slack = (m.hi() - b.0).min(b.1 - m.lo());
            worst = worst.min(slack);
            if m.hi() < b.0 || m.lo() > b.1 {
                println!("{name}: member x={x} y={y} reads {m:?} outside the door bracket {b:?}");
                return (false, slack);
            }
        }
    }
    println!(
        "{name}: bracket {b:?} (value {v:?}), width {:.3e} vs value {:.3e}; worst slack {worst:.3e}",
        b.1 - b.0,
        v.hi() - v.lo()
    );
    (true, worst)
}

#[test]
fn review_door_bracket_holds_every_member() {
    let shapes: &[(&str, Shape, (f64, f64), (f64, f64))] = &[
        ("product of two moving coords", |x, y| x * y - x, (0.9, 1.1), (-0.5, 0.5)),
        ("product wide", |x, y| x * y + x * x - y * x * lit(3.0), (-0.5, 0.5), (0.5, 1.5)),
        (
            "rotation of a moving point",
            |x, y| {
                let (s, c) = Real::sin_cos(y);
                (lit(1.0) + x) * c - (lit(0.5) - x) * s - (lit(1.0) + x)
            },
            (-0.5, 0.5),
            (0.3 - 0.5, 0.3 + 0.5),
        ),
        ("division", |x, y| (x + lit(1.0)) / (y + lit(2.0)) - x * lit(0.5), (-0.5, 0.5), (-0.5, 0.5)),
        ("root", |x, y| (x * x + y * y + lit(0.01)).sqrt() - x, (-0.5, 0.5), (-0.5, 0.5)),
        ("root, radicand clear of zero", |x, y| (x * x + y * y + lit(1.0)).sqrt() - x, (-0.5, 0.5), (-0.5, 0.5)),
        ("curvature at a fold", |x, _y| x * x, (-0.5, 0.5), (0.0, 0.0)),
        (
            "chart coordinate shape",
            |x, y| {
                // (p - origin)·u for a point and origin both carrying x, u rotated by y
                let (s, c) = Real::sin_cos(y);
                let (px, py) = (lit(2.0) + x * lit(1.3), x * x);
                let (ox, oy) = (x, lit(0.1) - x);
                (px - ox) * c + (py - oy) * s
            },
            (-0.5, 0.5),
            (0.7, 0.9),
        ),
    ];
    let mut bad = Vec::new();
    for (name, f, xs, ys) in shapes {
        if !check(name, *f, *xs, *ys).0 {
            bad.push(*name);
        }
    }
    assert!(bad.is_empty(), "members outside the door bracket: {bad:?}");
}

/// After a bracket moves within one session, `door_bracket` meets a value
/// made over the old bracket with an expression read over the new one: the
/// result takes one end from each box (as `read::meet`'s own doc says), so
/// it is an enclosure over neither. The read door guards this for a Zero
/// (`settled`); `bracket` has no such guard.
#[test]
fn review_door_bracket_across_a_moved_bracket() {
    let (out, _) = with_session_rules(budget(), SymRules::shipped(), || {
        let x = param("x", 0.0, 1.0);
        let _moved = param("x", -1.0, 0.5);
        (x.door_bracket(), x.value())
    });
    let (b, v) = out;
    println!("value {v:?}; door bracket after the move {b:?}");
    let b = b.expect("the door opens");
    let new_member = -1.0;
    let old_member = 1.0;
    assert!(
        b.0 <= new_member && old_member <= b.1,
        "door bracket {b:?} holds neither the new box's member {new_member} nor the old box's {old_member}"
    );
}
