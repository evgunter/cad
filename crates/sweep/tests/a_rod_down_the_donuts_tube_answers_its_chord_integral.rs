//! **A square rod down the donut's tube, each body of `∖` and `∩`
//! against a volume read apart from the kernel.** The pose is one the
//! `germ_torus_rods` fuzz drew, pinned (`CAD_FUZZ_SEED=0x5759ba63eb5bbbcd`,
//! rod 15, ε 1e-6): its `A ∖ B` once measured 1.3e-7 m³ short of the
//! donut less the rod's share, against a pad of 2.8e-8, while a face's
//! loops were read open at their gaps.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::framed_bar;
use crate::common::revert_ops::subtract_both_orders_and_intersect;
use crate::revolve_common::{self, axis_y, validated};

use geom_core::{Point3, Tol, Vec3};
use sweep::{Revolution, revolve};
use topo::BooleanResult;

/// `n`-point Gauss–Legendre nodes and weights on `[-1, 1]`, by Newton's
/// iteration on `Pₙ`.
fn gauss_legendre(n: usize) -> Vec<(f64, f64)> {
    #[allow(clippy::cast_precision_loss)]
    let nf = n as f64;
    (1..=n)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let mut x = (std::f64::consts::PI * (i as f64 - 0.25) / (nf + 0.5)).cos();
            let mut dp = 1.0;
            for _ in 0..100 {
                let (mut p0, mut p1) = (1.0, x);
                for k in 2..=n {
                    #[allow(clippy::cast_precision_loss)]
                    let k = k as f64;
                    (p0, p1) = (p1, ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k);
                }
                dp = nf * (x * p1 - p0) / (x * x - 1.0);
                let step = p1 / dp;
                x -= step;
                if step.abs() < 1e-17 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * dp * dp))
        })
        .collect()
}

/// **The volume a square rod shares with the donut**, independent of
/// the kernel: over the rod's cross-section (Gauss–Legendre in each
/// direction, `framed_bar`'s frame), the length of each line along `d`
/// that lies inside the torus `(√(x² + z²) − R)² + y² ≤ r²`, its two
/// crossings found by bisection outward from the line's point at `t = 0`
/// (inside the tube for every line of the pose this reads, and each line
/// crosses the tube once); and the longest of those lengths.
fn shared_with_the_donut(p: Point3<f64>, d: Vec3<f64>, w: f64) -> (f64, f64) {
    let (big, small) = (2.0, 0.5);
    let d = d.normalize();
    let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
    let v = d.cross(u);
    let inside = |c: Point3<f64>| {
        let rho = c.x.hypot(c.z) - big;
        rho * rho + c.y * c.y - small * small
    };
    let crossing = |c: Point3<f64>, sign: f64| {
        let (mut lo, mut hi) = (0.0, sign * 2.0);
        assert!(
            inside(c) < 0.0 && inside(c + d * hi) > 0.0,
            "the line crosses the tube once"
        );
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if inside(c + d * mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    };
    let nodes = gauss_legendre(16);
    let h = w / 2.0;
    nodes
        .iter()
        .flat_map(|&(a, wa)| nodes.iter().map(move |&(b, wb)| (a, wa, b, wb)))
        .fold((0.0, 0.0), |(sum, longest), (a, wa, b, wb)| {
            let c = p + u * (a * h) + v * (b * h);
            let chord = crossing(c, 1.0) - crossing(c, -1.0);
            (sum + wa * wb * h * h * chord, f64::max(longest, chord))
        })
}

/// Whether the row runs at this ε: from `1e-10` up. At `1e-12` its
/// operations ran over 44 minutes in a dev-profile build without
/// finishing
/// (`work/secttorus/a-rod-through-a-donuts-tube-marches-for-most-of-an-hour-at-1e-12.md`).
fn marched_runs(tol: Tol) -> bool {
    let runs = tol.eps() >= 1e-10;
    if !runs {
        test_utils::vacuity::stood_down(
            "a rod down the donut's tube",
            &format!(
                "its volumes are held from ε 1e-10 up, not at {:e}",
                tol.eps()
            ),
        );
    }
    runs
}

/// **Each of the three bodies holds its volume read apart from the
/// kernel**: the donut's `2π²Rr²` and the rod's `8w²`, each less the
/// chord integral ([`shared_with_the_donut`]) for the differences. Each
/// body's measured volume holds its own within the measurement's pad and
/// the band's reach over the cut (`ε` times about the area the rod's
/// walls and caps cut inside the tube); `A ∖ B` and `A ∩ B` share every
/// cut face, so their volumes sum to the donut's within their pads
/// alone. From ε 1e-10 up ([`marched_runs`]).
#[test]
fn a_rod_down_the_tubes_inner_side_answers_each_volume_its_chord_integral_does() {
    let p = Point3::new(
        0.045_448_454_129_482_17,
        0.013_639_281_570_306_65,
        -1.720_213_114_199_896_4,
    );
    let d = Vec3::new(
        0.214_344_685_750_693_5,
        -0.976_218_140_252_334_7,
        -0.032_473_040_090_351_006,
    );
    let w = 0.021_953_447_735_319_064;
    let tol = Tol::witness();
    if !marched_runs(tol) {
        return;
    }
    let donut = revolve(
        &validated(vec![revolve_common::donut_profile()]),
        axis_y(),
        Revolution::Full,
        tol,
    )
    .expect("the donut revolves")
    .body;
    let rod = framed_bar(p, d, -4.0, 4.0, w);
    let (shared, longest) = shared_with_the_donut(p, d, w);
    let vol_donut = 2.0 * std::f64::consts::PI.powi(2) * 2.0 * 0.25;
    let cut = 4.0 * w * longest + 4.0 * w * w;
    let mut met = [(0.0, 0.0); 3];
    for (k, ((op, r), truth)) in subtract_both_orders_and_intersect(&donut, &rod)
        .into_iter()
        .zip([vol_donut - shared, 8.0 * w * w - shared, shared])
        .enumerate()
    {
        let Ok(BooleanResult::Body(b)) = r else {
            panic!("{op}: the pose answers a body, got {r:?}");
        };
        let body = topo::test_support::finished(op, b.body, tol);
        let e = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
            .expect("the volume integrates")
            .met()
            .unwrap_or_else(|u| panic!("{op}: the volume is met, got {u}"));
        assert!(
            (e.volume - truth).abs() <= e.volume_pad + tol.eps() * cut,
            "{op}: volume {} against the chord integral's {truth}, pad {}, band reach {}",
            e.volume,
            e.volume_pad,
            tol.eps() * cut
        );
        met[k] = (e.volume, e.volume_pad);
    }
    let ([(diff, diff_pad), _, (meet, meet_pad)], ulps) = (met, 16.0 * f64::EPSILON * vol_donut);
    assert!(
        (diff + meet - vol_donut).abs() <= diff_pad + meet_pad + ulps,
        "vol(A ∖ B) + vol(A ∩ B) = vol(A): {diff} + {meet} against {vol_donut}, pads {diff_pad} and {meet_pad}"
    );
}
