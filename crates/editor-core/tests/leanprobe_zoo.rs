//! REVIEW PROBE (never merged): `topo::query::face_lean` against a dense
//! sampling of each trimmed face that reads nothing of `lean.rs`: the
//! tessellation's triangles place the samples and give the material side,
//! and the carrier's normal is worked out here by kind.

use crate::blocks::{block, block_on};
use crate::fixture::{self, ang, insert, len};
use editor_core::{
    Bodies, BodyRead, BooleanValue, EvalOptions, Evaluation, Formula, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    ValuePayload, all_edges,
};
use geom::{Surface, SurfaceKind};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use topo::query::{LeanRun, face_lean};

pub type Doc = ProfileDoc;
type Loops = Vec<LoopProgram<Formula>>;
pub type Build = Box<dyn Fn() -> (Doc, RecipeNodeId)>;

fn doc() -> Doc {
    ProfileDoc::empty_derived("leanprobe", Tol::witness())
}

pub fn eval(doc: &Doc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn profile(doc: Doc, loops: Loops) -> (Doc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    )
}

pub fn extruded(loops: Loops, by: f64) -> (Doc, RecipeNodeId) {
    let (doc, p) = profile(doc(), loops);
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(by),
        },
    )
}

pub fn revolved(loops: Loops, angle: Formula) -> (Doc, RecipeNodeId) {
    let (doc, p) = profile(doc(), loops);
    insert(
        doc,
        fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), angle),
    )
}

pub fn polygon(points: &[(f64, f64)]) -> LoopProgram<Formula> {
    LoopProgram::polygon(points.iter().copied()).unwrap()
}

pub fn pt(x: f64, y: f64) -> [Formula; 2] {
    [len(x), len(y)]
}

pub fn line(x: f64, y: f64) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(pt(x, y)))
}

pub fn arc(c: (f64, f64), to: (f64, f64), ccw: bool) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Center {
        c: pt(c.0, c.1),
        winding: if ccw {
            profile::ArcSweep::Ccw
        } else {
            profile::ArcSweep::Cw
        },
        target: ProgramTarget::Point(pt(to.0, to.1)),
    })
}

/// A flat of half-width `half` closed by an arc of radius 1 over it.
pub fn keyhole(half: f64, below: f64) -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::At(pt(-half, -below)),
        ProgramStep::LineTo(ProgramTarget::Point(pt(half, -below))),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Start,
        }),
    ])
}

pub fn at_rest(ev: &Evaluation<f64>, at: RecipeNodeId) -> Option<&topo::AtRestBody<f64>> {
    match ev.value(at).map(|v| &v.payload) {
        Some(ValuePayload::Body(b)) => Some(b.holding().at_f64()),
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => {
            Some(body.holding().at_f64())
        }
        _ => None,
    }
}

/// A 1 m cube filleted on the edges `of` keeps.
fn rounded(of: impl Fn([f64; 3], [f64; 3]) -> bool, radius: f64) -> (Doc, RecipeNodeId) {
    let (doc, cube) = extruded(
        vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])],
        1.0,
    );
    let ev = eval(&doc);
    let table = ev.table_at(cube).unwrap();
    let body = at_rest(&ev, cube).unwrap();
    let edges = all_edges(&ev, cube)
        .into_iter()
        .filter(|edge| {
            let Some(editor_core::names::Entry::Unique(found)) = table.lookup(edge) else {
                panic!("a box's edge is one edge");
            };
            let editor_core::names::EntityKey::Edge(key) = found.key else {
                panic!("an edge names an edge");
            };
            let curve = body.edge(key).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            let [a, b] = [t0, t1].map(|t| curve.carrier().eval(t));
            of([a.x, a.y, a.z], [b.x, b.y, b.z])
        })
        .collect();
    insert(
        doc,
        Node::Fillet {
            radius: len(radius),
            selection: Operand::select(Operand::output(cube, 0), edges),
        },
    )
}

/// The carrier's normal at `x`, off its axis or centre, worked out here.
pub fn carrier_normal(s: &Surface<f64>, x: Point3<f64>) -> Option<Vec3<f64>> {
    let frame = s.frame()?;
    let a = frame.axis();
    let d = x - frame.origin();
    let h = d.dot(a);
    let out = d - a * h;
    let rho = out.norm();
    Some(match s {
        Surface::Plane { .. } => a,
        Surface::Cylinder { .. } => {
            if rho < 1e-9 {
                return None;
            }
            out * (1.0 / rho)
        }
        Surface::Sphere { .. } => {
            let l = d.norm();
            if l < 1e-9 {
                return None;
            }
            d * (1.0 / l)
        }
        Surface::Cone { half_angle, .. } => {
            if rho < 1e-7 {
                return None;
            }
            let (sn, cs) = half_angle.sin_cos();
            out * (cs / rho) - a * (sn * h.signum())
        }
        Surface::Torus { ring, .. } => {
            if rho < 1e-9 {
                return None;
            }
            let t = d - out * (ring.major_radius() / rho);
            let l = t.norm();
            if l < 1e-9 {
                return None;
            }
            t * (1.0 / l)
        }
        _ => return None,
    })
}

pub struct FaceSamples {
    pub face: topo::FaceKey,
    pub kind: SurfaceKind,
    /// The material normal at each sample.
    pub normals: Vec<Vec3<f64>>,
    pub points: Vec<Point3<f64>>,
    pub same_sense: bool,
    pub diam: f64,
    /// Whether the sample is a vertex of the mesh, a point of the face
    /// itself.
    pub exact: Vec<bool>,
}

pub fn sample_faces(body: &topo::AtRestBody<f64>, chordal: f64, n: u32) -> Vec<FaceSamples> {
    let mesh = mesh::tessellate(body, chordal, Tol::witness()).expect("the body tessellates");
    let mut all = Vec::new();
    for patch in &mesh.patches {
        let (surface, same_sense) = topo::readback::face_stored_surface(body, patch.face).unwrap();
        let (mut sign, mut points, mut normals) = (0.0, Vec::new(), Vec::new());
        let mut exact = Vec::new();
        for t in &patch.triangles {
            let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
            let tn = (b - a).cross(c - a);
            let centre = a + ((b - a) + (c - a)) * (1.0 / 3.0);
            if let Some(nc) = carrier_normal(&surface, centre) {
                sign += tn.dot(nc);
            }
            for i in 0..=n {
                for j in 0..=(n - i) {
                    let (u, v) = (f64::from(i) / f64::from(n), f64::from(j) / f64::from(n));
                    let p = a + (b - a) * u + (c - a) * v;
                    if let Some(nc) = carrier_normal(&surface, p) {
                        points.push(p);
                        normals.push(nc);
                        exact.push((i == 0 || i == n) && (j == 0 || j == n) || (i == 0 && j == n));
                    }
                }
            }
        }
        let sign = if sign >= 0.0 { 1.0 } else { -1.0 };
        let normals: Vec<_> = normals.into_iter().map(|v| v * sign).collect();
        let diam = points
            .iter()
            .map(|p| (*p - points[0]).norm())
            .fold(0.0, f64::max);
        all.push(FaceSamples {
            face: patch.face,
            kind: surface.kind(),
            normals,
            points,
            same_sense,
            diam,
            exact,
        });
    }
    all
}

pub fn unit(v: Vec3<f64>, band: Band) -> UnitVec3<f64> {
    UnitVec3::new(v * (1.0 / v.norm()), topo::PoseQueryRead::UnitNorm, band).unwrap()
}

pub fn global_pulls(count: u32) -> Vec<Vec3<f64>> {
    let mut pulls = vec![
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 0.0, -1.0),
    ];
    pulls.extend((0..count).map(|k| {
        let y = -1.0 + (f64::from(k) + 0.5) * 2.0 / f64::from(count);
        let (s, c) = (f64::from(k) * 2.399_963).sin_cos();
        let r = (1.0 - y * y).sqrt();
        Vec3::new(r * c, y, r * s)
    }));
    pulls
}

/// Pulls whose silhouette runs through or just beside a point of the face.
fn critical_pulls(f: &FaceSamples) -> Vec<Vec3<f64>> {
    let len = f.normals.len();
    if len == 0 {
        return Vec::new();
    }
    let mut picks = vec![0, len / 4, len / 2, 3 * len / 4, len - 1];
    for axis in 0..3 {
        let key = |n: &Vec3<f64>| [n.x, n.y, n.z][axis];
        let (mut lo, mut hi) = (0, 0);
        for (i, n) in f.normals.iter().enumerate() {
            if key(n) < key(&f.normals[lo]) {
                lo = i;
            }
            if key(n) > key(&f.normals[hi]) {
                hi = i;
            }
        }
        picks.extend([lo, hi]);
    }
    picks.sort_unstable();
    picks.dedup();
    let mut pulls = Vec::new();
    for i in picks {
        let n = f.normals[i];
        let k = if n.x.abs() < 0.6 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let t1 = n.cross(k);
        let t1 = t1 * (1.0 / t1.norm());
        let t2 = n.cross(t1);
        for d in [t1, t2, (t1 + t2) * 0.5_f64.sqrt()] {
            for a in [0.0, 1e-8, -1e-8, 3e-5, -3e-5, 1e-3, -1e-3, 3e-2, -3e-2] {
                let a: f64 = a;
                pulls.push(d * a.cos() + n * a.sin());
            }
        }
        pulls.push(n);
        pulls.push(-n);
    }
    pulls
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum D {
    Leans,
    Not,
    Undecided,
}

pub fn decided(run: &LeanRun<f64>) -> D {
    let t = Tol::witness().get();
    if run.below >= t.k * t.eps {
        D::Leans
    } else if run.above <= t.eps {
        D::Not
    } else {
        D::Undecided
    }
}

pub fn ring() -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::At(pt(1.0, 0.0)),
        line(3.0, 0.0),
        line(3.0, 1.0),
        ProgramStep::Tangent,
        ProgramStep::TangentArcTo(ProgramTarget::Point(pt(2.5, 1.5))),
        line(2.0, 2.5),
        arc((2.0, 2.8), (1.7, 2.8), false),
        line(1.0, 2.8),
        arc((0.0, 2.8), (0.96, 2.52), false),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

pub fn full() -> Formula {
    Formula::turn_over(1).unwrap()
}

pub fn zoo() -> Vec<(&'static str, Build)> {
    let sq = || polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let mut z: Vec<(&'static str, Build)> = Vec::new();
    z.push(("box", Box::new(move || extruded(vec![sq()], 1.0))));
    for (name, draft) in [("draft+", 0.05), ("draft-", -0.05), ("draft-steep", 0.6)] {
        z.push((
            name,
            Box::new(move || {
                extruded(
                    vec![polygon(&[
                        (0.0, 0.0),
                        (1.0, 0.0),
                        (1.0 - draft, 1.0),
                        (0.0, 1.0),
                    ])],
                    0.5,
                )
            }),
        ));
    }
    for (name, mouth) in [("notch-wide", 1.0), ("notch-narrow", 0.25)] {
        z.push((
            name,
            Box::new(move || {
                extruded(
                    vec![polygon(&[
                        (0.0, 0.0),
                        (4.0, 0.0),
                        (4.0, 3.0),
                        (2.0 + mouth, 3.0),
                        (2.5, 1.0),
                        (1.5, 1.0),
                        (2.0 - mouth, 3.0),
                        (0.0, 3.0),
                    ])],
                    1.0,
                )
            }),
        ));
    }
    for (name, half, below) in [
        ("keyhole-half", 1.0, 0.0),
        ("keyhole-over", 0.75_f64.sqrt(), 0.5),
        ("keyhole-under", 0.75_f64.sqrt(), -0.5),
        ("keyhole-sliver", 0.02, -(1.0_f64 - 0.0004).sqrt()),
    ] {
        z.push((
            name,
            Box::new(move || extruded(vec![keyhole(half, below)], 2.0)),
        ));
    }
    z.push((
        "plate-with-hole",
        Box::new(|| {
            extruded(
                vec![
                    polygon(&[(-2.0, -1.5), (2.0, -1.5), (2.0, 1.5), (-2.0, 1.5)]),
                    LoopProgram::circle(0.0, 0.0, 0.5).unwrap(),
                ],
                1.0,
            )
        }),
    ));
    z.push((
        "rod",
        Box::new(|| extruded(vec![LoopProgram::circle(0.0, 0.0, 0.5).unwrap()], 2.0)),
    ));
    z.push(("ring-2rad", Box::new(|| revolved(vec![ring()], ang(2.0)))));
    z.push(("ring-full", Box::new(|| revolved(vec![ring()], full()))));
    z.push((
        "cone-apex",
        Box::new(|| {
            revolved(
                vec![polygon(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)])],
                ang(2.0),
            )
        }),
    ));
    z.push((
        "cone-apex-full",
        Box::new(|| revolved(vec![polygon(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)])], full())),
    ));
    z.push((
        "cone-apex-narrow",
        Box::new(|| revolved(vec![polygon(&[(0.0, 0.0), (0.1, 2.0), (0.0, 2.0)])], full())),
    ));
    z.push((
        "double-cone",
        Box::new(|| {
            revolved(
                vec![polygon(&[(0.0, 0.0), (1.0, 1.0), (0.0, 2.0)])],
                ang(2.0),
            )
        }),
    ));
    let half_disc = || {
        LoopProgram::Chain(vec![
            ProgramStep::At(pt(0.0, -1.0)),
            arc((0.0, 0.0), (0.0, 1.0), true),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    z.push((
        "ball",
        Box::new(move || revolved(vec![half_disc()], full())),
    ));
    z.push((
        "ball-wedge",
        Box::new(move || revolved(vec![half_disc()], ang(1.0))),
    ));
    for (name, major, minor, whole) in [
        ("torus-full", 2.0, 0.5, true),
        ("torus-2rad", 2.0, 0.5, false),
        ("torus-tight", 0.6, 0.5, true),
        ("torus-tight-2rad", 0.6, 0.5, false),
    ] {
        z.push((
            name,
            Box::new(move || {
                revolved(
                    vec![LoopProgram::circle(major, 0.0, minor).unwrap()],
                    if whole { full() } else { ang(2.0) },
                )
            }),
        ));
    }
    z.push((
        "elbow-hollow",
        Box::new(|| {
            revolved(
                vec![
                    LoopProgram::circle(2.0, 0.0, 0.5).unwrap(),
                    LoopProgram::circle(2.0, 0.0, 0.3).unwrap(),
                ],
                ang(2.0),
            )
        }),
    ));
    z.push((
        "countersink",
        Box::new(|| {
            revolved(
                vec![polygon(&[
                    (0.2, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.6, 1.0),
                    (0.2, 0.5),
                ])],
                full(),
            )
        }),
    ));
    z.push((
        "roll",
        Box::new(|| {
            rounded(
                |a, b| a[1] == 0.0 && b[1] == 0.0 && a[2] == 1.0 && b[2] == 1.0,
                0.1,
            )
        }),
    ));
    z.push(("die", Box::new(|| rounded(|_, _| true, 0.1))));
    z.push(("die-fat", Box::new(|| rounded(|_, _| true, 0.45))));
    z.push((
        "pocket",
        Box::new(|| {
            let doc = doc();
            let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 1.0), 0.5);
            let (doc, tool) = block_on(doc, plate, (1.0, 2.0), (0.25, 0.75), 0.2, 1.0);
            insert(
                doc,
                Node::Subtract {
                    from: BodyRead::plain(Operand::Node(plate)),
                    tool: Bodies::spelled(vec![tool.into()]),
                },
            )
        }),
    ));
    z.push((
        "void",
        Box::new(|| {
            let doc = doc();
            let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 3.0), 3.0);
            let (doc, tool) = block_on(doc, plate, (1.0, 2.0), (1.0, 2.0), 1.0, 1.0);
            insert(
                doc,
                Node::Subtract {
                    from: BodyRead::plain(Operand::Node(plate)),
                    tool: Bodies::spelled(vec![tool.into()]),
                },
            )
        }),
    ));
    z.push((
        "low-wall",
        Box::new(|| {
            extruded(
                vec![polygon(&[
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0 - 2e-10, 2e-7),
                    (0.0, 2e-7),
                ])],
                2.0,
            )
        }),
    ));
    z.push((
        "low-wall-mm",
        Box::new(|| {
            extruded(
                vec![polygon(&[
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0 - 3e-10, 1e-5),
                    (0.0, 1e-5),
                ])],
                2.0,
            )
        }),
    ));
    z.push((
        "micro-cone-band",
        Box::new(|| {
            revolved(
                vec![polygon(&[
                    (1.0, 0.0),
                    (2.0, 0.0),
                    (2.0, 5e-6),
                    (1.0 + 5e-10, 5e-6),
                ])],
                full(),
            )
        }),
    ));
    z.push((
        "micro-disc",
        Box::new(|| extruded(vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap()], 5e-6)),
    ));
    z.push((
        "cone-sector",
        Box::new(|| {
            revolved(
                vec![polygon(&[(0.0, 0.0), (1.0, 2.0), (0.0, 2.0)])],
                ang(0.5),
            )
        }),
    ));

    let cut =
        |solid: fn() -> (Doc, RecipeNodeId), xs: (f64, f64), ys: (f64, f64), z0: f64, dz: f64| {
            move || {
                let (doc, solid) = solid();
                let (doc, tool) = block_on(doc, solid, xs, ys, z0, dz);
                insert(
                    doc,
                    Node::Subtract {
                        from: BodyRead::plain(Operand::output(solid, 0)),
                        tool: Bodies::spelled(vec![tool.into()]),
                    },
                )
            }
        };
    fn rod3() -> (Doc, RecipeNodeId) {
        extruded(vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap()], 3.0)
    }
    fn frustum() -> (Doc, RecipeNodeId) {
        revolved(
            vec![polygon(&[(0.3, 0.0), (1.5, 0.0), (0.6, 2.0), (0.3, 2.0)])],
            full(),
        )
    }
    fn ball2() -> (Doc, RecipeNodeId) {
        revolved(
            vec![LoopProgram::Chain(vec![
                ProgramStep::At(pt(0.0, -1.0)),
                arc((0.0, 0.0), (0.0, 1.0), true),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            full(),
        )
    }
    fn torus2() -> (Doc, RecipeNodeId) {
        revolved(vec![LoopProgram::circle(2.0, 0.0, 0.5).unwrap()], full())
    }
    z.push((
        "rod-window",
        Box::new(cut(rod3, (0.5, 1.5), (-0.3, 0.3), 1.0, 1.0)),
    ));
    z.push((
        "rod-slot",
        Box::new(cut(rod3, (-1.5, 1.5), (-0.3, 0.3), 1.0, 1.0)),
    ));
    z.push((
        "rod-flat",
        Box::new(cut(rod3, (0.8, 1.5), (-1.5, 1.5), 0.5, 2.0)),
    ));
    z.push((
        "frustum-window",
        Box::new(cut(frustum, (0.5, 2.0), (0.8, 1.2), -0.2, 0.4)),
    ));
    z.push((
        "ball-window",
        Box::new(cut(ball2, (0.5, 1.5), (-0.2, 0.2), -0.2, 0.4)),
    ));
    z.push((
        "torus-window",
        Box::new(cut(torus2, (2.2, 3.0), (-0.2, 0.2), -0.2, 0.4)),
    ));
    z.push((
        "wedge-thin",
        Box::new(|| extruded(vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1e-4)])], 1.0)),
    ));
    z.push((
        "wedge-thinner",
        Box::new(|| extruded(vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 3e-8)])], 1e-3)),
    ));
    z.push((
        "sliver-plate",
        Box::new(|| {
            extruded(
                vec![polygon(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2e-6), (0.0, 1e-6)])],
                1.0,
            )
        }),
    ));
    z.push((
        "comb",
        Box::new(|| {
            extruded(
                vec![polygon(&[
                    (0.0, 0.0),
                    (3.0, 0.0),
                    (3.2, 1.0),
                    (2.4, 1.0),
                    (2.3, 0.2),
                    (1.7, 0.2),
                    (1.5, 1.0),
                    (0.9, 1.0),
                    (0.8, 0.2),
                    (0.4, 0.3),
                    (0.3, 1.0),
                    (-0.2, 1.0),
                ])],
                0.5,
            )
        }),
    ));
    z.push((
        "slotted-plate",
        Box::new(|| {
            extruded(
                vec![
                    polygon(&[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]),
                    polygon(&[(0.5, 0.5), (0.5, 1.5), (1.5, 1.5), (1.5, 0.5)]),
                    polygon(&[(2.0, 0.9), (2.0, 1.1), (3.5, 1.1), (3.5, 0.9)]),
                ],
                0.3,
            )
        }),
    ));
    z.push((
        "cyl-sector-thin",
        Box::new(|| {
            revolved(
                vec![polygon(&[(1.0, 0.0), (1.2, 0.0), (1.2, 1.0), (1.0, 1.0)])],
                ang(0.3),
            )
        }),
    ));
    z.push((
        "cone-sliver",
        Box::new(|| {
            revolved(
                vec![polygon(&[(1.0, 0.0), (1.5, 0.0), (1.2, 1.5), (1.0, 1.5)])],
                ang(0.05),
            )
        }),
    ));
    z.push((
        "torus-sliver",
        Box::new(|| revolved(vec![LoopProgram::circle(2.0, 0.0, 0.5).unwrap()], ang(0.05))),
    ));
    z.push((
        "cone-steep",
        Box::new(|| revolved(vec![polygon(&[(0.0, 0.0), (2.0, 0.2), (0.0, 0.2)])], full())),
    ));
    z.push((
        "cone-needle",
        Box::new(|| {
            revolved(
                vec![polygon(&[(0.0, 0.0), (0.1, 2.0), (0.0, 2.0)])],
                ang(4.0),
            )
        }),
    ));
    z.push((
        "torus-hole-strip",
        Box::new(|| {
            revolved(
                vec![LoopProgram::Chain(vec![
                    ProgramStep::At(pt(0.13946950299855743, 0.19470917115432526)),
                    arc(
                        (0.6, 0.0),
                        (0.13946950299855743, -0.19470917115432526),
                        true,
                    ),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])],
                ang(2.0),
            )
        }),
    ));
    z.push((
        "torus-hole-half",
        Box::new(|| {
            revolved(
                vec![LoopProgram::Chain(vec![
                    ProgramStep::At(pt(0.6, 0.5)),
                    arc((0.6, 0.0), (0.6, -0.5), true),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])],
                ang(2.0),
            )
        }),
    ));
    z.push((
        "torus-hole-half-wide",
        Box::new(|| {
            revolved(
                vec![LoopProgram::Chain(vec![
                    ProgramStep::At(pt(1.0, 0.5)),
                    arc((1.0, 0.0), (1.0, -0.5), true),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])],
                ang(1.0),
            )
        }),
    ));
    z
}

/// **What the micro faces read along the axes and a few tilts.**
#[test]
fn micro_faces_read() {
    let band = Band::linear(Tol::witness()).unwrap();
    for (name, build) in zoo() {
        if !name.starts_with("micro") {
            continue;
        }
        let Some(body) = built(name, &*build) else {
            continue;
        };
        for (face, _) in body.faces() {
            let (surface, same) = topo::readback::face_stored_surface(&body, face).unwrap();
            for p in [
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1e-4, 0.0, 1.0),
                Vec3::new(1e-4, 1.0, 0.0),
            ] {
                let pull = unit(p, band);
                let read = face_lean(&body, face, pull, band);
                println!(
                    "MICRO {name} {:?}{} {face:?} pull {p:?}: {read:?} => {:?}",
                    surface.kind(),
                    if same { "" } else { "~" },
                    read.as_ref()
                        .map(|r| (decided(&r.with), decided(&r.against)))
                );
            }
        }
    }
}

/// The body `build` makes, or `None` where it does not build.
pub fn built(name: &str, build: &dyn Fn() -> (Doc, RecipeNodeId)) -> Option<topo::AtRestBody<f64>> {
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (doc, at) = build();
        let ev = eval(&doc);
        let body = at_rest(&ev, at).cloned();
        if body.is_none() {
            println!("ZOO {name}: no body: {:?}", ev.stand(at));
        }
        body
    }));
    match made {
        Ok(Some(body)) => Some(body),
        _ => {
            println!("ZOO {name}: SKIPPED (did not build)");
            None
        }
    }
}

#[derive(Default)]
struct Tally {
    calls: usize,
    leans: usize,
    not: usize,
    undecided: usize,
    unread: usize,
    false_lean: usize,
    missed_lean: usize,
    refuse_far_zero: usize,
    refuse_far_pos: usize,
    refuse_near: usize,
    crossed: usize,
    below_over: usize,
}

/// **Every answer against the samples.** Prints; fails only on a wrong
/// answer.
#[test]
fn the_zoo_against_dense_samples() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let only = std::env::var("ZOO_ONLY").ok();
    let verbose = std::env::var("ZOO_VERBOSE").is_ok();
    let mut wrong = Vec::new();
    for (name, build) in zoo() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let Some(body) = built(name, &*build) else {
            continue;
        };
        let started = std::time::Instant::now();
        let faces = sample_faces(&body, 2e-3, 3);
        let mut by_kind: std::collections::BTreeMap<String, Tally> = Default::default();
        let mut shown = 0;
        for f in &faces {
            let tally = by_kind
                .entry(format!(
                    "{:?}{}",
                    f.kind,
                    if f.same_sense { "" } else { "~" }
                ))
                .or_default();
            let mut pulls = global_pulls(40);
            pulls.extend(critical_pulls(f));
            for p in pulls {
                let pull = unit(p, band);
                let e = pull.get();
                let read = match face_lean(&body, f.face, pull, band) {
                    Ok(read) => read,
                    Err(why) => {
                        tally.unread += 1;
                        if tally.unread == 1 {
                            println!("ZOO {name} {:?} {:?}: unread {why}", f.kind, f.face);
                        }
                        continue;
                    }
                };
                let (mut smax, mut smin) = (f64::NEG_INFINITY, f64::INFINITY);
                // The rise along the pull of the part leaning each way.
                let mut rise = [(f64::INFINITY, f64::NEG_INFINITY); 2];
                let (mut vmax, mut vmin) = (f64::NEG_INFINITY, f64::INFINITY);
                for ((n, x), exact) in f.normals.iter().zip(&f.points).zip(&f.exact) {
                    let s = n.dot(e);
                    smax = smax.max(s);
                    smin = smin.min(s);
                    if *exact {
                        vmax = vmax.max(s);
                        vmin = vmin.min(s);
                    }
                    let h = (*x - Point3::origin()).dot(e);
                    let side = usize::from(s < 0.0);
                    if s != 0.0 {
                        rise[side] = (rise[side].0.min(h), rise[side].1.max(h));
                    }
                }
                for (way, run, most, rise, most_exact) in [
                    ("with", read.with, smax, rise[0], vmax),
                    ("against", read.against, -smin, rise[1], -vmin),
                ] {
                    // No steepest line of the part is longer than its rise
                    // over the least it climbs a metre.
                    let most_run = if most > 0.0 && most < 0.9 {
                        most * (rise.1 - rise.0 + 4e-3) / (1.0 - most * most).sqrt()
                    } else {
                        f64::INFINITY
                    };
                    tally.calls += 1;
                    let d = decided(&run);
                    let mut flag = None;
                    if !(run.below <= run.above) {
                        tally.crossed += 1;
                        flag = Some("CROSSED");
                    }
                    if run.below > 1.05 * most_run + 1e-8 {
                        tally.below_over += 1;
                        flag = Some("BELOW-OVER");
                        println!("  (most run {most_run:e})");
                    }
                    match d {
                        D::Leans => {
                            tally.leans += 1;
                            if most <= 1e-9 {
                                tally.false_lean += 1;
                                flag = Some("FALSE-LEAN");
                            }
                        }
                        D::Not => {
                            tally.not += 1;
                            if most_exact > 1e-3 {
                                tally.missed_lean += 1;
                                flag = Some("MISSED-LEAN");
                            }
                        }
                        D::Undecided => {
                            tally.undecided += 1;
                            if most < -1e-3 {
                                tally.refuse_far_zero += 1;
                                flag = Some("REFUSE-FAR-ZERO");
                            } else if most > 1e-2 {
                                tally.refuse_far_pos += 1;
                                flag = Some("REFUSE-FAR-POS");
                            } else {
                                tally.refuse_near += 1;
                                if verbose {
                                    flag = Some("refuse-near");
                                }
                            }
                        }
                    }
                    if let Some(flag) = flag {
                        let line = format!(
                            "{flag} {name} {:?}{} {:?} {way} pull [{:.9}, {:.9}, {:.9}] below {:e} above {:e} most-sine {:e} diam {:.3e}",
                            f.kind,
                            if f.same_sense { "" } else { "~" },
                            f.face,
                            e.x,
                            e.y,
                            e.z,
                            run.below,
                            run.above,
                            most,
                            f.diam
                        );
                        if matches!(flag, "FALSE-LEAN" | "MISSED-LEAN" | "CROSSED") {
                            wrong.push(line.clone());
                        }
                        if shown < 40 || verbose {
                            println!("{line}");
                            shown += 1;
                        }
                    }
                }
            }
        }
        for (kind, t) in &by_kind {
            println!(
                "ZOO {name:18} {kind:10} ways {:6} leans {:6} not {:6} undecided {:5} (far-zero {} far-pos {} near {}) unread {} false-lean {} missed-lean {} crossed {} below-over {}",
                t.calls,
                t.leans,
                t.not,
                t.undecided,
                t.refuse_far_zero,
                t.refuse_far_pos,
                t.refuse_near,
                t.unread,
                t.false_lean,
                t.missed_lean,
                t.crossed,
                t.below_over
            );
        }
        println!(
            "ZOO {name}: {} faces, {:.1}s",
            faces.len(),
            started.elapsed().as_secs_f64()
        );
    }
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// `angle` as the representative within half a turn of `near`.
fn beside(angle: f64, near: f64) -> f64 {
    let turn = core::f64::consts::TAU;
    angle - turn * ((angle - near) / turn).round()
}

/// The chart point of `x` on a surface of revolution.
fn chart(surface: &Surface<f64>, x: Point3<f64>) -> (f64, f64) {
    let frame = surface.frame().unwrap();
    let (a, u) = (frame.axis(), frame.u_ref());
    let d = x - frame.origin();
    let (h, p, q) = (d.dot(a), d.dot(u), d.dot(a.cross(u)));
    let v = match surface {
        Surface::Cylinder { .. } => h,
        Surface::Cone { half_angle, .. } => h / half_angle.cos(),
        Surface::Sphere { radius, .. } => (h / radius.get()).clamp(-1.0, 1.0).asin(),
        Surface::Torus { ring, .. } => h.atan2(p.hypot(q) - ring.major_radius()),
        _ => panic!("not a surface of revolution"),
    };
    let round = if matches!(surface, Surface::Cone { .. }) && h < 0.0 {
        (-q).atan2(-p)
    } else {
        q.atan2(p)
    };
    (round, v)
}

/// The run of a face that is a rectangle of its chart, marched along its
/// steepest lines from a grid: the farthest any runs while the material
/// normal (worked out here) leans along `e`, and the greatest sine met.
fn marched(
    body: &topo::Body<f64>,
    face: topo::FaceKey,
    e: Vec3<f64>,
    sign: f64,
    grid: u32,
    step: f64,
) -> (f64, f64) {
    let (surface, _) = topo::readback::face_stored_surface(body, face).unwrap();
    let surface = &surface;
    let mut rim = Vec::new();
    for (key, _) in body.edges() {
        let (a, b) = topo::readback::edge_sides(body, key).unwrap().faces();
        if a == face || b == face {
            let curve = body.edge(key).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            rim.extend(
                (0..=20).map(|k| curve.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 20.0)),
            );
        }
    }
    let middle = rim
        .iter()
        .fold(Vec3::zero(), |s, p| s + (*p - Point3::origin()))
        * (1.0 / rim.len() as f64);
    let at = chart(surface, Point3::origin() + middle);
    let on: Vec<(f64, f64)> = rim
        .iter()
        .map(|&p| {
            let (u, v) = chart(surface, p);
            let round = matches!(surface, Surface::Torus { .. });
            (beside(u, at.0), if round { beside(v, at.1) } else { v })
        })
        .collect();
    let range = |of: &dyn Fn(&(f64, f64)) -> f64| {
        on.iter()
            .map(of)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| {
                (l.min(x), h.max(x))
            })
    };
    let ((u0, u1), (v0, v1)) = (range(&|p| p.0), range(&|p| p.1));
    let (mut far, mut most) = (0.0_f64, f64::NEG_INFINITY);
    for i in 0..=grid {
        for j in 0..=grid {
            let part = |k: u32| (f64::from(k) / f64::from(grid)).clamp(1e-9, 1.0 - 1e-9);
            let start = (u0 + (u1 - u0) * part(i), v0 + (v1 - v0) * part(j));
            let mut run = 0.0;
            for way in [step, -step] {
                let ((mut u, mut v), mut before) = (start, None::<(f64, Vec3<f64>)>);
                while u >= u0 && u <= u1 && v >= v0 && v <= v1 {
                    let on = surface.eval(u, v);
                    let Some(n) = carrier_normal(surface, on) else {
                        break;
                    };
                    let s = n.dot(e) * sign;
                    most = most.max(s);
                    let up = e - n * (n.dot(e));
                    let turned = before.is_some_and(|(_, last)| up.dot(last) < 0.0);
                    if s <= 0.0 || up.norm() < 1e-6 || turned {
                        break;
                    }
                    run += before.map_or(0.0, |(was, _)| was.min(s) * step);
                    before = Some((s, up));
                    let along = up * (way / up.norm());
                    let (su, sv) = (surface.deriv_u(u, v), surface.deriv_v(u, v));
                    u += along.dot(su) / su.norm_squared();
                    v += along.dot(sv) / sv.norm_squared();
                }
            }
            far = far.max(run);
        }
    }
    (far, most)
}

/// **Both bounds against a marched run**, over more pulls and more rings
/// than the unit's own row.
#[test]
fn the_bounds_against_a_marched_run() {
    let band = Band::linear(Tol::witness()).unwrap();
    let only = std::env::var("ZOO_ONLY").ok();
    let pulls_n: u32 = std::env::var("MARCH_PULLS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(120);
    let (mut under, mut over) = (Vec::new(), Vec::new());
    for (name, build) in zoo() {
        if ![
            "ring-2rad",
            "torus-2rad",
            "torus-tight-2rad",
            "elbow-hollow",
            "ball-wedge",
            "cone-apex",
        ]
        .contains(&name)
            || only.as_ref().is_some_and(|o| !name.contains(o.as_str()))
        {
            continue;
        }
        let Some(body) = built(name, &*build) else {
            continue;
        };
        let faces = sample_faces(&body, 2e-2, 1);
        let mut worst: std::collections::BTreeMap<String, (f64, f64, usize)> = Default::default();
        for f in &faces {
            if f.kind == SurfaceKind::Plane {
                continue;
            }
            // The material side, from the mesh's winding.
            let (surface, _) = topo::readback::face_stored_surface(&body, f.face).unwrap();
            let sign = carrier_normal(&surface, f.points[0]).map_or(1.0, |n| {
                if n.dot(f.normals[0]) >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            });
            let mut pulls = global_pulls(pulls_n);
            // And pulls a little off the frame's axes, where a silhouette
            // is a rim or near it.
            for a in [1e-3_f64, 3e-2, 0.2] {
                for (x, y, z) in [
                    (1.0, a, 0.0),
                    (0.0, 1.0, a),
                    (a, 0.0, 1.0),
                    (1.0, -a, a),
                    (a, 1.0, -a),
                    (-a, a, 1.0),
                    (-1.0, a, 0.0),
                    (0.0, -1.0, a),
                    (a, 0.0, -1.0),
                ] {
                    pulls.push(Vec3::new(x, y, z));
                }
            }
            for p in pulls {
                let pull = unit(p, band);
                let Ok(read) = face_lean(&body, f.face, pull, band) else {
                    continue;
                };
                for (way, run, e) in [
                    ("with", read.with, pull.get()),
                    ("against", read.against, -pull.get()),
                ] {
                    let (truth, _) = marched(&body, f.face, e, sign, 10, 5e-3);
                    let key = format!("{:?}{}", f.kind, if f.same_sense { "" } else { "~" });
                    let w = worst.entry(key).or_insert((f64::INFINITY, 0.0, 0));
                    w.2 += 1;
                    if truth > 1e-4 {
                        w.0 = w.0.min(run.above / truth);
                        w.1 = w.1.max(run.below / truth);
                    }
                    let what = format!(
                        "{name} {:?}{} {:?} {way} pull [{:.6}, {:.6}, {:.6}] below {:e} above {:e} marched {truth:e}",
                        f.kind,
                        if f.same_sense { "" } else { "~" },
                        f.face,
                        e.x,
                        e.y,
                        e.z,
                        run.below,
                        run.above
                    );
                    if run.above < 0.995 * truth - 1e-6 {
                        under.push(format!("ABOVE-UNDER {what}"));
                    }
                    if run.below > 1.05 * truth + 2e-3 {
                        // Marched again, finer, before it is called over.
                        let (finer, _) = marched(&body, f.face, e, sign, 40, 1e-3);
                        if run.below > 1.05 * finer + 2e-3 {
                            over.push((
                                run.below / finer,
                                format!(
                                    "BELOW-OVER x{:.2} {what} finer {finer:e}",
                                    run.below / finer
                                ),
                            ));
                        }
                    }
                }
            }
        }
        for (kind, (least_above, most_below, n)) in &worst {
            println!(
                "MARCH {name:18} {kind:10} ways {n:5} least above/marched {least_above:.3} most below/marched {most_below:.3}"
            );
        }
    }
    println!(
        "MARCH: {} above-under, {} below-over",
        under.len(),
        over.len()
    );
    over.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut seen: std::collections::BTreeMap<String, usize> = Default::default();
    for line in under.iter().take(60) {
        println!("{line}");
    }
    for (_, line) in &over {
        let key: String = line
            .split(' ')
            .skip(2)
            .take(3)
            .collect::<Vec<_>>()
            .join(" ");
        let n = seen.entry(key).or_default();
        *n += 1;
        if *n <= 5 {
            println!("{line}");
        }
    }
    for (key, n) in &seen {
        println!("MARCH below-over {key}: {n}");
    }
    assert!(
        under.is_empty(),
        "{} readings from above are under the marched run",
        under.len()
    );
}

pub fn eval_boxed(doc: &Doc) -> Evaluation<geom_core::Interval> {
    editor_core::evaluate::<geom_core::Interval>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// **The atom, end to end**: every planar face of each body as the pull,
/// each of the four leans asked at `f64` and at the interval scalar, and
/// the `f64` answer held against the samples wherever they are clear.
#[test]
fn the_atom_at_both_scalars_against_samples() {
    use editor_core::{
        EntityKind, GeomPred, Lean, NamePat, SelectRefusal, Selector, StableName, all_faces,
        select_where,
    };
    const WAYS: [Lean; 4] = [Lean::With, Lean::Against, Lean::Parallel, Lean::Both];
    let only = std::env::var("ZOO_ONLY").ok();
    let boxed = std::env::var("ZOO_NO_BOXED").is_err();
    let selector = Selector::of(NamePat::of_kind(EntityKind::Face));
    let (mut wrong, mut differ, mut refused_clear) = (Vec::new(), Vec::new(), Vec::new());
    for (name, build) in zoo() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (doc, at) = build();
            let ev = eval(&doc);
            at_rest(&ev, at).is_some().then_some((doc, at, ev))
        }));
        let Ok(Some((doc, at, ev))) = made else {
            println!("ATOM {name}: SKIPPED");
            continue;
        };
        let started = std::time::Instant::now();
        let evi = boxed.then(|| eval_boxed(&doc));
        let body = at_rest(&ev, at).unwrap();
        let table = ev.table_at(at).unwrap();
        let key_of = |n: &StableName| match table.lookup(n) {
            Some(editor_core::names::Entry::Unique(found)) => match found.key {
                editor_core::names::EntityKey::Face(k) => Some(k),
                _ => None,
            },
            _ => None,
        };
        let samples = sample_faces(body, 2e-3, 3);
        let of = |n: &StableName| {
            let k = key_of(n)?;
            samples.iter().find(|s| s.face == k)
        };
        let names = all_faces(&ev, at);
        let (mut asked, mut refusals, mut checked) = (0, 0, 0);
        for pull in &names {
            let Some(p) = of(pull) else { continue };
            if p.kind != SurfaceKind::Plane {
                continue;
            }
            let e = p.normals[0];
            // What the samples say of each face, where they are clear:
            // (leans with, leans against).
            let clear = |n: &StableName| -> Option<[bool; 2]> {
                let f = of(n)?;
                let (mut all_max, mut all_min) = (f64::NEG_INFINITY, f64::INFINITY);
                let (mut v_max, mut v_min) = (f64::NEG_INFINITY, f64::INFINITY);
                for (nrm, exact) in f.normals.iter().zip(&f.exact) {
                    let s = nrm.dot(e);
                    all_max = all_max.max(s);
                    all_min = all_min.min(s);
                    if *exact {
                        v_max = v_max.max(s);
                        v_min = v_min.min(s);
                    }
                }
                let way = |most_all: f64, most_exact: f64| {
                    if most_exact > 2e-2 && f.diam > 1e-2 {
                        Some(true)
                    } else if most_all < -1e-3 || all_max.abs().max(all_min.abs()) < 1e-12 {
                        Some(false)
                    } else {
                        None
                    }
                };
                Some([way(all_max, v_max)?, way(-all_min, -v_min)?])
            };
            for lean in WAYS {
                let rule = [GeomPred::FaceLean {
                    pull: pull.clone(),
                    leans: editor_core::LeanSet::just(lean),
                }];
                let got = select_where(
                    &ev,
                    at,
                    &selector,
                    &rule,
                    &doc.var_env::<f64>(),
                    Tol::witness(),
                );
                asked += 1;
                if let Some(evi) = &evi {
                    let goti = select_where(
                        evi,
                        at,
                        &selector,
                        &rule,
                        &doc.var_env::<geom_core::Interval>(),
                        Tol::witness(),
                    );
                    let same = match (&got, &goti) {
                        (Ok(a), Ok(b)) => a == b,
                        (Err(_), Err(_)) => true,
                        _ => false,
                    };
                    if !same {
                        differ.push(format!(
                            "SCALARS-DIFFER {name} pull {e:?} {lean:?}: f64 {:?} interval {:?}",
                            got.as_ref().map(Vec::len).map_err(|e| format!("{e:?}")
                                .chars()
                                .take(160)
                                .collect::<String>()),
                            goti.as_ref().map(Vec::len).map_err(|e| format!("{e:?}")
                                .chars()
                                .take(160)
                                .collect::<String>())
                        ));
                    }
                }
                let wants = match lean {
                    Lean::With => [true, false],
                    Lean::Against => [false, true],
                    Lean::Parallel => [false, false],
                    Lean::Both => [true, true],
                };
                match got {
                    Ok(found) => {
                        for n in &names {
                            let Some(truth) = clear(n) else { continue };
                            checked += 1;
                            if found.contains(n) != (truth == wants) {
                                let f = of(n).unwrap();
                                wrong.push(format!(
                                    "WRONG-ANSWER {name} pull {e:?} {lean:?}: {:?} {:?} samples say (with, against) = {truth:?}, selected {}",
                                    f.kind,
                                    f.face,
                                    found.contains(n)
                                ));
                            }
                        }
                    }
                    Err(SelectRefusal::InBand {
                        name: who, read, ..
                    }) => {
                        refusals += 1;
                        if let Some(truth) = clear(&who) {
                            // A way that already rules the face out leaves
                            // nothing in doubt.
                            let f = of(&who).unwrap();
                            refused_clear.push(format!(
                                "REFUSED-CLEAR {name} pull {e:?} {lean:?}: {:?} {:?} ({read:?}) samples say (with, against) = {truth:?}; face_lean {:?}",
                                f.kind,
                                f.face,
                                face_lean(body, f.face, unit(e, Band::linear(Tol::witness()).unwrap()), Band::linear(Tol::witness()).unwrap())
                            ));
                        }
                    }
                    Err(other) => {
                        refusals += 1;
                        println!(
                            "ATOM {name} pull {e:?} {lean:?}: {}",
                            format!("{other:?}").chars().take(200).collect::<String>()
                        );
                    }
                }
            }
        }
        println!(
            "ATOM {name:18} asked {asked:4} refused {refusals:3} face answers checked {checked:5} ({:.1}s)",
            started.elapsed().as_secs_f64()
        );
    }
    for line in wrong.iter().chain(&differ).chain(&refused_clear).take(120) {
        println!("{line}");
    }
    println!(
        "ATOM: {} wrong, {} scalar differences, {} refusals of a clear face",
        wrong.len(),
        differ.len(),
        refused_clear.len()
    );
    assert!(wrong.is_empty() && differ.is_empty());
}

/// A turn about no axis of the world's, and a step away.
fn turns() -> [editor_core::Frame; 2] {
    [
        editor_core::Frame {
            columns: [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]],
            translation: [310.3, -120.7, 77.1],
        },
        editor_core::Frame {
            columns: [[0.0, 0.6, 0.8], [-1.0, 0.0, 0.0], [0.0, -0.8, 0.6]],
            translation: [-3.25, 14.5, 0.125],
        },
    ]
}

/// **A turned copy answers as the body does**: every planar face as the
/// pull, each lean, asked of the body and of two turned copies.
#[test]
fn turned_copies_answer_alike() {
    use editor_core::{
        EntityKind, GeomPred, Lean, NamePat, Selector, all_faces, face_carrier_kind, select_where,
    };
    const WAYS: [Lean; 4] = [Lean::With, Lean::Against, Lean::Parallel, Lean::Both];
    let only = std::env::var("ZOO_ONLY").ok();
    let selector = Selector::of(NamePat::of_kind(EntityKind::Face));
    let mut differ = Vec::new();
    for (name, build) in zoo() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (doc, at) = build();
            let (doc, a) = fixture::in_world(doc, Operand::output(at, 0), &turns()[0]);
            let (doc, b) = fixture::in_world(doc, Operand::output(at, 0), &turns()[1]);
            let ev = eval(&doc);
            let ok = [a, b].iter().all(|n| ev.table_at(*n).is_some());
            ok.then_some((doc, at, [a, b], ev))
        }));
        let Ok(Some((doc, at, copies, ev))) = made else {
            println!("TURN {name}: SKIPPED");
            continue;
        };
        let (mut asked, mut refused) = (0, 0);
        let same_body = copies
            .iter()
            .all(|c| match (at_rest(&ev, at), at_rest(&ev, *c)) {
                (Some(a), Some(b)) => std::ptr::eq(a, b),
                _ => false,
            });
        let same_points = copies
            .iter()
            .all(|c| match (at_rest(&ev, at), at_rest(&ev, *c)) {
                (Some(a), Some(b)) => a.edges().zip(b.edges()).all(|((k, _), (l, _))| {
                    let at = |body: &topo::AtRestBody<f64>, key| {
                        let curve = body.edge(key).unwrap().certified().unwrap();
                        let p = curve.carrier().eval(curve.params().0);
                        [p.x, p.y, p.z]
                    };
                    at(a, k) == at(b, l)
                }),
                _ => false,
            });
        println!(
            "TURN {name}: the copies hold the body itself: {same_body}; an edge of each starts at the same coordinates: {same_points}"
        );
        for pull in all_faces(&ev, at) {
            if face_carrier_kind(&ev, at, &pull) != Ok(SurfaceKind::Plane) {
                continue;
            }
            for lean in WAYS {
                let ask = |node| {
                    select_where(
                        &ev,
                        node,
                        &selector,
                        &[GeomPred::FaceLean {
                            pull: pull.clone(),
                            leans: editor_core::LeanSet::just(lean),
                        }],
                        &doc.var_env::<f64>(),
                        Tol::witness(),
                    )
                    .map(|found| found.len())
                    .map_err(|e| format!("{e:?}").chars().take(60).collect::<String>())
                };
                let still = ask(at);
                asked += 1;
                refused += usize::from(still.is_err());
                for (k, copy) in copies.iter().enumerate() {
                    let turned = ask(*copy);
                    if turned != still {
                        differ.push(format!(
                            "TURN-DIFFERS {name} copy {k} {lean:?}: still {still:?} turned {turned:?}"
                        ));
                    }
                }
            }
        }
        println!("TURN {name:18} asked {asked:4} refused {refused}");
    }
    for line in differ.iter().take(80) {
        println!("{line}");
    }
    println!("TURN: {} differ", differ.len());
    assert!(differ.is_empty());
}

/// One body, one pull from the environment: each face's reading, its
/// samples' sines and its marched run.
#[test]
fn one_reading() {
    let band = Band::linear(Tol::witness()).unwrap();
    let Ok(which) = std::env::var("ONE_BODY") else {
        return;
    };
    let pull: Vec<f64> = std::env::var("ONE_PULL")
        .unwrap()
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    let march = std::env::var("ONE_MARCH").is_ok();
    for (name, build) in zoo() {
        if name != which {
            continue;
        }
        let body = built(name, &*build).unwrap();
        let pull = unit(Vec3::new(pull[0], pull[1], pull[2]), band);
        for f in sample_faces(&body, 2e-3, 3) {
            let (surface, _) = topo::readback::face_stored_surface(&body, f.face).unwrap();
            let e = pull.get();
            let (mut smax, mut smin) = (f64::NEG_INFINITY, f64::INFINITY);
            let (mut hmin, mut hmax) = (f64::INFINITY, f64::NEG_INFINITY);
            for (n, exact) in f.normals.iter().zip(&f.exact) {
                if *exact {
                    smax = smax.max(n.dot(e));
                    smin = smin.min(n.dot(e));
                }
            }
            if let Some(frame) = surface.frame() {
                for x in &f.points {
                    let h = (*x - frame.origin()).dot(frame.axis());
                    hmin = hmin.min(h);
                    hmax = hmax.max(h);
                }
            }
            let sign = carrier_normal(&surface, f.points[0]).map_or(1.0, |n| {
                if n.dot(f.normals[0]) >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            });
            println!(
                "ONE {name} {:?}{} {:?} heights on its axis [{hmin:.4}, {hmax:.4}] vertex sines [{smin:.6}, {smax:.6}] sign {sign}: {:?}",
                f.kind,
                if f.same_sense { "" } else { "~" },
                f.face,
                face_lean(&body, f.face, pull, band)
            );
            if march && f.kind != SurfaceKind::Plane {
                println!(
                    "    marched with {:?} against {:?}",
                    marched(&body, f.face, e, sign, 10, 5e-3),
                    marched(&body, f.face, -e, sign, 10, 5e-3)
                );
            }
        }
    }
}

/// The reading at the interval scalar beside the `f64` one, face by face,
/// for one body and one pull (`ONE_BODY`, `ONE_PULL`).
#[test]
fn one_reading_boxed() {
    use geom_core::Interval;
    let band = Band::linear(Tol::witness()).unwrap();
    let Ok(which) = std::env::var("ONE_BODY") else {
        return;
    };
    let pull: Vec<f64> = std::env::var("ONE_PULL")
        .unwrap()
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    for (name, build) in zoo() {
        if name != which {
            continue;
        }
        let (doc, at) = build();
        let (ev, evi) = (eval(&doc), eval_boxed(&doc));
        let plain = at_rest(&ev, at).unwrap();
        let boxed = match evi.value(at).map(|v| &v.payload) {
            Some(ValuePayload::Body(b)) => b.body(),
            Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => body.body(),
            _ => panic!("no body at the interval scalar"),
        };
        let e = unit(Vec3::new(pull[0], pull[1], pull[2]), band);
        let v = e.get();
        let ei = UnitVec3::new(
            Vec3::new(
                <Interval as geom_core::Real>::from_f64(v.x),
                <Interval as geom_core::Real>::from_f64(v.y),
                <Interval as geom_core::Real>::from_f64(v.z),
            ),
            topo::PoseQueryRead::UnitNorm,
            band,
        )
        .unwrap();
        for ((f, _), (g, _)) in plain.faces().zip(boxed.faces()) {
            let kind = topo::readback::face_carrier_kind(plain, f).unwrap();
            println!("BOXED {name} {kind:?} {f:?}");
            println!("    f64      {:?}", face_lean(plain, f, e, band));
            println!("    interval {:?}", face_lean(boxed, g, ei, band));
        }
    }
}
