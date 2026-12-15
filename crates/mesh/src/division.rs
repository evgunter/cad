//! **One division of the turn** (`crates/mesh/README.md` `[mesh.sizing]`,
//! the rim-chord rule's paragraph that begins "A rim of a face is an
//! edge of its boundary"): the rims of a face that lays a lattice, and
//! that lattice, divide the turn about the face's axis once, together.
//! No line of the lattice falls inside a rim chord's span, and no chord
//! point of a rim stands strictly between two neighbouring lines or
//! inside another rim's chord span.
//!
//! The means, as the README states it:
//!
//! - **A rim** ([`Rim`]) is a row of a face's loops that holds the
//!   chart's `v` while the angle `u` about the face's axis runs, on a
//!   circle of nonzero radius whose two ends differ in `u`, on a face the
//!   chart lane lays a lattice on (`trimmed::lattice_row`, the lane's own
//!   read).
//! - **A run** is the lattice faces joined through shared rims. Each face
//!   reads the run's angle `θ` in its own chart as `u = s·θ + o`
//!   ([`Map`]), `s = ±1`, read from the shared rims by a walk from the
//!   least face key, each face reached twice checked against the map it
//!   already has.
//! - **The division**: `n` points `θ_k = 2π·k/n`, `n` the most any
//!   lattice of the run, any rim's carrier, and any lattice-chorded face
//!   holding a rim of the run asks over a turn, raised until no face of
//!   the run holds a vertex seen at two `u` with exactly one line
//!   strictly between them (`trimmed::repeat_columns`' shape, composed
//!   here because a count belongs to the run).
//! - **The lines that are not division points** ([`Fixed`]): each rim's
//!   ends, each point a floor holds a rim to past what the division gives
//!   it, and each point the lens cut adds to a rim. Lines within
//!   [`LINE_MERGE`] of the step, or [`LINE_RESOLUTION`] rounding
//!   allowances in space, of one of them are one line at the least of
//!   them in `θ`; a division point that close to one is not laid.
//! - **A rim's chord points** are the lines inside its arc, but at a line
//!   whose members it owns one of, where its own point serves.
//! - **The lattice's columns** on each face are the run's lines in its
//!   chart ([`FaceDivision::columns`]).
//!
//! Nothing here reads the order faces or rims are met in: every
//! collection is keyed or sorted before it is read, and
//! `tests::the_division_reads_no_order` lays one body's division from
//! its faces met forward and reversed.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use geom::Curve3;
use geom_brep::{Channel, ChartAxis, Pcurve};
use geom_core::Point3;
use topo::pcurves::FaceLift;
use topo::{Body, EdgeKey, FaceKey, VertexKey};

use crate::chart_table::AnalyticRow;
use crate::lens::Chain;
use crate::types::TessellateError;

/// **structural:** two lines of a run are one when one is within this
/// many division steps of the other (`[mesh.sizing]`'s constants
/// bullet). It holds where [`LINE_RESOLUTION`] fails: at an ordinary scale
/// a fixed number of rounding allowances is far less than a step, and an
/// edge meeting a rim's end at a shallow angle can make a triangle
/// between two lines that many allowances apart which the fold read
/// cannot resolve. How it was arrived at: a power of two picked inside two
/// bounds, not derived. Below, it must clear the window where the read
/// fails (two chord points 1.5 allowances apart refuse, 2 mesh, measured
/// on the fork's thin tori, `work/tesslane/log.md`, "Fork 12"), which it
/// does at a 45° step on any rim whose radius over its distance from the
/// origin passes about 5e-9; above, a merged line standing that fraction
/// off its end folds only a tube thinner than about that fraction of its
/// ring (computed for a torus). 2⁻²⁰ was picked over 2⁻³⁰, the side away
/// from the measured failure. The lemma that would prove the lower bound
/// is owed: `work/tesslane/the-merge-constants-are-picked-inside-brackets-not-derived.md`.
pub(crate) const LINE_MERGE: f64 = 1.0 / 1_048_576.0;

/// **structural:** two lines of a run are one when they stand within
/// this many of the fold read's rounding allowances
/// (`validate::rounding_allowance`, at the run's coordinate scale) of each
/// other in space, on the run's least rim radius. It holds where
/// [`LINE_MERGE`] fails: on a small rim far from the origin a fraction of
/// a step is itself inside the read's rounding. How it was arrived at: a
/// power of two picked inside two bounds, not derived. Below, the window
/// where the read fails (1.5 allowances refuse, 2 mesh, measured); above,
/// a line standing that far off a rim's end folds only a face about that
/// thin (about 1.8e-12 m at unit scale, computed). 2¹⁰ leaves room above
/// the window for an edge meeting the end at a shallow angle; 16 in its
/// place passes everything measured. Neither constant reads ε.
pub(crate) const LINE_RESOLUTION: f64 = 1024.0;

/// A whole turn of the angle about a face's axis: every chart a run's
/// faces read is an angle's there (`geom_core::period::Period::angle`).
fn turn() -> f64 {
    geom_core::period::Period::<f64>::angle().length()
}

/// What the division reads of a run: the body, each face's lane and
/// domain, δ, and the faces `crate::tessellate`'s re-read raises.
pub(crate) struct Run<'r> {
    pub(crate) body: &'r Body<f64>,
    pub(crate) routes: &'r crate::tessellate::Routes,
    pub(crate) lifts: &'r Lifts<'r>,
    pub(crate) delta: f64,
    pub(crate) raised: &'r std::collections::HashSet<FaceKey>,
}

/// Each chart-lane face's domain (`trimmed::face_domain`), by key.
pub(crate) type Lifts<'a> = HashMap<FaceKey, &'a FaceLift<f64>>;

/// **A division point of a run**: the run, named by its least face
/// key, and the point's index `k` of the run's `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct DivisionPoint {
    pub(crate) run: FaceKey,
    pub(crate) k: usize,
}

/// The division points the clearance's means does not lay
/// (`trimmed`'s first attempt, `crates/mesh/README.md` `[mesh.sizing]`,
/// the clearance bullet).
pub(crate) type Declined = BTreeSet<DivisionPoint>;

/// **A face's chart against its run's angle**: `u = sign·θ + offset`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Map {
    sign: f64,
    offset: f64,
}

impl Map {
    fn u(self, theta: f64) -> f64 {
        self.sign * theta + self.offset
    }

    fn theta(self, u: f64) -> f64 {
        self.sign * (u - self.offset)
    }
}

/// **A rim** (module docs) as one face's chart holds it.
#[derive(Clone, Debug)]
struct Rim {
    face: FaceKey,
    edge: EdgeKey,
    /// The image's angle, `u = phase + rate·t`.
    phase: f64,
    rate: f64,
    /// The polygon's corners at the edge's `t₀` and `t₁` ends, in `u`
    /// (`trimmed::row_ends`).
    at: [f64; 2],
    radius: f64,
}

impl Rim {
    fn span(&self) -> (f64, f64) {
        (self.at[0].min(self.at[1]), self.at[0].max(self.at[1]))
    }

    fn t(&self, u: f64) -> f64 {
        (u - self.phase) / self.rate
    }
}

/// **A line of the run that is not a division point**: a rim's end, a
/// point a floor holds a rim to, or a point the lens cut adds to one.
#[derive(Clone, Copy, Debug)]
struct Fixed {
    /// Its angle in the run, in `[0, 2π)`.
    theta: f64,
    /// The face whose chart it was read in, and its `u` there, which
    /// that face's column takes bitwise.
    source: (FaceKey, f64),
    /// The rim edge it belongs to.
    owner: EdgeKey,
}

/// **One line of a run**, as every face of it reads it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    /// Its angle in the run.
    theta: f64,
    /// The face whose chart it stands at bitwise, and its `u` there.
    source: Option<(FaceKey, f64)>,
    /// The division point it is, `None` for a line of [`Fixed`] points.
    pub(crate) point: Option<DivisionPoint>,
    /// The rim edges whose own points stand on it.
    owners: Vec<EdgeKey>,
    /// For a division point: whether every rim that takes a chord point
    /// there keeps, without it, a piece within the sizing's bound on a
    /// rim piece (`sizing::turn_step` of `sizing::sagitta_step` at the
    /// rim's radius), and at least one rim takes one.
    pub(crate) declinable: bool,
}

/// One [`Line`] as a face's memo key reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineInputs {
    pub(crate) theta: f64,
    pub(crate) here: Option<f64>,
    pub(crate) point: bool,
    pub(crate) declinable: bool,
}

/// **What a face of a run reads of its division**: its map, the step,
/// the merge distance, the run's lines, and which of them each of its
/// rims takes a chord point at.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FaceDivision {
    /// The run, by its least face key.
    pub(crate) run: FaceKey,
    map: Map,
    /// The division's step, `2π/n`: the column step the clearance box
    /// reads on this axis (`trimmed::lay`).
    pub(crate) step: f64,
    /// Two positions in `u` this close are one line.
    pub(crate) merge: f64,
    pub(crate) lines: Vec<Line>,
    /// Each rim edge of this face, and the lines it takes a chord point
    /// at, by index into `lines`.
    pub(crate) carried: BTreeMap<EdgeKey, Vec<usize>>,
}

/// One column of a face's lattice: its `u`, and its line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Column {
    pub(crate) u: f64,
    pub(crate) line: usize,
}

impl FaceDivision {
    /// **The lattice's columns over the window `(u0, u1)`**, ascending:
    /// each line's copies inside it, a line read at its source face's
    /// `u` bitwise there. A copy within [`Self::merge`] of the window's
    /// end is that end, and is not laid.
    pub(crate) fn columns(&self, window: (f64, f64), face: FaceKey) -> Vec<Column> {
        copies(&self.lines, self.map, face, window, self.merge)
    }

    /// The chart's map, `(sign, offset)`.
    pub(crate) fn map(&self) -> (f64, f64) {
        (self.map.sign, self.map.offset)
    }

    /// The lines as face `face`'s memo key reads them
    /// (`crate::memo::FaceInputs`): no arena key, a source named only
    /// where it is this face.
    pub(crate) fn line_inputs(&self, face: FaceKey) -> Vec<LineInputs> {
        self.lines
            .iter()
            .map(|l| LineInputs {
                theta: l.theta,
                here: l.source.filter(|s| s.0 == face).map(|s| s.1),
                point: l.point.is_some(),
                declinable: l.declinable,
            })
            .collect()
    }

    /// Whether `u` stands on line `line`'s copy at `at`.
    pub(crate) fn on(&self, u: f64, at: f64) -> bool {
        (u - at).abs() <= self.merge
    }
}

/// **The division of every run of a body**, by face.
#[derive(Debug, Default)]
pub(crate) struct Division {
    faces: HashMap<FaceKey, FaceDivision>,
}

impl Division {
    /// Face `fk`'s, `None` for a face in no run.
    pub(crate) fn face(&self, fk: FaceKey) -> Option<&FaceDivision> {
        self.faces.get(&fk)
    }
}

/// **The division, then the lens cut, until the cut adds no point to a
/// rim** (module docs): the chains the chord pass mints, and the
/// division every face of a run reads. `base` is every edge's chain
/// before either ([`crate::chords::chains`]), and `floors` the counts its
/// floors hold edges to. A point the cut adds to a rim is a line as the
/// rim's ends are, so the division is laid again with it and the cut
/// read again on the new chains; a round that adds none ends it, and
/// past [`crate::lens::MAX_LENS_ROUNDS`] the first face still cut
/// refuses as the cut refuses. The bound is the cut's own budget, and no
/// row reaches it: each round lays every earlier point a line, so a lens
/// a cut point leaves is the cut's to clear in that round.
///
/// # Errors
///
/// The cut's and the readers' errors, as the tessellator names them.
pub(crate) fn lay<'a>(
    run: &Run<'_>,
    base: &HashMap<EdgeKey, Chain<'a>>,
    floors: &HashMap<EdgeKey, usize>,
    declined: &Declined,
) -> Result<(HashMap<EdgeKey, Chain<'a>>, Division), TessellateError> {
    let members = members(run)?;
    let mut cut: Vec<(EdgeKey, f64)> = Vec::new();
    for _ in 0..=crate::lens::MAX_LENS_ROUNDS {
        let mut chains = base.clone();
        let division = divide(run, &members, &mut chains, floors, declined, &cut)?;
        let before: BTreeMap<EdgeKey, Vec<f64>> = members
            .rims
            .iter()
            .map(|r| (r.edge, chains[&r.edge].ts().to_vec()))
            .collect();
        crate::lens::cut(
            run.body,
            run.routes,
            &mut chains,
            crate::lens::MAX_LENS_ROUNDS,
        )?;
        let mut added = Vec::new();
        for (&edge, ts) in &before {
            for &t in chains[&edge].ts() {
                if !ts.contains(&t) {
                    added.push((edge, t));
                }
            }
        }
        if added.is_empty() {
            return Ok((chains, division));
        }
        cut.extend(added);
    }
    let (edge, _) = cut[cut.len() - 1];
    let face = run
        .body
        .get_edge(edge)
        .and_then(|e| run.body.face_of_half_edge(e.he_plus))
        .ok_or(TessellateError::MissingEntity { what: "edge" })?;
    Err(TessellateError::ChordLensUncut { face, edge })
}

/// The faces of every run and their rims, in face-key order.
struct Members<'s> {
    rows: BTreeMap<FaceKey, AnalyticRow<'s>>,
    rims: Vec<Rim>,
    /// Each lattice face's vertices met at two `u` of its loops' corners,
    /// as the spans between them.
    repeated: BTreeMap<FaceKey, Vec<(f64, f64)>>,
}

/// **Every face that lays a lattice and its rims** (module docs).
fn members<'s>(run: &Run<'s>) -> Result<Members<'s>, TessellateError> {
    let body = run.body;
    let mut rows = BTreeMap::new();
    let mut rims = Vec::new();
    let mut repeated = BTreeMap::new();
    let mut faces: Vec<FaceKey> = body.faces().map(|(fk, _)| fk).collect();
    faces.sort();
    for fk in faces {
        let Some(&lift) = run.lifts.get(&fk) else {
            continue;
        };
        let surface = crate::tessellate::face_surface(body, fk)?;
        if !surface.angle_periods().is_some_and(|(u, _)| u.is_some()) {
            continue;
        }
        let Some(row) = crate::trimmed::lattice_row(body, fk, surface, lift, run.routes.band())
        else {
            continue;
        };
        let mut corners: BTreeMap<VertexKey, Vec<f64>> = BTreeMap::new();
        for l in crate::trimmed::every_loop(lift) {
            for (i, lifted) in l.rows().iter().enumerate() {
                let he = body
                    .get_half_edge(lifted.half_edge)
                    .ok_or(TessellateError::MissingEntity { what: "half-edge" })?;
                let edge = body
                    .get_edge(he.edge)
                    .ok_or(TessellateError::MissingEntity { what: "edge" })?;
                let forward = edge.he_plus == lifted.half_edge;
                let (entry, exit) = crate::trimmed::row_ends(l, i);
                let (v0, v1) = crate::chords::edge_ends(body, he.edge)?;
                let (first, last) = if forward { (v0, v1) } else { (v1, v0) };
                corners.entry(first).or_default().push(entry.x);
                corners.entry(last).or_default().push(exit.x);
                if let Some(rim) = rim_of(
                    body,
                    fk,
                    he.edge,
                    &lifted.pcurve,
                    forward,
                    (entry.x, exit.x),
                )? {
                    rims.push(rim);
                }
            }
        }
        let spans: Vec<(f64, f64)> = corners
            .values()
            .flat_map(|us| {
                us.iter().enumerate().flat_map(move |(i, &a)| {
                    us[i + 1..]
                        .iter()
                        .filter(move |&&b| a != b)
                        .map(move |&b| (a.min(b), a.max(b)))
                })
            })
            .collect();
        repeated.insert(fk, spans);
        rows.insert(fk, row);
    }
    Ok(Members {
        rows,
        rims,
        repeated,
    })
}

/// The rim edge `edge` is on face `fk` (module docs), or `None` where it
/// is not one.
fn rim_of(
    body: &Body<f64>,
    fk: FaceKey,
    edge: EdgeKey,
    image: &Pcurve<f64>,
    forward: bool,
    (entry, exit): (f64, f64),
) -> Result<Option<Rim>, TessellateError> {
    if !image
        .coordinate_line()
        .is_some_and(|held| held.line.axis == ChartAxis::V)
        || entry == exit
    {
        return Ok(None);
    }
    let Pcurve::Harmonic {
        u: Channel::Angle { phase, winding },
        ..
    } = *image
    else {
        return Ok(None);
    };
    let curve = crate::boundary::edge_curve(body, edge)?;
    let radius = match curve.carrier() {
        Curve3::Circle(..) => crate::chords::circle_radius(curve.carrier()),
        _ => return Ok(None),
    };
    if winding == 0 || radius.is_nan() || radius <= 0.0 {
        return Ok(None);
    }
    let at = if forward {
        [entry, exit]
    } else {
        [exit, entry]
    };
    Ok(Some(Rim {
        face: fk,
        edge,
        phase,
        rate: geom_brep::angle_rate(winding),
        at,
        radius,
    }))
}

/// One run: its faces with their maps, and its rims by index into
/// `Members::rims`.
struct RunOf {
    root: FaceKey,
    maps: BTreeMap<FaceKey, Map>,
    rims: Vec<usize>,
}

/// **The runs** (module docs): a walk from each least face key not yet
/// met, through the rims two lattice faces share, each face's map read
/// from the rim that first reaches it and checked against each other
/// rim that reaches it again.
fn runs(members: &Members<'_>) -> Vec<RunOf> {
    let mut by_face: BTreeMap<FaceKey, Vec<usize>> = BTreeMap::new();
    let mut by_edge: BTreeMap<EdgeKey, Vec<usize>> = BTreeMap::new();
    for (i, r) in members.rims.iter().enumerate() {
        by_face.entry(r.face).or_default().push(i);
        by_edge.entry(r.edge).or_default().push(i);
    }
    for v in by_face.values_mut().chain(by_edge.values_mut()) {
        v.sort_by_key(|&i| (members.rims[i].edge, members.rims[i].face));
    }
    let mut met: BTreeMap<FaceKey, Map> = BTreeMap::new();
    let mut out = Vec::new();
    for &root in by_face.keys() {
        if met.contains_key(&root) {
            continue;
        }
        let mut maps = BTreeMap::new();
        maps.insert(
            root,
            Map {
                sign: 1.0,
                offset: 0.0,
            },
        );
        let mut queue = std::collections::VecDeque::from([root]);
        while let Some(g) = queue.pop_front() {
            for &ia in &by_face[&g] {
                let a = &members.rims[ia];
                for &ib in &by_edge[&a.edge] {
                    let b = &members.rims[ib];
                    if b.face == g {
                        continue;
                    }
                    let ratio = b.rate / a.rate;
                    assert!(
                        ratio.abs() == 1.0,
                        "rim {:?}: faces {g:?} and {:?} wind its angle at rates {} and {}",
                        a.edge,
                        b.face,
                        a.rate,
                        b.rate
                    );
                    let ma = maps[&g];
                    let mb = Map {
                        sign: ratio * ma.sign,
                        offset: b.phase + ratio * (ma.offset - a.phase),
                    };
                    match maps.get(&b.face) {
                        Some(&had) => assert_route(had, mb, a, b),
                        None => {
                            maps.insert(b.face, mb);
                            queue.push_back(b.face);
                        }
                    }
                }
            }
        }
        let mut rims: Vec<usize> = maps
            .keys()
            .flat_map(|f| by_face[f].iter().copied())
            .collect();
        rims.sort_by_key(|&i| (members.rims[i].edge, members.rims[i].face));
        for (&f, &m) in &maps {
            met.insert(f, m);
        }
        out.push(RunOf { root, maps, rims });
    }
    out
}

/// **The route check**: a face reached through a second rim reads the
/// map it has, to a whole turn and the rounding of the two rims' phases.
fn assert_route(had: Map, again: Map, a: &Rim, b: &Rim) {
    let off = round_turn(had.offset, again.offset);
    let rounding = crate::validate::rounding_allowance(turn() + a.phase.abs() + b.phase.abs());
    assert!(
        had.sign == again.sign && off <= rounding,
        "face {:?} reached through rim {:?} reads the run's angle as {again:?}, \
         and as {had:?} through the rim that first reached it",
        b.face,
        a.edge
    );
}

/// **[`LINE_RESOLUTION`] rounding allowances, in angle**: at the run's
/// coordinate scale `scale` (the largest norm of its rims' points), on
/// its least rim radius `rho`, where an angle is the shortest length.
fn resolution(scale: f64, rho: f64) -> f64 {
    LINE_RESOLUTION * crate::validate::rounding_allowance(scale) / rho
}

/// The distance between two angles round the turn.
fn round_turn(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(turn());
    d.min(turn() - d)
}

/// **One run's division**, laid into `chains`: the count, the fixed
/// lines and their merge, the division points laid, each rim's chord
/// points, and each face's reading of it.
fn divide(
    run: &Run<'_>,
    members: &Members<'_>,
    chains: &mut HashMap<EdgeKey, Chain<'_>>,
    floors: &HashMap<EdgeKey, usize>,
    declined: &Declined,
    cut: &[(EdgeKey, f64)],
) -> Result<Division, TessellateError> {
    let mut division = Division::default();
    for r in runs(members) {
        lay_run(
            run,
            members,
            &r,
            chains,
            floors,
            declined,
            cut,
            &mut division,
        )?;
    }
    Ok(division)
}

/// The count every face and rim of run `r` asks over a turn (module
/// docs).
fn asked(run: &Run<'_>, members: &Members<'_>, r: &RunOf) -> Result<usize, TessellateError> {
    let body = run.body;
    let mut n = 1;
    for f in r.maps.keys() {
        let row = &members.rows[f];
        let (hu, _) = crate::trimmed::arm_steps(row, run.delta);
        n = n.max(row.axis_count(ChartAxis::U, turn(), hu)?);
    }
    let mut seen = BTreeSet::new();
    for &i in &r.rims {
        let rim = &members.rims[i];
        if !seen.insert(rim.edge) {
            continue;
        }
        n = n.max(crate::sizing::turn_count(
            turn(),
            crate::sizing::sagitta_step(run.delta, rim.radius),
        )?);
        // A face beside the rim that chords its boundary to a lattice
        // and lays none here (a walked cone): its lattice's ask on the
        // rim is the rim's.
        let e = body
            .get_edge(rim.edge)
            .ok_or(TessellateError::MissingEntity { what: "edge" })?;
        for he in [e.he_plus, e.he_minus] {
            let Some(h) = body.face_of_half_edge(he) else {
                continue;
            };
            if members.rows.contains_key(&h) || run.lifts.get(&h).is_none() {
                continue;
            }
            let surface = crate::tessellate::face_surface(body, h)?;
            if let Ok(row) = AnalyticRow::of(body, h, surface)
                && row.chorded_to_lattice()
            {
                let (hu, _) = crate::trimmed::arm_steps(&row, run.delta);
                n = n.max(row.axis_count(ChartAxis::U, turn(), hu)?);
            }
        }
    }
    Ok(n)
}

/// A run's lines at one count: its fixed points clustered, and its
/// division points laid.
struct Lines {
    step: f64,
    merge: f64,
    lines: Vec<Line>,
}

/// **The fixed points clustered and the division laid** at count `n`
/// (module docs): the clusters read from just past the widest gap round
/// the turn, each one line at its first member; a division point within
/// the merge of any member of one not laid, nor one `declined`.
fn lines_at(
    n: usize,
    resolution: f64,
    fixed: &[Fixed],
    root: FaceKey,
    declined: &Declined,
) -> Lines {
    #[allow(clippy::cast_precision_loss)]
    let step = turn() / n as f64;
    let merge = (LINE_MERGE * step).max(resolution);
    let mut ms: Vec<Fixed> = fixed.to_vec();
    ms.sort_by(|a, b| {
        a.theta
            .total_cmp(&b.theta)
            .then(a.owner.cmp(&b.owner))
            .then(a.source.0.cmp(&b.source.0))
    });
    // Read the turn from just past its widest gap, the least angle on a
    // tie, so no cluster straddles where the reading starts.
    let start = (0..ms.len())
        .map(|k| {
            let next = (k + 1) % ms.len();
            let gap = (ms[next].theta - ms[k].theta).rem_euclid(turn());
            let gap = if ms.len() == 1 { turn() } else { gap };
            (gap, next)
        })
        .fold(None, |best: Option<(f64, usize)>, (gap, next)| match best {
            Some((g, _)) if g >= gap => best,
            _ => Some((gap, next)),
        })
        .map_or(0, |(_, next)| next);
    ms.rotate_left(start);
    let unwrapped: Vec<f64> = {
        let mut out = Vec::with_capacity(ms.len());
        for m in &ms {
            let mut t = m.theta;
            if let Some(&prev) = out.last()
                && t < prev
            {
                t += turn();
            }
            out.push(t);
        }
        out
    };
    let mut lines = Vec::new();
    let mut i = 0;
    while i < ms.len() {
        let mut j = i;
        while j + 1 < ms.len() && unwrapped[j + 1] - unwrapped[i] <= merge {
            j += 1;
        }
        let mut owners: Vec<EdgeKey> = ms[i..=j].iter().map(|m| m.owner).collect();
        owners.sort();
        owners.dedup();
        lines.push(Line {
            theta: ms[i].theta,
            source: Some(ms[i].source),
            point: None,
            owners,
            declinable: false,
        });
        i = j + 1;
    }
    for k in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let theta = turn() * (k as f64 / n as f64);
        let point = DivisionPoint { run: root, k };
        if declined.contains(&point) || ms.iter().any(|m| round_turn(m.theta, theta) <= merge) {
            continue;
        }
        lines.push(Line {
            theta,
            source: None,
            point: Some(point),
            owners: Vec::new(),
            declinable: false,
        });
    }
    lines.sort_by(|a, b| a.theta.total_cmp(&b.theta));
    Lines { step, merge, lines }
}

/// Run `r`'s rim ends, and each point a floor or the cut adds to one of
/// its rims, as fixed lines.
fn fixed_of(
    members: &Members<'_>,
    r: &RunOf,
    home: &BTreeMap<EdgeKey, usize>,
    own: &BTreeMap<EdgeKey, Vec<f64>>,
) -> Vec<Fixed> {
    let mut out = Vec::new();
    for &i in &r.rims {
        let rim = &members.rims[i];
        let map = r.maps[&rim.face];
        for &u in &rim.at {
            out.push(Fixed {
                theta: map.theta(u).rem_euclid(turn()),
                source: (rim.face, u),
                owner: rim.edge,
            });
        }
    }
    for (&edge, ts) in own {
        let rim = &members.rims[home[&edge]];
        let map = r.maps[&rim.face];
        for &t in ts {
            let u = rim.phase + rim.rate * t;
            out.push(Fixed {
                theta: map.theta(u).rem_euclid(turn()),
                source: (rim.face, u),
                owner: edge,
            });
        }
    }
    out
}

/// **Each copy of `lines` in face chart `map` inside the window
/// `(u0, u1)`**, ascending: a line read at its source face's `u` bitwise
/// there, and a copy within `merge` of the window's end not read, that
/// end being the line there.
fn copies(
    lines: &[Line],
    map: Map,
    face: FaceKey,
    (u0, u1): (f64, f64),
    merge: f64,
) -> Vec<Column> {
    let (t0, t1) = {
        let (a, b) = (map.theta(u0), map.theta(u1));
        (a.min(b), a.max(b))
    };
    let mut out = Vec::new();
    for (line, l) in lines.iter().enumerate() {
        #[allow(clippy::cast_possible_truncation)]
        let (m0, m1) = (
            ((t0 - l.theta) / turn()).floor() as i64,
            ((t1 - l.theta) / turn()).ceil() as i64,
        );
        for m in m0..=m1 {
            #[allow(clippy::cast_precision_loss)]
            let mut u = map.u(l.theta + turn() * m as f64);
            if let Some((f, at)) = l.source
                && f == face
                && (u - at).abs() < turn() / 2.0
            {
                u = at;
            }
            if u > u0 + merge && u < u1 - merge {
                out.push(Column { u, line });
            }
        }
    }
    out.sort_by(|a, b| a.u.total_cmp(&b.u));
    out
}

/// Each copy of `lines` strictly inside the span `(lo, hi)` of face
/// chart `map`, by line index and `u` ([`copies`], nothing merged into
/// the span's ends).
fn inside(lines: &[Line], map: Map, face: FaceKey, span: (f64, f64)) -> Vec<(usize, f64)> {
    copies(lines, map, face, span, 0.0)
        .into_iter()
        .map(|c| (c.line, c.u))
        .collect()
}

/// **Run `r`'s division, laid** (module docs) into `chains` and
/// `division`.
#[allow(clippy::too_many_arguments)] // one run's inputs and its two outputs
fn lay_run(
    run: &Run<'_>,
    members: &Members<'_>,
    r: &RunOf,
    chains: &mut HashMap<EdgeKey, Chain<'_>>,
    floors: &HashMap<EdgeKey, usize>,
    declined: &Declined,
    cut: &[(EdgeKey, f64)],
    division: &mut Division,
) -> Result<(), TessellateError> {
    // Each rim edge's home: its least face of the run, whose chart its
    // chord parameters are read in.
    let mut home: BTreeMap<EdgeKey, usize> = BTreeMap::new();
    for &i in &r.rims {
        home.entry(members.rims[i].edge).or_insert(i);
    }
    let (mut scale, mut rho) = (0.0f64, f64::INFINITY);
    for &edge in home.keys() {
        for p in chains[&edge].points() {
            scale = scale.max((*p - Point3::origin()).norm());
        }
        rho = rho.min(members.rims[home[&edge]].radius);
    }
    let resolution = resolution(scale, rho);
    let mut own: BTreeMap<EdgeKey, Vec<f64>> = BTreeMap::new();
    for &(edge, t) in cut {
        if home.contains_key(&edge) {
            own.entry(edge).or_default().push(t);
        }
    }
    // A run holding a face the re-read raises is divided one step finer
    // than the count its reading settled at (`crate::tessellate`'s
    // re-read), every face and rim of it together: one chord more on a
    // rim alone would stand a chord point between two of its run's lines.
    let mut raised = r.maps.keys().any(|f| run.raised.contains(f));
    for &edge in home.keys() {
        raised |= crate::chords::edge_holders(run.body, edge)?
            .iter()
            .any(|f| run.raised.contains(f));
    }
    let unfloored = own.clone();
    let start = asked(run, members, r)?;
    let settled = settle(
        members, r, chains, floors, declined, resolution, &home, &mut own, start,
    )?;
    let (_, laid) = if raised {
        own = unfloored;
        settle(
            members,
            r,
            chains,
            floors,
            declined,
            resolution,
            &home,
            &mut own,
            settled.0 + 1,
        )?
    } else {
        settled
    };
    let Lines {
        step,
        merge,
        mut lines,
    } = laid;
    // Each rim edge's chord points: the lines inside its arc but those it
    // owns a member of, and its own points.
    let mut taken: BTreeMap<EdgeKey, Vec<(usize, f64)>> = BTreeMap::new();
    for (&edge, &i) in &home {
        let rim = &members.rims[i];
        let mut at: Vec<(usize, f64)> = inside(&lines, r.maps[&rim.face], rim.face, rim.span())
            .into_iter()
            .filter(|&(l, _)| !lines[l].owners.contains(&edge))
            .collect();
        let mut ts: Vec<f64> = at.iter().map(|&(_, u)| rim.t(u)).collect();
        if let Some(mine) = own.get(&edge) {
            ts.extend(mine.iter().copied());
            let map = r.maps[&rim.face];
            for &t in mine {
                let u = rim.phase + rim.rate * t;
                let theta = map.theta(u).rem_euclid(turn());
                if let Some(l) = lines
                    .iter()
                    .position(|l| l.owners.contains(&edge) && round_turn(l.theta, theta) <= merge)
                {
                    at.push((l, u));
                }
            }
        }
        let chain = &chains[&edge];
        let ascending = chain.ts()[chain.ts().len() - 1] > chain.ts()[0];
        ts.sort_by(|a, b| {
            if ascending {
                a.total_cmp(b)
            } else {
                b.total_cmp(a)
            }
        });
        ts.dedup_by(|a, b| a.to_bits() == b.to_bits());
        let new = chain.at(ts);
        chains.insert(edge, new);
        at.sort_by(|a, b| a.1.total_cmp(&b.1));
        taken.insert(edge, at);
    }
    // Which division points can be declined: every rim taking one keeps a
    // piece within the sizing's bound without it.
    for (l, line) in lines.iter_mut().enumerate() {
        if line.point.is_none() {
            continue;
        }
        let mut carriers = 0;
        let mut within = true;
        for (&edge, at) in &taken {
            let Some(j) = at.iter().position(|&(k, _)| k == l) else {
                continue;
            };
            carriers += 1;
            let rim = &members.rims[home[&edge]];
            let (lo, hi) = rim.span();
            let prev = if j == 0 { lo } else { at[j - 1].1 };
            let next = at.get(j + 1).map_or(hi, |&(_, u)| u);
            let step = crate::sizing::turn_step(crate::sizing::sagitta_step(run.delta, rim.radius));
            // A raised run's rim keeps its piece within one chord more
            // than its own count, as the re-read raises an edge.
            #[allow(clippy::cast_precision_loss)]
            let bound = if raised {
                turn() / (crate::sizing::ceil_count(turn(), step)? + 1) as f64
            } else {
                step
            };
            within &= next - prev <= bound;
        }
        line.declinable = carriers > 0 && within;
    }
    for (&f, &map) in &r.maps {
        let mut carried = BTreeMap::new();
        for &i in &r.rims {
            let rim = &members.rims[i];
            if rim.face != f {
                continue;
            }
            let mut ls: Vec<usize> = taken[&rim.edge].iter().map(|&(l, _)| l).collect();
            ls.sort_unstable();
            ls.dedup();
            carried.insert(rim.edge, ls);
        }
        division.faces.insert(
            f,
            FaceDivision {
                run: r.root,
                map,
                step,
                merge,
                lines: lines.clone(),
                carried,
            },
        );
    }
    Ok(())
}

/// **A run's lines settled from count `n`**: laid at `n`, a floor that
/// holds a rim to more chords than they give it taking its own points as
/// lines (into `own`), and the count raised while a vertex's two copies
/// hold one line alone between them; with the count they settled at.
#[allow(clippy::too_many_arguments)] // the run's readings, and the count it starts from
fn settle(
    members: &Members<'_>,
    r: &RunOf,
    chains: &HashMap<EdgeKey, Chain<'_>>,
    floors: &HashMap<EdgeKey, usize>,
    declined: &Declined,
    resolution: f64,
    home: &BTreeMap<EdgeKey, usize>,
    own: &mut BTreeMap<EdgeKey, Vec<f64>>,
    mut n: usize,
) -> Result<(usize, Lines), TessellateError> {
    loop {
        let mut lines = lines_at(
            n,
            resolution,
            &fixed_of(members, r, home, own),
            r.root,
            declined,
        );
        // A floor that holds a rim to more chords than the division gives
        // it: its own points, lines as its ends are.
        let mut floored = false;
        for (&edge, &i) in home {
            let Some(&floor) = floors.get(&edge) else {
                continue;
            };
            if own.get(&edge).is_some_and(|ts| ts.len() + 1 >= floor) {
                continue;
            }
            let rim = &members.rims[i];
            let gives = 1 + inside(&lines.lines, r.maps[&rim.face], rim.face, rim.span()).len();
            if gives < floor {
                let ts = chains[&edge].ts();
                own.entry(edge)
                    .or_default()
                    .extend(ts[1..ts.len() - 1].iter().copied());
                floored = true;
            }
        }
        if floored {
            lines = lines_at(
                n,
                resolution,
                &fixed_of(members, r, home, own),
                r.root,
                declined,
            );
        }
        // `repeat_columns`' shape: a vertex seen at two `u` with exactly
        // one line strictly between them raises the run's count where a
        // count can clear it: where the two `u` are more than the merge
        // apart (closer, they are one line), that line is a division point
        // other than the run's first (which every count lays at the same
        // angle), and the step is still past half the span (under it,
        // every span holds two division points but where a fixed line
        // merges them away).
        let one_between = r.maps.iter().any(|(f, &map)| {
            members.repeated[f].iter().any(|&(lo, hi)| {
                hi - lo > lines.merge
                    && lines.step > (hi - lo) / 2.0
                    && matches!(
                        inside(&lines.lines, map, *f, (lo, hi))[..],
                        [(l, _)] if lines.lines[l].point.is_some_and(|p| p.k != 0)
                    )
            })
        });
        if !one_between {
            return Ok((n, lines));
        }
        #[allow(clippy::cast_precision_loss)]
        let next = (n + 1) as f64;
        n = crate::sizing::ceil_count(next, 1.0)?;
    }
}

#[cfg(test)]
pub(crate) mod tests;
