//! **For every face, edge and vertex of an imported body, the file's own
//! statement of it** ([`step_import::CellOrigins`]).
//!
//! The answers are judged against the file, read here by a scanner of its
//! own: an answered entity is there, is of the right kind, is one that the
//! instance's own solid reaches, bounds what the answer of the face or edge
//! beside it says it bounds, and lies where the body's cell does, to the
//! band the file was read at.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use geom_core::{Point3, Tol, Vec3};
use step_import::{
    CellOrigins, Division, EdgeOrigin, EdgeSource, FaceOrigin, FaceSource, ImportOptions,
    KnotDirection, KnotLine, KnotSide, PlacedInstance, SingularPoint, SolidCopy, StepImport,
    VertexOrigin, WholeEdge, import_step,
};
use topo::Body;

/// A STEP file's entities, scanned with no reading of what they mean.
struct Entities(BTreeMap<u64, Entity>);

struct Entity {
    /// The keyword; empty for a complex instance.
    kind: String,
    args: String,
}

/// The `#n` of `text`, in order, none inside a string.
fn references(text: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for bare in text.split('\'').step_by(2) {
        for tail in bare.split('#').skip(1) {
            let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(id) = digits.parse() {
                out.push(id);
            }
        }
    }
    out
}

impl Entities {
    fn scan(text: &str) -> Self {
        // Comments and line ends out first; a `;` inside a string is not
        // an entity's end.
        let mut bare = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find("/*") {
            bare.push_str(&rest[..at]);
            rest = rest[at..].split_once("*/").map_or("", |(_, after)| after);
        }
        bare.push_str(rest);
        let mut all = BTreeMap::new();
        let (mut quoted, mut statement) = (false, String::new());
        for c in bare.chars().filter(|c| !matches!(c, '\r' | '\n')) {
            quoted ^= c == '\'';
            if c != ';' || quoted {
                statement.push(c);
                continue;
            }
            let said = std::mem::take(&mut statement);
            let Some((id, body)) = said
                .trim()
                .strip_prefix('#')
                .and_then(|s| s.split_once('='))
            else {
                continue;
            };
            let (kind, args) = body.trim().split_once('(').unwrap();
            all.insert(
                id.trim().parse().unwrap(),
                Entity {
                    kind: kind.trim().to_owned(),
                    args: args.to_owned(),
                },
            );
        }
        Self(all)
    }

    /// The entity `id`, which must be there and be a `kind`.
    fn a(&self, id: u64, kind: &str) -> &Entity {
        let entity = self.0.get(&id).unwrap_or_else(|| panic!("no #{id}"));
        assert_eq!(entity.kind, kind, "#{id}");
        entity
    }

    /// Every entity that `id` leads to, itself with them.
    fn reach(&self, id: u64) -> BTreeSet<u64> {
        let (mut seen, mut open) = (BTreeSet::new(), vec![id]);
        while let Some(at) = open.pop() {
            if let Some(entity) = self.0.get(&at)
                && seen.insert(at)
            {
                open.extend(references(&entity.args));
            }
        }
        seen
    }

    /// The numbers of `id`'s arguments that are no reference.
    fn numbers(&self, id: u64) -> Vec<f64> {
        self.0[&id]
            .args
            .split(['(', ')', ','])
            .filter_map(|a| a.trim().parse().ok())
            .collect()
    }

    /// The number lists of the spline entity `id` that hold no reference, in
    /// order: a curve's multiplicities and knots, a surface's in each
    /// direction and then its knots in each.
    fn lists(&self, id: u64) -> Vec<Vec<f64>> {
        let args = &self.0[&id].args;
        let lists = args.split('(').map(|tail| tail.split(')').next().unwrap());
        lists
            .filter_map(|l| l.split(',').map(|n| n.trim().parse().ok()).collect())
            .collect()
    }

    fn triple(&self, id: u64) -> [f64; 3] {
        self.numbers(id).try_into().unwrap()
    }
}

/// The file's lengths and placement for one instance, read off the body:
/// a point of the file, where the instance has it.
struct Lengths {
    scale: f64,
    map: Option<geom_core::Affine3<f64>>,
}

impl Lengths {
    fn point(&self, [x, y, z]: [f64; 3]) -> Point3<f64> {
        let s = self.scale;
        let p = Point3::new(x * s, y * s, z * s);
        self.map.map_or(p, |m| m.transform_point(p))
    }

    fn dir(&self, [x, y, z]: [f64; 3]) -> Vec3<f64> {
        let o = Point3::new(0.0, 0.0, 0.0);
        let p = Point3::new(x, y, z);
        let v = self
            .map
            .map_or(p - o, |m| m.transform_point(p) - m.transform_point(o));
        v * (1.0 / v.norm())
    }

    /// The origin and the axis of the `AXIS2_PLACEMENT_3D` `id`.
    fn frame(&self, file: &Entities, id: u64) -> (Point3<f64>, Vec3<f64>) {
        let refs = references(&file.a(id, "AXIS2_PLACEMENT_3D").args);
        let axis = refs.get(1).map_or([0.0, 0.0, 1.0], |&z| file.triple(z));
        (self.point(file.triple(refs[0])), self.dir(axis))
    }

    /// How far `p` is from the carrier `id` (a surface or a curve);
    /// `None` for a kind not measured here.
    fn off(&self, file: &Entities, id: u64, p: Point3<f64>) -> Option<f64> {
        let entity = file.0.get(&id)?;
        let refs = references(&entity.args);
        let of_frame = || {
            let (o, z) = self.frame(file, refs[0]);
            let h = (p - o).dot(z);
            (h, ((p - o) - z * h).norm())
        };
        let size = |k: usize| file.numbers(id)[k] * self.scale;
        Some(match entity.kind.as_str() {
            "PLANE" => of_frame().0.abs(),
            "CYLINDRICAL_SURFACE" => (of_frame().1 - size(0)).abs(),
            "SPHERICAL_SURFACE" => {
                let (h, r) = of_frame();
                (h.hypot(r) - size(0)).abs()
            }
            "TOROIDAL_SURFACE" => {
                let (h, r) = of_frame();
                (h.hypot(r - size(0)) - size(1)).abs()
            }
            "CIRCLE" => {
                let (h, r) = of_frame();
                h.hypot(r - size(0))
            }
            "LINE" => {
                let o = self.point(file.triple(refs[0]));
                let d = self.dir(file.triple(references(&file.0[&refs[1]].args)[0]));
                ((p - o) - d * (p - o).dot(d)).norm()
            }
            _ => return None,
        })
    }
}

/// How often each kind of answer came up, and how many of them were
/// measured against the file's geometry.
#[derive(Default, Debug)]
struct Tally(BTreeMap<&'static str, usize>);

impl Tally {
    fn count(&mut self, what: &'static str) {
        *self.0.entry(what).or_default() += 1;
    }
}

/// The ends that `sources` leave open on each edge they are of, where a
/// piece ends and no other of the same edge goes on: none for a whole edge.
/// So it is the same however many pieces a run of the edge is told in.
type Open = BTreeMap<WholeEdge, [BTreeSet<VertexOrigin>; 2]>;

fn open_ends<'a>(sources: impl Iterator<Item = &'a EdgeSource>) -> Open {
    let mut all = Open::new();
    for source in sources {
        let [starts, ends] = all.entry(source.whole().clone()).or_default();
        if let EdgeSource::Piece { ends: said, .. } = source {
            starts.insert(said[0].clone());
            ends.insert(said[1].clone());
        }
    }
    for [starts, ends] in all.values_mut() {
        let met: BTreeSet<_> = starts.intersection(ends).cloned().collect();
        starts.retain(|v| !met.contains(v));
        ends.retain(|v| !met.contains(v));
    }
    all
}

/// One imported file, judged.
struct Judge<'a> {
    file: &'a Entities,
    body: &'a Body<f64>,
    origins: &'a CellOrigins,
    instances: &'a [PlacedInstance],
    lengths: Vec<Lengths>,
    reach: Vec<BTreeSet<u64>>,
    tally: &'a mut Tally,
}

impl Judge<'_> {
    fn at(&self, vertex: topo::VertexKey) -> Point3<f64> {
        let point = self.body.get_vertex(vertex).unwrap().point;
        *self.body.get_point(point).unwrap()
    }

    /// `points` lie on the carrier `id` to the instance's band.
    fn lies_on(&mut self, instance: usize, id: u64, points: &[Point3<f64>], what: &'static str) {
        let (lengths, eps) = (&self.lengths[instance], self.instances[instance].eps_in);
        let off: Option<Vec<f64>> = points
            .iter()
            .map(|&p| lengths.off(self.file, id, p))
            .collect();
        let Some(off) = off else { return };
        let worst = off.into_iter().fold(0.0, f64::max);
        assert!(
            worst <= 2.0 * eps,
            "{what} #{id}: {worst:e} m off, band {eps:e}"
        );
        self.tally.count(what);
    }

    /// The whole edge's own claims: its records are there and the
    /// instance's.
    fn whole(&mut self, instance: usize, edge: &WholeEdge) {
        let face = |j: &Self, id: u64| {
            j.file.a(id, "ADVANCED_FACE");
            assert!(j.reach[instance].contains(&id), "face #{id}");
        };
        match edge {
            &WholeEdge::Stated(id) => {
                self.file.a(id, "EDGE_CURVE");
                assert!(self.reach[instance].contains(&id), "edge #{id}");
            }
            &WholeEdge::Seam { face: id }
            | &WholeEdge::Meridian { face: id }
            | &WholeEdge::Wrap { face: id, .. } => face(self, id),
            WholeEdge::KnotLine { line, ends } => {
                face(self, line.face);
                for end in ends.iter() {
                    self.vertex_claims(instance, end);
                }
            }
        }
    }

    fn vertex_claims(&mut self, instance: usize, vertex: &VertexOrigin) {
        match vertex {
            &VertexOrigin::Stated(id) => {
                self.file.a(id, "VERTEX_POINT");
                assert!(self.reach[instance].contains(&id), "vertex #{id}");
            }
            &VertexOrigin::Singular { face, .. } => {
                self.file.a(face, "ADVANCED_FACE");
                assert!(self.reach[instance].contains(&face));
            }
            VertexOrigin::Division { edge, at } => {
                self.whole(instance, edge);
                if let Division::KnotLine { line, .. } = at {
                    self.file.a(line.face, "ADVANCED_FACE");
                }
            }
        }
    }

    /// Whether `edge` bounds the face `of` states: the file's edge by the
    /// file's bounds, a made one by the face it was made for.
    fn bounds(&self, edge: &WholeEdge, of: u64) -> bool {
        match *edge {
            WholeEdge::Stated(id) => self.file.reach(of).contains(&id),
            WholeEdge::Seam { face }
            | WholeEdge::Meridian { face }
            | WholeEdge::Wrap { face, .. } => face == of,
            WholeEdge::KnotLine { line, .. } => line.face == of,
        }
    }

    /// An edge that divides another ends on the point where it does.
    fn divided_by(&self, vertex: topo::VertexKey, at: &Division) {
        let ends_here = |edge: &topo::Edge| {
            [edge.he_plus, edge.he_minus]
                .iter()
                .any(|&half| self.body.get_half_edge(half).unwrap().start == vertex)
        };
        let divides = |of: &WholeEdge| match (at, of) {
            (Division::Seam { face }, WholeEdge::Seam { face: seamed }) => face == seamed,
            (
                Division::Wrap { face, to },
                WholeEdge::Wrap {
                    face: wrapped,
                    to: point,
                },
            ) => (face, to) == (wrapped, point),
            (Division::KnotLine { line, .. }, WholeEdge::KnotLine { line: along, .. }) => {
                line == along
            }
            _ => false,
        };
        assert!(
            matches!(at, Division::CurveKnot { .. })
                || self
                    .body
                    .edges()
                    .filter(|(_, edge)| ends_here(edge))
                    .any(|(key, _)| {
                        let origin = &self.origins.edge(key).unwrap().origin;
                        origin.sources().any(|source| divides(source.whole()))
                    }),
            "nothing of {at:?} ends where it divides an edge"
        );
    }

    fn vertices(&mut self) {
        for (key, _) in self.body.vertices() {
            let placed = self.origins.vertex(key).expect("answered");
            let (i, p) = (placed.instance, self.at(key));
            self.vertex_claims(i, &placed.origin);
            let eps = self.instances[i].eps_in;
            let near = |q: Point3<f64>, what: &str| {
                let off = (p - q).norm();
                assert!(off <= 2.0 * eps, "{what}: {off:e} m off, band {eps:e}");
            };
            match &placed.origin {
                &VertexOrigin::Stated(id) => {
                    let at = references(&self.file.0[&id].args)[0];
                    near(self.lengths[i].point(self.file.triple(at)), "a vertex");
                    self.tally.count("vertex stated");
                }
                &VertexOrigin::Singular { face, point } => {
                    let surface = *references(&self.file.0[&face].args).last().unwrap();
                    if self.file.0[&surface].kind == "SPHERICAL_SURFACE" {
                        let at = references(&self.file.0[&surface].args)[0];
                        let (o, z) = self.lengths[i].frame(self.file, at);
                        let r = self.file.numbers(surface)[0] * self.lengths[i].scale;
                        let up = match point {
                            SingularPoint::North => 1.0,
                            SingularPoint::South => -1.0,
                            SingularPoint::Apex => panic!("a sphere has no apex"),
                        };
                        near(o + z * (r * up), "a pole");
                        self.tally.count("pole measured");
                    }
                    self.tally.count("vertex singular");
                }
                VertexOrigin::Division { edge, at } => {
                    self.divided_by(key, at);
                    if let WholeEdge::Stated(id) = *edge {
                        let curve = references(&self.file.0[&id].args)[2];
                        self.lies_on(i, curve, &[p], "division measured");
                        if let Division::CurveKnot { knot } = *at {
                            // Its derivative is lost there, so the curve
                            // passes through the net's point at the knot.
                            let before = &self.file.lists(curve)[0][..knot];
                            let net = references(&self.file.0[&curve].args);
                            let through = net[before.iter().sum::<f64>() as usize - 1];
                            near(
                                self.lengths[i].point(self.file.triple(through)),
                                "a curve's knot",
                            );
                        }
                    }
                    self.tally.count(match at {
                        Division::CurveKnot { .. } => "division at a curve's knot",
                        Division::KnotLine { crossing: 1.., .. } => "a line's later crossing",
                        Division::KnotLine { .. } => "division at a knot line",
                        Division::Seam { .. } => "division at a seam",
                        Division::Wrap { .. } => "division at a wrap edge",
                    });
                }
            }
        }
    }

    fn edges(&mut self) {
        for (key, edge) in self.body.edges() {
            let placed = self.origins.edge(key).expect("answered");
            let i = placed.instance;
            let end = |half| {
                let v = self.body.get_half_edge(half).unwrap().start;
                let origin = self.origins.vertex(v).unwrap();
                assert_eq!(origin.instance, i, "an edge and its end");
                origin.origin.clone()
            };
            let ends = [end(edge.he_plus), end(edge.he_minus)];
            let inside = samples(self.body, edge.curve);
            for source in placed.origin.sources() {
                let of = source.whole();
                self.whole(i, of);
                if let WholeEdge::Stated(id) = *of
                    && matches!(placed.origin, EdgeOrigin::Of(_))
                {
                    let curve = references(&self.file.0[&id].args)[2];
                    self.lies_on(i, curve, &inside, "edge measured");
                }
            }
            match &placed.origin {
                EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::Stated(id))) => {
                    // `EDGE_CURVE(name, start, end, curve, same_sense)`.
                    let refs = references(&self.file.0[id].args);
                    let mut said = [refs[0], refs[1]].map(VertexOrigin::Stated);
                    if self.file.0[id]
                        .args
                        .trim_end_matches([')', ' '])
                        .ends_with(".F.")
                    {
                        said.reverse();
                    }
                    let turned = [said[1].clone(), said[0].clone()];
                    // A closed edge that import divided and joined again can
                    // close at the division, its own vertex gone.
                    let closed_elsewhere = said[0] == said[1]
                        && ends[0] == ends[1]
                        && matches!(&ends[0], VertexOrigin::Division { edge, .. }
                            if *edge == WholeEdge::Stated(*id));
                    assert!(
                        ends == said || ends == turned || closed_elsewhere,
                        "edge #{id}"
                    );
                    self.tally.count("edge stated");
                    if closed_elsewhere {
                        self.tally.count("a closed edge that closes at a division");
                    }
                }
                EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::KnotLine { ends: said, .. })) => {
                    assert_eq!(&ends, &**said);
                    self.tally.count("edge on a knot line");
                }
                EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::Seam { .. })) => {
                    self.tally.count("edge a seam");
                }
                EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::Meridian { face })) => {
                    let pole = |point| VertexOrigin::Singular { face: *face, point };
                    let mut poles = [pole(SingularPoint::North), pole(SingularPoint::South)];
                    let mut ends = ends;
                    ends.sort();
                    poles.sort();
                    assert_eq!(ends, poles);
                    self.tally.count("edge a meridian");
                }
                EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::Wrap { face, to })) => {
                    let pole = VertexOrigin::Singular {
                        face: *face,
                        point: *to,
                    };
                    assert!(ends.contains(&pole), "{ends:?}");
                    self.tally.count("edge a wrap");
                }
                EdgeOrigin::Of(EdgeSource::Piece { ends: said, .. }) => {
                    assert_eq!(&ends, &**said, "a piece runs between the ends it states");
                    self.tally.count("edge a piece");
                }
                EdgeOrigin::Joined(sources) => {
                    assert!(sources.len() > 1);
                    self.tally.count("edge joined");
                }
            }
        }
    }

    /// `borders` and `keeps`, what the piece `face` is told by, are all that
    /// lies round it, and nothing else.
    fn all_round(
        &self,
        face: topo::FaceKey,
        borders: &BTreeSet<(KnotLine, KnotSide)>,
        keeps: &BTreeSet<EdgeSource>,
    ) {
        let mut round = BTreeSet::new();
        for (lk, _, _) in self.body.face(face).unwrap().loops() {
            let topo::LoopBoundary::Cycle { first } = self.body.get_loop(lk).unwrap().boundary
            else {
                continue;
            };
            for half in self.body.loop_cycle(first).unwrap() {
                let edge = self.body.get_half_edge(half).unwrap().edge;
                round.extend(self.origins.edge(edge).unwrap().origin.sources().cloned());
            }
        }
        let line = |source: &EdgeSource| match source.whole() {
            WholeEdge::KnotLine { line, .. } => Some(*line),
            _ => None,
        };
        let lines: BTreeSet<KnotLine> = round.iter().filter_map(line).collect();
        let said: BTreeSet<KnotLine> = borders.iter().map(|&(line, _)| line).collect();
        assert_eq!(said, lines, "the lines round a piece");
        let edges = open_ends(round.iter().filter(|source| line(source).is_none()));
        assert_eq!(open_ends(keeps.iter()), edges, "the edges round a piece");
    }

    fn faces(&mut self) {
        for (key, _) in self.body.faces() {
            let placed = self.origins.face(key).expect("answered");
            let i = placed.instance;
            let records: Vec<u64> = placed.origin.sources().map(FaceSource::record).collect();
            for source in placed.origin.sources() {
                let id = source.record();
                self.file.a(id, "ADVANCED_FACE");
                assert!(self.reach[i].contains(&id), "face #{id}");
                if let FaceSource::Piece { of, borders, keeps } = source {
                    assert!(!borders.is_empty(), "a piece of #{of} no line parts off");
                    let surface = self.body.get_face(key).unwrap().surface;
                    let net = self.body.get_surface(surface).unwrap().spline_chart();
                    for (line, side) in borders {
                        assert_eq!(line.face, *of);
                        let Some(net) = net else { continue };
                        // The piece's own net ends at the file's knot, on
                        // the side stated.
                        let stated = *references(&self.file.0[of].args).last().unwrap();
                        let lists = self.file.lists(stated);
                        let (held, knots) = match line.direction {
                            KnotDirection::U => (net.knot_values_u().domain(), &lists[2]),
                            KnotDirection::V => (net.knot_values_v().domain(), &lists[3]),
                        };
                        let end = match side {
                            KnotSide::Below => held.1,
                            KnotSide::Above => held.0,
                        };
                        assert_eq!(end, knots[line.knot], "{line:?} {side:?} {held:?}");
                        self.tally.count("side of a knot line measured");
                    }
                    if matches!(placed.origin, FaceOrigin::Of(_)) {
                        self.all_round(key, borders, keeps);
                    }
                    for edge in keeps.iter().map(EdgeSource::whole) {
                        self.whole(i, edge);
                        assert!(self.bounds(edge, *of), "{edge:?} of #{of}");
                    }
                    self.tally.count("face a piece");
                }
            }
            // The cells round the face are answered as bounding it.
            let mut rim = Vec::new();
            for (lk, _, _) in self.body.face(key).unwrap().loops() {
                let topo::LoopBoundary::Cycle { first } = self.body.get_loop(lk).unwrap().boundary
                else {
                    continue;
                };
                for half in self.body.loop_cycle(first).unwrap() {
                    let edge = self.body.get_half_edge(half).unwrap().edge;
                    let answer = self.origins.edge(edge).unwrap();
                    assert_eq!(answer.instance, i, "a face and its edge");
                    for source in answer.origin.sources() {
                        let of = source.whole();
                        assert!(
                            records.iter().any(|&id| self.bounds(of, id)),
                            "{of:?} round {records:?}"
                        );
                    }
                    rim.extend(samples(self.body, self.body.get_edge(edge).unwrap().curve));
                }
            }
            for id in records {
                let surface = *references(&self.file.0[&id].args).last().unwrap();
                self.lies_on(i, surface, &rim, "face measured");
            }
            match &placed.origin {
                FaceOrigin::Of(FaceSource::Stated(_)) => self.tally.count("face stated"),
                FaceOrigin::Of(FaceSource::Piece { .. }) => {}
                FaceOrigin::Merged(sources) => {
                    assert!(sources.len() > 1);
                    self.tally.count("face merged");
                }
            }
        }
    }
}

/// Points of an edge's carrier over the stretch it holds.
fn samples(body: &Body<f64>, curve: topo::CurveKey) -> Vec<Point3<f64>> {
    let geom = body.get_curve_geom(curve).unwrap().certified().unwrap();
    let (t0, t1) = geom.params();
    (0..=4)
        .map(|k| geom.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 4.0))
        .collect()
}

/// The two cells of one kind that `answers` does not tell apart, if any.
fn tied<O: std::fmt::Debug + PartialEq>(answers: impl Iterator<Item = O>) -> Option<O> {
    let mut seen: Vec<O> = Vec::new();
    for answer in answers {
        if seen.contains(&answer) {
            return Some(answer);
        }
        seen.push(answer);
    }
    None
}

/// Judges every cell of `text`'s body. `None` where the file does not
/// import to a solid at `options`.
fn judge(text: &str, options: &ImportOptions, tally: &mut Tally) -> Option<()> {
    let Ok(StepImport::Solid {
        body,
        instances,
        origins,
        ..
    }) = import_step(text, options, Tol::witness())
    else {
        return None;
    };
    let file = Entities::scan(text);
    // The unit the file's lengths are in is the one that puts the vertices
    // it states where the body has them.
    let stated: Vec<(Point3<f64>, usize, [f64; 3])> = origins
        .vertices()
        .filter_map(|(key, v)| {
            let VertexOrigin::Stated(id) = v.origin else {
                return None;
            };
            let at = references(&file.0[&id].args)[0];
            let point = body.get_vertex(key).unwrap().point;
            Some((*body.get_point(point).unwrap(), v.instance, file.triple(at)))
        })
        .collect();
    let in_unit = |scale: f64| -> Vec<Lengths> {
        let of = |i: &PlacedInstance| Lengths {
            scale,
            map: i.placement.map(|m| m.to_affine()),
        };
        instances.iter().map(of).collect()
    };
    let off = |scale: f64| {
        let lengths = in_unit(scale);
        stated
            .iter()
            .map(|&(p, i, at)| (p - lengths[i].point(at)).norm())
            .fold(0.0, f64::max)
    };
    let scale = [1e-3, 1.0, 1e-2, 0.0254]
        .into_iter()
        .min_by(|&a, &b| off(a).total_cmp(&off(b)))
        .unwrap();
    let lengths = in_unit(scale);
    let reach = instances.iter().map(|i| file.reach(i.solid)).collect();
    let mut judge = Judge {
        file: &file,
        body: &body,
        origins: &origins,
        instances: &instances,
        lengths,
        reach,
        tally,
    };
    judge.vertices();
    judge.edges();
    judge.faces();
    let copies: BTreeSet<SolidCopy> = instances.iter().map(PlacedInstance::copy).collect();
    assert_eq!(copies.len(), instances.len(), "one copy, one scope");
    let counts = topo::test_support::arena_counts(&body);
    assert_eq!(
        (counts.faces, counts.edges, counts.vertices),
        (
            origins.faces().count(),
            origins.edges().count(),
            origins.vertices().count()
        )
    );
    // No two cells of the tree's files answer alike.
    assert_eq!(
        tied(origins.faces().map(|(_, o)| (o.instance, &o.origin))),
        None
    );
    assert_eq!(
        tied(origins.edges().map(|(_, o)| (o.instance, &o.origin))),
        None
    );
    assert_eq!(
        tied(origins.vertices().map(|(_, o)| (o.instance, &o.origin))),
        None
    );
    Some(())
}

/// What `text` imports to: the origins and the instances of its solids.
fn solid(text: &str) -> (CellOrigins, Vec<PlacedInstance>) {
    let read = import_step(text, &ImportOptions::default(), Tol::witness()).unwrap();
    let StepImport::Solid {
        origins, instances, ..
    } = read
    else {
        panic!("a solid")
    };
    (origins, instances)
}

/// Every STEP file under `dir`.
fn step_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            step_files(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))
        {
            out.push(path);
        }
    }
}

fn fixtures<const N: usize>(names: [&str; N]) -> [PathBuf; N] {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    names.map(|name| dir.join(name))
}

/// Small files that give each answer of a seam, a pole, a merge and a join.
#[test]
fn a_seamed_a_wrapped_and_a_merged_body_are_answered() {
    sweep(
        &fixtures([
            "band/band_a.stp",
            "freecad/sphere.step",
            "seam-region/side_cut_equator_split.step",
        ]),
        &[
            "face merged",
            "edge joined",
            "edge a seam",
            "edge a meridian",
            "edge a wrap",
            "vertex singular",
            "division at a seam",
            "division at a wrap edge",
        ],
    );
}

/// Two seams that import gives to faces far down their shell's list. A
/// vertex where one ends says which.
#[test]
fn a_division_at_a_seam_says_whose_seam() {
    sweep(
        &fixtures(["band/ftc11_uref_off.stp"]),
        &["division at a seam"],
    );
}

/// A small file whose edges and faces are divided at their knots.
#[test]
fn a_body_divided_at_its_knots_is_answered() {
    sweep(
        &fixtures(["c0-knot/ridge_u.step"]),
        &[
            "face a piece",
            "side of a knot line measured",
            "edge a piece",
            "edge on a knot line",
            "division at a curve's knot",
        ],
    );
}

/// A face whose knot lines each cross one of its edges twice. Both of its
/// lines and all of its stretches tell its pieces apart: the cap below the
/// first line, the band between, and the two corners above the second.
#[test]
fn a_piece_states_every_line_and_every_stretch() {
    let [path] = fixtures(["c0-knot/line_crosses_twice.step"]);
    let (origins, _) = solid(&std::fs::read_to_string(path).unwrap());
    let mut pieces: Vec<(Vec<usize>, usize)> = origins
        .faces()
        .filter_map(|(_, o)| match &o.origin {
            FaceOrigin::Of(FaceSource::Piece { borders, keeps, .. }) => {
                Some((borders.iter().map(|(l, _)| l.knot).collect(), keeps.len()))
            }
            _ => None,
        })
        .collect();
    pieces.sort();
    let both = vec![1, 2];
    assert_eq!(
        pieces,
        [(vec![1], 1), (both, 5), (vec![2], 2), (vec![2], 2)]
    );
    let later = origins.vertices().filter(|(_, o)| {
        let VertexOrigin::Division { at, .. } = &o.origin else {
            return false;
        };
        matches!(at, Division::KnotLine { crossing: 1, .. })
    });
    assert_eq!(later.count(), 2);
}

/// A bore's rim that import divides where a neighbour's seam ends on it, and
/// joins again across the vertex the file states: it is the file's edge.
#[test]
fn an_edge_divided_and_joined_again_is_the_files_edge() {
    let [path] = fixtures(["band/band_a180.stp"]);
    let (origins, _) = solid(&std::fs::read_to_string(path).unwrap());
    for id in [117, 127] {
        let whole = EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::Stated(id)));
        let so = origins.edges().filter(|(_, o)| o.origin == whole);
        assert_eq!(so.count(), 1, "#{id}");
    }
}

/// The part's representation is placed by #188 in one that #197 and #206
/// place, in one that #211 and #220 place; #229 places the first in the root
/// too. Each copy says its holders from the nearest out.
#[test]
fn holders_are_the_nearest_first() {
    let [path] = fixtures(["nested/two_levels.step"]);
    let (_, instances) = solid(&std::fs::read_to_string(path).unwrap());
    let held: BTreeSet<Vec<u64>> = instances
        .iter()
        .map(PlacedInstance::copy)
        .filter(|copy| copy.solid == 162 && copy.placed_by[0] == 188)
        .map(|copy| copy.placed_by[1..].to_vec())
        .collect();
    let through = [[197, 211], [197, 220], [206, 211], [206, 220]];
    let mut want = BTreeSet::from(through.map(Vec::from));
    want.insert(vec![229]);
    assert_eq!(held, want);
}

/// Every STEP file in the tree.
#[test]
fn every_cell_of_every_file_is_answered() {
    let mut files = Vec::new();
    step_files(
        &test_utils::source::repo_root(env!("CARGO_MANIFEST_DIR")).join("crates"),
        &mut files,
    );
    files.sort();
    assert!(files.len() > 100, "{files:#?}");
    sweep(&files, &KINDS);
}

/// Judges each cell of each body of `files`, which give each kind of answer
/// in `kinds`. A file that refuses at the uncertainty it declares is read again
/// at coarser ones.
fn sweep(files: &[PathBuf], kinds: &[&str]) {
    let mut tally = Tally::default();
    let (mut refused, mut wrong) = (Vec::new(), Vec::new());
    for path in files {
        let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        let started = std::time::Instant::now();
        let read = [None, Some(2e-7), Some(1e-5)].into_iter().find(|&eps_in| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                judge(&text, &ImportOptions { eps_in }, &mut tally).is_some()
            }))
            .unwrap_or_else(|_| {
                wrong.push(path);
                true
            })
        });
        println!(
            "{:8.2?} {read:?} {} {:?}",
            started.elapsed(),
            path.display(),
            tally.0
        );
        if read.is_none() {
            refused.push(path);
        }
    }
    println!(
        "{} files, {} refused: {refused:#?}\n{tally:#?}",
        files.len(),
        refused.len()
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    // The sweep is no empty one: it judged each kind of answer.
    for &kind in kinds {
        assert!(tally.0.contains_key(kind), "no file has a {kind}");
    }
}

/// The kinds of answer that the tree's files give between them.
const KINDS: [&str; 21] = [
    "side of a knot line measured",
    "face stated",
    "face a piece",
    "face merged",
    "face measured",
    "edge stated",
    "a closed edge that closes at a division",
    "edge a piece",
    "edge joined",
    "edge a seam",
    "edge a meridian",
    "edge a wrap",
    "edge on a knot line",
    "edge measured",
    "vertex stated",
    "vertex singular",
    "division at a curve's knot",
    "division at a knot line",
    "a line's later crossing",
    "division at a seam",
    "division at a wrap edge",
];

/// `twobody_importexport` with its sphere put in a sub-assembly at +10 mm,
/// and the sub-assembly placed twice in the root, at +100 mm and +200 mm.
fn a_subassembly_twice() -> String {
    let outer = |rel: u64, x: f64, occurrence: u64| {
        let [map, frame, at, shape, link] = [1, 2, 3, 4, 5].map(|k| rel + k);
        format!(
            "#{rel} = ( REPRESENTATION_RELATIONSHIP('','',#9300,#10) \
             REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{map}) \
             SHAPE_REPRESENTATION_RELATIONSHIP() );\n\
             #{map} = ITEM_DEFINED_TRANSFORMATION('','',#11,#{frame});\n\
             #{frame} = AXIS2_PLACEMENT_3D('',#{at},#17,#18);\n\
             #{at} = CARTESIAN_POINT('',({x:?},0.,0.));\n\
             #{occurrence} = NEXT_ASSEMBLY_USAGE_OCCURRENCE('3','again','',#5,#31,$);\n\
             #{shape} = PRODUCT_DEFINITION_SHAPE('Placement','outer',#{occurrence});\n\
             #{link} = CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{rel},#{shape});\n"
        )
    };
    let text = crate::common::freecad_fixture("twobody_importexport")
        .replace(
            "#224 = ( REPRESENTATION_RELATIONSHIP('','',#205,#10) ",
            "#224 = ( REPRESENTATION_RELATIONSHIP('','',#205,#9300) ",
        )
        .replace(
            "#20 = CARTESIAN_POINT('',(0.,0.,0.));",
            "#20 = CARTESIAN_POINT('',(10.,0.,0.));",
        );
    let end = text.rfind("ENDSEC;").unwrap();
    format!(
        "{}#9300 = SHAPE_REPRESENTATION('',(#11),#23);\n{}{}{}",
        &text[..end],
        outer(9400, 100.0, 9450),
        outer(9500, 200.0, 9550),
        &text[end..]
    )
}

/// Two copies of a sub-assembly hold one occurrence of its part. The two
/// instances of the part are told apart by what holds them, and each cell of
/// both is answered under its own.
#[test]
fn a_part_in_a_subassembly_placed_twice_is_two_instances() {
    let text = a_subassembly_twice();
    let mut tally = Tally::default();
    judge(&text, &ImportOptions::default(), &mut tally).expect("it imports");
    let imported = import_step(&text, &ImportOptions::default(), Tol::witness()).unwrap();
    let StepImport::Solid {
        instances, origins, ..
    } = imported
    else {
        panic!("a solid");
    };
    let [block, first, second] = instances.as_slice() else {
        panic!("a block and two balls: {instances:?}");
    };
    assert_eq!(block.within, []);
    assert_eq!(
        (first.solid, first.occurrence, first.relationship),
        (second.solid, second.occurrence, second.relationship),
        "the occurrence inside the sub-assembly is one"
    );
    let held = |i: &PlacedInstance| -> Vec<_> {
        i.within
            .iter()
            .map(|h| (h.relationship, h.transform, h.occurrence))
            .collect()
    };
    assert_eq!(held(first), [(9400, 9401, Some(9450))]);
    assert_eq!(held(second), [(9500, 9501, Some(9550))]);
    let of = |i: usize| -> Vec<_> {
        let mut faces: Vec<_> = origins
            .faces()
            .filter(|(_, o)| o.instance == i)
            .map(|(_, o)| o.origin.clone())
            .collect();
        faces.sort();
        faces
    };
    assert_eq!(of(1), of(2), "two copies of one record answer alike");
    assert!(!of(1).is_empty());
}
