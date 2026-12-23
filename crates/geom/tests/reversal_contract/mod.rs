//! **The surface reversal's contract**, stated once for every row that
//! holds [`NurbsSurface::reversed_u`] and [`NurbsSurface::reversed_v`]
//! to it: this crate's own fixtures, and a population another crate
//! builds (a loft's walls).
//!
//! Shared SOURCE, not a library item: each crate mounts this file by
//! `#[path]` (`geom`'s `surfaces/nurbs.rs` for its unit rows, `sweep`'s
//! helper module `tests/reversal_contract/mod.rs` for the loft's), and
//! the mounting module names the five items below.

use super::{Bounds as _, Interval, NurbsSurface, Point3, Real as _};
use geom_core::scalar_map::Included as _;
use geom_core::test_support::RawEnds as _;

/// One chart's stored values as bit patterns: `knots_u`, `knots_v`,
/// and the net with its weights in storage order.
type Stored = (Vec<u64>, Vec<u64>, Vec<[u64; 4]>);

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn stored(s: &NurbsSurface<f64>) -> Stored {
    let net = s
        .control()
        .iter()
        .zip(s.weights())
        .map(|(p, w)| [p.x, p.y, p.z, *w].map(f64::to_bits))
        .collect();
    (
        bits(s.knot_values_u().values()),
        bits(s.knot_values_v().values()),
        net,
    )
}

/// `knots` reflected through 0, written out: reversed, each `0 − k`.
fn reflected(knots: &[f64]) -> Vec<f64> {
    knots.iter().rev().map(|k| 0.0 - k).collect()
}

/// The surface's own scale, floored at 1: the largest control
/// coordinate in magnitude. A point-set claim is an ABSOLUTE gap
/// against this, never an ulp count, since a coordinate passing through
/// zero has a neighbourhood where two answers a femtometre apart are
/// thousands of ulps apart.
fn scale(s: &NurbsSurface<f64>) -> f64 {
    s.control().iter().fold(1.0f64, |m, p| {
        m.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    })
}

/// A 16-step grid over a knot domain, and every knot: a knot is where
/// the two charts locate their spans from opposite sides.
fn samples(knots: &[f64]) -> Vec<f64> {
    let (lo, hi) = (knots[0], knots[knots.len() - 1]);
    let mut out: Vec<f64> = (0..=16)
        .map(|i| lo + (hi - lo) * (f64::from(i) / 16.0))
        .collect();
    out.extend_from_slice(knots);
    out
}

/// **Both doors hold the contract on `s`**, or the row panics naming
/// `what`, the door and the clause.
///
/// For each of `reversed_u` and `reversed_v`:
///
/// - **Structure, bit for bit.** The reversed direction's knots are the
///   source's reflected through 0 (`0 − k`, back to front), the net and
///   weights are the source's under the index reversal, and the other
///   direction's knots are carried verbatim.
/// - **Twice is the source**: the net, the weights and the other
///   direction's knots bit for bit, and the reversed direction's knots
///   bit for bit after a `-0.0` knot is read as `+0.0`, which is what
///   `0 − (0 − k)` makes of it.
/// - **The lift commutes**: reversing the surface lifted to
///   [`Interval`] is lifting the reversed one, representation for
///   representation.
/// - **One point set.** The reversed chart at the negated parameter is
///   the source's point. Both sides are one real evaluation, since
///   negation is exact; an `f64` evaluation sums its window in the
///   opposite order on the two charts, so the `f64` points agree to
///   `8·ε·scale`, and the `Interval` enclosures, which each hold the
///   real point, meet.
///
/// # Panics
///
/// Where a clause fails.
pub(crate) fn assert_reversal_contract(s: &NurbsSurface<f64>, what: &str) {
    for in_v in [false, true] {
        one_door(s, in_v, what);
    }
}

fn one_door(s: &NurbsSurface<f64>, in_v: bool, what: &str) {
    let door = if in_v { "reversed_v" } else { "reversed_u" };
    let reverse = |n: &NurbsSurface<f64>| {
        if in_v { n.reversed_v() } else { n.reversed_u() }
    };
    let r = reverse(s);
    let (src_u, src_v, src_net) = stored(s);
    let (got_u, got_v, got_net) = stored(&r);
    let (ku, kv) = (s.knot_values_u().values(), s.knot_values_v().values());

    let (want_u, want_v) = if in_v {
        (src_u.clone(), bits(&reflected(kv)))
    } else {
        (bits(&reflected(ku)), src_v.clone())
    };
    assert_eq!(got_u, want_u, "{what}: {door}: knots_u, bit for bit");
    assert_eq!(got_v, want_v, "{what}: {door}: knots_v, bit for bit");
    let (nu, nv) = s.control_counts();
    for iu in 0..nu {
        for iv in 0..nv {
            let (ju, jv) = if in_v {
                (iu, nv - 1 - iv)
            } else {
                (nu - 1 - iu, iv)
            };
            assert_eq!(
                got_net[iu * nv + iv],
                src_net[ju * nv + jv],
                "{what}: {door}: net entry ({iu}, {iv}) is the source's ({ju}, {jv}), bit for bit"
            );
        }
    }

    let (back_u, back_v, back_net) = stored(&reverse(&r));
    let plus_zero = |k: &[f64]| bits(&k.iter().map(|k| k + 0.0).collect::<Vec<_>>());
    let (twice_u, twice_v) = if in_v {
        (src_u, plus_zero(kv))
    } else {
        (plus_zero(ku), src_v)
    };
    assert!(
        back_u == twice_u && back_v == twice_v && back_net == src_net,
        "{what}: {door} twice is the source"
    );

    let lift = |n: &NurbsSurface<f64>| n.included::<geom_core::Interval>();
    let lifted_bits = |n: &NurbsSurface<Interval>| {
        let scalars: Vec<_> = n
            .knot_values_u()
            .values()
            .iter()
            .chain(n.knot_values_v().values())
            .chain(n.weights())
            .map(|x| x.repr_bits())
            .collect();
        let net: Vec<_> = n
            .control()
            .iter()
            .map(|p| (p.x.repr_bits(), p.y.repr_bits(), p.z.repr_bits()))
            .collect();
        (scalars, net)
    };
    let (si, ri) = (lift(s), lift(&r));
    let reversed_lift = if in_v {
        si.reversed_v()
    } else {
        si.reversed_u()
    };
    assert!(
        lifted_bits(&reversed_lift) == lifted_bits(&ri),
        "{what}: {door}: reversing the lifted surface is lifting the reversed one"
    );

    let tol = 8.0 * f64::EPSILON * scale(s);
    let c = Interval::from_f64;
    for &u in &samples(ku) {
        for &v in &samples(kv) {
            let (ru, rv) = if in_v { (u, -v) } else { (-u, v) };
            let (got, want): (Point3<f64>, Point3<f64>) = (r.eval(ru, rv), s.eval(u, v));
            let gap = (got - want).norm();
            assert!(
                gap <= tol,
                "{what}: {door}: S′({ru}, {rv}) = {got:?} against S({u}, {v}) = {want:?}: \
                 gap {gap:e} over {tol:e}"
            );
            let (got, want) = (ri.eval(c(ru), c(rv)), si.eval(c(u), c(v)));
            for (a, b) in [(got.x, want.x), (got.y, want.y), (got.z, want.z)] {
                assert!(
                    a.lo() <= b.hi() && b.lo() <= a.hi(),
                    "{what}: {door}: at ({u}, {v}) the Interval enclosures {a:?} and {b:?} \
                     hold one real coordinate, so they meet"
                );
            }
        }
    }
}
