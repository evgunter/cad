//! **Two spirics that are one curve** ([`one_curve`]), and how two spans of it
//! meet ([`meet`]).
//!
//! A spiric is an oval that never crosses itself, so two spans of one meet as
//! two arcs of one conic do: along each run that they share, and at the ends
//! that meet. No piece about a run clears, so the walk cannot read them.
//!
//! **One oval has two statements**, `(axis, u, d)` and `(−axis, −u, −d)`, which
//! run it opposite ways ([`Curve3::Spiric`]): the two halves of a cut torus
//! hold their edge so. The point of the one at `v` is the other's at `−v`.
//!
//! **How far two statements part.** With `ρ = R + r·cos v`, `f = √(ρ² − d²)`
//! and `m = axis × u`, the oval is `(c + u·d) + m·f + axis·(r·sin v)`. Let
//! `σ = ±1` be the way the second runs, its data primed. Where each is read at
//! its own parameter for one `v`, the two points part by no more than
//!
//! ```text
//! |(c + u·d) − (c′ + u′·d′)| + |m − m′|·f_max + |f − f′| + |r·axis − σ·r′·axis′|
//! |f − f′| ≤ ((|R − R′| + |r − r′|)·(ρ_max + ρ′_max) + (|d| + |d′|)·||d| − |d′||)
//!            / (f_min + f′_min)
//! ```
//!
//! at every `v`: each `max` and `min` is over the whole turn, so two ovals that
//! agree along an arc and part beyond it are bounded by where they part. It holds
//! since `f² − f′² = (ρ − ρ′)(ρ + ρ′) − (d² − d′²)`, and `f_min > 0` on an oval.
//! The converse is not claimed: past the band the bound says nothing, and the
//! walk reads the pair.

use geom::{Curve3, StoresFoot};
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Sign};

use super::pose::{self, Sense};
use super::walk::PairWalkRead;
use super::{Found, MeetRefusal, Meetings, Span};

/// The most that two spirics part at one place, the second run as `sense`
/// says (module docs); `None` where either carrier is another kind.
pub(super) fn part<T: Decide>(a: &Curve3<T>, b: &Curve3<T>, sense: Sense) -> Option<T> {
    let (
        Curve3::Spiric {
            frame: f,
            ring: p,
            offset: d,
        },
        Curve3::Spiric {
            frame: g,
            ring: q,
            offset: e,
        },
    ) = (a, b)
    else {
        return None;
    };
    let ([major, minor], [major_b, minor_b]) = [p, q]
        .map(|ring| [ring.major_radius(), ring.minor_radius()])
        .into();
    let axis_b = match sense {
        Sense::Same => g.axis(),
        Sense::Opposite => -g.axis(),
    };
    let least = |major: T, minor: T, d: T| ((major - minor).powi(2) - d.powi(2)).sqrt();
    let most = ((major + minor).powi(2) - d.powi(2)).sqrt();
    let middles = (f.origin() + f.u_ref() * *d) - (g.origin() + g.u_ref() * *e);
    let across = f.axis().cross(f.u_ref()) - g.axis().cross(g.u_ref());
    let radii = (major - major_b).abs() + (minor - minor_b).abs();
    let (off, off_b) = (d.abs(), e.abs());
    let square = radii * (major + minor + major_b + minor_b) + (off + off_b) * (off - off_b).abs();
    let along = square / (least(major, minor, *d) + least(major_b, minor_b, *e));
    let up = f.axis() * minor - axis_b * minor_b;
    Some(middles.norm() + across.norm() * most + along + up.norm())
}

/// **Whether two spirics are one curve, and which way each runs**: the way in
/// which they part by the band's zero at most (`PairWalkRead::OneSpiric`).
/// `None` where neither is shown to be, which claims nothing.
pub(super) fn one_curve<T: Decide>(a: &Curve3<T>, b: &Curve3<T>, band: Band) -> Option<Sense> {
    [Sense::Same, Sense::Opposite].into_iter().find(|&sense| {
        part(a, b, sense).is_some_and(|part| {
            let read = decide(PairWalkRead::OneSpiric, Margin::of(part), band);
            matches!(read, Ok(Sign::Zero))
        })
    })
}

/// **The meetings of two spans of one spiric** (module docs): the ends of
/// each on the other, then the run. `None`, and the walk reads the pair, where
/// the two are not shown to be one.
pub(super) fn meet<T: StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Option<Result<Meetings<T>, MeetRefusal<T>>> {
    let sense = one_curve(a.carrier(), b.carrier(), band)?;
    let mut found = Found::default();
    for end in &pose::end_candidates(a, b, &[], band) {
        found.read_end(a, b, end, band);
    }
    Some(super::of_one_curve(found, (a, b), sense, None, band))
}
