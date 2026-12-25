//! Probes of PR 10782, reviewer R1: a flag's side against a box model of
//! the solid, flag and pivot mates against a reference written here, and
//! the lanes at an aligned line.

use super::*;
use editor_core::analysis::{BoxAxis, ParamBox};
use geom_core::linalg::Mat3;
use std::collections::BTreeMap;
use std::sync::Arc;

type Inside = fn([f64; 3]) -> bool;

fn within(q: [f64; 3], lo: [f64; 3], hi: [f64; 3]) -> bool {
    (0..3).all(|k| lo[k] < q[k] && q[k] < hi[k])
}

/// A plate with a blind pocket, a through hole, a notch across its front
/// edge and a boss standing on it.
fn solid(q: [f64; 3]) -> bool {
    (within(q, [0.0, 0.0, 0.0], [4.0, 3.0, 1.0])
        && !within(q, [1.0, 1.0, 0.5], [2.0, 2.0, 2.0])
        && !within(q, [2.5, 0.5, -1.0], [3.0, 1.0, 2.0])
        && !within(q, [1.5, -1.0, 0.6], [2.25, 0.3, 2.0]))
        || within(q, [3.0, 1.5, 0.9], [3.5, 2.5, 1.5])
}
fn mirrored(q: [f64; 3]) -> bool {
    solid([-q[0], q[1], q[2]])
}

fn boxed(doc: ProfileDoc, lo: [f64; 3], hi: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let (x, y) = (hi[0] - lo[0], hi[1] - lo[1]);
    let (doc, b) = prism(
        doc,
        &[(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)],
        hi[2] - lo[2],
    );
    in_the_world(doc, b, lo)
}

fn in_the_world(doc: ProfileDoc, b: RecipeNodeId, at: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = copy_of(doc, b);
    let values = editor_core::Placed::of(
        &doc,
        vec![],
        TargetAxis::ALL
            .into_iter()
            .zip(at)
            .map(|(a, by)| (Coord::slide(a), len(by)))
            .collect(),
    );
    (fixture::write_bundle(doc, copy, values.bundle()).0, copy)
}

fn build(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, plate) = prism(doc, &[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)], 1.0);
    let mut doc = doc;
    let mut body = plate;
    let mut space = None;
    for (lo, hi) in [
        ([1.0, 1.0, 0.5], [2.0, 2.0, 2.0]),
        ([2.5, 0.5, -1.0], [3.0, 1.0, 2.0]),
        ([1.5, -1.0, 0.6], [2.25, 0.3, 2.0]),
    ] {
        let (d, tool) = boxed(doc, lo, hi);
        // Every operand in the world.
        let d = if space.is_none() {
            let (d, stood) = in_the_world(d, body, [0.0; 3]);
            body = stood;
            space = Some(());
            d
        } else {
            d
        };
        let (d, cut) = fixture::insert(
            d,
            Node::Subtract {
                from: BodyRead::plain(Operand::output(body, 0)),
                tool: editor_core::Bodies::spelled(vec![BodyRead::plain(Operand::output(tool, 0))]),
            },
        );
        doc = d;
        body = cut;
    }
    let (doc, boss) = boxed(doc, [3.0, 1.5, 0.9], [3.5, 2.5, 1.5]);
    fixture::insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![
                BodyRead::plain(Operand::output(body, 0)),
                BodyRead::plain(Operand::output(boss, 0)),
            ]),
        },
    )
}

/// One bounding pair of a flat face and a straight edge: the names, the
/// edge's midpoint, the outward normal and the side the box model says
/// the face lies on.
#[derive(Clone)]
struct Pair {
    face: StableName,
    edge: StableName,
    mid: Vec3<f64>,
    n: Vec3<f64>,
    side: Vec3<f64>,
}

fn pairs(doc: &ProfileDoc, body: RecipeNodeId, inside: Inside) -> (Vec<Pair>, usize) {
    let ev = fixture::run(doc, &EvalOptions::default());
    let value = ev.usable(body).unwrap_or_else(|e| panic!("{e:?}"));
    let b = value.payload.one_body().flatten().expect("a body");
    let b = b.body();
    let table = ev.table_at(body).expect("a table");
    let faces = editor_core::all_faces(&ev, body);
    let inn = |q: Vec3<f64>| inside([q.x, q.y, q.z]);
    let mut out = Vec::new();
    let mut edges = 0;
    for edge in editor_core::all_edges(&ev, body) {
        let Some(editor_core::names::Entry::Unique(found)) = table.lookup(&edge) else {
            panic!("one edge")
        };
        let editor_core::names::EntityKey::Edge(key) = found.key else {
            panic!("an edge")
        };
        let sides = topo::readback::edge_sides(b, key).expect("sides");
        let ends: Vec<Vec3<f64>> = {
            let e = b.get_edge(key).unwrap();
            [e.he_plus, e.he_minus]
                .map(|he| {
                    topo::readback::vertex_point(b, b.get_half_edge(he).unwrap().start).unwrap()
                        - Point3::origin()
                })
                .to_vec()
        };
        edges += 1;
        let mid = (ends[0] + ends[1]) * 0.5;
        let along = ends[1] - ends[0];
        let along = along * (1.0 / along.norm());
        for face in &faces {
            let Some(editor_core::names::Entry::Unique(f)) = table.lookup(face) else {
                continue;
            };
            let editor_core::names::EntityKey::Face(k) = f.key else {
                panic!("a face")
            };
            if sides.plus.face != k && sides.minus.face != k {
                continue;
            }
            let f = editor_core::face_frame(&ev, body, face).expect("a frame");
            let n = f.axis * f.sense.signed(1.0);
            let e = 1e-3;
            // The face lies where the solid is behind the plane and not
            // in front of it.
            let across = n.cross(along);
            let lies = |s: Vec3<f64>| {
                inn(mid + s * e - n * (e * 0.1)) && !inn(mid + s * e + n * (e * 0.1))
            };
            let side = match (lies(across), lies(-across)) {
                (true, false) => across,
                (false, true) => -across,
                both => panic!("{both:?} at {mid:?} n {n:?}"),
            };
            out.push(Pair {
                face: face.clone(),
                edge: edge.clone(),
                mid,
                n,
                side,
            });
        }
    }
    (out, edges)
}

#[test]
fn r1_every_edge_of_every_flat_face_gives_the_side_the_solid_says() {
    let (doc, body) = build(empty("r1_sides"));
    let own = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(body, 0),
        &editor_core::Frame::IDENTITY,
        Tol::witness(),
    );
    let (doc, mirror) = fixture::insert(
        doc,
        Node::Mirror {
            body: BodyRead::plain(Operand::output(body, 0)),
            plane: RoleRead::through(own, PoseRole::Yz),
        },
    );
    for (body, inside) in [(body, solid as Inside), (mirror, mirrored as Inside)] {
        let (all, edges) = pairs(&doc, body, inside);
        assert_eq!(all.len(), 2 * edges);
        eprintln!("{} pairs over {edges} edges", all.len());
        for some in all.chunks(24) {
            let defs: Vec<_> = some
                .iter()
                .map(|p| (flag(body, &p.face, &p.edge), PoseRole::Line))
                .collect();
            for (p, got) in some.iter().zip(values(&doc, body, &defs)) {
                let [line, side, normal, foot] = flag_parts(got);
                assert!(close(normal, p.n), "{normal:?} {:?}", p.n);
                assert!(close(side, p.side), "at {:?}: {side:?} {:?}", p.mid, p.side);
                assert!(close(line, p.side.cross(p.n)), "at {:?}", p.mid);
                assert!((p.mid - foot).cross(line).norm() < 1e-9);
            }
        }
        // An edge of no other face: refused wherever it is not bounding.
        let mut defs = Vec::new();
        for (i, p) in all.iter().enumerate().step_by(5) {
            let q = &all[(i * 7 + 13) % all.len()];
            if !all.iter().any(|r| r.face == p.face && r.edge == q.edge) {
                defs.push((flag(body, &p.face, &q.edge), PoseRole::Line));
            }
        }
        for got in values(&doc, body, &defs) {
            assert!(
                matches!(
                    got,
                    Err(NodeErrorKind::PoseRead {
                        fault: PoseReadFault::NotOfTheFace { .. },
                        ..
                    })
                ),
                "{got:?}"
            );
        }
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0
    }
    fn n(&mut self, n: usize) -> usize {
        (((self.f() + 1.0) / 2.0) * n as f64) as usize % n
    }
}

/// A flag as the reference holds it: a point, its line, side and normal.
#[derive(Clone, Copy, Debug)]
struct Ref {
    at: Vec3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    n: Vec3<f64>,
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// Written as an edge's flag or a cut, `by` flipped or not; the authored
/// pose and the reference's.
fn some_flag(rng: &mut Rng, body: RecipeNodeId, all: &[Pair]) -> (Operand, Ref) {
    let a = &all[rng.n(all.len())];
    if rng.n(2) == 0 {
        return (
            flag(body, &a.face, &a.edge),
            Ref {
                at: a.mid,
                u: a.side.cross(a.n),
                v: a.side,
                n: a.n,
            },
        );
    }
    let b = loop {
        let b = &all[rng.n(all.len())];
        if b.n.cross(a.n).norm() > 0.1 {
            break b;
        }
    };
    let turned = rng.n(2) == 0;
    let m = if turned { -b.n } else { b.n };
    let by = plane(body, &b.face);
    let by = if turned { fixture::flip(by) } else { by };
    // The point of plane a nearest b.mid's plane along a's in-plane normal.
    let across = unit(m - a.n * a.n.dot(m));
    let t = (b.mid - a.mid).dot(m) / across.dot(m);
    let v = -across;
    (
        cut(plane(body, &a.face), by),
        Ref {
            at: a.mid + across * t,
            u: v.cross(a.n),
            v,
            n: a.n,
        },
    )
}

/// **Random flag mates against `T_to · T_on⁻¹`**, each side an edge's flag
/// or a cut, flipped or not, slid by a number along the target's own
/// line.
#[test]
fn r1_random_flag_mates_stand_where_the_reference_says() {
    let (doc, body) = build(empty("r1_flags"));
    let (all, _) = pairs(&doc, body, solid);
    let (doc, target) = copy_of(doc, body);
    let values_ = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.3)),
        (Coord::slide(TargetAxis::Y), len(-0.7)),
        (Coord::slide(TargetAxis::Z), len(1.1)),
        (Coord::spin(TargetAxis::X), ang(0.2)),
        (Coord::spin(TargetAxis::Z), ang(0.4)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, target, values_.bundle());
    let to_at = stands(&doc, target);
    let (doc, copy) = copy_of(doc, body);
    let mut rng = Rng(0x1234_5678_9abc);
    for round in 0..60 {
        let (on, a) = some_flag(&mut rng, body, &all);
        let (to, b) = some_flag(&mut rng, target, &all);
        let (f_on, f_to) = (rng.n(2) == 0, rng.n(2) == 0);
        let by = 2.0 * rng.f();
        let side = |op: Operand, f: bool| if f { fixture::flip(op) } else { op };
        let mate = fixture::mate(side(on, f_on), side(to, f_to));
        let (got, _) = fixture::mated(doc.clone(), copy, mate, &[(Coord::Slide(None), len(by))]);
        let got = stands(&got, copy);
        let turned = |r: Ref, f: bool| {
            if f {
                Mat3::from_cols(-r.u, r.v, -r.n)
            } else {
                Mat3::from_cols(r.u, r.v, r.n)
            }
        };
        let r = to_at.linear * turned(b, f_to) * turned(a, f_on).transpose();
        let own = to_at.linear * b.u;
        let on_line = to_at.transform_point(Point3::origin() + b.at) - Point3::origin();
        let t = on_line - r * a.at;
        let t = t - own * own.dot(t) + own * by;
        for (x, y) in [
            (got.linear.c0, r.c0),
            (got.linear.c1, r.c1),
            (got.linear.c2, r.c2),
            (got.translation, t),
        ] {
            assert!(
                (x - y).norm() < 1e-9,
                "{round}: {x:?} {y:?} {a:?} {b:?} {f_on} {f_to}"
            );
        }
    }
}

/// Two spellings of one pose: the cut turned over, and the first plane
/// turned over inside the cut. What a slide does on each.
#[test]
fn r1_two_spellings_of_one_turned_cut() {
    let (doc, base, stood) = stood_base(empty("r1_spell"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let side = over.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let foot = || cut(plane(body, &bottom), plane(body, &side));
    let outer = fixture::flip(cut(plane(stood, &top), plane(stood, &front)));
    let inner = cut(fixture::flip(plane(stood, &top)), plane(stood, &front));
    let [a, b] = [outer.clone(), inner.clone()].map(|to| {
        [0.0, 0.5].map(|by| {
            let (d, _) = fixture::mated(
                doc.clone(),
                copy,
                fixture::mate(foot(), to.clone()),
                &[(Coord::Slide(None), len(by))],
            );
            stands(&d, copy)
        })
    });
    eprintln!("SPELL by 0: {:?} {:?}", a[0].translation, b[0].translation);
    eprintln!("SPELL by .5: {:?} {:?}", a[1].translation, b[1].translation);
    eprintln!(
        "SPELL turn same {} ; at 0 same {}; at .5 same {}",
        close(a[1].linear.c0, b[1].linear.c0) && close(a[1].linear.c2, b[1].linear.c2),
        close(a[0].translation, b[0].translation),
        close(a[1].translation, b[1].translation)
    );
    // A plane mate reading a cut's plane through a flip inside the cut.
    let rest = |to: Operand| {
        written(
            &doc,
            copy,
            vec![Mate {
                on: plane(body, &bottom).into(),
                to: RoleRead::through(to, PoseRole::Plane),
                sensed: Some(Sensed {
                    sense: MateSense::Same,
                    orient: Orientation::IDENTITY,
                }),
            }],
            vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, ang(0.0)),
            ],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    };
    eprintln!("ROLE outer flip: {:?}", rest(outer));
    eprintln!("ROLE inner flip: {:?}", rest(inner));
}

fn named(n: &str, d: editor_core::Dimension) -> Formula {
    Formula::named(editor_core::VarName::new(n).unwrap(), d)
}

fn declare(doc: ProfileDoc, n: &str, d: editor_core::Dimension, at: f64) -> ProfileDoc {
    fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: editor_core::VarName::new(n).unwrap(),
            def: editor_core::VarDecl::Free(editor_core::FreeVar::continuous(d, at)),
        },
    )
    .0
}

/// The base stood in the world turned by `a` about z, and a block or a
/// rod mated to it by `kind`, at `s`.
fn driven(kind: usize, a: f64, s: f64) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::Dimension as D;
    let doc = declare(empty("r1_lanes"), "a", D::Angle, a);
    let doc = declare(doc, "s", if kind == 1 { D::Angle } else { D::Length }, s);
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, stood) = copy_of(doc, base);
    let stand = editor_core::Placed::of(
        &doc,
        vec![],
        vec![
            (Coord::slide(TargetAxis::X), len(0.3)),
            (Coord::slide(TargetAxis::Y), len(0.6)),
            (Coord::spin(TargetAxis::Z), named("a", D::Angle)),
        ],
    );
    let (doc, _) = fixture::write_bundle(doc, stood, stand.bundle());
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let front_face = under.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (mate, coord, by) = match kind {
        0 => (
            fixture::mate(
                flag(body, &bottom, &low),
                fixture::flip(flag(stood, &top, &front)),
            ),
            Coord::Slide(None),
            named("s", D::Length),
        ),
        // A pivot whose axis is horizontal, turned with the base.
        1 => {
            let corner = under.vertex([4.0, 0.0, 1.0]);
            let tip = over.vertex([2.0, 0.0, 0.0]);
            let back = over.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
            (
                fixture::same(
                    pivot_at(body, &back, &tip),
                    pivot_at(stood, &front_face, &corner),
                ),
                Coord::SPIN,
                named("s", D::Angle),
            )
        }
        2 => (
            fixture::mate(
                flag(body, &bottom, &low),
                fixture::flip(cut(plane(stood, &top), plane(stood, &front_face))),
            ),
            Coord::Slide(None),
            named("s", D::Length),
        ),
        // An axis mate of the same line, the shipped neighbour.
        _ => (
            fixture::same(
                fixture::axis(cell(body, &low)),
                fixture::axis(cell(stood, &front)),
            ),
            Coord::Slide(None),
            named("s", D::Length),
        ),
    };
    let (doc, _) = fixture::mated(doc, copy, mate, &[(coord, by)]);
    (doc, copy)
}

fn whole<T: editor_core::test_support::AnyEvaluate>(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    o: &EvalOptions,
) -> Result<Vec<T>, String> {
    let ev = editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        o,
        Tol::witness(),
    );
    let at = ev
        .usable(placement)
        .map_err(|e| format!("{e:?} {:?}", ev.node_error(placement)))?
        .motion
        .ok_or("no motion")?
        .to_affine();
    let (l, t) = (at.linear, at.translation);
    Ok([l.c0, l.c1, l.c2, t]
        .into_iter()
        .flat_map(|c| [c.x, c.y, c.z])
        .collect())
}

/// Derivatives by both parameters, at an aligned and a turned base, in
/// both dual lanes, against central differences.
#[test]
fn r1_dual_tangents_match_differences() {
    let mut bad = Vec::new();
    for kind in 0..4 {
        for a in [0.0, 0.3, std::f64::consts::FRAC_PI_2] {
            let s = 0.45;
            let (doc, copy) = driven(kind, a, s);
            for var in ["a", "s"] {
                let h = 1e-6;
                let at = |d: f64| {
                    let (a, s) = if var == "a" { (a + d, s) } else { (a, s + d) };
                    let (doc, copy) = driven(kind, a, s);
                    whole::<f64>(&doc, copy, &EvalOptions::default()).unwrap()
                };
                let want: Vec<f64> = at(h)
                    .iter()
                    .zip(at(-h))
                    .map(|(p, m)| (p - m) / (2.0 * h))
                    .collect();
                let o = EvalOptions {
                    seeding: doc
                        .var_named(var)
                        .map_or_else(editor_core::Seeding::default, editor_core::Seeding::one),
                    ..EvalOptions::default()
                };
                let miss = |got: Vec<f64>| {
                    got.iter()
                        .zip(&want)
                        .map(|(g, w)| (g - w).abs())
                        .fold(0.0, f64::max)
                };
                match whole::<geom_core::Dual64>(&doc, copy, &o) {
                    Ok(g) => {
                        let m = miss(g.iter().map(|d| d.deriv).collect());
                        if m > 1e-6 {
                            bad.push(format!("dual64 kind {kind} a {a} d/d{var}: off {m:e}"));
                        }
                    }
                    Err(e) => bad.push(format!("dual64 kind {kind} a {a} d/d{var}: {e}")),
                }
                match whole::<geom_core::Dual<geom_core::Interval>>(&doc, copy, &o) {
                    Ok(g) => {
                        let m = miss(
                            g.iter()
                                .map(|d| (d.deriv.lo() + d.deriv.hi()) / 2.0)
                                .collect(),
                        );
                        if m > 1e-6 {
                            bad.push(format!(
                                "dual-interval kind {kind} a {a} d/d{var}: off {m:e}"
                            ));
                        }
                    }
                    Err(e) => bad.push(format!("dual-interval kind {kind} a {a} d/d{var}: {e}")),
                }
            }
        }
    }
    for b in &bad {
        eprintln!("TANGENT {b}");
    }
    assert!(bad.is_empty());
}

/// The placement's motion over `o`'s box, in the symbolic lane an analysis
/// runs.
fn over_the_box(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    o: &EvalOptions,
) -> Result<Vec<geom_core::Interval>, String> {
    let dials = editor_core::drive::SymbolicDials::default();
    let (got, _) =
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            editor_core::test_support::evaluate_any::<geom_core::Sym<geom_core::Interval>>(
                doc,
                None,
                &editor_core::CancelToken::new(),
                o,
                Tol::witness(),
            )
            .usable(placement)
            .map_err(|e| format!("{e:?}"))
            .map(|v| {
                let at = v.motion.unwrap().to_affine();
                [at.linear.c0, at.linear.c1, at.linear.c2, at.translation]
                    .into_iter()
                    .flat_map(|c| [c.x.value(), c.y.value(), c.z.value()])
                    .collect::<Vec<_>>()
            })
        });
    got
}

/// Boxes over both parameters hold their members.
#[test]
fn r1_a_box_encloses_its_members() {
    for kind in 0..4 {
        for a in [0.0, 0.3] {
            for wide in [(0.0, 0.1), (1e-4, 0.0), (1e-3, 0.05)] {
                let s = 0.45;
                let (doc, copy) = driven(kind, a, s);
                let axes = [("a", wide.0), ("s", wide.1)]
                    .into_iter()
                    .filter(|&(_, w)| w > 0.0)
                    .map(|(n, w)| {
                        (
                            doc.var_named(n).unwrap(),
                            BoxAxis::Varying { lo: -w, hi: w },
                        )
                    });
                let o = EvalOptions {
                    param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from_iter(axes)))),
                    ..EvalOptions::default()
                };
                match over_the_box(&doc, copy, &o) {
                    Err(e) => eprintln!("BOX kind {kind} a {a} {wide:?}: refused {e}"),
                    Ok(b) => {
                        let width = b.iter().map(|i| i.hi() - i.lo()).fold(0.0, f64::max);
                        eprintln!("BOX kind {kind} a {a} {wide:?}: width {width:e}");
                        for (p, q) in [(-1.0, -1.0), (1.0, -1.0), (0.3, 0.7), (1.0, 1.0)] {
                            let (d, c) = driven(kind, a + p * wide.0, s + q * wide.1);
                            let m = whole::<f64>(&d, c, &EvalOptions::default()).unwrap();
                            for (i, x) in b.iter().zip(m) {
                                assert!(
                                    i.lo() - 1e-13 <= x && x <= i.hi() + 1e-13,
                                    "kind {kind} a {a}: {x} outside {i:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// **A pivot mate beside the axis mate of its two axes**: over all 24
/// orientations and both senses, one refuses where the other does, naming
/// one orientation, and where they stand, they turn the copy alike.
#[test]
fn r1_a_pivot_mate_turns_as_its_axis_mate_does() {
    let mut b = bolted("r1_pivot_axis");
    b.doc = fixture::write_bundle(b.doc, b.stood, editor_core::stand().bundle()).0;
    let rim = |z| Cells::of(&b.doc, b.bolt).edge([0.0, 0.0, z], [0.0, 0.0, 1.0]);
    let hole = Cells::of(&b.doc, b.plate).edge(HOLE, [0.0, 0.0, 1.0]);
    let foot = rim(2.0);
    let mut seen = [0; 2];
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut orients = Vec::new();
    for i in axes {
        for q in 0..4 {
            for j in axes {
                for r in 0..4 {
                    let m = Mat3::rotation_about(v(i), f64::from(q) * std::f64::consts::FRAC_PI_2)
                        * Mat3::rotation_about(v(j), f64::from(r) * std::f64::consts::FRAC_PI_2);
                    let o = Orientation::nearest(&m);
                    if !orients.contains(&o) {
                        orients.push(o);
                    }
                }
            }
        }
    }
    assert_eq!(orients.len(), 24);
    for orient in orients {
        for sense in [MateSense::Same, MateSense::Opposed] {
            let s = Some(Sensed { sense, orient });
            let solve = |mate: Mate<Formula>, extra: &[Slide]| {
                let mut values = vec![(Coord::SPIN, ang(0.7))];
                values.extend_from_slice(extra);
                let (doc, _) = fixture::mated(b.doc.clone(), b.copy, mate, &values);
                let poses = fixture::solve(&doc, &EvalOptions::default(), Tol::witness());
                match poses.fault(b.copy) {
                    Some(MateFault::Backwards { write, .. }) => Err(format!("{write:?}")),
                    Some(f) => Err(format!("other {f}")),
                    None => Ok(poses.relative_map(b.copy).unwrap()),
                }
            };
            let p = solve(
                Mate {
                    on: pivot(b.bolt, &foot).into(),
                    to: pivot(b.stood, &hole).into(),
                    sensed: s,
                },
                &[],
            );
            let a = solve(
                Mate {
                    on: fixture::axis(cell(b.bolt, &foot)).into(),
                    to: fixture::axis(cell(b.stood, &hole)).into(),
                    sensed: s,
                },
                &[(Coord::Slide(None), len(0.0))],
            );
            match (p, a) {
                (Ok(p), Ok(a)) => {
                    seen[0] += 1;
                    assert!(close(p.linear.c0, a.linear.c0) && close(p.linear.c2, a.linear.c2));
                    let off = p.translation - a.translation;
                    assert!(off.cross(p.linear.c2).norm() < 1e-9, "along the line alone");
                }
                (Err(p), Err(a)) => {
                    seen[1] += 1;
                    assert_eq!(p, a);
                }
                (p, a) => panic!("{orient:?} {sense:?}: {p:?} beside {a:?}"),
            }
        }
    }
    eprintln!("PIVOT stood, refused: {seen:?}");
}

/// What the refusals say.
#[test]
fn r1_what_the_refusals_say() {
    let (doc, base, stood) = stood_base(empty("r1_words"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let mate = || {
        fixture::mate(
            flag(body, &bottom, &low),
            fixture::flip(flag(stood, &top, &front)),
        )
    };
    let say = |what: &str, mates: Vec<Mate<Formula>>, vals: Vec<Slide>| match written(
        &doc, copy, mates, vals,
    ) {
        Err(e) => eprintln!("SAY {what} [door]: {e}"),
        Ok(d) => {
            let p = fixture::solve(&d, &EvalOptions::default(), Tol::witness());
            match p.fault(copy) {
                Some(f) => eprintln!("SAY {what} [eval]: {f}"),
                None => eprintln!("SAY {what}: stands {:?}", p.relative_map(copy).unwrap()),
            }
        }
    };
    let zero = || len(0.0);
    say("flag, no value", vec![mate()], vec![]);
    say(
        "flag, slide x",
        vec![mate()],
        vec![(Coord::slide(TargetAxis::X), zero())],
    );
    say(
        "flag, slide and spin",
        vec![mate()],
        vec![(Coord::Slide(None), zero()), (Coord::SPIN, ang(0.0))],
    );
    say(
        "flag, slide and slide x",
        vec![mate()],
        vec![
            (Coord::Slide(None), zero()),
            (Coord::slide(TargetAxis::X), zero()),
        ],
    );
    let end = under.face([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let side = under.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let along =
        |f: &StableName| Coord::SlideAlong(RoleRead::through(plane(stood, f), PoseRole::Normal));
    say(
        "flag, along square",
        vec![mate()],
        vec![(along(&side), len(0.5))],
    );
    say(
        "flag, along square at 0",
        vec![mate()],
        vec![(along(&side), zero())],
    );
    say(
        "flag, along line at 0",
        vec![mate()],
        vec![(along(&end), zero())],
    );
    say(
        "flag, along and slide",
        vec![mate()],
        vec![(along(&end), zero()), (Coord::Slide(None), zero())],
    );
    let tilted = Coord::SlideAlong(RoleRead::through(
        pose(PoseDef::Spin {
            pose: plane(stood, &end).into(),
            about: fixture::axis(cell(stood, &under.edge([4.0, 0.0, 0.0], [0.0, 0.0, 1.0]))).into(),
            by: ang(0.7),
        }),
        PoseRole::Normal,
    ));
    say(
        "flag, along tilted at 0",
        vec![mate()],
        vec![(tilted, zero())],
    );
    say(
        "flag, unflipped",
        vec![fixture::mate(
            flag(body, &bottom, &low),
            flag(stood, &top, &front),
        )],
        vec![(Coord::Slide(None), zero())],
    );
    say(
        "flag and plane",
        vec![
            mate(),
            fixture::opposed(plane(body, &bottom), plane(stood, &top)),
        ],
        vec![(Coord::Slide(None), zero())],
    );
    say(
        "flag beside plane kind",
        vec![fixture::mate(flag(body, &bottom, &low), plane(stood, &top))],
        vec![],
    );
    // A read slide's sense beside a line it runs against, at 0.8.
    say(
        "flag, along line .8",
        vec![mate()],
        vec![(along(&end), len(0.8))],
    );
}

/// Where a second document state is evaluated over the first, a cut's two
/// planes swapped or one turned over is computed again.
#[test]
fn r1_keys_tell_a_cuts_operands_apart() {
    let (doc, base, stood) = stood_base(empty("r1_keys"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let f = [
        under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
        under.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        under.face([0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]),
    ];
    let edge = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let pl = |k: usize| plane(stood, &f[k]);
    let tos = vec![
        cut(pl(0), pl(1)),
        cut(pl(1), pl(0)),
        cut(pl(0), pl(2)),
        cut(pl(0), fixture::flip(pl(1))),
        cut(fixture::flip(pl(0)), pl(1)),
        fixture::flip(cut(pl(0), pl(1))),
        flag(stood, &f[0], &edge),
        flag(stood, &f[1], &edge),
        fixture::flip(flag(stood, &f[1], &edge)),
    ];
    let docs: Vec<_> = tos
        .into_iter()
        .map(|to| {
            fixture::mated(
                doc.clone(),
                copy,
                fixture::mate(flag(body, &bottom, &low), to),
                &[(Coord::Slide(None), len(0.4))],
            )
            .0
        })
        .collect();
    let map = |ev: &editor_core::Evaluation<f64>| {
        format!("{:?}", ev.usable(copy).unwrap().motion.unwrap().to_affine())
    };
    for a in &docs {
        let prior = fixture::run(a, &EvalOptions::default());
        for b in &docs {
            let fresh = fixture::run(b, &EvalOptions::default());
            assert_eq!(map(&fixture::run_with_prior(b, &prior)), map(&fresh));
        }
    }
}

/// How wide a pivot mate's box is over its spin, beside an axis mate of the
/// same two axes, slid to stand the copy in the same place.
#[test]
fn r1_a_pivots_box_beside_its_axis_mates() {
    use editor_core::Dimension as D;
    let widths = [false, true].map(|axis| {
        let doc = declare(empty("r1_width"), "s", D::Angle, 0.45);
        let (doc, base) = prism(doc, &BASE, 1.0);
        let (doc, stood) = copy_of(doc, base);
        let (doc, body, copy) = block(doc);
        let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
        let on = pivot_at(
            body,
            &over.face([0.0; 3], [0.0, -1.0, 0.0]),
            &over.vertex([2.0, 0.0, 0.0]),
        );
        let to = pivot_at(
            stood,
            &under.face([0.0; 3], [0.0, -1.0, 0.0]),
            &under.vertex([4.0, 0.0, 1.0]),
        );
        let role = |op: Operand| {
            if axis {
                RoleRead::through(op, PoseRole::Axis)
            } else {
                op.into()
            }
        };
        let mate = Mate {
            on: role(on),
            to: role(to),
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient: Orientation::IDENTITY,
            }),
        };
        let mut vals = vec![(Coord::SPIN, named("s", D::Angle))];
        if axis {
            vals.push((Coord::Slide(None), len(0.0)));
        }
        let (doc, _) = fixture::mated(doc, copy, mate, &vals);
        let o = EvalOptions {
            param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
                doc.var_named("s").unwrap(),
                BoxAxis::Varying { lo: -0.1, hi: 0.1 },
            )])))),
            ..EvalOptions::default()
        };
        let b = over_the_box(&doc, copy, &o).unwrap();
        b.iter().map(|i| i.hi() - i.lo()).collect::<Vec<_>>()
    });
    eprintln!("WIDTH pivot {:?}\nWIDTH axis  {:?}", widths[0], widths[1]);
}

/// A flag turned over inside the source of a copy, read through the copy:
/// the slide runs as it does on the flag turned over here.
#[test]
fn r1_a_flip_carried_by_a_copy_leaves_the_slide() {
    let (doc, base, stood) = stood_base(empty("r1_carried"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let bottom = over.face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let carried = |p: Operand| {
        pose(PoseDef::Carried {
            copy: Operand::output(stood, 0),
            pose: p.into(),
        })
    };
    let maps = [
        fixture::flip(flag(stood, &top, &front)),
        carried(fixture::flip(flag(base, &top, &front))),
        fixture::flip(carried(flag(base, &top, &front))),
    ]
    .map(|to| {
        let (doc, _) = fixture::mated(
            doc.clone(),
            copy,
            fixture::mate(flag(body, &bottom, &low), to),
            &[(Coord::Slide(None), len(0.6))],
        );
        stands(&doc, copy)
    });
    for m in &maps[1..] {
        assert!(close(m.translation, maps[0].translation), "{maps:?}");
        assert!(close(m.linear.c0, maps[0].linear.c0));
    }
}

/// A flag and a pivot slid, spun, flipped, carried and read through each
/// role, each against the pose moved here.
#[test]
fn r1_a_flag_and_a_pivot_are_moved_whole() {
    let (doc, base, stood) = stood_base(empty("r1_moved"));
    let under = Cells::of(&doc, base);
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let up = under.edge([4.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let tread = under.edge([4.0, 1.0, 1.0], [1.0, 0.0, 0.0]);
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let axis_of = |e: &StableName| fixture::axis(cell(base, e));
    let f = || flag(base, &top, &front);
    let g = || pivot_at(base, &top, &corner);
    // The direction the axis reads, off itself.
    let axis = |e: &StableName| {
        let Ok(PoseValue::Axis(l)) = value(&doc, base, &axis_of(e), PoseRole::Direction) else {
            panic!("an axis")
        };
        (l.foot() - Point3::origin(), l.dir().get())
    };
    let slid = |p: Operand, e: &StableName| {
        pose(PoseDef::Slide {
            pose: p.into(),
            along: axis_of(e).into(),
            by: len(0.3),
        })
    };
    let spun = |p: Operand, e: &StableName| {
        pose(PoseDef::Spin {
            pose: p.into(),
            about: axis_of(e).into(),
            by: ang(0.6),
        })
    };
    let ident = |x: Vec3<f64>| x;
    for (e, name) in [(&up, "up"), (&tread, "tread"), (&front, "front")] {
        let (foot, d) = axis(e);
        let r = Mat3::rotation_about(d, 0.6);
        let at = |x: Vec3<f64>| foot + r * (x - foot);
        let shift = |x: Vec3<f64>| x + d * 0.3;
        let check = |def: Operand,
                     piv: Operand,
                     dir: &dyn Fn(Vec3<f64>) -> Vec3<f64>,
                     point: &dyn Fn(Vec3<f64>) -> Vec3<f64>,
                     what: &str| {
            let [l, s, n, ft] = flag_parts(value(&doc, base, &def, PoseRole::Line));
            assert!(close(l, dir(v([1.0, 0.0, 0.0]))), "{what} {name}");
            assert!(close(s, dir(v([0.0, 1.0, 0.0]))), "{what} {name}");
            assert!(close(n, dir(v([0.0, 0.0, 1.0]))), "{what} {name}");
            assert!(
                (point(v([0.0, 0.0, 1.0])) - ft).cross(l).norm() < 1e-9,
                "{what} {name}"
            );
            let Ok(PoseValue::Pivot { point: p, dir: d }) = value(&doc, base, &piv, PoseRole::Axis)
            else {
                panic!("a pivot")
            };
            assert!(
                close(p - Point3::origin(), point(v([4.0, 0.0, 1.0]))),
                "{what} {name}"
            );
            assert!(close(d.get(), dir(v([0.0, 0.0, 1.0]))), "{what} {name}");
        };
        check(slid(f(), e), slid(g(), e), &ident, &shift, "slid");
        check(spun(f(), e), spun(g(), e), &|x| r * x, &at, "spun");
    }
    let to = stands(&doc, stood);
    let carried = |p: Operand| {
        pose(PoseDef::Carried {
            copy: Operand::output(stood, 0),
            pose: p.into(),
        })
    };
    let [l, s, n, ft] = flag_parts(value(&doc, stood, &carried(f()), PoseRole::Line));
    let c = to.linear;
    assert!(close(l, c.c0) && close(s, c.c1) && close(n, c.c2));
    assert!(
        (to.transform_point(p([0.0, 0.0, 1.0])) - Point3::origin() - ft)
            .cross(l)
            .norm()
            < 1e-9
    );
    let Ok(PoseValue::Pivot { point, dir }) = value(&doc, stood, &carried(g()), PoseRole::Axis)
    else {
        panic!("a pivot")
    };
    assert!(
        close(point - to.transform_point(p([4.0, 0.0, 1.0])), Vec3::zero())
            && close(dir.get(), c.c2)
    );
}

/// A second state whose mate reads one definition through another role is
/// computed again.
#[test]
fn r1_keys_tell_roles_apart() {
    let (doc, base, stood) = stood_base(empty("r1_roles"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let low = over.edge([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let run = |to: RoleRead<Operand>| {
        let mate = Mate {
            on: fixture::axis(cell(body, &low)).into(),
            to,
            sensed: Some(Sensed {
                sense: MateSense::Same,
                orient: Orientation::IDENTITY,
            }),
        };
        let along = Coord::Slide(None);
        fixture::mated(doc.clone(), copy, mate, &[(along, len(0.1))]).0
    };
    let a = run(RoleRead::through(flag(stood, &top, &front), PoseRole::Line));
    let b = run(RoleRead::through(
        pivot_at(stood, &top, &corner),
        PoseRole::Axis,
    ));
    let map = |ev: &editor_core::Evaluation<f64>| {
        format!("{:?}", ev.usable(copy).unwrap().motion.unwrap().to_affine())
    };
    let prior = fixture::run(&a, &EvalOptions::default());
    let fresh = map(&fixture::run(&b, &EvalOptions::default()));
    assert_ne!(map(&prior), fresh);
    assert_eq!(map(&fixture::run_with_prior(&b, &prior)), fresh);
}

/// Random gestures: a standing copy given a flag mate is turned whole and
/// its line's foot is carried to the nearest point of the target's line,
/// the arithmetic `seat_after` had before `FlagSlide`.
#[test]
fn r1d_a_gesture_seats_where_the_old_arithmetic_did() {
    let (doc, body) = build(empty("r1d_seat"));
    let (all, _) = pairs(&doc, body, solid);
    let mut rng = Rng(0x55aa_1234_77);
    for tilt in [0.0, 0.4] {
        let (doc, target) = copy_of(doc.clone(), body);
        let stand = |a: f64, b: f64, t: [f64; 3]| {
            editor_core::Placed::unmated(vec![
                (Coord::slide(TargetAxis::X), len(t[0])),
                (Coord::slide(TargetAxis::Y), len(t[1])),
                (Coord::slide(TargetAxis::Z), len(t[2])),
                (Coord::spin(TargetAxis::X), ang(a)),
                (Coord::spin(TargetAxis::Z), ang(b)),
            ])
        };
        let (doc, _) = fixture::write_bundle(
            doc,
            target,
            stand(tilt, tilt * 1.7, [0.3, -0.7, 1.1]).bundle(),
        );
        let to_at = stands(&doc, target);
        for round in 0..16 {
            let (doc, copy) = copy_of(doc.clone(), body);
            let t = [3.0 * rng.f(), 3.0 * rng.f(), 3.0 * rng.f()];
            let (doc, _) =
                fixture::write_bundle(doc, copy, stand(rng.f(), 3.0 * rng.f(), t).bundle());
            let before = stands(&doc, copy);
            let (on, a) = some_flag(&mut rng, body, &all);
            let (to, b) = some_flag(&mut rng, target, &all);
            let (f_on, f_to) = (rng.n(2) == 0, rng.n(2) == 0);
            let side = |op: Operand, f: bool| if f { fixture::flip(op) } else { op };
            let mut run = Recording::start(&doc, Tol::witness());
            run.constrain(
                copy,
                Mating {
                    on: side(on, f_on).into(),
                    to: side(to, f_to).into(),
                    sensed: None,
                },
                &EvalOptions::default(),
                &editor_core::CancelToken::new(),
            )
            .expect("the gesture writes");
            let got = stands(run.doc(), copy);
            let turned = |r: Ref, f: bool| {
                let s = if f { -1.0 } else { 1.0 };
                Mat3::from_cols(r.u * s, r.v, r.n * s)
            };
            let r = to_at.linear * turned(b, f_to) * turned(a, f_on).transpose();
            let own = to_at.linear * b.u;
            let foot = |at: Vec3<f64>, d: Vec3<f64>| at - d * d.dot(at);
            let foot_on = foot(a.at, a.u);
            let on_line = to_at.transform_point(Point3::origin() + b.at) - Point3::origin();
            let stood = before.transform_point(Point3::origin() + foot_on) - Point3::origin();
            let t = on_line + own * own.dot(stood - on_line) - r * foot_on;
            assert!(
                close(got.linear.c0, r.c0)
                    && close(got.linear.c1, r.c1)
                    && close(got.translation, t),
                "{tilt} {round}: {got:?} beside {t:?}"
            );
        }
    }
}

/// A flag or a plane built at random of cuts, flips, slides and roles, and
/// the same with the flips that turn it over taken out.
struct Nest<'a> {
    rng: Rng,
    body: RecipeNodeId,
    all: &'a [Pair],
}

impl Nest<'_> {
    fn plane(&mut self, deep: usize) -> [RoleRead<Operand>; 2] {
        if deep > 0 && self.rng.n(2) == 0 {
            let [a, b] = self.flag(deep - 1);
            return [a, b].map(|f| RoleRead::through(f, PoseRole::Plane));
        }
        let p = &self.all[self.rng.n(self.all.len())];
        let own = plane(self.body, &p.face);
        let said = if self.rng.n(2) == 0 {
            fixture::flip(own.clone())
        } else {
            own.clone()
        };
        [said.into(), own.into()]
    }
    fn flag(&mut self, deep: usize) -> [Operand; 2] {
        let [said, plain] = if deep == 0 {
            let p = &self.all[self.rng.n(self.all.len())];
            let f = flag(self.body, &p.face, &p.edge);
            [f.clone(), f]
        } else {
            let [a, plain] = self.plane(deep - 1);
            let [by, _] = self.plane(deep - 1);
            [a, plain].map(|a| {
                pose(PoseDef::Cut {
                    pose: a,
                    by: by.clone(),
                })
            })
        };
        match self.rng.n(3) {
            0 => [fixture::flip(said), plain],
            1 => {
                let p = &self.all[self.rng.n(self.all.len())];
                [said, plain].map(|f| {
                    pose(PoseDef::Slide {
                        pose: f.into(),
                        along: RoleRead::through(plane(self.body, &p.face), PoseRole::Normal),
                        by: len(0.2),
                    })
                })
            }
            _ => [said, plain],
        }
    }
}

/// **The slide of a mate onto a nest runs along the nest with its flips
/// taken out**, read here and through a copy that carries it.
#[test]
fn r1d_a_nests_slide_runs_along_its_unturned_line() {
    let (doc, body) = build(empty("r1d_nest"));
    let (all, _) = pairs(&doc, body, solid);
    let (doc, target) = copy_of(doc, body);
    let at = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.3)),
        (Coord::slide(TargetAxis::Y), len(0.0)),
        (Coord::slide(TargetAxis::Z), len(0.0)),
        (Coord::spin(TargetAxis::X), ang(0.2)),
        (Coord::spin(TargetAxis::Z), ang(0.4)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, target, at.bundle());
    let to_at = stands(&doc, target);
    let mut nest = Nest {
        rng: Rng(0xfeed_beef_01),
        body,
        all: &all,
    };
    let (mut met, mut turned) = (0, 0);
    let mut wrong = Vec::new();
    for deep in [1, 2, 3, 3, 4, 4].into_iter().cycle().take(48) {
        let [said, plain] = nest.flag(deep);
        let asked = [(said.clone(), PoseRole::Line), (plain, PoseRole::Line)];
        let read = values(&doc, body, &asked);
        let [Ok(PoseValue::Flag(s)), Ok(PoseValue::Flag(p))] = &read[..] else {
            continue;
        };
        met += 1;
        let (s, p) = (s.line().dir().get(), p.line().dir().get());
        turned += usize::from(s.dot(p) < 0.0);
        let carried = pose(PoseDef::Carried {
            copy: Operand::output(target, 0),
            pose: said.into(),
        });
        let on = flag(body, &all[0].face, &all[0].edge);
        let (d2, copy) = copy_of(doc.clone(), body);
        let [zero, slid] = [0.0, 0.5].map(|by| {
            let mate = fixture::mate(on.clone(), carried.clone());
            stands(
                &fixture::mated(d2.clone(), copy, mate, &[(Coord::Slide(None), len(by))]).0,
                copy,
            )
        });
        let ran = slid.translation - zero.translation;
        if !close(ran, to_at.linear * p * 0.5) {
            wrong.push(format!(
                "deep {deep}: ran {ran:?} beside {:?}",
                to_at.linear * p
            ));
        }
    }
    eprintln!("NEST met {met} turned {turned} wrong {}", wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Two blocks whose tops differ by less than the band, glued: how far a
/// flag off the shared top's edges stands off the top's own plane.
#[test]
fn r1d_a_flag_off_an_edge_beside_its_faces_plane() {
    let eps = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for part in [0.3, 0.9] {
        let (doc, a) = boxed(empty("r1d_glued"), [0.0; 3], [1.0, 1.0, 1.0]);
        let (doc, b) = boxed(doc, [1.0, 0.0, 0.0], [1.01, 1.0, 1.0 + part * eps]);
        let (doc, both) = fixture::insert(
            doc,
            Node::Union {
                members: editor_core::Bodies::spelled(
                    [a, b]
                        .map(|x| BodyRead::plain(Operand::output(x, 0)))
                        .to_vec(),
                ),
            },
        );
        let ev = fixture::run(&doc, &EvalOptions::default());
        let mut asked = Vec::new();
        for face in editor_core::all_faces(&ev, both) {
            let f = editor_core::face_frame(&ev, both, &face).unwrap();
            if (f.axis * f.sense.signed(1.0)).z < 0.5 {
                continue;
            }
            for edge in editor_core::all_edges(&ev, both) {
                asked.push((face.clone(), edge));
            }
        }
        let defs: Vec<_> = asked
            .iter()
            .map(|(f, e)| (flag(both, f, e), PoseRole::Line))
            .collect();
        for ((f, e), read) in asked.iter().zip(values(&doc, both, &defs)) {
            let Ok(PoseValue::Flag(flag)) = read else {
                continue;
            };
            let Ok(PoseValue::Plane { normal, offset }) =
                value(&doc, both, &plane(both, f), PoseRole::Normal)
            else {
                panic!()
            };
            let foot = flag.line().foot() - Point3::origin();
            let at = editor_core::edge_frame(&ev, both, e).unwrap().origin;
            eprintln!(
                "OFFPLANE {part} edge at {at:?}: flag stands {:.3} eps off its face's plane",
                (foot.dot(normal.get()) - offset) / eps
            );
        }
    }
}

fn both_sides(doc: &ProfileDoc, what: &str) -> usize {
    let ev = fixture::run(doc, &EvalOptions::default());
    let mut found = 0;
    for id in doc.ids().to_vec() {
        let Ok(value) = ev.usable(id) else { continue };
        let Some(Some(b)) = value.payload.one_body() else {
            continue;
        };
        let b = b.body();
        for (k, _) in b.edges() {
            let Ok(s) = topo::readback::edge_sides(b, k) else {
                continue;
            };
            if s.plus.face == s.minus.face
                && topo::readback::face_carrier_kind(b, s.plus.face) == Ok(geom::SurfaceKind::Plane)
            {
                let kind = topo::readback::edge_carrier_kind(b, k);
                eprintln!("BOTH {what}: node {id:?} edge {k:?} {kind:?}");
                found += 1;
            }
        }
    }
    found
}

/// Whether any document here holds a flat face on both sides of an edge.
#[test]
fn r1d_no_flat_face_lies_on_both_sides_of_an_edge() {
    let mut n = 0;
    for d in crate::corpus::documents() {
        n += both_sides(&d.doc, d.name);
    }
    let washer = fixture::desc(vec![vec![(0.5, 0.0), (1.25, 0.0), (1.25, 1.0), (0.5, 1.0)]]);
    n += both_sides(
        &turned("r1d_washer", washer, geom::SurfaceKind::Plane).0,
        "washer",
    );
    let disc = fixture::desc(vec![vec![
        (0.25, 0.0),
        (1.25, 0.0),
        (1.25, 1.0),
        (0.25, 1.0),
    ]]);
    n += both_sides(
        &turned("r1d_disc", disc, geom::SurfaceKind::Plane).0,
        "disc",
    );
    eprintln!("BOTH total {n}");
}

/// A pivot at the box lane's point, and at its tangent, in either sense,
/// beside the `f64` placement, whose arithmetic is the measured spin's.
#[test]
fn r1d_a_pivots_closed_form_is_the_measured_one() {
    use editor_core::Dimension as D;
    let mut worst = 0.0_f64;
    for opposed in [false, true] {
        for a in [0.0, 0.3] {
            let make = |a: f64, s: f64| {
                let doc = declare(empty("r1d_pivot"), "a", D::Angle, a);
                let doc = declare(doc, "s", D::Angle, s);
                let (doc, base) = prism(doc, &BASE, 1.0);
                let (doc, stood) = copy_of(doc, base);
                let stand = editor_core::Placed::of(
                    &doc,
                    vec![],
                    vec![
                        (Coord::slide(TargetAxis::X), len(0.3)),
                        (Coord::spin(TargetAxis::Y), named("a", D::Angle)),
                        (Coord::spin(TargetAxis::Z), ang(a * 1.3)),
                    ],
                );
                let (doc, _) = fixture::write_bundle(doc, stood, stand.bundle());
                let (doc, body, copy) = block(doc);
                let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
                let face = if opposed {
                    [0.0, 0.0, -1.0]
                } else {
                    [0.0, 0.0, 1.0]
                };
                let z = if opposed { 0.0 } else { 0.5 };
                let mate = Mate {
                    on: pivot_at(
                        body,
                        &over.face([0.0, 0.0, z], face),
                        &over.vertex([2.0, 1.5, z]),
                    )
                    .into(),
                    to: pivot_at(
                        stood,
                        &under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
                        &under.vertex([1.0, 3.0, 1.0]),
                    )
                    .into(),
                    sensed: Some(Sensed {
                        sense: if opposed {
                            MateSense::Opposed
                        } else {
                            MateSense::Same
                        },
                        orient: Orientation::IDENTITY,
                    }),
                };
                (
                    fixture::mated(doc, copy, mate, &[(Coord::SPIN, named("s", D::Angle))]).0,
                    copy,
                )
            };
            let (doc, copy) = make(a, 0.45);
            let plain = whole::<f64>(&doc, copy, &EvalOptions::default()).unwrap();
            for var in ["a", "s"] {
                let o = EvalOptions {
                    seeding: editor_core::Seeding::one(doc.var_named(var).unwrap()),
                    ..EvalOptions::default()
                };
                let at = |d: f64| {
                    let (d, c) = if var == "a" {
                        make(a + d, 0.45)
                    } else {
                        make(a, 0.45 + d)
                    };
                    whole::<f64>(&d, c, &EvalOptions::default()).unwrap()
                };
                // The base's other turn follows `a` in `make` alone.
                let (hi, lo) = (at(1e-6), at(-1e-6));
                let got = whole::<geom_core::Dual<geom_core::Interval>>(&doc, copy, &o).unwrap();
                for k in 0..12 {
                    let v = got[k].value;
                    assert!(
                        v.lo() - 1e-13 <= plain[k] && plain[k] <= v.hi() + 1e-13,
                        "{v:?} {}",
                        plain[k]
                    );
                    worst = worst.max(v.hi() - v.lo());
                    if var == "s" {
                        let want = (hi[k] - lo[k]) / 2e-6;
                        let d = got[k].deriv;
                        assert!(
                            (d.lo() - want).abs() < 1e-6 && (d.hi() - want).abs() < 1e-6,
                            "{opposed} {a} {k}: {d:?} {want}"
                        );
                    }
                }
            }
        }
    }
    eprintln!("CLOSED widest point enclosure {worst:e}");
}
