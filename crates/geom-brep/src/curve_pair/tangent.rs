//! **The tangent a meeting is handed out with** ([`Meeting`]).
//!
//! On the way to a meeting a tangent can be lost: a polish runs on the value
//! channel (`super::polish`; [`closest_pair`] gives its pair the tangents
//! back), and a subdivision's root and a walk's witness are constants. So it is read here, from the equations the
//! meeting solves, at parameters held fixed ([`geom::StoresFoot::found`]).
//! No value moves, and a scalar with no tangent reads nothing.
//!
//! **Which equations** is the candidate's [`Root`], said by the reading that
//! found it. With `w` the vector from the first curve's point to the
//! second's, `a′` and `b′` the curves' derivatives:
//!
//! - **A crossing** solves the closest pair's: `w` square to `a′` and to
//!   `b′`. Its divisor is `|a′ × b′|²` with the terms in `w·a″` and `w·b″`,
//!   since the pair may stand apart by the band's zero. By arc length it is
//!   the squared sine `s²` less, at most, `K·g` and a square of that, `K`
//!   the curvatures' sum and `g` the gap. A polished pair's basin
//!   (`curve_pair_pose_basin`, `s > 2K·span`) holds that positive: its span
//!   is twice the way to the band's escalation `e` off the other's plane at
//!   least, so past `2e/s`, and `s² > 4K·e`. In a plane it is the
//!   residual that changes sign through the root, the curves bending square
//!   to any gap.
//! - **A contact** in the plane of normal `n` solves `a′·w = 0` and
//!   `n·(a′ × b′) = 0`: the points level along the common tangent, and the
//!   tangents parallel. The divisor is the curves' relative curvature, held
//!   off zero by what decided one double root and not a run of them: two
//!   circles' centres apart (`curve_pair_pose_centres`), a conic's swing
//!   beside a line (`curve_pair_pose_swing`), a subdivided touch's own
//!   second derivative (`curve_pair_coplanar_sub_convex`).
//! - **A meeting at the other span's end** solves the foot's: `w` square to
//!   the one tangent.
//! - **A pair that no reading decided at an angle** ([`Root::Unread`]) is a
//!   crossing where the sine there is past the turn the curves can make
//!   within the band (`walk::angle_past_turning`) and the crossing's divisor
//!   is positive, as at a least distance. Where either is not, or an
//!   enclosure straddles it, the tangent is not real.
//! - **A walk's witness** ([`Root::Beside`]) is within the band of a
//!   crossing and not at it, off the crossing's slope by the turn between
//!   the two over the sine. It is read as an unread pair, the crossing at
//!   the root the witness polishes to.
//!
//! **It is the slope at the pair it is read at, and no proof of the exact
//! root's.** That pair is the one stored, or the one a witness polishes to:
//! near the root, and not proved to be it. So at a dual over an enclosure
//! the tangent encloses the slope of the equations there. Beside crossings
//! of a sine down to 2e-4, a witness's was measured within about 1e-8
//! of the exact slope, relative.
//!
//! **A touch's tangent is the one with the touch held.** Whether it lasts
//! as the inputs move is not asked: a derivative is of the body the build
//! gated, at fixed topology (ERROR-DESIGN E4), and where that holds is a
//! certificate's to say. A crossing is read the same way: two lines that
//! meet at this pose alone have their closest pair's.
//!
//! **Where there is no tangent, one that is not real is handed on, and
//! nothing refuses** (E9; DUAL-DESIGN DL6, its last line): a derivative
//! decides nothing, and most readers of a meeting never read it.

use geom_core::{Band, Decide, Point3, Real, Vec3};

use super::polish::Hold;
use super::{Hit, Meeting, Parting, Root, Span};

/// The meeting at `point`, its places `on_a` and `on_b`, with the kind its
/// candidate says (`super::kind`) and the tangents of what it solves
/// (module docs).
pub(super) fn meeting<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    root: Root<T>,
    (point, on_a, on_b): (Point3<T>, Hit<T>, Hit<T>),
    band: Band,
) -> Meeting<T> {
    let kind = super::kind::of((a, b), root, (on_a, on_b), band);
    let inside = |[s, t]: [T; 2], [margin_a, margin_b]: [geom_core::MarginDiag; 2]| {
        (
            Hit::On {
                t: s,
                margin: margin_a,
            },
            Hit::On {
                t,
                margin: margin_b,
            },
        )
    };
    let (on_a, on_b) = match (root, on_a, on_b) {
        (Root::Own, ..) | (_, Hit::End(_), Hit::End(_)) => {
            return Meeting {
                point,
                on_a,
                on_b,
                kind,
            };
        }
        (_, Hit::On { t, margin }, Hit::End(end)) => {
            let t = beside_a_point(a, t, b.carrier().eval(b.at(Hit::End(end))));
            (Hit::On { t, margin }, on_b)
        }
        (_, Hit::End(end), Hit::On { t, margin }) => {
            let t = beside_a_point(b, t, a.carrier().eval(a.at(Hit::End(end))));
            (on_a, Hit::On { t, margin })
        }
        (
            Root::Contact(Parting { normal: n, .. }),
            Hit::On { t: s, margin },
            Hit::On { t, margin: m },
        ) => {
            let step = |[s, t]: [T; 2]| contact(a, b, (s, t), n);
            inside(
                T::found([s, t].map(Real::without_tangent), step),
                [margin, m],
            )
        }
        (Root::Crossing, Hit::On { t: s, margin }, Hit::On { t, margin: m }) => {
            let step = |[s, t]: [T; 2]| crossing(a, b, (s, t)).0;
            inside(
                T::found([s, t].map(Real::without_tangent), step),
                [margin, m],
            )
        }
        (Root::Unread, Hit::On { t: s, margin }, Hit::On { t, margin: m }) => {
            let step = |[s, t]: [T; 2]| at_an_angle((a, b), (s, t), (s, t), band);
            inside(
                T::found([s, t].map(Real::without_tangent), step),
                [margin, m],
            )
        }
        (Root::Beside, Hit::On { t: s, margin }, Hit::On { t, margin: m }) => {
            let step = |[s, t]: [T; 2]| at_an_angle((a, b), (s, t), polished(a, b, (s, t)), band);
            inside(
                T::found([s, t].map(Real::without_tangent), step),
                [margin, m],
            )
        }
    };
    // The point is the first curve's there, so it moves as that does.
    let [x, y, z] = T::found(
        [point.x, point.y, point.z].map(Real::without_tangent),
        |_| {
            let p = a.carrier().eval(a.at(on_a));
            [p.x, p.y, p.z]
        },
    );
    Meeting {
        point: Point3::new(x, y, z),
        on_a,
        on_b,
        kind,
    }
}

/// `t` with the tangent of the span's foot of `q`. The divisor is the
/// squared speed less the gap's part along the curve's bend, positive where
/// the curve's radius there is past the gap; a curve that small beside its
/// own centre has no foot to follow, and its tangent is not real.
fn beside_a_point<T: geom::StoresFoot>(span: &Span<'_, T>, t: T, q: Point3<T>) -> T {
    let [t] = T::found([t.without_tangent()], |[t]| [foot_step(span, t, q)]);
    t
}

/// The Newton step of the foot of `q` from `t`.
fn foot_step<T: Decide>(span: &Span<'_, T>, t: T, q: Point3<T>) -> T {
    let (p, d) = span.carrier().ders1(t);
    let w = q - p;
    w.dot(d) / (d.dot(d) - w.dot(span.carrier().deriv2(t)))
}

/// **The closest pair of two spans' carriers from `from`**, held to the
/// runs `hold` names and stepped where `keep` accepts the metres
/// ([`super::polish::pair_held`]): searched on the value channel, and
/// handed out with the tangents of what it solves. A side held at its run's
/// end moves as that end does, the other side as the foot of that end's
/// point, and a pair free on both sides as the crossing's equations say;
/// where those have no slope the tangent is not real.
pub(super) fn closest_pair<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    from: (T, T),
    keep: impl Fn(T::Value) -> bool,
    hold: (Hold<T>, Hold<T>),
) -> (T, T) {
    let value = |x: T| x.without_tangent();
    let held = |hold: Hold<T>| hold.map(|(lo, hi)| (value(lo), value(hi)));
    let (on_a, on_b) = (a.carrier().value_view(), b.carrier().value_view());
    let (s, t) = super::polish::pair_held(
        |s| on_a.ders1(s),
        |t| on_b.ders1(t),
        (value(from.0), value(from.1)),
        keep,
        (held(hold.0), held(hold.1)),
    );
    let [s, t] = T::found([s, t], |[s, t]| {
        match (end_of(s, hold.0), end_of(t, hold.1)) {
            (Some(s), Some(t)) => [s, t],
            (Some(s), None) => [s, foot_step(b, t, a.carrier().eval(s))],
            (None, Some(t)) => [foot_step(a, s, b.carrier().eval(t)), t],
            (None, None) => crossing(a, b, (s, t)).0,
        }
    });
    (s, t)
}

/// The end of its run that `x` is held at, the end's own value.
fn end_of<T: Decide>(x: T, hold: Hold<T>) -> Option<T> {
    let ends = |x: T| x.structure_ends().map(geom_core::Ends::pair);
    let at = ends(x)?;
    let (lo, hi) = hold?;
    [lo, hi].into_iter().find(|&end| ends(end) == Some(at))
}

/// The Newton step of the closest pair's two equations from `(s, t)`,
/// and its divisor over `|a′|²·|b′|²` (module docs).
fn crossing<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>, (s, t): (T, T)) -> ([T; 2], T) {
    let ((pa, da), (pb, db)) = (a.carrier().ders1(s), b.carrier().ders1(t));
    let (w, n) = (pb - pa, da.cross(db));
    let (bend_a, bend_b) = (w.dot(a.carrier().deriv2(s)), w.dot(b.carrier().deriv2(t)));
    let (aa, bb) = (da.dot(da), db.dot(db));
    let det = n.dot(n) + aa * bend_b - bb * bend_a - bend_a * bend_b;
    let step = [
        (w.cross(db).dot(n) + w.dot(da) * bend_b) / det,
        (w.cross(da).dot(n) + w.dot(db) * bend_a) / det,
    ];
    (step, det / (aa * bb))
}

/// The crossing's step at the pair `at`, not real where the pair `held`,
/// which no reading decided at an angle, may stand at none (module docs).
fn at_an_angle<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    held: (T, T),
    at: (T, T),
    band: Band,
) -> [T; 2] {
    let angle = super::walk::angle_past_turning(a, b, held, band);
    let apart = angle.min(crossing(a, b, held).1);
    T::found([at.0, at.1].map(Real::without_tangent), |[s, t]| {
        crossing(a, b, (s, t)).0
    })
    .map(|x| apart.select_le_zero(geom_core::poison(), x))
}

/// The root the walk's witness `(s, t)` stands beside.
fn polished<T: geom::StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, from: (T, T)) -> (T, T) {
    closest_pair((a, b), from, |_| true, (None, None))
}

/// The Newton step of the contact's two equations from `(s, t)`, in the
/// plane of normal `n` (module docs).
fn contact<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>, (s, t): (T, T), n: Vec3<T>) -> [T; 2] {
    let ((pa, da), (pb, db)) = (a.carrier().ders1(s), b.carrier().ders1(t));
    let (dda, ddb) = (a.carrier().deriv2(s), b.carrier().deriv2(t));
    let w = pb - pa;
    let (level, turn) = (w.dot(da), n.dot(da.cross(db)));
    let (level_s, level_t) = (w.dot(dda) - da.dot(da), db.dot(da));
    let (turn_s, turn_t) = (n.dot(dda.cross(db)), n.dot(da.cross(ddb)));
    let det = level_s * turn_t - level_t * turn_s;
    [
        (turn * level_t - level * turn_t) / det,
        (level * turn_s - turn * level_s) / det,
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod truth_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod digest_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod truth_of_the_closest_pair_rows;
