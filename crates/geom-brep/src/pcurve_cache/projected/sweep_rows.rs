//! **The swept box reads in parts only the pieces that reach its hull**
//! ([`ProjectedImage::sweep_box`]): against the hull of every part of
//! every piece, written out here, and against the image's own points.
//!
//! The nets run a turn and three quarters and less round a cylinder and a
//! torus, their second channel rising and falling, so its extremes lie in
//! pieces between the ends and in neither end piece.

use core::f64::consts::TAU;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::{KnotVector, ParamRange, restrictions};
use geom_core::{Band, CertifiedBounds, Decide, Interval, Point3, Real, SpanLocate, Vec3};

use super::{ChartWindow, ProjectedImage, SWEEP_CUTS, SWEEP_GRADE, project};

const SPANS: usize = 60;

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

fn cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

/// The clamped cubic whose controls are `at(0) … at(1)`, uniform knots.
fn net(at: impl Fn(f64) -> Point3<f64>) -> Curve3<f64> {
    #[allow(clippy::cast_precision_loss)]
    let share = |i: usize, n: usize| i as f64 / n as f64;
    let controls: Vec<_> = (0..SPANS + 3).map(|i| at(share(i, SPANS + 2))).collect();
    let knots = [0.0; 4]
        .into_iter()
        .chain((1..SPANS).map(|i| share(i, SPANS)))
        .chain([1.0; 4])
        .collect();
    let weights = vec![1.0; controls.len()];
    let knots = KnotVector::clamped(knots, 3).expect("a clamped vector");
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, controls, weights).expect("a net"),
    ))
}

/// Per chart, a net on it through `turns`, its second channel a wave of
/// two crests.
fn cases() -> Vec<(&'static str, Surface<f64>, Curve3<f64>)> {
    let wave = |s: f64| (2.0 * TAU * s + 0.4).sin();
    let round = move |turns: f64| {
        net(move |s| {
            let a = TAU * turns * s;
            Point3::new(a.cos(), a.sin(), 0.3 * wave(s))
        })
    };
    let ring = net(move |s| {
        let (a, b) = (0.8 * TAU * s, 0.9 * wave(s));
        let rho = 2.0 + 0.5 * b.cos();
        Point3::new(rho * a.cos(), rho * a.sin(), 0.5 * b.sin())
    });
    vec![
        ("cylinder", cylinder(), round(0.8)),
        ("cylinder, past a turn", cylinder(), round(1.75)),
        ("torus", torus(), ring),
    ]
}

/// The hull of every part's box, each read on its own piece's branch: what
/// [`ProjectedImage::sweep_box`] reads some of. The parts are the ones that
/// overlap `[t0, t1]`, whose ends lie inside parts.
fn every_part<T: Decide>(
    image: &ProjectedImage<T>,
    (t0, t1): (T, T),
    ends: (f64, f64),
) -> ChartWindow<T> {
    let knots = image.breaks.knots();
    let pieces = image.pieces();
    let mut windows = Vec::new();
    for k in 0..pieces {
        let (a, b) = (knots[k + 1], knots[k + 2]);
        #[allow(clippy::cast_precision_loss)]
        let step = (b - a) / SWEEP_CUTS as f64;
        let grade = |j: u8| step * 0.5f64.powi(i32::from(j));
        let mut cuts = vec![a];
        if k == 0 {
            cuts.extend((1..=SWEEP_GRADE).rev().map(|j| a + grade(j)));
        }
        #[allow(clippy::cast_precision_loss)]
        cuts.extend((1..SWEEP_CUTS).map(|c| a + step * c as f64));
        if k + 1 == pieces {
            cuts.extend((1..=SWEEP_GRADE).map(|j| b - grade(j)));
        }
        cuts.push(b);
        cuts.dedup();
        for w in cuts.windows(2) {
            if w[1] <= ends.0 || w[0] > ends.1 {
                continue;
            }
            let part = ParamRange::new(w[0], w[1]).expect("ordered cuts");
            windows.push(image.window(k, &image.frame_box_on(k, part, t0, t1)));
        }
    }
    image.placed_hull(windows[0], windows[1..].iter().copied())
}

/// The four sides outward, each its bracket's ends.
fn sides<T: SpanLocate>(w: &ChartWindow<T>) -> [(f64, f64); 4] {
    super::outward(w).expect("a window of numbers")
}

fn holds_at<T: Decide + CertifiedBounds>(at: fn(f64) -> T) {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    for (name, surface, carrier) in cases() {
        let (c, s) = (
            carrier.fixture_at(geom_core::lift::Stated(at)),
            surface.fixture_at(geom_core::lift::Stated(&at)),
        );
        let image = project(&c, None, &s, band).expect("the net projects");
        for ends in [(0.0, 1.0), (0.137, 0.91), (0.31, 0.33)] {
            let (t0, t1) = (at(ends.0), at(ends.1));
            let (taken, swept) = restrictions::taken_by(|| image.sweep_box(t0, t1));
            let (all_taken, all) = restrictions::taken_by(|| every_part(&image, (t0, t1), ends));
            let what = format!("{name} on {ends:?}");
            for (side, (got, want)) in sides(&swept).iter().zip(sides(&all)).enumerate() {
                assert!(got.1 <= want.1, "{what}: side {side} is past every part's");
                assert!(
                    (got.1 - want.1).abs() <= 1e-12,
                    "{what}: side {side} reads {got:?}, every part {want:?}"
                );
            }
            for i in 0..=400 {
                let t = ends.0 + (ends.1 - ends.0) * f64::from(i) / 400.0;
                let uv = image.eval(at(t));
                let point = ChartWindow {
                    u_min: uv.x,
                    u_max: uv.x,
                    v_min: uv.y,
                    v_max: uv.y,
                };
                for (side, (p, held)) in sides(&point).iter().zip(sides(&swept)).enumerate() {
                    assert!(p.0 <= held.1 + 1e-12, "{what} at {t}: side {side}");
                }
            }
            if ends.1 - ends.0 > 0.5 {
                assert!(
                    2 * taken < all_taken,
                    "{what}: {taken} channels cut of {all_taken}"
                );
            }
        }
    }
}

/// **The swept box is every part's hull, from fewer than half of the
/// parts**, at `f64` and at `Interval`: no side past the hull of all of
/// them, none short of it past rounding, every point of the image inside.
/// Red under a box that reads every piece in parts (the count), and under
/// one that reads the end pieces alone (the second channel's crests lie
/// between them).
#[test]
fn the_swept_box_is_every_parts_hull_from_a_few_of_them() {
    holds_at::<f64>(|x| x);
    holds_at::<Interval>(Interval::from_f64);
}
