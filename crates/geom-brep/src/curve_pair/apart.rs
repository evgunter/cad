//! **Two spans shown apart by their control nets**: a proof that every
//! point of one is past the band from every point of the other, under
//! [`super::apart_past_ends`].
//!
//! Each span is a chain of Bézier pieces, and two chains are apart where
//! their control nets are, piece by piece ([`nets::search`]). Two pieces
//! that run side by side are parted across themselves once they are flat to
//! within their gap, so two long spans close beside each other take as many
//! pieces as the square root of the gap asks.
//!
//! **What it reads.** A line, a circle, an ellipse and a spline, in any
//! mix. A spiric has no rational form, and a value with no bracket has no
//! net: neither is read ([`NotApart::Unread`]).
//!
//! **A normal**, where the caller names one, chooses more of the strips
//! that are asked: across a leg of a net, square to the normal. The proof
//! does not rest on it. A strip bounds the way between two pieces in space
//! whatever its direction, so spans that lie on no one plane are shown
//! apart or not shown, and never shown apart wrongly.

pub mod nets;
mod parts;

use geom::Curve3;
use geom_core::interval::Interval;
use geom_core::{Band, Decide, Point3, SpanLocate, Vec3};

use super::Span;
use nets::{Net, Node, Run, Way, across, between, search, strip};
pub use parts::PartsUnread;
pub(super) use parts::parts;

/// How many pairs of pieces, or of runs of them, one pair of spans may
/// have read.
// work-bound: cap — the two spans are not shown apart (`NotApart::NotShown`), and the reader who asked says undecided
pub(super) const PAIR_VISITS: usize = 1 << 14;

/// Why two spans were not shown apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NotApart {
    /// A span has no pieces: its carrier is a spiric, or a value of it is
    /// not read. Nothing was asked.
    Unread,
    /// They come within the band's escalation, or the readings ran out
    /// before that was settled.
    NotShown,
}

/// **The least way read between `a` and `b`**, in metres and past the
/// band's escalation (module docs), `normal` that of the surface they lie on
/// somewhere along `a`, in at most `visits` readings.
///
/// # Errors
///
/// [`NotApart`].
pub(super) fn least_way<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    normal: Option<Vec3<T>>,
    visits: usize,
    band: Band,
) -> Result<f64, NotApart> {
    let [a, b] = [pieces(a), pieces(b)].map(|run| run.ok_or(NotApart::Unread));
    let (a, b) = (a?, b?);
    let normal = normal.map(|normal| {
        [normal.x, normal.y, normal.z].map(|c| {
            c.structure_ends()
                .map_or(0.0, |ends| geom_core::mid_param(ends.lo(), ends.hi()))
        })
    });
    // Across `d`, square to the normal: `n × d`.
    let turned = |d: [f64; 3]| {
        normal.map(|[x, y, z]| {
            [
                y * d[2] - z * d[1],
                z * d[0] - x * d[2],
                x * d[1] - y * d[0],
            ]
        })
    };
    let need = band.escalate();
    let size = |b: &nets::Extents<3>| {
        b.iter()
            .fold(0.0f64, |most, side| most.max(side.1 - side.0))
    };
    let way = |a: &Run<3>, b: &Run<3>, _: &mut usize| {
        let boxes = between(a.bounds(), b.bounds(), [1.0; 3]);
        let (Some(p), Some(q)) = (a.piece(), b.piece()) else {
            return Way::AtLeast(boxes);
        };
        if boxes > need {
            return Way::AtLeast(boxes);
        }
        if across(a.bounds(), b.bounds()) <= need {
            return Way::Within;
        }
        let points = |net: &Net<3>| net.nodes().iter().map(Node::point).collect::<Vec<_>>();
        Way::AtLeast(strip(&points(p), &points(q), turned))
    };
    search((&a, &b), need, visits, size, way).map_err(|_| NotApart::NotShown)
}

/// **A span as Bézier pieces**, each node an enclosure of its scalar's
/// bracket, its two ends holding the points the span names there too
/// ([`Span::joined`]); `None` where it has none ([`NotApart::Unread`]).
fn pieces<T: Decide>(span: &Span<'_, T>) -> Option<Run<3>> {
    let (t0, t1) = span.params();
    let nets = |pieces: Vec<Bezier<T>>| pieces.into_iter().map(|piece| piece.net).collect();
    let mut pieces: Vec<Vec<Weighted<T>>> = match span.carrier() {
        Curve3::Line(_) => vec![vec![
            Weighted::on(span.carrier().eval(t0)),
            Weighted::on(span.carrier().eval(t1)),
        ]],
        Curve3::Circle(_) | Curve3::Ellipse(_) => arcs(span.carrier(), (t0, t1))?,
        Curve3::Nurbs(_) | Curve3::Periodic(_) => nets(splines(span)?),
        Curve3::Spiric { .. } => return None,
    };
    let (start, stop) = span.end_points();
    pieces.first_mut()?.first_mut()?.hold(start);
    pieces.last_mut()?.last_mut()?.hold(stop);
    let nets = pieces
        .into_iter()
        .map(|net| {
            Net::new(
                net.into_iter()
                    .map(Weighted::lifted)
                    .collect::<Option<_>>()?,
            )
        })
        .collect::<Option<Vec<_>>>()?;
    Run::over(&nets)
}

/// One Bézier piece of a spline span.
struct Bezier<T: Decide> {
    net: Vec<Weighted<T>>,
    /// The parameters it runs over.
    run: (T, T),
    /// Whether it starts at a crease of the carrier.
    creased: bool,
}

/// A spline span's pieces, in order; `None` for any other carrier, or
/// where it has none.
fn splines<T: Decide>(span: &Span<'_, T>) -> Option<Vec<Bezier<T>>> {
    match span.carrier() {
        Curve3::Nurbs(curve) => spline(curve, span.params()),
        Curve3::Periodic(curve) => {
            let ((t0, t1), (lo, hi)) = (span.params(), outer(span.params())?);
            let view = curve.clamped_view((own(lo, t0), own(hi, t1))).ok()?;
            spline(&view, span.params())
        }
        _ => None,
    }
}

/// A node at the span's scalar, homogeneous, the enclosure of what it was
/// widened to beside it.
struct Weighted<T: Decide> {
    at: [T; 3],
    weight: T,
    held: Option<Point3<T>>,
}

impl<T: Decide> Weighted<T> {
    fn on(p: Point3<T>) -> Self {
        Self {
            at: [p.x, p.y, p.z],
            weight: T::one(),
            held: None,
        }
    }

    /// The node widened to hold `p` as well.
    fn hold(&mut self, p: Point3<T>) {
        self.held = Some(p);
    }

    fn lifted(self) -> Option<Node<3>> {
        let lift = |x: T| {
            x.structure_ends()
                .map(|ends| Interval::from_bounds(ends.lo(), ends.hi()))
        };
        let weight = lift(self.weight)?;
        let mut at = [lift(self.at[0])?, lift(self.at[1])?, lift(self.at[2])?];
        if let Some(p) = self.held {
            for (x, held) in at.iter_mut().zip([p.x, p.y, p.z]) {
                *x = x.enclosure_hull(lift(held)? * weight);
            }
        }
        Some(Node { at, weight })
    }
}

/// A span's parameters as points that hold it: its start's lower end and
/// its stop's upper.
fn outer<T: Decide>((t0, t1): (T, T)) -> Option<(f64, f64)> {
    Some((t0.structure_ends()?.lo(), t1.structure_ends()?.hi()))
}

/// A cut's value at the scalar, `x` the outer bound of the run's end `end`:
/// the end itself where that is a point.
fn own<T: Decide>(x: f64, end: T) -> T {
    match end.point_value() {
        Some(at) if at == x => end,
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
        //   place: the outer bound of a run's end that is no point
        _ => T::from_f64(x),
    }
}

/// **A conic's pieces over `(t0, t1)`**, each a rational quadratic of a
/// quarter turn at most. On an arc of turn `φ` from `P`, the weight
/// between its ends is `cos(φ/2)`, and the weighted node there is
/// `P·cos(φ/2) + P′·sin(φ/2)`, on the tangent at `P`: it asks nothing of
/// the centre, and both terms keep a box's width once.
fn arcs<T: Decide>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Option<Vec<Vec<Weighted<T>>>> {
    let (lo, hi) = outer((t0, t1))?;
    let turns = (hi - lo) / core::f64::consts::FRAC_PI_2;
    if !(turns > 0.0 && turns <= 5.0) {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // one to five
    let count = turns.ceil() as u32;
    let step = (t1 - t0) / T::integer(count);
    let at = |k: u32| {
        if k == count {
            t1
        } else {
            t0 + step * T::integer(k)
        }
    };
    let (sin, cos) = (step * T::from_f64(0.5)).sin_cos();
    Some(
        (0..count)
            .map(|k| {
                let (p, along) = (carrier.eval(at(k)), carrier.deriv(at(k)));
                let node = |p: T, d: T| p * cos + d * sin;
                vec![
                    Weighted::on(p),
                    Weighted {
                        at: [node(p.x, along.x), node(p.y, along.y), node(p.z, along.z)],
                        weight: cos,
                        held: None,
                    },
                    Weighted::on(carrier.eval(at(k + 1))),
                ]
            })
            .collect(),
    )
}

/// **A spline's Bézier pieces over `(t0, t1)`**, one for each knot span
/// that the run meets, cut from that span's own window
/// ([`SpanLocate::restrict_windows`]). The first and the last are found by
/// bisection, so a short run of a long spline takes as long as the run's own
/// spans are many. A run whose ends are wider than points is
/// cut outside them, so its pieces hold it.
fn spline<T: Decide>(curve: &geom::NurbsCurve3<T>, span: (T, T)) -> Option<Vec<Bezier<T>>> {
    let (degree, knots) = (curve.degree(), curve.knot_values());
    if degree == 0 || !knots.is_point() {
        return None;
    }
    let held = knots.values();
    let (a, b) = outer(span)?;
    let (a, b) = (
        a.max(held.first()?.point_value()?),
        b.min(held.last()?.point_value()?),
    );
    let mut pieces = Vec::new();
    let spans = degree..held.len().checked_sub(degree + 1)?;
    let before = |x: f64, or_at: bool| {
        held.partition_point(|knot| {
            (knot.point_value()).is_some_and(|knot| knot < x || (or_at && knot == x))
        })
    };
    let (first, last) = (before(a, true).saturating_sub(1), before(b, false));
    for index in first.max(spans.start)..last.min(spans.end) {
        let Some(window) = curve.span(index) else {
            continue;
        };
        let (lo, hi) = (held[index].point_value()?, held[index + 1].point_value()?);
        let (from, to) = (a.max(lo), b.min(hi));
        if from >= to {
            continue;
        }
        let nodes: Vec<[T; 4]> = (window.span().window())
            .map(|k| {
                let (p, w) = (curve.control()[k], curve.held_weights()[k]);
                [p.x * w, p.y * w, p.z * w, w]
            })
            .collect();
        let lines: [Vec<T>; 4] = core::array::from_fn(|c| nodes.iter().map(|n| n[c]).collect());
        let start = if from == lo {
            held[index]
        } else {
            own(a, span.0)
        };
        let stop = if to == hi {
            held[index + 1]
        } else {
            own(b, span.1)
        };
        let [x, y, z, w] = T::restrict_windows(
            lines.each_ref().map(Vec::as_slice),
            window.span(),
            held,
            (from, to),
            (start, stop),
        );
        let creased = || {
            let copies = held[..=index].iter().rev();
            copies
                .take_while(|knot| knot.point_value() == Some(lo))
                .count()
                >= degree
        };
        pieces.push(Bezier {
            net: (0..=degree)
                .map(|k| Weighted {
                    at: [x[k], y[k], z[k]],
                    weight: w[k],
                    held: None,
                })
                .collect(),
            run: (
                if from == a { span.0 } else { held[index] },
                if to == b { span.1 } else { held[index + 1] },
            ),
            creased: from > a && creased(),
        });
    }
    (!pieces.is_empty()).then_some(pieces)
}

#[cfg(test)]
#[path = "apart_rows.rs"]
mod rows;
