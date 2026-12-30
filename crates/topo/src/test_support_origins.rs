//! **Whether a move's record tells the truth, a test oracle**: each cell of
//! the moved body held to where the cell it is said to be stands
//! ([`crate::MovedCells`], [`crate::ShellNaming`]). The volume, tier 3 and
//! the mesh see a wrong body and none of them a wrong record.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Point3;

use crate::{Body, EdgeKey, EdgeOrigin, FaceKey, FaceOrigin, VertexKey, VertexOrigin};

/// What a move says its cells are, each new one beside what it was.
pub struct SaidOrigins {
    pub faces: BTreeMap<FaceKey, FaceOrigin>,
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
            // An opened face's counterpart is listed and has died in the rim. A
            // face opened alone became that rim, which stands where the face
            // stood, in one piece or several.
            faces: (naming.inner.iter())
                .filter(|(f, _)| !naming.dead.faces.contains(f))
                .cloned()
                .chain(naming.rims.iter().flat_map(|rim| {
                    let of = match (&rim.sources[..], &rim.parts[..]) {
                        (&[alone], [_]) => Some(FaceOrigin::Face(alone)),
                        (&[alone], _) => Some(FaceOrigin::PartOf(vec![alone])),
                        _ => None,
                    };
                    let parts = rim.parts.iter().map(|part| part.face);
                    parts.filter_map(move |part| Some((part, of.clone()?)))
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

    /// How many faces are several old ones in one, how many are parts of old
    /// ones, and how many old ones are used up.
    #[must_use]
    pub fn other_faces(&self, before: &Body<f64>) -> [usize; 3] {
        let count = |is: fn(&FaceOrigin) -> bool| self.faces.values().filter(|o| is(o)).count();
        let held = |f: FaceKey| self.faces.values().any(|o| o.faces().contains(&f));
        [
            count(|o| matches!(o, FaceOrigin::Whole(_))),
            count(|o| matches!(o, FaceOrigin::PartOf(_))),
            before.faces().filter(|&(f, _)| !held(f)).count(),
        ]
    }

    /// Whether `moved` is said to be of `old`.
    fn is_of(&self, moved: FaceKey, old: FaceKey) -> bool {
        self.faces
            .get(&moved)
            .is_some_and(|o| o.faces().contains(&old))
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
/// Each face is of the old ones that it lies over, and of no other
/// ([`faces_lie`]). No cell stands farther than `reach` from the one it is said to be; each
/// face lies on the side of its edges that the old one lay on; a corner said
/// to start or end a cut does; no two cells are said to be one; and a cut
/// whose old edge had a sketch record has one, which runs its curve.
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
    faces_lie(before, after, said, reach, tol)?;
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
                if !beside.iter().any(|&f| said.is_of(f, *face)) {
                    return Err(format!("{v:?} is not on {face:?}"));
                }
                let pieces = said.edges.iter().filter(|(e, o)| {
                    let ends = after.edge_vertices(*e);
                    o.edges().contains(edge) && ends.is_some_and(|(a, b)| a == *v || b == *v)
                });
                let mut own = pieces
                    .clone()
                    .flat_map(|(e, _)| crate::wedge_reach::edge_faces(after, *e));
                if own.any(|f| said.is_of(f, *face)) {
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
        let beside = crate::edge_faces(after, *e).map(|f| said.faces.get(&f));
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
                let is = |was: [FaceKey; 2]| {
                    let on = |k: usize| beside[k].is_none_or(|o| o.faces().contains(&was[k]));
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

/// **Every round face of `after` against the old faces it lies over.** A wall
/// moves square to itself, so a point of one has one place on the old wall:
/// the old face there is one that it is said to be of, and every old face that
/// it is said to be of is met so. The points stand along the edges of the face,
/// a little to either side of them, and over all of its wall.
///
/// # Errors
///
/// The first face that is said to be of another, or of fewer, or an origin
/// that does not say how many faces are of it.
fn faces_lie(
    before: &Body<f64>,
    after: &Body<f64>,
    said: &SaidOrigins,
    reach: f64,
    tol: geom_core::Tol,
) -> Result<(), String> {
    use crate::contain::FaceContainment::In;
    let band = geom_core::Band::linear(tol).map_err(|e| format!("{e:?}"))?;
    let holds = |body, face, p| crate::cover::placement_in_face(body, face, p, band) == Some(In);
    for (&moved, origin) in &said.faces {
        let of = origin.faces();
        let parts = |old: FaceKey| said.faces.keys().filter(|&&f| said.is_of(f, old)).count();
        let whole = of.iter().all(|&old| parts(old) == 1);
        let right = match origin {
            FaceOrigin::Face(_) => whole,
            FaceOrigin::Whole(of) => whole && of.len() > 1,
            FaceOrigin::PartOf(_) => !whole,
        };
        if !right {
            return Err(format!(
                "{moved:?} is not {origin:?} as the others are said"
            ));
        }
        // A designated face's twin goes with the opening.
        if after.get_face(moved).is_none() {
            continue;
        }
        let Some(back) = Back::of(before, after, (of[0], moved)) else {
            continue;
        };
        let wall = before.proven_face(of[0]).record().surface;
        let olds: Vec<FaceKey> = (before.faces())
            .filter(|(_, f)| f.surface == wall)
            .map(|(f, _)| f)
            .collect();
        let mut points = Vec::new();
        for he in after.proven_face(moved).half_edges() {
            let edge = after.get_half_edge(he).map(|h| h.edge);
            let along = edge.and_then(|e| stations(after, e)).unwrap_or_default();
            for (p, _) in along.into_iter().step_by(20) {
                for by in [reach / 100.0, reach / 4.0] {
                    points.extend(back.near(p, by));
                }
            }
        }
        points.extend(back.all_over(&points));
        let mut met = BTreeSet::new();
        for p in points.into_iter().filter(|&p| holds(after, moved, p)) {
            let was = back.place(p);
            let over = olds.iter().filter(|&&old| holds(before, old, was));
            for &old in over {
                if !of.contains(&old) {
                    return Err(format!(
                        "{moved:?} at {p:?} is over {old:?}, not {origin:?}"
                    ));
                }
                met.insert(old);
            }
        }
        if let Some(old) = of.iter().find(|old| !met.contains(old)) {
            return Err(format!("{moved:?} is over no place of {old:?}"));
        }
    }
    Ok(())
}

/// How the points of a moved cylinder or cone go back to the old one, square
/// to it.
struct Back {
    origin: Point3<f64>,
    axis: geom_core::Vec3<f64>,
    /// How far the wall went away from its axis, and along it, on the side of
    /// its apex that the face is on.
    away: f64,
    up: f64,
}

impl Back {
    /// `None` for a face on neither.
    fn of(before: &Body<f64>, after: &Body<f64>, (old, moved): (FaceKey, FaceKey)) -> Option<Self> {
        let surfaces = (before.face_surface(old), after.face_surface(moved));
        let (Ok(old), Ok(new)) = surfaces else {
            return None;
        };
        let chart = crate::chart::Chart::of(old)?;
        let (origin, axis) = (chart.frame().origin(), chart.frame().axis());
        let (away, up) = match (old, new) {
            (
                geom::Surface::Cylinder { radius: old, .. },
                geom::Surface::Cylinder { radius: new, .. },
            ) => (new.get() - old.get(), 0.0),
            (geom::Surface::Cone(old), geom::Surface::Cone(new)) => {
                let he = after.proven_face(moved).half_edges().first().copied()?;
                let edge = after.get_half_edge(he)?.edge;
                let at = stations(after, edge)?[100].0;
                let nappe = (at - new.apex()).dot(axis).signum();
                let (sin, cos) = old.slope().sin_cos();
                let slid = (new.apex() - old.apex()).dot(axis);
                (-nappe * slid * sin * cos, slid * sin.powi(2))
            }
            _ => return None,
        };
        Some(Self {
            origin,
            axis,
            away,
            up,
        })
    }

    fn out(&self, p: Point3<f64>) -> geom_core::Vec3<f64> {
        (p - self.origin).reject_from(self.axis).normalize()
    }

    /// Where `p` was.
    fn place(&self, p: Point3<f64>) -> Point3<f64> {
        p - self.out(p) * self.away - self.axis * self.up
    }

    /// `p` turned by `angle`.
    fn turned(&self, p: Point3<f64>, angle: f64) -> Point3<f64> {
        let turn = geom_core::Affine3::rotation_about_axis(self.origin, self.axis, angle);
        turn.transform_point(p)
    }

    /// The points round `p`, `by` to either side of it about the axis.
    fn near(&self, p: Point3<f64>, by: f64) -> [Point3<f64>; 2] {
        let (axis, _) = geom::Line::chord(self.origin, self.origin + self.axis);
        let arm = axis.distance(p);
        [by, -by].map(|by| self.turned(p, by / arm))
    }

    /// Some of `points`, at places all the way round.
    fn all_over(&self, points: &[Point3<f64>]) -> Vec<Point3<f64>> {
        let round = |&p: &Point3<f64>| {
            (0..24).map(move |k| self.turned(p, (f64::from(k) * 15.0).to_radians()))
        };
        points.iter().step_by(29).flat_map(round).collect()
    }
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

/// Review probe: every cylinder wall of `after` sampled on an even grid of
/// turns and heights, read back radially onto `before`; the exact relation
/// "a place of this new face lies on that old one", both ways, against `said`.
pub fn dense(
    before: &Body<f64>,
    after: &Body<f64>,
    said: &SaidOrigins,
    tol: geom_core::Tol,
) -> Vec<String> {
    use crate::contain::FaceContainment::In;
    let band = geom_core::Band::linear(tol).unwrap();
    let holds = |body, face, p| crate::cover::placement_in_face(body, face, p, band) == Some(In);
    let mut out = Vec::new();
    let mut met: BTreeMap<FaceKey, BTreeMap<FaceKey, usize>> = BTreeMap::new();
    let mut walls = BTreeSet::new();
    let (nz, na) = match std::env::var("DENSE").as_deref() {
        Ok("hi") => (48, 90),
        Ok("no") => return out,
        _ => (16, 60),
    };
    for (&moved, origin) in &said.faces {
        if after.get_face(moved).is_none() {
            continue;
        }
        let Some(back) = Back::of(before, after, (origin.faces()[0], moved)) else {
            continue;
        };
        let Ok(geom::Surface::Cylinder { radius, .. }) = after.face_surface(moved) else {
            continue;
        };
        let r = radius.get();
        let wall = before.proven_face(origin.faces()[0]).record().surface;
        walls.insert(wall);
        let olds: Vec<FaceKey> = before
            .faces()
            .filter(|(_, f)| f.surface == wall)
            .map(|(f, _)| f)
            .collect();
        let mut hs = Vec::new();
        let mut arm = None;
        for he in after.proven_face(moved).half_edges() {
            let e = after.get_half_edge(he).unwrap().edge;
            for (p, _) in stations(after, e)
                .unwrap_or_default()
                .into_iter()
                .step_by(10)
            {
                hs.push((p - back.origin).dot(back.axis));
                arm.get_or_insert(back.out(p));
            }
        }
        let (lo, hi) = hs
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &h| (a.min(h), b.max(h)));
        let arm = arm.unwrap();
        for k in 0..nz {
            let h = lo + (hi - lo) * (f64::from(k) + 0.5) / f64::from(nz);
            for j in 0..na {
                let p = back.turned(
                    back.origin + arm * r + back.axis * h,
                    (f64::from(j) * 360.0 / f64::from(na) + 1.3).to_radians(),
                );
                if !holds(after, moved, p) {
                    continue;
                }
                let was = back.place(p);
                for &old in &olds {
                    if holds(before, old, was) {
                        *met.entry(moved).or_default().entry(old).or_default() += 1;
                    }
                }
            }
        }
    }
    for (moved, of) in &met {
        let say: BTreeSet<FaceKey> = said.faces[moved].faces().iter().copied().collect();
        for (o, n) in of {
            if !say.contains(o) {
                out.push(format!(
                    "{moved:?} covers {o:?} at {n} places, said {:?}",
                    said.faces[moved]
                ));
            }
        }
        for o in &say {
            if !of.contains_key(o) {
                out.push(format!(
                    "{moved:?} said of {o:?}, met nowhere on the grid ({of:?})"
                ));
            }
        }
    }
    out
}
