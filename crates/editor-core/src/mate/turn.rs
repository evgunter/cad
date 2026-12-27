//! **A turn onto a direction, and a direction across one**: what the
//! seat reads beside the value chart ([`super::seat`], [`super::value`]), whose
//! least turn, and this one, are geom-core's one decided mint
//! ([`RigidMotion::least_turn`]). Outside the mint's band the turn a
//! gesture writes and the turn the chart reads it back by are the same
//! arithmetic. Inside it the chart refuses and the seat does not: it
//! turns by a half turn and then a second least turn ([`turn_onto`]),
//! an arithmetic of its own.

use super::MateRead;
use geom_core::linalg::{Mat3, Point3, Vec3};
use geom_core::{Band, Lever, RigidMotion, Tol, UnitVec3};

use super::{SlideAxes, SolveScalar, TargetAxis};

/// **A turn carrying the unit `from` onto the unit `to`**: the least
/// turn ([`RigidMotion::least_turn`], over the session box's lever: a
/// gesture has no extent in hand), or where that refuses, in the band
/// about its pole, the half turn `H` about a direction across `from`
/// ([`across`]) followed by the least turn carrying `H·from = −from` onto
/// `to`. That second turn is near the identity (its chord is near 2), so
/// it is far from its own pole and well conditioned, and the composition
/// carries `from` onto `to` within a few ulps at every tilt in the band.
/// Its roll about `to` is `across(from)`'s carried by the second turn,
/// which moves it by up to the tilt from backwards. So a direction
/// standing backwards, or nearly, still seats on `to`.
///
/// The roll is not continuous across the band's edge: just outside it
/// the least turn rolls the copy by a half turn about `to` from where the
/// fallback rolls it just inside. The edge is set by the session box's
/// lever, about 4e-4 rad from backwards at the default ε and about
/// 0.40 rad at ε 1e-12, where a drag can cross it
/// (`work/onehome/the-snaps-roll-jumps-by-a-half-turn-at-its-band-edge.md`).
///
/// `None` where `from` or `to` is not a direction the band can mint, or
/// where the second least turn refuses too: no turn is written then,
/// rather than the half turn alone, which leaves `from` off `to` by the
/// tilt.
#[must_use]
pub fn turn_onto(from: Vec3<f64>, to: Vec3<f64>, band: Band, tol: Tol) -> Option<Mat3<f64>> {
    let unit = |v: Vec3<f64>| UnitVec3::new(v, MateRead::SnapTurn, band).ok();
    let least = |a: Vec3<f64>, b: Vec3<f64>| {
        unit(a).zip(unit(b)).and_then(|(f, t)| {
            RigidMotion::least_turn(
                f,
                t,
                Point3::origin(),
                Lever::session_box(),
                MateRead::SnapTurn,
                band,
                tol,
            )
            .ok()
        })
    };
    if let Some(turn) = least_turn_onto(from, to, band, tol)? {
        return Some(turn);
    }
    let half = half_turn(across(from).normalize());
    least(half * from, to).map(|rest| rest.linear() * half)
}

/// **The least turn carrying the unit `from` onto the unit `to`**
/// ([`RigidMotion::least_turn`], over the session box's lever), the
/// first arm of [`turn_onto`]: `Some(None)` where it is undetermined, in
/// the band about its pole (`from` within the band of `−to`); `None`
/// where `from` or `to` is not a direction the band can mint.
#[must_use]
pub fn least_turn_onto(
    from: Vec3<f64>,
    to: Vec3<f64>,
    band: Band,
    tol: Tol,
) -> Option<Option<Mat3<f64>>> {
    let unit = |v: Vec3<f64>| UnitVec3::new(v, MateRead::SnapTurn, band).ok();
    let (f, t) = unit(from).zip(unit(to))?;
    Some(
        RigidMotion::least_turn(
            f,
            t,
            Point3::origin(),
            Lever::session_box(),
            MateRead::SnapTurn,
            band,
            tol,
        )
        .ok()
        .map(|turn| turn.linear()),
    )
}

/// A half turn about the unit `a`: `2 a aᵀ − I`.
fn half_turn(a: Vec3<f64>) -> Mat3<f64> {
    let col = |e: Vec3<f64>| a * (2.0 * a.dot(e)) - e;
    Mat3::from_cols(
        col(Vec3::unit_x()),
        col(Vec3::unit_y()),
        col(Vec3::unit_z()),
    )
}

/// **Whether `x`'s value is zero exactly**: zero at every point it stands
/// for ([`SolveScalar::zero_everywhere`]), so never at `Sym<f64>`.
pub(crate) fn zero<T: SolveScalar>(x: T) -> bool {
    x.zero_everywhere()
}

/// **The target axis `n` lies along exactly**, if it lies along one: its
/// index. A selection, so a dual answers as its value does (DL5.3), and
/// `n` may move off the axis: what is built on the answer reads `n`'s
/// other two components, zero in value, for how it moves.
#[must_use]
pub fn aligned<T: SolveScalar>(n: Vec3<T>) -> Option<usize> {
    match [n.x, n.y, n.z].map(zero) {
        [false, true, true] => Some(0),
        [true, false, true] => Some(1),
        [true, true, false] => Some(2),
        _ => None,
    }
}

/// **The slides a mate leaving `count` of them leaves**, given `n`,
/// where the mate's orientation puts the copy's mated direction among
/// the target axes: all three beside a lone direction; beside a plane,
/// the two other than the axis `n` lies most along, whose slide the
/// plane fixes; beside an axis, that one, which it leaves. Where `n`
/// lies on an axis exactly that is the axis; otherwise the greatest
/// component wins, a tie going to the earlier axis. The pair it names
/// beside a plane spans what the plane leaves, as the chart's span
/// verdict (`Chart::span`) reads it, wherever any pair does.
#[must_use]
pub fn slides_left_along<T: SolveScalar>(count: usize, n: Vec3<T>) -> SlideAxes {
    let q = [n.x.quoted().abs(), n.y.quoted().abs(), n.z.quoted().abs()];
    let most = aligned(n).unwrap_or_else(|| (0..3).fold(0, |b, i| if q[i] > q[b] { i } else { b }));
    SlideAxes::of(TargetAxis::ALL.into_iter().filter(|a| match count {
        3 => true,
        2 => a.index() != most,
        1 => a.index() == most,
        _ => false,
    }))
}

/// **The target axes the other slides of a bundle with no mate run
/// along, beside slides along `dirs`** (D10 `[placement.values]`): the
/// target axes that with `dirs` are independent — beside one direction
/// the two other than the one it runs most along, beside two the one
/// their plane's normal runs most along. What a gesture reads off a
/// picked direction before it writes a row along it
/// ([`super::Placed::unmated_across`]); the evaluation decides the
/// slides' independence again where the direction moves.
#[must_use]
pub fn slides_across(dirs: &[Vec3<f64>]) -> SlideAxes {
    let most = |v: Vec3<f64>| {
        let q = [v.x.abs(), v.y.abs(), v.z.abs()];
        (0..3).fold(0, |b, i| if q[i] > q[b] { i } else { b })
    };
    match dirs {
        [d] => {
            let m = most(*d);
            SlideAxes::of(TargetAxis::ALL.into_iter().filter(|a| a.index() != m))
        }
        [a, b] => SlideAxes::of([TargetAxis::of_index(most(a.cross(*b)))]),
        _ => SlideAxes::default(),
    }
}

/// **A direction across the unit `n`**, the reference a spin about `n`
/// is measured from: a target axis with its part along `n` taken off.
/// Where `n` lies along axis `j` that is the next axis `(j + 1) mod 3`,
/// whose part along `n` is zero, so it is read as the axis exactly,
/// tilting as `n` does. Otherwise it is the axis least along `n`, and the
/// reader normalizes the result in its own band.
#[must_use]
pub fn across<T: SolveScalar>(n: Vec3<T>) -> Vec3<T> {
    let axes = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
    let off = |e: Vec3<T>| e - n * n.dot(e);
    if let Some(j) = aligned(n) {
        let e = axes[(j + 1) % 3];
        return super::solve::read_exactly(e, || off(e));
    }
    let q = [n.x.quoted().abs(), n.y.quoted().abs(), n.z.quoted().abs()];
    off(axes[(0..3).fold(0, |b, i| if q[i] < q[b] { i } else { b })])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{MateRead, RigidMotion, turn_onto};
    use geom_core::linalg::{Point3, Vec3};
    use geom_core::tolerance::SESSION_BOX_EXTENT;
    use geom_core::{Band, Lever, Tol, UnitVec3};

    /// **A direction the band cannot mint writes no turn**: a vanishing
    /// `from`, a vanishing `to` and a `from` that is not finite each give
    /// `None`. *Breaks if* the fallback returns the half turn about
    /// `across(from)` wherever the least turn refuses, which writes a
    /// turn that seats nothing.
    #[test]
    fn a_direction_the_band_cannot_mint_writes_no_turn() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let z = Vec3::new(0.0, 0.0, 1.0);
        for (from, to) in [
            (Vec3::new(0.0, 0.0, 0.0), z),
            (z, Vec3::new(0.0, 0.0, 0.0)),
            (Vec3::new(f64::NAN, 0.0, 1.0), z),
        ] {
            assert!(
                turn_onto(from, to, band, Tol::witness()).is_none(),
                "{from:?} onto {to:?} writes no turn"
            );
        }
    }

    /// **Inside the least turn's band the snap still seats**: an oblique
    /// `to`, and `from` its opposite tilted by a fraction of the band's
    /// edge (the chord `2·box/R` at the run's ε: about 4e-4 at ε 1e-9,
    /// about 0.39 at ε 1e-12), where the mint refuses. `turn_onto` carries
    /// `from` onto `to`, the landing within ε at the session box's lever,
    /// and is a rotation. *Breaks if* the fallback is the bare half turn,
    /// which carries `from` onto `−from`, off `to` by about the tilt.
    #[test]
    fn inside_the_band_the_snap_carries_from_onto_to() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let eps = Tol::witness().get().eps;
        let edge =
            geom_core::test_support::least_turn_band_edge(Tol::witness(), SESSION_BOX_EXTENT);
        let norm = |v: Vec3<f64>| v * (1.0 / v.norm());
        let to = norm(Vec3::new(0.3, -0.2, 0.9));
        let w = norm(to.cross(Vec3::new(1.0, 2.0, 3.0)));
        for frac in [0.5, 0.1, 1e-3] {
            let tau = (edge * frac).min(1.0);
            let from = -to * tau.cos() + w.cross(-to) * tau.sin();
            let unit = |v| UnitVec3::new(v, MateRead::SnapTurn, band).unwrap();
            assert!(
                RigidMotion::least_turn(
                    unit(from),
                    unit(to),
                    Point3::origin(),
                    Lever::session_box(),
                    MateRead::SnapTurn,
                    band,
                    Tol::witness(),
                )
                .is_err(),
                "tilt {tau:e} is inside the band, where the mint refuses"
            );
            let m = turn_onto(from, to, band, Tol::witness()).expect("the snap seats");
            let landing = (m * from - to).norm();
            assert!(
                landing * SESSION_BOX_EXTENT <= eps,
                "tilt {tau:e}: |turn·from − to| = {landing:e}, past ε {eps:e} at the box's lever"
            );
            let g = m.transpose() * m;
            let id = geom_core::linalg::Mat3::<f64>::identity();
            let rigid = [g.c0 - id.c0, g.c1 - id.c1, g.c2 - id.c2]
                .into_iter()
                .map(Vec3::norm)
                .fold(0.0, f64::max);
            assert!(rigid < 1e-14, "tilt {tau:e}: not a rotation, {rigid:e}");
        }
    }

    /// **A dual's normal is aligned where its value is, and a symbol's is
    /// not**: at `Dual` a normal `(0, 0, 1)` whose `x` moves selects the
    /// axis the `f64` build selects (DL5.3); at `Sym<f64>` an exact value
    /// says nothing of the symbols, which range over every value. *Breaks
    /// if* `zero` reads a dual's tangent, or a symbol's nominal. The
    /// symbolic row flips when the tier answers whether a form is the zero
    /// form (BOXFINISH's EX1, `Expression::proves_zero`): these literals
    /// are.
    #[test]
    fn a_duals_normal_is_aligned_by_its_value_and_a_symbols_is_not() {
        use geom_core::{Dual, Sym};
        let d = |value: f64, deriv: f64| Dual { value, deriv };
        let moving = Vec3::new(d(0.0, 1.0), d(0.0, 0.0), d(1.0, 0.0));
        assert_eq!(super::aligned(moving), Some(2), "a moving dual normal");
        let still = Vec3::new(d(0.0, 0.0), d(0.0, 0.0), d(1.0, 0.0));
        assert_eq!(super::aligned(still), Some(2), "a still dual normal");
        let sym = |x: f64| <Sym<f64> as geom_core::Real>::from_f64(x);
        assert_eq!(
            super::aligned(Vec3::new(sym(0.0), sym(0.0), sym(1.0))),
            None,
            "a symbolic normal"
        );
        assert_eq!(
            super::aligned(Vec3::new(0.0, 0.0, 1.0)),
            Some(2),
            "an f64 normal"
        );
    }

    /// **An enclosure whose midpoint reads zero is no zero everywhere**:
    /// `0 − |(1e−200)²|` is `[−5e−324, 0]` at `Interval`, its midpoint `−0`,
    /// so a reading of the midpoint and the upper end calls it zero; the
    /// point enclosure `[0, 0]` is. *Breaks if* `Interval` takes the trait's
    /// default, which reads the midpoint.
    #[test]
    fn an_enclosure_reaching_below_zero_is_not_zero_everywhere() {
        use crate::mate::SolveScalar;
        use geom_core::{Interval, Real};
        let tiny = <Interval as Real>::from_f64(1e-200);
        let below = Interval::zero() - (tiny * tiny).abs();
        assert!(!below.zero_everywhere(), "{below:?} reaches below zero");
        assert!(
            Interval::zero().zero_everywhere(),
            "[0, 0] is zero everywhere"
        );
    }
}
