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
//!   here because a count belongs to the run). A run holding a face the
//!   re-read raises (`crate::tessellate`) is laid again from one more than
//!   the count it settled at.
//! - **The lines that are not division points** ([`Fixed`]): each rim's
//!   ends, each point a floor holds a rim to past what the division gives
//!   it, and each point the lens cut adds to a rim. Lines within
//!   [`LINE_MERGE`] of the step, or [`LINE_RESOLUTION`] rounding
//!   allowances in space, of one of them are one line, and so is a chain
//!   of them each that close to the next; the line stands at the least
//!   rim end among them in `θ` (read from just past the turn's widest
//!   gap), or at the least of them where none is an end; a division point
//!   that close to any of them is not laid.
//! - **A rim's chord points** are the lines inside its arc, but at a line
//!   whose members it owns one of, where its own point serves.
//! - **The lattice's columns** on each face are the run's lines in its
//!   chart ([`FaceDivision::columns`]).
//! - **A division point the clearance's means may decline**
//!   ([`Line::declinable`]): every rim that takes it keeps, without it, a
//!   piece within the sizing's bound on a rim piece (in a raised run, one
//!   chord finer than the rim's own count). The laying that applies the
//!   declines reads every rim piece they leave, and where one passes the
//!   bound the declined points in it stand; a decline names its count, and
//!   drops nothing at another.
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
/// place passes everything measured. Neither constant reads ε. No row
/// re-takes the measured window: it was read on bodies with the merge
/// off, and the mesher holds no switch for that (`crates/mesh/README.md`,
/// the constants bullet).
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
/// key, and the point's index `k` of the run's count `n`. A point is one
/// angle, `2π·k/n`: a decline read at one count names no point at another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct DivisionPoint {
    pub(crate) run: FaceKey,
    pub(crate) n: usize,
    pub(crate) k: usize,
}

impl DivisionPoint {
    /// Its angle in the run.
    fn theta(self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let at = turn() * (self.k as f64 / self.n as f64);
        at
    }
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

    /// The line `u` stands on: its angle in `[0, 2π)`, the open end never
    /// read. An angle a hair under zero is the line at zero, where
    /// `rem_euclid` rounds it to `2π`, a second name for that line which
    /// [`lines_at`] reads as another one.
    fn line(self, u: f64) -> f64 {
        geom_core::period::Period::angle().at_or_above(self.theta(u), 0.0)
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
    /// Whether it is that rim's end (not a floor's or the cut's point).
    end: bool,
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
    /// Its fixed points: each one's rim, angle's bits, and whether it is
    /// that rim's end.
    members: Vec<(EdgeKey, u64, bool)>,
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
/// refuses as the cut refuses. The bound is the cut's own budget. No body
/// of the suites reaches it, and no row is built to (filed with the
/// bodies the unit's rows do not build): each round lays every earlier
/// point a line, so a lens a cut point leaves is the cut's to clear in
/// that round.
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
                    lifted.image.stored_form(),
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
    if crate::trimmed::held_axis(image) != Some(ChartAxis::V) || entry == exit {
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
        let rims: Vec<usize> = maps
            .keys()
            .flat_map(|f| by_face[f].iter().copied())
            .collect();
        // Faces ascending, each face's rims by (edge, face): each edge's
        // first entry is its least face's, its home (`lay_run`).
        for (&f, &m) in &maps {
            met.insert(f, m);
        }
        out.push(RunOf { root, maps, rims });
    }
    out
}

/// **The route check**: a face reached through a second rim reads the
/// map it has, to a whole turn and the rounding of the two rims' phases.
/// Valid input reaching it was probed with two faces of a run coaxial only
/// within ε (the torus ∪ ball less a box, the ball moved or the torus
/// tilted 0.3 and 0.9 of ε, at three ε): every body built meshes
/// (`tests::a_run_whose_faces_are_coaxial_only_within_eps_reaches_no_route_panic`).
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
/// the turn, a cluster being a chain of members each within the merge of
/// the one before it; each one line at its least rim end in that reading,
/// or its least member where it holds no end; a division point within the
/// merge of any member of one not laid, nor one `declined`.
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
        // A chain: each member within the merge of the one before it.
        let mut j = i;
        while j + 1 < ms.len() && unwrapped[j + 1] - unwrapped[j] <= merge {
            j += 1;
        }
        let mut owners: Vec<EdgeKey> = ms[i..=j].iter().map(|m| m.owner).collect();
        owners.sort();
        owners.dedup();
        // At its least end in the reading's order, else its least member.
        let at = &ms[(i..=j).find(|&k| ms[k].end).unwrap_or(i)];
        lines.push(Line {
            theta: at.theta,
            source: Some(at.source),
            point: None,
            owners,
            members: ms[i..=j]
                .iter()
                .map(|m| (m.owner, m.theta.to_bits(), m.end))
                .collect(),
            declinable: false,
        });
        i = j + 1;
    }
    for k in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let theta = turn() * (k as f64 / n as f64);
        let point = DivisionPoint { run: root, n, k };
        if declined.contains(&point) || ms.iter().any(|m| round_turn(m.theta, theta) <= merge) {
            continue;
        }
        lines.push(Line {
            theta,
            source: None,
            point: Some(point),
            owners: Vec::new(),
            members: Vec::new(),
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
                theta: map.line(u),
                source: (rim.face, u),
                owner: rim.edge,
                end: true,
            });
        }
    }
    for (&edge, ts) in own {
        let rim = &members.rims[home[&edge]];
        let map = r.maps[&rim.face];
        for &t in ts {
            let u = rim.phase + rim.rate * t;
            out.push(Fixed {
                theta: map.line(u),
                source: (rim.face, u),
                owner: edge,
                end: false,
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
    // The run's lines laid with the declined points absent, and each rim's
    // chord points on them; then, where a piece of a rim that spans a
    // declined point passes the bound (two neighbours declined, say), every
    // declined point in that piece stands again, and the run is laid again.
    // Points only come back, so this ends, and it reads no order.
    let start = asked(run, members, r)?;
    let unfloored = own.clone();
    let mut absent: Declined = declined
        .iter()
        .filter(|p| p.run == r.root)
        .copied()
        .collect();
    let (lines, step, merge, taken, points) = loop {
        own = unfloored.clone();
        let settled = settle(
            members, r, chains, floors, &absent, resolution, &home, &mut own, start,
        )?;
        let (n, laid) = if raised {
            own = unfloored.clone();
            settle(
                members,
                r,
                chains,
                floors,
                &absent,
                resolution,
                &home,
                &mut own,
                settled.0 + 1,
            )?
        } else {
            settled
        };
        let (taken, points) = rim_points(members, r, &home, &own, chains, &laid.lines)?;
        let mut stands = Declined::new();
        for (&edge, at) in &taken {
            let rim = &members.rims[home[&edge]];
            let map = r.maps[&rim.face];
            let (lo, hi) = rim.span();
            let bound = rim_bound(run, rim, raised)?;
            for p in absent.iter().filter(|p| p.n == n) {
                let u0 = map.u(p.theta());
                for m in -2i32..=2 {
                    let u = u0 + f64::from(m) * turn();
                    if !(lo < u && u < hi) {
                        continue;
                    }
                    let prev = at
                        .iter()
                        .map(|&(_, x)| x)
                        .filter(|&x| x < u)
                        .fold(lo, f64::max);
                    let next = at
                        .iter()
                        .map(|&(_, x)| x)
                        .filter(|&x| x > u)
                        .fold(hi, f64::min);
                    if next - prev > bound {
                        stands.insert(*p);
                    }
                }
            }
        }
        if stands.is_empty() {
            break (laid.lines, laid.step, laid.merge, taken, points);
        }
        absent.retain(|p| !stands.contains(p));
    };
    let mut lines = lines;
    for (edge, ts) in points {
        let new = chains[&edge].at(ts);
        chains.insert(edge, new);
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
            within &= next - prev <= rim_bound(run, rim, raised)?;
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

/// **The sizing's bound on a piece of `rim`** (`sizing::turn_step` of
/// `sizing::sagitta_step` at its radius); in a raised run, one chord finer
/// than the rim's own count a turn, as the re-read raises an edge.
fn rim_bound(run: &Run<'_>, rim: &Rim, raised: bool) -> Result<f64, TessellateError> {
    let step = crate::sizing::turn_step(crate::sizing::sagitta_step(run.delta, rim.radius));
    #[allow(clippy::cast_precision_loss)]
    let bound = if raised {
        turn() / (crate::sizing::ceil_count(turn(), step)? + 1) as f64
    } else {
        step
    };
    Ok(bound)
}

/// Each rim's chord points on run `r`'s `lines`: the lines inside its arc
/// but those it owns a member of, and its own points, one at each line
/// they stand on and none at a line that holds its end, which serves
/// there. By rim edge: the lines taken with their `u` on the rim's home
/// face, ascending, and the chord parameters in the chain's direction.
#[allow(clippy::type_complexity)]
fn rim_points(
    members: &Members<'_>,
    r: &RunOf,
    home: &BTreeMap<EdgeKey, usize>,
    own: &BTreeMap<EdgeKey, Vec<f64>>,
    chains: &HashMap<EdgeKey, Chain<'_>>,
    lines: &[Line],
) -> Result<
    (
        BTreeMap<EdgeKey, Vec<(usize, f64)>>,
        BTreeMap<EdgeKey, Vec<f64>>,
    ),
    TessellateError,
> {
    let mut taken = BTreeMap::new();
    let mut params = BTreeMap::new();
    for (&edge, &i) in home {
        let rim = &members.rims[i];
        let mut at: Vec<(usize, f64)> = inside(lines, r.maps[&rim.face], rim.face, rim.span())
            .into_iter()
            .filter(|&(l, _)| !lines[l].owners.contains(&edge))
            .collect();
        let mut ts: Vec<f64> = at.iter().map(|&(_, u)| rim.t(u)).collect();
        if let Some(mine) = own.get(&edge) {
            let map = r.maps[&rim.face];
            let mut mine = mine.clone();
            mine.sort_by(f64::total_cmp);
            for t in mine {
                let u = rim.phase + rim.rate * t;
                let theta = map.line(u);
                let l = lines
                    .iter()
                    .position(|l| l.members.contains(&(edge, theta.to_bits(), false)))
                    .ok_or(TessellateError::MissingEntity {
                        what: "the line a rim's own point stands on",
                    })?;
                let holds_end = lines[l].members.iter().any(|&(e, _, end)| e == edge && end);
                if holds_end || at.iter().any(|&(k, _)| k == l) {
                    continue;
                }
                ts.push(t);
                at.push((l, u));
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
        at.sort_by(|a, b| a.1.total_cmp(&b.1));
        taken.insert(edge, at);
        params.insert(edge, ts);
    }
    Ok((taken, params))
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
pub(crate) mod tests {
    //! Rows of the one division of the turn (`crate::division`).

    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::{Point2, Tol};
    use profile::RawLoop as _;
    use std::collections::HashSet;

    /// Whether the run's ε is too coarse for the boolean to cut a torus whose
    /// tube is a thousandth of its ring (it refuses the cut, a ring's homing
    /// undecided at ε 1e-6): the rows on those bodies stand down there.
    pub(crate) fn thin_tubes_unbuilt(what: &str) -> bool {
        let eps = Tol::witness().get().eps;
        let unbuilt = eps >= 1e-6;
        if unbuilt {
            test_utils::vacuity::stood_down(
                &format!("ε = {eps}"),
                &format!("the boolean does not cut a torus of tube 0.001 at this ε, so {what}"),
            );
        }
        unbuilt
    }

    /// The torus of ring 1 and tube `r` about `y` (its two halves meeting on
    /// the circles `y = ±r`, the rims), less the box `x ∈ (c, 2)`,
    /// `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
    pub(crate) fn torus_less(r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
        let tol = Tol::witness();
        let torus = sweep::test_support::revolved_about_y(
            vec![(Point2::new(1.0, -r), 1.0), (Point2::new(1.0, r), 1.0)],
            sweep::Revolution::Full,
            tol,
        );
        let torus = sweep::test_support::finished("the torus", torus, tol);
        let x = sweep::test_support::finished(
            "the box",
            sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
            tol,
        );
        let out = topo::boolean::subtract(&torus, &x, tol).unwrap();
        out.body().expect("a body is left").body.clone()
    }

    /// The torus of tube `r` made of four quarter-tubes (meeting on its rims
    /// `y = ±r` and on its equators), less the box `x ∈ (c, 2)`,
    /// `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
    pub(crate) fn quarter_torus_less(r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
        let tol = Tol::witness();
        let b4 = std::f64::consts::FRAC_PI_8.tan();
        let torus = sweep::test_support::revolved_about_y(
            vec![
                (Point2::new(1.0, -r), b4),
                (Point2::new(1.0 - r, 0.0), b4),
                (Point2::new(1.0, r), b4),
                (Point2::new(1.0 + r, 0.0), b4),
            ],
            sweep::Revolution::Full,
            tol,
        );
        let torus = sweep::test_support::finished("the torus", torus, tol);
        let x = sweep::test_support::finished(
            "the box",
            sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
            tol,
        );
        topo::boolean::subtract(&torus, &x, tol)
            .unwrap()
            .body()
            .expect("a body")
            .body
            .clone()
    }

    /// Twelve edge keys and six face keys of one body: names for lines'
    /// owners and sources in the unit rows.
    fn keys() -> (Vec<topo::EdgeKey>, Vec<topo::FaceKey>) {
        let brick: topo::Body<f64> =
            sweep::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        (
            brick.edges().map(|(k, _)| k).collect(),
            brick.faces().map(|(k, _)| k).collect(),
        )
    }

    /// A fixed line at `theta`, owned by edge `e` and read on face `f`.
    fn fixed(theta: f64, e: topo::EdgeKey, f: topo::FaceKey) -> super::Fixed {
        super::Fixed {
            theta,
            source: (f, theta),
            owner: e,
            end: true,
        }
    }

    /// **A line has one angle, in `[0, 2π)`.** A rim's end a rounding
    /// under zero in the run, as a chart whose phase is `sin 2π`'s
    /// rounding reads it, is the line at zero, and never one at `2π`; a
    /// turn over it is too. Every other angle is kept bit for bit.
    #[test]
    fn an_end_a_rounding_under_zero_is_the_line_at_zero() {
        let tau = std::f64::consts::TAU;
        let hair = 2.449_293_598_294_706_4e-16;
        for sign in [1.0, -1.0] {
            let map = super::Map {
                sign,
                offset: sign * hair,
            };
            for u in [0.0, tau, -tau] {
                assert_eq!(map.line(u), 0.0, "the end at {u}, wound {sign}");
            }
        }
        let map = super::Map {
            sign: 1.0,
            offset: 0.0,
        };
        for u in [hair, 1.0, 3.5, 5.0, tau.next_down()] {
            assert_eq!(map.line(u).to_bits(), u.to_bits(), "the end at {u}");
        }
    }

    /// The angles of `lines`' fixed lines and of its division points, each
    /// ascending.
    fn read(lines: &super::Lines) -> (Vec<f64>, Vec<usize>) {
        (
            lines
                .lines
                .iter()
                .filter(|l| l.point.is_none())
                .map(|l| l.theta)
                .collect(),
            lines
                .lines
                .iter()
                .filter_map(|l| l.point.map(|p| p.k))
                .collect(),
        )
    }

    /// **`LINE_MERGE`, both sides.** At eight points a turn and no rounding
    /// to speak of: two rims' ends within `LINE_MERGE` of a step are one
    /// line, at the lesser; a hair past it they are two. A division point
    /// within it of an end is not laid; a hair past it, it is.
    #[test]
    fn two_lines_within_line_merge_of_a_step_are_one_and_past_it_two() {
        let (e, f) = keys();
        let step = std::f64::consts::TAU / 8.0;
        let at = super::LINE_MERGE * step;
        let past = at * (1.0 + 1.0 / 64.0);
        let end = 1.0;
        let none = super::Declined::new();
        let one = super::lines_at(
            8,
            0.0,
            &[fixed(end, e[0], f[0]), fixed(end + at, e[1], f[1])],
            f[0],
            &none,
        );
        assert_eq!(
            read(&one).0,
            [end],
            "within LINE_MERGE of a step: one line, at the lesser"
        );
        let two = super::lines_at(
            8,
            0.0,
            &[fixed(end, e[0], f[0]), fixed(end + past, e[1], f[1])],
            f[0],
            &none,
        );
        assert_eq!(read(&two).0, [end, end + past], "past it: two lines");
        let k1 = step;
        let dropped = super::lines_at(8, 0.0, &[fixed(k1 - at, e[0], f[0])], f[0], &none);
        assert_eq!(
            read(&dropped).1,
            [0, 2, 3, 4, 5, 6, 7],
            "a division point within it of an end is not laid"
        );
        let laid = super::lines_at(8, 0.0, &[fixed(k1 - past, e[0], f[0])], f[0], &none);
        assert_eq!(
            read(&laid).1,
            [0, 1, 2, 3, 4, 5, 6, 7],
            "past it, it is laid"
        );
    }

    /// **`LINE_RESOLUTION`, both sides.** On a rim of radius 10⁻³ a
    /// million metres out, `LINE_RESOLUTION` rounding allowances are far
    /// more than `LINE_MERGE` of a step: two ends that far apart in space
    /// are one line, and a hair farther two.
    #[test]
    fn two_lines_within_line_resolution_allowances_in_space_are_one_and_past_it_two() {
        let (e, f) = keys();
        let resolution = super::resolution(1e6, 1e-3);
        let step = std::f64::consts::TAU / 8.0;
        assert!(
            resolution > 1e3 * super::LINE_MERGE * step,
            "the row reads the resolution, not the fraction: {resolution:e}"
        );
        assert_eq!(
            resolution,
            super::LINE_RESOLUTION * crate::validate::rounding_allowance(1e6) / 1e-3,
            "in angle on the least rim radius"
        );
        let none = super::Declined::new();
        let end = 1.0;
        let one = super::lines_at(
            8,
            resolution,
            &[fixed(end, e[0], f[0]), fixed(end + resolution, e[1], f[1])],
            f[0],
            &none,
        );
        assert_eq!(
            read(&one).0,
            [end],
            "within LINE_RESOLUTION allowances: one line"
        );
        let past = resolution * (1.0 + 1.0 / 64.0);
        let two = super::lines_at(
            8,
            resolution,
            &[fixed(end, e[0], f[0]), fixed(end + past, e[1], f[1])],
            f[0],
            &none,
        );
        assert_eq!(read(&two).0, [end, end + past], "past them: two lines");
    }

    /// **A cluster is read from past the widest gap**, so ends either side
    /// of the run's zero angle are one line, at the lesser in that reading:
    /// the one just below a whole turn.
    #[test]
    fn ends_either_side_of_the_turns_start_are_one_line_at_the_lesser_in_the_reading() {
        let (e, f) = keys();
        let tiny = 1e-9;
        let lines = super::lines_at(
            8,
            0.0,
            &[
                fixed(std::f64::consts::TAU - tiny, e[0], f[0]),
                fixed(tiny, e[1], f[1]),
                fixed(2.0, e[2], f[2]),
            ],
            f[0],
            &super::Declined::new(),
        );
        assert_eq!(
            read(&lines).0,
            [2.0, std::f64::consts::TAU - tiny],
            "two lines, one at 2π − 10⁻⁹"
        );
        let both = lines
            .lines
            .iter()
            .find(|l| l.theta == std::f64::consts::TAU - tiny)
            .unwrap();
        assert_eq!(both.owners.len(), 2, "owned by both rims");
        assert_eq!(
            read(&lines).1,
            [1, 2, 3, 4, 5, 6, 7],
            "the zero point is the merged line"
        );
    }

    /// **A declined division point is not laid**, and the run's others are.
    #[test]
    fn a_declined_division_point_is_laid_on_no_line() {
        let (_, f) = keys();
        let declined: super::Declined = [super::DivisionPoint {
            run: f[0],
            n: 8,
            k: 3,
        }]
        .into();
        let lines = super::lines_at(8, 0.0, &[], f[0], &declined);
        assert_eq!(read(&lines).1, [0, 1, 2, 4, 5, 6, 7]);
    }

    /// **The lines read no order of their points**: the same lines, bit for
    /// bit, from the fixed points met in every rotation and reversed.
    #[test]
    fn the_lines_read_no_order_of_their_points() {
        let (e, f) = keys();
        let step = std::f64::consts::TAU / 8.0;
        let pts: Vec<super::Fixed> = [
            0.3,
            0.3 + 0.5 * super::LINE_MERGE * step,
            2.0,
            step,
            6.0,
            6.2,
        ]
        .iter()
        .enumerate()
        .map(|(i, &t)| fixed(t, e[i], f[i % f.len()]))
        .collect();
        let none = super::Declined::new();
        let first = super::lines_at(8, 0.0, &pts, f[0], &none).lines;
        for k in 0..pts.len() {
            let mut turned = pts.clone();
            turned.rotate_left(k);
            assert_eq!(
                super::lines_at(8, 0.0, &turned, f[0], &none).lines,
                first,
                "rotated by {k}"
            );
            turned.reverse();
            assert_eq!(
                super::lines_at(8, 0.0, &turned, f[0], &none).lines,
                first,
                "rotated by {k}, reversed"
            );
        }
    }

    /// What one chord pass lays on `body` at `delta`, the members of its runs
    /// handed to the division after `turn` (which may reorder them): every
    /// edge's chord parameters by bits, and the division.
    fn laid_with(
        body: &topo::Body<f64>,
        delta: f64,
        turn: impl Fn(&mut super::Members<'_>),
    ) -> (
        std::collections::BTreeMap<topo::EdgeKey, Vec<u64>>,
        super::Division,
    ) {
        laid_with_cut(body, delta, turn, &[])
    }

    /// [`laid_with`], the points `cut` handed to the division as the lens
    /// cut's (an edge and its parameter each).
    fn laid_with_cut(
        body: &topo::Body<f64>,
        delta: f64,
        turn: impl Fn(&mut super::Members<'_>),
        cut: &[(topo::EdgeKey, f64)],
    ) -> (
        std::collections::BTreeMap<topo::EdgeKey, Vec<u64>>,
        super::Division,
    ) {
        laid_declining(body, delta, turn, cut, &super::Declined::new())
    }

    /// The division of `body` at `delta` with the points `declined` not
    /// laid, for rows outside this module.
    pub(crate) fn declining(
        body: &topo::Body<f64>,
        delta: f64,
        declined: &super::Declined,
    ) -> super::Division {
        laid_declining(body, delta, |_| {}, &[], declined).1
    }

    /// [`laid_with_cut`], the division points `declined` not laid.
    fn laid_declining(
        body: &topo::Body<f64>,
        delta: f64,
        turn: impl Fn(&mut super::Members<'_>),
        cut: &[(topo::EdgeKey, f64)],
        declined: &super::Declined,
    ) -> (
        std::collections::BTreeMap<topo::EdgeKey, Vec<u64>>,
        super::Division,
    ) {
        let mut positions = Vec::new();
        let mut vids = std::collections::HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(body);
        let (chains, floors) = crate::chords::chains(
            body,
            delta,
            &HashSet::new(),
            &routes,
            &vids,
            &positions,
            &mut bounds,
        )
        .unwrap();
        let domains: Vec<(topo::FaceKey, topo::pcurves::FaceLift<f64>)> = body
            .faces()
            .filter(|&(fk, _)| {
                matches!(routes.lane(fk), Ok(Some(crate::tessellate::Lane::Trimmed)))
            })
            .filter_map(|(fk, _)| {
                Some((
                    fk,
                    crate::trimmed::face_domain(body, fk, routes.band()).ok()?,
                ))
            })
            .collect();
        let lifts: super::Lifts<'_> = domains.iter().map(|(fk, l)| (*fk, l)).collect();
        let run = super::Run {
            body,
            routes: &routes,
            lifts: &lifts,
            delta,
            raised: &HashSet::new(),
        };
        let mut members = super::members(&run).unwrap();
        turn(&mut members);
        let mut chains = chains.clone();
        let division = super::divide(&run, &members, &mut chains, &floors, declined, cut).unwrap();
        let ts = chains
            .iter()
            .map(|(&ek, c)| (ek, c.ts().iter().map(|t| t.to_bits()).collect()))
            .collect();
        (ts, division)
    }

    /// The full division, the lens cut included ([`super::lay`]), and the
    /// chains it leaves.
    fn laid(
        body: &topo::Body<f64>,
        delta: f64,
    ) -> (
        std::collections::BTreeMap<topo::EdgeKey, Vec<f64>>,
        super::Division,
    ) {
        let mut positions = Vec::new();
        let mut vids = std::collections::HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(body);
        let (pass, division) = crate::chords::tests::witness_chords(
            body,
            delta,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        (pass.params.into_iter().collect(), division)
    }

    /// **The division reads no order of faces or rims**: one-rim, two-rim and
    /// quarter-tube cells, and the worked case, laid from their rims met
    /// forward and reversed, give the same chord parameters and the same
    /// reading of the division on every face, bit for bit.
    #[test]
    fn the_division_reads_no_order() {
        use std::f64::consts::FRAC_PI_4;
        let mut bodies = vec![torus_less(0.1, 0.85, -2.0), torus_less(0.05, 0.8, 0.0)];
        if !thin_tubes_unbuilt("the worked case's order is not read") {
            bodies.push(torus_less(
                0.001,
                (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(),
                -2.0,
            ));
        }
        for (i, body) in bodies.iter().enumerate() {
            for delta in [1e9, 0.1] {
                let (ts, forward) = laid_with(body, delta, |_| {});
                let (ts_back, back) = laid_with(body, delta, |m| m.rims.reverse());
                assert_eq!(ts, ts_back, "body {i} at δ {delta}: the chords");
                for (fk, _) in body.faces() {
                    assert_eq!(
                        forward.face(fk),
                        back.face(fk),
                        "body {i} at δ {delta}: face {fk:?}"
                    );
                }
                assert!(
                    body.faces().any(|(fk, _)| forward.face(fk).is_some()),
                    "body {i}: a run"
                );
            }
        }
        // And the two-rim cell with one face's reading of a shared rim's
        // phase moved one ulp, inside the route check's rounding: the face's
        // two routes then read its map apart in the last bit, and the
        // division still reads the same from the rims met either way.
        let nudged = |m: &mut super::Members<'_>| {
            let last = m.rims.iter().map(|r| r.face).max().unwrap();
            let shared = |e: topo::EdgeKey| m.rims.iter().filter(|r| r.edge == e).count() == 2;
            let edge = m
                .rims
                .iter()
                .filter(|r| r.face == last && shared(r.edge))
                .map(|r| r.edge)
                .min()
                .unwrap();
            let rim = m
                .rims
                .iter_mut()
                .find(|r| r.face == last && r.edge == edge)
                .unwrap();
            rim.phase = f64::from_bits(rim.phase.to_bits() + 1);
        };
        for delta in [1e9, 0.1] {
            let (ts, forward) = laid_with(&bodies[1], delta, nudged);
            let (ts_back, back) = laid_with(&bodies[1], delta, |m| {
                nudged(m);
                m.rims.reverse();
            });
            assert_eq!(ts, ts_back, "nudged, δ {delta}: the chords");
            for (fk, _) in bodies[1].faces() {
                assert_eq!(
                    forward.face(fk),
                    back.face(fk),
                    "nudged, δ {delta}: face {fk:?}"
                );
            }
        }
    }

    /// **Each run is read from its least face key**, and a face its walk
    /// reaches through a second rim that reads the angle otherwise is a
    /// defect, asserted: the one-rim cell's two halves share both rims, and
    /// one rim's phase moved on the second half contradicts the other's.
    #[test]
    fn a_run_is_read_from_its_least_face_and_a_second_route_must_agree() {
        let body = torus_less(0.1, 0.85, -2.0);
        let (_, division) = laid_with(&body, 1e9, |_| {});
        let faces: Vec<topo::FaceKey> = body
            .faces()
            .map(|(fk, _)| fk)
            .filter(|&fk| division.face(fk).is_some())
            .collect();
        assert_eq!(faces.len(), 2, "the torus's two halves");
        let least = *faces.iter().min().unwrap();
        for &fk in &faces {
            assert_eq!(
                division.face(fk).unwrap().run,
                least,
                "{fk:?}: the run's name"
            );
        }
        let disagreeing = std::panic::catch_unwind(|| {
            laid_with(&body, 1e9, |m| {
                let second = m.rims.iter().map(|r| r.face).max().unwrap();
                let rim = m
                    .rims
                    .iter_mut()
                    .filter(|r| r.face == second)
                    .nth(1)
                    .unwrap();
                rim.phase += 0.1;
            })
        });
        let message = disagreeing
            .expect_err("a second route that disagrees panics")
            .downcast::<String>()
            .unwrap();
        assert!(message.contains("reads the run's angle as"), "{message}");
    }

    /// **An end line stands at its polygon corner's bits** on the face it
    /// is read in: each rim end inside its face's window is a column there
    /// bitwise, the corner `trimmed::row_ends` gives the polygon. On the
    /// two-rim cell the cut rim's ends stand inside the window the whole
    /// lower rim spans.
    #[test]
    fn an_end_line_is_its_polygon_corner_bitwise_on_its_own_face() {
        let body = torus_less(0.05, 0.8, 0.0);
        let (_, division) = laid_with(&body, 1e9, |_| {});
        let routes = crate::tessellate::Routes::witness(&body);
        let mut read = 0;
        for (fk, _) in body.faces() {
            let Some(d) = division.face(fk) else { continue };
            let lift = crate::trimmed::face_domain(&body, fk, routes.band()).unwrap();
            let corners: Vec<f64> = crate::trimmed::every_loop(&lift)
                .flat_map(|l| {
                    (0..l.rows().len()).flat_map(move |i| {
                        let (a, b) = crate::trimmed::row_ends(l, i);
                        [a.x, b.x]
                    })
                })
                .collect();
            let (lo, hi) = corners
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &u| {
                    (lo.min(u), hi.max(u))
                });
            let columns: Vec<u64> = d
                .columns((lo, hi), fk)
                .iter()
                .map(|c| c.u.to_bits())
                .collect();
            for l in &d.lines {
                if let Some((f, u)) = l.source
                    && f == fk
                    && u > lo + d.merge
                    && u < hi - d.merge
                {
                    assert!(
                        corners.iter().any(|c| c.to_bits() == u.to_bits()),
                        "a corner"
                    );
                    assert!(
                        columns.contains(&u.to_bits()),
                        "{fk:?}: the column at {u} is the corner's bits"
                    );
                    read += 1;
                }
            }
        }
        assert!(read > 0, "an end inside a window was read");
    }

    /// The ball of radius 1 about `y` less the box over `y > h`.
    fn ball_less_above(h: f64) -> topo::AtRestBody<f64> {
        let tol = Tol::witness();
        let ball = sweep::test_support::revolved_about_y(
            vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
            sweep::Revolution::Full,
            tol,
        );
        let ball = sweep::test_support::finished("the ball", ball, tol);
        let x = sweep::test_support::finished(
            "the box",
            sweep::test_support::brick::<f64>((-2.0, 2.0), (h, 2.0), (-2.0, 2.0), tol),
            tol,
        );
        topo::boolean::subtract(&ball, &x, tol)
            .unwrap()
            .body()
            .expect("a body")
            .body
            .clone()
    }

    /// **A planar cap asks nothing of its own**: a ball less the box above
    /// `y = 0.3`, whose plane cap shares the sphere face's rim. The run's
    /// count is the most the sphere's lattice and the rim's carrier ask over
    /// a turn, read here from the rule's own steps; the cap adds nothing.
    #[test]
    fn a_planar_cap_asks_nothing_of_the_division() {
        let body = ball_less_above(0.3);
        for delta in [1e9, 0.05, 0.01, 0.002] {
            let (_, division) = laid_with(&body, delta, |_| {});
            let (sphere, d) = body
                .faces()
                .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
                .expect("the sphere face is a run");
            let surface = body.face_surface(sphere).unwrap();
            let row = crate::chart_table::AnalyticRow::of(&body, sphere, surface).unwrap();
            let (hu, _) = crate::trimmed::arm_steps(&row, delta);
            let lattice = row
                .axis_count(geom_brep::ChartAxis::U, std::f64::consts::TAU, hu)
                .unwrap();
            let rim = crate::sizing::turn_count(
                std::f64::consts::TAU,
                crate::sizing::sagitta_step(delta, (1.0f64 - 0.09).sqrt()),
            )
            .unwrap();
            #[allow(clippy::cast_precision_loss)]
            let want = std::f64::consts::TAU / lattice.max(rim) as f64;
            assert_eq!(
                d.step, want,
                "δ {delta}: the sphere's and the rim's ask alone"
            );
        }
    }

    /// **A floor's points are lines** (the constructed floor case: no body
    /// of the suites holds a rim to more chords than the division gives it,
    /// so the floor is handed in). On the one-rim cell, its upper rim held to
    /// 40 chords at its own parameters, 40 being more than the division's
    /// pieces there: the rim keeps those points, each is a line of the run
    /// owned by it, both halves read it, and the lower rim takes a chord
    /// point at each inside its arc.
    #[test]
    fn a_rim_a_floor_holds_past_the_division_keeps_its_points_as_lines() {
        let body = torus_less(0.1, 0.85, -2.0);
        let (_, plain) = laid_with(&body, 1e9, |_| {});
        let mut positions = Vec::new();
        let mut vids = std::collections::HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(&body);
        let (mut chains, _) = crate::chords::chains(
            &body,
            1e9,
            &HashSet::new(),
            &routes,
            &vids,
            &positions,
            &mut bounds,
        )
        .unwrap();
        let domains: Vec<(topo::FaceKey, topo::pcurves::FaceLift<f64>)> = body
            .faces()
            .filter(|&(fk, _)| {
                matches!(routes.lane(fk), Ok(Some(crate::tessellate::Lane::Trimmed)))
            })
            .filter_map(|(fk, _)| {
                Some((
                    fk,
                    crate::trimmed::face_domain(&body, fk, routes.band()).ok()?,
                ))
            })
            .collect();
        let lifts: super::Lifts<'_> = domains.iter().map(|(fk, l)| (*fk, l)).collect();
        let run = super::Run {
            body: &body,
            routes: &routes,
            lifts: &lifts,
            delta: 1e9,
            raised: &HashSet::new(),
        };
        let members = super::members(&run).unwrap();
        let upper = members
            .rims
            .iter()
            .find(|r| {
                let p = chains[&r.edge].points()[0];
                p.y > 0.0
            })
            .unwrap()
            .edge;
        let (t0, t1) = {
            let ts = chains[&upper].ts();
            (ts[0], ts[ts.len() - 1])
        };
        #[allow(clippy::cast_precision_loss)]
        let own: Vec<f64> = (1..40)
            .map(|i| t0 + (t1 - t0) * (f64::from(i) / 40.0))
            .collect();
        let held = chains[&upper].at(own.iter().copied());
        chains.insert(upper, held);
        let floors: std::collections::HashMap<topo::EdgeKey, usize> = [(upper, 40)].into();
        let division = super::divide(
            &run,
            &members,
            &mut chains,
            &floors,
            &super::Declined::new(),
            &[],
        )
        .unwrap();
        for &t in &own {
            assert!(
                chains[&upper]
                    .ts()
                    .iter()
                    .any(|x| x.to_bits() == t.to_bits()),
                "the rim keeps its own point at {t}"
            );
        }
        let faces: Vec<topo::FaceKey> = body
            .faces()
            .map(|(fk, _)| fk)
            .filter(|&fk| division.face(fk).is_some())
            .collect();
        let d = division.face(faces[0]).unwrap();
        let owned = d
            .lines
            .iter()
            .filter(|l| l.point.is_none() && l.owners == [upper])
            .count();
        assert!(owned >= 39, "each of its points a line it owns: {owned}");
        assert_eq!(
            division.face(faces[1]).unwrap().lines,
            d.lines,
            "both halves read them"
        );
        let lower = members.rims.iter().find(|r| r.edge != upper).unwrap().edge;
        let before = plain.face(faces[0]).unwrap().carried[&lower].len();
        assert!(
            d.carried[&lower].len() >= before + 30,
            "the lower rim takes chord points at the floor's lines: {} against {before}",
            d.carried[&lower].len()
        );
    }

    /// **The lattice faces are the lane's own**: a walked cylinder and a cone
    /// walked to its apex lay none (`trimmed::lattice_row` answers `None`);
    /// a sphere face and a torus face lay one.
    #[test]
    fn a_face_is_in_a_run_where_its_lane_lays_a_lattice() {
        let tol = Tol::witness();
        let turned = |pts: Vec<(f64, f64, f64)>| {
            sweep::test_support::finished(
                "the turned body",
                sweep::test_support::revolved_about_y(
                    pts.into_iter()
                        .map(|(x, y, b)| (Point2::new(x, y), b))
                        .collect(),
                    sweep::Revolution::Full,
                    tol,
                ),
                tol,
            )
        };
        let routes_of = |b: &topo::Body<f64>| crate::tessellate::Routes::witness(b);
        let kinds = |body: &topo::AtRestBody<f64>| -> Vec<(&'static str, bool)> {
            let routes = routes_of(body);
            body.faces()
                .filter(|&(fk, _)| {
                    matches!(routes.lane(fk), Ok(Some(crate::tessellate::Lane::Trimmed)))
                })
                .filter_map(|(fk, _)| {
                    let lift = crate::trimmed::face_domain(body, fk, routes.band()).ok()?;
                    let surface = body.face_surface(fk).ok()?;
                    let kind = match surface {
                        geom::Surface::Cylinder { .. } => "cylinder",
                        geom::Surface::Cone { .. } => "cone",
                        geom::Surface::Sphere { .. } => "sphere",
                        geom::Surface::Spheroid { .. } => "spheroid",
                        geom::Surface::Torus { .. } => "torus",
                        _ => return None,
                    };
                    Some((
                        kind,
                        crate::trimmed::lattice_row(body, fk, surface, &lift, routes.band())
                            .is_some(),
                    ))
                })
                .collect()
        };
        let can = turned(vec![
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ]);
        assert_eq!(
            kinds(&can),
            [("cylinder", false)],
            "the walk takes a can's wall"
        );
        let cone = turned(vec![(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)]);
        assert_eq!(kinds(&cone), [("cone", false)], "and a cone's to its apex");
        assert_eq!(kinds(&ball_less_above(0.3)), [("sphere", true)]);
        let torus = torus_less(0.1, 0.85, -2.0);
        assert!(kinds(&torus).iter().all(|&(k, lays)| k == "torus" && lays));
    }

    /// `body` less the cube of side 0.004 centred at `c`.
    fn pocketed(body: &topo::AtRestBody<f64>, c: geom_core::Point3<f64>) -> topo::AtRestBody<f64> {
        let tol = Tol::witness();
        let h = 0.002;
        let x = sweep::test_support::finished(
            "the pocket",
            sweep::test_support::brick::<f64>(
                (c.x - h, c.x + h),
                (c.y - h, c.y + h),
                (c.z - h, c.z + h),
                tol,
            ),
            tol,
        );
        topo::boolean_op_with(
            topo::BooleanOp::Subtract,
            body,
            &x,
            topo::SweepStrategy::Realized,
            tol,
        )
        .unwrap_or_else(|e| panic!("the pocket at {c:?} subtracts: {e:?}"))
        .body()
        .expect("a body")
        .body
        .clone()
    }

    /// The middle of the first chord, at δ 1e9, of `body`'s rim on the circle
    /// of radius `rho` about `y` at height `y`, and that circle's point
    /// beyond it.
    fn first_chord(
        body: &topo::AtRestBody<f64>,
        y: f64,
        rho: f64,
    ) -> (geom_core::Point3<f64>, geom_core::Point3<f64>) {
        let mesh = crate::tessellate(body, 1e9, Tol::witness()).unwrap();
        let rim: Vec<geom_core::Point3<f64>> = mesh
            .boundaries
            .iter()
            .map(|b| {
                b.points
                    .iter()
                    .map(|&i| mesh.positions[i as usize])
                    .collect::<Vec<_>>()
            })
            .find(|pts| {
                pts.len() > 2
                    && pts
                        .iter()
                        .all(|p| (p.y - y).abs() < 1e-9 && (p.x.hypot(p.z) - rho).abs() < 1e-6)
            })
            .expect("the rim's polyline");
        let m = rim[0] + (rim[1] - rim[0]) * 0.5;
        let out = geom_core::Vec3::new(m.x, 0.0, m.z);
        (
            m,
            geom_core::Point3::new(0.0, y, 0.0) + out * (rho / out.norm()),
        )
    }

    /// The lines of a run's face that its rim `edge` owns past its ends:
    /// the points the lens cut added to it.
    fn cut_lines(d: &super::FaceDivision, edge: topo::EdgeKey, ends: &[f64]) -> Vec<usize> {
        (0..d.lines.len())
            .filter(|&l| {
                let line = &d.lines[l];
                line.point.is_none()
                    && line.owners == [edge]
                    && ends
                        .iter()
                        .all(|&e| super::round_turn(line.theta, e) > d.merge)
            })
            .collect()
    }

    /// **A point the lens cut adds to a rim is a line, as the rim's ends
    /// are**, on two bodies. The cone of base 0.5 and height 1.5 about `y`,
    /// less a pocket 0.005 up the slant from the middle of its rim's first
    /// chord: the pocket stands in that chord's lens, the cut adds the
    /// rim a point at its foot, and that point is a line of the cone face's
    /// run, a column of its lattice. The puck rounded by a quarter-torus, less
    /// a pocket in the lens of its top cap's rim chord beside the torus: the
    /// point the cut adds to that rim is a line of the torus face's run, and
    /// its other rim, which the cut does not touch, takes a chord point
    /// there. Both mesh closed.
    #[test]
    fn a_point_the_lens_cut_adds_to_a_rim_is_a_line_of_its_run() {
        let tol = Tol::witness();
        let turned = |pts: Vec<(f64, f64, f64)>| {
            sweep::test_support::finished(
                "the turned body",
                sweep::test_support::revolved_about_y(
                    pts.into_iter()
                        .map(|(x, y, b)| (Point2::new(x, y), b))
                        .collect(),
                    sweep::Revolution::Full,
                    tol,
                ),
                tol,
            )
        };
        // The cone, about an axis oblique to the pocket's faces so that they
        // cut it in ellipses.
        let k = 1.0 / 3f64.sqrt();
        let axis = geom_core::Vec3::new(k, k, k);
        let across = geom_core::Vec3::new(
            std::f64::consts::FRAC_1_SQRT_2,
            -std::f64::consts::FRAC_1_SQRT_2,
            0.0,
        );
        let frame = geom_core::RigidMotion::squared(
            geom_core::Point3::origin(),
            across.cross(axis),
            across,
        );
        let lp = profile::ProfileLoop::polygon(
            [(0.0, 0.0), (0.5, 0.0), (0.0, 1.5)].map(|(x, y)| Point2::new(x, y)),
        );
        let vp = profile::Profile::new(profile::SketchPlane::from_frame(frame), vec![lp])
            .validate(tol)
            .unwrap();
        let about = sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        };
        let cone = sweep::revolve(&vp, about, sweep::Revolution::Full, tol)
            .unwrap()
            .body;
        let cone = sweep::test_support::finished("the cone", cone, tol);
        let mesh = crate::tessellate(&cone, 1e9, tol).unwrap();
        let height = |p: geom_core::Point3<f64>| (p - geom_core::Point3::origin()).dot(axis);
        let rim: Vec<geom_core::Point3<f64>> = mesh
            .boundaries
            .iter()
            .map(|b| {
                b.points
                    .iter()
                    .map(|&i| mesh.positions[i as usize])
                    .collect::<Vec<_>>()
            })
            .find(|pts| pts.len() > 2 && pts.iter().all(|p| height(*p).abs() < 1e-9))
            .expect("the cone's rim");
        let m = rim[0] + (rim[1] - rim[0]) * 0.5;
        let out = m - (geom_core::Point3::origin() + axis * height(m));
        let on_rim = geom_core::Point3::origin() + axis * height(m) + out * (0.5 / out.norm());
        let apex = geom_core::Point3::origin() + axis * 1.5;
        let slant = (0.5f64 * 0.5 + 1.5 * 1.5).sqrt();
        let body = pocketed(&cone, on_rim + (apex - on_rim) * (0.005 / slant));
        let (_, division) = laid(&body, 1e9);
        let (fk, d) = body
            .faces()
            .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
            .expect("the pocketed cone face lays a lattice");
        let (&rim, _) = d.carried.iter().next().expect("its rim");
        // Its rim is a full circle, its one vertex at the run's first line.
        let cut = cut_lines(d, rim, &[d.lines[0].theta]);
        assert!(
            !cut.is_empty(),
            "the cut added the rim a point, a line of the run"
        );
        let columns = d.columns((-10.0, 10.0), fk);
        for &l in &cut {
            assert!(
                columns.iter().any(|c| c.line == l),
                "a column of the cone's lattice"
            );
        }
        crate::tessellate(&body, 1e9, tol).unwrap();
        // The puck.
        let round = std::f64::consts::FRAC_PI_8.tan();
        let puck = turned(vec![
            (0.0, 0.0, 0.0),
            (0.9, 0.0, round),
            (1.0, 0.1, 0.0),
            (1.0, 0.3, round),
            (0.9, 0.4, 0.0),
            (0.0, 0.4, 0.0),
        ]);
        let (m, on_rim) = first_chord(&puck, 0.4, 0.9);
        let body = pocketed(&puck, m + (on_rim - m) * 0.3);
        let (ts, division) = laid(&body, 1e9);
        let top = body
            .faces()
            .filter_map(|(fk, _)| division.face(fk))
            .find(|d| d.carried.len() == 2)
            .expect("the top torus face, with its two rims");
        let height = |edge: topo::EdgeKey| {
            crate::boundary::edge_curve(&body, edge)
                .unwrap()
                .carrier()
                .eval(ts[&edge][0])
                .y
        };
        let cap_rim = *top
            .carried
            .keys()
            .find(|&&e| (height(e) - 0.4).abs() < 1e-9)
            .unwrap();
        let (_, carried) = top.carried.iter().find(|(e, _)| **e != cap_rim).unwrap();
        // The rims' ends: each a full circle, its one vertex where the profile
        // turned from, both at the run's first line.
        let ends = [top.lines[0].theta];
        let cut = cut_lines(top, cap_rim, &ends);
        assert!(
            !cut.is_empty(),
            "the cut added the cap's rim a point, a line of the run"
        );
        for l in &cut {
            assert!(
                carried.contains(l),
                "the torus face's other rim takes a chord point there"
            );
        }
        crate::tessellate(&body, 1e9, tol).unwrap();
    }

    /// **The clearance's means declines a division point only where a
    /// first attempt folds beside a rim's end**, read from what the lane
    /// answers on each face of a run on its first meshing
    /// (`trimmed::tests::first_answers`). Over the fork's control runs
    /// (one-rim, two-rim and quarter-tube cells, each at δ 1e9, 1, 0.3, 0.2
    /// and 0.1), but the three whose booleans take seconds (tube 0.1 at
    /// 0.95, the quarter-tube cells of tube 0.05 at 0.9062 and 0.9238):
    /// every face places a patch and declines nothing. On the five cells
    /// that fold under the division alone, the run's faces decline two
    /// points between them, and the body meshes.
    ///
    /// *Breaks if* the means declines a point on a face whose first
    /// attempt holds no fold beside it (a control declines), or if it
    /// declines none where the first attempt folds (a cell's faces answer
    /// with no point).
    #[test]
    fn the_means_declines_only_where_a_first_attempt_folds_beside_a_rims_end() {
        use std::f64::consts::FRAC_PI_4;
        if thin_tubes_unbuilt(
            "nor some of the controls, and this row asserts NOTHING about the means here",
        ) {
            return;
        }
        let controls: Vec<(bool, f64, f64, f64)> = vec![
            (false, 0.1, 0.54, -2.0),
            (false, 0.1, 0.55, -2.0),
            (false, 0.1, 0.56, -2.0),
            (false, 0.1, 0.58, -2.0),
            (false, 0.1, 0.8, -2.0),
            (false, 0.1, 0.85, -2.0),
            (false, 0.05, 0.58, -2.0),
            (false, 0.05, 0.85, -2.0),
            (false, 0.02, 0.95, -2.0),
            (false, 0.1, 0.8, 0.0),
            (false, 0.1, 0.85, 0.0),
            (false, 0.05, 0.8, 0.0),
            (false, 0.05, 0.85, 0.0),
            (true, 0.05, 0.8798, 0.015),
            (true, 0.02, 0.9238, 0.006),
            (true, 0.02, 0.8798, 0.006),
            (true, 0.02, 0.9062, 0.006),
        ];
        for (quarters, r, c, ylo) in controls {
            let body = if quarters {
                quarter_torus_less(r, c, ylo)
            } else {
                torus_less(r, c, ylo)
            };
            for delta in [1e9, 1.0, 0.3, 0.2, 0.1] {
                for (fk, answer) in crate::trimmed::tests::first_answers(&body, delta) {
                    match answer {
                        Ok(points) => assert!(
                            points.is_empty(),
                            "r {r} c {c} δ {delta}: {fk:?} declines {points:?}"
                        ),
                        Err(e) => panic!("r {r} c {c} δ {delta}: {fk:?} refuses {e:?}"),
                    }
                }
            }
        }
        for (r, frac) in [
            (0.001, 0.0127),
            (0.001, 0.03),
            (0.001, 0.063),
            (0.01, 0.04),
            (0.01, 0.076),
        ] {
            let body = torus_less(r, (FRAC_PI_4 - frac * FRAC_PI_4).cos(), -2.0);
            let mut declined = std::collections::BTreeSet::new();
            for (_, answer) in crate::trimmed::tests::first_answers(&body, 1e9) {
                if let Ok(points) = answer {
                    declined.extend(points);
                }
            }
            assert_eq!(
                declined.len(),
                2,
                "tube {r}, {frac} of a step: its two points declined: {declined:?}"
            );
            crate::tessellate(&body, 1e9, Tol::witness()).unwrap();
        }
    }

    /// **No two chord points of a rim stand within the merge of each other**:
    /// every line is one, so a rim that owns a member of a line keeps its own
    /// point and takes none at the line. On the cells of the order row and
    /// the worked case, at a coarse and a fine δ, every rim's consecutive
    /// chord parameters (its angle at unit rate) stand more than the merge
    /// apart; and on a constructed case where a rim's own end is a member of a
    /// line inside its arc.
    #[test]
    fn a_rims_chord_points_stand_more_than_the_merge_apart() {
        use std::f64::consts::FRAC_PI_4;
        let mut bodies = vec![
            torus_less(0.1, 0.85, -2.0),
            torus_less(0.05, 0.8, 0.0),
            quarter_torus_less(0.05, 0.8798, 0.015),
            torus_less(0.1, 0.7071067811865493, -2.0),
        ];
        if !thin_tubes_unbuilt("the worked case's chord points are not read") {
            bodies.push(torus_less(
                0.001,
                (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(),
                -2.0,
            ));
        }
        // And the one-rim cell with one rim's end moved a quarter of the merge
        // below the other rim's end at the same angle: the two are one line, at
        // the moved end, inside the other rim's arc, which owns the line's other
        // member and so takes no point there.
        let moved = |m: &mut super::Members<'_>| {
            let rim = &mut m.rims[0];
            let upper = usize::from(rim.at[1] > rim.at[0]);
            rim.at[upper] -= 0.25 * super::LINE_MERGE * std::f64::consts::TAU / 8.0;
        };
        // And a chain on the two-rim cell, read from either side: the ended
        // rim's end `a`, a cut point `b` on the full-circle rim 0.6 of the
        // merge inside it, and a cut point `c` on the ended rim 1.2 of the
        // merge inside `a` — `a` within the merge of `b`, `b` of `c`, `a` not
        // of `c`. They are one line at `a`, so the full-circle rim, which
        // owns `b` and no end there, keeps `b` and takes no point at the line.
        let merge = super::LINE_MERGE * std::f64::consts::TAU / 8.0;
        let (full, ended, hi) = {
            let rims = std::cell::RefCell::new(None);
            laid_with(&bodies[1], 1e9, |m| {
                let face = m.rims[0].face;
                let on: Vec<&super::Rim> = m.rims.iter().filter(|r| r.face == face).collect();
                let twice = |e: topo::EdgeKey| m.rims.iter().filter(|r| r.edge == e).count() == 2;
                let full = on
                    .iter()
                    .find(|r| {
                        twice(r.edge) && (r.span().1 - r.span().0) > std::f64::consts::TAU - 1e-9
                    })
                    .unwrap();
                let ended = on
                    .iter()
                    .find(|r| twice(r.edge) && (r.span().1 - r.span().0) < 6.0)
                    .unwrap();
                assert!(full.rate == 1.0 && ended.rate == 1.0 && full.phase == ended.phase);
                *rims.borrow_mut() = Some((full.edge, ended.edge, (ended.span().1, ended.phase)));
            });
            rims.into_inner().unwrap()
        };
        let (end, phase) = hi;
        let c = [
            (full, end - 0.6 * merge - phase),
            (ended, end - 1.2 * merge - phase),
        ];
        let cases: Vec<(usize, &topo::AtRestBody<f64>, u8)> = bodies
            .iter()
            .enumerate()
            .map(|(i, b)| (i, b, 0))
            .chain([(0, &bodies[0], 1), (1, &bodies[1], 2)])
            .collect();
        for (i, body, case) in cases {
            for delta in [1e9, 0.1] {
                let (ts, division) = match case {
                    1 => laid_with(body, delta, moved),
                    2 => laid_with_cut(body, delta, |_| {}, &c),
                    _ => laid_with(body, delta, |_| {}),
                };
                let mut read = 0;
                for (fk, _) in body.faces() {
                    let Some(d) = division.face(fk) else { continue };
                    for edge in d.carried.keys() {
                        let t: Vec<f64> = ts[edge].iter().map(|&b| f64::from_bits(b)).collect();
                        for w in t.windows(2) {
                            assert!(
                                (w[1] - w[0]).abs() > d.merge,
                                "body {i} case {case} δ {delta}: rim {edge:?} has chord points {} apart, within the merge {}",
                                (w[1] - w[0]).abs(),
                                d.merge
                            );
                        }
                        read += 1;
                    }
                }
                assert!(read > 0, "body {i}: rims read");
                if case == 2 {
                    let t_c = c[1].1;
                    assert!(
                        ts[&ended]
                            .iter()
                            .all(|&b| (f64::from_bits(b) - t_c).abs() > 0.5 * merge),
                        "δ {delta}: the ended rim keeps no own point in the line its end serves"
                    );
                }
            }
        }
    }

    /// **A column within the merge of the window's end is that end**
    /// ([`super::FaceDivision::columns`]): a line half the merge inside the
    /// window's end is not laid, and one twice the merge inside is.
    #[test]
    fn a_line_within_the_merge_of_the_windows_end_is_not_laid() {
        let (_, f) = keys();
        let merge = 1e-6;
        let line = |theta: f64| super::Line {
            theta,
            source: None,
            point: None,
            owners: Vec::new(),
            members: Vec::new(),
            declinable: false,
        };
        let d = super::FaceDivision {
            run: f[0],
            map: super::Map {
                sign: 1.0,
                offset: 0.0,
            },
            step: 0.5,
            merge,
            lines: vec![line(1.0 + 0.5 * merge), line(1.5), line(2.0 - 2.0 * merge)],
            carried: std::collections::BTreeMap::new(),
        };
        let us: Vec<f64> = d.columns((1.0, 2.0), f[0]).iter().map(|c| c.u).collect();
        assert_eq!(us, [1.5, 2.0 - 2.0 * merge]);
    }

    /// **A face beside a rim that chords its boundary to a lattice and lays
    /// none asks the rim's count too**: a cone frustum walked between its
    /// rims, rounded at its top by a quarter-torus whose face lays a lattice.
    /// At δ 10⁻⁴ the cone's lattice asks more pieces a turn than the torus's
    /// lattice or either rim's carrier, and the torus's run is divided at the
    /// cone's count.
    #[test]
    fn a_walked_face_beside_a_rim_asks_the_rims_count() {
        let tol = Tol::witness();
        let round = std::f64::consts::FRAC_PI_8.tan();
        let body = sweep::test_support::finished(
            "the rounded frustum",
            sweep::test_support::revolved_about_y(
                vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(10.0, 0.0), 0.0),
                    (Point2::new(1.0, 50.0), round),
                    (Point2::new(0.8, 50.2), 0.0),
                    (Point2::new(0.0, 50.2), 0.0),
                ],
                sweep::Revolution::Full,
                tol,
            ),
            tol,
        );
        let delta = 1e-4;
        let (_, division) = laid_with(&body, delta, |_| {});
        let (torus, d) = body
            .faces()
            .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
            .expect("the torus face is a run");
        let ask = |fk: topo::FaceKey| {
            let surface = body.face_surface(fk).unwrap();
            let row = crate::chart_table::AnalyticRow::of(&body, fk, surface).unwrap();
            let (hu, _) = crate::trimmed::arm_steps(&row, delta);
            row.axis_count(geom_brep::ChartAxis::U, std::f64::consts::TAU, hu)
                .unwrap()
        };
        let cone = body
            .faces()
            .map(|(fk, _)| fk)
            .find(|&fk| matches!(body.face_surface(fk), Ok(geom::Surface::Cone { .. })))
            .unwrap();
        let rims = [1.0f64, 0.8].map(|rho| {
            crate::sizing::turn_count(
                std::f64::consts::TAU,
                crate::sizing::sagitta_step(delta, rho),
            )
            .unwrap()
        });
        let (cone_ask, torus_ask) = (ask(cone), ask(torus));
        assert!(
            cone_ask > torus_ask.max(rims[0]).max(rims[1]),
            "the cone asks the most: {cone_ask} against {torus_ask} and {rims:?}"
        );
        #[allow(clippy::cast_precision_loss)]
        let want = std::f64::consts::TAU / cone_ask as f64;
        assert_eq!(d.step, want, "the torus's run at the cone's count");
    }

    /// **A division point is declinable only where every rim that takes it
    /// keeps its pieces within the sizing's bound** (`Line::declinable`): at a
    /// coarse δ the bound is the angular cap, 9/8 of a step. With the rim's
    /// end 0.0127 of a step inside the point at 45° (the worked case) the
    /// piece left is inside it, and the point can be declined; with the end
    /// 0.2 of a step inside, the piece left, 1.2 steps, is past it, and the
    /// point cannot.
    #[test]
    fn a_division_point_is_declinable_only_within_the_sizings_bound() {
        use std::f64::consts::FRAC_PI_4;
        if thin_tubes_unbuilt("this row asserts NOTHING about the decline's bound here") {
            return;
        }
        let at_45 = |frac: f64| {
            let body = torus_less(0.001, (FRAC_PI_4 - frac * FRAC_PI_4).cos(), -2.0);
            let (_, division) = laid_with(&body, 1e9, |_| {});
            let d = body.faces().find_map(|(fk, _)| division.face(fk)).unwrap();
            assert_eq!(d.step, FRAC_PI_4, "eight a turn");
            d.lines
                .iter()
                .find(|l| l.point.is_some_and(|p| p.k == 1))
                .expect("the point at 45° is laid")
                .declinable
        };
        assert!(at_45(0.0127), "1.0127 steps left: within the cap");
        assert!(!at_45(0.2), "1.2 steps left: past it");
    }

    /// **In a raised run a division point is declinable only within one
    /// chord finer than the rim's own bound** (`crates/mesh/README.md`
    /// `[mesh.sizing]`, the clearance clause). The torus of tube 0.1 less
    /// the box from `x = cos 75°`, at δ 1e9, a face of its run raised: the
    /// run is divided nine a turn, and each rim's arc runs from its end at
    /// 75° past the point at 80°. Declining that point would leave a piece
    /// of 45° (from the end to the point at 120°): past the raised bound
    /// 2π/9 = 40°, inside the unraised one, the angular cap 9/8 of 45°.
    /// Unraised, the same body's points are declinable where the piece left
    /// is within the cap (the row above).
    ///
    /// *Breaks if* a raised run declines against the unraised bound.
    #[test]
    fn a_raised_run_declines_a_point_only_within_one_chord_finer_than_the_bound() {
        use std::f64::consts::{FRAC_PI_4, TAU};
        let end = 75f64.to_radians();
        let body = torus_less(0.1, end.cos(), -2.0);
        let (_, plain) = laid_raised(&body, 1e9, &HashSet::new());
        let f = *plain.faces.keys().min().unwrap();
        let (_, raised) = laid_raised(&body, 1e9, &HashSet::from([f]));
        let d = &raised.faces[&f];
        assert_eq!(d.step, TAU / 9.0, "nine a turn");
        let (cap, left) = (9.0 / 8.0 * FRAC_PI_4, 120f64.to_radians() - end);
        assert!(
            left > d.step && left < cap,
            "the piece left lies between the bounds"
        );
        let near: Vec<&super::Line> = d
            .lines
            .iter()
            .filter(|l| {
                l.point.is_some()
                    && [80f64, 280.0]
                        .iter()
                        .any(|a| super::round_turn(l.theta, a.to_radians()) < 1e-9)
            })
            .collect();
        assert_eq!(near.len(), 2, "the points at 80° and 280° are laid");
        for l in near {
            assert!(
                !l.declinable,
                "a piece of {left} left is past the raised bound {}",
                d.step
            );
        }
    }

    /// **The piece left is read with every decline applied**
    /// (`crates/mesh/README.md` `[mesh.sizing]`, the clearance bullet). The
    /// torus of tube 0.1 less the box from `x = cos 44.43°`, at δ 1e9, eight a
    /// turn: each rim's arc runs from its end at 44.43° to 315.57°, and the
    /// bound is the angular cap, 9/8 of 45°. Declined alone, the points at
    /// 45° and 315° beside the ends each leave a piece of 45.57°, within it,
    /// and are not laid. Declined with their neighbours at 90° and 270°, the
    /// pieces from the ends would be 90.57°, past it: all four stand.
    ///
    /// *Breaks if* the laying that applies the declines does not read the
    /// pieces they leave.
    #[test]
    fn two_neighbouring_declines_that_leave_a_piece_past_the_bound_stand() {
        use std::f64::consts::FRAC_PI_4;
        let body = torus_less(0.1, (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(), -2.0);
        let (_, plain) = laid_with(&body, 1e9, |_| {});
        let root = *plain.faces.keys().min().unwrap();
        let laid_ks = |ks: &[usize]| -> Vec<usize> {
            let declined: super::Declined = ks
                .iter()
                .map(|&k| super::DivisionPoint { run: root, n: 8, k })
                .collect();
            let (_, d) = laid_declining(&body, 1e9, |_| {}, &[], &declined);
            let face = &d.faces[&root];
            assert_eq!(face.step, FRAC_PI_4, "eight a turn");
            face.lines
                .iter()
                .filter_map(|l| l.point.map(|p| p.k))
                .collect()
        };
        let alone = laid_ks(&[1, 7]);
        assert!(
            !alone.contains(&1) && !alone.contains(&7),
            "beside the ends, declined: {alone:?}"
        );
        let with = laid_ks(&[1, 2, 6, 7]);
        for k in [1, 2, 6, 7] {
            assert!(
                with.contains(&k),
                "with its neighbour, {k} stands: {with:?}"
            );
        }
    }

    /// **A declined point names one angle** (`DivisionPoint`'s count): a
    /// decline read at eight a turn drops the point at 45° there, and drops
    /// nothing where the run is laid at nine.
    ///
    /// *Breaks if* a decline is read by its index alone.
    #[test]
    fn a_decline_read_at_one_count_drops_no_point_at_another() {
        let (_, f) = keys();
        let declined: super::Declined = [super::DivisionPoint {
            run: f[0],
            n: 8,
            k: 1,
        }]
        .into();
        let at = |n: usize| {
            let (_, ks) = read(&super::lines_at(n, 0.0, &[], f[0], &declined));
            ks
        };
        assert_eq!(
            at(8),
            vec![0, 2, 3, 4, 5, 6, 7],
            "eight a turn: 45° dropped"
        );
        assert_eq!(
            at(9),
            (0..9).collect::<Vec<_>>(),
            "nine a turn: none dropped"
        );
    }

    /// **A vertex met at two `u` with one line between them raises the run's
    /// count** (`trimmed::repeat_columns`' shape, composed in the division):
    /// the sphere wedge of 1 rad below `y = 0.5` meets the pole at both ends
    /// of its window, which its latitude rim spans, where eight a turn leaves
    /// the one point at 45° between them; the run's count is raised, and no such span of its face
    /// holds one line alone.
    #[test]
    fn a_span_between_a_vertexs_two_copies_never_holds_one_line_alone() {
        let tol = Tol::witness();
        let wedge = sweep::test_support::finished(
            "the wedge",
            sweep::test_support::revolved_about_y(
                vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
                sweep::Revolution::Partial(1.0),
                tol,
            ),
            tol,
        );
        let brick = sweep::test_support::finished(
            "the brick",
            sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 0.5), (-2.0, 2.0), tol),
            tol,
        );
        let body = topo::boolean_op_with(
            topo::BooleanOp::Intersect,
            &wedge,
            &brick,
            topo::SweepStrategy::Realized,
            tol,
        )
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
        let (_, division) = laid_with(&body, 0.2, |_| {});
        let routes = crate::tessellate::Routes::witness(&body);
        let mut read = 0;
        for (fk, _) in body.faces() {
            let Some(d) = division.face(fk) else { continue };
            assert!(
                d.step < std::f64::consts::TAU / 8.0,
                "the run's count is raised past eight: {}",
                std::f64::consts::TAU / d.step
            );
            let lift = crate::trimmed::face_domain(&body, fk, routes.band()).unwrap();
            let mut corners: std::collections::BTreeMap<topo::VertexKey, Vec<f64>> =
                std::collections::BTreeMap::new();
            for l in crate::trimmed::every_loop(&lift) {
                for (i, row) in l.rows().iter().enumerate() {
                    let he = body.get_half_edge(row.half_edge).unwrap();
                    let (a, b) = body.edge_vertices(he.edge).unwrap();
                    let forward = body.get_edge(he.edge).unwrap().he_plus == row.half_edge;
                    let (first, last) = if forward { (a, b) } else { (b, a) };
                    let (entry, exit) = crate::trimmed::row_ends(l, i);
                    corners.entry(first).or_default().push(entry.x);
                    corners.entry(last).or_default().push(exit.x);
                }
            }
            for us in corners.values() {
                for &a in us {
                    for &b in us {
                        if a < b {
                            let lines = d.columns((a, b), fk).len();
                            assert_ne!(
                                lines, 1,
                                "{fk:?}: one line alone between copies at {a} and {b}"
                            );
                            read += 1;
                        }
                    }
                }
            }
        }
        assert!(read > 0, "a vertex met at two u");
    }

    /// Chord parameters and the division of `body` at `delta`, the faces in
    /// `raised` read again finer (`crate::tessellate`'s re-read).
    fn laid_raised(
        body: &topo::Body<f64>,
        delta: f64,
        raised: &HashSet<topo::FaceKey>,
    ) -> (
        std::collections::BTreeMap<topo::EdgeKey, Vec<f64>>,
        super::Division,
    ) {
        let mut positions = Vec::new();
        let mut vids = std::collections::HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(body);
        let (pass, division) = crate::chords::tests::witness_chords_raised(
            body,
            delta,
            raised,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        (pass.params.into_iter().collect(), division)
    }

    /// **A raised face's run is divided one step finer, every face and rim
    /// of it together** (`crates/mesh/README.md` `[mesh.sizing]`, the
    /// re-read). On the one-rim and the two-rim cells at δ 0.1, each face
    /// of the run raised in turn: every face of the run reads one division,
    /// its count one more than the unraised reading's; and every rim of the
    /// run, the raised face's and the others', takes a chord point at
    /// exactly the lines it carries and nowhere else, so no rim holds a
    /// chord its run's other faces do not read as a line.
    ///
    /// *Breaks if* the re-read gives a rim of a run its edge's own chord
    /// more (the rim then holds a point at no line), if the division reads
    /// no raised face (the count stays), or if it raises only the raised
    /// face's reading (the run's faces then read two divisions).
    #[test]
    fn a_raised_faces_run_is_divided_one_step_finer_on_every_face_and_rim() {
        let turn = super::turn();
        for body in [torus_less(0.1, 0.85, -2.0), torus_less(0.05, 0.8, 0.0)] {
            let delta = 0.1;
            let (_, plain) = laid_raised(&body, delta, &HashSet::new());
            let members: Vec<topo::FaceKey> = {
                let mut m: Vec<_> = plain.faces.keys().copied().collect();
                m.sort();
                m
            };
            assert!(!members.is_empty(), "the cell lays a run");
            for &f in &members {
                let (ts, raised) = laid_raised(&body, delta, &HashSet::from([f]));
                let was = &plain.faces[&f];
                let now = &raised.faces[&f];
                let count = |step: f64| (turn / step).round();
                assert_eq!(
                    count(now.step),
                    count(was.step) + 1.0,
                    "raised {f:?}: one step finer"
                );
                for g in members.iter().filter(|g| plain.faces[g].run == was.run) {
                    let d = &raised.faces[g];
                    assert_eq!(d.step.to_bits(), now.step.to_bits(), "{g:?}: one count");
                    let thetas = |d: &super::FaceDivision| -> Vec<u64> {
                        d.lines.iter().map(|l| l.theta.to_bits()).collect()
                    };
                    assert_eq!(thetas(d), thetas(now), "{g:?}: the run's one set of lines");
                    for (edge, carried) in &d.carried {
                        assert_eq!(
                            ts[edge].len(),
                            carried.len() + 2,
                            "raised {f:?}: rim {edge:?} of {g:?} takes a chord point at \
                         each line it carries and at none else"
                        );
                    }
                }
            }
        }
    }

    /// **A chain of lines is one line** (a reviewer's row): three fixed
    /// lines, a within the merge of b and b of c, a not of c. The text's
    /// "within `LINE_MERGE` times the step of one of them ... are one line"
    /// reads them as one line.
    ///
    /// *Breaks if* a cluster is read against its first member alone.
    #[test]
    fn a_chain_of_lines_each_within_the_merge_of_the_next_is_one_line() {
        let (e, f) = keys();
        let step = std::f64::consts::TAU / 8.0;
        let m = super::LINE_MERGE * step;
        let lines = super::lines_at(
            8,
            0.0,
            &[
                fixed(1.0, e[0], f[0]),
                fixed(1.0 + 0.6 * m, e[1], f[1]),
                fixed(1.0 + 1.2 * m, e[2], f[2]),
            ],
            f[0],
            &super::Declined::new(),
        );
        let fixed_lines: Vec<(f64, Vec<topo::EdgeKey>)> = lines
            .lines
            .iter()
            .filter(|l| l.point.is_none())
            .map(|l| (l.theta, l.owners.clone()))
            .collect();
        assert_eq!(fixed_lines.len(), 1, "one line: {fixed_lines:?}");
    }

    /// **Two faces of a run coaxial only within ε** (the route check's
    /// reach): the torus of tube 0.3 united with the unit ball poled on `y`,
    /// less a box, with the ball moved off the torus's axis, or the torus
    /// tilted off the ball's, by 0.3 and 0.9 of ε. The union refuses the
    /// torus tilted 0.9 of ε, at ε 1e-6, 1e-9 and 1e-12; the three bodies it
    /// builds each lay one run holding faces of both solids, so the route
    /// check reads a face reached through a second rim; each meshes at δ 1e9
    /// and 0.05, and none reaches the route check's panic or the rate
    /// assertion (a face winding a shared rim at a rate other than ±1).
    #[test]
    fn a_run_whose_faces_are_coaxial_only_within_eps_reaches_no_route_panic() {
        use sweep::test_support::turn_about;
        let tol = Tol::witness();
        let eps = Tol::witness().get().eps;
        let fin = |what: &str, b: topo::Body<f64>| sweep::test_support::finished(what, b, tol);
        let mut read = 0;
        for share in [0.3, 0.9] {
            for tilt in [false, true] {
                let what = format!("{} {share} ε", if tilt { "tilted" } else { "moved" });
                let torus = fin(
                    "the torus",
                    sweep::test_support::revolved_about_y(
                        vec![(Point2::new(1.0, -0.3), 1.0), (Point2::new(1.0, 0.3), 1.0)],
                        sweep::Revolution::Full,
                        tol,
                    ),
                );
                let torus = if tilt {
                    let pose = turn_about([0.0; 3], [1.0, 0.0, 0.0], share * eps);
                    fin(
                        "the torus, tilted",
                        topo::transform_rigid(&torus, &geom_core::test_support::rigid(&pose, tol))
                            .unwrap(),
                    )
                } else {
                    torus
                };
                let centre = if tilt { 0.0 } else { share * eps };
                let ball = fin(
                    "the ball",
                    sweep::test_support::ball_poled_y(
                        1.0,
                        geom_core::Vec3::new(centre, 0.0, 0.0),
                        tol,
                    ),
                );
                let Ok(both) = topo::union(&torus, &ball, tol) else {
                    assert!(tilt && share == 0.9, "{what}: the union builds");
                    continue;
                };
                let Some(both) = both.body() else { continue };
                let notch = fin(
                    "the box",
                    sweep::test_support::brick::<f64>((0.55, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol),
                );
                let Ok(cut) = topo::boolean::subtract(&both.body, &notch, tol) else {
                    panic!("{what}: the cut refuses");
                };
                let Some(cut) = cut.body() else { continue };
                // The run holds faces of both solids: the torus's and the ball's,
                // each reached through a rim the two share, so the route check is
                // read on them.
                let (_, division) = laid_with(&cut.body, 1e9, |_| {});
                let mut runs: std::collections::BTreeMap<topo::FaceKey, (bool, bool)> =
                    std::collections::BTreeMap::new();
                for (fk, _) in cut.body.faces() {
                    let Some(d) = division.face(fk) else { continue };
                    let kinds = runs.entry(d.run).or_default();
                    match cut.body.face_surface(fk) {
                        Ok(geom::Surface::Torus { .. }) => kinds.0 = true,
                        Ok(geom::Surface::Sphere { .. }) => kinds.1 = true,
                        _ => {}
                    }
                }
                assert!(
                    runs.values().any(|&(torus, ball)| torus && ball),
                    "{what}: a run holds the torus's faces and the ball's: {runs:?}"
                );
                for delta in [1e9, 0.05] {
                    let mesh = crate::tessellate(&cut.body, delta, tol)
                        .unwrap_or_else(|e| panic!("{what} at δ {delta}: {e:?}"));
                    crate::validate::check_mesh(&mesh)
                        .unwrap_or_else(|e| panic!("{what} at δ {delta}: {e:?}"));
                    read += 1;
                }
            }
        }
        assert_eq!(read, 6, "three bodies built, at both δ");
    }
}
