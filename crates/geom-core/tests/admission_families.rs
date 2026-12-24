//! **Composed frames against the admission floor**: a point placed
//! through two stored frames, read at `f64` and at `Interval` a diagonal
//! apart, holds its placement within the admission floor of both ends of
//! the enclosure (the geom-core README, "Float rounding"). The read-back
//! through both
//! transposes is printed beside it, not held.
//!
//! The chain is written here, step for step as PR 9031's composition
//! spells it: it reads frames as the rotations they stand for, which no
//! one generic function at a site does. The sites' families are read by
//! their sites' own formulas, beside them (geom-brep's, profile's and
//! topo's `admission_family_rows`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-core/src/tolerance.rs",
    "crates/geom-core/src/interval.rs"
];

use geom_core::test_support::RawEnds;
use geom_core::tolerance::{ADMISSION_FLOOR, SESSION_BOX_DIAGONAL, SESSION_BOX_EXTENT};
use geom_core::{Interval, Real, UNIT_ROUNDOFF};
use test_utils::fuzz::{self, Rng};

type V<T> = [T; 3];

fn sub<T: Real>(a: V<T>, b: V<T>) -> V<T> {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot<T: Real>(a: V<T>, b: V<T>) -> T {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm<T: Real>(a: V<T>) -> T {
    dot(a, a).sqrt()
}

/// A unit direction as a site stores it: normalized at `f64`, its bits
/// then read as exact.
fn unit(rng: &mut Rng) -> V<f64> {
    loop {
        let v = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let n = norm(v);
        if n > 0.1 {
            return v.map(|x| x / n);
        }
    }
}

/// Two points a diagonal apart: a corner of the box and the corner
/// opposite, each pulled in by `inset` along every axis.
fn corners(rng: &mut Rng, inset: f64) -> (V<f64>, V<f64>) {
    let e = SESSION_BOX_EXTENT - inset;
    let mut sign = || if rng.below(2) == 0 { -1.0 } else { 1.0 };
    let s = [sign(), sign(), sign()];
    let jitter = |rng: &mut Rng| rng.range(0.0, 1.0);
    let p = [
        s[0] * (e - jitter(rng)),
        s[1] * (e - jitter(rng)),
        s[2] * (e - jitter(rng)),
    ];
    let q = [
        -s[0] * (e - jitter(rng)),
        -s[1] * (e - jitter(rng)),
        -s[2] * (e - jitter(rng)),
    ];
    (p, q)
}

/// **How far a reading's `f64` value stands from the farther end of its
/// enclosure**, in unit roundoffs of the session box's diagonal: the
/// figure the floor holds to its budget.
fn spread(value: f64, enclosure: Interval) -> f64 {
    let far = (value - enclosure.lo())
        .abs()
        .max((value - enclosure.hi()).abs());
    far / (UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL)
}

/// The budget in `u·D`: the admission floor.
fn budget() -> f64 {
    ADMISSION_FLOOR / (UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL)
}

/// Two stored frames composed, and a local point at a lever of about the
/// diagonal: the frames' columns and origin and the point, as stored
/// bits.
struct Frames<T> {
    r1: [V<T>; 3],
    r2: [V<T>; 3],
    o1: V<T>,
    x: V<T>,
}

fn columns<T: Real>(r: &[V<T>; 3], x: V<T>) -> V<T> {
    let [a, b, c] = *r;
    [0, 1, 2].map(|i| a[i] * x[0] + b[i] * x[1] + c[i] * x[2])
}

fn transposed<T: Real>(r: &[V<T>; 3], y: V<T>) -> V<T> {
    r.map(|c| dot(c, y))
}

/// **A point placed through a chart frame and a carrier frame, and read
/// back through their transposes** (PR 9031's chain: the chart's frame
/// composed with the carrier's, each read as the rotation it stands
/// for). Readings: the world point's coordinates, then the read-back
/// point less the stored one. A stored frame's columns sit within the
/// mint invariant of a rotation, not on it, so the read-back's exact
/// value is not zero: that is the frames' own term, which the
/// enclosure holds, apart from the rounding the floor budgets.
fn composed_frames<T: Real>(f: &Frames<T>) -> Vec<T> {
    let w = columns(&f.r1, columns(&f.r2, f.x));
    let w = [0, 1, 2].map(|i| f.o1[i] + w[i]);
    let back = transposed(&f.r2, transposed(&f.r1, sub(w, f.o1)));
    w.into_iter().chain(sub(back, f.x)).collect()
}

/// The columns of a stored frame about a drawn axis, its seam a drawn
/// reference.
fn stored_frame(rng: &mut Rng) -> [V<f64>; 3] {
    let v = |x: V<f64>| geom_core::Vec3::new(x[0], x[1], x[2]);
    loop {
        let (axis, reference) = (v(unit(rng)), v(unit(rng)));
        let made = geom_core::RigidMotion::from_axis_and_reference(
            geom_core::Point3::origin(),
            axis,
            reference,
            geom_core::test_support::StandIn::Reading,
            geom_core::Band::least(),
        );
        // Two directions that are one line state no frame: draw again.
        if let Ok(m) = made {
            return [m.u(), m.v(), m.w()].map(|c| c.get().to_array());
        }
    }
}

/// **Composed frames hold their reading within the floor at the
/// diagonal; their own term is measured beside it.** The chart frame
/// stands at a box corner and the point's world image at the opposite
/// one, so the lever is about `D`; both frames are as a mint stores
/// them. The placement's rounding (the world point's `f64` spread from
/// its enclosure) is held to the floor. The read-back through both
/// transposes is two such chains, so its rounding is printed beside it,
/// not held, and so is the frames' own term (the read-back's exact
/// distance from the stored point), which is no rounding and which the
/// floor does not hold.
#[test]
fn composed_frames_hold_their_reading_within_the_floor_at_the_diagonal() {
    let mut rng = fuzz::start("composed_frames");
    let (mut worst, mut trip, mut own) = (0.0_f64, 0.0_f64, 0.0_f64);
    for i in 0..fuzz::scaled(2_000) {
        let (r1, r2) = (stored_frame(&mut rng), stored_frame(&mut rng));
        let (p, q) = corners(&mut rng, 1.0);
        // The local point whose image is about `q`, through the frames
        // read as rotations, stored as its bits.
        let x = transposed(&r2, transposed(&r1, sub(q, p)));
        let at = |t: fn(f64) -> Interval| Frames {
            r1: r1.map(|c| c.map(t)),
            r2: r2.map(|c| c.map(t)),
            o1: p.map(t),
            x: x.map(t),
        };
        let f = composed_frames(&Frames { r1, r2, o1: p, x });
        let e = composed_frames(&at(<Interval as Real>::from_f64));
        for (k, (v, e)) in f.iter().zip(&e).enumerate() {
            let s = spread(*v, *e);
            if k < 3 {
                assert!(
                    s <= budget(),
                    "composed_frames draw {i} reading {k}: the f64 value {v:e} stands {s:.2} u·D \
                     from its enclosure [{:e}, {:e}], past the floor's {:.0} u·D; {}",
                    e.lo(),
                    e.hi(),
                    budget(),
                    fuzz::replay()
                );
                worst = worst.max(s);
            } else {
                trip = trip.max(s);
                own = own
                    .max(e.lo().abs().max(e.hi().abs()) / (UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL));
            }
        }
    }
    println!(
        "[family] composed_frames: worst {worst:.2} u·D of {:.0}; read back through the \
         transposes, rounding up to {trip:.2} u·D and the frames' own term up to {own:.2} u·D",
        budget()
    );
}
