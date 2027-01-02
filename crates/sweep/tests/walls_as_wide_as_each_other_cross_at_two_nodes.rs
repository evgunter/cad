//! **Posts of one circle leaned different ways combine** where they pass
//! through each other: an upright one and a leaned one, and two leaned ones. As
//! wide as each other across the plane that holds both axes, their walls cross
//! in two plane curves through two points where they touch.
//!
//! The oracle is the common area of two discs, integrated over the height.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{OPS, combine, encloses, four, same};
use crate::a_plane_splits_a_leaned_wall::{tol, volume};
use crate::a_round_wall_clear_of_a_leaned_one_combines::{Loop, slab, solid};
use crate::common::germ_pair::{cyl, spin};
use geom_core::{Interval, Vec3};
use topo::BooleanError;

/// The unit circle about `(x, y)` as two arcs, its seams at `turn`.
fn disc(x: f64, y: f64, turn: f64) -> Loop {
    let (s, c) = turn.sin_cos();
    vec![(x + c, y + s, 1.0), (x - c, y - s, 1.0)]
}

/// The unit circle of the plane `z = 0`, carried along `(lean, 1)` from the
/// height `lo` to 2: its body, and the slab that it bores.
fn posts<T: geom_core::Decide + topo::AtRestPolicy>(
    lean: [f64; 2],
    turn: f64,
    lo: f64,
) -> [std::sync::Arc<T::Finished>; 2] {
    let circle = disc(lean[0] * lo, lean[1] * lo, turn);
    let v = [lean[0] * (2.0 - lo), lean[1] * (2.0 - lo), 2.0 - lo];
    let around = slab()
        .into_iter()
        .map(|(x, y, b)| (x + lean[0] * lo, y + lean[1] * lo, b))
        .collect();
    [
        solid::<T>(core::slice::from_ref(&circle), lo, v),
        solid::<T>(&[around, circle], lo, v),
    ]
}

/// What the two unit discs `apart · |z|` apart at each height share, from `lo`
/// to 2: Simpson's rule either side of `z = 0`.
fn shared(apart: f64, lo: f64) -> f64 {
    let lens = |z: f64| {
        let half = 0.5 * apart * z.abs();
        2.0 * (half.acos() - half * (1.0 - half * half).sqrt())
    };
    let over = |from: f64, to: f64| {
        let n = 400;
        let h = (to - from) / f64::from(n);
        let weight = |k| match k {
            0 => 1.0,
            k if k == n => 1.0,
            k if k % 2 == 1 => 4.0,
            _ => 2.0,
        };
        (0..=n)
            .map(|k| weight(k) * lens(from + h * f64::from(k)))
            .sum::<f64>()
            * h
            / 3.0
    };
    over(lo, 0.0) + over(0.0, 2.0)
}

/// The two leans of each pair: one of them upright, along an axis of the drawing
/// and off it, then two leaned.
const LEANS: [[[f64; 2]; 2]; 4] = [
    [[0.0, 0.0], [0.5, 0.0]],
    [[0.0, 0.0], [0.3, 0.4]],
    [[-0.3, 0.2], [0.5, 0.1]],
    [[0.2, 0.0], [0.7, 0.0]],
];

/// **Two posts through one circle, and a post in the other's bore, combine in
/// all four ways**, in either order, no seam through a node.
///
/// Mutant, red: the section's second curve taken as the first's mirror in the
/// axes, as it is for round walls.
#[test]
fn posts_of_one_circle_leaned_apart_combine() {
    let lo = -1.5;
    let whole = PI * (2.0 - lo);
    for [one, two] in LEANS {
        for (t1, t2) in [(0.7, 1.1), (0.2, 2.0)] {
            let what = format!("{one:?} and {two:?}, seams at {t1} and {t2}");
            let ([a, bored], [b, _]) = (posts::<f64>(one, t1, lo), posts::<f64>(two, t2, lo));
            let both = shared(f64::hypot(one[0] - two[0], one[1] - two[1]), lo);
            for (which, x, y, common) in [
                ("post, post", &a, &b, both),
                ("the other way", &b, &a, both),
                ("the bore, post", &bored, &b, whole - both),
            ] {
                let of = volume("an operand", x).0;
                let want = [of + whole - common, common, of - common, whole - common];
                for (op, (got, want)) in four(&what, x, y).iter().zip(want).enumerate() {
                    let what = format!("{what}: {which}, {}", OPS[op]);
                    same(&what, got.volume, (want, 1e-10));
                }
            }
        }
    }
}

/// **At the enclosure scalar the results hold the ones at `f64`**, from ε 1e-9
/// up. *Not yet*: under it a check of where a seam or a rim crosses the section
/// may read wider than the band, and refuses by name; at the least ε every pair
/// here does:
/// `work/lathe/equally-wide-leaned-posts-refuse-at-interval-under-1e-9.md`.
#[test]
fn posts_of_one_circle_combine_at_the_enclosure_scalar() {
    for [one, two] in LEANS {
        let at = four(
            "at f64",
            &posts::<f64>(one, 0.7, -1.5)[0],
            &posts::<f64>(two, 1.1, -1.5)[0],
        );
        let (a, b) = (
            &posts::<Interval>(one, 0.7, -1.5)[0],
            &posts::<Interval>(two, 1.1, -1.5)[0],
        );
        for (op, at) in at.iter().enumerate() {
            let what = format!("{one:?} and {two:?}, {}", OPS[op]);
            match combine(op, a, b) {
                Ok(wide) if tol().eps() > 2e-12 => encloses(&what, &wide, at),
                Err(BooleanError::CrossingInsertion { .. }) if tol().eps() < 1e-9 => {}
                other => panic!("{what}: {other:?}"),
            }
        }
    }
}

/// **A seam through a node builds too**: the first post's alone, and both, each
/// seam splitting its wall in two at the node, so that the arcs leave it
/// between other pairs of faces.
///
/// Mutants, each red: an edge that crosses an elliptic wall read against its
/// quadric, not the section's two planes; and one pair's rays told from
/// another's by which way they lean, as rays square to each other can be.
#[test]
fn a_seam_through_a_node_builds() {
    let lo = -1.5;
    let whole = PI * (2.0 - lo);
    for [one, two] in LEANS {
        // The nodes stand on the drawn circle, square to the way that the
        // posts part.
        let node = f64::atan2(two[1] - one[1], two[0] - one[0]) + 0.5 * PI;
        let common = shared(f64::hypot(one[0] - two[0], one[1] - two[1]), lo);
        let want = [2.0 * whole - common, common, whole - common, whole - common];
        for turn in [0.3, node] {
            let what = format!("{one:?} and {two:?}, seams at {node} and {turn}");
            let ([a, _], [b, _]) = (posts::<f64>(one, node, lo), posts::<f64>(two, turn, lo));
            for (op, (got, want)) in four(&what, &a, &b).iter().zip(want).enumerate() {
                same(&format!("{what}, {}", OPS[op]), got.volume, (want, 1e-10));
            }
        }
    }
}

/// **A post that stops short of the nodes combines**, the other's seam through
/// one: the seam crosses both planes of the section there, past the end of the
/// short post, where the section lists no node.
#[test]
fn a_post_short_of_the_nodes_combines() {
    let (lo, short) = (-1.5, 0.5);
    for [one, two] in LEANS {
        let node = f64::atan2(two[1] - one[1], two[0] - one[0]) + 0.5 * PI;
        let common = shared(f64::hypot(one[0] - two[0], one[1] - two[1]), short);
        let (of, whole) = (PI * (2.0 - lo), PI * (2.0 - short));
        let want = [of + whole - common, common, of - common, whole - common];
        let ([a, _], [b, _]) = (posts::<f64>(one, node, lo), posts::<f64>(two, 1.1, short));
        let what = format!("{one:?} and {two:?}, a seam at {node}");
        for (op, (got, want)) in four(&what, &a, &b).iter().zip(want).enumerate() {
            same(&format!("{what}, {}", OPS[op]), got.volume, (want, 1e-10));
        }
    }
}

/// **Posts that end in their circle refuse by name, as round rods mitred
/// together do.** *Not yet*: both rims run along one of the two curves through
/// the nodes, where the caps are one plane:
/// `work/tang/posts-that-share-their-foots-curve-refuse-at-its-nodes.md`.
#[test]
fn posts_that_stand_on_one_circle_refuse() {
    let tol = tol();
    // Two unit rods 0.4 rad either side of upright, above the plane that
    // bisects their axes, which cuts both in one ellipse.
    let mitred = |side: f64, turn: f64| {
        let rod = spin(&cyl(1.0, 4.0), Vec3::unit_z(), turn);
        let rod = spin(&rod, Vec3::unit_y(), side * 0.4);
        let above = topo::test_support::brick((-9.0, 9.0), (-9.0, 9.0), (0.0, 2.0), tol);
        let [rod, above] =
            [rod, above].map(|b| sweep::test_support::finished("an operand", b, tol));
        topo::intersect(&rod, &above, tol)
            .unwrap()
            .body()
            .unwrap()
            .body
            .clone()
    };
    let mut pairs = vec![(
        "round".to_string(),
        std::sync::Arc::new(mitred(1.0, 0.7)),
        std::sync::Arc::new(mitred(-1.0, 1.1)),
    )];
    for [one, two] in LEANS {
        let ([a, _], [b, _]) = (posts::<f64>(one, 0.7, 0.0), posts::<f64>(two, 1.1, 0.0));
        pairs.push((format!("{one:?} and {two:?}"), a, b));
    }
    for (what, a, b) in &pairs {
        for (op, name) in OPS.iter().enumerate() {
            let got = combine(op, a, b);
            assert!(
                matches!(got, Err(BooleanError::NodeUnbuilt { .. })),
                "{what}, {name}: {got:?}"
            );
        }
    }
}
