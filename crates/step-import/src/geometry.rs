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
use crate::interpret::{AgreesAt, FileBand, Read, Reading, Rest};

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
    file: FileBand,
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
    if file.read(Reading::TrimCovered, past) != Read::Zero {
        return Err(StepImportError::Topology {
            id,
            what: "an edge whose vertices trim its carrier outside the piece the file's \
                   spline covers (the spline promoted to an analytic curve; its edge \
                   must run along the spline, in its direction)",
        });
    }
    Ok((t0, t1))
}

/// The part of its spline that a stated edge covers ([`spline_trim`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Covered {
    /// The edge's own stretch, or the whole curve where no one stretch is.
    pub(crate) trim: (f64, f64),
    /// The stretch the edge runs once: `trim`, but on a curve that goes over
    /// itself one run of it.
    pub(crate) once: (f64, f64),
}

/// **The part of its spline carrier an edge from `p_start` to `p_end`
/// runs along**, in the carrier `n`'s own parameter. STEP states no trim,
/// and an edge may cover any part of its curve (our own writer states a
/// marched section whole, past the edge's vertices), so each end is read
/// off its vertex: the domain's end where the vertex stands there at the
/// file's band, and otherwise the vertex's nearest point on the curve.
///
/// The build's `spline_end_param` places an edge's ends on a spline too, and
/// is another question: there the kernel built both the curve and the vertex,
/// so the run's band reads them, either domain end may be an end's, and a
/// projection that misses is the build's fault. Here the file states both, so
/// its own band does, each vertex has its own end of the domain, and a miss is
/// the file's to answer for, which takes a distance proved.
///
/// Two edges are answered the whole curve, which the built edge is then read
/// against (`crate::build::cover_each_other`): one that runs through a closed
/// curve's own start, which covers no one stretch of its parameters, and one
/// whose curve goes over itself, as a print that goes round its circle twice,
/// which names no one stretch.
///
/// **A curve goes over itself where it runs once more outside the shortest run
/// from a [pass](passes) of the start to a pass of the end**, and that run is
/// then the edge's once ([`Covered::once`]). A curve that only passes a vertex
/// and comes back to it does not: a helix of two turns between its own ends is
/// taken twice round. An edge on one vertex, `closed`, is the whole of its curve
/// unless that goes over itself; its vertex is not read against the curve here.
///
/// # Errors
///
/// Where the vertices place no part of the curve:
///
/// - a vertex stands off the curve ([`Reading::VertexOnSpline`]), by a
///   distance proved ([`geom::NearestFound`]);
/// - the end's point does not lie past the start's on an open curve, so the
///   edge runs against it ([`StepImportError::Topology`]);
/// - the search for a nearest point spends its work
///   ([`StepImportError::BuildSpent`]).
pub(crate) fn spline_trim(
    id: u64,
    n: &std::sync::Arc<geom::NurbsCurve3<f64>>,
    (p_start, p_end, closed): (Point3<f64>, Point3<f64>, bool),
    file: FileBand,
) -> Result<Covered, StepImportError> {
    let (lo, hi) = n.domain();
    let at_end = |a: Point3<f64>, b: Point3<f64>| {
        file.read(Reading::AtPrintedDomainEnd, a.distance(b)) == Read::Zero
    };
    let place = |p: Point3<f64>, end: f64| {
        if at_end(n.eval(end), p) {
            Ok(end)
        } else {
            nearest_param(id, n, p, file)
        }
    };
    let (t0, t1) = if closed {
        (lo, hi)
    } else {
        (place(p_start, lo)?, place(p_end, hi)?)
    };
    let printed = Curve3::Nurbs(std::sync::Arc::clone(n));
    let ends = passes(n, p_end, file);
    let run = passes(n, p_start, file)
        .into_iter()
        .flat_map(|a| ends.iter().map(move |&b| (a, b)))
        .chain([(t0, t1)])
        .filter(|(a, b)| a < b)
        .min_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)));
    let again = run.filter(|&(a, b)| {
        let left = [(lo, a), (b, hi)];
        crate::build::runs_again(&printed, &left, (&printed, (a, b)), file.band().escalate())
    });
    if let Some(once) = again {
        let trim = (lo, hi);
        return Ok(Covered { trim, once });
    }
    let all_of = |trim| Covered { trim, once: trim };
    if t0 < t1 {
        return Ok(all_of((t0, t1)));
    }
    if at_end(n.eval(lo), n.eval(hi)) {
        return Ok(all_of((lo, hi)));
    }
    Err(StepImportError::Topology {
        id,
        what: "an edge whose end lies at or before its start on the spline it is stated on: \
               the edge runs against its own curve, or a vertex of it stands where the curve \
               passes twice. Recourse: re-export the file",
    })
}

/// **Where `n` passes `p`** at the file's band, one parameter a pass, read
/// from every stop of the walk ([`crate::chart::walk`]) that is no further
/// from `p` than the stops beside it. Two of them are one pass where the curve
/// halfway between them is at `p` too: named twice, a pass of a closed curve's
/// vertex would be a run from itself to itself, the shortest there is.
///
/// It is a reading and no certificate: a pass that the walk steps over is not
/// found, and the edge is then its stretch between its vertices' nearest points.
fn passes(n: &geom::NurbsCurve3<f64>, p: Point3<f64>, file: FileBand) -> Vec<f64> {
    let on = |t| geom_brep::stopped_foot::foot_on(t, file.band(), Reading::SplineFoot);
    let whole = Curve3::Nurbs(std::sync::Arc::new(n.clone()));
    let walk = crate::chart::walk(&whole, n.domain());
    let off: Vec<f64> = walk.iter().map(|&t| n.eval(t).distance(p)).collect();
    let mut found: Vec<f64> = Vec::new();
    for (k, &t) in walk.iter().enumerate() {
        let beside = [k.checked_sub(1), Some(k + 1)];
        let mut beside = beside.into_iter().flatten().filter_map(|k| off.get(k));
        if !beside.all(|&other| off[k] <= other) {
            continue;
        }
        let Ok(foot) = on(n.project_from_seed(p, t)) else {
            continue;
        };
        let t = foot.iterate().t;
        let one_pass = found.last().is_some_and(|&last| {
            let between = n.eval(geom::mid_param(last, t)).distance(p);
            file.read(Reading::SplineFoot, between) == Read::Zero
        });
        if !one_pass {
            found.push(t);
        }
    }
    found
}

/// The parameter of `p`'s nearest point on `n`, refused where `p` stands
/// off `n` at the file's band ([`spline_trim`]).
fn nearest_param(
    id: u64,
    n: &std::sync::Arc<geom::NurbsCurve3<f64>>,
    p: Point3<f64>,
    file: FileBand,
) -> Result<f64, StepImportError> {
    let mut tubes = crate::stand_off::tubes();
    let near = geom::NearestOn::whole(&Curve3::Nurbs(std::sync::Arc::clone(n))).nearest(
        crate::build::included(p),
        None,
        file.band().zero() / 64.0,
        &mut tubes,
    );
    if near.ran_out {
        let what = "the nearest point to an edge's vertex on the spline it is stated on".to_owned();
        return Err(crate::build::spent(file, id, what, tubes.ran_out()));
    }
    // The two bounds meet within a small share of the band: where the
    // lower one proves no miss and the upper one is no Zero, the upper is
    // the distance, and it reads in the band.
    let reads_zero = |gap: f64| file.read(Reading::VertexOnSpline, gap) == Read::Zero;
    if !reads_zero(near.upper) {
        let gap = if reads_zero(near.lower) {
            near.upper
        } else {
            near.lower
        };
        file.agree_within(Reading::VertexOnSpline, gap, || AgreesAt::Found {
            eps_in: crate::build::offered(near.upper),
            rest: Rest::Nothing,
        })
        .map_err(|refusal| file.refused(id, refusal))?;
    }
    // Newton's foot is only the finer of two answers: the search's own point
    // already stands as near to `p` as was just proved.
    let foot = n.project_from_seed(p, near.t);
    Ok(
        geom_brep::stopped_foot::foot_on(foot, file.band(), Reading::SplineFoot)
            .map_or(near.t, |foot| foot.iterate().t),
    )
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
            // The whole knot domain: of a loop on one vertex, which is the
            // whole curve, and of an edge whose caller made the spline for
            // it, end to end. A stated edge between two vertices may cover a
            // part, and [`spline_trim`] reads it.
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
#[allow(clippy::panic, clippy::unwrap_used)]
mod tests {
    use super::{endpoint_params, spline_trim};
    use crate::error::StepImportError;
    use crate::interpret::{AgreesAt, FileBand, Reading, Refusal};
    use geom::Curve3;
    use geom_core::{Point3, Vec3};

    /// **A pass between two stops of the walk is one pass**, where both are as
    /// near to the point.
    #[test]
    fn a_pass_between_two_stops_is_named_once() {
        let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ends = [0.0, 1.0].map(|x| Point3::new(x, 0.0, 0.0));
        let line = geom::NurbsCurve3::new(knots, ends.to_vec(), vec![1.0; 2]).unwrap();
        let whole = Curve3::Nurbs(std::sync::Arc::new(line.clone()));
        let walk = crate::chart::walk(&whole, line.domain());
        let [a, b] = [walk[1], walk[2]];
        let middle = geom::mid_param(a, b);
        let p = line.eval(middle);
        assert_eq!(line.eval(a).distance(p), line.eval(b).distance(p));
        let found = super::passes(&line, p, FileBand::test(1e-9));
        assert!(
            matches!(found[..], [t] if (t - middle).abs() < 1e-9),
            "{found:?}"
        );
    }

    /// **A whole turn or more is told from a curve that goes over itself.**
    /// A helix of two turns is run as far as its vertices stand, all of it
    /// between its ends. A circle gone round twice is run once by no more than
    /// one turn, from a point to itself or to another, and names no one stretch
    /// of itself.
    #[test]
    fn a_spline_that_goes_over_itself_is_run_once() {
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
            std::sync::Arc::new(net)
        };
        let file = FileBand::test(1e-9);
        let (helix, ring) = (wound(0.1), wound(0.0));
        for (carrier, (from, to), closed, want) in [
            (&helix, (0.0, 8.0), false, (0.0, 8.0)),
            (&helix, (0.5, 7.25), false, (0.5, 7.25)),
            (&helix, (3.0, 3.01), false, (3.0, 3.01)),
            (&ring, (0.0, 8.0), true, (0.0, 4.0)),
            (&ring, (1.0, 6.5), false, (1.0, 2.5)),
            (&ring, (0.0, 7.0), false, (0.0, 3.0)),
            (&ring, (3.0, 1.0), false, (3.0, 5.0)),
        ] {
            let ends = (carrier.eval(from), carrier.eval(to), closed);
            let got = spline_trim(1, carrier, ends, file).unwrap();
            let off = |turn: f64| {
                let by = |got: f64, want: f64| (got - want - turn).abs();
                by(got.once.0, want.0).max(by(got.once.1, want.1))
            };
            // The ring has the same run a turn on.
            assert!(
                off(0.0) < 1e-7 || off(4.0) < 1e-7,
                "{from} to {to}: {got:?} for {want:?}"
            );
            let twice = std::ptr::eq(carrier, &raw const ring);
            let trim = if twice { (0.0, 8.0) } else { got.once };
            assert_eq!(got.trim, trim, "{from} to {to}");
        }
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

    /// A quarter circle's cubic from `(1, 0)` to `(0, 1)`, or, `closed`,
    /// four of them round to `(1, 0)`, on the parameter 0 to 1 a quarter.
    fn arc(closed: bool) -> std::sync::Arc<geom::NurbsCurve3<f64>> {
        const K: f64 = 0.552_284_749_830_793_6;
        let quarters = if closed { 4 } else { 1 };
        let mut net = vec![Point3::new(1.0, 0.0, 0.0)];
        let mut knots = vec![0.0; 4];
        let (mut x, mut y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        for q in 1..=quarters {
            net.extend([x + y * K, y + x * K, y].map(|v| Point3::origin() + v));
            (x, y) = (y, -x);
            knots.extend([f64::from(q); 3]);
        }
        knots.push(f64::from(quarters));
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let weights = vec![1.0; net.len()];
        std::sync::Arc::new(geom::NurbsCurve3::new(knots, net, weights).unwrap())
    }

    fn file() -> FileBand {
        FileBand::new(1e-6, geom_core::Tol::witness()).unwrap()
    }

    /// **An edge's part of its spline is read off its vertices**, to the
    /// domain's own end where one stands there.
    #[test]
    fn a_spline_edge_covers_the_part_its_vertices_stand_on() {
        let n = arc(false);
        for (t0, t1) in [(0.0, 1.0), (0.25, 0.75), (0.0, 0.5), (0.5, 1.0)] {
            let ends = (n.eval(t0), n.eval(t1), false);
            let (a, b) = spline_trim(1, &n, ends, file()).unwrap().trim;
            assert!(
                (a - t0).abs() < 1e-8 && (b - t1).abs() < 1e-8,
                "({t0}, {t1}) reads ({a}, {b})"
            );
            assert!(t0 > 0.0 || a.to_bits() == t0.to_bits(), "the start itself");
            assert!(t1 < 1.0 || b.to_bits() == t1.to_bits(), "the end itself");
        }
        // A vertex at the end at the file's band is the end, though a point
        // further in is nearer to it.
        let ends = (n.eval(3e-7), n.eval(1.0 - 3e-7), false);
        let near = spline_trim(1, &n, ends, file()).unwrap().trim;
        assert_eq!(near, n.domain(), "each vertex half the band off its end");
    }

    /// **Vertices that place no part of the spline refuse**, each for what
    /// was read and never for the whole domain: one off the curve, by the
    /// distance proved, which is no more than its own, and with the ε_in that
    /// takes it; an end before its start on an open curve; and an edge through
    /// a closed curve's own start, though the arc between the same two vertices
    /// that stays off it is read.
    #[test]
    fn a_spline_edge_its_vertices_do_not_place_refuses_typed() {
        let n = arc(false);
        let off = n.eval(0.5) + Vec3::new(0.0, 0.0, 1e-3);
        match spline_trim(7, &n, (n.eval(0.0), off, false), file()) {
            Err(StepImportError::Interpretation {
                id: 7,
                refusal:
                    Refusal::EvidenceMiss {
                        reading: Reading::VertexOnSpline,
                        miss,
                        agrees_at: AgreesAt::Found { eps_in, .. },
                    },
                ..
            }) => assert!(
                miss <= 1e-3 && miss > 0.97e-3 && eps_in > 1e-3 && eps_in < 1.2e-3,
                "{miss} {eps_in}"
            ),
            other => panic!("a vertex off its curve: {other:?}"),
        }
        match spline_trim(8, &n, (n.eval(0.75), n.eval(0.25), false), file()) {
            Err(StepImportError::Topology { id: 8, what }) => {
                assert!(what.contains("runs against its own curve"), "{what}");
            }
            other => panic!("an edge run backward: {other:?}"),
        }
        let ring = arc(true);
        let across = spline_trim(9, &ring, (ring.eval(3.5), ring.eval(0.5), false), file());
        assert_eq!(
            across.unwrap().trim,
            ring.domain(),
            "across the ring's start"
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
