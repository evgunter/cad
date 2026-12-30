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
use geom_core::k_stats::{Wanting, one_sided};
use geom_core::{Band, Decide, Margin, SizedPass};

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
    let (least, most) = geom::spiric_f_range(major, minor, *d);
    let (least_b, _) = geom::spiric_f_range(major_b, minor_b, *e);
    let middles = (f.origin() + f.u_ref() * *d) - (g.origin() + g.u_ref() * *e);
    let across = f.axis().cross(f.u_ref()) - g.axis().cross(g.u_ref());
    let radii = (major - major_b).abs() + (minor - minor_b).abs();
    let (off, off_b) = (d.abs(), e.abs());
    let square = radii * (major + minor + major_b + minor_b) + (off + off_b) * (off - off_b).abs();
    let along = square / (least + least_b);
    let up = f.axis() * minor - axis_b * minor_b;
    Some(middles.norm() + across.norm() * most + along + up.norm())
}

/// Why a pair not shown to be one curve leaves nothing where the walk answers
/// ([`one_sided`]).
const WALKED: &str = "the walk reads the same spans by the same rule (C5) and finds where they meet \
                      or refuses for want of it; whether they are said to be one curve it does \
                      not ask, and that is left open beside its answer (`OneCurve::members`)";

/// **How two spirics were read for one curve** ([`one_curve`]).
pub(super) struct OneCurve {
    /// The way in which they are shown to be one, the second run so.
    pub(super) sense: Option<Sense>,
    /// What was left undecided on the way, off the record: a refusal of the
    /// walk's rests on it.
    pub(super) wanting: Wanting,
    /// Of that, what some member may read as one curve: an answer of the walk's
    /// that says two rests on it ([`super::Meetings::shared`]).
    pub(super) members: Wanting,
}

/// **Whether two spirics are one curve, and which way the second runs**: the
/// way in which they part by the band's zero at most
/// (`PairWalkRead::OneSpiric`). Not shown claims nothing, and is the walk's to
/// read.
pub(super) fn one_curve<T: Decide>(a: &Curve3<T>, b: &Curve3<T>, band: Band) -> OneCurve {
    let (mut wanting, mut members) = (Wanting::default(), Wanting::default());
    let sense = [Sense::Same, Sense::Opposite].into_iter().find(|&sense| {
        part(a, b, sense).is_some_and(|part| {
            let read = one_sided(PairWalkRead::OneSpiric, Margin::of(part), band, WALKED);
            wanting.note(&read);
            if read.undecided().is_some_and(|open| open.may_be_zero()) {
                members.note(&read);
            }
            let shown = read.prunes(SizedPass::Zero).is_some();
            if shown {
                // On the record: the answer rests on it.
                let _ = read.rests();
            }
            shown
        })
    });
    OneCurve {
        sense,
        wanting,
        members,
    }
}

/// **The meetings of two spans of one spiric** (module docs), the second run as
/// `sense` says: the ends of each on the other, then the run.
///
/// # Errors
///
/// As [`super::meet`].
pub(super) fn meet<T: StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    sense: Sense,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let mut found = Found::default();
    for end in &pose::end_candidates(a, b, &[], band) {
        found.read_end(a, b, end, band);
    }
    super::of_one_curve(found, (a, b), sense, None, band)
}
