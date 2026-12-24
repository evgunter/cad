//! **Two spans shown apart**: a proof that every point of one is past the
//! band from every point of the other, asked before the search for where
//! they meet ([`super::meet`]).
//!
//! The search gives out where two long spans run close beside each other,
//! since it looks for a meeting on every pair of pieces it cannot clear.
//! This asks one question and looks for nothing: each span is a chain of
//! Bézier pieces ([`Pieces`]), and two chains are apart where their control
//! nets are, piece by piece ([`nets::search`]).
//!
//! **What "apart" means.** Every distance is definitely past the band's
//! escalation, with no margin asked past that. Anything less is *not
//! shown* ([`NotApart`]), and never "they touch": [`super::meet`] says
//! where two spans meet.
//!
//! **What it reads.** A line, a circle, an ellipse and a spline, in any
//! mix. A spiric has no rational form, and is not read
//! ([`NotApart::Unread`]).
//!
//! **The plane** is where the spans lie, and it chooses which strips are
//! asked: across a leg of a net, in the plane. The proof does not rest on
//! it. A strip bounds the way between two pieces in space whatever its
//! direction, so spans off the plane are shown apart or not shown, and
//! never shown apart wrongly.

pub mod nets;

use geom::Curve3;
use geom_core::interval::Interval;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign, SpanLocate, Vec3};

use super::Span;
use nets::{Net, Node, Run, Unclear, Way, across, between, search, strip};

geom_core::decisions! {
    /// How far two edges stand apart.
    pub enum PairApartRead {
        /// The least way read between two edges, past the band.
        Clear,
    }
}

/// How many pairs of pieces, or of runs of them, one pair of spans may
/// have read.
const PAIR_VISITS: usize = 1 << 14;

/// Why two spans were not shown apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NotApart {
    /// A span has no pieces: its carrier is a spiric, or a value of it is
    /// not read.
    Unread,
    /// A point of one lies within the band's escalation of a point of the
    /// other: they meet, or their gap is in the band.
    Within,
    /// The readings ran out, or the coordinates resolve no finer: nothing
    /// is known of the gap.
    Spent,
    /// The least way read was not decided past the band.
    InBand(Indeterminate),
}

/// **A span as Bézier pieces**, each node an enclosure of its scalar's
/// bracket: what [`Pieces::apart`] reads, built once for a span read
/// against many.
#[derive(Clone, Debug)]
pub struct Pieces(Run<3>);

impl Pieces {
    /// The pieces of `span`, its two ends holding the points the span
    /// names there too ([`Span::joined`]); `None` where it has none
    /// ([`NotApart::Unread`]).
    pub fn of<T: Decide>(span: &Span<'_, T>) -> Option<Self> {
        let (t0, t1) = span.params();
        let mut pieces = match span.carrier() {
            Curve3::Line(_) => vec![vec![
                Weighted::on(span.carrier().eval(t0)),
                Weighted::on(span.carrier().eval(t1)),
            ]],
            Curve3::Circle(_) | Curve3::Ellipse(_) => arcs(span.carrier(), (t0, t1))?,
            Curve3::Nurbs(curve) => spline(curve, (t0, t1))?,
            Curve3::Periodic(curve) => {
                let view = curve.clamped_view(outer((t0, t1))?).ok()?;
                spline(&view, (t0, t1))?
            }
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
        Some(Self(Run::over(&nets)?))
    }

    /// **Whether the two spans are apart** (module docs), `normal` their
    /// plane's: the least way found between them, decided once.
    ///
    /// # Errors
    ///
    /// [`NotApart`], and never [`NotApart::Unread`].
    pub fn apart<T: Decide>(
        &self,
        other: &Self,
        normal: Vec3<T>,
        band: Band,
    ) -> Result<(), NotApart> {
        let [x, y, z] = [normal.x, normal.y, normal.z].map(|c| {
            c.structure_ends()
                .map_or(0.0, |ends| 0.5 * ends.lo() + 0.5 * ends.hi())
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
        let least =
            search((&self.0, &other.0), need, PAIR_VISITS, size, way).map_err(|why| match why {
                Unclear::Within => NotApart::Within,
                Unclear::Spent | Unclear::Resolved => NotApart::Spent,
            })?;
        match decide(PairApartRead::Clear, Margin::<T>::bound(least), band) {
            Ok(Sign::Positive) => Ok(()),
            Ok(_) => Err(NotApart::Within),
            Err(diag) => Err(NotApart::InBand(diag.erased())),
        }
    }
}

/// **Whether `a` and `b` are apart** (module docs), `normal` their
/// plane's: [`Pieces::apart`] on the pieces of each.
///
/// # Errors
///
/// [`NotApart`].
pub fn apart<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<(), NotApart> {
    let [a, b] = [Pieces::of(a), Pieces::of(b)].map(|p| p.ok_or(NotApart::Unread));
    a?.apart(&b?, normal, band)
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
    let step = (t1 - t0) / T::from_f64(f64::from(count));
    let at = |k: u32| {
        if k == count {
            t1
        } else {
            t0 + step * T::from_f64(f64::from(k))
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
fn spline<T: Decide>(curve: &geom::NurbsCurve3<T>, span: (T, T)) -> Option<Vec<Vec<Weighted<T>>>> {
    let degree = curve.degree();
    let runs: Vec<(f64, usize)> = curve
        .knot_values()
        .runs()
        .map(|(value, times)| (value.value_channel(), times))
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
    let pieces: Vec<Vec<_>> = breaks
        .windows(2)
        .enumerate()
        .filter(|(_, ends)| a <= ends[0] && ends[1] <= b)
        .map(|(k, _)| (k * degree..=(k + 1) * degree).map(node).collect())
        .collect();
    (!pieces.is_empty()).then_some(pieces)
}

#[cfg(test)]
#[path = "apart_rows.rs"]
mod rows;
