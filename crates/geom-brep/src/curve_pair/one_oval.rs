//! **Two arcs of one spiric's oval** ([`meet`]): the walk's one-curve reading
//! of two spirics, as the pose's is two conics'. Two bodies cut by one plane
//! each hold the cut's oval, one the other way round, and no piece of a run
//! clears, so the bisection would spend its budget on them.
//!
//! **The parameter names the place.** A spiric's parameter is its torus's own
//! minor angle, so two spirics that are one oval agree at equal parameters, or
//! at opposite ones where the second is spelled with its axis, its plane's
//! normal and its offset turned round ([`Curve3::Spiric`]). So the stretch
//! that two arcs share is read off their parameters, on up to two copies a
//! turn apart (`runs_along`), and no foot is sought.
//!
//! **How far apart the two are is bounded where both arcs run**
//! ([`Oval::gap`]). With `P(v) = c + d·u + f(v)·m + r·sin v·a` and
//! `f² = ρ² − d²`, `ρ = R + r·cos v`, the distance at one `v` is at most
//!
//! `|Δ(c + d·u)| + |Δm|·f + |Δf| + |Δa|·r + |Δr|`, and
//! `|Δf| ≤ |Δρ|·√(1 + k²) + |Δd|·k`, `k` the larger `|d|/f`,
//!
//! since `Δ(f²) = Δρ·(ρ + ρ′) − Δd·(d + d′)` and a quotient of sums lies
//! between the two. **`k` is the pinch's charge**: near the torus's inner
//! equator a plane that stands `R − r` from the axis has `f` near zero, and
//! moving it moves the oval `k` times as far. It is read over the shared
//! stretch alone, so an arc clear of the pinch is not charged for it.
//!
//! **Only what the two share is read as one curve.** Past the stretch either
//! may leave the other's oval by more than the band, where the pinch is. They
//! meet nowhere there but at an arc's end: the terms with no `k` bound how far
//! the two tori are apart, so a point of both has one minor angle on either,
//! within what the band turns the tube, and an oval holds one point at it.
//! That is an oval, which never crosses itself, so nothing lies beside the
//! run as a spline's can (`walk`'s `beside_the_run`).
//!
//! Two arcs that share no stretch, that are not one curve along it, or whose
//! gap has no bound there are the walk's to read. A gap in the band refuses.

use geom::curves::boxes::ArcWindow;
use geom::{Curve3, StoresFoot};
use geom_core::k_stats::sealed;
use geom_core::period::Period;
use geom_core::{Band, Decide, MarginDiag, Point3, Sign, Vec3};

use super::pose::{Candidate, Root, Sense};
use super::runs_along::{Common, Off, by_turns, run_of};
use super::walk::PairWalkRead;
use super::{Found, MeetFault, MeetRefusal, Meetings, Span};

/// **A spiric's oval as the module's formula reads it**, in one of its two
/// spellings.
#[derive(Clone, Copy, Debug)]
pub(super) struct Oval<T: geom_core::Real> {
    centre: Point3<T>,
    axis: Vec3<T>,
    normal: Vec3<T>,
    /// `axis × normal`, one vector in either spelling.
    across: Vec3<T>,
    offset: T,
    major: T,
    minor: T,
}

impl<T: Decide> Oval<T> {
    /// `carrier`'s oval as it is stored; `None` for any other kind.
    pub(super) fn of(carrier: &Curve3<T>) -> Option<Self> {
        let Curve3::Spiric {
            frame,
            ring,
            offset,
        } = carrier
        else {
            return None;
        };
        Some(Self {
            centre: frame.origin(),
            axis: frame.axis(),
            normal: frame.u_ref(),
            across: frame.v_ref(),
            offset: *offset,
            major: ring.major_radius(),
            minor: ring.minor_radius(),
        })
    }

    /// The same oval in its other spelling, whose parameter runs back.
    fn turned_round(self) -> Self {
        Self {
            axis: -self.axis,
            normal: -self.normal,
            offset: T::zero() - self.offset,
            ..self
        }
    }

    /// `f` and `sin v` over the window.
    fn window(&self, (lo, hi): (T, T)) -> geom::SpiricWindow<T> {
        geom::spiric_window(self.major, self.minor, self.offset, &ArcWindow::new(lo, hi))
    }

    /// The least and the greatest speed within `half` of the parameter `mid`:
    /// `r·√(1 + (d·sin v/f)²)`.
    pub(super) fn speeds(&self, mid: T, half: T) -> (T, T) {
        let geom::SpiricWindow { f, sin } = self.window((mid - half, mid + half));
        let speed =
            |sine: T, f: T| self.minor * (T::one() + (self.offset * sine / f).powi(2)).sqrt();
        let least = sin.0.max(T::zero() - sin.1).max(T::zero());
        let most = sin.0.abs().max(sin.1.abs());
        (speed(least, f.1), speed(most, f.0))
    }

    /// **How far apart two ovals can be at one parameter of the window**
    /// (module docs), no rounding charged. Poison where `f` has no bound off
    /// zero there.
    pub(super) fn gap(&self, other: &Self, over: (T, T)) -> T {
        let (f, g) = (self.window(over).f, other.window(over).f);
        let k = (self.offset.abs() / f.0).max(other.offset.abs() / g.0);
        let (offset, minor) = (self.offset - other.offset, self.minor - other.minor);
        let rho = (self.major - other.major).abs() + minor.abs();
        let plane = (self.centre - other.centre)
            + (self.normal - other.normal) * self.offset
            + other.normal * offset;
        plane.norm()
            + (self.across - other.across).norm() * f.1.max(g.1)
            + rho * (T::one() + k.powi(2)).sqrt()
            + offset.abs() * k
            + (self.axis - other.axis).norm() * self.minor.max(other.minor)
            + minor.abs()
    }

    /// The farthest the oval's own terms reach from its centre: what their
    /// rounding is charged by.
    fn reach(&self) -> T {
        self.major + self.minor + self.offset.abs()
    }
}

/// The stretch that two arcs share: a parameter on each at its middle, its
/// length, and every stretch the two may share.
struct Stretch<T> {
    middle: (T, T),
    length: MarginDiag,
    over: Vec<(T, T)>,
}

/// **The stretch that the arcs `a` and `b` share**, by their parameters, the
/// second's read `sense` along the first's; `None` where they share none.
///
/// # Errors
///
/// [`run_of`]'s.
fn shared<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    sense: Sense,
    ovals: [&Oval<T>; 2],
    band: Band,
) -> Result<Option<Stretch<T>>, geom_core::Indeterminate> {
    let along = |t: T| match sense {
        Sense::Same => t,
        Sense::Opposite => T::zero() - t,
    };
    let ((a0, a1), (b0, b1)) = (a.params(), b.params());
    let (first, last) = match sense {
        Sense::Same => (b0, b1),
        Sense::Opposite => (along(b1), along(b0)),
    };
    let turn = Period::new(T::tau());
    let (mid_a, mid_b) = (geom::mid_param(a0, a1), geom::mid_param(first, last));
    // Where one is the whole turn, all of the other is shared.
    let on_b = !a.ended() && b.ended();
    let copies = if on_b {
        vec![Common::whole((first, last))]
    } else if b.ended() {
        let by = turn.beside(mid_b, mid_a) - mid_b;
        by_turns((a0, a1), (first + by, last + by), Off::none())
    } else {
        vec![Common::whole((a0, a1))]
    };
    let oval = ovals[usize::from(on_b)];
    let lengths: Vec<_> = copies
        .iter()
        .map(|copy| copy.length(|mid, half| oval.speeds(mid, half)))
        .collect();
    let Some((which, length)) = run_of(&lengths, band)? else {
        return Ok(None);
    };
    let t = copies[which].middle();
    // Inside the other too, so within half a turn of its middle.
    let middle = if on_b {
        (turn.beside(t, mid_a), along(t))
    } else {
        (t, along(turn.beside(t, mid_b)))
    };
    let over = (copies.iter().map(Common::ends))
        .filter(|&(lo, hi)| {
            !matches!(
                super::compare(PairWalkRead::Common, lo, hi),
                Some(Sign::Positive | Sign::Zero)
            )
        })
        .collect();
    Ok(Some(Stretch {
        middle,
        length,
        over,
    }))
}

/// **The meetings of two arcs of one oval** (module docs): their ends', and
/// the run they share. `None` where the two are the walk's to read.
///
/// # Errors
///
/// The gap in the band.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a stretch or a gap that does not make the two one curve leaves the pair to the walk, which reads by its own record (ledger row F84); one that does is spliced whole"
)]
pub(super) fn meet<T: StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Option<Meetings<T>>, MeetRefusal<T>> {
    let (Some(one), Some(other)) = (Oval::of(a.carrier()), Oval::of(b.carrier())) else {
        return Ok(None);
    };
    let alike = super::compare(PairWalkRead::Common, one.axis.dot(other.axis), T::zero());
    let (sense, other) = match alike {
        Some(Sign::Positive) => (Sense::Same, other),
        Some(Sign::Negative) => (Sense::Opposite, other.turned_round()),
        Some(Sign::Zero) | None => return Ok(None),
    };
    let stretch = sealed(|| shared((a, b), sense, [&one, &other], band));
    let Ok(Some(Stretch {
        middle: (ta, tb),
        length,
        over,
    })) = stretch.look()
    else {
        let _walked = stretch.dropped_under("F84");
        return Ok(None);
    };
    let (at, length) = (
        Candidate {
            point: a.carrier().eval(*ta),
            ta: *ta,
            tb: *tb,
            bound: None,
            root: Root::Own,
        },
        *length,
    );
    let gap = (over.iter())
        .map(|&over| one.gap(&other, over))
        .fold(T::zero(), T::max);
    let reach = one.reach() + other.reach();
    let read = sealed(|| super::pose::one_by_gap(gap, reach, band));
    let walks = match read.look() {
        Ok(one) => !one,
        Err(MeetFault::Escalated(open)) => open.margin.is_invalid(),
        Err(_) => false,
    };
    if walks {
        let _walked = (stretch.dropped_under("F84"), read.dropped_under("F84"));
        return Ok(None);
    }
    let _shared = stretch.splice();
    read.splice()?;
    let mut found = Found::default();
    for end in &super::pose::end_candidates(a, b, &[], band) {
        found.read_end(a, b, end, band);
    }
    Ok(Some(super::along_a_run(
        found,
        (a, b),
        sense,
        (at, length),
        band,
    )))
}
