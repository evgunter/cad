//! The walk's reading of two arcs of one spiric's oval ([`super::one_oval`]):
//! they share a run wherever their parameters overlap, in either spelling, and
//! two ovals the band can tell apart, or that a section's plane has two of,
//! share none.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Frame, RingTorus, StoresFoot};
use geom_core::sym::{ParamSymbol, with_session};
use geom_core::{Band, Interval, Point3, Real, Sym, SymBudget, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::one_oval::Oval;
use super::{Hit, MeetFault, MeetRefusal, Meetings, Sense, Span, SpanEnd, meet};

type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

/// The torus every row cuts.
const RING: (f64, f64) = (2.0, 1.0);

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The oval that the plane `offset` along `x` cuts from the torus about `y`,
/// as its two spellings state it.
#[derive(Clone, Copy, Debug)]
struct At {
    centre: Vec3<f64>,
    axis: Vec3<f64>,
    normal: Vec3<f64>,
    offset: f64,
}

impl At {
    fn new(offset: f64) -> Self {
        Self {
            centre: Vec3::new(0.0, 0.0, 0.0),
            axis: Vec3::new(0.0, 1.0, 0.0),
            normal: Vec3::new(1.0, 0.0, 0.0),
            offset,
        }
    }

    /// The same oval run the other way.
    fn back(self) -> Self {
        Self {
            axis: -self.axis,
            normal: -self.normal,
            offset: -self.offset,
            ..self
        }
    }

    /// Turned by `angle` about the plane's normal.
    fn turned(self, angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        let axis = self.axis * c + self.normal.cross(self.axis) * s;
        Self { axis, ..self }
    }

    fn oval<T: Real>(self) -> Curve3<T> {
        self.oval_at(T::from_f64(self.offset))
    }

    fn oval_at<T: Real>(self, offset: T) -> Curve3<T> {
        let v = |v: Vec3<f64>| Vec3::new(v.x, v.y, v.z).map(T::from_f64);
        Curve3::Spiric {
            frame: Frame::new(
                Point3::origin() + v(self.centre),
                v(self.axis),
                v(self.normal),
            ),
            ring: RingTorus::fixture_at(RING.0, RING.1, Tol::witness())
                .lifted(&geom_core::lift::Embed),
            offset,
        }
    }
}

fn met(
    (a, over_a): (&Curve3<f64>, (f64, f64)),
    (b, over_b): (&Curve3<f64>, (f64, f64)),
) -> Met<f64> {
    meet(&Span::new(a, over_a), &Span::new(b, over_b), band())
}

/// The run the two share: the sense they were read in, and its middle's
/// parameter on each.
fn run<T: StoresFoot>(met: &Met<T>, label: &str) -> (Sense, T, T) {
    let Ok(met) = met else {
        panic!("{label}: the run is read: {met:?}")
    };
    let inside = met.points.iter().find_map(|m| match (m.on_a, m.on_b) {
        (Hit::On { t, .. }, Hit::On { t: s, .. }) => Some((t, s)),
        _ => None,
    });
    let (t, s) = inside.unwrap_or_else(|| panic!("{label}: a middle inside both: {met:?}"));
    (met.shared.unwrap(), t, s)
}

fn shares_none(met: &Met<f64>) -> bool {
    match met {
        Ok(met) => met.shared.is_none() && !met.points.iter().any(super::Meeting::inside_both),
        Err(refusal) => refusal.shared.is_none(),
    }
}

/// **Two arcs of one oval share a run wherever their parameters overlap by a
/// length**, on any turn, the second spelled either way: its middle is one
/// point, inside both, in the overlap. Two that overlap nowhere share none and
/// are never read as one. Red where the walk reads no oval first: each pair
/// that overlaps spends its budget.
#[test]
fn two_arcs_of_one_oval_share_a_run_where_their_parameters_overlap() {
    let mut rng = fuzz::start("curve_pair::one_oval_rows::arcs");
    let (mut ran, mut apart) = (0, 0);
    for i in 0..fuzz::scaled(60) {
        let at = At::new(rng.range(-0.95, 0.95));
        let back = rng.below(2) == 0;
        let arc = |rng: &mut Rng| {
            let from = rng.range(-7.0, 7.0);
            (from, from + rng.range(0.3, 5.5))
        };
        let (over_a, over_b) = (arc(&mut rng), arc(&mut rng));
        let (a, b) = (at.oval(), if back { at.back() } else { at }.oval());
        // The second's interval along the first, and the longest overlap of its
        // copies with it.
        let along = if back { (-over_b.1, -over_b.0) } else { over_b };
        let shared = (-6..=6)
            .map(|k| f64::from(k) * TAU)
            .map(|by| over_a.1.min(along.1 + by) - over_a.0.max(along.0 + by))
            .fold(f64::MIN, f64::max);
        let label = format!("{i}: {at:?} back {back} {over_a:?} {over_b:?}");
        if shared.abs() < 1e-2 {
            continue;
        }
        let got = met((&a, over_a), (&b, over_b));
        if shared < 0.0 {
            apart += 1;
            assert!(shares_none(&got), "{label}: {got:?}");
            continue;
        }
        ran += 1;
        let (sense, t, s) = run(&got, &label);
        let says = if back { Sense::Opposite } else { Sense::Same };
        assert_eq!(sense, says, "{label}");
        assert!(over_a.0 < t && t < over_a.1, "{label}: {t} on the first");
        assert!(over_b.0 < s && s < over_b.1, "{label}: {s} on the second");
        let off = (a.eval(t) - b.eval(s)).norm();
        assert!(off < 1e-13, "{label}: one point: {off:e}");
        // Every end of either that lies on the other is a meeting.
        let ends = got.unwrap().points.len() - 1;
        assert!(ends >= 2, "{label}: {ends} ends");
    }
    assert!(ran >= 20 && apart >= 2, "{ran} ran, {apart} apart");
}

/// **A whole oval holds all of an arc of it**, and all of itself.
#[test]
fn a_closed_oval_holds_an_arc_of_it() {
    let at = At::new(0.5);
    let (a, b) = (at.oval(), at.back().oval());
    let closed = Span::new(&a, (-PI, PI)).endless();
    let turned = Span::new(&b, (0.0, TAU)).endless();
    let arc = Span::new(&b, (2.0, 5.0));
    for (label, got) in [
        ("closed × arc", meet(&closed, &arc, band())),
        ("arc × closed", meet(&arc, &closed, band())),
        ("closed × closed", meet(&closed, &turned, band())),
    ] {
        let (sense, t, s) = run(&got, label);
        assert_eq!(sense, Sense::Opposite, "{label}");
        let off = [(a.eval(t), b.eval(s)), (b.eval(t), a.eval(s))].map(|(p, q)| (p - q).norm());
        assert!(off[0].min(off[1]) < 1e-13, "{label}: {off:?}");
    }
}

/// **Two arcs of one oval that only end together meet at those ends**: the two
/// halves of it, one spelled back, whose stored spans read alike.
#[test]
fn two_halves_of_one_oval_meet_at_their_two_ends() {
    let at = At::new(0.5);
    let (a, b) = (at.oval(), at.back().oval());
    for (label, other, over) in [("spelled back", &b, (0.0, PI)), ("as it is", &a, (PI, TAU))] {
        let got = met((&a, (0.0, PI)), (other, over)).unwrap();
        assert!(got.shared.is_none(), "{label}: {got:?}");
        assert_eq!(got.points.len(), 2, "{label}: {got:?}");
        for m in &got.points {
            assert!(matches!((m.on_a, m.on_b), (Hit::End(_), Hit::End(_))));
        }
    }
    // One end alone.
    let got = met((&a, (0.0, 1.0)), (&b, (-2.0, -1.0))).unwrap();
    assert!(got.shared.is_none());
    assert!(
        matches!(got.points[..], [m] if matches!(
            (m.on_a, m.on_b),
            (Hit::End(SpanEnd::Stop), Hit::End(SpanEnd::Stop))
        )),
        "{got:?}"
    );
}

/// **An oval moved within the zero is the oval; moved into the gap it refuses;
/// and moved past the escalation it is another**: its centre along its plane's
/// normal and along its axis, its plane, and its axis turned in its plane, each
/// by a length at its farthest.
#[test]
fn an_oval_moved_past_the_band_is_another() {
    let zero = band().zero();
    let at = At::new(0.5);
    let over = (1.0, 2.0);
    type Move = fn(At, f64) -> At;
    let moves: [(&str, Move); 4] = [
        ("centre along the normal", |at, by| At {
            centre: at.normal * by,
            ..at
        }),
        ("centre along the axis", |at, by| At {
            centre: at.axis * by,
            ..at
        }),
        ("offset", |at, by| At {
            offset: at.offset + by,
            ..at
        }),
        ("tilt", |at, by| at.turned(by / (RING.0 + RING.1))),
    ];
    for (what, moved) in moves {
        for back in [false, true] {
            let got = |by: f64| {
                let other = moved(at, by * zero);
                let (a, b) = (at.oval(), if back { other.back() } else { other }.oval());
                let over_b = if back { (-over.1, -over.0) } else { over };
                [met((&a, over), (&b, over_b)), met((&b, over_b), (&a, over))]
            };
            let label = |by| format!("{what} by {by} zeros, back {back}");
            for read in got(0.5) {
                let _ = run(&read, &label(0.5));
            }
            for read in got(1.5) {
                assert!(
                    matches!(&read, Err(refusal) if matches!(refusal.fault, MeetFault::Escalated(_))),
                    "{}: {read:?}",
                    label(1.5)
                );
            }
            for read in got(20.0) {
                assert!(shares_none(&read), "{}: {read:?}", label(20.0));
            }
        }
    }
}

/// **The section's other oval, and the oval's mirror image about the axis, are
/// other curves**, however each is spelled: nothing of either is near.
#[test]
fn a_sections_two_ovals_and_an_ovals_mirror_image_are_not_one() {
    let at = At::new(0.5);
    // The same plane, `m` turned round; and the plane as far on the other side.
    let other = At {
        normal: -at.normal,
        offset: -at.offset,
        ..at
    };
    let mirrored = At {
        offset: -at.offset,
        ..at
    };
    let about = At {
        normal: -at.normal,
        ..at
    };
    for (label, second) in [("other", other), ("mirrored", mirrored), ("about", about)] {
        for second in [second, second.back()] {
            for over in [(-3.0, 3.0), (0.2, 6.0)] {
                let got = met((&at.oval(), (-3.0, 3.0)), (&second.oval(), over)).unwrap();
                assert!(
                    got.shared.is_none() && got.points.is_empty(),
                    "{label} {second:?}: {got:?}"
                );
            }
        }
    }
}

/// **Near the pinch the reading claims only what its bound holds.** The plane
/// stands `n` zeros inside the torus's inner equator, where the oval's speed
/// grows without bound: two copies are one curve while there is an oval, and a
/// copy whose plane moved half a zero is one clear of the pinch and never
/// through it, though it be on the shorter of two stretches. Past the equator there is no oval, and nothing is claimed.
#[test]
fn near_the_pinch_two_copies_are_one_only_where_the_bound_holds() {
    let zero = band().zero();
    let equator = RING.0 - RING.1;
    let (through, clear) = ((2.0, 4.0), (-1.0, 1.0));
    for n in [1.0, 10.0, 1000.0] {
        let at = At::new(equator - n * zero);
        let nearer = At::new(at.offset - 0.5 * zero);
        for (label, over) in [("through", through), ("clear", clear)] {
            let _ = run(
                &met((&at.oval(), over), (&at.back().oval(), (-over.1, -over.0))),
                &format!("{n} zeros in, {label}"),
            );
        }
        let _ = run(
            &met((&at.oval(), clear), (&nearer.oval(), clear)),
            &format!("{n} zeros in, moved, clear"),
        );
        let moved = met((&at.oval(), through), (&nearer.oval(), through));
        assert!(shares_none(&moved), "{n} zeros in, moved: {moved:?}");
        // Two long arcs that share two stretches, the shorter through the
        // pinch.
        let (long, round) = ((-2.0, 4.0), (2.5, 8.2));
        let _ = run(
            &met((&at.oval(), long), (&at.oval(), round)),
            &format!("{n} zeros in, two stretches"),
        );
        let moved = met((&at.oval(), long), (&nearer.oval(), round));
        assert!(
            shares_none(&moved),
            "{n} zeros in, moved, two stretches: {moved:?}"
        );
        let past = At::new(equator + n * zero);
        let none = met((&past.oval(), through), (&past.back().oval(), (-4.0, -2.0)));
        assert!(none.is_err(), "{n} zeros past: {none:?}");
    }
}

/// **The gap holds how far apart two ovals are at each parameter of the
/// window, and the speeds hold the oval's**, over ovals near one another and
/// planes near the pinch.
/// Red where the pinch's factor is dropped.
#[test]
fn the_gap_and_the_speeds_hold_what_is_sampled() {
    let mut rng = fuzz::start("curve_pair::one_oval_rows::bounds");
    for _ in 0..fuzz::scaled(400) {
        let step = 10f64.powf(rng.range(-9.0, -4.0));
        let mut by = || rng.range(-1.0, 1.0) * step;
        let (centre, offset, angle) = (Vec3::new(by(), by(), by()), by(), by());
        // From the middle of the hole to `1e-3` of the inner equator.
        let at = At::new(1.0 - 10f64.powf(rng.range(-3.0, -0.1)));
        let other = At {
            centre,
            offset: at.offset - offset.abs(),
            ..at
        }
        .turned(angle);
        let mid = rng.range(-4.0, 4.0);
        let half = 10f64.powf(rng.range(-2.0, 0.4));
        let (a, b): (Curve3<f64>, Curve3<f64>) = (at.oval(), other.oval());
        let (one, two) = (Oval::of(&a).unwrap(), Oval::of(&b).unwrap());
        let gap = one.gap(&two, (mid - half, mid + half));
        let (slow, fast) = one.speeds(mid, half);
        for i in 0..=200 {
            let v = mid + half * (f64::from(i) / 100.0 - 1.0);
            let far = (a.eval(v) - b.eval(v)).norm();
            assert!(
                far <= gap * (1.0 + 1e-6) + 1e-14,
                "{at:?} {other:?} at {v}: {far:e} > {gap:e}"
            );
            let speed = a.ders1(v).1.norm();
            assert!(
                slow * (1.0 - 1e-9) <= speed && speed <= fast * (1.0 + 1e-9),
                "{at:?} at {v}: {speed} outside {slow}..{fast}"
            );
        }
    }
}

/// **Two copies of one oval are one over any box on their plane**: the gap is
/// zero at every member, which no enclosure of it says.
#[test]
fn two_copies_share_a_run_over_a_box_on_their_plane() {
    type Boxed = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (0.49, 0.51);
    let (got, _) = with_session(budget, || {
        let p = Boxed::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        let at = At::new(0.5);
        let (a, b) = (at.oval_at(p), at.back().oval_at(Boxed::zero() - p));
        let k = Boxed::from_f64;
        let met = meet(
            &Span::new(&a, (k(0.5), k(2.5))),
            &Span::new(&b, (k(-3.5), k(-1.0))),
            band(),
        );
        run(&met, "boxed").0
    });
    assert_eq!(got, Sense::Opposite);
}
