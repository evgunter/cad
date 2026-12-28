//! **How a face stands off its tangent plane at a point, to second order**
//! ([`off_plane`]), by its second form.
//!
//! The face is, near the point, the graph over the plane of half its second form:
//! how far it stands off along the normal, out along the unit tangent `d`, is
//! `q(d)·s²/2`, where `q` is its normal section. `q` is a quadratic form of the
//! plane, and the signs of its greatest and its least value say all of it:
//!
//! - of one sign, the face stands on one side of the plane all round the point,
//!   and meets it at the point alone;
//! - one zero, it stands to one side and touches the plane along a line;
//! - opposite signs, it goes through the plane, along the two lines on which `q`
//!   vanishes;
//! - both zero, it is the plane to second order.
//!
//! The two extremes hang on no choice of axes, and they alone are decided. They
//! are read off the form's trace and determinant in the plane, which no axis of
//! the plane is in: with `M` the form's matrix in space and `n` the normal,
//! `tr M − n·M·n` and `n·adj(M)·n`. The extreme farther from zero is half the
//! trace and the root together, of one sign, and the other is the determinant
//! over it. So a rod's bend along its ruling, zero by its form, is zero over a box
//! of any width, where a difference of two equal lengths would be as wide as the
//! box.

use geom_core::k_stats::sealed;
use geom_core::{Band, Decide, Lever, NonzeroSign, Sign, UnitVec3, Vec3};

use crate::bound_side::FaceBend;

geom_core::decisions! {
    /// How a face stands off its tangent plane to second order.
    pub enum FormRead {
        /// How far the face stands over the plane where it stands highest: its
        /// second form's greatest value, times half the square of the arm, in
        /// metres.
        Most,
        /// The same where it stands lowest, by the form's least value.
        Least,
    }
}

/// **How a face stands off its tangent plane at a point**, to second order
/// ([`off_plane`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum OffPlane<T: geom_core::Real> {
    /// It does not bend off the plane to the band.
    Same,
    /// It stands on this side of the plane, along the normal, all round the point.
    Clear(NonzeroSign),
    /// It touches the plane along a line and stands on this side of it everywhere
    /// else.
    Touch(NonzeroSign),
    /// It goes through the plane along these two lines, both ways from the point.
    Cross([UnitVec3<T>; 2]),
}

/// **How the face bent by `bend` stands off its tangent plane** of unit normal
/// `n`, read `reach` out or as far as its smallest radius of curvature, the
/// shorter. `None` where the bend is not certified ([`FaceBend::Fitted`]).
///
/// # Errors
///
/// [`FormRead`], where an extreme is in the band or open over the box.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, door: the two extremes are decided in the order that spells them best, and put on the record whole, the greatest first"
)]
pub(crate) fn off_plane<T: Decide>(
    n: UnitVec3<T>,
    bend: FaceBend<T>,
    reach: Lever<T>,
    band: Band,
) -> Result<Option<OffPlane<T>>, geom_core::decision::Escalation<FormRead>> {
    let normal = n.get();
    let Some((form, by)) = bend.form(normal) else {
        return Ok(None);
    };
    let half = T::from_f64(0.5);
    let columns = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|axis| form * axis);
    let mean = by * trace(columns, normal) * half;
    // The face's factor outside the products of its matrix: a determinant that is
    // zero by the matrix alone is so whatever the factor is.
    let product = by.powi(2) * determinant(columns, normal);
    // Half how far apart the extremes are: a sum of squares, and not the root of
    // the mean's square less the determinant, which a wide box takes below zero.
    let (u, v) = n.orthonormal_basis();
    let along = |x: Vec3<T>, y: Vec3<T>| by * x.dot(form * y);
    let (lean, uv) = ((along(u, u) - along(v, v)) * half, along(u, v));
    let swing = (lean.powi(2) + uv.powi(2)).sqrt();
    let arm = crate::bound_side::arm_within([bend.radius(), None], reach);
    // Which extreme is the farther from zero is a way to spell the two: each is
    // the one value by either.
    let up = mean.middle().is_none_or(|mean| mean >= 0.0);
    let farther = if up { mean + swing } else { mean - swing };
    let at = |read, value: T, arm| {
        let stood = geom_brep::parting(normal * value, normal, arm);
        sealed(|| crate::validate::decide(read, stood, band))
    };
    // An extreme at the arm, or zero by a `bound` on it, read `reach` out, that a
    // box decides where the arm or a quotient hides a zero by form.
    let stands = |read, value: T, bound: T| {
        let own = at(read, value, arm);
        if own.look().is_ok() {
            return own;
        }
        let out = at(read, bound, reach);
        if matches!(out.look(), Ok(Sign::Zero)) {
            let _ = own.superseded();
            return out;
        }
        let _ = out.dropped_under("F104");
        own
    };
    let (first, second) = if up {
        (FormRead::Most, FormRead::Least)
    } else {
        (FormRead::Least, FormRead::Most)
    };
    // The arm is no longer than the reach.
    let far = stands(first, farther, farther);
    // Nearer zero than one that is zero, it has no quotient to be read by.
    let near = if matches!(far.look(), Ok(Sign::Zero)) {
        let nearer = mean + mean - farther;
        (stands(second, nearer, nearer), nearer)
    } else {
        // The farther stands past the escalation at the arm, so the nearer stands
        // no farther than the two's product over it.
        let past = band.escalate_width().times(geom_core::lit!(2.0)).at::<T>();
        let bound = product * reach.length().powi(2) / past;
        let nearer = product / farther;
        (stands(second, nearer, bound), nearer)
    };
    let (near, nearer) = near;
    let (high, low) = if up { (far, near) } else { (near, far) };
    let (high, low) = (high.splice(), low.splice());
    let (high, low) = (high?, low?);
    let (most, least) = if up {
        (farther, nearer)
    } else {
        (nearer, farther)
    };
    // The axes of the form. Either spelling is the one line, and the one taken
    // is the one that no cancellation shortens.
    let steep = lean.middle().is_some_and(|lean| lean >= 0.0);
    let axis = |of_most: bool| {
        let long = if steep { swing + lean } else { swing - lean };
        let along = match (of_most, steep) {
            (true, true) | (false, false) => (long, if of_most { uv } else { -uv }),
            (true, false) => (uv, long),
            (false, true) => (-uv, long),
        };
        UnitVec3::along(u * along.0 + v * along.1)
    };
    Ok(Some(match (high, low) {
        (Sign::Zero, Sign::Zero) => OffPlane::Same,
        (Sign::Positive, Sign::Positive) => OffPlane::Clear(NonzeroSign::Positive),
        (Sign::Negative, _) => OffPlane::Clear(NonzeroSign::Negative),
        (Sign::Positive, Sign::Zero) => OffPlane::Touch(NonzeroSign::Positive),
        (Sign::Zero, _) => OffPlane::Touch(NonzeroSign::Negative),
        (Sign::Positive, Sign::Negative) => {
            let (over, under) = (axis(true).get(), axis(false).get());
            let (p, q) = (over * (-least).sqrt(), under * most.sqrt());
            OffPlane::Cross([p + q, p - q].map(UnitVec3::along))
        }
    }))
}

/// The trace, in the plane square to the unit `n`, of the symmetric matrix of
/// columns `m`.
fn trace<T: Decide>(m: [Vec3<T>; 3], n: Vec3<T>) -> T {
    let [x, y, z] = m;
    x.x + y.y + z.z - (x * n.x + y * n.y + z * n.z).dot(n)
}

/// The determinant, in the plane square to the unit `n`, of the symmetric matrix
/// of columns `m`.
fn determinant<T: Decide>([x, y, z]: [Vec3<T>; 3], n: Vec3<T>) -> T {
    (y.cross(z) * n.x + z.cross(x) * n.y + x.cross(y) * n.z).dot(n)
}
