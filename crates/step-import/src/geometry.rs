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
/// A curve can [pass](passes) a vertex twice, where it crosses itself or turns
/// back beside itself, and which pass is the edge's is then the file's to say.
/// The edge runs forward, so on an open curve only a pass of the start before a
/// pass of the end is a run of it. Where there is more than one the edge's own
/// walls are asked, by `off_walls`: a run with one point proved off either is not
/// the edge. Where one run is left it is taken ([`one_run`]), and where more are,
/// the edge refuses. Where the walls deny every run the file is wrong about
/// more than the vertex, and the edge is read from the nearest points, to be
/// refused by its own miss.
///
/// A vertex that stands at its own end of the domain is on that end, and a second
/// pass of it is asked only where the walls deny the first: a curve stated whole
/// is the plain reading, where the walls hold both.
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
/// - a vertex stands where the curve passes it twice, and the edge could run
///   from or to either pass (`Refusal::TwoPasses`);
/// - the end's point does not lie past the start's on an open curve, so the
///   edge runs against it ([`StepImportError::Topology`]);
/// - the search for a nearest point spends its work
///   ([`StepImportError::BuildSpent`]).
pub(crate) fn spline_trim(
    id: u64,
    n: &std::sync::Arc<geom::NurbsCurve3<f64>>,
    [(start, p_start), (end, p_end)]: [(u64, Point3<f64>); 2],
    off_walls: &dyn Fn(Point3<f64>) -> bool,
    file: FileBand,
) -> Result<Covered, StepImportError> {
    let closed = start == end;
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
    let starts = passes(n, p_start, file);
    let run = starts
        .iter()
        .flat_map(|a| ends.iter().map(move |b| (a.at, b.at)))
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
    let loops = at_end(n.eval(lo), n.eval(hi));
    let (t0, t1) = if closed {
        (t0, t1)
    } else {
        let (own_start, own_end) = ([t0, lo], [t1, hi]);
        let [starts, ends] = if loops {
            // The two ends of a closed curve's domain are one place.
            [
                past_seam(starts, (lo, hi), true),
                past_seam(ends, (lo, hi), false),
            ]
        } else {
            [starts, ends]
        };
        let runs = |own: bool| -> Vec<Run> {
            let from = choices(&starts, own_start, own);
            let to = choices(&ends, own_end, own);
            // An edge of a closed curve may run on through its start, so there
            // every pair is a run.
            let pairs = from
                .iter()
                .flat_map(|&from| to.iter().map(move |&to| Run { from, to }));
            pairs
                .filter(|run| loops || run.from.at < run.to.at)
                .collect()
        };
        let on_walls = |run: &Run| !run.stations((lo, hi)).any(|t| off_walls(n.eval(t)));
        let mut left = runs(true);
        if starts.len() > 1 || ends.len() > 1 {
            left.retain(on_walls);
            if left.is_empty() {
                left = runs(false);
                left.retain(on_walls);
            }
        }
        let one_place = at_end(p_start, p_end);
        let run = one_run(left, one_place).map_err(|(of_start, gap)| {
            let vertex = if of_start { start } else { end };
            file.refused(id, file.two_passes(vertex, gap))
        })?;
        run.unwrap_or((t0, t1))
    };
    if t0 < t1 {
        return Ok(all_of((t0, t1)));
    }
    if loops {
        return Ok(all_of((lo, hi)));
    }
    Err(StepImportError::Topology {
        id,
        what: "an edge whose end lies at or before its start on the spline it is stated on: \
               the edge runs against its own curve. Recourse: re-export the file",
    })
}

/// One pass of a curve by a point ([`passes`]).
#[derive(Clone, Copy, Debug)]
struct Pass {
    /// The parameter of the curve's nearest point to it there.
    at: f64,
    /// How far that point stands off it, in metres.
    off: f64,
    /// The stretch of the curve about it that was read as this pass.
    over: (f64, f64),
}

/// **Where `n` passes `p`** at the file's band, ascending.
///
/// Two stretches of the curve at `p` are two passes where the curve between them
/// leaves `p` by more than the band's escalation. Where it does not, they are
/// one, a cusp among them: no choice between them moves the edge by more than
/// that.
///
/// The curve is halved down to pieces that each stand wholly off `p`, or wholly
/// within the escalation of it, both read off the piece's control points, whose
/// hull holds it. A piece that is neither is longer than the band, so the
/// halving ends, and no stretch at `p` is stepped over. A piece off `p` is halved
/// in turn until its box stands past the escalation, which is the proof that the
/// curve leaves `p` there, or the whole of it lies within.
fn passes(n: &std::sync::Arc<geom::NurbsCurve3<f64>>, p: Point3<f64>, file: FileBand) -> Vec<Pass> {
    let at_p = |gap: f64| file.read(Reading::VertexOnSpline, gap) == Read::Zero;
    let near = file.band().escalate();
    // The stretches within the escalation, each run together with the last
    // where the curve between has not left `p`.
    let mut by: Vec<(f64, f64)> = Vec::new();
    let mut left = true;
    let mut ahead = vec![n.as_ref().clone()];
    while let Some(piece) = ahead.pop() {
        let (lo, hi) = piece.domain();
        let gap = box_gap(piece.control(), p);
        if gap > near {
            left = true;
            continue;
        }
        // A piece that grazes the escalation from within is settled by its size.
        let first = piece.control().first();
        let small = |q: &Point3<f64>| first.is_some_and(|f| f.distance(*q) <= near / 1024.0);
        let within = piece.control().iter().all(|q| q.distance(p) <= near);
        if !within
            && !piece.control().iter().all(small)
            && let Ok((first, second)) = piece.split_at(geom::mid_param(lo, hi))
        {
            ahead.extend([second, first]);
            continue;
        }
        if at_p(gap) {
            match by.last_mut() {
                Some(last) if !left => last.1 = hi,
                _ => by.push((lo, hi)),
            }
            left = false;
        } else {
            left |= !within;
        }
    }
    let whole = Curve3::Nurbs(std::sync::Arc::clone(n));
    by.into_iter()
        .filter_map(|(lo, hi)| {
            let found = geom::NearestOn::over(&whole, (lo, hi)).nearest(
                crate::build::included(p),
                None,
                file.band().zero() / 64.0,
                &mut crate::stand_off::tubes(),
            );
            let foot = n.project_from_seed(p, found.t);
            let foot = geom_brep::stopped_foot::foot_on(foot, file.band(), Reading::SplineFoot);
            let at = foot.map_or(found.t, |foot| foot.iterate().t);
            let at = if (lo..=hi).contains(&at) { at } else { found.t };
            at_p(found.upper).then_some(Pass {
                at,
                off: found.upper,
                over: (lo, hi),
            })
        })
        .collect()
}

/// How far `p` stands off the box of `points`, which no point of their hull is
/// nearer than.
fn box_gap(points: &[Point3<f64>], p: Point3<f64>) -> f64 {
    let p = p.to_array();
    let off = |k: usize| {
        let along = points.iter().map(|q| q.to_array()[k] - p[k]);
        let (least, most) = along.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        });
        least.max(-most).max(0.0)
    };
    geom_core::Vec3::new(off(0), off(1), off(2)).norm()
}

/// The `passes` of a closed curve, whose domain's ends `(lo, hi)` are one place,
/// with a pass through it counted once: on the start's side for an edge's start,
/// and on the end's for its end, as the edge runs away from the one and up to the
/// other.
fn past_seam(mut passes: Vec<Pass>, (lo, hi): (f64, f64), of_start: bool) -> Vec<Pass> {
    let through = passes.len() > 1
        && passes.first().is_some_and(|first| first.over.0 <= lo)
        && passes.last().is_some_and(|last| last.over.1 >= hi);
    if through && of_start {
        passes.pop();
    } else if through {
        passes.remove(0);
    }
    passes
}

/// **Where an edge's vertex may stand on its curve**: each of its `passes`, or `t`
/// alone, where it stands on the one pass, or where it is the vertex's `own` end of
/// the domain and that `settles` it.
fn choices(passes: &[Pass], [t, own]: [f64; 2], settles: bool) -> Vec<Pass> {
    let on_it = |pass: &Pass| pass.over.0 <= t && t <= pass.over.1;
    let one = passes.len() < 2 && passes.iter().all(on_it);
    if !one && !(settles && t.to_bits() == own.to_bits()) {
        return passes.to_vec();
    }
    vec![Pass {
        at: t,
        off: 0.0,
        over: (t, t),
    }]
}

/// A run of a curve from a pass of an edge's start to one of its end.
#[derive(Clone, Copy, Debug)]
struct Run {
    from: Pass,
    to: Pass,
}

impl Run {
    /// Whether it ends within the stretch that its start is read over, or starts
    /// within its end's, so that it is no longer than a few of the band.
    fn short(&self) -> bool {
        self.from.at < self.to.at
            && (self.to.at <= self.from.over.1 || self.to.over.0 <= self.from.at)
    }

    /// Parameters inside the run, on through the end of a closed curve's
    /// `domain` where it ends before it starts.
    fn stations(&self, (lo, hi): (f64, f64)) -> impl Iterator<Item = f64> + use<> {
        let (from, to) = (self.from.at, self.to.at);
        let length = if from < to {
            to - from
        } else {
            to - from + hi - lo
        };
        (1..8_u32).map(move |eighth| {
            let t = from + length * f64::from(eighth) / 8.0;
            if t > hi { t - (hi - lo) } else { t }
        })
    }
}

/// **The one of `runs` that the edge can be**, or `None` of none.
///
/// Runs that are all [short](Run::short) are one: no choice between them moves the
/// edge by more than the band's escalation, and the nearest is taken. Between two
/// vertices at `one_place`, a run that is not short is the edge before any that is,
/// which would be no longer than the band.
///
/// # Errors
///
/// Where more than one run is left: whether it is the start that has more than
/// one pass among them, and how far its vertex stands off the second nearest.
fn one_run(mut runs: Vec<Run>, one_place: bool) -> Result<Option<(f64, f64)>, (bool, f64)> {
    runs.sort_by(|a, b| (a.from.off + a.to.off).total_cmp(&(b.from.off + b.to.off)));
    let all_short = runs.iter().all(Run::short);
    if one_place && !all_short {
        runs.retain(|run| !run.short());
    }
    if !all_short && runs.len() > 1 {
        let second = |of: fn(&Run) -> Pass| {
            let mut places: Vec<Pass> = runs.iter().map(of).collect();
            places.sort_by(|a, b| a.off.total_cmp(&b.off));
            let first = places.first()?.at;
            places
                .iter()
                .find(|p| p.at.to_bits() != first.to_bits())
                .map(|p| p.off)
        };
        let of_start = second(|run| run.from).map(|off| (true, off));
        if let Some(refused) = of_start.or_else(|| second(|run| run.to).map(|off| (false, off))) {
            return Err(refused);
        }
    }
    Ok(runs.first().map(|run| (run.from.at, run.to.at)))
}

/// **Whether `p` is proved past `file`'s band off `wall`**, by a distance that the
/// wall is no nearer than: a wall with a distance has its own, and a spline is
/// halved, the piece nearest `p` first, until the control points of every piece
/// that is left stand off `p`, or one piece lies wholly about it. What is not proved
/// within the work allowed is not off.
pub(crate) fn off_wall(wall: &geom::Surface<f64>, p: Point3<f64>, file: FileBand) -> bool {
    let apart = |gap: f64| file.read(Reading::VertexOnSpline, gap) == Read::Apart;
    let geom::Surface::Nurbs(wall) = wall else {
        return geom_brep::curve_face::carrier_distance::foot(wall, p)
            .is_some_and(|near| apart(near.least.abs()));
    };
    let mut ahead = vec![(wall.knot_values_u().domain(), wall.knot_values_v().domain())];
    let wall: geom::NurbsSurface<geom_core::Interval> =
        geom_core::scalar_map::Included::included(wall.as_ref());
    // How far a piece's box stands off `p`, or `None` where that decides nothing.
    let gap = |(u, v): Rect| {
        // Rounding is far below the band that the box is read at.
        let middle = |x: geom_core::Interval| geom_core::SpanLocate::middle(x);
        let net: Option<Vec<Point3<f64>>> = (wall.rect_net(u, v)?.iter())
            .map(|q| {
                let [x, y, z] = q.to_array().map(middle);
                Some(Point3::new(x?, y?, z?))
            })
            .collect();
        let net = net?;
        let about = net.iter().all(|q| !apart(q.distance(p)));
        (!about).then(|| box_gap(&net, p))
    };
    for _ in 0..WALL_PIECES {
        let Some(((u0, u1), (v0, v1))) = ahead.pop() else {
            return true;
        };
        let (u, v) = (geom::mid_param(u0, u1), geom::mid_param(v0, v1));
        let mut parts = Vec::with_capacity(4);
        for us in [(u0, u), (u, u1)] {
            for vs in [(v0, v), (v, v1)] {
                let Some(gap) = gap((us, vs)) else {
                    return false;
                };
                if !apart(gap) {
                    parts.push((gap, (us, vs)));
                }
            }
        }
        parts.sort_by(|a, b| b.0.total_cmp(&a.0));
        ahead.extend(parts.into_iter().map(|(_, part)| part));
    }
    false
}

/// A rectangle of a chart: its range in `u`, and in `v`.
type Rect = ((f64, f64), (f64, f64));

/// The most pieces of a spline wall that [`off_wall`] halves for a point.
const WALL_PIECES: usize = 1024;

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

    /// The cubic Bézier curve of `control`, over the domain `[0, 1]`, that climbs
    /// by `climb` along `z` as it goes.
    fn bezier(control: [(f64, f64); 4], climb: f64) -> std::sync::Arc<geom::NurbsCurve3<f64>> {
        let knots = [[0.0; 4], [1.0; 4]].concat();
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let heights = [0.0, 1.0, 2.0, 3.0].map(|k| climb * k / 3.0);
        let control = control.into_iter().zip(heights);
        let control = control.map(|((x, y), z)| Point3::new(x, y, z)).collect();
        let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
        std::sync::Arc::new(net)
    }

    /// Which vertex [`spline_trim`] refuses for standing on two passes, and how
    /// far off the second it stands.
    fn on_two_passes(
        n: &std::sync::Arc<geom::NurbsCurve3<f64>>,
        ends: [(u64, Point3<f64>); 2],
    ) -> (u64, f64) {
        match spline_trim(9, n, ends, &|_| false, FileBand::test(1e-6)) {
            Err(StepImportError::Interpretation {
                id,
                refusal: Refusal::TwoPasses { vertex, gap, .. },
                ..
            }) => {
                assert_eq!(id, 9, "the edge is named");
                (vertex, gap)
            }
            other => panic!("a vertex on two passes: {other:?}"),
        }
    }

    /// A curve that comes back over itself once, `climb` being how far it climbs
    /// over its whole length, and the parameters `a` and `1 - a` where it does.
    fn looped(climb: f64) -> (std::sync::Arc<geom::NurbsCurve3<f64>>, f64) {
        let control = [(0.0, 0.0), (3.0, 2.0), (-2.0, 2.0), (1.0, 0.0)];
        let n = bezier(control, climb);
        // The curve is its own mirror image about its middle.
        let apart = |t: f64| n.eval(1.0 - t).x - n.eval(t).x;
        let (mut lo, mut hi) = (0.01, 0.49);
        for _ in 0..100 {
            let middle = geom::mid_param(lo, hi);
            if apart(middle) * apart(lo) > 0.0 {
                lo = middle;
            } else {
                hi = middle;
            }
        }
        (n, lo)
    }

    /// **A vertex where the curve crosses itself is on two passes of it**, and
    /// refuses where the edge could run from or to either. Where the other end
    /// leaves one run, the edge is that run: the loop itself, between two
    /// vertices at the crossing, or a part of it that ends there.
    #[test]
    fn a_vertex_at_a_crossing_refuses_unless_one_run_is_left() {
        let (n, a) = looped(0.0);
        let b = 1.0 - a;
        assert!(n.eval(a).distance(n.eval(b)) < 1e-12 && n.eval(a).distance(n.eval(0.5)) > 0.1);
        for (from, to) in [(a, b), (0.45, b), (a, 0.55)] {
            let ends = [(1, n.eval(from)), (2, n.eval(to))];
            let got = spline_trim(9, &n, ends, &|_| false, FileBand::test(1e-6))
                .unwrap()
                .trim;
            let off = (got.0 - from).abs().max((got.1 - to).abs());
            assert!(off < 1e-7, "{from} to {to}: {got:?}");
        }
        // Each of these could take the loop in too, or leave it out.
        for (from, to, on) in [(0.1 * a, a, 2), (b, 1.0 - 0.1 * a, 1)] {
            let (vertex, gap) = on_two_passes(&n, [(1, n.eval(from)), (2, n.eval(to))]);
            assert_eq!(vertex, on);
            assert!(gap < 1e-9, "{gap}");
        }
    }

    /// **A vertex within the band of two passes that run by each other refuses**,
    /// though it stands on one of them as printed. Where the other is past the
    /// band the vertex is on the one.
    #[test]
    fn a_vertex_in_the_band_of_a_second_pass_refuses() {
        for (apart, refuses) in [(5e-7, true), (5e-6, false)] {
            let (_, a) = looped(0.0);
            let (n, _) = looped(apart / (1.0 - 2.0 * a));
            let ends = [(1, n.eval(0.1 * a)), (2, n.eval(a))];
            if refuses {
                let (vertex, gap) = on_two_passes(&n, ends);
                assert_eq!(vertex, 2);
                assert!((gap - apart).abs() < 1e-8, "{gap}");
            } else {
                let got = spline_trim(9, &n, ends, &|_| false, FileBand::test(1e-6))
                    .unwrap()
                    .trim;
                assert!((got.1 - a).abs() < 1e-7, "{got:?}");
            }
        }
    }

    /// The clamped cubic through `control` in the plane, its knots even.
    fn cubic(control: &[(f64, f64)]) -> std::sync::Arc<geom::NurbsCurve3<f64>> {
        let spans = u32::try_from(control.len() - 3).unwrap();
        let inner = (1..spans).map(|k| f64::from(k) / f64::from(spans));
        let knots = [0.0; 4].into_iter().chain(inner).chain([1.0; 4]).collect();
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let weights = vec![1.0; control.len()];
        let control = control
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        std::sync::Arc::new(geom::NurbsCurve3::new(knots, control, weights).unwrap())
    }

    /// **An edge that ends beside the crossing, however short, is a run**, and
    /// where its walls do not hold the loop it is the one: either way along, from
    /// a length within the band to one far past it. Red where an end near its own
    /// start is no run, for the loop is then the one left.
    #[test]
    fn a_short_edge_beside_a_crossing_is_told_from_the_loop_by_its_walls() {
        let (n, a) = looped(0.0);
        let speed = n.deriv(a).norm();
        // The loop is the curve above its crossing by this much.
        let above = n.eval(a).y + 0.1;
        let off_walls = |p: Point3<f64>| p.y > above;
        for length in [2e-6, 5e-6, 9e-6, 1.5e-5, 1e-3] {
            let (near, far) = (3e-7 / speed, (3e-7 + length) / speed);
            for (from, to) in [(1.0 - a + near, 1.0 - a + far), (a - far, a - near)] {
                let ends = [(1, n.eval(from)), (2, n.eval(to))];
                let file = FileBand::test(1e-6);
                let got = spline_trim(9, &n, ends, &off_walls, file).unwrap().trim;
                let off = (got.0 - from).abs().max((got.1 - to).abs());
                assert!(off < 1e-9, "{length} from {from}: {got:?}");
                on_two_passes(&n, ends);
            }
        }
    }

    /// **Where the walls deny every run the edge is read from the nearest
    /// points**, and not refused for its vertex.
    #[test]
    fn walls_that_hold_no_run_leave_the_nearest() {
        let (n, a) = looped(0.0);
        let ends = [(1, n.eval(0.1 * a)), (2, n.eval(a - 1e-8))];
        let got = spline_trim(9, &n, ends, &|_| true, FileBand::test(1e-6)).unwrap();
        assert!((got.trim.1 - a).abs() < 1e-7, "{got:?}");
    }

    /// **A vertex at its own end of the domain is on that end**, though the curve
    /// passes it again, unless the walls deny that run.
    #[test]
    fn a_vertex_at_its_own_end_of_the_domain_is_on_it() {
        let (n, a) = looped(0.0);
        let (n, _) = n.cut_to((a, 1.0)).unwrap();
        let n = std::sync::Arc::new(n);
        let b = 1.0 - a;
        let (start, to) = (n.eval(a), 1.0 - 0.1 * a);
        let ends = [(1, start), (2, n.eval(to))];
        let above = start.y + 0.1;
        for (loops_off, from) in [(false, a), (true, b)] {
            let off_walls = |p: Point3<f64>| loops_off && p.y > above;
            let got = spline_trim(9, &n, ends, &off_walls, FileBand::test(1e-6));
            let got = got.unwrap().trim;
            assert!((got.0 - from).abs() < 1e-7, "{got:?} for {from}");
        }
    }

    /// **The start of a closed curve is passed once**: a vertex in the corner that
    /// it makes, off both domain ends and on each side of it, is on the side that
    /// its edge runs along.
    #[test]
    fn a_vertex_in_the_corner_of_a_closed_curve_is_passed_once() {
        let drop = bezier([(0.0, 0.0), (1.0, 0.6), (1.0, -0.6), (0.0, 0.0)], 0.0);
        let corner = Point3::new(1.5e-6, 0.0, 0.0);
        let half = drop.eval(0.5);
        for (ends, want) in [
            ([(1, corner), (2, half)], (0.0, 0.5)),
            ([(1, half), (2, corner)], (0.5, 1.0)),
        ] {
            let got = spline_trim(9, &drop, ends, &|_| false, FileBand::test(1e-6));
            let got = got.unwrap().trim;
            let off = (got.0 - want.0).abs().max((got.1 - want.1).abs());
            assert!(off < 1e-5, "{got:?} for {want:?}");
        }
    }

    /// **On a closed curve a run may go on through its start**, so a vertex at the
    /// crossing of a figure of eight refuses, whether the other end stands before
    /// one of its passes or not.
    #[test]
    fn a_run_through_a_closed_curves_start_is_counted() {
        let eight = [
            (-1.0, 0.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, -2.0),
            (2.0, 0.0),
            (1.0, 2.0),
            (0.0, -1.0),
            (-1.0, -1.0),
            (-1.0, 0.0),
        ];
        let n = cubic(&eight);
        // It is its own mirror image in `y = 0`, and crosses itself there.
        let (mut lo, mut hi) = (0.1, 0.45);
        assert!(n.eval(lo).y > 0.0 && n.eval(hi).y < 0.0);
        for _ in 0..100 {
            let middle = geom::mid_param(lo, hi);
            if n.eval(middle).y > 0.0 {
                lo = middle;
            } else {
                hi = middle;
            }
        }
        let crossing = (1, n.eval(lo));
        for other in [0.05, 0.5, 0.95] {
            let other = (2, n.eval(other));
            assert_eq!(on_two_passes(&n, [crossing, other]).0, 1);
            assert_eq!(on_two_passes(&n, [other, crossing]).0, 1);
        }
    }

    /// **A second pass past the band's zero is not the vertex's**, though within
    /// the escalation of it, and is no reason to refuse.
    #[test]
    fn a_pass_in_the_band_is_not_the_vertexs() {
        let (n, a) = looped(0.0);
        let (at, along) = (n.eval(a), n.deriv(a));
        let speed = along.norm();
        // The sine of the angle that the two passes cross at.
        let across = 2.0 * along.x.abs() * along.y.abs() / (speed * speed);
        for off in [1.2e-6, 1.6e-6, 2e-6, 3e-6, 5e-6] {
            let to = a - off / across / speed;
            assert!(n.eval(to).distance(at) < 1e-5);
            let ends = [(1, n.eval(0.1 * a)), (2, n.eval(to))];
            let got = spline_trim(9, &n, ends, &|_| false, FileBand::test(1e-6));
            let got = got.unwrap().trim;
            assert!((got.1 - to).abs() < 1e-7, "{off}: {got:?}");
        }
    }

    /// **A curve that goes away and comes back between two of its even parameters
    /// has left**: its two passes are two. Red where whether it left is read at a
    /// piece's ends and middle.
    #[test]
    fn a_curve_that_leaves_between_samples_has_left() {
        // Two lobes, a run through the origin at each quarter.
        let lobe = [(0.0, 0.0), (1.5, 1.0), (1.5, -1.0), (0.0, 0.0)];
        let ends: Vec<f64> = (0..5_u32).map(|k| f64::from(k) / 4.0).collect();
        let mut knots = vec![0.0; 4];
        knots.extend(ends[1..4].iter().flat_map(|&k| [k; 3]));
        knots.extend([1.0; 4]);
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let mut control = vec![Point3::new(0.0, 0.0, 0.0)];
        for turn in 0..4_u32 {
            let (s, c) = (f64::from(turn) * 0.7).sin_cos();
            let turned = |&(x, y): &(f64, f64)| Point3::new(c * x - s * y, s * x + c * y, 0.0);
            control.extend(lobe[1..].iter().map(turned));
        }
        let weights = vec![1.0; control.len()];
        let n = geom::NurbsCurve3::new(knots, control, weights).unwrap();
        let n = std::sync::Arc::new(n);
        let found = super::passes(&n, Point3::new(0.0, 0.0, 0.0), FileBand::test(1e-6));
        let at: Vec<f64> = found.iter().map(|pass| pass.at).collect();
        assert_eq!(at.len(), 5, "{at:?}");
        assert!(
            at.iter().zip(&ends).all(|(a, b)| (a - b).abs() < 1e-5),
            "{at:?}"
        );
    }

    /// **A cusp is one pass of a vertex at it**, and so is the start of a closed
    /// curve, whose two ends are one place.
    #[test]
    fn a_cusp_and_a_closed_curves_start_are_one_pass() {
        let file = FileBand::test(1e-6);
        let cusp = bezier([(0.0, 0.0), (1.0, 1.0), (0.0, 1.0), (1.0, 0.0)], 0.0);
        assert!(cusp.deriv(0.5).norm() < 1e-12, "a cusp");
        for (from, to) in [(0.5, 1.0), (0.0, 0.5), (0.5, 0.8)] {
            let ends = [(1, cusp.eval(from)), (2, cusp.eval(to))];
            let got = spline_trim(9, &cusp, ends, &|_| false, file).unwrap().trim;
            // A point at the cusp is within ε of it for a stretch of its root.
            let off = (got.0 - from).abs().max((got.1 - to).abs());
            assert!(off < 2e-3, "{from} to {to}: {got:?}");
        }
        let ring = arc(true);
        for off in [0.0, 1e-7, 9e-7, 1.1e-6, 3e-6] {
            for (from, to) in [(off, 1.5), (4.0 - off, 1.5), (1.5, off), (1.5, 4.0 - off)] {
                let ends = [(1, ring.eval(from)), (2, ring.eval(to))];
                let got = spline_trim(9, &ring, ends, &|_| false, file);
                assert!(got.is_ok(), "{from} to {to}: {got:?}");
            }
        }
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
            let end = if closed { 1 } else { 2 };
            let ends = [(1, carrier.eval(from)), (end, carrier.eval(to))];
            let got = spline_trim(1, carrier, ends, &|_| false, file).unwrap();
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
            let ends = [(1, n.eval(t0)), (2, n.eval(t1))];
            let (a, b) = spline_trim(1, &n, ends, &|_| false, file()).unwrap().trim;
            assert!(
                (a - t0).abs() < 1e-8 && (b - t1).abs() < 1e-8,
                "({t0}, {t1}) reads ({a}, {b})"
            );
            assert!(t0 > 0.0 || a.to_bits() == t0.to_bits(), "the start itself");
            assert!(t1 < 1.0 || b.to_bits() == t1.to_bits(), "the end itself");
        }
        // A vertex at the end at the file's band is the end, though a point
        // further in is nearer to it.
        let ends = [(1, n.eval(3e-7)), (2, n.eval(1.0 - 3e-7))];
        let near = spline_trim(1, &n, ends, &|_| false, file()).unwrap().trim;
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
        match spline_trim(7, &n, [(1, n.eval(0.0)), (2, off)], &|_| false, file()) {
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
        match spline_trim(
            8,
            &n,
            [(1, n.eval(0.75)), (2, n.eval(0.25))],
            &|_| false,
            file(),
        ) {
            Err(StepImportError::Topology { id: 8, what }) => {
                assert!(what.contains("runs against its own curve"), "{what}");
            }
            other => panic!("an edge run backward: {other:?}"),
        }
        let ring = arc(true);
        let across = spline_trim(
            9,
            &ring,
            [(1, ring.eval(3.5)), (2, ring.eval(0.5))],
            &|_| false,
            file(),
        );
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
