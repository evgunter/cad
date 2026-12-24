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
//! **The plane** is where the spans lie, and it chooses which strips are
//! asked: across a leg of a net, in the plane. The proof does not rest on
//! it. A strip bounds the way between two pieces in space whatever its
//! direction, so spans off the plane are shown apart or not shown, and
//! never shown apart wrongly.

pub mod nets;
mod parts;

use geom::Curve3;
use geom_core::interval::Interval;
use geom_core::{Band, Decide, Point3, SpanLocate, Vec3};

use super::Span;
use nets::{Net, Node, Run, Way, across, between, search, strip};
pub(super) use parts::parts;

/// How many pairs of pieces, or of runs of them, one pair of spans may
/// have read.
const PAIR_VISITS: usize = 1 << 14;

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
/// band's escalation (module docs), `normal` their plane's.
///
/// # Errors
///
/// [`NotApart`].
pub(super) fn least_way<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<f64, NotApart> {
    let [a, b] = [pieces(a), pieces(b)].map(|run| run.ok_or(NotApart::Unread));
    let (a, b) = (a?, b?);
    let [x, y, z] = [normal.x, normal.y, normal.z].map(|c| {
        c.structure_ends()
            .map_or(0.0, |ends| geom_core::mid_param(ends.lo(), ends.hi()))
    });
    // Across `d` in the plane: `n × d`.
    let turned = |d: [f64; 3]| {
        [
            y * d[2] - z * d[1],
            z * d[0] - x * d[2],
            x * d[1] - y * d[0],
        ]
    };
    let need = band.escalate();
    let size = |b: &nets::Box<3>| {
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
    search((&a, &b), need, PAIR_VISITS, size, way).map_err(|_| NotApart::NotShown)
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
        Curve3::Periodic(curve) => spline(
            &curve.clamped_view(outer(span.params())?).ok()?,
            span.params(),
        ),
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

/// **A spline's Bézier pieces over `(t0, t1)`**, by knot insertion at its
/// scalar ([`geom::NurbsCurve3::refine_knots`]). A span whose ends are
/// wider than points is cut outside them, so its pieces hold it.
fn spline<T: Decide>(curve: &geom::NurbsCurve3<T>, span: (T, T)) -> Option<Vec<Bezier<T>>> {
    let degree = curve.degree();
    let knots: Vec<(T, usize)> = curve.knot_values().runs().collect();
    let runs: Vec<(f64, usize)> = knots
        .iter()
        .map(|&(value, times)| (value.value_channel(), times))
        .collect();
    let (&(lo, _), &(hi, _)) = (runs.first()?, runs.last()?);
    let (a, b) = outer(span)?;
    let (a, b) = (a.max(lo), b.min(hi));
    if degree == 0 || !(lo <= a && a < b && b <= hi) {
        return None;
    }
    let mut breaks: Vec<f64> = runs.iter().map(|&(v, _)| v).chain([a, b]).collect();
    breaks.sort_by(f64::total_cmp);
    breaks.dedup();
    let mut add = Vec::new();
    for &x in breaks.iter().filter(|&&x| lo < x && x < hi) {
        let have = runs.iter().find(|&&(v, _)| v == x).map_or(0, |&(_, m)| m);
        add.extend(core::iter::repeat_n(x, degree.checked_sub(have)?));
    }
    let cut = if add.is_empty() {
        curve.clone()
    } else {
        curve.refine_knots(&add).ok()?
    };
    let (points, weights) = (cut.control(), cut.weights());
    if points.len() != (breaks.len() - 1) * degree + 1 {
        return None;
    }
    let node = |k: usize| {
        let (p, w) = (points[k], weights[k]);
        Weighted {
            at: [p.x * w, p.y * w, p.z * w],
            weight: w,
            held: None,
        }
    };
    // The parameter a break stands for: the span's own end, or its knot.
    let at = |x: f64| {
        if x == a {
            return Some((span.0, 0));
        }
        if x == b {
            return Some((span.1, 0));
        }
        let knot = runs.iter().position(|&(v, _)| v == x)?;
        Some(knots[knot])
    };
    let pieces: Vec<Bezier<T>> = breaks
        .windows(2)
        .enumerate()
        .filter(|(_, ends)| a <= ends[0] && ends[1] <= b)
        .map(|(k, ends)| {
            let ((from, times), (to, _)) = (at(ends[0])?, at(ends[1])?);
            Some(Bezier {
                net: (k * degree..=(k + 1) * degree).map(node).collect(),
                run: (from, to),
                creased: times >= degree,
            })
        })
        .collect::<Option<_>>()?;
    (!pieces.is_empty()).then_some(pieces)
}

#[cfg(test)]
#[path = "apart_rows.rs"]
mod rows;
