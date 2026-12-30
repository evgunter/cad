//! **A run past the seam of a closed spline wall is proved on the wall, and not
//! on its net's extension** ([`super::run_sheets::keep_apart`]).
//!
//! [`super::swung_axis_rows`]' C, each jaw's upper wall on a chart that closes in
//! `u`. The keel is the row `v = 0`, and its image runs from 0.6 to 1.24, past the
//! seam at 1. Over `s = u − 1` the angle between the two walls is `θ(s)`, one
//! polynomial on each side of the seam. The rest of each chart is its way back,
//! which is on no face.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::swung_axis_rows::{BETA, Cee, MANY};
use super::*;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::Tol;
use geom_core::spline::KnotVector;
use std::sync::Arc;

type P = Point3<f64>;

const W: f64 = 0.02;
/// The keel's image, from the seam.
const IMAGE: (f64, f64) = (-0.4, 0.24);
/// Where the wall's two polynomial pieces end, from the seam: past the keel.
const PIECES: (f64, f64) = (-0.45, 0.3);

/// `θ` by its coefficients in `s`, before the seam and after it: one value at
/// it.
#[derive(Clone, Copy, Debug)]
struct Angle([[f64; 5]; 2]);

/// The blossom of the quartic of coefficients `c` at `at`.
fn blossom(c: [f64; 5], at: [f64; 4]) -> f64 {
    // The elementary symmetric functions of `at`.
    let mut e = [1.0, 0.0, 0.0, 0.0, 0.0];
    for x in at {
        for k in (1..5).rev() {
            e[k] += x * e[k - 1];
        }
    }
    (0..5)
        .map(|k| c[k] * e[k] / [1.0, 4.0, 6.0, 4.0, 1.0][k])
        .sum()
}

impl Angle {
    fn length() -> f64 {
        5e4 * Tol::witness().eps()
    }

    /// The upper wall of the jaw on `side`.
    fn wall(self, side: f64) -> Surface<f64> {
        let along = |s: f64| Self::length() * (s - IMAGE.0) / (IMAGE.1 - IMAGE.0);
        let rows = |x: f64, theta: f64| {
            let y = if side < 0.0 {
                [0.0, -theta / 2.0, -2.0 * W]
            } else {
                [0.0, BETA * theta / 2.0, 2.0 * BETA * W]
            };
            [0, 1, 2].map(|k| P::new(x, y[k], 0.5 * k as f64))
        };
        let piece = |c: [f64; 5], (from, to): (f64, f64)| {
            (0..5).map(move |i| {
                let at = core::array::from_fn(|j| if j < i { to } else { from });
                rows(along(at.iter().sum::<f64>() / 4.0), blossom(c, at))
            })
        };
        let [before, after] = self.0;
        let mut net: Vec<_> = piece(after, (0.0, PIECES.1)).collect();
        // The way back, wide of the C.
        let wide = side * Self::length();
        for x in [2.0, 0.5, -1.0] {
            net.push(rows(x * Self::length(), 0.0).map(|p| P::new(p.x, p.y + wide, p.z)));
        }
        net.extend(piece(before, (PIECES.0, 0.0)));
        let knots = [
            vec![0.0; 5],
            vec![PIECES.1; 4],
            vec![1.0 + PIECES.0; 4],
            vec![1.0; 5],
        ];
        let v = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let u = KnotVector::clamped(knots.concat(), 4).unwrap();
        let net = NurbsSurface::new(u, v, net.concat(), vec![1.0; 39]).unwrap();
        let band = Band::linear(Tol::witness()).unwrap();
        assert!(geom_brep::spline_net_closes(
            &net,
            geom_brep::ChartAxis::U,
            band
        ));
        Surface::Nurbs(Arc::new(net))
    }

    fn proof(self, most: usize) -> Result<(), WedgeRefusal> {
        let ends = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let keel = vec![P::origin(), P::new(Self::length(), 0.0, 0.0)];
        Cee {
            w: W,
            length: Self::length(),
            keel: Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(ends, keel, vec![1.0; 2]).unwrap(),
            )),
            walls: [-1.0, 1.0].map(|side| self.wall(side)),
            image: (1.0 + IMAGE.0, 1.0 + IMAGE.1),
        }
        .proof(most)
    }

    #[allow(warnings)]
    fn proofs(self, most: usize, by: f64) -> [bool; 2] {
        let ends = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let keel = vec![P::origin(), P::new(Self::length(), 0.0, 0.0)];
        let c = Cee {
            w: W,
            length: Self::length(),
            keel: Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(ends, keel, vec![1.0; 2]).unwrap(),
            )),
            walls: [-1.0, 1.0].map(|side| self.wall(side)),
            image: (by + IMAGE.0, by + IMAGE.1),
        };
        [c.proof_old(most).is_ok(), c.proof(most).is_ok()]
    }
}

/// `2W` before the seam, and after it that less `2W·deep` halfway to the
/// keel's end, coming back to it there: smooth across the seam.
fn dips_past_the_seam(deep: f64) -> Angle {
    let (c, flat) = (IMAGE.1, 2.0 * W);
    let d = 16.0 * deep * flat / c.powi(4);
    Angle([
        [flat, 0.0, 0.0, 0.0, 0.0],
        [flat, 0.0, -d * c * c, 2.0 * d * c, -d],
    ])
}

/// `2W` at the keel's start, less by `2W·deep` at the seam, and rising from
/// there again: a corner at the seam.
fn dips_at_the_seam(deep: f64) -> Angle {
    let (flat, a) = (2.0 * W, -1.0 / IMAGE.0);
    let at = |sign: f64| {
        let d = -deep * flat;
        [flat + d, 2.0 * sign * d * a, d * a * a, 0.0, 0.0]
    };
    Angle([at(1.0), at(-1.0)])
}

fn not_shown(proof: &Result<(), WedgeRefusal>) -> bool {
    matches!(
        proof,
        Err(WedgeRefusal::Unread(
            _,
            TouchUnread::Curved(CurvedUnread::SheetsNotShownApart)
        ))
    )
}

/// **Walls that pass each other past the seam are not proved apart**, however
/// long the proof runs. Red where a chart is read at an image past its seam as
/// the image stands: the net's extension goes on at `θ = 2W`, and the walls are
/// proved apart.
#[test]
fn walls_that_pass_each_other_past_a_seam_are_not_proved_apart() {
    for deep in [1.1, 2.0] {
        let proof = dips_past_the_seam(deep).proof(MANY);
        assert!(not_shown(&proof), "{deep}: {proof:?}");
    }
}

/// Nor are walls that pass each other at the seam, on either side of it.
#[test]
fn walls_that_pass_each_other_at_a_seam_are_not_proved_apart() {
    let proof = dips_at_the_seam(1.05).proof(MANY);
    assert!(not_shown(&proof), "{proof:?}");
}

/// **Walls that keep apart past the seam and at it are proved apart**, on the
/// pairs that tier 3′ spends.
#[test]
fn walls_that_keep_apart_across_a_seam_are_proved_apart() {
    for angle in [dips_past_the_seam(0.5), dips_at_the_seam(0.5)] {
        let proof = angle.proof(4096);
        assert!(proof.is_ok(), "{angle:?}: {proof:?}");
    }
}

#[test]
fn probe_drawn() {
    let mut rng = test_utils::fuzz::pinned_sweep("probe_drawn", 0x2a);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for case in 0..500 {
        let c0 = rng.range(0.05, 1.0) * 2.0 * W;
        let amp = rng.log_uniform(0.05, 2.0) * 2.0 * W;
        let kind = rng.below(3);
        let mut q = |rng: &mut test_utils::fuzz::Rng, r: f64| {
            let mut c = [c0, 0.0, 0.0, 0.0, 0.0];
            for k in 1..5 {
                c[k] = rng.range(-1.0, 1.0) * amp / r.powi(k as i32);
            }
            c
        };
        let a = q(&mut rng, 0.4);
        let mut b = q(&mut rng, 0.24);
        if kind == 0 {
            b = a;
        }
        if kind == 1 {
            b[1] = a[1];
        }
        let at = |c: [f64; 5], s: f64| c.iter().rev().fold(0.0, |x, k| x * s + k);
        let least = (0..=4000)
            .map(|i| -0.4 + 0.64 * i as f64 / 4000.0)
            .map(|s| at(if s < 0.0 { a } else { b }, s) / (2.0 * W))
            .fold(f64::INFINITY, f64::min);
        let by = [0.0, 1.0, 2.0, -3.0][rng.below(4)];
        let truth = if least < -0.01 {
            "OVERLAPS"
        } else if least > 0.0 {
            "sound"
        } else {
            "between"
        };
        let most = if case < 60 && least < 0.0 { MANY } else { 4096 };
        let [old, new] = Angle([a, b]).proofs(most, by);
        println!(
            "DRAWN {case} kind {kind} by {by} least {least:.4} {truth} old {old} new {new} most {most}"
        );
        *tally
            .entry(format!("{truth} kind {kind} old {old} new {new}"))
            .or_default() += 1;
    }
    println!("DRAWN TALLY {tally:#?}");
    for angle in [
        dips_past_the_seam(1.1),
        dips_past_the_seam(2.0),
        dips_at_the_seam(1.05),
        dips_past_the_seam(0.5),
        dips_at_the_seam(0.5),
    ] {
        println!(
            "ROW {angle:?} {:?} {:?}",
            angle.proofs(4096, 1.0),
            angle.proofs(MANY, 1.0)
        );
    }
    panic!("show");
}
