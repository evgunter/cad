//! Per-edge chord points: computed **once** from each edge's certified
//! carrier and consumed by both adjacent faces (the watertightness
//! half of the pure-function invariant, crate docs).
//!
//! Chord counts are deterministic ceil arithmetic from δ, in two steps.
//!
//! **The carrier's own count**: a chord's worst point lands at the
//! edge's target from its carrier (the edge-chord theorem at
//! `sizing::sagitta_step`). The target is δ, on every lane.
//!
//! - Line carriers: 1 chord (a segment of the exact locus).
//! - Circle carriers (radius ρ, forward span Δt): per-chord step
//!   φ = 2·acos(1 − δ/ρ) (the closed-form sagitta bound
//!   ρ(1 − cos(φ/2)) ≤ δ); n is the angular count of Δt at φ
//!   (`sizing::turn_count`), no chord wider than
//!   `sizing::MAX_ANGULAR_TURNS` of a turn.
//! - Ellipse, spiric and B-spline carriers: the curvature-bound step
//!   from each kind's closed-form or hull `sup|C″|`.
//!
//! **The one rule** ([`tighten`]): a face whose lattice the rule reads
//! ([`FaceLattice::of`]: every chart-lane arm's but the cylinder's, which
//! lays none) certifies triangles about that lattice's cells, so
//! each boundary chord's image on it spans at most one lattice step on
//! each chart axis, certified per piece of the edge from the image's speed
//! bound over that piece: a piece of span `Δt` chorded uniformly at `k`
//! chords has `k ≥ ⌈s_u·Δt/h_u⌉` and `⌈s_v·Δt/h_v⌉`, with `(h_u, h_v)` the
//! face's lattice steps (its chart row's at its target; the spline arm's at
//! its lattice share of it, the least over the rows of cells that the
//! piece's image runs beside, [`Steps`]) and `(s_u, s_v)` the per-axis speed over
//! the piece of the face's stored row ([`FaceLattice::speeds`],
//! [`Pcurve::speed_bound`]). The pieces are
//! `crate::schedule`'s dyadic partition of the span ([`Schedule`]), so an
//! image fast near one point of the edge (an arc passing near a sphere's
//! pole or a cone's apex) is chorded finely there only. This is
//! `crates/mesh/README.md` `[mesh.sizing]`'s *rim chords use the face's
//! grid step*, stated once.
//!
//! **The short-loop floor** ([`short_loop_floors`]): a loop whose
//! traversals' counts sum to fewer than three (a lens of two short
//! arcs, a closed edge at a coarse δ) has its edges raised to `⌈3/k⌉`
//! for its `k` traversals, through the rule above, so every loop draws a
//! polygon of at least three points and no lane reads a coarse
//! schedule as a loop with no region.
//!
//! **The coincident-end floor** ([`coincident_end_floors`]): two edges
//! joining one pair of vertices are never both chorded to the one segment
//! between them. Where two or more of them are one chord each, every one
//! of them takes two, through the rule above, whatever its carrier: one
//! segment carried by two edges would be a side of four triangles, two
//! per edge. Each edge's own chord point is its own id, so the mesh holds
//! the two edges as distinct ids at one position where the body touches
//! itself, and each side of the mesh lies in one edge of the body.
//!
//! **Crease joints**: an arc rim of `m ≥ 2` sub-arcs meets its face's C⁰
//! creases at the sub-arc joints, and the chart lane cuts its triangles
//! along those creases, so every joint is a chord point at the joint's own
//! parameter, `t₀ + Δt·geom_brep::sub_arc_joint(k, m).get()`, the expression
//! `sweep::skin::segment_curve` places the joint knot with: a cut of the
//! schedule's pieces.
//!
//! **The chord's lens** (`crate::lens`): after the floors, a chord of a
//! face the lens reads that a boundary point of that face stands in the
//! lens of takes a point at the point's foot on its arc, in rounds that
//! read every face against the same chords.
//!
//! So chord points are a pure function of (carrier + interval, endpoint
//! points, each adjacent face's lattice and the half-edge's image on it,
//! δ), of the sides as a set, and of the chords of every face the edge
//! bounds, as a set: the same whichever face asks first, and whichever
//! edge a round reads first.
//!
//! Polyline endpoints are the topology vertices' points **bitwise**
//! (never `carrier(t₀)`, which is only within ε of them) so every
//! polyline meeting at a vertex shares its mesh vertex id; interior
//! points are `carrier(t)` at the schedule's parameters ([`Schedule`]),
//! `a + (b − a)·i/k` within a piece `[a, b]` of `k` chords, and at the
//! lens's cuts, in `he_plus`-forward order, each evaluated once (the
//! chain's, `crate::lens::Chain`).

use std::collections::HashMap;

use geom::Curve3;
use geom_brep::{ChartAxis, NoSpeedBound, Pcurve};
use geom_core::Bounds;
use topo::{Body, EdgeKey, FaceKey};

use crate::chart_table::ChartRow;
use crate::nurbs_cert::{FaceBounds, Lean, RowSteps, face_bound, lattice_budget};
use crate::sizing::{
    ceil_count, curvature_step, ellipse_step, sagitta_step, spiric_step, turn_count,
};
use crate::types::TessellateError;

/// The chord pass's output: every edge's chord-point ids, the
/// parameters they were sampled at (the schedule's and the lens's cuts),
/// and the faces holding them.
///
/// One value rather than two, because they are ONE derivation and
/// every consumer that reads the ids at a parameter reads both — the
/// chart lane evaluates pcurves at exactly the parameters the 3-D
/// chords were minted at, which is the property that keeps a face's
/// boundary and its neighbour's the same points.
pub(crate) struct ChordPass {
    /// Per-edge chord-point mesh ids, `he_plus`-forward.
    pub ids: HashMap<EdgeKey, Vec<u32>>,
    /// The matching per-edge chord parameters (endpoints included).
    pub params: HashMap<EdgeKey, Vec<f64>>,
    /// **The faces holding each edge's chord points**: the face its
    /// `he_plus` bounds, then the face its `he_minus` bounds (one face
    /// twice on an edge one face's loops use twice, a seam). Read once per
    /// body, here, for the census where the patches join: a face holding a
    /// chord that carries a side keeps it (`crate::join::census`).
    holders: HashMap<EdgeKey, [FaceKey; 2]>,
}

impl ChordPass {
    /// The two faces holding edge `ek`'s chord points ([`Self::holders`]'s
    /// entry), `None` for an edge the pass did not chord.
    pub(crate) fn holders(&self, ek: EdgeKey) -> Option<[FaceKey; 2]> {
        self.holders.get(&ek).copied()
    }
}

/// Computes every edge's chord-point ids (minting interior points into
/// `positions`), in edge-arena order, from `scheduled`, every edge's
/// chain and floor before the division ([`chains`]), with the division
/// points `declined` not laid. `vids` maps topology vertices to their
/// already-minted mesh ids. A run holding a face in `raised` is divided
/// one step finer (`crate::tessellate`'s re-read, `crate::division`).
#[allow(clippy::too_many_arguments)] // the run's inputs, the division's, and the faces it re-reads
pub(crate) fn compute_chords(
    body: &Body<f64>,
    delta: f64,
    raised: &std::collections::HashSet<FaceKey>,
    routes: &crate::tessellate::Routes,
    lifts: &crate::division::Lifts<'_>,
    vids: &HashMap<topo::VertexKey, u32>,
    positions: &mut Vec<geom_core::Point3<f64>>,
    scheduled: &(Chains<'_>, HashMap<EdgeKey, usize>),
    declined: &crate::division::Declined,
) -> Result<(ChordPass, crate::division::Division), TessellateError> {
    let (chains, floors) = scheduled;
    // The run's one division of the turn, then the chord's lens
    // (`crate::lens`), after every floor: a cut only adds points
    // (`crate::division::lay`).
    let (chains, division) = crate::division::lay(
        &crate::division::Run {
            body,
            routes,
            lifts,
            delta,
            raised,
        },
        chains,
        floors,
        declined,
    )?;
    let mut chords = HashMap::new();
    // Chord PARAMETERS per edge (`he_plus`-forward, endpoints
    // included) — the trimmed-face lane evaluates pcurves at exactly
    // the chord parameters, so both stay one derivation.
    let mut params = HashMap::new();
    let mut holders = HashMap::new();
    for (ek, _) in body.edges() {
        let curve = crate::boundary::edge_curve(body, ek)?;
        let (t0, t1) = curve.params();
        let (vs, ve) = edge_ends(body, ek)?;
        let chain = &chains[&ek];
        let mut ids = vec![vertex_id(vids, vs, "start vertex")?];
        let mut ts = vec![t0];
        for (t, p) in chain.interior() {
            #[allow(clippy::cast_possible_truncation)]
            let id = positions.len() as u32;
            positions.push(p);
            ids.push(id);
            ts.push(t);
        }
        ids.push(vertex_id(vids, ve, "end vertex")?);
        ts.push(t1);
        chords.insert(ek, ids);
        params.insert(ek, ts);
        holders.insert(ek, edge_holders(body, ek)?);
    }
    Ok((
        ChordPass {
            ids: chords,
            params,
            holders,
        },
        division,
    ))
}

/// Topology vertex `vk`'s mesh id, its miss named `what`.
fn vertex_id(
    vids: &HashMap<topo::VertexKey, u32>,
    vk: topo::VertexKey,
    what: &'static str,
) -> Result<u32, TessellateError> {
    vids.get(&vk)
        .copied()
        .ok_or(TessellateError::MissingEntity { what })
}

/// Every edge's chain (`crate::lens::Chain`), by key.
pub(crate) type Chains<'a> = HashMap<EdgeKey, crate::lens::Chain<'a>>;

/// **Every edge's chain before the division and the lens are read**
/// (`crate::lens::Chain`): its schedule ([`tighten`]) raised by the
/// short-loop and the coincident-end floors, its ends the topology
/// vertices' points at their mesh ids in `positions`; and beside them
/// each edge a floor raised, with the count the floor holds it to. A
/// curved edge of a face in `raised` takes one chord more than its
/// carrier asks (`crate::tessellate`'s re-read); a rim's chain is then
/// the division's (`crate::division`).
#[allow(clippy::too_many_arguments)] // the pass's inputs, and the faces it re-reads
pub(crate) fn chains<'a>(
    body: &'a Body<f64>,
    delta: f64,
    raised: &std::collections::HashSet<FaceKey>,
    routes: &crate::tessellate::Routes,
    vids: &HashMap<topo::VertexKey, u32>,
    positions: &[geom_core::Point3<f64>],
    bounds: &mut FaceBounds,
) -> Result<(Chains<'a>, HashMap<EdgeKey, usize>), TessellateError> {
    // Each face's lattice, read once for the whole pass.
    let mut lattices = HashMap::new();
    let mut counts: HashMap<EdgeKey, usize> = HashMap::new();
    let mut schedules: HashMap<EdgeKey, Schedule> = HashMap::new();
    for (ek, _) in body.edges() {
        let curve = crate::boundary::edge_curve(body, ek)?;
        let n = carrier_count(curve, delta, ek)?;
        let n = if !matches!(curve.carrier(), Curve3::Line(_))
            && edge_holders(body, ek)?.iter().any(|f| raised.contains(f))
        {
            n + 1
        } else {
            n
        };
        // The one rule (module docs), on every carrier kind: a straight
        // wall edge is one 3-D chord but many UV steps of its wall's
        // lattice.
        let schedule = tighten(body, routes, curve, ek, delta, bounds, &mut lattices, n)?;
        counts.insert(ek, schedule.count());
        schedules.insert(ek, schedule);
    }
    // The short-loop floor (module docs): raised through `tighten`, so a
    // raised count still lands on every crease joint.
    let mut floors = HashMap::new();
    for (ek, floor) in short_loop_floors(body, &counts) {
        let curve = crate::boundary::edge_curve(body, ek)?;
        let schedule = tighten(body, routes, curve, ek, delta, bounds, &mut lattices, floor)?;
        counts.insert(ek, schedule.count());
        schedules.insert(ek, schedule);
        floors.insert(ek, floor);
    }
    // The coincident-end floor (module docs), after the short-loop floor,
    // whose raised counts it reads.
    for ek in coincident_end_floors(body, &counts)? {
        let curve = crate::boundary::edge_curve(body, ek)?;
        let schedule = tighten(body, routes, curve, ek, delta, bounds, &mut lattices, 2)?;
        counts.insert(ek, schedule.count());
        schedules.insert(ek, schedule);
        let floor = floors.entry(ek).or_insert(2);
        *floor = (*floor).max(2);
    }
    let mut chains = HashMap::new();
    for (ek, _) in body.edges() {
        let curve = crate::boundary::edge_curve(body, ek)?;
        let (t0, t1) = curve.params();
        let (vs, ve) = edge_ends(body, ek)?;
        let at =
            |vk, what| Ok::<_, TessellateError>(positions[vertex_id(vids, vk, what)? as usize]);
        let ends = (at(vs, "start vertex")?, at(ve, "end vertex")?);
        let mut ts = vec![t0];
        ts.extend(schedules[&ek].interior());
        ts.push(t1);
        chains.insert(
            ek,
            crate::lens::Chain::new(curve.carrier(), (vs, ve), ts, ends),
        );
    }
    Ok((chains, floors))
}

/// The faces edge `ek`'s two halves bound, `he_plus`'s first
/// ([`ChordPass::holders`]).
pub(crate) fn edge_holders(body: &Body<f64>, ek: EdgeKey) -> Result<[FaceKey; 2], TessellateError> {
    let edge = body
        .get_edge(ek)
        .ok_or(TessellateError::MissingEntity { what: "edge" })?;
    let face = |he| {
        body.face_of_half_edge(he)
            .ok_or(TessellateError::MissingEntity {
                what: "the faces holding an edge",
            })
    };
    Ok([face(edge.he_plus)?, face(edge.he_minus)?])
}

/// Chord count for a B-spline carrier from the hull-bounded sagitta
/// (module note at the call site): componentwise `sup|C″|` bounds give
/// `|C″| ≤ √(Σ sup²)`, and the per-step bound `h²·M/8 ≤ δ` sizes
/// `h`. Integral carriers take the direct control-hull arm; RATIONAL
/// carriers (M8-5) take [`rational_carrier_m_bound`] — the surface
/// bound's second-order quotient statement one dimension down. (The former
/// blanket rational refusal claimed "arc-bearing profiles refuse at
/// the rational-wall gate" — false since M8-2's rational span meter:
/// arc-walled bodies BUILD now, and their seam edges read back
/// rational, which is exactly why this arm exists.)
fn nurbs_chord_count(
    n: &geom::NurbsCurve3<f64>,
    span: f64,
    target: f64,
    ek: EdgeKey,
) -> Result<usize, TessellateError> {
    // Every weight is strictly positive and finite: the door's own
    // condition, and the convex-combination licence each hull fact below
    // reads. Which arm bounds `C″` is the second-derivative door's.
    let kv = n.knots_f64_interim();
    let p = kv.degree();
    if p < 2 {
        // A single-segment degree-1 carrier is an exact chord — for a
        // RATIONAL one too: the image is still the segment between its
        // two control points (a Möbius reparameterization moves the
        // parameter, not the locus, and the single chord's deviation
        // is a locus fact). One with interior knots is a C⁰ polyline
        // whose kinks a uniform parameter schedule would miss —
        // refused, not guessed at.
        return if kv.interior_knots().next().is_none() {
            Ok(1)
        } else {
            Err(TessellateError::UnsupportedCurve {
                edge: ek,
                note: "degree-1 B-spline carrier with interior knots (a C⁰ polyline) — \
                       the uniform chord schedule cannot pin its kinks; split the edge",
            })
        };
    }
    // C¹ needed for the secant bound: interior multiplicities ≤ p − 1
    // (p ≥ 2 here — degree 1 returned above).
    if kv.interior_knots().any(|(_, m)| m > p - 1) {
        return Err(TessellateError::UnsupportedCurve {
            edge: ek,
            note: "B-spline carrier with a C⁰ kink (interior multiplicity = degree) — \
                   the hull sagitta bound needs C¹; split the edge at the kink",
        });
    }
    // The non-rational hull is `geom`'s, so the export lane's node-count
    // schedule and this chord schedule read one spelling of the iterated
    // difference-coefficient bound; the door names which structure
    // denied a bound, and a rational carrier goes to the second-order
    // quotient statement below.
    let refuse = |note| TessellateError::UnsupportedCurve { edge: ek, note };
    let m_bound = match geom::nonrational_second_derivative_sup(n) {
        Ok(bound) => bound,
        Err(geom::SecondDerivativeUnbounded::Rational) => rational_carrier_m_bound(n, ek)?,
        Err(geom::SecondDerivativeUnbounded::DegreeBelowTwo) => {
            return Err(refuse(
                "B-spline carrier of degree below 2 — the hull sagitta bound \
                 needs a second derivative to hull",
            ));
        }
        Err(geom::SecondDerivativeUnbounded::DerivativeKnotVector) => {
            return Err(refuse(
                "B-spline carrier whose derivative knot vector fails to \
                 materialise — outside the certified chord inventory",
            ));
        }
        Err(geom::SecondDerivativeUnbounded::PoisonedHull) => {
            return Err(refuse(
                "B-spline carrier second-derivative hull is \
                 unbounded/refused — outside the certified chord inventory",
            ));
        }
    };
    if m_bound == 0.0 {
        return Ok(1);
    }
    ceil_count(span, curvature_step(target, m_bound))
}

/// Certified `sup‖C″‖` for a RATIONAL B-spline carrier (M8-5): the
/// second-order quotient statement
/// ([`geom::NurbsCurve3::accel_upper_bound`]; the derivation is
/// `geom_core::spline::derivative`'s "The second order"), read in
/// certification arithmetic off the described carrier, every value a
/// point, so the bound's upper end is certified. `C″ = M/W³` on each
/// dyadic piece of each span (halved from `M` and `W³` formed once over
/// the span), and the bound is the largest
/// `‖m_k‖/b_k` over them. A poisoned piece refuses typed.
///
/// # Errors
///
/// [`TessellateError::UnsupportedCurve`] — a bound that does not certify:
/// a degree whose products pass the greatest `f64`, or
/// a weight spread wide enough at a high enough degree lets the weight
/// power's coefficient enclosures reach zero
/// (`geom_core::spline::derivative`'s module docs, "Binomials, and what
/// refuses").
fn rational_carrier_m_bound(
    n: &geom::NurbsCurve3<f64>,
    ek: EdgeKey,
) -> Result<f64, TessellateError> {
    let bound =
        geom_core::scalar_map::Included::included::<geom_core::Interval>(n).accel_upper_bound();
    bound
        .ends()
        .map(geom_core::Ends::hi)
        .filter(|hi| hi.is_finite())
        .ok_or(TessellateError::UnsupportedCurve {
            edge: ek,
            note: "rational B-spline carrier whose second-derivative bound does not certify: \
                   its degree takes the bound's terms past the range of the numbers, or at \
                   high degree a wide weight spread lets the weight power reach zero within \
                   its rounding — outside the certified chord inventory",
        })
}

/// **The one chord rule.** Each chord's image, on each side of the edge
/// whose face's lattice the rule reads ([`FaceLattice::of`]), spans at
/// most one of that lattice's steps `(h_u, h_v)` on each chart axis, on an
/// angle's axis no wider than the angular cap (`FaceLattice`'s widths). A
/// piece `[a, b]` of the span chorded uniformly at `k` chords has
/// `k ≥ ⌈s_u·(b−a)/h_u⌉` and `⌈s_v·(b−a)/h_v⌉`, with `(s_u, s_v)` the
/// per-axis speed bound of the image that side's lane reads over that
/// piece alone ([`FaceLattice::speeds`], [`Side::over`]), and at least the
/// carrier's own share of `n`, `⌈(b−a)·n/Δt⌉`. A chord's chart step is at
/// most its speed bound times its parameter step, so no boundary chord
/// spans more than one of those lattice steps on either axis. The pieces
/// are [`Schedule::searched`]'s.
/// **The chords an edge's carrier asks of its own span at `delta`**: its
/// sagitta's or curvature bound's count, before any face's lattice is
/// read (`tighten` raises it).
///
/// # Errors
///
/// The step's refusal, or [`TessellateError::UnsupportedCurve`] for a
/// periodic carrier read whole.
fn carrier_count(
    curve: &geom_brep::EdgeCurve<f64>,
    delta: f64,
    ek: EdgeKey,
) -> Result<usize, TessellateError> {
    let (t0, t1) = curve.params();
    let span = t1 - t0;
    Ok(match *curve.carrier() {
        Curve3::Line(_) => 1,
        Curve3::Circle(..) => {
            turn_count(span, sagitta_step(delta, circle_radius(curve.carrier())))?
        }
        // Ellipse arcs (curved-cut boundaries, M5 PR 5): the
        // certified-conservative curvature-bound step.
        Curve3::Ellipse(ref e) => turn_count(span, ellipse_step(delta, e))?,
        // Spiric arcs (the hollowed partial revolve's torus rim):
        // the curvature-bound step from the closed-form `sup|C″|`
        // (`spiric_step`).
        Curve3::Spiric { ring, offset, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            turn_count(span, spiric_step(delta, major_radius, minor_radius, offset))?
        }
        // B-spline carriers (rung-3 edges at rest, M5 PR 9):
        // the hull-bounded sagitta generalization (C9/PR 11) —
        // secant deviation on a parameter step h is ≤ h²·sup|C″|/8
        // (Taylor with integral remainder; needs C¹, i.e. interior
        // multiplicities ≤ p − 1), and sup|C″| is a control-
        // coefficient convexity fact via iterated derivative
        // hulls — on the CONTROL NET directly for an integral
        // carrier, through the second-order quotient statement
        // for a RATIONAL one (M8-5; a
        // rational-walled body's seam edges read back rational,
        // so this gate is what makes the face bound reachable).
        Curve3::Nurbs(ref n) => nurbs_chord_count(n, span, delta, ek)?,
        // An edge on a periodic spline is read on its clamped view
        // over the edge's span (`EdgeCurve::carrier`), the arm
        // above; the loop itself is no edge's reading.
        Curve3::Periodic(_) => {
            return Err(TessellateError::UnsupportedCurve {
                edge: ek,
                note: "a periodic B-spline carrier read whole: an edge reads its clamped \
                       view over its own span",
            });
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn tighten(
    body: &Body<f64>,
    routes: &crate::tessellate::Routes,
    curve: &geom_brep::EdgeCurve<f64>,
    ek: EdgeKey,
    delta: f64,
    bounds: &mut FaceBounds,
    lattices: &mut HashMap<topo::FaceKey, Option<FaceLattice>>,
    n: usize,
) -> Result<Schedule, TessellateError> {
    let (sides, joints, cuts) = rule_sides(body, routes, curve, ek, delta, bounds, lattices)?;
    let budget = crate::schedule::MAX_PIECE_ASKS;
    Schedule::searched(curve.params(), n, (joints, &cuts), &sides, budget).map(|(s, _)| s)
}

/// Where the image of side `s` crosses a crease of its face's chart, inside
/// the edge's span: the schedule cuts there, so the chart lane has a boundary
/// point on the crease ([`crate::trimmed::Creases`]). An arc rim's joints are
/// its own ([`spline_image`]).
fn crease_crossings(
    body: &Body<f64>,
    bounds: &FaceBounds,
    s: topo::EdgeSide,
    span: (f64, f64),
) -> Result<Vec<f64>, TessellateError> {
    let surface = bounds.surface(body, s.face)?;
    let (Some(chart), Some(grid)) = (surface.spline_chart(), bounds.grid(s.face)) else {
        return Ok(Vec::new());
    };
    // Creases in both directions are the lane's to refuse.
    let Ok(Some(creases)) = crate::trimmed::Creases::of(grid, chart, s.face) else {
        return Ok(Vec::new());
    };
    let Some(cache) = body.pcurve(s.half_edge) else {
        return Ok(Vec::new());
    };
    let stored = cache.pcurve();
    if matches!(stored, Pcurve::IsoArc { .. }) {
        return Ok(Vec::new());
    }
    let knots = stored
        .net()
        .map(|net| net.knot_values().breakpoints().collect())
        .unwrap_or_default();
    Ok(match bounds.lifted(s.half_edge) {
        Some(image) => creases.crossings(knots, span, |t| image.eval(t)),
        None => creases.crossings(knots, span, |t| stored.eval(t)),
    })
}

/// The sides of edge `ek` whose face's lattice the rule reads, `he_plus`'s
/// first, the least common multiple of their sub-arc counts, and where their
/// images cross their charts' creases ([`crease_crossings`]).
fn rule_sides<'a>(
    body: &'a Body<f64>,
    routes: &crate::tessellate::Routes,
    curve: &geom_brep::EdgeCurve<f64>,
    ek: EdgeKey,
    delta: f64,
    bounds: &mut FaceBounds,
    lattices: &mut HashMap<topo::FaceKey, Option<FaceLattice>>,
) -> Result<(Vec<Side<'a>>, usize, Vec<f64>), TessellateError> {
    let (t0, t1) = curve.params();
    let mut sides = Vec::with_capacity(2);
    let mut joints = 1;
    let mut cuts = Vec::new();
    let edge_sides = sides_of(body, ek)?;
    for s in [edge_sides.plus, edge_sides.minus] {
        // A face whose route refused is reported at its own turn in arena
        // order, and sizes nothing: the run does not mesh it. A plane's lane
        // lays no lattice. Both are the route's decision, read here.
        if routes.lane(s.face)? != Some(crate::tessellate::Lane::Trimmed) {
            continue;
        }
        let lattice = match lattices.entry(s.face) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let surface = bounds.surface(body, s.face)?.clone();
                let band = routes.band();
                e.insert(FaceLattice::of(
                    body, s.face, &surface, delta, bounds, band,
                )?)
            }
        };
        let Some(lattice) = lattice.as_ref() else {
            continue;
        };
        let ask = lattice.speeds(body, s.half_edge, s.face, curve, ek)?;
        cuts.extend(crease_crossings(body, bounds, s, (t0, t1))?);
        joints = lcm(joints, ask.joints);
        sides.push(Side {
            steps: lattice.steps(body, s.half_edge, ek, bounds)?,
            span: (t0, t1),
            speeds: ask.speeds,
            image: ask.image,
            lean: lattice.lean(),
        });
    }
    Ok((sides, joints, cuts))
}

/// What a side asks of a piece ([`Side::asked`]): its chords and its
/// floor, or the refusal of a step or a speed that is not a length.
type SideAsk = Result<(f64, f64), TessellateError>;

/// One side of an edge as the rule reads it: its face's lattice steps,
/// the edge's span and its image's per-axis speed over all of it, and the
/// image where its bound reads a piece of it
/// ([`reads_the_span`]; `None` for an image whose bound is the same over
/// every piece).
struct Side<'a> {
    steps: Steps,
    span: (f64, f64),
    speeds: (f64, f64),
    image: Option<&'a Pcurve<f64>>,
    /// The chart that the face is laid on, which the steps are along and
    /// `speeds` are read on; `image` is on the surface's own.
    lean: Lean,
}

/// The lattice steps `(h_u, h_v)` that a chord's image on a side is held
/// to.
#[derive(Clone)]
enum Steps {
    /// One pair over the face: an analytic chart's.
    Uniform((f64, f64)),
    /// Each row of a spline chart's cells its own
    /// ([`crate::nurbs_cert::NurbsCellGrid::row_steps`]), and the image
    /// that says which rows a piece runs beside. It is on the surface's own
    /// chart. A leaning one is a single row, which every piece runs beside.
    Rows {
        rows: std::rc::Rc<[RowSteps]>,
        image: Box<geom_brep::LiftedImage<f64>>,
    },
}

impl Steps {
    /// The steps over a piece `[a, b]`: on a spline chart the least on each
    /// axis of the rows its image's box meets, so a part of a piece is
    /// held to no less.
    fn over(&self, a: f64, b: f64) -> (f64, f64) {
        match self {
            Self::Uniform(steps) => *steps,
            Self::Rows { rows, image } => {
                let window = image.chart_box(a, b);
                RowSteps::least(rows, (window.v_min, window.v_max))
            }
        }
    }

    /// The chords that the displacement from `p` to `q` takes at the
    /// steps of the chart it crosses, whatever its path: over a spline
    /// chart's rows, the sum of its share of each. No partition of a piece
    /// from `p` to `q` asks fewer.
    fn displacement(&self, p: (f64, f64), q: (f64, f64)) -> f64 {
        let (du, dv) = ((q.0 - p.0).abs(), (q.1 - p.1).abs());
        match self {
            Self::Uniform((hu, hv)) => share(du, *hu).max(share(dv, *hv)),
            Self::Rows { rows, .. } => {
                let (lo, hi) = (p.1.min(q.1), p.1.max(q.1));
                let along = rows
                    .iter()
                    .map(|r| share((hi.min(r.v.1) - lo.max(r.v.0)).max(0.0), r.steps.1))
                    .sum::<f64>();
                let widest = rows.iter().map(|r| r.steps.0).fold(0.0, f64::max);
                share(du, widest).max(along)
            }
        }
    }
}

/// The share of a step that an extent is, zero for none at any step.
#[allow(clippy::float_cmp)]
fn share(extent: f64, h: f64) -> f64 {
    if extent == 0.0 { 0.0 } else { extent / h }
}

impl Side<'_> {
    /// What this side asks of the whole span, at the speeds read over all
    /// of it.
    fn whole(&self) -> SideAsk {
        let (t0, t1) = self.span;
        self.asked(self.speeds, t0, t1)
    }

    /// What this side asks of a piece `[a, b]` of the span, from its
    /// image's speed bound over that piece: `(∞, 0)` where the bound does
    /// not read it.
    fn over(&self, a: f64, b: f64) -> SideAsk {
        let speeds = match self.image {
            Some(image) => match image.speed_bound(a, b) {
                Ok(speeds) => self.lean.speeds(speeds),
                Err(_) => return Ok((f64::INFINITY, 0.0)),
            },
            None => self.speeds,
        };
        self.asked(speeds, a, b)
    }

    /// The chords `[a, b]` asks at per-axis speeds `(s_u, s_v)` at this
    /// side's steps, and a floor no partition of the piece asks below
    /// ([`crate::schedule::PieceAsk::floor`]).
    fn asked(&self, (su, sv): (f64, f64), a: f64, b: f64) -> SideAsk {
        let (hu, hv) = self.steps.over(a, b);
        // An axis the image does not move along asks nothing of it, at
        // any step (a rim's `v` beside a lattice whose `h_v` underflows).
        #[allow(clippy::float_cmp)]
        let along = |extent: f64, h: f64| {
            if extent == 0.0 {
                Ok(0.0)
            } else {
                axis_count(extent, h)
            }
        };
        let ask = along(su * (b - a), hu)?.max(along(sv * (b - a), hv)?);
        // An image whose bound is the same over every piece, at steps that
        // are too, asks at least its own `s·Δ/h` of any partition; any
        // other is floored by its displacement across the piece on the chart
        // that the face is laid on, which no chord sequence covers in fewer
        // steps.
        let across = |p: geom_core::Point2<f64>, q: geom_core::Point2<f64>| {
            let laid = |p: geom_core::Point2<f64>| self.lean.laid((p.x, p.y));
            self.steps.displacement(laid(p), laid(q))
        };
        let floor = match (&self.steps, self.image) {
            (Steps::Uniform(_), None) => share(su * (b - a), hu).max(share(sv * (b - a), hv)),
            (Steps::Uniform(_), Some(image)) => across(image.eval(a), image.eval(b)),
            (Steps::Rows { image, .. }, _) => across(image.eval(a), image.eval(b)),
        };
        Ok((ask, floor))
    }
}

/// The chords one chart axis asks of a piece its image crosses `extent`
/// of (speed times the piece's span), at lattice step `step`:
/// `⌈extent/step⌉`, `∞` for an infinite extent (a bound that does not
/// read the piece's speed), `0` along a ruling (`step` `+∞`).
///
/// # Errors
///
/// [`TessellateError::StepNotPositive`] for a step with its sign bit set
/// or NaN (`crate::sizing::a_length`, `ceil_count`'s first refusal);
/// [`TessellateError::ResolutionOverflow`] for a NaN count (a NaN speed).
fn axis_count(extent: f64, step: f64) -> Result<f64, TessellateError> {
    let step = crate::sizing::a_length(extent, step)?;
    let count = (extent / step).ceil();
    if count.is_nan() {
        return Err(TessellateError::ResolutionOverflow { count });
    }
    Ok(count)
}

/// Whether an image's speed bound reads the span it is asked over
/// ([`Pcurve::speed_bound`]): a projected, spiric or net (general or
/// fitted) image's does; a harmonic, iso, arc-rim or focal-section image's is one bound
/// for its whole period.
fn reads_the_span(image: &Pcurve<f64>) -> bool {
    matches!(
        image,
        Pcurve::Projected(_) | Pcurve::Spiric { .. } | Pcurve::General(_) | Pcurve::Fitted(_)
    )
}

/// **An edge's chord schedule**: the pieces of its span and each piece's
/// count, chorded uniformly in the parameter within a piece.
///
/// The pieces are [`crate::schedule`]'s dyadic partition of the span's
/// sub-arcs, searched as one, the sub-arcs cut at the crease joints
/// `t₀ + Δt·geom_brep::sub_arc_joint(k, m).get()` for the least common multiple
/// `m` of the sides' sub-arc counts, and where a side's image crosses a
/// crease of its chart ([`crease_crossings`]). An edge with no joint is one root,
/// the whole span, which asks the carrier's `n` itself and each side's
/// ask at its speed over the whole span; where no cut asks fewer it is one
/// piece, `t₀ + Δt·i/n`. The schedule is a function of the sides as a
/// set: the same whichever face asks first.
pub(crate) struct Schedule {
    /// Pieces `(a, b, k)`, in order, `k` chords uniform over each.
    pieces: Vec<(f64, f64, usize)>,
}

impl Schedule {
    /// [`Schedule::searched`] at the pass's budget, with no crease crossed.
    #[cfg(test)]
    fn of(
        span: (f64, f64),
        n: usize,
        joints: usize,
        sides: &[Side<'_>],
    ) -> Result<Self, TessellateError> {
        Self::searched(
            span,
            n,
            (joints, &[]),
            sides,
            crate::schedule::MAX_PIECE_ASKS,
        )
        .map(|(s, _)| s)
    }

    /// The schedule over `span` for a carrier that asks `n` chords and
    /// `sides`, cut at the `joints` sub-arc joints and at `cuts`, its search
    /// held to `budget` asks; beside it the asks it made.
    fn searched(
        (t0, t1): (f64, f64),
        n: usize,
        (joints, cuts): (usize, &[f64]),
        sides: &[Side<'_>],
        budget: usize,
    ) -> Result<(Self, usize), TessellateError> {
        use crate::schedule::PieceAsk;
        let span = t1 - t0;
        #[allow(clippy::cast_precision_loss)]
        let own = n as f64;
        // A piece's ask: the carrier's share `share` of `n`, and what every
        // side asks (`of`).
        let asked =
            |share: f64, of: &dyn Fn(&Side<'_>) -> SideAsk| -> Result<PieceAsk, TessellateError> {
                let mut piece = PieceAsk {
                    count: share.ceil().max(1.0),
                    floor: share,
                };
                for side in sides {
                    let (count, floor) = of(side)?;
                    piece.count = piece.count.max(count);
                    piece.floor = piece.floor.max(floor);
                }
                Ok(piece)
            };
        let mut piece = |a: f64, b: f64| asked((b - a) * own / span, &|s| s.over(a, b));
        // The roots: the whole span, whose share is `n` itself (`Δt·n/Δt`
        // may round above it) and whose sides read their speeds over all
        // of it, or each sub-arc between the crease joints, equal shares of
        // the span whose share is `n/m` (`(b − a)·n/Δt` may round above it,
        // and its ceiling a whole chord above `⌈n/m⌉`).
        // A crease crossing is a root's end like a joint; the pieces between
        // the two kinds are no equal shares.
        let roots = if !cuts.is_empty() {
            let mut at: Vec<f64> = (1..joints)
                .map(|k| t0 + span * geom_brep::sub_arc_joint(k, joints).get())
                .chain(cuts.iter().copied())
                .chain([t0, t1])
                .collect();
            at.sort_unstable_by(f64::total_cmp);
            at.dedup();
            at.windows(2)
                .map(|w| Ok((w[0], w[1], piece(w[0], w[1])?)))
                .collect::<Result<Vec<_>, TessellateError>>()?
        } else if joints <= 1 {
            vec![(t0, t1, asked(own, &|s| s.whole())?)]
        } else {
            let at = |k: usize| match k {
                0 => t0,
                k if k == joints => t1,
                k => t0 + span * geom_brep::sub_arc_joint(k, joints).get(),
            };
            (0..joints)
                .map(|k| {
                    let (a, b) = (at(k), at(k + 1));
                    #[allow(clippy::cast_precision_loss)]
                    let share = own / joints as f64;
                    Ok((a, b, asked(share, &|s| s.over(a, b))?))
                })
                .collect::<Result<Vec<_>, TessellateError>>()?
        };
        let found = crate::schedule::partition(&roots, budget, &mut piece)?;
        crate::sizing::capped_count(found.total)?;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pieces = found
            .pieces
            .into_iter()
            .map(|(a, b, k)| (a, b, k as usize))
            .collect();
        Ok((Self { pieces }, found.asks))
    }

    /// The schedule's chord count.
    pub(crate) fn count(&self) -> usize {
        self.pieces.iter().map(|p| p.2).sum()
    }

    /// The interior chord parameters over `[t0, t1]`, in order: the cuts,
    /// and `a + (b − a)·i/k` within a piece `[a, b]` of `k` chords.
    fn interior(&self) -> Vec<f64> {
        let mut ts = Vec::with_capacity(self.count());
        for (j, &(a, b, k)) in self.pieces.iter().enumerate() {
            if j > 0 {
                ts.push(a);
            }
            ts.extend((1..k).map(|i| a + (b - a) * geom_brep::sub_arc_joint(i, k).get()));
        }
        ts
    }
}

/// What one side asks of an edge: its image's per-axis speed, and the
/// sub-arc count whose joints the schedule cuts at (`1` but on an arc rim
/// of several sub-arcs).
struct Ask<'a> {
    speeds: (f64, f64),
    joints: usize,
    /// The stored image, where its bound reads the span it is asked over
    /// ([`reads_the_span`]).
    image: Option<&'a Pcurve<f64>>,
}

/// A face's lattice as the chord rule reads it: the widest a chord's image
/// may step on each chart axis at the face's target, and which image of a
/// boundary half-edge its lane reads, which is the stored row on either arm.
///
/// A step is the one the lane's cell bound needs on that axis: `+∞` along
/// a ruling (a cylinder's or a cone's `v`), where no cell bound reads the
/// extent, whatever rows the lane lays there for its triangles' shape. One
/// that is not a length passes as it is, and [`axis_count`] refuses it on
/// the piece it was asked of.
enum FaceLattice {
    /// The analytic arms': one pair of widths over the face, the row's at
    /// its steps ([`crate::chart_table::AnalyticRow::width`], no wider than
    /// the angular cap on an angle's axis). The image is a rim's, a
    /// meridian's or a ruling's harmonic one, a tilted circle's or a spline
    /// section's projected one, a section conic's focal-section one, or a
    /// spiric's; on a chart with `singular` rows one through such a row has
    /// no speed bound (`SphereTrimShape { ThroughPole }`).
    Uniform { widths: (f64, f64), singular: bool },
    /// The spline arm's: each row of its cells its own steps
    /// ([`crate::nurbs_cert::NurbsCellGrid::row_steps`]), on the chart that
    /// the face is laid on ([`ChartRow::lean`]).
    Rows {
        rows: std::rc::Rc<[RowSteps]>,
        lean: Lean,
    },
}

impl FaceLattice {
    /// The lattice of chart-lane face `fk` beside `curve`, or `None` where
    /// the arm lays none the rule sizes against: the cylinder arm (its boundary is chorded at its target alone,
    /// `work/tesslane/the-trimmed-cylinder-arm-chords-its-boundary-to-no-lattice.md`).
    /// Every lattice is sized at δ:
    ///
    /// - **Chart lane's cone, sphere, spheroid, torus and spindle arms**:
    ///   [`crate::trimmed::arm_steps`].
    /// - **Spline arm** (a described NURBS face or an approximating
    ///   surface's fit): the steps that each row of the face's cells grants
    ///   at the lane's lattice share of the target, from the shared
    ///   [`FaceBounds`] memo, so the Hessian hull is assembled once per face
    ///   for the whole run. A chord beside a mild part of a wall is not held
    ///   to what the wall's worst part asks.
    fn of(
        body: &Body<f64>,
        fk: topo::FaceKey,
        surface: &geom::Surface<f64>,
        delta: f64,
        bounds: &mut FaceBounds,
        band: geom_core::Band,
    ) -> Result<Option<Self>, TessellateError> {
        // The spline row borrows the face's cell table, which this pass is
        // the one to assemble (`face_bound`).
        if let Some(payload) = surface.spline_chart() {
            face_bound(bounds, (surface, payload), fk)?;
        }
        Ok(match ChartRow::of(body, fk, surface, bounds)? {
            ChartRow::Spline { grid, .. } => {
                // What a triangle too small to sag is charged: a δ no greater
                // is met by no lattice, however fine.
                let least = grid.lean().charged(0.0);
                if delta <= least {
                    return Err(TessellateError::CertificateExceeded {
                        face: fk,
                        bound: least,
                        requested: delta,
                    });
                }
                let apex = crate::trimmed::spline_apex(body, fk, surface, bounds, band)?;
                Some(Self::Rows {
                    rows: grid.row_steps(lattice_budget(delta), apex).into(),
                    lean: grid.lean(),
                })
            }
            ChartRow::Analytic(row) if row.chorded_to_lattice() => {
                let (hu, hv) = crate::trimmed::arm_steps(&row, delta);
                Some(Self::Uniform {
                    widths: (row.width(ChartAxis::U, hu), row.width(ChartAxis::V, hv)),
                    singular: !row.singular_points().is_empty(),
                })
            }
            ChartRow::Analytic(_) => None,
        })
    }

    /// The chart that the steps are along.
    fn lean(&self) -> Lean {
        match self {
            Self::Uniform { .. } => Lean::default(),
            Self::Rows { lean, .. } => *lean,
        }
    }

    /// The steps a chord of half-edge `hek` is held to on this face. The
    /// image that says which rows it runs beside is the lift the face's
    /// bounds hold, or the stored row's own lift where they hold none.
    fn steps(
        &self,
        body: &Body<f64>,
        hek: topo::HalfEdgeKey,
        ek: EdgeKey,
        bounds: &FaceBounds,
    ) -> Result<Steps, TessellateError> {
        Ok(match self {
            Self::Uniform { widths, .. } => Steps::Uniform(*widths),
            Self::Rows { rows, .. } => Steps::Rows {
                rows: rows.clone(),
                image: Box::new(match bounds.lifted(hek) {
                    Some(image) => image.clone(),
                    None => spline_row(body, hek, ek)?.pcurve().clone().into(),
                }),
            },
        })
    }

    /// What this face asks of the half-edge `hek`'s edge: the per-axis
    /// speed `(s_u, s_v)` of the image of `hek` its lane reads, and an arc
    /// rim's sub-arc count.
    fn speeds<'a>(
        &self,
        body: &'a Body<f64>,
        hek: topo::HalfEdgeKey,
        fk: topo::FaceKey,
        curve: &geom_brep::EdgeCurve<f64>,
        ek: EdgeKey,
    ) -> Result<Ask<'a>, TessellateError> {
        let (t0, t1) = curve.params();
        let refuse = |note| TessellateError::UnsupportedCurve { edge: ek, note };
        let (cache, joints) = match self {
            Self::Uniform { .. } => {
                let cache = body.pcurve(hek).ok_or_else(|| {
                    refuse(
                        "trimmed analytic face half-edge carries no stored pcurve cache — \
                         without one the chord schedule has no UV step bound",
                    )
                })?;
                chart_image(cache.pcurve(), ek)?;
                (cache, 1)
            }
            Self::Rows { .. } => {
                let cache = spline_row(body, hek, ek)?;
                let joints = spline_image(cache.pcurve(), (t0, t1), ek)?;
                (cache, joints)
            }
        };
        let unbounded = |e| match (e, self) {
            (NoSpeedBound::ThroughSingularSet, Self::Uniform { singular: true, .. }) => {
                TessellateError::SphereTrimShape {
                    face: fk,
                    edge: ek,
                    cause: crate::types::SphereTrimCause::ThroughPole,
                }
            }
            (e, _) => refuse(no_speed_note(e)),
        };
        let image = cache.pcurve();
        let speeds = self
            .lean()
            .speeds(image.speed_bound(t0, t1).map_err(unbounded)?);
        let image = reads_the_span(image).then_some(image);
        Ok(Ask {
            speeds,
            joints,
            image,
        })
    }
}

/// The stored row of a spline face's half-edge.
fn spline_row(
    body: &Body<f64>,
    hek: topo::HalfEdgeKey,
    ek: EdgeKey,
) -> Result<&geom_brep::PcurveCache<f64>, TessellateError> {
    body.pcurve(hek).ok_or(TessellateError::UnsupportedCurve {
        edge: ek,
        note: "NURBS-face half-edge carries no stored pcurve cache — caches mint at \
               loft/sweep assembly and STEP adoption; without one the chord \
               schedule has no certified UV step bound",
    })
}

/// What an analytic arm's row must be beyond a bounded speed: a closed
/// form an analytic chart mints — a rim's, a meridian's or a ruling's
/// harmonic image, a section conic's focal-section one, a spiric's, or
/// the projected image of a conic or of a spline (a fitted section's).
/// A projected image of a line carrier refuses here.
fn chart_image(image: &Pcurve<f64>, ek: EdgeKey) -> Result<(), TessellateError> {
    use geom_brep::FramedCarrier;
    let refuse = |note| TessellateError::UnsupportedCurve { edge: ek, note };
    match image {
        Pcurve::Harmonic { .. } | Pcurve::FocalSection(_) | Pcurve::Spiric { .. } => Ok(()),
        Pcurve::Projected(p) => match p.carrier() {
            FramedCarrier::Conic { .. } | FramedCarrier::Net(_) => Ok(()),
            FramedCarrier::Line { .. } => Err(refuse(
                "trimmed analytic face bounded by the projected image of a line carrier — the \
                 chart lane reads the UV speed of a conic's or a spline's image only",
            )),
        },
        Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } | Pcurve::General(_) | Pcurve::Fitted(_) => {
            Err(refuse(
                "trimmed analytic face half-edge carries an iso, arc-rim, general or fitted \
                 image — those are a spline chart's forms, and no analytic mint produces one",
            ))
        }
    }
}

/// What a spline chart's row must be beyond a bounded speed: a form a
/// spline chart mints, and an arc rim whose sub-arc joints the schedule
/// can land on. Answers the sub-arc count whose joints the schedule cuts
/// at: an arc rim's, `1` for every other row.
///
/// THE CREASE CHORD POINT. Two sub-arcs of an arc rim meet at a knot of
/// multiplicity two, a C⁰ crease of the chart in `u`, and the chart lane
/// needs a boundary point exactly there to cut its triangles at it. The
/// schedule cuts the span at `t0 + span·sub_arc_joint(k, spans)`, the
/// joint's own parameter ([`Schedule`]). That needs the rim's turn to be
/// this edge's interval, bit for bit.
fn spline_image(
    image: &Pcurve<f64>,
    (t0, t1): (f64, f64),
    ek: EdgeKey,
) -> Result<usize, TessellateError> {
    let refuse = |note| TessellateError::UnsupportedCurve { edge: ek, note };
    match image {
        Pcurve::IsoArc {
            t0: arc_t0,
            angle,
            breaks,
            ..
        } => {
            let spans = geom_brep::iso_arc_spans(breaks);
            if spans > 1 {
                if *arc_t0 != t0 || *angle != t1 - t0 {
                    return Err(refuse(
                        "an arc-rim pcurve whose turn is not its edge's parameter interval, so \
                         no chord point lands on its sub-arc joints (the C⁰ creases of its \
                         NURBS face)",
                    ));
                }
                return Ok(spans);
            }
            Ok(1)
        }
        // A spiric's chart images live on its own cutting plane and the
        // two tori that hold it, a focal section's on a cone or a torus, a
        // projected image on an analytic chart: no spline chart mints one,
        // so such a row is a corrupt cache rather than a frontier.
        Pcurve::Spiric { .. } => Err(refuse(
            "NURBS-face half-edge carries a SPIRIC pcurve — a spiric's chart images live on \
             its own cutting plane and the two tori that hold it, so no spline chart mints one",
        )),
        Pcurve::FocalSection(_) => Err(refuse(
            "NURBS-face half-edge carries a FOCAL-SECTION pcurve — that image lives on a cone \
             or torus chart, so no spline chart mints one",
        )),
        Pcurve::Projected(_) => Err(refuse(
            "NURBS-face half-edge carries a PROJECTED pcurve — that image lives on an \
             analytic chart, so no spline chart mints one",
        )),
        Pcurve::Harmonic { .. }
        | Pcurve::IsoLine { .. }
        | Pcurve::General(_)
        | Pcurve::Fitted(_) => Ok(1),
    }
}

/// The chord pass's note for an image with no certified speed bound.
fn no_speed_note(e: NoSpeedBound) -> &'static str {
    match e {
        NoSpeedBound::RationalGeneral => {
            "NURBS-face half-edge carries a RATIONAL general curve-in-UV pcurve — the \
             certified UV speed here is the polynomial net's difference hull, and a varying \
             weight vector's derivative is not that net; no mint produces a rational chart \
             image of this class"
        }
        NoSpeedBound::OutsideDomain => {
            "a spline chart image or carrier read outside its own knot domain — the \
             control-net hull bounds its speed on its domain and says nothing about the end \
             span's polynomial extended past it"
        }
        NoSpeedBound::NotASpan => {
            "a chart image read over a span that is reversed or not finite — the chord pass \
             reads every edge forward, so this is a kernel defect"
        }
        NoSpeedBound::NonFinite => {
            "a closed-form chart image whose coefficients give no finite speed bound — no \
             certified UV step bound sizes its chords"
        }
        NoSpeedBound::NetUnbounded => {
            "a chart image whose derivative bound is unbounded/refused — outside the \
             certified chord inventory"
        }
        NoSpeedBound::NoSubArc => {
            "an arc-rim pcurve with no sub-arc structure — a malformed cache, not a \
             chord-schedule question"
        }
        NoSpeedBound::OffRegime => {
            "a closed-form chart image outside the regime its speed bound holds in — no \
             certified UV step bound sizes its chords"
        }
        NoSpeedBound::ThroughSingularSet => {
            "a projected chart image through its chart's singular set — the chart's inverse \
             has no speed bound there"
        }
    }
}

/// The least common multiple of two sub-arc counts.
fn lcm(a: usize, b: usize) -> usize {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

/// The radius of a circle carrier (caller guarantees the variant).
pub(crate) fn circle_radius(carrier: &Curve3<f64>) -> f64 {
    match *carrier {
        Curve3::Circle(circle) => circle.radius(),
        _ => f64::NAN,
    }
}

/// **The short-loop floor**: the counts a loop's edges are raised to
/// where its traversals' chords sum to fewer than three, `⌈3/k⌉` for a
/// loop of `k` traversals, so every loop draws a polygon of at least
/// three points. Answered per edge, the largest any of its loops asks,
/// in edge-arena order.
fn short_loop_floors(body: &Body<f64>, counts: &HashMap<EdgeKey, usize>) -> Vec<(EdgeKey, usize)> {
    let mut floors: HashMap<EdgeKey, usize> = HashMap::new();
    for (fk, _) in body.faces() {
        let Some(face) = body.face(fk) else { continue };
        for (lk, _, _) in face.loops() {
            // A loop that does not walk is its face's lane's to report,
            // in its own turn.
            let Ok(walk) = crate::boundary::loop_edges(body, lk, fk) else {
                continue;
            };
            let drawn: usize = walk.iter().map(|(ek, _)| counts[ek]).sum();
            if drawn >= 3 {
                continue;
            }
            let floor = 3usize.div_ceil(walk.len());
            for &(ek, _) in &walk {
                if counts[&ek] < floor {
                    let f = floors.entry(ek).or_insert(floor);
                    *f = (*f).max(floor);
                }
            }
        }
    }
    body.edges()
        .filter_map(|(ek, _)| floors.get(&ek).map(|&f| (ek, f)))
        .collect()
}

/// **The coincident-end floor**: the edges raised to two chords because
/// another edge between the same two vertices is one chord too and both
/// would chord to one segment. Every such edge, in edge-arena order.
///
/// # Errors
///
/// An edge with no ends or no certified curve, named as the tessellator
/// names it.
fn coincident_end_floors(
    body: &Body<f64>,
    counts: &HashMap<EdgeKey, usize>,
) -> Result<Vec<EdgeKey>, TessellateError> {
    let ends =
        |ek: EdgeKey| -> Result<Option<(topo::VertexKey, topo::VertexKey)>, TessellateError> {
            let (a, b) = edge_ends(body, ek)?;
            Ok((a != b && counts[&ek] == 1).then(|| if a < b { (a, b) } else { (b, a) }))
        };
    let mut one_chord: HashMap<(topo::VertexKey, topo::VertexKey), usize> = HashMap::new();
    for (ek, _) in body.edges() {
        if let Some(pair) = ends(ek)? {
            *one_chord.entry(pair).or_default() += 1;
        }
    }
    let mut raised = Vec::new();
    for (ek, _) in body.edges() {
        if let Some(pair) = ends(ek)?
            && one_chord[&pair] >= 2
        {
            raised.push(ek);
        }
    }
    Ok(raised)
}

/// The two end vertices of `ek` ([`Body::edge_vertices`]), the edge's
/// miss named as the tessellator names it.
pub(crate) fn edge_ends(
    body: &Body<f64>,
    ek: EdgeKey,
) -> Result<(topo::VertexKey, topo::VertexKey), TessellateError> {
    body.edge_vertices(ek)
        .ok_or(TessellateError::MissingEntity { what: "edge" })
}

/// An edge's two sides, the edge's miss named as the tessellator names
/// it.
fn sides_of(body: &Body<f64>, ek: EdgeKey) -> Result<topo::EdgeSides, TessellateError> {
    topo::readback::edge_sides(body, ek)
        .map_err(|_| TessellateError::MissingEntity { what: "edge" })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod tests {
    use super::*;

    /// [`compute_chords`] as a unit row of one pass calls it: every chart
    /// face's domain read at the routes' band, and nothing declined.
    pub(crate) fn witness_chords(
        body: &Body<f64>,
        delta: f64,
        routes: &crate::tessellate::Routes,
        vids: &HashMap<topo::VertexKey, u32>,
        positions: &mut Vec<geom_core::Point3<f64>>,
        bounds: &mut FaceBounds,
    ) -> Result<(ChordPass, crate::division::Division), TessellateError> {
        witness_chords_raised(
            body,
            delta,
            &std::collections::HashSet::new(),
            routes,
            vids,
            positions,
            bounds,
        )
    }

    /// [`witness_chords`] with the faces in `raised` read again finer
    /// (`crate::tessellate`'s re-read).
    pub(crate) fn witness_chords_raised(
        body: &Body<f64>,
        delta: f64,
        raised: &std::collections::HashSet<FaceKey>,
        routes: &crate::tessellate::Routes,
        vids: &HashMap<topo::VertexKey, u32>,
        positions: &mut Vec<geom_core::Point3<f64>>,
        bounds: &mut FaceBounds,
    ) -> Result<(ChordPass, crate::division::Division), TessellateError> {
        let domains: Vec<(FaceKey, topo::pcurves::FaceLift<f64>)> = body
            .faces()
            .filter(|&(fk, _)| routes.lane(fk) == Ok(Some(crate::tessellate::Lane::Trimmed)))
            .filter_map(|(fk, _)| {
                Some((
                    fk,
                    crate::trimmed::face_domain(body, fk, routes.band()).ok()?,
                ))
            })
            .collect();
        let lifts = domains.iter().map(|(fk, lift)| (*fk, lift)).collect();
        let scheduled = super::chains(body, delta, raised, routes, vids, positions, bounds)?;
        super::compute_chords(
            body,
            delta,
            raised,
            routes,
            &lifts,
            vids,
            positions,
            &scheduled,
            &crate::division::Declined::new(),
        )
    }
    use crate::nurbs_cert::tests::Domination;
    use crate::sizing::{
        cone_face_rho_max, cone_grid_step, sphere_face_widest_cos, sphere_grid_steps,
        spheroid_face_latitudes, spheroid_grid_steps, torus_grid_steps, turn_step,
    };
    use geom::NurbsCurve3;
    use geom_core::Point3;
    use geom_core::spline::KnotVector;
    use topo::EdgeKey;

    /// **Each refusal note names its class.** The chord pass hands these to
    /// a caller as `UnsupportedCurve`, and the doors downstream read them.
    #[test]
    fn each_speed_refusal_names_its_class() {
        for (e, keys) in [
            (NoSpeedBound::RationalGeneral, &["RATIONAL"][..]),
            (
                NoSpeedBound::OutsideDomain,
                &["outside its own knot domain"][..],
            ),
            (NoSpeedBound::NoSubArc, &["sub-arc structure"][..]),
            (NoSpeedBound::NotASpan, &["reversed or not finite"][..]),
            (NoSpeedBound::NonFinite, &["no finite speed bound"][..]),
            (NoSpeedBound::OffRegime, &["outside the regime"][..]),
            (NoSpeedBound::NetUnbounded, &["unbounded/refused"][..]),
            (NoSpeedBound::ThroughSingularSet, &["singular set"][..]),
        ] {
            let note = no_speed_note(e);
            for key in keys {
                assert!(note.contains(key), "{e:?}: {note}");
            }
        }
    }

    /// A side of the edge `[0, 1]` whose image moves at `speeds` over
    /// every piece, on a unit lattice.
    fn flat(speeds: (f64, f64)) -> Side<'static> {
        Side {
            steps: Steps::Uniform((1.0, 1.0)),
            span: (0.0, 1.0),
            speeds,
            image: None,
            lean: Lean::default(),
        }
    }

    /// **Each sub-arc between the crease joints is chorded at its own
    /// count, and every joint is a chord point.** A side moving at 5 on
    /// one axis and one at 7 on the other, an edge of two sub-arcs: each
    /// half asks the larger, `⌈7/2⌉ = 4`, so 8 in all, in either side
    /// order; of six sub-arcs over a carrier asking 9, each sixth asks
    /// `⌈9/6⌉ = 2`, so 12. A carrier asking 20 over two sub-arcs asks 10 of
    /// each, above a side's 3. Sides moving at one speed over every piece
    /// leave each sub-arc uncut.
    #[test]
    fn each_sub_arc_between_the_crease_joints_is_chorded_at_its_own_count() {
        let count = |n, joints, sides: &[Side<'_>]| {
            let schedule = Schedule::of((0.0, 1.0), n, joints, sides).unwrap();
            assert_eq!(
                schedule.pieces.len(),
                joints,
                "flat sides: the sub-arcs uncut"
            );
            schedule.count()
        };
        let (five, seven) = (flat((5.0, 0.0)), flat((0.0, 7.0)));
        assert_eq!(count(3, 2, &[five, seven]), 8);
        let (five, seven) = (flat((5.0, 0.0)), flat((0.0, 7.0)));
        assert_eq!(count(3, 2, &[seven, five]), 8, "in either side order");
        let (five, seven) = (flat((5.0, 0.0)), flat((0.0, 7.0)));
        assert_eq!(count(9, 6, &[five, seven]), 12, "six sub-arcs");
        assert_eq!(count(4, 1, &[]), 4, "no side asks: the carrier's own count");
        assert_eq!(
            count(20, 2, &[flat((5.0, 0.0))]),
            20,
            "the carrier's share holds each sub-arc where it asks more than any side"
        );
        let joint = Schedule::of((0.0, 1.0), 3, 2, &[flat((5.0, 0.0))]).unwrap();
        assert!(
            joint
                .interior()
                .contains(&geom_brep::sub_arc_joint(1, 2).get()),
            "a chord point on the joint"
        );
    }

    /// **A side's step that is not a length refuses typed, and a NaN
    /// speed does too.** A side whose step on either axis is NaN, `−0.0`
    /// or negative refuses `StepNotPositive` where the schedule reads it
    /// (the root's ask), and a side whose speed is NaN refuses
    /// `ResolutionOverflow`; none sizes the edge at the carrier's count.
    /// `+∞`, a ruling's step, asks nothing on its axis.
    ///
    /// *Breaks if* the side's count is taken through `f64::max`, which
    /// drops a NaN, so the edge meshes at whatever the other axis asks.
    #[test]
    fn a_side_whose_step_is_not_a_length_refuses() {
        let stepped = |steps: (f64, f64), speeds: (f64, f64)| Side {
            steps: Steps::Uniform(steps),
            span: (0.0, 1.0),
            speeds,
            image: None,
            lean: Lean::default(),
        };
        for step in [f64::NAN, -0.0, -1.0, f64::NEG_INFINITY] {
            for steps in [(step, 1.0), (1.0, step)] {
                let side = stepped(steps, (3.0, 3.0));
                assert!(
                    matches!(
                        Schedule::of((0.0, 1.0), 2, 1, &[side]),
                        Err(TessellateError::StepNotPositive { .. })
                    ),
                    "steps {steps:?}"
                );
            }
        }
        for speeds in [(f64::NAN, 3.0), (3.0, f64::NAN)] {
            assert!(
                matches!(
                    Schedule::of((0.0, 1.0), 2, 1, &[stepped((1.0, 1.0), speeds)]),
                    Err(TessellateError::ResolutionOverflow { .. })
                ),
                "speeds {speeds:?}"
            );
        }
        let ruled = Schedule::of(
            (0.0, 1.0),
            2,
            1,
            &[stepped((1.0, f64::INFINITY), (3.0, 1e9))],
        );
        assert_eq!(ruled.unwrap().count(), 3, "a ruling's axis asks nothing");
    }

    /// **An analytic arm admits a spline's projected row.** The one-span
    /// rational quarter of a unit sphere's equator, imaged by the chart's
    /// own door: `chart_image` takes it.
    ///
    /// *Breaks if* a projected image of a spline carrier is refused.
    #[test]
    fn an_analytic_arm_admits_a_spline_carriers_projected_row() {
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let quarter = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
        .unwrap();
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let image =
            geom_brep::chart_pcurve(&Curve3::Nurbs(std::sync::Arc::new(quarter)), &sphere, band)
                .expect("a spline arc of the equator has a projected image");
        assert!(matches!(image, Pcurve::Projected(_)), "{image:?}");
        chart_image(&image, EdgeKey::default()).expect("a spline carrier's projected row");
    }

    /// **An analytic arm refuses a line's projected row, and an iso
    /// line.** A line a hair off a ruling of a cylinder has a projected
    /// image, which `chart_image` refuses by its class; an `IsoLine`, a
    /// spline chart's form, refuses as no analytic mint's.
    ///
    /// The line's tilt is the run's own. Over `|t| ≤ 0.2` a tilt `τ`
    /// moves it `0.2·τ` along the wall and lifts it `(0.2·τ)²/2` off the
    /// radius: a lift of a tenth of ε is on the chart at every ε, and its
    /// move along the wall, `√(0.2·ε)`, is hundreds of ε or more, so no
    /// ruling. No fixed tilt is both at ε `10⁻¹²` and at `10⁻⁶`.
    ///
    /// *Breaks if* a line's projected row or an iso line is admitted.
    #[test]
    fn an_analytic_arm_refuses_a_lines_projected_row_and_an_iso_line() {
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let eps = geom_core::Tol::witness().get().eps;
        let tilt = (0.2 * eps).sqrt() / 0.2;
        let skew = Curve3::line(
            Point3::new(1.0, 0.0, 0.0),
            geom_core::UnitVec3::along(geom_core::Vec3::new(0.0, tilt, 1.0)),
        );
        let image = geom_brep::chart_pcurve_over(&skew, -0.2, 0.2, &cylinder, band)
            .expect("a line off a ruling has a projected image");
        assert!(
            matches!(&image, Pcurve::Projected(p)
                if matches!(p.carrier(), geom_brep::FramedCarrier::Line { .. })),
            "{image:?}"
        );
        match chart_image(&image, EdgeKey::default()) {
            Err(TessellateError::UnsupportedCurve { note, .. }) => {
                assert!(
                    note.contains("the projected image of a line carrier"),
                    "{note}"
                );
            }
            other => panic!("a line carrier's projected row was admitted: {other:?}"),
        }
        let line = Pcurve::IsoLine {
            line: geom_brep::ChartLine::row(0.0),
            at0: 0.0,
            rate: 1.0,
        };
        assert!(
            matches!(chart_image(&line, EdgeKey::default()),
                     Err(TessellateError::UnsupportedCurve { note, .. })
                         if note.contains("no analytic mint produces one")),
            "an iso line is no analytic mint"
        );
    }

    /// The chord pass over `body`, its vertex ids minted first.
    fn chords_of(body: &Body<f64>, delta: f64) -> ChordPass {
        witness_pass(body, delta).0
    }

    /// **The chord pass a witness run makes over `body` at `delta`**: the
    /// pass, the shared positions (the vertices' points in arena order,
    /// then the chord points it mints) and the face bounds it assembled,
    /// on the witness route table. The setup a unit row of one face's
    /// polygon reads.
    pub(crate) fn witness_pass(
        body: &Body<f64>,
        delta: f64,
    ) -> (ChordPass, Vec<geom_core::Point3<f64>>, FaceBounds) {
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(body);
        let (pass, _) =
            witness_chords(body, delta, &routes, &vids, &mut positions, &mut bounds).unwrap();
        (pass, positions, bounds)
    }

    /// For every side of every edge of `body` whose lattice the rule reads:
    /// an analytic arm's steps against the lane's own step function at the
    /// face's target, computed here from the surface rather than read off the
    /// lattice; every chord's image within one step on each axis
    /// ([`keeps_the_rule`]); and on a line or a circle, whose own
    /// count is the sagitta's, the count at most its sub-arcs' uncut, each
    /// at its own count.
    /// Answers how many sides each arm answered (the analytic arms', the
    /// spline arm's) and how many edges the rule raised above their
    /// carrier's own count.
    #[allow(clippy::float_cmp)]
    fn arms_on(body: &Body<f64>, delta: f64) -> [usize; 3] {
        let pass = chords_of(body, delta);
        let routes = crate::tessellate::Routes::witness(body);
        let mut bounds = FaceBounds::new();
        let mut seen = [0; 3];
        for (ek, edge) in body.edges() {
            let curve = body
                .get_curve_geom(edge.curve)
                .unwrap()
                .certified()
                .unwrap();
            let (t0, t1) = curve.params();
            let span = t1 - t0;
            let n = pass.ids[&ek].len() - 1;
            let mut joints = 1;
            let sides = sides_of(body, ek).unwrap();
            for s in [sides.plus, sides.minus] {
                let surface = crate::tessellate::face_surface(body, s.face).unwrap();
                let lane = routes.lane(s.face).unwrap().expect("a refused face");
                if lane != crate::tessellate::Lane::Trimmed {
                    continue;
                }
                let Some(lattice) =
                    FaceLattice::of(body, s.face, surface, delta, &mut bounds, routes.band())
                        .unwrap()
                else {
                    continue;
                };
                // The widths: each step no wider than the angular cap on an
                // angle's axis (both of a sphere's, a torus's and a
                // spindle's; a cone's `u`).
                let capped = |(a, b): (f64, f64)| (turn_step(a), turn_step(b));
                let want = match (&lattice, surface) {
                    (FaceLattice::Uniform { .. }, geom::Surface::Sphere { radius, .. }) => {
                        let widest = sphere_face_widest_cos(body, s.face, surface).unwrap();
                        capped(sphere_grid_steps(delta, radius.get(), widest))
                    }
                    (FaceLattice::Uniform { .. }, geom::Surface::Spheroid { frame, radii }) => {
                        let latitudes =
                            spheroid_face_latitudes(body, s.face, *frame, *radii).unwrap();
                        capped(spheroid_grid_steps(delta, *radii, latitudes))
                    }
                    (
                        FaceLattice::Uniform { .. },
                        geom::Surface::Torus { .. } | geom::Surface::Spindle { .. },
                    ) => {
                        let (major_radius, minor_radius) = surface.revolved_radii();
                        capped(torus_grid_steps(delta, major_radius, minor_radius))
                    }
                    (FaceLattice::Uniform { .. }, geom::Surface::Cone(cone)) => {
                        let slope = cone.slope();
                        (
                            turn_step(cone_grid_step(
                                delta,
                                slope,
                                cone_face_rho_max(body, s.face, cone).unwrap(),
                            )),
                            f64::INFINITY,
                        )
                    }
                    (FaceLattice::Uniform { .. }, _) => {
                        panic!("{ek:?}: an analytic chart the row has no step for")
                    }
                    (FaceLattice::Rows { .. }, _) => (f64::NAN, f64::NAN),
                };
                match lattice {
                    FaceLattice::Uniform { widths, .. } => {
                        seen[0] += 1;
                        assert!(widths == want, "{ek:?}: widths {widths:?}");
                    }
                    FaceLattice::Rows { .. } => seen[1] += 1,
                }
                let ask = lattice
                    .speeds(body, s.half_edge, s.face, curve, ek)
                    .unwrap();
                joints = lcm(joints, ask.joints);
                let image = body.pcurve(s.half_edge).unwrap().pcurve();
                keeps_the_rule(&lattice, image, &pass.params[&ek]);
            }
            let own = matches!(*curve.carrier(), Curve3::Line(_) | Curve3::Circle(_)).then(|| {
                carrier_count(crate::boundary::edge_curve(body, ek).unwrap(), delta, ek).unwrap()
            });
            // Never finer than its sub-arcs uncut, each at its own count,
            // and every crease joint a chord point.
            if let Some(own) = own {
                let (sides, _, _) = sides_on(body, ek, delta);
                let (uncut, _) =
                    Schedule::searched((t0, t1), own, (joints, &[]), &sides, 0).unwrap();
                assert!(
                    n <= uncut.count(),
                    "{ek:?}: {n} chords against {}",
                    uncut.count()
                );
                if n > own {
                    seen[2] += 1;
                }
            }
            for k in 1..joints {
                let joint = t0 + span * geom_brep::sub_arc_joint(k, joints).get();
                assert!(
                    pass.params[&ek].contains(&joint),
                    "{ek:?}: joint {k} of {joints}"
                );
            }
        }
        seen
    }

    /// **Every chord keeps the rule**: the chart extent on each axis of its
    /// image between two of `params`, sampled densely ([`dense_box`]), is
    /// within one step of `lattice` there. On a spline arm the step there is
    /// the least of the rows that the samples are in.
    fn keeps_the_rule(lattice: &FaceLattice, image: &Pcurve<f64>, params: &[f64]) {
        for w in params.windows(2) {
            let ((u0, u1), (v0, v1)) = dense_box(image, w[0], w[1]);
            let (du, dv) = (u1 - u0, v1 - v0);
            let (hu, hv) = match lattice {
                FaceLattice::Uniform { widths, .. } => *widths,
                FaceLattice::Rows { rows, .. } => rows
                    .iter()
                    .filter(|r| r.v.0 <= v1 && r.v.1 >= v0)
                    .map(|r| r.steps)
                    .fold((f64::INFINITY, f64::INFINITY), |a, b| {
                        (a.0.min(b.0), a.1.min(b.1))
                    }),
            };
            assert!(
                du <= hu * (1.0 + 1e-9) && dv <= hv * (1.0 + 1e-9),
                "a chord over [{}, {}] spans ({du}, {dv}) against ({hu}, {hv})",
                w[0],
                w[1]
            );
        }
    }

    /// The chart box of `image` over `[a, b]`: of its endpoints and 23
    /// points between, evenly in the parameter.
    fn dense_box(image: &Pcurve<f64>, a: f64, b: f64) -> ((f64, f64), (f64, f64)) {
        let points: Vec<_> = (0..=24)
            .map(|i| image.eval(a + (b - a) * f64::from(i) / 24.0))
            .collect();
        let extent = |of: fn(&geom_core::Point2<f64>) -> f64| {
            let (lo, hi) = points
                .iter()
                .map(of)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                });
            (lo, hi)
        };
        (extent(|p| p.x), extent(|p| p.y))
    }

    /// **The rule's premise, on every chord of `body` at `delta`**: each
    /// chord's image on each side that reads its stored row spans, sampled
    /// densely ([`keeps_the_rule`]), at most one lattice step on each axis.
    /// Answers the chords it read.
    fn premise_holds(body: &Body<f64>, delta: f64) -> usize {
        let pass = chords_of(body, delta);
        let routes = crate::tessellate::Routes::witness(body);
        let mut bounds = FaceBounds::new();
        let mut read = 0;
        for (ek, _) in body.edges() {
            let sides = sides_of(body, ek).unwrap();
            for s in [sides.plus, sides.minus] {
                let surface = crate::tessellate::face_surface(body, s.face).unwrap();
                if routes.lane(s.face).unwrap() != Some(crate::tessellate::Lane::Trimmed) {
                    continue;
                }
                let Some(lattice) =
                    FaceLattice::of(body, s.face, surface, delta, &mut bounds, routes.band())
                        .unwrap()
                else {
                    continue;
                };
                let image = body.pcurve(s.half_edge).unwrap().pcurve();
                keeps_the_rule(&lattice, image, &pass.params[&ek]);
                read += pass.params[&ek].len() - 1;
            }
        }
        read
    }

    /// The tilted pair of unit balls poled on `y` (`sweep`'s
    /// `tilted_sphere_pair`): the second leans `s = 0.7 + d` toward `y`,
    /// so their circle passes about `1.4·d` from the first ball's pole.
    /// `None` where the union does not answer at the run's ε
    /// ([`spun_pair`]).
    fn tilted_pair(d: f64) -> Option<Body<f64>> {
        spun_pair(d, 0.0)
    }

    /// [`tilted_pair`] with the second ball spun `spin` about the line
    /// between the centres before it is placed: the same circle, its
    /// carrier's parameter starting elsewhere on it.
    ///
    /// The union is the kernel's at the run's ε, and two poses do not
    /// answer at an ε row, each pinned to refuse there with its own
    /// escalation and said loudly, `None` for the row to pass over: at
    /// ε `10⁻⁶` a circle `d = 10⁻⁶` from the pole puts the second ball's
    /// vertex `1.4·10⁻⁶` from the first's face, inside the band
    /// (`topo::VertexFaceRead::Curved`); at ε `10⁻¹²`, `d = 10⁻⁴` unspun reads an
    /// edge's azimuth period `1.25·10⁻¹²` from a full turn, inside the
    /// band (`geom_brep::ProjectedRead::AzimuthPeriod`,
    /// `work/pcert/projected-period-gate-stands-in-for-a-winding-bound-a-spline-carrier-has-none.md`).
    fn spun_pair(d: f64, spin: f64) -> Option<Body<f64>> {
        use test_utils::kernel_limit::at_row;
        let tol = geom_core::Tol::witness();
        let s = 0.7 + d;
        let lean = geom_core::Vec3::new(1.4 * (1.0 - s * s).sqrt(), 1.4 * s, 0.0);
        let one = |c: geom_core::Vec3<f64>, spin: f64| {
            let ball = sweep::test_support::ball_poled_y(1.0, geom_core::Vec3::zero(), tol);
            let turn = geom_core::Affine3::rotation_about_axis(
                geom_core::Point3::origin(),
                lean / lean.norm(),
                spin,
            );
            let ball =
                topo::transform_rigid(&ball, &geom_core::test_support::rigid(&turn, tol)).unwrap();
            let ball =
                topo::transform_rigid(&ball, &geom_core::RigidMotion::translation(c).unwrap())
                    .unwrap();
            sweep::test_support::finished("the ball", ball, tol)
        };
        let eps = tol.get().eps;
        #[allow(clippy::float_cmp)]
        let refused = if d <= 1e-6 && at_row(eps, &[1e-6]) {
            Some(topo::VertexFaceRead::Curved.erased())
        } else if d == 1e-5 && spin == 0.0 && at_row(eps, &[test_utils::least_eps()]) {
            Some(geom_brep::ProjectedRead::AzimuthPeriod.erased())
        } else {
            None
        };
        let union = topo::boolean::union(&one(geom_core::Vec3::zero(), 0.0), &one(lean, spin), tol);
        match (union, refused) {
            (Ok(out), None) => Some(out.body().expect("a body").body.clone().into_body()),
            (Err(e), Some(predicate)) => {
                assert!(
                    format!("{e:?}").contains(predicate.name()),
                    "d {d:e}, spin {spin}: pinned to escalate at {predicate}, got {e:?}"
                );
                test_utils::vacuity::stood_down(
                    &format!("the tilted pair at d {d:e}, spin {spin}, ε {eps:e}"),
                    &format!(
                        "this pose's chord schedule: the union escalates at {predicate} at this \
                         ε, and the pose is read at the other ε rows"
                    ),
                );
                None
            }
            (Ok(_), Some(predicate)) => {
                panic!(
                    "d {d:e}, spin {spin}: pinned to escalate at {predicate} at ε {eps:e}, and it built"
                )
            }
            (Err(e), None) => panic!("d {d:e}, spin {spin}: the pair unions, got {e:?}"),
        }
    }

    /// The sides of edge `ek` of `body` the rule reads at `delta`, its
    /// sub-arc count, and the chords its carrier asks of itself
    /// ([`carrier_count`]): what `tighten` hands the schedule.
    fn sides_on(body: &Body<f64>, ek: EdgeKey, delta: f64) -> (Vec<Side<'_>>, usize, usize) {
        let routes = crate::tessellate::Routes::witness(body);
        let curve = crate::boundary::edge_curve(body, ek).unwrap();
        let (sides, joints, _) = rule_sides(
            body,
            &routes,
            curve,
            ek,
            delta,
            &mut FaceBounds::new(),
            &mut HashMap::new(),
        )
        .unwrap();
        (sides, joints, carrier_count(curve, delta, ek).unwrap())
    }

    /// The edge of `body` whose schedule asks the most chords at `delta`,
    /// with its schedule (at its carrier's own count) and how many sides
    /// the rule read.
    fn busiest(body: &Body<f64>, delta: f64) -> (EdgeKey, Schedule, usize) {
        body.edges()
            .map(|(ek, _)| {
                let curve = crate::boundary::edge_curve(body, ek).unwrap();
                let (sides, joints, own) = sides_on(body, ek, delta);
                let schedule = Schedule::of(curve.params(), own, joints, &sides).unwrap();
                (ek, schedule, sides.len())
            })
            .max_by_key(|(_, schedule, _)| schedule.count())
            .unwrap()
    }

    /// **An edge's schedule is the same whichever side asks first.** The
    /// tilted pair's near-pole circle at `d = 10⁻⁵`, each of whose two faces
    /// reads the approach (each side asks over 10⁴ chords of the whole
    /// span): its two sides in either order give one schedule, bit for bit,
    /// so the order the search cuts in reads the sides as a set.
    ///
    /// *Breaks if* a side's ask is read against the other's, or the
    /// search keeps state from the side it read first.
    #[test]
    fn the_schedule_is_the_same_whichever_side_asks_first() {
        // At the least ε the pair at d 1e-5 escalates on the azimuth
        // period (pinned in `tilted_pair`); the circle at d 1e-4 reads the
        // approach there instead.
        let d = if test_utils::eps_row(geom_core::Tol::witness().get().eps) == "least" {
            1e-4
        } else {
            1e-5
        };
        let body = tilted_pair(d).expect("the pair builds at this ε row");
        let (ek, _, n_sides) = busiest(&body, 1e-2);
        assert_eq!(n_sides, 2, "both faces of the circle read a lattice");
        let curve = crate::boundary::edge_curve(&body, ek).unwrap();
        let (sides, joints, own) = sides_on(&body, ek, 1e-2);
        for side in &sides {
            let whole = side.whole().unwrap().0;
            assert!(whole > 1e4, "each face reads the approach: {whole}");
        }
        let forward = Schedule::of(curve.params(), own, joints, &sides).unwrap();
        let backward: Vec<Side<'_>> = sides.into_iter().rev().collect();
        let backward = Schedule::of(curve.params(), own, joints, &backward).unwrap();
        assert!(forward.pieces.len() > 1, "the circle is graded");
        assert_eq!(forward.pieces, backward.pieces);
    }

    /// **Every chord of a circle whose approach to the pole is off its
    /// edge's middle spans at most one step, sampled densely.** The tilted
    /// pair at `d = 10⁻⁵`, δ `10⁻²`, its second ball spun three
    /// sixteenths of a turn, so the circle's edges meet the pole's approach
    /// away from their middles and no piece's mirror image across its edge
    /// is as near the approach as it is: every chord's image on both
    /// spheres, sampled at 25 points, is within one lattice step on each
    /// axis ([`premise_holds`]).
    ///
    /// *Breaks if* a piece's bound is read over any piece but its own
    /// (its mirror, a neighbour, the whole span's on a cut piece): a piece
    /// beside the approach then reads a slower bound and is chorded
    /// coarser than its image moves.
    #[test]
    fn every_chord_of_a_circle_off_its_edges_middle_keeps_the_premise_sampled_densely() {
        let body = spun_pair(1e-5, core::f64::consts::TAU * 3.0 / 16.0)
            .expect("the pair at d 1e-5 builds at every ε row");
        assert!(premise_holds(&body, 1e-2) > 100, "the chords are read");
    }

    /// **Near a pole the count grows as `log(1/d)`, not `1/d`.** The tilted
    /// pair at `d` from `10⁻²` to `10⁻⁶`, δ `10⁻²` (a pose the run's ε does
    /// not build is passed over, [`spun_pair`], and the bound reads the
    /// decades between the poses either side of it). The argument, from the
    /// halving: the circle's azimuth speed bound over a piece is at most
    /// `|C′|/ρ`, its speed over its least distance `ρ` from the pole axis,
    /// and a circle passing the pole moves across the axis at its full
    /// speed, so a piece at parameter distance `x` from the closest
    /// approach has `ρ ≥ |C′|·x·2/π`. A piece at least its own length `ℓ`
    /// from the approach asks at most `⌈π/(2·h_u)⌉` chords. The least
    /// partition is at most the one that halves toward the approach from
    /// both sides, keeping at each level at most two such pieces a side,
    /// so each halving level adds at most `4·⌈π/(2·h_u)⌉` chords, and a
    /// decade of `d` adds at most `log₂10` levels.
    ///
    /// Each pose's chords keep the rule's premise, sampled densely
    /// ([`premise_holds`]), so a schedule that is coarse by reading a
    /// bound unsoundly cannot pass the count.
    ///
    /// *Breaks if* the schedule is uniform along the circle (a decade then
    /// multiplies the count by ten), or a piece's bound is read over a
    /// wider piece than itself.
    #[test]
    fn near_a_pole_the_count_grows_as_the_log_of_the_distance() {
        let mut counts = Vec::new();
        for d in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
            let Some(body) = tilted_pair(d) else {
                continue;
            };
            let (ek, schedule, _) = busiest(&body, 1e-2);
            let face = sides_of(&body, ek).unwrap().plus.face;
            let surface = crate::tessellate::face_surface(&body, face).unwrap();
            let band = crate::tessellate::Routes::witness(&body).band();
            let mut bounds = FaceBounds::new();
            let Some(FaceLattice::Uniform { widths, .. }) =
                FaceLattice::of(&body, face, surface, 1e-2, &mut bounds, band).unwrap()
            else {
                panic!("a sphere's lattice is one pair of widths")
            };
            #[allow(clippy::cast_precision_loss)]
            let per_level = 4.0
                * crate::sizing::ceil_count(core::f64::consts::FRAC_PI_2, widths.0).unwrap() as f64;
            assert!(premise_holds(&body, 1e-2) > 0, "the premise is read");
            counts.push((d, schedule.count(), per_level));
        }
        assert!(
            counts.len() >= 4,
            "the poses the run's ε builds: {counts:?}"
        );
        for w in counts.windows(2) {
            let ((d, near, per_level), (nearer_d, nearer, _)) = (w[0], w[1]);
            #[allow(clippy::cast_precision_loss)]
            let added = nearer as f64 - near as f64;
            assert!(
                added <= per_level * (d / nearer_d).log2(),
                "d {d:e} → {nearer_d:e} adds {added} chords, past {per_level} a level: {counts:?}"
            );
        }
    }

    /// **Where the circle's parameter starts moves its count by little,
    /// and a vertex on its closest approach halves it.** The tilted pair
    /// at `d = 10⁻⁵` (`10⁻⁴` at the least ε, where the pair at `10⁻⁵`
    /// escalates), the second ball spun about the line of centres
    /// through sixteen steps of a turn: the circle is the same, and where
    /// its closest approach to the pole falls against the schedule's
    /// dyadic cuts moves with the spin, as does where that ball's seam
    /// cuts the circle into edges. Two mechanisms, each pinned:
    /// - **The phase.** Across the fifteen spins whose seam vertices stand
    ///   off the approach, the circle's chords over all its edges move by
    ///   under a tenth: the approach is closed in from both sides by a
    ///   chain of pieces each at least its own length from it, and the
    ///   phase only moves which level a piece of a chain falls on.
    /// - **A vertex on the approach.** At a half turn a seam vertex lies on
    ///   the closest approach (within `2·d` of the pole), so each of the two
    ///   edges meets the approach at its end and closes in on it from one
    ///   side, one chain where an edge through it needs two: the count is
    ///   under six tenths of the least other spin's.
    ///
    /// At every spin every chord keeps the rule's premise
    /// ([`premise_holds`]), so the counts are a schedule's that holds it:
    /// one coarser than the rule cannot pass.
    #[test]
    fn the_circles_phase_against_the_cuts_moves_its_count_and_a_vertex_on_the_approach_halves_it() {
        // At the least ε the pair at d 1e-5 escalates on the azimuth period
        // (pinned in `tilted_pair`); the row reads the pair at d 1e-4 there.
        let d = if test_utils::eps_row(geom_core::Tol::witness().get().eps) == "least" {
            1e-4
        } else {
            1e-5
        };
        let circle_chords = |k: u32| {
            let body = spun_pair(d, core::f64::consts::TAU * f64::from(k) / 16.0)
                .expect("the pair builds at this ε row");
            let pass = chords_of(&body, 1e-2);
            assert!(
                premise_holds(&body, 1e-2) > 0,
                "spin {k}: the premise is read"
            );
            let pole = geom_core::Point3::new(0.0, 1.0, 0.0);
            let on_the_approach = body
                .vertex_points()
                .any(|(_, p)| (p - pole).norm() < 2.0 * d);
            let count = body
                .edges()
                .filter(|&(ek, _)| {
                    let curve = crate::boundary::edge_curve(&body, ek).unwrap();
                    (circle_radius(curve.carrier()) - 0.51f64.sqrt()).abs() < 1e-6
                })
                .map(|(ek, _)| pass.ids[&ek].len() - 1)
                .sum::<usize>();
            (count, on_the_approach)
        };
        let spins: Vec<(usize, bool)> = (0..16).map(circle_chords).collect();
        let off: Vec<usize> = spins.iter().filter(|s| !s.1).map(|s| s.0).collect();
        let on: Vec<usize> = spins.iter().filter(|s| s.1).map(|s| s.0).collect();
        assert_eq!(
            (off.len(), on.len()),
            (15, 1),
            "one spin puts a vertex on the approach"
        );
        let (least, most) = (*off.iter().min().unwrap(), *off.iter().max().unwrap());
        assert!(10 * most < 11 * least, "off the approach: {spins:?}");
        assert!(
            10 * on[0] < 6 * least,
            "a vertex on the approach: {spins:?}"
        );
    }

    /// **Near a cone's apex the count does not grow as `1/d` either.** A
    /// cone of base radius 1.2 and half angle 30° about `y`, and a ball of
    /// radius 0.05 whose circle on the cone passes about `d` from the apex
    /// (its centre `0.05 + d` down a meridian turned 0.7 off the seam),
    /// unioned at `d` of `10⁻²` and `10⁻⁵`, δ `10⁻²` (at `10⁻⁶` the
    /// boolean's march trips its coverage check,
    /// `work/ssi/a-ball-beside-a-cone-apex-misses-a-march-component.md`). The cone's azimuth
    /// speed grows as `1/ρ` toward its apex as a sphere's does toward its
    /// pole, and the same halving closes in on it: the busiest edge's count
    /// at `10⁻⁵` is under twice its count at `10⁻²`, where a schedule
    /// uniform along the circle multiplies it by about `10³`. Both poses'
    /// chords keep the rule's premise, sampled densely ([`premise_holds`]).
    ///
    /// At ε `10⁻⁶` the far pose meshes and keeps the premise, and the
    /// comparison stands down, saying so: the near pose's union refuses a
    /// curved pierce escalated on `EndRunRead::Off`, an end of a run read in
    /// the band's gap, which owns no meeting since PR 9793 (C5's end rule;
    /// before it, the union refused `VertexNearConeAxis`). It is pinned to
    /// that refusal by its type and predicate, so the stand-down goes red
    /// once it builds.
    #[test]
    fn near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks() {
        use geom_core::Point2;
        use profile::RawLoop;
        let tol = geom_core::Tol::witness();
        let height = 1.2 / core::f64::consts::FRAC_PI_6.tan();
        let cone = sweep::test_support::finished(
            "the cone",
            revolved(profile::ProfileLoop::polygon([
                Point2::new(0.0, 0.0),
                Point2::new(1.2, 0.0),
                Point2::new(0.0, height),
            ])),
            tol,
        );
        let down = geom_core::Vec3::new(1.2, -height, 0.0);
        let down = down / down.norm();
        let (c, s) = (0.7f64.cos(), 0.7f64.sin());
        let down = geom_core::Vec3::new(down.x * c, down.y, -down.x * s);
        let union = |d: f64| {
            let centre = geom_core::Vec3::new(0.0, height, 0.0) + down * (0.05 + d);
            let ball = sweep::test_support::finished(
                "the ball",
                sweep::test_support::ball_poled_y(0.05, centre, tol),
                tol,
            );
            topo::boolean::union(&cone, &ball, tol)
        };
        let count = |d: f64| {
            let body = union(d)
                .expect("the cone and the ball union")
                .body()
                .expect("a body")
                .body
                .clone();
            crate::tessellate(&body, 1e-2, tol)
                .unwrap_or_else(|e| panic!("d {d:e}: the union meshes, got {e:?}"));
            assert!(
                premise_holds(&body, 1e-2) > 0,
                "d {d:e}: the premise is read"
            );
            busiest(&body, 1e-2).1.count()
        };
        let far = count(1e-2);
        if test_utils::kernel_limit::at_row(tol.get().eps, &[1e-6]) {
            let refused = union(1e-5);
            assert!(
                matches!(
                    &refused,
                    Err(topo::boolean::BooleanError::CurvedPierceEscalated { asked: diag, .. })
                        if diag.predicate == geom_brep::EndRunRead::Off.erased()
                ),
                "d 1e-5 pinned to refuse at ε 1e-6: {:?}",
                refused.map(|_| "a body")
            );
            test_utils::vacuity::stood_down(
                "the cone's apex at ε 1e-6",
                "that the count at d 1e-5 is under twice the count at d 1e-2: the cone and \
                 ball do not union at d 1e-5 at this ε; the comparison is read at ε 1e-9 and \
                 1e-12",
            );
            return;
        }
        let near = count(1e-5);
        assert!(near < 2 * far, "d 1e-2 asks {far}, d 1e-5 asks {near}");
    }

    /// **At a fine δ the search finishes inside its budget, or leaves
    /// what a finished search leaves.** The tilted pair at `d = 10⁻⁵` and
    /// `10⁻⁶`, δ `10⁻⁴` (a pose the run's ε does not build passed over,
    /// [`spun_pair`]): at `10⁻⁵` the near-pole edge's search stops by
    /// itself inside [`crate::schedule::MAX_PIECE_ASKS`] (at 3,471 asks
    /// when measured); at `10⁻⁶` it reaches the budget, where a search
    /// with 2²⁰ asks finishes at 4,141; at both, its schedule is the
    /// finished search's, piece for piece.
    /// Its count stays in the thousands where the whole span asks some
    /// 10⁷ to 10⁸.
    ///
    /// *Breaks if* the search spends its budget cutting the small pieces
    /// before the large ones (depth first, one side of the edge first), so
    /// the budget runs out with the rest of the edge at its uniform count.
    #[test]
    fn at_a_fine_delta_the_search_finishes_inside_its_budget_or_leaves_what_a_finished_one_does() {
        for (d, under) in [(1e-5, 4_000), (1e-6, 5_000)] {
            let Some(body) = tilted_pair(d) else {
                continue;
            };
            assert!(
                premise_holds(&body, 1e-4) > 0,
                "d {d:e}: the premise is read"
            );
            let (ek, _, _) = busiest(&body, 1e-4);
            let curve = crate::boundary::edge_curve(&body, ek).unwrap();
            let (sides, joints, own) = sides_on(&body, ek, 1e-4);
            let (capped, asks) = Schedule::searched(
                curve.params(),
                own,
                (joints, &[]),
                &sides,
                crate::schedule::MAX_PIECE_ASKS,
            )
            .unwrap();
            let (finished, _) =
                Schedule::searched(curve.params(), own, (joints, &[]), &sides, 1 << 20).unwrap();
            #[allow(clippy::float_cmp)]
            if d == 1e-5 {
                assert!(
                    asks + 2 <= crate::schedule::MAX_PIECE_ASKS,
                    "d {d:e}: the search stops by itself, at {asks} asks"
                );
            }
            assert_eq!(capped.pieces, finished.pieces, "d {d:e}: the budget bites");
            assert!(capped.count() < under, "d {d:e}: {} chords", capped.count());
            let whole = sides
                .iter()
                .map(|s| s.whole().unwrap().0)
                .fold(0.0, f64::max);
            assert!(whole > 1e7, "d {d:e}: the whole span asks {whole}");
        }
    }

    /// **The carrier's share is its own count, on a whole span and on
    /// each sub-arc.** A whole circle `[0, 2π]` with no side asks exactly
    /// the `n` its carrier asks, for every `n` to 2,000 (`2π·n/2π` rounds
    /// above `n` for some, a chord too many where the share was read
    /// through the span). An edge cut at `m` crease joints with no side
    /// asks exactly `m·⌈n/m⌉`, over four spans, every `n` to 300 and `m`
    /// to 6: each sub-arc's share is `n/m`, not its width times `n` over
    /// the span, whose ceiling rounds a whole chord up (`(0, 2π)` at
    /// `n = 26`, `m = 2` asked 28).
    #[test]
    fn the_carriers_share_is_its_own_count() {
        let tau = core::f64::consts::TAU;
        for n in 1..=2000 {
            let schedule = Schedule::of((0.0, tau), n, 1, &[]).unwrap();
            assert_eq!(schedule.count(), n, "n {n}");
        }
        assert_eq!(Schedule::of((0.0, tau), 26, 2, &[]).unwrap().count(), 26);
        for span in [(0.0, tau), (0.0, 1.0), (-0.3, 2.9), (1e-3, 7.1)] {
            for n in 1..=300 {
                for m in 2..=6 {
                    let count = Schedule::of(span, n, m, &[]).unwrap().count();
                    assert_eq!(count, m * n.div_ceil(m), "{span:?}, n {n}, m {m}");
                }
            }
        }
    }

    /// **A side whose image's bound does not read a piece asks `∞` there,
    /// and floors it at nothing.** The projected image of a rational
    /// quarter of the unit sphere's equator, by the chart's own door, read
    /// on `Side::over` itself over a piece reaching past the image's
    /// domain, where its bound refuses (no image the door makes refuses on
    /// a piece inside its own span: one through the pole is refused at the
    /// door): `(∞, 0)`; over a piece inside the domain, a finite count.
    ///
    /// *Breaks if* the unread arm asks anything finite.
    #[test]
    fn a_side_asks_infinity_of_a_piece_its_bound_does_not_read() {
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let quarter = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
        .unwrap();
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let image =
            geom_brep::chart_pcurve(&Curve3::Nurbs(std::sync::Arc::new(quarter)), &sphere, band)
                .expect("a spline arc of the equator has a projected image");
        let speeds = image.speed_bound(0.0, 1.0).expect("its own span reads");
        let side = Side {
            steps: Steps::Uniform((0.05, 0.05)),
            span: (0.0, 1.0),
            speeds,
            image: Some(&image),
            lean: Lean::default(),
        };
        let past = side.over(0.5, 1.5).unwrap();
        assert!(
            past.0.is_infinite() && past.1 == 0.0,
            "a piece past the domain asks (∞, 0): {past:?}"
        );
        let inside = side.over(0.0, 0.5).unwrap();
        assert!(inside.0.is_finite(), "a piece inside it reads: {inside:?}");
    }

    /// **A piece's floor is what its image covers of the chart its face is
    /// laid on.** An image straight along the way that the chart leans moves
    /// along `u` alone there, a tenth of it a step, however fine the step
    /// across: ten chords. On the surface's own chart it would ask three
    /// thousand, which a partition need not. What it asks is bounded by its
    /// speed on that chart too, `s_v + |slope|·s_u` along `w`: 6 a unit here,
    /// where its own chart's is 3. *Red where* a piece's floor or its speed is
    /// read on the surface's chart.
    #[test]
    fn a_leaning_faces_floor_is_read_on_its_own_chart() {
        let slope = 3.0;
        let line = geom::NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![
                geom_core::Point2::new(0.0, 0.0),
                geom_core::Point2::new(1.0, slope),
            ],
            vec![1.0, 1.0],
        )
        .unwrap();
        let image = Pcurve::General(std::sync::Arc::new(line));
        let lean = Lean::fixture(slope);
        let side = Side {
            steps: Steps::Uniform((0.1, 1e-3)),
            span: (0.0, 1.0),
            speeds: lean.speeds(image.speed_bound(0.0, 1.0).unwrap()),
            image: Some(&image),
            lean,
        };
        for (a, b, floor) in [(0.0, 1.0, 10.0), (0.25, 0.5, 2.5)] {
            let (ask, read) = side.over(a, b).unwrap();
            assert!((read - floor).abs() < 1e-9, "[{a}, {b}]: {read}");
            let want = 6.0 * (b - a) / 1e-3;
            assert!((ask - want).abs() <= 1.0, "[{a}, {b}]: {ask} for {want}");
        }
    }

    /// **An edge's total is what `MAX_COUNT` caps.** A side asking
    /// `2²⁴ − 1` chords of an edge is chorded at that count; one asking
    /// `2²⁴` refuses `ResolutionOverflow`, read on the edge's total once the
    /// search settles, whatever its pieces ask.
    #[test]
    fn an_edges_total_is_what_max_count_caps() {
        let side = |speed: f64| flat((speed, 0.0));
        let under = Schedule::of((0.0, 1.0), 1, 1, &[side(16_777_215.0)]).unwrap();
        assert_eq!(under.count(), 16_777_215);
        assert!(matches!(
            Schedule::of((0.0, 1.0), 1, 1, &[side(16_777_216.0)]),
            Err(TessellateError::ResolutionOverflow { .. })
        ));
    }

    /// **A face's lane is the route's, and a key the route never saw is
    /// refused.** On a washer (two planes, two cylinders) the table holds
    /// each face's lane as `route_of` decided it: the planes the planar
    /// lane's, the cylinders the chart lane's. A face key of another, larger
    /// body that this body does not hold is no face the run routed, and
    /// reads `MissingEntity { "face" }` rather than being sized.
    #[test]
    fn a_faces_lane_is_the_routes_and_an_unrouted_key_refuses() {
        use crate::tessellate::{Lane, Routes};
        use geom_core::Point2;
        use profile::RawLoop;
        let washer = revolved(profile::ProfileLoop::polygon([
            Point2::new(1.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, 1.0),
            Point2::new(1.0, 1.0),
        ]));
        let routes = Routes::witness(&washer);
        for (fk, _) in washer.faces() {
            let surface = crate::tessellate::face_surface(&washer, fk).unwrap();
            let want = if matches!(surface, geom::Surface::Plane { .. }) {
                Lane::Planar
            } else {
                Lane::Trimmed
            };
            assert_eq!(routes.lane(fk).unwrap(), Some(want), "{fk:?}");
        }
        let held: std::collections::HashSet<_> = washer.faces().map(|(fk, _)| fk).collect();
        let bigger = revolved(profile::ProfileLoop::polygon([
            Point2::new(1.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.5, 0.5),
            Point2::new(2.5, 1.0),
            Point2::new(2.0, 1.5),
            Point2::new(1.0, 1.5),
            Point2::new(0.5, 1.0),
            Point2::new(0.5, 0.5),
        ]));
        let stranger = bigger
            .faces()
            .map(|(fk, _)| fk)
            .find(|fk| !held.contains(fk))
            .expect("a face key the washer does not hold");
        assert_eq!(
            routes.lane(stranger),
            Err(TessellateError::MissingEntity { what: "face" })
        );
    }

    /// A revolved profile loop, about `y`.
    fn revolved(lp: profile::ProfileLoop<f64>) -> Body<f64> {
        let tol = geom_core::Tol::witness();
        let profile = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
            .validate(tol)
            .unwrap();
        let axis = sweep::RevolveAxis {
            origin: geom_core::Point2::new(0.0, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        };
        sweep::revolve(&profile, axis, sweep::Revolution::Full, tol)
            .unwrap()
            .body
            .into_body()
    }

    /// **Each arm of the rule answers its lane's lattice, and the count is
    /// what the rule asks.** One body per arm and chart: a ball (the sphere
    /// arm), a donut (the torus arm, whose rims the rule raises above their
    /// own sagitta count: the binding case), a washer (its cylinders, which
    /// lay no lattice the rule reads), the pair of tilted balls (the sphere
    /// arm round a tilted circle), a lofted cylinder (the spline arm; its
    /// rims are one sub-arc each, so the crease joints are
    /// `the_joints_are_settled_after_every_sides_raise`'s). An arm that
    /// stops answering leaves its body's tally at zero; a chord past a
    /// lattice step, or an edge finer than its whole span's own ask, reds
    /// in `arms_on`.
    #[test]
    fn each_arm_of_the_rule_answers_its_lanes_lattice() {
        use geom_core::Point2;
        use profile::RawLoop;
        let tol = geom_core::Tol::witness();
        let ball = sweep::test_support::ball_poled_y(1.0, geom_core::Vec3::new(0.0, 0.0, 0.0), tol);
        assert!(
            arms_on(&ball, 1e-2)[0] > 0,
            "the sphere arm answers on a ball"
        );
        let donut = revolved(profile::test_support::bulge_loop(vec![
            (Point2::new(2.0, -0.5), 1.0),
            (Point2::new(2.0, 0.5), 1.0),
        ]));
        let on_donut = arms_on(&donut, 1e-2);
        assert!(
            on_donut[0] > 0 && on_donut[2] > 0,
            "the torus arm answers on a donut, and raises a rim: {on_donut:?}"
        );
        let washer = revolved(profile::ProfileLoop::polygon([
            Point2::new(1.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, 1.0),
            Point2::new(1.0, 1.0),
        ]));
        assert_eq!(
            arms_on(&washer, 1e-2),
            [0, 0, 0],
            "a washer's cylinders lay no lattice the rule reads"
        );
        let one = |c| {
            sweep::test_support::finished(
                "the ball",
                sweep::test_support::ball_poled_y(1.0, c, tol),
                tol,
            )
        };
        let pair = topo::boolean::union(
            &one(geom_core::Vec3::new(0.0, 0.0, 0.0)),
            &one(geom_core::Vec3::new(1.4, 0.0, 0.0)),
            tol,
        )
        .expect("the pair unions")
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body();
        assert!(
            arms_on(&pair, 1e-2)[0] > 0,
            "the sphere arm answers on the tilted pair"
        );
        let loft = sweep::test_support::lofted_cylinder(1.0, tol);
        assert!(
            arms_on(&loft, 1e-2)[1] > 0,
            "the spline arm answers on a loft"
        );
    }

    /// **A side's count is the ceiling of its speed times the span over
    /// its step.** A side of the edge `[0, 1]` on a unit lattice: speed
    /// 2.5 asks 3 chords, where a `floor` would ask 2; speed 3 asks 3, not
    /// 4; a speed far under one step asks the carrier's one chord, never
    /// zero.
    #[test]
    fn a_sides_count_is_the_ceiling_of_its_speed_times_the_span_over_the_step() {
        let count = |speed: f64| {
            Schedule::of((0.0, 1.0), 1, 1, &[flat((speed, 0.0))])
                .unwrap()
                .count()
        };
        assert_eq!(count(2.5), 3);
        assert_eq!(count(3.0), 3);
        assert_eq!(count(1e-9), 1);
    }

    fn wiggle() -> NurbsCurve3<f64> {
        let pts: Vec<Point3<f64>> = (0..7)
            .map(|i| {
                let t = f64::from(i) / 6.0;
                Point3::new(t, (3.0 * t * (1.0 - t)).powi(2), 0.3 * t.powi(2))
            })
            .collect();
        NurbsCurve3::interpolate(&pts, 3).unwrap()
    }

    /// **A constant weight is the integral arm's.** The wiggle's net
    /// with every weight one constant (`2`, `3`, `0.1`) is the same
    /// polynomial curve, so its chord
    /// count is the unit-weight curve's at every target (the control
    /// hull reads the net alone); the rational arm's quotient bound on
    /// the same curve is its own, and looser.
    #[test]
    fn a_constant_weight_carrier_counts_as_its_polynomial() {
        let unit = wiggle();
        let (d0, d1) = unit.domain();
        for c in [2.0, 3.0, 0.1] {
            let constant = NurbsCurve3::new(
                unit.knot_values().clone(),
                unit.control().to_vec(),
                vec![c; unit.control().len()],
            )
            .unwrap();
            for target in [1e-2, 1e-4, 1e-6] {
                let count = |n: &NurbsCurve3<f64>| {
                    nurbs_chord_count(n, d1 - d0, target, EdgeKey::default()).expect("in inventory")
                };
                assert_eq!(
                    count(&constant),
                    count(&unit),
                    "weights {c}, δ = {target:e}"
                );
            }
        }
    }

    /// The hull-bounded sagitta generalization: the chord count sizes
    /// the secant deviation under δ — verified against a dense
    /// per-segment sampling oracle.
    #[test]
    fn nurbs_chords_bound_the_secant_deviation() {
        let n = wiggle();
        let (d0, d1) = n.knots_f64_interim().domain();
        for target in [1e-2, 1e-3, 1e-4] {
            let count =
                nurbs_chord_count(&n, d1 - d0, target, EdgeKey::default()).expect("in inventory");
            assert!(count >= 1);
            #[allow(clippy::cast_precision_loss)]
            let h = (d1 - d0) / count as f64;
            let mut worst = 0.0f64;
            for seg in 0..count {
                #[allow(clippy::cast_precision_loss)]
                let a = d0 + h * seg as f64;
                let b = a + h;
                let (pa, pb) = (n.eval(a), n.eval(b));
                for k in 1..32 {
                    let t = a + h * f64::from(k) / 32.0;
                    let p = n.eval(t);
                    let lam = f64::from(k) / 32.0;
                    let chord = Point3::new(
                        pa.x + (pb.x - pa.x) * lam,
                        pa.y + (pb.y - pa.y) * lam,
                        pa.z + (pb.z - pa.z) * lam,
                    );
                    worst = worst.max((p - chord).norm());
                }
            }
            assert!(
                worst <= target * 1.0000001,
                "secant deviation {worst} exceeds the certified budget {target}"
            );
        }
    }

    /// Review probe (adopted): the SPIKE carrier — an interpolated
    /// cubic with one control point far off the line concentrates
    /// |C″| in one span, driving the measured secant deviation to
    /// 0.990–0.999 of the certified budget (the review's
    /// falsification sweep). The pin is two-sided: never OVER budget
    /// (soundness), and at least half of it (the fixture stays
    /// adversarial — a slack rewrite of the bound fails here too).
    #[test]
    fn adversarial_spike_stays_inside_but_near_the_budget() {
        let pts: Vec<Point3<f64>> = [
            (0.0, 0.0),
            (0.2, 0.01),
            (0.4, 0.02),
            (0.5, 0.9),
            (0.6, 0.02),
            (0.8, 0.01),
            (1.0, 0.0),
        ]
        .iter()
        .map(|&(x, y)| Point3::new(x, y, 0.0))
        .collect();
        let n = NurbsCurve3::interpolate(&pts, 3).unwrap();
        let (d0, d1) = n.knots_f64_interim().domain();
        for target in [1e-2, 1e-3, 1e-4] {
            let count =
                nurbs_chord_count(&n, d1 - d0, target, EdgeKey::default()).expect("in inventory");
            #[allow(clippy::cast_precision_loss)]
            let h = (d1 - d0) / count as f64;
            let mut worst = 0.0f64;
            for seg in 0..count {
                #[allow(clippy::cast_precision_loss)]
                let a = d0 + h * seg as f64;
                let b = a + h;
                let (pa, pb) = (n.eval(a), n.eval(b));
                for k in 1..64 {
                    let t = a + h * f64::from(k) / 64.0;
                    let p = n.eval(t);
                    let lam = f64::from(k) / 64.0;
                    let chord = Point3::new(
                        pa.x + (pb.x - pa.x) * lam,
                        pa.y + (pb.y - pa.y) * lam,
                        pa.z + (pb.z - pa.z) * lam,
                    );
                    worst = worst.max((p - chord).norm());
                }
            }
            assert!(
                worst <= target * 1.0000001,
                "spike deviation {worst} exceeds the certified budget {target}"
            );
            assert!(
                worst >= target * 0.5,
                "spike deviation {worst} fell below half the budget {target} — the \
                 adversarial fixture went slack (review measured 0.990-0.999)"
            );
        }
    }

    /// CONSCIOUS FLIP (M8-5): `rational_nurbs_carrier_refuses_typed`
    /// re-derived as the positive row. Rational carriers are metered
    /// now (the quotient `sup|C″|` of
    /// [`rational_carrier_m_bound`]), and the pin is the bound's
    /// honesty against the TRUTH: on adversarial rational carriers the
    /// dense-sampled secant deviation stays inside the certified
    /// budget on every segment, and the sampled sup of `‖C″‖` itself
    /// is dominated by a real (> 0) bound.
    #[test]
    fn rational_carrier_chords_bound_the_secant_deviation() {
        // The exact unit quarter circle (the arc-walled seam class)
        // and a steep-weight wiggle (weights alternating 0.4–3.0 on
        // the interpolated cubic's control).
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let arc = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            vec![1.0, w, 1.0],
        )
        .unwrap();
        let base = wiggle();
        let steep: Vec<f64> = (0..base.control().len())
            .map(|i| match i % 4 {
                0 => 0.4,
                1 => 3.0,
                2 => 1.0,
                _ => 0.6,
            })
            .collect();
        let wiggle_r = NurbsCurve3::new(
            base.knots_f64_interim().clone(),
            base.control().to_vec(),
            steep,
        )
        .unwrap();
        for (name, n) in [("quarter_arc", arc), ("steep_wiggle", wiggle_r)] {
            let (d0, d1) = n.knots_f64_interim().domain();
            for target in [1e-2, 1e-3, 1e-4] {
                let count = nurbs_chord_count(&n, d1 - d0, target, EdgeKey::default())
                    .expect("rational carriers are in the chord inventory now");
                assert!(count >= 1, "{name}: a real count, not a fabricated zero");
                #[allow(clippy::cast_precision_loss)]
                let h = (d1 - d0) / count as f64;
                let mut worst = 0.0f64;
                for seg in 0..count {
                    #[allow(clippy::cast_precision_loss)]
                    let a = d0 + h * seg as f64;
                    let b = a + h;
                    let (pa, pb) = (n.eval(a), n.eval(b));
                    for k in 1..64 {
                        let t = a + h * f64::from(k) / 64.0;
                        let p = n.eval(t);
                        let lam = f64::from(k) / 64.0;
                        let chord = Point3::new(
                            pa.x + (pb.x - pa.x) * lam,
                            pa.y + (pb.y - pa.y) * lam,
                            pa.z + (pb.z - pa.z) * lam,
                        );
                        worst = worst.max((p - chord).norm());
                    }
                }
                assert!(
                    worst <= target * 1.0000001,
                    "{name}: secant deviation {worst} exceeds the certified budget \
                     {target} over {count} chords"
                );
            }
        }
    }

    /// The refusal row the flip keeps: an ILLEGAL rational carrier
    /// (non-positive weight) cannot even be described —
    /// `NurbsCurve3::new` refuses at the door, which is why
    /// [`nurbs_chord_count`] carries no licence check of its own.
    #[test]
    fn illegal_rational_carrier_weight_refuses_at_the_door() {
        let n = wiggle();
        for bad in [0.0, -0.5, f64::NAN] {
            let mut weights = vec![1.0; n.control().len()];
            weights[2] = bad;
            assert!(
                NurbsCurve3::new(n.knots_f64_interim().clone(), n.control().to_vec(), weights)
                    .is_err(),
                "weight {bad} must refuse at construction"
            );
        }
    }

    // ------------------------------------------------------------------
    // R1 REVIEW PROBES (M8-5, PR #322): adversarial rational carriers
    // beyond the PR's — extreme/near-zero weights and the C¹
    // multiplicity edge — checked BOTH ways: the m-bound dominates the
    // dense-sampled true sup‖C″‖ (via deriv2, plus the chord counts
    // keep the measured secant deviation inside δ).
    // ------------------------------------------------------------------

    fn r1_secant_worst(n: &NurbsCurve3<f64>, count: usize) -> f64 {
        let (d0, d1) = n.knots_f64_interim().domain();
        #[allow(clippy::cast_precision_loss)]
        let h = (d1 - d0) / count as f64;
        let mut worst = 0.0f64;
        for seg in 0..count {
            #[allow(clippy::cast_precision_loss)]
            let a = d0 + h * seg as f64;
            let b = a + h;
            let (pa, pb) = (n.eval(a), n.eval(b));
            for k in 1..128 {
                let t = a + h * f64::from(k) / 128.0;
                let p = n.eval(t);
                let lam = f64::from(k) / 128.0;
                let chord = Point3::new(
                    pa.x + (pb.x - pa.x) * lam,
                    pa.y + (pb.y - pa.y) * lam,
                    pa.z + (pb.z - pa.z) * lam,
                );
                worst = worst.max((p - chord).norm());
            }
        }
        worst
    }

    /// The δ schedule the R1 carriers sweep. Per-fixture, because the
    /// count scales as δ^(−½) and one fixture's bound is conservative
    /// enough to make the finest row dominate the crate — see
    /// [`r1_extreme_weight_carrier`].
    const R1_DELTAS: [f64; 3] = [1e-2, 1e-3, 1e-4];

    fn r1_check(name: &str, n: &NurbsCurve3<f64>, deltas: &[f64]) {
        // (a) m-bound vs dense-sampled true sup|C''|. δ-free: every
        // carrier gets this arm in full.
        let m = rational_carrier_m_bound(n, EdgeKey::default()).expect("in inventory");
        let (d0, d1) = n.knots_f64_interim().domain();
        let mut truth = 0.0f64;
        for k in 0..=4000 {
            let t = d0 + (d1 - d0) * f64::from(k) / 4000.0;
            truth = truth.max(n.deriv2(t).norm());
        }
        let d = Domination::sampled_under_certified(&[("sup|C''|", truth, m)]);
        assert!(d.holds(), "{name}: {d}");
        println!("{name}: truth/bound = {:.4}", truth / m);
        // (b) chord counts keep the secant inside target.
        for &target in deltas {
            let count =
                nurbs_chord_count(n, d1 - d0, target, EdgeKey::default()).expect("in inventory");
            let worst = r1_secant_worst(n, count);
            assert!(
                worst <= target * 1.0000001,
                "{name}: secant {worst} exceeds {target} over {count} chords"
            );
        }
    }

    /// Extreme weights (1e-2 .. 1e2) on a multi-span cubic.
    ///
    /// SHORT δ SCHEDULE (no 1e-4), and the reasoning is the one this
    /// tree has already ratified twice on the sibling SURFACE arm:
    /// `nurbs_cert.rs:1106-1111` ("the lattice's falsification power is
    /// PER TRIANGLE, not δ-dependent, so it takes coarser deltas") and
    /// `nurbs_cert.rs:1513-1516` ("the per-triangle claim d ≤ cert(uv)
    /// is grid-independent, so a coarser grid still falsifies"). The
    /// claim asserted in `r1_check`'s arm (b) is likewise PER SEGMENT —
    /// `worst <= target` on every one of `count` segments — so a finer
    /// δ only multiplies how many segments are checked; it adds no
    /// falsification power per segment. What it does add is cost: the
    /// count scales as δ^(−½), and THIS fixture's bound is the extreme
    /// case (measured `truth/bound = 0.0023`, i.e. ~435x conservative,
    /// exactly the conservatism `nurbs_cert` capped its grid for), so
    /// its 1e-4 row alone was ~70% of a test that was in turn 98% of
    /// the whole `chords` module (12.55 s of 12.77 s, measured).
    ///
    /// WHAT IS LOST: the δ = 1e-4 schedule on THIS fixture only. The
    /// finest row stays exercised, on every other carrier in the
    /// module: `r1_near_zero_weight_carrier` and
    /// `r1_rational_mult_p_minus_one_carrier` (both still pass the full
    /// `R1_DELTAS` through this same helper, and cost 0.05 s / 0.08 s
    /// doing it), plus `rational_carrier_chords_bound_the_secant_
    /// deviation`'s two rational fixtures and the polynomial
    /// `nurbs_chords_bound_the_secant_deviation` /
    /// `adversarial_spike_stays_inside_but_near_the_budget`. Arm (a),
    /// the bound-honesty claim that is this fixture's actual point, is
    /// δ-free and untouched.
    #[test]
    fn r1_extreme_weight_carrier() {
        let base = wiggle();
        let w: Vec<f64> = (0..base.control().len())
            .map(|i| [1e-2, 1.0, 1e2, 0.3, 7.0][i % 5])
            .collect();
        let n =
            NurbsCurve3::new(base.knots_f64_interim().clone(), base.control().to_vec(), w).unwrap();
        r1_check("extreme_weight_carrier", &n, &R1_DELTAS[..2]);
    }

    /// Near-zero-touching legal weight (1e-5) amid O(1).
    #[test]
    fn r1_near_zero_weight_carrier() {
        let base = wiggle();
        let mut w = vec![1.0; base.control().len()];
        w[3] = 1e-5;
        let n =
            NurbsCurve3::new(base.knots_f64_interim().clone(), base.control().to_vec(), w).unwrap();
        r1_check("near_zero_weight_carrier", &n, &R1_DELTAS);
    }

    /// Interior multiplicity EXACTLY p−1 (the C¹ edge) on a RATIONAL
    /// cubic — |C''| jumps at the double knot.
    #[test]
    fn r1_rational_mult_p_minus_one_carrier() {
        let kv =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let pts: Vec<Point3<f64>> = (0..kv.control_count())
            .map(|i| {
                let t = i as f64 / 5.0;
                Point3::new(t, (2.5 * t).sin(), 0.4 * t.powi(2))
            })
            .collect();
        let w: Vec<f64> = (0..pts.len()).map(|i| [0.3, 2.0, 0.9][i % 3]).collect();
        let n = NurbsCurve3::new(kv, pts, w).unwrap();
        r1_check("rational_mult_p1_carrier", &n, &R1_DELTAS);
    }

    /// Builds a rational cubic whose single interior knot has the given
    /// multiplicity.
    fn mult_cubic(multiplicity: usize) -> NurbsCurve3<f64> {
        let mut knots = vec![0.0; 4];
        knots.extend(core::iter::repeat_n(0.5, multiplicity));
        knots.extend(core::iter::repeat_n(1.0, 4));
        let kv = KnotVector::clamped(knots, 3).expect("clamped cubic");
        #[allow(clippy::cast_precision_loss)]
        let pts: Vec<Point3<f64>> = (0..kv.control_count())
            .map(|i| {
                let t = i as f64 / 6.0;
                Point3::new(t, (3.0 * t).cos(), 0.7 * t)
            })
            .collect();
        let w: Vec<f64> = (0..pts.len()).map(|i| [1.4, 0.5, 2.2][i % 3]).collect();
        NurbsCurve3::new(kv, pts, w).expect("legal rational cubic")
    }

    /// **A rational carrier's second-order bound is read past the
    /// binomials an `f64` holds.** A rational Bézier of degree 19 reads
    /// `C″` at `3 · 19 = 57`. It is a circle's quarter times a positive
    /// factor of degree 17, which moves no point, so the count the
    /// quarter asks for is the count in closed form of its parameter's
    /// speed: at least the unit circle's own `θ/√(8δ)`, and within a
    /// small multiple of the degree-2 carrier's.
    #[test]
    fn a_rational_carrier_of_high_degree_is_counted() {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let raised = |extra: usize| {
            let mut rows = [vec![1.0, w, 0.0], vec![0.0, w, 1.0], vec![1.0, w, 1.0]];
            for _ in 0..extra {
                rows = rows
                    .map(|r| geom_core::spline::derivative::row_product(&r, &[1.0, 1.02]).unwrap());
            }
            let [x, y, w] = rows;
            let p = w.len() - 1;
            let kv = KnotVector::bezier(p, (0.0, 1.0)).unwrap();
            let pts = (0..=p)
                .map(|i| Point3::new(x[i] / w[i], y[i] / w[i], 0.0))
                .collect();
            NurbsCurve3::new(kv, pts, w).unwrap()
        };
        let count = |n: &NurbsCurve3<f64>| {
            nurbs_chord_count(n, 1.0, 1e-3, EdgeKey::default()).expect("a certified bound")
        };
        let (low, high) = (count(&raised(0)), count(&raised(17)));
        #[allow(clippy::cast_precision_loss)]
        let least = core::f64::consts::FRAC_PI_2 / (8.0f64 * 1e-3).sqrt();
        #[allow(clippy::cast_precision_loss)]
        let high_f = high as f64;
        assert!(
            high_f >= least.floor(),
            "{high} chords, {least} at the least"
        );
        assert!(high <= 4 * low, "{high} chords at degree 19, {low} at 2");
    }

    /// **A rational carrier with an empty span is bounded.** The
    /// quotient's span loop ([`geom_core::spline::accel_pieces`]) draws
    /// each window from a `Span`, so a window past the net or below the
    /// degree is unrepresentable and the loop's only exit is the
    /// empty-span skip — which an interior knot of multiplicity ≥ 2
    /// produces (`knots[s] == knots[s+1]` for an `s` inside
    /// `[first_span, last_span]`). The fixture's bound and chords are
    /// checked as every carrier's are.
    ///
    /// The `any(span(s).is_none())` assertion is the anti-slack guard:
    /// it fails loudly if the fixture ever stops presenting an empty
    /// span, which would silently make this row cover nothing.
    ///
    /// Multiplicity `p` itself is checked too, and it is a REFUSAL, not
    /// a bound: a C⁰ kink leaves the certified inventory at the
    /// degree/kink gate, before any span is read.
    #[test]
    fn a_rational_carrier_with_an_empty_span_is_bounded() {
        // p − 1 = 2: inside the inventory, and it presents an empty span.
        let n = mult_cubic(2);
        let kv = n.knots_f64_interim();
        assert!(
            (kv.first_span()..=kv.last_span()).any(|s| kv.span(s).is_none()),
            "the multiplicity-2 fixture must present an empty span — \
             otherwise this row stops covering the skip"
        );
        // The full δ schedule, as the other cheap carriers take: this
        // fixture is `rational_mult_p1_carrier`'s sibling in cost, not
        // `extreme_weight`'s, so there is nothing here to trim.
        r1_check("rational_mult_2_carrier", &n, &R1_DELTAS);

        // p = 3: refused, typed, and NOT by either deleted message.
        let n = mult_cubic(3);
        let (d0, d1) = n.knots_f64_interim().domain();
        match nurbs_chord_count(&n, d1 - d0, 1e-3, EdgeKey::default()) {
            Err(TessellateError::UnsupportedCurve { note, .. }) => assert!(
                note.contains("C⁰ kink"),
                "multiplicity-p refusal should name the C⁰ kink, got {note:?}"
            ),
            other => panic!("multiplicity p must leave the inventory, got {other:?}"),
        }
    }
}
