//! **The chord's lens** (`crates/mesh/README.md` `[mesh.sizing]`, *rim
//! chords use the face's grid step*, its last paragraph): on a plane,
//! cylinder or cone face no boundary point stands between a chord of the
//! same face and the chord's arc.
//!
//! A boundary point `P` of face `f` stands in the lens of a chord `A → B`
//! of `f` (in the loop's order, so the face is on its left) when all of:
//!
//! - **the triangle `(A, B, P)` is wound against `f`**, by the one fold
//!   read (`crate::validate::folded`, a tie read as a fold);
//! - **`P`'s foot on the chord's arc is strictly inside the arc**: the
//!   foot is found by the arc's parameter ([`foot`]) and clamped to the
//!   arc's span, so a foot at or past an end is that end exactly, and a
//!   foot within the rounding of an end's position (the triangle's
//!   coordinate scale, `crate::cert::rounding_allowance`) is that end:
//!   a rim whose points stand square to the other rim's ends is not cut
//!   by a rounding of where the foot lands;
//! - **`P` is on the face's side of the arc at the foot**, past the
//!   rounding: `(P − F)·(n(F) × T(F))` exceeds the same allowance, with
//!   `n` the face's outward normal and `T` the arc's tangent in the
//!   loop's order.
//!
//! `P` is any boundary point of `f` that is not the chord's own end by
//! identity (a topology vertex, or one chord point of one edge): a point
//! of another edge at the same position is read.
//!
//! Such a chord takes a point at the foot. A round reads every face
//! against the same chords and applies its cuts together, so no order of
//! faces or edges is read: a chord a round finds in several lenses takes
//! the one foot nearest its arc's parametric middle, the lesser parameter
//! on a tie. Rounds repeat until none stands in a lens, at most
//! [`MAX_LENS_ROUNDS`], past which the face refuses
//! ([`TessellateError::ChordLensUncut`]).
//!
//! A cut only adds points, so every chord it leaves spans no more of a
//! lattice than the chord it split, and the floors (`crate::chords`) still
//! hold: the rounds run after them.

use std::collections::{BTreeMap, HashMap, HashSet};

use geom::{Curve3, Surface};
use geom_core::{Point3, Vec3};
use topo::{Body, EdgeKey, FaceKey, VertexKey};

use crate::types::TessellateError;

/// **The cut's round budget.** A round halves, at most, the chords it
/// cuts about the point nearest their middle; see the row that holds it
/// (`tests::the_lens_rounds_budget_holds_the_suites_deepest`).
pub(crate) const MAX_LENS_ROUNDS: usize = 24;

/// One edge's chain as the rounds read and cut it: the carrier, its
/// parameters (ends included, `he_plus`-forward) and their points (the
/// ends the topology vertices' own, bitwise).
pub(crate) struct Chain<'a> {
    carrier: &'a Curve3<f64>,
    ends: (VertexKey, VertexKey),
    ts: Vec<f64>,
    points: Vec<Point3<f64>>,
}

impl<'a> Chain<'a> {
    /// The chain of an edge on `carrier` at parameters `ts` (ends
    /// included), its ends at `ends`' vertices, whose points are `at`.
    pub(crate) fn new(
        carrier: &'a Curve3<f64>,
        ends: (VertexKey, VertexKey),
        ts: Vec<f64>,
        at: (Point3<f64>, Point3<f64>),
    ) -> Self {
        let last = ts.len() - 1;
        let points = ts
            .iter()
            .enumerate()
            .map(|(i, &t)| match i {
                0 => at.0,
                i if i == last => at.1,
                _ => carrier.eval(t),
            })
            .collect();
        Self {
            carrier,
            ends,
            ts,
            points,
        }
    }

    /// The interior parameters, in order.
    pub(crate) fn interior(&self) -> &[f64] {
        &self.ts[1..self.ts.len() - 1]
    }

    /// Point `i`'s identity.
    fn id(&self, ek: EdgeKey, i: usize) -> Id {
        match i {
            0 => Id::Vertex(self.ends.0),
            i if i == self.ts.len() - 1 => Id::Vertex(self.ends.1),
            i => Id::Chord(ek, i),
        }
    }
}

/// A boundary point's identity: a topology vertex, or the `i`th point of
/// one edge's chain.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Id {
    Vertex(VertexKey),
    Chord(EdgeKey, usize),
}

/// Whether the rule reads face `surface`'s chords: a plane, cylinder or
/// cone.
fn read_on(surface: &Surface<f64>) -> bool {
    matches!(
        surface,
        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. }
    )
}

/// One chord's cut in a round: the foot's distance from its arc's
/// parametric middle, and the foot.
type Cut = (f64, f64);

/// **The rounds** (module docs), over `chains`, every edge's: each round
/// reads every face the rule reads and the chart lanes mesh against the
/// chains as they stand, then cuts. Answers the rounds that cut.
///
/// # Errors
///
/// [`TessellateError::ChordLensUncut`] on the first face, in arena order,
/// still holding a point in a lens after [`MAX_LENS_ROUNDS`] rounds; a
/// missing entity as the tessellator names it.
pub(crate) fn cut(
    body: &Body<f64>,
    routes: &crate::tessellate::Routes,
    chains: &mut HashMap<EdgeKey, Chain<'_>>,
) -> Result<usize, TessellateError> {
    let faces = faces_read(body, routes)?;
    for round in 0..=MAX_LENS_ROUNDS {
        let mut cuts: BTreeMap<(EdgeKey, usize), Cut> = BTreeMap::new();
        let mut first = None;
        for face in &faces {
            if let Some(edge) = read_face(face, chains, &mut cuts) {
                first.get_or_insert((face.key, edge));
            }
        }
        if cuts.is_empty() {
            return Ok(round);
        }
        // LENS-TRACE
        if std::env::var_os("CAD_LENS_NOCUT").is_some() {
            return Ok(round);
        }
        if round == MAX_LENS_ROUNDS {
            let Some((face, edge)) = first else {
                unreachable!("a round with a cut read it on a face")
            };
            return Err(TessellateError::ChordLensUncut { face, edge });
        }
        // Applied together, each edge's from its far end, so an index the
        // round read stays its chord's.
        for (&(ek, j), &(_, t)) in cuts.iter().rev() {
            let chain = chains.get_mut(&ek).ok_or(TessellateError::MissingEntity {
                what: "edge chords",
            })?;
            chain.ts.insert(j + 1, t);
            chain.points.insert(j + 1, chain.carrier.eval(t));
        }
    }
    unreachable!("the last round returns")
}

/// A face the rule reads: its key, surface and sense, and its loops'
/// traversals `(edge, forward)`.
struct Face<'a> {
    key: FaceKey,
    surface: &'a Surface<f64>,
    sense: bool,
    walk: Vec<(EdgeKey, bool)>,
}

/// Every face of a kind the rule reads whose route meshes it, in arena
/// order.
fn faces_read<'a>(
    body: &'a Body<f64>,
    routes: &crate::tessellate::Routes,
) -> Result<Vec<Face<'a>>, TessellateError> {
    let mut faces = Vec::new();
    for (fk, record) in body.faces() {
        let surface = crate::tessellate::face_surface(body, fk)?;
        if !read_on(surface) || routes.lane(fk)?.is_none() {
            continue;
        }
        let Some(view) = body.face(fk) else { continue };
        let mut walk = Vec::new();
        for (lk, _, _) in view.loops() {
            walk.extend(crate::boundary::loop_edges(body, lk, fk)?);
        }
        faces.push(Face {
            key: fk,
            surface,
            sense: record.sense,
            walk,
        });
    }
    Ok(faces)
}

/// Reads one face's chords against its boundary points, noting each
/// chord a point stands in the lens of in `cuts`; the first such chord's
/// edge.
fn read_face(
    face: &Face<'_>,
    chains: &HashMap<EdgeKey, Chain<'_>>,
    cuts: &mut BTreeMap<(EdgeKey, usize), Cut>,
) -> Option<EdgeKey> {
    let mut fired = None;
    let mut seen = HashSet::new();
    let mut points = Vec::new();
    for &(ek, _) in &face.walk {
        let Some(chain) = chains.get(&ek) else {
            continue;
        };
        for (i, &p) in chain.points.iter().enumerate() {
            let id = chain.id(ek, i);
            if seen.insert(id) {
                points.push((id, p));
            }
        }
    }
    let mut read = HashSet::new();
    for &(ek, forward) in &face.walk {
        let Some(chain) = chains.get(&ek) else {
            continue;
        };
        if !chain.carrier.is_curved() || !read.insert((ek, forward)) {
            continue;
        }
        for &(id, p) in &points {
            for (j, t) in feet(chain, p) {
                if id == chain.id(ek, j) || id == chain.id(ek, j + 1) {
                    continue;
                }
                if in_lens(face, chain, j, forward, p, t) {
                    fired.get_or_insert(ek);
                    trace(face, ek, j, chain, p, t); // LENS-TRACE
                    let (a, b) = (chain.ts[j], chain.ts[j + 1]);
                    let off = (t - 0.5 * (a + b)).abs();
                    let entry = cuts.entry((ek, j)).or_insert((off, t));
                    if (off, t) < *entry {
                        *entry = (off, t);
                    }
                }
            }
        }
    }
    fired
}

/// **The feet of `p` strictly inside chords of `chain`**: `(j, t)` for
/// chord `j` (between points `j` and `j + 1`) and the foot's parameter
/// `t`, strictly between the chord's.
///
/// A circle's foot is `p`'s azimuth about it, read within half a turn of
/// the chain's middle (the chain spans at most a turn), and a point on
/// the axis has none (every point of the circle is as near). Another
/// curve's foot on a chord is the root of `(C(t) − p)·C′(t)` where it
/// falls from negative at the chord's start to positive at its end,
/// found by bisection: the nearest point of the arc wherever the
/// distance has one minimum along it, which an arc short beside its
/// curvature has for every point near it.
fn feet(chain: &Chain<'_>, p: Point3<f64>) -> Vec<(usize, f64)> {
    let ts = &chain.ts;
    let last = ts.len() - 1;
    if let Curve3::Circle(_) = chain.carrier {
        let Some(azimuth) = chain.carrier.azimuth(p) else {
            unreachable!("a circle reads an azimuth")
        };
        if azimuth.is_undirected() {
            return Vec::new();
        }
        let t = azimuth.near(0.5 * (ts[0] + ts[last]));
        // The chord whose span holds `t` strictly.
        let j = ts.partition_point(|&s| s < t);
        return if j == 0 || j > last || ts[j] == t {
            Vec::new()
        } else {
            vec![(j - 1, t)]
        };
    }
    let slope = |t: f64| (chain.carrier.eval(t) - p).dot(chain.carrier.deriv(t));
    let mut out = Vec::new();
    let mut at_start = slope(ts[0]);
    for j in 0..last {
        let at_end = slope(ts[j + 1]);
        if at_start < 0.0 && at_end > 0.0 {
            let (mut lo, mut hi) = (ts[j], ts[j + 1]);
            loop {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                if slope(mid) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let t = if slope(hi).abs() < slope(lo).abs() {
                hi
            } else {
                lo
            };
            if t > ts[j] && t < ts[j + 1] {
                out.push((j, t));
            }
        }
        at_start = at_end;
    }
    out
}

/// Whether `p`, whose foot on chord `j` of `chain` is at `t` strictly
/// inside its span, stands in that chord's lens on `face` (module docs),
/// the chain traversed `forward` (`he_plus`'s way) or against it.
fn in_lens(
    face: &Face<'_>,
    chain: &Chain<'_>,
    j: usize,
    forward: bool,
    p: Point3<f64>,
    t: f64,
) -> bool {
    let (s, e) = (chain.points[j], chain.points[j + 1]);
    let (a, b) = if forward { (s, e) } else { (e, s) };
    let tri = [a, b, p];
    let allowance = crate::cert::rounding_allowance(crate::cert::coordinate_scale(tri));
    let foot = chain.carrier.eval(t);
    if (foot - a).norm() <= allowance || (foot - b).norm() <= allowance {
        return false;
    }
    let outward =
        |q: Point3<f64>| geom_brep::implicit_outward_normal(face.surface, face.sense, q).vec();
    let tangent = chain.carrier.deriv(t);
    let tangent = if forward { tangent } else { -tangent };
    let left: Vec3<f64> = outward(foot).cross(tangent);
    let length = left.norm();
    if !(length > 0.0) || (p - foot).dot(left) / length <= allowance {
        return false;
    }
    // LENS-TRACE: the sagitta bound, measured under CAD_LENS_SAG.
    if std::env::var_os("CAD_LENS_SAG").is_some() && (p - foot).norm() >= depth(chain, j) {
        return false;
    }
    let normal = (b - a).cross(p - a);
    // A corner with no outward normal (a cone's apex) is not read.
    let no_normal = tri.map(|q| !outward(q).norm().is_finite());
    crate::validate::folded(face.surface, face.sense, normal, tri, no_normal)
}

// LENS-TRACE
fn trace(face: &Face<'_>, ek: EdgeKey, j: usize, chain: &Chain<'_>, p: Point3<f64>, t: f64) {
    use std::io::Write;
    let Some(path) = std::env::var_os("CAD_LENS_LOG") else {
        return;
    };
    let args: Vec<String> = std::env::args().collect();
    let test = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with('-'))
        .cloned()
        .unwrap_or_default();
    let kind = match face.surface {
        Surface::Plane { .. } => "plane",
        Surface::Cylinder { .. } => "cyl",
        Surface::Cone { .. } => "cone",
        _ => "?",
    };
    let ck = match chain.carrier {
        Curve3::Circle(_) => "circle",
        Curve3::Ellipse(_) => "ellipse",
        _ => "other",
    };
    let (a, b) = (chain.points[j], chain.points[j + 1]);
    let f = chain.carrier.eval(t);
    let line = format!(
        "{test}\t{kind}\t{ck}\t{:?}\t{:?}\t{j}\tA({:.6},{:.6},{:.6})\tB({:.6},{:.6},{:.6})\tP({:.6},{:.6},{:.6})\tF({:.6},{:.6},{:.6})\tdist {:.3e}\tfromA {:.3e}\tfromB {:.3e}\n",
        face.key,
        ek,
        a.x,
        a.y,
        a.z,
        b.x,
        b.y,
        b.z,
        p.x,
        p.y,
        p.z,
        f.x,
        f.y,
        f.z,
        (p - f).norm(),
        (f - a).norm(),
        (f - b).norm()
    );
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

// LENS-TRACE
fn depth(chain: &Chain<'_>, j: usize) -> f64 {
    let (a, b) = (chain.points[j], chain.points[j + 1]);
    let (t0, t1) = (chain.ts[j], chain.ts[j + 1]);
    let ab = b - a;
    let len2 = ab.dot(ab);
    (1..32)
        .map(|i| {
            let q = chain.carrier.eval(t0 + (t1 - t0) * f64::from(i) / 32.0);
            let s = ((q - a).dot(ab) / len2).clamp(0.0, 1.0);
            (q - (a + ab * s)).norm()
        })
        .fold(0.0, f64::max)
}
