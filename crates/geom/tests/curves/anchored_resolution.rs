//! **An ellipse held on its arc resolves a point near its anchor at the
//! arc's scale, at every phase and through every re-seam**, judged
//! against the exact locus its stored numbers state.
//!
//! The oracle reads the stored anchor, axis, principal direction,
//! semi-axes and phase off the carrier's walk of its data, and states the
//! locus `C + ρ·(U·cos φ + V·sin φ)` exactly in rationals, `U = û·a`,
//! `V = (n × û)·b` (the cross as the evaluator forms it),
//! `C = A − U·cos θ₀ − V·sin θ₀` and `ρ` the stored pair's length, unit
//! only to its rounding. An evaluated point's miss is its height off that
//! plane and its level `x² + y² − ρ²` in the pair's coordinates
//! (solved exactly on the pair's Gram matrix), the level turned into a
//! distance by its gradient at `f64`. Each miss is read in units of the
//! unit roundoff times the point's own size and its chord from the
//! anchor, `u·(|p| + |p − A|)`.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::exact_q::Q;
use geom::{CurveDatum, DatumValue};
use geom_core::{Point3, Size, Vec3};

type Q3 = [Q; 3];

fn q3(v: Vec3<f64>) -> Q3 {
    [Q::from_f64(v.x), Q::from_f64(v.y), Q::from_f64(v.z)]
}

fn dot(a: &Q3, b: &Q3) -> Q {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}

fn scale(a: &Q3, k: &Q) -> Q3 {
    [a[0].mul(k), a[1].mul(k), a[2].mul(k)]
}

fn sub(a: &Q3, b: &Q3) -> Q3 {
    [a[0].sub(&b[0]), a[1].sub(&b[1]), a[2].sub(&b[2])]
}

/// The miss of `p` off the locus `carrier`'s stored numbers state, in
/// metres to a relative `u` of itself.
fn miss(carrier: &geom::Curve3<f64>, p: Point3<f64>) -> f64 {
    let data = || carrier.data();
    let point = |d| match data().named(d) {
        Some(DatumValue::Point(p)) => p,
        other => panic!("{d:?}: {other:?}"),
    };
    let dir = |d| match data().named(d) {
        Some(DatumValue::Direction(v)) => v,
        other => panic!("{d:?}: {other:?}"),
    };
    let size = |d| match data().named(d) {
        Some(DatumValue::Held(x)) => x,
        other => panic!("{d:?}: {other:?}"),
    };
    let (anchor, n, u) = (
        point(CurveDatum::Anchor),
        dir(CurveDatum::Axis),
        dir(CurveDatum::URef),
    );
    let phase = dir(CurveDatum::Phase);
    let (a, b) = (size(CurveDatum::SemiU), size(CurveDatum::SemiV));
    let v = n.cross(u);
    let (big_u, big_v) = (
        scale(&q3(u), &Q::from_f64(a)),
        scale(&q3(v), &Q::from_f64(b)),
    );
    let centre = sub(
        &sub(
            &q3(anchor - Point3::origin()),
            &scale(&big_u, &Q::from_f64(phase.x)),
        ),
        &scale(&big_v, &Q::from_f64(phase.y)),
    );
    let d = sub(&q3(p - Point3::origin()), &centre);
    // `d = x·U + y·V + rest`, `rest ⟂ U, V`: the Gram system, exactly.
    let (uu, uv, vv) = (
        dot(&big_u, &big_u),
        dot(&big_u, &big_v),
        dot(&big_v, &big_v),
    );
    let (du, dv) = (dot(&d, &big_u), dot(&d, &big_v));
    let det = uu.mul(&vv).sub(&uv.mul(&uv));
    let x = du.mul(&vv).sub(&dv.mul(&uv)).div(&det);
    let y = dv.mul(&uu).sub(&du.mul(&uv)).div(&det);
    let rest = sub(&sub(&d, &scale(&big_u, &x)), &scale(&big_v, &y));
    let height = dot(&rest, &rest).to_f64_report().sqrt();
    // The stated pair is unit only to its rounding, and the locus the
    // stored numbers state is scaled by its length: `x² + y² = c₀² + s₀²`.
    let (c0, s0) = (Q::from_f64(phase.x), Q::from_f64(phase.y));
    let rr = c0.mul(&c0).add(&s0.mul(&s0));
    let level = x.mul(&x).add(&y.mul(&y)).sub(&rr).to_f64_report();
    let (xf, yf) = (x.to_f64_report(), y.to_f64_report());
    let gradient = 2.0 * ((xf / a).powi(2) + (yf / b).powi(2)).sqrt();
    height.hypot(level / gradient)
}

/// The worst miss over points within 0.9 of the anchor's parameter, in
/// `u·(|p| + |p − A|)`.
fn worst(carrier: &geom::Curve3<f64>, anchor: Point3<f64>) -> f64 {
    let u = geom_core::UNIT_ROUNDOFF;
    [1e-9, 3e-7, 1e-5, 1e-3, 0.03, 0.2, 0.5, 0.9]
        .into_iter()
        .flat_map(|t| [t, -t])
        .map(|t| {
            let p = carrier.eval(t);
            let own = (p - Point3::origin()).norm() + (p - anchor).norm();
            miss(carrier, p) / (u * own)
        })
        .fold(0.0, f64::max)
}

/// Minted at a vertex and at general anomalies, as minted and with the
/// principal frame turned a quarter (a re-seam returns an ellipse held
/// on its arc as it is):
/// every point within 0.9 rad of the anchor holds to a few roundings of
/// its own size and its chord from the anchor, at semi-axes from 1 to
/// 1e6. Red where the parameter carries the anchor's anomaly, which
/// leaves a point near the anchor at the semi-axis's rounding (`a/|p|`
/// of this unit: `1e5` at a semi-axis of `1e6`).
#[test]
fn a_point_near_the_anchor_holds_at_the_arcs_scale() {
    let anchor = Point3::new(3.5, -1.0, 2.0);
    let (n, toward) = (Vec3::new(2.0, 2.0, 1.0), Vec3::new(1.0, -2.0, 2.0));
    let mut table = Vec::new();
    for a in [1.0, 1e2, 1e4, 1e6] {
        let semi = (Size::fixture(a), Size::fixture(0.37 * a));
        let mut row = [0.0_f64; 2];
        for theta0 in [0.0, 0.45, 0.927_295_218_001_612_2, 1.85, -2.6] {
            let (s0, c0) = f64::sin_cos(theta0);
            let minted =
                geom::Curve3::ellipse_anchored_at(anchor, n, toward, semi, (c0, s0)).unwrap();
            let e = *minted.as_ellipse().unwrap();
            let carriers = [
                minted.clone(),
                geom::Curve3::Ellipse(e.quarter_turned_where(1.0)),
            ];
            for (slot, c) in row.iter_mut().zip(&carriers) {
                *slot = slot.max(worst(c, anchor));
            }
        }
        table.push((a, row));
    }
    println!("a, worst miss in u·(|p| + |p − A|): minted, turned a quarter");
    for (a, row) in &table {
        println!("{a:e}: {row:.3?}");
    }
    for (a, row) in table {
        for (what, w) in ["minted", "turned"].into_iter().zip(row) {
            assert!(w <= 4.0, "a {a:e}, {what}: a miss of {w} u·(|p| + |p − A|)");
        }
    }
}

/// **The anchor's mirror resolves at the semi-axis's scale, and no
/// coarser.** About `t = −2θ₀`, where `cos(θ₀ + t) = cos θ₀`, the first
/// offset is the difference of two terms as long as the semi-axis, so a
/// point there holds only to `u·a`, as about a centre: the parameter's
/// own limit. On thin and fat ellipses (`b/a` `1e-3`, `0.37`) at phases
/// `0.45`, `0.93` and `−0.3`, points within `1e-3` of the mirror miss the
/// exact locus by at most `4·u·a` (`2.4 u·a` measured at `b/a = 1e-3`,
/// `θ₀ = 0.45`, `a = 1`), well inside the resolution charged there
/// (`32·summand_reach`, `summand_reach` at most `4 + b/a` there, so
/// `u·a·(128 + τ)`). Red if the mirror's points or its charge grow.
#[test]
fn the_anchors_mirror_resolves_at_the_semi_axiss_scale() {
    let u = geom_core::UNIT_ROUNDOFF;
    let anchor = Point3::new(3.5, -1.0, 2.0);
    let (n, toward) = (Vec3::new(2.0, 2.0, 1.0), Vec3::new(1.0, -2.0, 2.0));
    let mut worst_seen = 0.0_f64;
    for a in [1.0, 1e3, 1e6] {
        for ratio in [1e-3, 0.37] {
            let semi = (Size::fixture(a), Size::fixture(ratio * a));
            for theta0 in [0.45, 0.927_295_218_001_612_2, -0.3] {
                let (s0, c0) = f64::sin_cos(theta0);
                let held =
                    geom::Curve3::ellipse_anchored_at(anchor, n, toward, semi, (c0, s0)).unwrap();
                let mirror = -2.0 * theta0;
                for dt in [0.0, 1e-9, -1e-6, 1e-3, -1e-3] {
                    let p = held.eval(mirror + dt);
                    let off = miss(&held, p) / (u * a);
                    worst_seen = worst_seen.max(off);
                    assert!(
                        off <= 4.0,
                        "a {a:e} b/a {ratio} θ₀ {theta0}: the mirror misses by {off} u·a"
                    );
                }
                let reach = held
                    .conic()
                    .unwrap()
                    .summand_reach((mirror - 1e-3, mirror + 1e-3));
                assert!(
                    reach <= 4.0 + ratio,
                    "a {a:e} b/a {ratio} θ₀ {theta0}: the mirror's terms reach {reach} of the \
                     semi-axis"
                );
            }
        }
    }
    println!("the mirror's worst miss: {worst_seen:.3} u·a");
}

/// **The read back's remainder is charged where it passes the
/// coordinates' rounding.** On arc-held ellipses at a general phase, `a`
/// from `1` to `1e6` over `b = 1`, a point `δ = 1e-3·b` off the arc across
/// it reads back ([`geom::Conic::param_in`], the foot step) a point no
/// farther from it than `δ` plus [`geom::Conic::readback_residual`] at
/// the miss it reads. On the needle (`a/b ≥ 1e4`) that remainder is past
/// `4u·|p|`, the coordinates' own rounding, so a reader that did not
/// charge it would read the kernel's remainder as the input's miss.
#[test]
fn the_read_backs_remainder_is_charged_on_a_needle() {
    let (n, toward) = (Vec3::new(0.2, -0.3, 0.9), Vec3::new(1.0, 0.4, 0.1));
    let (s0, c0) = 0.45_f64.sin_cos();
    for a in [1.0, 1e2, 1e4, 1e6] {
        let semi = (Size::fixture(a), Size::fixture(1.0));
        let c = geom::Curve3::ellipse_anchored_at(
            Point3::new(3.0, -2.0, 1.0),
            n,
            toward,
            semi,
            (c0, s0),
        )
        .unwrap();
        let k = c.conic().unwrap();
        let delta = 1e-3;
        let mut worst: f64 = 0.0;
        for i in 0..40 {
            let t = -3.0 + 6.0 * f64::from(i) / 39.0;
            let (p, d) = k.jet_at(t);
            let across = k.axis().cross(d).normalize() * delta;
            let q = p + across;
            let read = k.point_at(k.param_in(q, (t, t)));
            let miss = (read - q).norm();
            let residual = k.readback_residual(miss);
            assert!(
                miss - delta <= residual,
                "a {a:e}, t {t}: the read stands {miss:e} from a point {delta:e} off, past the \
                 charge {residual:e}"
            );
            worst = worst.max(residual / (4.0 * f64::EPSILON * (q - Point3::origin()).norm()));
        }
        if a >= 1e4 {
            assert!(
                worst > 1.0,
                "a {a:e}: the remainder passes the rounding, {worst}"
            );
        }
    }
}
