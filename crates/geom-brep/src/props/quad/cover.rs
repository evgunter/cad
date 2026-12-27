//! **A face across its chart's seam, on one net.**
//!
//! A spline chart closed in a channel is its knot rectangle repeated along
//! that channel (C4), and a face's boundary may run past the seam in it.
//! The trimmed lane reads one net over one knot domain, so the face is given
//! one: the chart's own net repeated over every lap the boundary touches
//! ([`trim_in_cover`]).
//!
//! What stands between that net and the chart in its cover, and where each
//! part is charged:
//!
//! - **The closure gap.** The two boundary rows of a closed channel agree in
//!   the band and not to the bit. The one row the repeated net has at a seam
//!   is their hull, so each side's patch lies in what the lane reads, and so
//!   does every wall that joins them.
//! - **The knots' rounding.** A knot moved a lap on, `k + nP`, rounds. Where
//!   it does not, the repeated knots are the chart's. Where it does, the net
//!   is first cut into its Bézier cells, each the same patch whatever its
//!   two knots are, so the surface is the chart's and only the chart point
//!   at which a cell holds it moves, by at most the rounding. That moves the
//!   trim over the surface, and widens every chord's envelope.
//!
//! A boundary past a seam by no more than the band's zero is no lap: it is
//! read on the boundary cell and its run is charged to its chord.

use geom::{NurbsCurve3, NurbsSurface};
use geom_core::interval::certification::Certification as _;
use geom_core::interval::{Interval, certified_hi, certified_lo, max_bound, min_bound};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Bounds, CertifiedEnclosure, Decide, Ends, Point3};

use super::TrimChord;
use crate::chart_cover::laps::{Laps, laps};
use crate::chart_cover::repeated::{NoRepeat, metres_along, repeat_rows, touched};
use crate::props::PropsError;
use crate::ssi::ChartAxis;

fn refuse(what: &'static str) -> PropsError {
    PropsError::QuadratureUnsupported { what }
}

const DEFECT: &str = "a closed chart whose net does not repeat past its seam";

/// The surface over a net, whose weights do not change along `u` or
/// along `v` where the caller says so: each is then written once and copied,
/// and the surface says so too.
fn over(
    (ku, kv): (Knots<Interval>, Knots<Interval>),
    control: Vec<Point3<Interval>>,
    weights: Vec<Interval>,
    (along_u, along_v): (bool, bool),
) -> Result<NurbsSurface<Interval>, PropsError> {
    let (nu, nv) = (
        ku.structure().control_count(),
        kv.structure().control_count(),
    );
    if along_v && nv > 0 {
        let column: Vec<Interval> = weights.into_iter().step_by(nv).collect();
        NurbsSurface::over_one_column(ku, kv, control, &column)
    } else if along_u && nu * nv == control.len() {
        let turned = (0..nv)
            .flat_map(|j| (0..nu).map(move |i| i * nv + j))
            .map(|k| control[k])
            .collect();
        let row = weights.get(..nv).unwrap_or(&[]);
        NurbsSurface::over_one_column(kv, ku, turned, row).map(|s| s.transposed())
    } else {
        NurbsSurface::new(ku, kv, control, weights)
    }
    .map_err(|_| refuse(DEFECT))
}

/// Along which of `u` and `v` a net's weights do not change.
fn constant<T: Decide>(net: &NurbsSurface<T>) -> (bool, bool) {
    (
        net.weights_constant_along(true),
        net.weights_constant_along(false),
    )
}

/// `chart`'s own net.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: a chart's stored net crossed
// into certification arithmetic
fn bracketed<T: Decide + Bounds + CertifiedEnclosure>(
    chart: &NurbsSurface<T>,
) -> Result<NurbsSurface<Interval>, PropsError> {
    let ring = |x: T| Interval::from_certified(x);
    let knots = |k: &Knots<T>| k.map(ring).map_err(|_| refuse(DEFECT));
    let control = (chart.control().iter())
        .map(|p| Point3::new(ring(p.x), ring(p.y), ring(p.z)))
        .collect();
    let weights = chart.held_weights().iter().map(|&w| ring(w)).collect();
    let (ku, kv) = (knots(chart.knot_values_u())?, knots(chart.knot_values_v())?);
    over((ku, kv), control, weights, constant(chart))
}

/// A polynomial net cut into its Bézier cells in `u`, its weights ones: the
/// same patch, each interior knot of `runs` held at the degree.
fn celled_u(net: &NurbsSurface<Interval>, runs: &[(f64, usize)]) -> Option<NurbsSurface<Interval>> {
    let ku = net.knot_values_u();
    let nv = net.control_counts().1;
    let inner = runs.get(1..runs.len().checked_sub(1)?)?;
    let add: Vec<f64> = (inner.iter())
        .flat_map(|&(k, m)| core::iter::repeat_n(k, ku.degree().saturating_sub(m)))
        .collect();
    let columns = (0..nv)
        .map(|j| {
            let control: Vec<_> = net.control().iter().skip(j).step_by(nv).copied().collect();
            let ones = vec![Interval::point(1.0); control.len()];
            let column = NurbsCurve3::new(ku.clone(), control, ones).ok()?;
            column.refine_knots(&add).ok()
        })
        .collect::<Option<Vec<_>>>()?;
    let knots = columns.first()?.knot_values().clone();
    let control: Vec<_> = (0..columns.first()?.control().len())
        .flat_map(|i| columns.iter().map(move |c| c.control()[i]))
        .collect();
    let ones = vec![Interval::point(1.0); control.len()];
    NurbsSurface::new(knots, net.knot_values_v().clone(), control, ones).ok()
}

/// A knot vector's runs, each knot a single number, or `None`.
pub(super) fn runs(knots: &Knots<Interval>) -> Option<Vec<(f64, usize)>> {
    (knots.runs())
        .map(|(k, m)| Some((k.ends().and_then(Ends::point)?, m)))
        .collect()
}

/// The refusal a net that is not repeated earns.
const UNREPEATED: &str = "a face across the seam of a closed chart with unequal weights, whose \
                          seam's two rows differ in weight or whose knots do not move a whole \
                          lap exactly — its net is not repeated past the seam";

/// `net` repeated in `u` over the laps `from ..= to` of `laps`, and how far a
/// moved knot stands from where it belongs, at most.
fn repeated_u(
    net: &NurbsSurface<Interval>,
    laps: Laps,
    (from, to): (i32, i32),
) -> Result<(NurbsSurface<Interval>, f64), PropsError> {
    let own = runs(net.knot_values_u()).ok_or(refuse(DEFECT))?;
    let (lo, hi) = net.knot_values_u().domain();
    let drift = |k: f64| {
        (from..=to)
            .map(|n| {
                let at = Interval::point(k) + Interval::point(f64::from(n)) * (hi - lo);
                (at - Interval::point(laps.lifted(k, n))).mag()
            })
            .fold(0.0, f64::max)
    };
    let moved = own.iter().map(|&(k, _)| drift(k)).fold(0.0, f64::max);
    let nv = net.control_counts().1;
    if moved > 0.0 && net.constant_weight().is_none() {
        return Err(refuse(UNREPEATED));
    }
    let celled;
    let net = if moved > 0.0 {
        celled = celled_u(net, &own).ok_or(refuse(DEFECT))?;
        &celled
    } else {
        net
    };
    // The seam's row holds both laps' own.
    let hull = |a: Point3<Interval>, b: Point3<Interval>| {
        Point3::new(
            Interval::hull(a.x, b.x),
            Interval::hull(a.y, b.y),
            Interval::hull(a.z, b.z),
        )
    };
    let own = runs(net.knot_values_u()).ok_or(refuse(DEFECT))?;
    // Equal ends show no one weight, and need not: the row that is kept
    // encloses the end weights of the lap on each side of it. The seam's
    // knot is held at the degree, so no span crosses it: a span reads the
    // kept row and rows of its own lap, and encloses its own lap's member.
    let same = |a: Interval, b: Interval| a.ends().is_some() && a.ends() == b.ends();
    let (ku, control, weights) = repeat_rows(
        (net.knot_values_u().degree(), &own, nv),
        (net.control(), net.held_weights()),
        (laps, from, to),
        (hull, same),
    )
    .map_err(|why| {
        refuse(match why {
            NoRepeat::SeamWeights => UNREPEATED,
            NoRepeat::Knots => DEFECT,
        })
    })?;
    let ku = Knots::from(ku)
        .map(Interval::point)
        .map_err(|_| refuse(DEFECT))?;
    // Whole rows are repeated, so weights that do not change along a
    // direction still do not.
    let knots = (ku, net.knot_values_v().clone());
    Ok((over(knots, control, weights, constant(net))?, moved))
}

/// The chart coordinates a chord touches along `axis`, at most: `NaN` where
/// one does not certify.
fn reach(chord: &TrimChord, axis: ChartAxis) -> (f64, f64) {
    let along = |p: &(Interval, Interval)| match axis {
        ChartAxis::U => p.0,
        ChartAxis::V => p.1,
    };
    let net = chord.piece.iter().flat_map(|p| p.control());
    net.chain([&chord.a, &chord.b]).map(along).fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(lo, hi), x| {
            (
                min_bound(lo, certified_lo(x)),
                max_bound(hi, certified_hi(x)),
            )
        },
    )
}

/// **A trim's chords beside the net they are read on**, in certification
/// arithmetic: `chart`'s own, or, where the boundary runs past a seam of it,
/// the net repeated over the laps it touches (module docs), the chords'
/// envelopes widened by what stands between the two.
///
/// Both readings hold the face wherever its boundary runs, so which is taken
/// is a choice of cost and asks no band: a boundary no chord of which runs
/// past a seam by more than the band's zero is read on the boundary cell, as
/// it is. The chart past the seam and the lane's reading of it differ there
/// over a strip of area at most the run times the edge's length each, so the
/// pair of them widens the chord's envelope by twice the run. Any other
/// boundary takes the net.
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] for an image with no certified
/// enclosure, one over more laps than a face has, and a chart with
/// unequal weights whose net does not repeat.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reached only through topo's
// quad_lane, and never formed at a dual
pub fn trim_in_cover<T: Decide + Bounds + CertifiedEnclosure>(
    mut chords: Vec<TrimChord>,
    chart: &NurbsSurface<T>,
    band: Band,
) -> Result<(Vec<TrimChord>, NurbsSurface<Interval>), PropsError> {
    let mut net = bracketed(chart)?;
    let charge = |chord: &mut TrimChord, past: f64| {
        chord.env = chord.env + Interval::point(2.0) * Interval::point(past);
    };
    let past = chords
        .iter()
        .map(|c| past_the_seams(c, chart, band))
        .collect::<Result<Vec<f64>, _>>()?;
    if past.iter().all(|&p| p <= band.zero()) {
        for (chord, past) in chords.iter_mut().zip(past) {
            if past > 0.0 {
                charge(chord, past);
            }
        }
        return Ok((chords, net));
    }

    for axis in [ChartAxis::U, ChartAxis::V] {
        let Some(laps) = laps(chart, axis, band) else {
            continue;
        };
        let metres = metres_along(chart, axis);
        let ranges: Vec<(f64, f64)> = chords.iter().map(|c| reach(c, axis)).collect();
        let (lo, hi) = ranges
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), r| {
                (lo.min(r.0), hi.max(r.1))
            });
        let (from, to) = touched(laps, (lo, hi), |over| metres(over) <= band.zero()).ok_or(
            refuse("a NURBS-face boundary over more laps of its closed chart than a face has"),
        )?;
        let mut drift = 0.0;
        if (from, to) != (0, 0) {
            (net, drift) = match axis {
                ChartAxis::U => repeated_u(&net, laps, (from, to))?,
                ChartAxis::V => {
                    let (turned, drift) = repeated_u(&net.transposed(), laps, (from, to))?;
                    (turned.transposed(), drift)
                }
            };
        }
        let (first, last) = (laps.line(from), laps.line(to + 1));
        for (chord, (lo, hi)) in chords.iter_mut().zip(ranges) {
            let over = (first - lo).max(hi - last).max(0.0);
            if drift > 0.0 {
                chord.env = chord.env + Interval::point(metres(drift));
            }
            if over > 0.0 {
                charge(chord, metres(over));
            }
        }
    }
    Ok((chords, net))
}

/// How far `chord`'s image runs past the seams of the channels `chart`
/// closes in, in metres, at most.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reached only through topo's
// quad_lane, and never formed at a dual
fn past_the_seams<T: Decide + Bounds + CertifiedEnclosure>(
    chord: &TrimChord,
    chart: &NurbsSurface<T>,
    band: Band,
) -> Result<f64, PropsError> {
    let channels = |points: &[(Interval, Interval)]| -> [Vec<Interval>; 2] {
        [
            points.iter().map(|p| p.0).collect(),
            points.iter().map(|p| p.1).collect(),
        ]
    };
    let segment = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
    let points = |weights: &[f64]| -> Vec<Interval> {
        weights.iter().map(|&w| Interval::point(w)).collect()
    };
    let past = match &chord.piece {
        Some(piece) => crate::ssi::certify::past_the_seams(
            (
                piece.knots(),
                &points(piece.weights()),
                &channels(piece.control()),
            ),
            chart,
            band,
        ),
        // An iso image is its chord.
        None => crate::ssi::certify::past_the_seams(
            (&segment, &points(&[1.0; 2]), &channels(&[chord.a, chord.b])),
            chart,
            band,
        ),
    };
    past.ok_or(refuse(
        "a NURBS-face boundary image whose coordinates have no certified enclosure — \
         nothing holds it to its chart's knot domain",
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Tol, spline};

    /// A wall closed in `u` over `[0, period]` and curved up `v`: a square's
    /// quadratic loop, its last row `gap` outside its first, its middle
    /// column's weights `w`.
    fn wall(period: f64, gap: f64, w: f64) -> NurbsSurface<f64> {
        let ring = [
            (1.0, 0.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
        ];
        let ring = ring.into_iter().chain([(1.0 + gap, 0.0)]);
        let inner = [0.25, 0.5, 0.75].map(|k| k * period);
        let ku = [vec![0.0; 3], inner.to_vec(), vec![period; 3]].concat();
        NurbsSurface::new(
            spline::KnotVector::clamped(ku, 2).unwrap(),
            spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            ring.flat_map(|(x, y)| {
                [(1.0, 0.0), (1.4, 0.5), (1.0, 1.0)].map(|(s, z)| Point3::new(s * x, s * y, z))
            })
            .collect(),
            (0..18).map(|k| if k % 3 == 1 { w } else { 1.0 }).collect(),
        )
        .unwrap()
    }

    /// A chord from `a` to `b` in `u`, at mid-height.
    fn chord(a: f64, b: f64) -> TrimChord {
        let at = |u: f64| (Interval::point(u), Interval::point(0.5));
        TrimChord {
            a: at(a),
            b: at(b),
            piece: None,
            forward: true,
            env: Interval::point(0.0),
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **The row kept at a seam encloses each lap's own member, where the
    /// two laps' weights there are one bracket and two numbers.** A wall
    /// closed in `u` whose end rows' weights are the bracket `[1, 1.2]`,
    /// repeated past its seam: a member with 1 on its first row and 1.2 on
    /// its last lies in the net on both sides of the seam. *Breaks if* the
    /// row kept is a narrower one than either side's.
    #[test]
    fn the_row_kept_at_a_seam_encloses_both_laps_members() {
        let shape = wall(1.0, 0.0, 1.0);
        let (nu, nv) = shape.control_counts();
        let end = Interval::from_bounds(1.0, 1.2);
        let at = |i: usize, ends: [Interval; 2]| match i {
            0 => ends[0],
            i if i + 1 == nu => ends[1],
            _ => Interval::point(1.0),
        };
        let held = |ends: [Interval; 2]| {
            let point = |k: &Knots<f64>| k.map(Interval::point).unwrap();
            NurbsSurface::new(
                point(shape.knot_values_u()),
                point(shape.knot_values_v()),
                shape
                    .control()
                    .iter()
                    .map(|p| p.map(Interval::point))
                    .collect(),
                (0..nu * nv).map(|k| at(k / nv, ends)).collect(),
            )
            .unwrap()
        };
        // The laps are the wall's of numbers: one this wide is not decided
        // closed, and what is asked is the row that the repeat keeps.
        let closed = laps(&shape, ChartAxis::U, band()).unwrap();
        let (net, _) = repeated_u(&held([end, end]), closed, (0, 1)).unwrap();
        assert_eq!(laid(&net), (0.0, 2.0));
        let member = NurbsSurface::<f64>::new(
            shape.knot_values_u().clone(),
            shape.knot_values_v().clone(),
            shape.control().to_vec(),
            (0..nu * nv)
                .map(|k| at(k / nv, [Interval::point(1.0), Interval::point(1.2)]).lo())
                .collect(),
        )
        .unwrap();
        for u in [0.76, 0.9, 0.99, 1.01, 1.1, 1.24] {
            let got = net.eval(Interval::point(u), Interval::point(0.3));
            let want = member.eval(if u > 1.0 { u - 1.0 } else { u }, 0.3);
            for (g, w) in [(got.x, want.x), (got.y, want.y), (got.z, want.z)] {
                assert!(
                    g.lo() - 1e-14 <= w && w <= g.hi() + 1e-14,
                    "u = {u}: the member's {w} is outside {g:?}"
                );
            }
        }
        // Ends that differ are two weights, and the net is not repeated.
        let apart = [end, Interval::from_bounds(1.0, 1.3)];
        assert!(repeated_u(&held(apart), closed, (0, 1)).is_err());
    }

    /// **A net repeated past its seam still says that its weights do not
    /// change along a direction**, whichever way it closes: the volume's
    /// exact rule is chosen by it. *Breaks if* the bracketed or the
    /// repeated net is built without the mark.
    #[test]
    fn a_repeated_net_keeps_what_it_says_of_its_weights() {
        let shape = wall(1.0, 0.0, 1.0);
        let (nu, _) = shape.control_counts();
        let w = Interval::from_bounds(0.7, 0.71);
        let column: Vec<Interval> = (0..nu)
            .map(|i| match i {
                1 | 3 => w,
                _ => Interval::point(1.0),
            })
            .collect();
        let point = |k: &Knots<f64>| k.map(Interval::point).unwrap();
        let closing = NurbsSurface::over_one_column(
            point(shape.knot_values_u()),
            point(shape.knot_values_v()),
            shape
                .control()
                .iter()
                .map(|p| p.map(Interval::point))
                .collect(),
            &column,
        )
        .unwrap();
        let (_, net) = trim_in_cover(vec![chord(0.6, 1.4)], &closing, band()).unwrap();
        assert_eq!(laid(&net), (0.0, 2.0));
        assert_eq!(constant(&net), (false, true));
        let turned = |c: TrimChord| TrimChord {
            a: (c.a.1, c.a.0),
            b: (c.b.1, c.b.0),
            ..c
        };
        let across = closing.transposed();
        let (_, net) = trim_in_cover(vec![turned(chord(0.6, 1.4))], &across, band()).unwrap();
        assert_eq!(laid(&net.transposed()), (0.0, 2.0));
        assert_eq!(constant(&net), (true, false));
    }

    /// The knot domain of `net` in `u`.
    fn laid(net: &NurbsSurface<Interval>) -> (f64, f64) {
        let (lo, hi) = net.knot_values_u().domain();
        (lo.lo(), hi.hi())
    }

    /// The net's own point at `(u, v)`, its polynomial basis summed in
    /// certification arithmetic.
    fn point(net: &NurbsSurface<Interval>, (u, v): (f64, f64)) -> [Interval; 3] {
        let nv = net.control_counts().1;
        let along = |knots: &Knots<Interval>, x: f64, p: Vec<Point3<Interval>>| {
            let ones = vec![Interval::point(1.0); p.len()];
            let c = NurbsCurve3::new(knots.clone(), p, ones).unwrap();
            c.eval(Interval::point(x))
        };
        let rows = (net.control().chunks(nv))
            .map(|row| along(net.knot_values_v(), v, row.to_vec()))
            .collect();
        let q = along(net.knot_values_u(), u, rows);
        [q.x, q.y, q.z]
    }

    /// **The repeated net is the wall in its cover, and charges what it is
    /// off by**: over a period no knot moves exactly on, it holds the wall's
    /// point a period back to the drift each chord is widened by; and at a
    /// seam whose rows stand apart it holds both sides' points.
    /// *Breaks if* the net is repeated uncut where its knots round, if the
    /// drift is dropped, or if the seam's row is one side's.
    #[test]
    fn a_repeated_net_encloses_the_wall_in_its_cover() {
        for (period, rounds) in [(1.0, false), (1.1, true), (0.3, true)] {
            let wall = wall(period, 0.0, 1.0);
            let over = 1.4 * period;
            let (chords, net) =
                trim_in_cover(vec![chord(0.9 * period, over)], &wall, band()).unwrap();
            let (net, env) = (net, chords[0].env.hi());
            assert_eq!(env > 0.0, rounds, "period {period}: {env:e} charged");
            assert!(env < 1e-13, "period {period}: {env:e} for a rounding");
            // Where a knot rounds, each cell is a patch of its own, which its
            // two knots' rounding does not bend.
            let cut = net.knot_values_u().structure().multiplicities()[1..]
                .iter()
                .rev()
                .skip(1)
                .all(|&m| m == 2);
            assert_eq!(cut, rounds, "period {period}: cut into cells");
            for k in 0..=40 {
                let u = over * f64::from(k) / 40.0;
                let back = if u > period { u - period } else { u };
                let (got, want) = (point(&net, (u, 0.3)), wall.eval(back, 0.3));
                for (g, w) in got.iter().zip([want.x, want.y, want.z]) {
                    let wide = g.hi() - g.lo();
                    assert!(wide < 1e-13, "period {period}, u {u}: {wide:e} wide");
                    let (lo, hi) = (g.lo() - env - 1e-15, g.hi() + env + 1e-15);
                    assert!(
                        (lo..=hi).contains(&w),
                        "period {period}, u {u}: {w} past {g:?}"
                    );
                }
            }
        }
        // Three laps, a seam between each two: over `[-1, 2]`, the chart's own
        // ends at 0 and 1.
        let gap = 0.25 * band().zero();
        let wall = wall(1.0, gap, 1.0);
        let (chords, net) = trim_in_cover(vec![chord(-0.4, 1.4)], &wall, band()).unwrap();
        assert_eq!(laid(&net), (-1.0, 2.0));
        assert_eq!(chords[0].env.hi(), 0.0, "the gap is in the net");
        for u in [0.0, 1.0] {
            let seam = point(&net, (u, 0.0))[0];
            assert!(
                seam.lo() <= 1.0 && 1.0 + gap <= seam.hi() && seam.hi() - seam.lo() < 2.0 * gap,
                "the seam's row at {u} is {seam:?}"
            );
        }
        for (u, back) in [(-0.3, 0.7), (0.4, 0.4), (1.3, 0.3)] {
            let (got, want) = (point(&net, (u, 0.3)), wall.eval(back, 0.3));
            for (g, w) in got.iter().zip([want.x, want.y, want.z]) {
                let near = g.lo() - gap - 1e-13 <= w && w <= g.hi() + gap + 1e-13;
                assert!(near, "u {u}: {w} past {g:?}");
            }
        }
    }

    /// **A wall closed along `v` is read as its transpose is along `u`**:
    /// the same net and the same charge on the chord, over a period whose
    /// knots move exactly and over ones where they round. *Breaks if* a
    /// channel's drift is charged in one of the two alone.
    #[test]
    fn a_wall_closed_along_v_reads_as_its_transpose() {
        for (period, rounds) in [(1.0, false), (1.1, true), (0.3, true)] {
            let wall = wall(period, 0.0, 1.0);
            let run = chord(0.9 * period, 1.4 * period);
            let mut turned = run.clone();
            (turned.a, turned.b) = ((run.a.1, run.a.0), (run.b.1, run.b.0));
            let (along_u, net) = trim_in_cover(vec![run], &wall, band()).unwrap();
            let (along_v, over) = trim_in_cover(vec![turned], &wall.transposed(), band()).unwrap();
            let (u, v) = (along_u[0].env.hi(), along_v[0].env.hi());
            assert_eq!(v > 0.0, rounds, "period {period}: {v:e} charged");
            assert_eq!(u, v, "period {period}");
            assert_eq!(laid(&net), laid(&over.transposed()), "period {period}");
            let at = (1.2 * period, 0.3);
            assert_eq!(
                format!("{:?}", point(&net, at)),
                format!("{:?}", point(&over.transposed(), at)),
                "period {period}"
            );
        }
    }

    /// **A bent image lays the laps its curve runs over**, its two ends in
    /// the knot domain. *Breaks if* an image's reach is its ends'.
    #[test]
    fn an_image_bent_past_a_seam_between_its_ends_lays_the_lap() {
        let mut bent = chord(0.8, 0.9);
        bent.piece = Some(
            super::super::TrimPiece::new(
                spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                [0.8, 1.6, 0.9]
                    .map(|u| (Interval::point(u), Interval::point(0.5)))
                    .to_vec(),
                vec![1.0; 3],
            )
            .unwrap(),
        );
        let (chords, net) = trim_in_cover(vec![bent], &wall(1.0, 0.0, 1.0), band()).unwrap();
        assert_eq!(laid(&net), (0.0, 2.0));
        assert_eq!(chords[0].env.hi(), 0.0, "nothing is off it");
    }

    /// **A run past the first or last lap's line by no more than the band's
    /// zero is charged where laps are laid**: twice the run, to the chord it
    /// is of alone. *Breaks if* a graze beside laid laps charges nothing.
    #[test]
    fn a_graze_beside_laid_laps_is_charged_to_its_chord() {
        let wall = wall(1.0, 0.0, 1.0);
        let metres = metres_along(&wall, ChartAxis::U);
        let run = 0.7 * band().zero() / metres(1.0);
        for (across, graze) in [
            (chord(0.9, 1.4), chord(-run, 0.3)),
            (chord(-0.4, 0.2), chord(0.7, 1.0 + run)),
        ] {
            let (chords, net) = trim_in_cover(vec![across, graze], &wall, band()).unwrap();
            let (lo, hi) = laid(&net);
            assert_eq!(hi - lo, 2.0, "the graze lays no lap");
            assert_eq!(chords[0].env.hi(), 0.0);
            let share = chords[1].env.hi() / band().zero();
            assert!((1.39..1.41).contains(&share), "{share} of the band charged");
        }
    }

    /// **A run past two seams is charged in each**, where it is past the
    /// band's zero in the two together and in neither alone, so that no lap
    /// is laid. *Breaks if* a channel that lays no lap charges nothing.
    #[test]
    fn a_run_past_two_seams_that_lays_no_lap_is_charged() {
        let turn = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
        let knots = || spline::KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1);
        let tube = turn
            .iter()
            .flat_map(|&(x, y)| turn.map(|(r, z)| Point3::new((3.0 + r) * x, (3.0 + r) * y, z)));
        let torus = NurbsSurface::new(
            knots().unwrap(),
            knots().unwrap(),
            tube.collect(),
            vec![1.0; 25],
        )
        .unwrap();
        let metres = crate::ssi::certify::escape_meter(&torus);
        let share = |unit: f64| 0.7 * band().zero() / unit;
        let (u, v) = (share(metres((1.0, 0.0))), share(metres((0.0, 1.0))));
        let at = |u: f64, v: f64| (Interval::point(u), Interval::point(v));
        let mut corner = chord(0.9, 1.0);
        (corner.a, corner.b) = (at(0.9, 0.9), at(1.0 + u, 1.0 + v));
        let (chords, _) = trim_in_cover(vec![corner], &torus, band()).unwrap();
        let env = chords[0].env.hi();
        assert!(env >= 2.0 * 1.39 * band().zero(), "{env:e} charged");
    }

    /// **A wall with unequal weights is repeated where its knots move
    /// exactly.** It refuses where they round, and where its last row's
    /// weights are its first's times a factor: the wall closes there, and no
    /// one net holds both laps. *Breaks if* its weights are dropped by the
    /// cut into cells, or one side's weights are taken for the other's.
    #[test]
    fn a_weighted_wall_whose_knots_round_refuses() {
        let read = |period: f64| {
            trim_in_cover(
                vec![chord(0.9 * period, 1.4 * period)],
                &wall(period, 0.0, 0.7),
                band(),
            )
        };
        let (_, net) = read(1.0).unwrap();
        assert!(net.constant_weight().is_none());
        let refused = |read: Result<_, PropsError>| {
            matches!(
                read,
                Err(PropsError::QuadratureUnsupported { what }) if what.contains("unequal weights")
            )
        };
        assert!(refused(read(1.1)));
        let even = wall(1.0, 0.0, 1.0);
        let mut weights = even.weights().to_vec();
        for weight in &mut weights[15..] {
            *weight *= 2.0;
        }
        // In one proportion, so the wall closes.
        let parted = NurbsSurface::new(
            even.knot_values_u().clone(),
            even.knot_values_v().clone(),
            even.control().to_vec(),
            weights,
        )
        .unwrap();
        assert!(crate::spline_net_closes(&parted, ChartAxis::U, band()));
        assert!(refused(trim_in_cover(
            vec![chord(0.9, 1.4)],
            &parted,
            band()
        )));
    }

    /// **A ringed face across a seam reads its area whichever channel its
    /// wall is closed in**, the ring over the seam or past it, and about as
    /// wide either way: a column runs up the region, not up the laps laid
    /// under it.
    ///
    /// Red against columns that start at the net's own lowest `v`, which
    /// refuse both rings on the wall closed in `v`.
    #[test]
    fn a_ringed_faces_area_reads_alike_on_either_closed_channel() {
        use crate::props::quad::{PatchNet, RoundWindow, trimmed_patch_face_rounds};
        let given = wall(1.0, 0.0, 1.0);
        let rectangle = |(a, b): (f64, f64), (c, d): (f64, f64), closed: ChartAxis| {
            let at = |u: f64, v: f64| match closed {
                ChartAxis::U => (Interval::point(u), Interval::point(v)),
                ChartAxis::V => (Interval::point(v), Interval::point(u)),
            };
            let corners = [at(a, c), at(b, c), at(b, d), at(a, d)];
            [0, 1, 2, 3].map(|i| TrimChord {
                a: corners[i],
                b: corners[(i + 1) % 4],
                ..chord(a, b)
            })
        };
        let area = |ring: (f64, f64), closed: ChartAxis| {
            let chart = match closed {
                ChartAxis::U => given.clone(),
                ChartAxis::V => given.transposed(),
            };
            let outer = rectangle((0.6, 1.3), (0.1, 0.9), closed);
            // Its corners walked the other way round.
            let hole = rectangle((ring.1, ring.0), (0.3, 0.7), closed);
            let chords = outer.into_iter().chain(hole).collect();
            let (chords, net) = trim_in_cover(chords, &chart, band()).unwrap();
            let control: Vec<_> = net.control().iter().map(|p| [p.x, p.y, p.z]).collect();
            let held = |knots: &Knots<Interval>| {
                let runs = runs(knots).unwrap().into_iter();
                let knots = runs.flat_map(|(k, m)| core::iter::repeat_n(k, m));
                spline::KnotVector::clamped(knots.collect(), 2).unwrap()
            };
            let (ku, kv) = (held(net.knot_values_u()), held(net.knot_values_v()));
            let ones = vec![1.0; control.len()];
            let patch = PatchNet::new(&ku, &kv, &control, &ones).unwrap();
            trimmed_patch_face_rounds::<f64>(
                &patch,
                &[&chords[..4], &chords[4..]],
                band(),
                RoundWindow::at(0),
                None,
                &mut |_, _| Ok(true),
            )
            .unwrap_or_else(|e| panic!("ring {ring:?}, closed in {closed:?}: {e:?}"))
            .bounds
            .area
        };
        for ring in [(0.95, 1.05), (1.1, 1.2)] {
            let (u, v) = (area(ring, ChartAxis::U), area(ring, ChartAxis::V));
            assert!(
                u.lo() <= v.hi() && v.lo() <= u.hi(),
                "{ring:?}: {u:?}, {v:?}"
            );
            assert!(v.width() <= 1.5 * u.width(), "{ring:?}: {u:?}, {v:?}");
        }
    }
}
