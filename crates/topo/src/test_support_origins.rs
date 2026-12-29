//! **Whether a move's record tells the truth, a test oracle**: each cell of
//! the moved body held to where the cell it is said to be stands
//! ([`crate::MovedCells`], [`crate::ShellNaming`]). The volume, tier 3 and
//! the mesh see a wrong body and none of them a wrong record.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Point3;

use crate::{Body, EdgeKey, EdgeOrigin, FaceKey, VertexKey, VertexOrigin};

/// What a move says its cells are, each new one beside what it was.
pub struct SaidOrigins {
    pub faces: BTreeMap<FaceKey, FaceKey>,
    pub edges: Vec<(EdgeKey, EdgeOrigin)>,
    pub vertices: Vec<(VertexKey, VertexOrigin)>,
}

impl SaidOrigins {
    /// What a shell says of its cavity.
    #[must_use]
    pub fn of_shell(naming: &crate::ShellNaming) -> Self {
        let joined: BTreeSet<EdgeKey> = naming.edge_joins.iter().map(|j| j.kept).collect();
        // An edge that others were joined into runs past what it was.
        let edges = naming.inner_edges.iter();
        Self {
            // A face opened alone has no counterpart in the cavity, and the
            // rim it became stands where it stood.
            faces: (naming.inner.iter().copied())
                .chain(naming.rims.iter().flat_map(|rim| {
                    let alone = (rim.sources.len() == 1).then(|| rim.sources[0]);
                    let parts = rim.parts.iter().map(|part| part.face);
                    parts.filter_map(move |part| Some((part, alone?)))
                }))
                .collect(),
            edges: edges.filter(|e| !joined.contains(&e.0)).cloned().collect(),
            vertices: naming.inner_vertices.clone(),
        }
    }

    /// What an offset that moved `body` says of all its cells.
    #[must_use]
    pub fn of_move(body: &Body<f64>, moved: &crate::MovedCells) -> Self {
        Self {
            faces: body.faces().map(|(f, _)| (f, moved.face(f))).collect(),
            edges: body.edges().map(|(e, _)| (e, moved.edge(e))).collect(),
            vertices: body.vertices().map(|(v, _)| (v, moved.vertex(v))).collect(),
        }
    }

    /// How many edges and corners are one old one's.
    #[must_use]
    pub fn plain(&self) -> (usize, usize) {
        let edges = self.edges.iter().filter(|(_, o)| o.edge().is_some());
        let vertices = self.vertices.iter().filter(|(_, o)| o.vertex().is_some());
        (edges.count(), vertices.count())
    }
}

/// `edge`'s curve at even steps, and the way it runs there.
fn stations(body: &Body<f64>, edge: EdgeKey) -> Option<Vec<(Point3<f64>, geom_core::Vec3<f64>)>> {
    let curve = body.edge(edge)?.certified()?;
    let (t0, t1) = curve.params();
    let at = |i: i32| t0 + (t1 - t0) * f64::from(i) / 200.0;
    let read = |t| (curve.carrier().eval(t), curve.carrier().deriv(t));
    Some((0..=200).map(at).map(read).collect())
}

/// **Every origin that `said` states of `after`'s cells, against `before`.**
/// No cell stands farther than `reach` from the one it is said to be; each
/// face lies on the side of its edges that the old one lay on, or, where a cut
/// of a wall has passed the wall's edge, another face of that wall does; a
/// corner said to start or end a cut does; no two cells are said to be one; and
/// a cut whose old edge had a sketch record has one, which runs its curve.
///
/// *It does not see* two edges of one rim, on either side of a cut and both
/// within `reach`, each said to be the other: they lie between the same two
/// walls, and their faces are parts of one.
///
/// # Errors
///
/// The first origin that is not so, in words.
pub fn origins_stand(
    before: &Body<f64>,
    after: &Body<f64>,
    said: &SaidOrigins,
    reach: f64,
    tol: geom_core::Tol,
) -> Result<(), String> {
    let mut taken = BTreeSet::new();
    for (v, origin) in &said.vertices {
        let Ok(at) = crate::readback::vertex_point(after, *v) else {
            continue;
        };
        match origin {
            VertexOrigin::Vertex(old) => {
                if !taken.insert(format!("{old:?}")) {
                    return Err(format!("two corners are said to be {old:?}"));
                }
                let was =
                    crate::readback::vertex_point(before, *old).map_err(|e| format!("{e:?}"))?;
                if at.distance(was) > reach {
                    return Err(format!("{v:?} at {at:?} is no {old:?} at {was:?}"));
                }
            }
            VertexOrigin::Crossing { edge, face, starts } => {
                let old = stations(before, *edge).ok_or("no such cut")?;
                let far = nearest(&old, at).0;
                if far > reach {
                    return Err(format!("{v:?} is {far} from its cut {edge:?}"));
                }
                let beside = after.faces_of_vertex_linked(*v);
                if !beside.iter().any(|f| said.faces.get(f) == Some(face)) {
                    return Err(format!("{v:?} is not on {face:?}"));
                }
                let pieces = said.edges.iter().filter(|(e, o)| {
                    let ends = after.edge_vertices(*e);
                    o.edges().contains(edge) && ends.is_some_and(|(a, b)| a == *v || b == *v)
                });
                let mut own = pieces
                    .clone()
                    .flat_map(|(e, _)| crate::wedge_reach::edge_faces(after, *e));
                if own.any(|f| said.faces.get(&f) == Some(face)) {
                    return Err(format!("{v:?}: {edge:?} runs along {face:?} there"));
                }
                let leaves = pieces.clone().any(|(e, _)| {
                    let mut own = stations(after, *e).unwrap_or_default();
                    if after.edge_vertices(*e).is_some_and(|(_, b)| b == *v) {
                        own.reverse();
                    }
                    let (Some(a), Some(b)) = (own.first(), own.last()) else {
                        return false;
                    };
                    ((b.0 - a.0).dot(old[0].1) > 0.0) == *starts
                });
                if !leaves {
                    return Err(format!("{v:?}: {edge:?} starts there: {starts} is not so"));
                }
            }
        }
    }
    // Whether the moved body's faces lie on the sides of its edges that the
    // old ones lay on, or, on a cavity, all on the other.
    let mut turned = BTreeMap::new();
    for (e, origin) in &said.edges {
        let Some(own) = stations(after, *e) else {
            continue;
        };
        if let Some(old) = origin.edge()
            && !taken.insert(format!("{old:?}"))
        {
            return Err(format!("two edges are said to be {old:?}"));
        }
        let olds: Vec<_> = origin
            .edges()
            .iter()
            .filter_map(|&old| Some((old, stations(before, old)?)))
            .collect();
        // Several cuts in one run straight on over what parted them.
        let mut ends = Vec::new();
        if matches!(origin, EdgeOrigin::Whole(_)) {
            ends.extend(olds.iter().map(|(_, old)| [old[0].0, old[200].0]));
        }
        let gaps: Vec<[Point3<f64>; 2]> = (ends.iter().enumerate())
            .flat_map(|(k, a)| ends[..k].iter().flat_map(move |b| pairs(*a, *b)))
            .collect();
        for (at, _) in &own[20..=180] {
            let far = olds.iter().map(|(_, old)| nearest(old, *at).0);
            let far = far.chain(gaps.iter().map(|gap| off(*gap, *at)));
            let far = far.fold(f64::INFINITY, f64::min);
            if far > reach {
                return Err(format!("{e:?} is {far} from {origin:?} at {at:?}"));
            }
        }
        let (middle, way) = own[100];
        let beside = crate::edge_faces(after, *e).map(|f| said.faces.get(&f).copied());
        let sides: BTreeSet<bool> = olds
            .iter()
            .flat_map(|(edge, old)| {
                let along = nearest(old, middle).1.dot(way) > 0.0;
                let mut was = crate::edge_faces(before, *edge);
                if !along {
                    was.reverse();
                }
                // A part of a run can lie between other faces than the edges
                // that made it, once a cut that parts them has moved along it.
                let part = matches!(origin, EdgeOrigin::PartOf(_));
                let chart = |f: FaceKey| before.get_face(f).map(|f| f.surface);
                let mode = std::env::var("MUT").unwrap_or_default();
                let of_two_walls = (chart(was[0]) != chart(was[1])
                    || mode.contains("oracle-loose"))
                    && !mode.contains("oracle-old");
                let is = |was: [FaceKey; 2]| {
                    let on = |k: usize| {
                        beside[k].is_none_or(|f| {
                            f == was[k] || (of_two_walls && chart(f) == chart(was[k]))
                        })
                    };
                    (on(0) && on(1)) || (part && (on(0) || on(1)))
                };
                [(is(was), false), (is([was[1], was[0]]), true)]
            })
            .filter_map(|(is, turned)| is.then_some(turned))
            .collect();
        if sides.is_empty() {
            return Err(format!(
                "{e:?} is between {beside:?}, and {origin:?} is not"
            ));
        }
        if sides.len() == 1 {
            turned.entry(sides).or_insert(*e);
        }
        records_run(before, after, (*e, origin), tol)?;
    }
    if turned.len() > 1 {
        return Err(format!(
            "the faces beside {turned:?} are the other way round"
        ));
    }
    Ok(())
}

/// Each point of `a` with each of `b`.
fn pairs([a, b]: [Point3<f64>; 2], [c, d]: [Point3<f64>; 2]) -> [[Point3<f64>; 2]; 4] {
    [[a, c], [a, d], [b, c], [b, d]]
}

/// How far `at` is from the segment between two points.
fn off([a, b]: [Point3<f64>; 2], at: Point3<f64>) -> f64 {
    let along = (at - a).dot(b - a) / (b - a).dot(b - a).max(f64::MIN_POSITIVE);
    at.distance(a + (b - a) * along.clamp(0.0, 1.0))
}

/// How far `at` is from the nearest of `old`, and the way the edge runs
/// there.
fn nearest(
    old: &[(Point3<f64>, geom_core::Vec3<f64>)],
    at: Point3<f64>,
) -> (f64, geom_core::Vec3<f64>) {
    old.iter()
        .map(|&(p, way)| (p.distance(at), way))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((f64::INFINITY, geom_core::Vec3::new(0.0, 0.0, 0.0)))
}

/// Holds the sketch record of `edge` to its curve, and asks for one where
/// every old edge it was had one.
fn records_run(
    before: &Body<f64>,
    after: &Body<f64>,
    (edge, origin): (EdgeKey, &EdgeOrigin),
    tol: geom_core::Tol,
) -> Result<(), String> {
    let record = |body: &Body<f64>, e| {
        let curve = body.edge(e)?.certified()?;
        curve.authority().declared()
    };
    let Some(own) = record(after, edge) else {
        return if origin.edges().iter().all(|&e| record(before, e).is_some()) {
            Err(format!("{edge:?} lost the sketch record of {origin:?}"))
        } else {
            Ok(())
        };
    };
    let points = stations(after, edge).unwrap_or_default();
    for (i, (at, _)) in (0..).zip(&points) {
        let gap = own.eval(f64::from(i) / 200.0).distance(*at);
        if gap > tol.eps() {
            return Err(format!("{edge:?}'s sketch record is {gap} off it"));
        }
    }
    Ok(())
}
