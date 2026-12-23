//! **The tangent a meeting is handed out with** ([`Meeting`]).
//!
//! A meeting's parameters are found by a closed form, a subdivision or a
//! search, and on the way a tangent can be lost: a polish re-enters its
//! iterate as a point (`super::polish`), a subdivision's root is a
//! constant, and so is the place a walk offers. So no tangent is taken
//! from the way the parameters were found. It is read here, for every
//! meeting, from the equations the meeting solves, at its own parameters
//! held fixed ([`geom::StoresFoot::carried`]). No value moves, and a scalar
//! with no tangent reads nothing here.
//!
//! **Which equations** is the candidate's [`Root`], said by the reading that
//! found it. With `w` the vector from the first curve's point to the
//! second's, `a′` and `b′` the curves' derivatives:
//!
//! - **A crossing** solves the closest pair's: `w` square to `a′` and to
//!   `b′`. One Newton step from the pair is the implicit derivative. Its
//!   divisor is `|a′ × b′|²` with the terms in `w·a″` and `w·b″`, which a
//!   polish's Gauss–Newton step leaves out: a pair the band reads as
//!   meeting can stand apart by the band's zero, and without them the
//!   tangent is off by the gap times the curvature over the squared sine.
//!   What holds it off zero is proved for a polished pair by its move
//!   (`curve_pair_pose_move`: the squared sine past twice the curvatures
//!   times the gap and the escalation), and in a plane is the residual that
//!   changes sign through the root, the curves bending square to any gap.
//! - **A contact** of two curves in the plane of normal `n` solves
//!   `a′·w = 0` and `n·(a′ × b′) = 0`: the two points level
//!   along the common tangent, and the two tangents parallel. A crossing's
//!   equations are singular there. These divide by the curves' relative
//!   curvature, and what decides that is not zero is what decided one
//!   double root rather than a run of them: two circles' centres apart
//!   (`curve_pair_pose_centres`, the relative curvature being the centres'
//!   distance over the two radii's product), a conic's swing beside a line
//!   (`curve_pair_pose_swing`), and in the subdivision the touch's own
//!   second derivative, held off zero over its piece
//!   (`curve_pair_coplanar_sub_convex`).
//! - **A meeting at the other span's end** solves the foot's: `w` square to
//!   the one tangent.
//! - **A pair that no reading decided at an angle** ([`Root::Unread`]: every
//!   candidate of the walk, a closed form's root found by reflecting a
//!   known one, and the two roots about a slanted touch) is read as a
//!   crossing where the sine there is past the turn the curves can make
//!   within the band (`walk::angle_past_turning`) and the crossing's
//!   divisor is positive, as it is at a least distance, and has no tangent
//!   where either is not. Over an enclosure that cannot tell, it is the crossing's,
//!   whose divisor holds zero wherever the sine may be zero, and the
//!   tangent is then the whole line.
//!
//! **A touch's tangent is the one with the touch held.** Whether it lasts
//! as the inputs move is not asked: a derivative is of the body the build
//! gated, at fixed topology (ERROR-DESIGN E4), and where that holds is a
//! certificate's to say. The line `y = 1 + p` against the unit circle has
//! its contact, the place where the two are level and parallel, at `x = 0`
//! on both sides of `p = 0`, so both tangents there are zero. A crossing is
//! read the same way: two lines that meet at this pose alone have their
//! closest pair's.
//!
//! **Where there is no tangent, one that is not real is handed on, and
//! nothing refuses** (E9; DUAL-DESIGN DL6, its last line): a derivative
//! decides nothing, and most readers of a meeting never read it.

use geom_core::{Band, Decide, Point3, Vec3};

use super::{Hit, Meeting, Root, Span};

/// The meeting at `point`, its places `on_a` and `on_b`, with the tangents
/// of what it solves (module docs).
pub(super) fn meeting<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    root: Root<T>,
    (point, on_a, on_b): (Point3<T>, Hit<T>, Hit<T>),
    band: Band,
) -> Meeting<T> {
    let (on_a, on_b) = match (root, on_a, on_b) {
        (Root::Own, ..) | (_, Hit::End(_), Hit::End(_)) => {
            return Meeting { point, on_a, on_b };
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
            _,
            Hit::On {
                t: s,
                margin: margin_a,
            },
            Hit::On { t, margin },
        ) => {
            let [s, t] = T::carried([s, t], |[s, t]| match root {
                Root::Contact(n) => contact(a, b, (s, t), n),
                Root::Unread => {
                    let past = super::walk::angle_past_turning(a, b, (s, t), band);
                    let none = geom_core::poison();
                    let (step, det) = crossing(a, b, (s, t));
                    let apart = past.min(det);
                    step.map(|x| apart.select_le_zero(none, x))
                }
                Root::Own | Root::Crossing => crossing(a, b, (s, t)).0,
            });
            (
                Hit::On {
                    t: s,
                    margin: margin_a,
                },
                Hit::On { t, margin },
            )
        }
    };
    // The point is the first curve's there, so it moves as that does.
    let [x, y, z] = T::carried([point.x, point.y, point.z], |_| {
        let p = a.carrier().eval(a.at(on_a));
        [p.x, p.y, p.z]
    });
    Meeting {
        point: Point3::new(x, y, z),
        on_a,
        on_b,
    }
}

/// `t` with the tangent of the span's foot of `q`.
fn beside_a_point<T: geom::StoresFoot>(span: &Span<'_, T>, t: T, q: Point3<T>) -> T {
    let [t] = T::carried([t], |[t]| {
        let (p, d) = span.carrier().ders1(t);
        [(q - p).dot(d) / d.dot(d)]
    });
    t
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
mod review_rows;
