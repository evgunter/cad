//! **How two faces that share a tangent plane at a point part to second
//! order** ([`parting`]): by the difference of their two second forms.
//!
//! Each face is, near the point, the graph over the tangent plane of half its
//! second form. So how far the one stands over the other, along the shared
//! normal and out along the unit tangent `d`, is `q(d)·s²/2`, where `q` is the
//! difference of the two normal sections. `q` is a quadratic form of the plane,
//! and the signs of its greatest and its least value say all of it:
//!
//! - of one sign, the one face stands over the other on every side of the point,
//!   and they meet at the point alone;
//! - one zero, they part to one side and touch along a line;
//! - opposite signs, they cross, along the two lines on which `q` vanishes;
//! - both zero, they are one to second order, which says nothing of whether they
//!   are one face.
//!
//! The two extremes hang on no choice of axes, and they alone are decided. They
//! are read off the form's trace and determinant in the plane, which no axis of
//! the plane is in: with `M` the difference's matrix in space and `n` the shared
//! normal, `tr M − n·M·n` and `n·adj(M)·n`, the second expanded over the two faces
//! so that neither's scale is inside a product that is zero by itself. The
//! extreme farther from zero is half the trace and the root together, of one
//! sign, and the other is the determinant over it. So a rod's bend along its ruling, zero by its form, is
//! zero over a box of any width, where a difference of two equal lengths would
//! be as wide as the box.

use geom_core::k_stats::sealed;
use geom_core::{Band, Decide, Lever, Mat3, NonzeroSign, Sign, UnitVec3, Vec3};

use crate::bound_side::FaceBend;

geom_core::decisions! {
    /// How two faces with one tangent plane part to second order.
    pub enum FormRead {
        /// How far the one face stands over the other where it stands
        /// highest: the greatest value of the two second forms' difference,
        /// times half the square of the arm, in metres.
        Most,
        /// The same where it stands lowest, by the form's least value.
        Least,
    }
}

/// **How one face stands over another at a point where their tangent planes are
/// one**, to second order ([`parting`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Parting<T: geom_core::Real> {
    /// The two bend alike to the band: to second order they are one.
    Same,
    /// The first stands on this side of the second all round the point, along
    /// the shared normal.
    Clear(NonzeroSign),
    /// They touch along `line`, both ways from the point, and the first stands on
    /// `side` of the second everywhere else.
    Touch {
        /// The line that they touch along.
        #[cfg_attr(
            not(test),
            expect(dead_code, reason = "a pierce and two vertices read it next")
        )]
        line: UnitVec3<T>,
        /// The side of the second that the first is on beside it.
        side: NonzeroSign,
    },
    /// They cross along the two `lines`, both ways from the point.
    Cross {
        /// The lines that they cross along.
        lines: [UnitVec3<T>; 2],
        /// The tangent along which the first stands highest over the second. It
        /// and its opposite are inside the two of the four wedges between the
        /// lines where the first is over the second.
        #[cfg_attr(
            not(test),
            expect(dead_code, reason = "a pierce and two vertices read it next")
        )]
        over: UnitVec3<T>,
    },
}

/// **How the face bent by `a` parts from the one bent by `b`** at a point where
/// `n` is unit normal to both, read `reach` out or as far as either's smallest
/// radius of curvature, the shorter. `None` where a bend is not certified
/// ([`FaceBend::Fitted`]).
///
/// # Errors
///
/// [`FormRead`], where an extreme is in the band or open over the box.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, door: the two extremes are decided in the order that spells them best, and put on the record whole, the greatest first"
)]
pub(crate) fn parting<T: Decide>(
    n: UnitVec3<T>,
    [a, b]: [FaceBend<T>; 2],
    reach: Lever<T>,
    band: Band,
) -> Result<Option<Parting<T>>, geom_core::decision::Escalation<FormRead>> {
    let normal = n.get();
    let (Some((a_form, a_by)), Some((b_form, b_by))) = (a.form(normal), b.form(normal)) else {
        return Ok(None);
    };
    let half = T::from_f64(0.5);
    let (a_cols, b_cols) = (columns(a_form), columns(b_form));
    let mean = (a_by * trace(a_cols, normal) - b_by * trace(b_cols, normal)) * half;
    // The determinant of the difference, each face's factor outside the products
    // of its matrix: one that is zero by the matrices alone is so whatever the
    // factors are.
    let product = a_by.powi(2) * polar(a_cols, a_cols, normal)
        - (a_by * b_by) * polar(a_cols, b_cols, normal) * T::from_f64(2.0)
        + b_by.powi(2) * polar(b_cols, b_cols, normal);
    // Half how far apart the extremes are: a sum of squares, and not the root of
    // the mean's square less the determinant, which a wide box takes below zero.
    let (u, v) = n.orthonormal_basis();
    let along = |x: Vec3<T>, y: Vec3<T>| a_by * x.dot(a_form * y) - b_by * x.dot(b_form * y);
    let (lean, uv) = ((along(u, u) - along(v, v)) * half, along(u, v));
    let swing = (lean.powi(2) + uv.powi(2)).sqrt();
    let arm = [a.radius(), b.radius()]
        .into_iter()
        .flatten()
        .map(Lever::curvature_radius)
        .fold(reach, Lever::min);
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
        let _ = out.dropped_under("F102");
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
        let past = T::from_f64(2.0 * band.escalate());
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
        (Sign::Zero, Sign::Zero) => Parting::Same,
        (Sign::Positive, Sign::Positive) => Parting::Clear(NonzeroSign::Positive),
        (Sign::Negative, _) => Parting::Clear(NonzeroSign::Negative),
        (Sign::Positive, Sign::Zero) => Parting::Touch {
            line: axis(false),
            side: NonzeroSign::Positive,
        },
        (Sign::Zero, _) => Parting::Touch {
            line: axis(true),
            side: NonzeroSign::Negative,
        },
        (Sign::Positive, Sign::Negative) => {
            let (over, under) = (axis(true), axis(false));
            let (p, q) = (over.get() * (-least).sqrt(), under.get() * most.sqrt());
            Parting::Cross {
                lines: [p + q, p - q].map(UnitVec3::along),
                over,
            }
        }
    }))
}

/// The columns of `form`.
fn columns<T: Decide>(form: Mat3<T>) -> [Vec3<T>; 3] {
    [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|axis| form * axis)
}

/// The trace, in the plane square to the unit `n`, of the symmetric matrix of
/// columns `m`.
fn trace<T: Decide>(m: [Vec3<T>; 3], n: Vec3<T>) -> T {
    let [x, y, z] = m;
    x.x + y.y + z.z - (x * n.x + y * n.y + z * n.z).dot(n)
}

/// **The determinant in the plane square to the unit `n`, as a product of two
/// symmetric matrices** of columns `a` and `b`: the determinant itself where they
/// are one matrix, and `det(a + b) = polar(a, a) + 2·polar(a, b) + polar(b, b)`.
fn polar<T: Decide>(a: [Vec3<T>; 3], b: [Vec3<T>; 3], n: Vec3<T>) -> T {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    let twice = (ay.cross(bz) + by.cross(az)).dot(n) * n.x
        + (az.cross(bx) + bz.cross(ax)).dot(n) * n.y
        + (ax.cross(by) + bx.cross(ay)).dot(n) * n.z;
    twice * T::from_f64(0.5)
}
