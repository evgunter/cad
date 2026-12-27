//! Carrier-parameter recovery (Leg B's derived half): the exported
//! subset carries **no trim parameters** — an `EDGE_CURVE` is a
//! carrier plus two vertices — so the parameter interval is derived
//! from the vertex positions against the exact carrier fields.
//!
//! Convention (ISO 10303-42's, and the writer's): the edge runs from
//! `start` to `end` in the carrier's **increasing parameter**
//! direction; on periodic carriers the arc is the increasing-parameter
//! arc from the start angle, and a self-loop (start == end vertex) is
//! the full period. The derived endpoints are then *pinned* by the
//! kernel's own certification gates when the edge is adopted — a wrong
//! derivation cannot survive to rest.

use geom::Curve3;
use geom_core::Point3;

use crate::error::StepImportError;
use crate::interpret::Reading;

/// **An edge's trim inside what its carrier covers**: `(t0, t1)`, the
/// interval [`endpoint_params`] derived from the vertices, read against
/// `covers`, the range of the analytic `carrier` a promoted spline
/// covers (`recognize_curve`'s `covers`). The trim must lie inside it,
/// in order, each overshoot metred along the carrier and read Zero at
/// the file's band; a periodic carrier's trim is read on the branch
/// nearer the covered range. Answers the trim unchanged.
///
/// # Errors
///
/// [`StepImportError::Topology`] where the trim runs past the covered
/// range: the vertices name a piece of the analytic curve the file's
/// spline does not run along.
pub(crate) fn trim_within(
    id: u64,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    (a, b): (f64, f64),
    file: crate::interpret::FileBand,
) -> Result<(f64, f64), StepImportError> {
    let rate = match carrier {
        Curve3::Circle(c) => c.radius(),
        _ => 1.0,
    };
    let past = |shift: f64| ((a - (t0 + shift)).max(0.0)).max(t1 + shift - b) * rate;
    let shifts = match carrier.period() {
        Some(turn) => vec![0.0, -turn.length()],
        None => vec![0.0],
    };
    let past =
        shifts.into_iter().map(past).fold(
            f64::INFINITY,
            |m, p| if p < m || p.is_nan() { p } else { m },
        );
    if file.read(Reading::TrimCovered, past) != crate::interpret::Read::Zero {
        return Err(StepImportError::Topology {
            id,
            what: "an edge whose vertices trim its carrier outside the piece the file's \
                   spline covers (the spline promoted to an analytic curve; its edge \
                   must run along the spline, in its direction)",
        });
    }
    Ok((t0, t1))
}

/// **The stretch of its carrier that an edge takes from `start` to `end`**:
/// the shortest run of a spline from a foot of the one to a foot of the
/// other, and on any other carrier `(t0, t1)`, which is that run already.
/// [`endpoint_params`] answers a spline's whole domain, which an edge
/// trimmed out of a longer spline does not run over; and one that goes over
/// itself is run over once. The whole domain where a vertex has no foot on
/// the spline at the file's band, or none in order. `closed` says whether
/// the two are one vertex.
pub(crate) fn taken(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    (start, end, closed): (Point3<f64>, Point3<f64>, bool),
    file: crate::interpret::FileBand,
) -> (f64, f64) {
    let Curve3::Nurbs(net) = carrier else {
        return (t0, t1);
    };
    let walk = crate::chart::walk(carrier, (t0, t1));
    let feet = |p: Point3<f64>| -> Vec<(usize, f64)> {
        let off: Vec<f64> = walk.iter().map(|&t| (net.eval(t) - p).norm()).collect();
        (0..walk.len())
            .filter(|&k| {
                let beside = [k.checked_sub(1), Some(k + 1)];
                let beside = beside.into_iter().flatten().filter_map(|k| off.get(k));
                beside.into_iter().all(|&other| off[k] <= other)
            })
            .filter_map(|k| {
                let foot = net.project_from_seed(p, walk[k]);
                let foot = geom_brep::stopped_foot::foot_on(foot, file.band(), Reading::SplineFoot);
                Some((k, foot.ok()?.iterate().t))
            })
            .collect()
    };
    let (starts, ends) = (feet(start), feet(end));
    starts
        .iter()
        .flat_map(|&(i, a)| ends.iter().map(move |&(j, b)| ((i, j), (a, b))))
        // One foot read from two neighbours is no run of a closed edge.
        .filter(|&((i, j), (a, b))| a < b && (!closed || j > i + 1))
        .map(|(_, run)| run)
        .min_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)))
        .unwrap_or((t0, t1))
}

/// The carrier parameters of `p_start` / `p_end` (module docs).
///
/// # Errors
///
/// [`StepImportError::Topology`] when the vertex data cannot sit on
/// the carrier in the subset's convention (a line traversed against
/// its own direction, a degenerate carrier), or when the parameter it
/// would derive is not finite. Both parameters this answers are
/// finite; every arm refuses rather than return one that is not.
pub(crate) fn endpoint_params(
    id: u64,
    carrier: &Curve3<f64>,
    p_start: Point3<f64>,
    p_end: Point3<f64>,
    self_loop: bool,
) -> Result<(f64, f64), StepImportError> {
    match carrier {
        Curve3::Line(line) => {
            if self_loop {
                return Err(StepImportError::Topology {
                    id,
                    what: "a LINE edge with one vertex at both ends (a closed line \
                           has no interval)",
                });
            }
            // Refused where it is derived, for the same reason as
            // the conic arm below: an ordering test cannot stand in
            // for a finiteness test. `+∞ > 0.0` is `Greater`, so a
            // projection that has run out of exponent passes the
            // comparison and escapes as a parameter.
            let project = |p: Point3<f64>| -> Result<f64, StepImportError> {
                let t = line.param(p);
                if t.is_finite() {
                    Ok(t)
                } else {
                    Err(StepImportError::Topology {
                        id,
                        what: "a LINE edge with a vertex whose projection onto the \
                               carrier is not finite (a coordinate, or its difference \
                               from the line's origin, that overflows)",
                    })
                }
            };
            let t0 = project(p_start)?;
            let t1 = project(p_end)?;
            // Both finite, so a total comparison says all of it.
            if t1 <= t0 {
                return Err(StepImportError::Topology {
                    id,
                    what: "a LINE edge whose end projects at or before its start — \
                           the subset's carriers run start → end in increasing \
                           parameter",
                });
            }
            Ok((t0, t1))
        }
        Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
            // The start angle in [0, τ), the end angle in (t0, t0 + τ]
            // — the increasing-parameter arc, its angle the carrier's
            // own (an ellipse's eccentric anomaly, a spiric's tube
            // angle).
            let Some(turn) = carrier.period() else {
                unreachable!("a circle, an ellipse or a spiric repeats")
            };
            // Each angle is refused where it is derived, so the
            // self-loop arm's early return cannot outrun the check:
            // that arm has a start vertex and no end vertex, so a
            // refusal sited after both angles is unreachable from it.
            // The read is total over a finite direction (the centre
            // answers the reference, 0) and NaN over a non-finite one,
            // so a non-finite angle means non-finite vertex or
            // placement data reached it, and both returned parameters
            // are finite.
            let angle = |p: Point3<f64>| -> Result<f64, StepImportError> {
                let Some(azimuth) = carrier.azimuth(p) else {
                    unreachable!("a circle, an ellipse or a spiric reads an azimuth")
                };
                let t = azimuth.near(0.0);
                if t.is_finite() {
                    Ok(t)
                } else {
                    Err(StepImportError::Topology {
                        id,
                        what: "a conic edge with a vertex whose angle about the \
                               centre is not finite (a coordinate, or its difference \
                               from the centre, that overflows)",
                    })
                }
            };
            // A spiric's tube angle is read within half a turn of zero,
            // as its section constructs it; a conic's start angle in
            // [0, τ).
            let t0 = if matches!(carrier, Curve3::Spiric { .. }) {
                angle(p_start)?
            } else {
                turn.at_or_above(angle(p_start)?, 0.0)
            };
            if self_loop {
                return Ok((t0, t0 + turn.length()));
            }
            Ok((t0, turn.above(angle(p_end)?, t0)))
        }
        // No construction the build reads makes a periodic carrier.
        Curve3::Periodic(_) => {
            unreachable!("endpoint_params: the STEP import builds no periodic carrier")
        }
        Curve3::Nurbs(payload) => {
            // Clamped B-splines interpolate their end control points,
            // so the subset's B-spline edges span the whole knot
            // domain; the adoption gate pins the vertex positions to
            // the domain ends within ε (a trimmed B-spline edge would
            // need parameter inversion — M7-2 vocabulary).
            //
            // No finiteness refusal here, unlike the arms above: the
            // domain is knot values, and a knot vector refuses a
            // non-finite knot at construction, so there is nothing
            // left for this arm to catch.
            let (a, b) = payload.domain();
            Ok((a, b))
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::{endpoint_params, taken};
    use crate::error::StepImportError;
    use geom::Curve3;
    use geom_core::{Point3, Vec3};

    /// **An edge takes the shortest run of its spline between its vertices.**
    /// A helix of two turns takes one from either end to the other, and from
    /// any point to a later one; a circle gone round twice takes no more than
    /// one turn, from a point to itself or to another. Vertices off the
    /// spline, or the wrong way round, leave the whole of it.
    #[test]
    fn an_edge_takes_the_shortest_run_between_its_vertices() {
        let wound = |climb: f64| {
            let half = core::f64::consts::FRAC_PI_4;
            let (mut control, mut weights) = (Vec::new(), Vec::new());
            for i in 0..17_i32 {
                let (s, c) = (half * f64::from(i)).sin_cos();
                let w = if i % 2 == 1 { half.cos() } else { 1.0 };
                control.push(Point3::new(c / w, s / w, climb * f64::from(i)));
                weights.push(w);
            }
            let inner = (1..8_i32).flat_map(|k| [f64::from(k); 2]);
            let knots = [0.0; 3].into_iter().chain(inner).chain([8.0; 3]).collect();
            let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
            let net = geom::NurbsCurve3::new(knots, control, weights).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(net))
        };
        let file = crate::interpret::FileBand::test(1e-9);
        let (helix, ring) = (wound(0.1), wound(0.0));
        let run = |carrier: &Curve3<f64>, from: f64, to: f64, closed: bool| {
            let ends = (carrier.eval(from), carrier.eval(to), closed);
            taken(carrier, (0.0, 8.0), ends, file)
        };
        for (carrier, (from, to), closed, want) in [
            (&helix, (0.0, 8.0), false, (0.0, 8.0)),
            (&helix, (0.5, 7.25), false, (0.5, 7.25)),
            (&helix, (3.0, 3.01), false, (3.0, 3.01)),
            (&helix, (5.0, 2.0), false, (0.0, 8.0)),
            (&ring, (0.0, 8.0), true, (0.0, 4.0)),
            (&ring, (1.0, 6.5), false, (1.0, 2.5)),
            (&ring, (3.0, 1.0), false, (3.0, 5.0)),
        ] {
            let got = run(carrier, from, to, closed);
            let off = (got.0 - want.0).abs().max((got.1 - want.1).abs());
            // The ring has the same run a turn on.
            let turned = (got.0 - want.0 - 4.0)
                .abs()
                .max((got.1 - want.1 - 4.0).abs());
            assert!(
                off < 1e-7 || turned < 1e-7,
                "{from} to {to}: {got:?} for {want:?}"
            );
        }
        let far = Point3::new(3.0, 0.0, 0.0);
        let got = taken(&helix, (0.0, 8.0), (far, helix.eval(2.0), false), file);
        assert_eq!(got, (0.0, 8.0));
    }

    /// The refusals' text says "a coordinate, or its DIFFERENCE from
    /// the centre/origin, that overflows". The second half is what the
    /// door cannot demonstrate — a vertex far enough out to overflow a
    /// subtraction inverts the face it sits on, and the orientation
    /// gate refuses the file first — so it is pinned here, where the
    /// function can be called with the offending pair directly.
    ///
    /// Every coordinate below is finite. `HUGE - -HUGE` is not.
    const HUGE: f64 = 1.0e308;

    #[test]
    fn a_finite_pair_whose_difference_overflows_refuses_on_the_conic_arm() {
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, -HUGE),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let p = Point3::new(1.0, 0.0, HUGE);
        match endpoint_params(7, &carrier, p, p, true) {
            Err(StepImportError::Topology { id, what }) => {
                assert_eq!(id, 7);
                assert!(what.contains("not finite"), "{what}");
            }
            other => panic!("expected a finiteness refusal, got {other:?}"),
        }
    }

    /// **A conic edge's interval is `[0, τ)` at its start and `(t0, t0 + τ]`
    /// at its end, exactly at both open ends.** A seam start reads `0`,
    /// not `τ`, and so does one a hair under the seam, whose lift rounds
    /// onto `τ`; an end at the start's own point, on an edge whose two
    /// vertices are distinct, reads a whole turn on, never a zero-length
    /// arc, at a start where `Period::near` about `t0 + π` would keep it.
    #[test]
    fn a_conic_intervals_open_ends_hold_exactly() {
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let seam = Point3::new(1.0, 0.0, 0.0);
        let below = Point3::new(0.0, -1.0, 0.0);
        let Ok((t0, t1)) = endpoint_params(1, &carrier, seam, below, false) else {
            panic!("an arc")
        };
        assert_eq!(t0.to_bits(), 0.0_f64.to_bits(), "a seam start reads 0");
        let under_seam = Point3::new(1.0, -1e-17, 0.0);
        let Ok((t0, _)) = endpoint_params(3, &carrier, under_seam, below, false) else {
            panic!("an arc")
        };
        assert!(
            (0.0..core::f64::consts::TAU).contains(&t0),
            "a start a hair under the seam reads in [0, τ), not {t0}"
        );
        assert!(
            (t1 - 1.5 * core::f64::consts::PI).abs() < 1e-12,
            "the end three quarters on: {t1}"
        );
        let p = Point3::new(0.89_f64.cos(), 0.89_f64.sin(), 0.0);
        let Ok((t0, t1)) = endpoint_params(2, &carrier, p, p, false) else {
            panic!("an arc")
        };
        let turn = geom_core::period::Period::new(core::f64::consts::TAU);
        assert_eq!(
            turn.near(t0, t0 + core::f64::consts::PI).to_bits(),
            t0.to_bits(),
            "this start is one near about t0 + π keeps: {t0}"
        );
        assert_eq!(
            t1.to_bits(),
            (t0 + core::f64::consts::TAU).to_bits(),
            "an end at the start's point is a whole turn on"
        );
    }

    #[test]
    fn a_finite_pair_whose_difference_overflows_refuses_on_the_line_arm() {
        // Chosen so the escape is an `Ok`, not a refusal with the
        // wrong sentence: the start projects to a finite `HUGE` and
        // the end to `+∞`, and `+∞ > HUGE` is `Greater`.
        let carrier = Curve3::line(Point3::new(0.0, 0.0, -HUGE), geom_core::UnitVec3::exact_z());
        let p_start = Point3::new(0.0, 0.0, 0.0);
        let p_end = Point3::new(0.0, 0.0, HUGE);
        match endpoint_params(9, &carrier, p_start, p_end, false) {
            Err(StepImportError::Topology { id, what }) => {
                assert_eq!(id, 9);
                assert!(what.contains("not finite"), "{what}");
            }
            other => panic!("expected a finiteness refusal, got {other:?}"),
        }
    }
}
