//! **Whether two spans share a run, read between its stops** ([`shares_a_run`]):
//! a smaller question than where they meet ([`super::meet`]), for a pair whose
//! meeting is not read. No search is made.
//!
//! **A run of two spans can end only at a stop**: an end of either, or a knot of
//! either. Between two knots a spline is one rational piece, and a line, a conic
//! or a spiric is one piece whole. Two pieces that agree along a length agree
//! until one of them ends. So a run starts at one stop that stands on both spans
//! and goes on to another, and along the whole of a stretch between two
//! neighbours of these the spans share it or share no length of it.
//!
//! **One point of a stretch that stands clear of the other span shows that they
//! do not share it**, clear past the band, and of the span and not its carrier. So
//! the middle is asked, and then two points off it, since two curves can cross at
//! any one point. What this leaves is a stretch on
//! which every point asked is on the other span: it is taken for a run.
//!
//! **A touch is no run.** Two different curves can stand within the band of each
//! other along a part of a stretch, about a tangent touch. One clear point of
//! the stretch says that they are two curves, and says nothing of the touch.
//!
//! **Stops within the band's zero of each other are one stop**, and what is
//! between them is no stretch: it is no longer than one place (C5's stretch
//! rule, `crates/geom-brep/README.md`).
//!
//! **Closed spans.** One with a vertex has its two ends there: two stops a turn
//! apart. One with none ([`Span::endless`]) starts nowhere, so its stretches go
//! round: from each stop to the next, and from the last to the first a turn on.
//! With one stop that is the whole turn. With none, a run could only be the whole
//! of both, so the turn is asked where the other span has no ends either, and
//! where it has, they share none.

use geom::StoresFoot;
use geom_core::{Band, Margin, Point3, Real, Sign};

use super::{Hit, Span, SpanRefusal};

/// Where along a stretch the other span is read, in hundredths: its middle, then
/// a point to each side, neither the other's mirror. They are the current means:
/// which points are asked changes only which stretches are left to be taken for
/// runs.
const ASKED: [u32; 3] = [50, 30, 63];

/// A stretch along which two spans run together, by every point asked.
#[derive(Clone, Copy, Debug)]
pub struct Shared<T: Real> {
    /// A point of it.
    pub point: Point3<T>,
    /// Its parameter on each carrier, the first span's first.
    pub params: (T, T),
}

/// What [`shares_a_run`] found, and how.
#[derive(Clone, Debug)]
pub enum Stretches<T: Real> {
    /// They share no run: fewer than two stops stand on both.
    Stopless,
    /// They share no run: each of this many stretches has a clear point.
    Clear(usize),
    /// They share these.
    Shared(Vec<Shared<T>>),
    /// A stretch with no point clear, and one that is not read.
    Open(SpanRefusal),
}

/// A stop on both spans, by its parameter on the first.
struct Stop<T> {
    at: T,
    order: f64,
}

/// **Whether `a` and `b` share a run, and where** (module docs). A stop that is
/// not read to be on the other span counts as on it.
pub fn shares_a_run<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> Stretches<T> {
    // The first is the one with ends, where either has any.
    if !a.ended() && b.ended() {
        return match shares_a_run(b, a, band) {
            Stretches::Shared(runs) => Stretches::Shared(
                runs.into_iter()
                    .map(|run| Shared {
                        params: (run.params.1, run.params.0),
                        ..run
                    })
                    .collect(),
            ),
            other => other,
        };
    }
    let stops = stops((a, b), band);
    let (t0, t1) = a.params();
    let mut runs: Vec<(T, T)> = stops.windows(2).map(|w| (w[0].at, w[1].at)).collect();
    if !a.ended() {
        let turn = t1 - t0;
        runs.push(match (stops.first(), stops.last()) {
            (Some(first), Some(last)) => (last.at, first.at + turn),
            _ => (t0, t1),
        });
    }
    if runs.is_empty() {
        return Stretches::Stopless;
    }
    let count = runs.len();
    let mut shared = Vec::new();
    let mut open = None;
    for run in runs {
        match along((a, b), run, band) {
            Along::Clear => {}
            Along::Shared(run) => shared.push(run),
            Along::Open(why) => {
                open.get_or_insert(why);
            }
        }
    }
    match open {
        _ if !shared.is_empty() => Stretches::Shared(shared),
        Some(why) => Stretches::Open(why),
        None => Stretches::Clear(count),
    }
}

/// What one stretch reads.
enum Along<T: Real> {
    Clear,
    Shared(Shared<T>),
    Open(SpanRefusal),
}

/// The stretch `(from, to)` of `a`, read against `b` at each of [`ASKED`].
fn along<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (from, to): (T, T),
    band: Band,
) -> Along<T> {
    let near = middle(b);
    let (mut on, mut open) = (None, None);
    for share in ASKED {
        let t = T::station(from, to, share, 100_u32);
        let point = a.carrier().eval(t);
        match b.contact(point, near, band) {
            Ok(None) => return Along::Clear,
            Ok(Some(hit)) => {
                on.get_or_insert(Shared {
                    point,
                    params: (t, b.at(hit)),
                });
            }
            Err(why) => {
                open.get_or_insert(why);
            }
        }
    }
    match (open, on) {
        (Some(why), _) => Along::Open(why),
        (None, Some(run)) => Along::Shared(run),
        (None, None) => unreachable!("each point asked is clear, on the span or not read"),
    }
}

fn middle<T: StoresFoot>(span: &Span<'_, T>) -> T {
    let (t0, t1) = span.params();
    geom::mid_param(t0, t1)
}

/// The stops that stand on both spans, in the order of `a`'s parameter, those
/// within the band's zero of each other as one.
fn stops<T: StoresFoot>((a, b): (&Span<'_, T>, &Span<'_, T>), band: Band) -> Vec<Stop<T>> {
    let mut found: Vec<Stop<T>> = Vec::new();
    let mut push = |at: T| {
        let order = at.middle().unwrap_or(f64::NAN);
        found.push(Stop { at, order });
    };
    for (t, p) in own_stops(a) {
        if !matches!(b.contact(p, middle(b), band), Ok(None)) {
            push(t);
        }
    }
    for (_, p) in own_stops(b) {
        let near = middle(a);
        match a.contact(p, near, band) {
            Ok(None) => {}
            Ok(Some(hit @ (Hit::On { .. } | Hit::End(_)))) => push(a.at(hit)),
            Err(_) => {
                #[expect(
                    clippy::disallowed_methods,
                    reason = "where a stretch is taken to stop: a place to ask about, and no reading"
                )]
                let at = a.foot(p, near, band).seed();
                push(a.held_param(at));
            }
        }
    }
    found.sort_by(|x, y| x.order.total_cmp(&y.order));
    let one = |from: T, to: T| {
        let fast = geom::carrier_speed::speed_sup_between(a.carrier(), from, to);
        let gap = Margin::metered_sup(to - from, fast);
        geom_core::k_stats::decide(super::MeetRead::Stretch, gap, band)
            .is_ok_and(|sign| sign != Sign::Positive)
    };
    let mut apart: Vec<Stop<T>> = Vec::with_capacity(found.len());
    for stop in found {
        if !apart.last().is_some_and(|last| one(last.at, stop.at)) {
            apart.push(stop);
        }
    }
    // Round a span with no ends the last can be the first, a turn on.
    if !a.ended()
        && let [first, .., last] = apart.as_slice()
        && let (t0, t1) = a.params()
        && one(last.at, first.at + (t1 - t0))
    {
        apart.pop();
    }
    apart
}

/// `span`'s own stops, each its parameter and its point: its ends, and the knots
/// inside it.
fn own_stops<T: StoresFoot>(span: &Span<'_, T>) -> Vec<(T, Point3<T>)> {
    let (t0, t1) = span.params();
    let ends = (t0.middle(), t1.middle());
    let turn = span.carrier().period().map(|turn| turn.length());
    let mut stops: Vec<(T, Point3<T>)> = span.ends().collect();
    for knot in span.carrier().knot_breaks().into_iter().flatten() {
        // A span of a closed spline can hold a knot on the next copy of its turn.
        let copies = [None, turn, turn.map(|turn| T::zero() - turn)];
        for (nth, by) in copies.into_iter().enumerate() {
            if nth > 0 && by.is_none() {
                continue;
            }
            let t = by.map_or(knot, |by| knot + by);
            if let (Some(lo), Some(hi), Some(at)) = (ends.0, ends.1, t.middle())
                && lo < at
                && at < hi
            {
                stops.push((t, span.carrier().eval(t)));
            }
        }
    }
    stops
}
