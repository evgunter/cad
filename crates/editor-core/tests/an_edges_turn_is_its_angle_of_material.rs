//! **Which way an edge turns is the angle of material there**
//! (`docs/SELECT-DESIGN.md` §1): each edge's turn, asked through the
//! selection, against an angle measured from a closed form of the solid
//! and never from the kernel's faces, senses or classes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, ang, insert, len, scl, slid};
use editor_core::names::{EntityKey, EntityRef};
use editor_core::{
    Axis3, Bodies, BodyRead, EdgeTurn, EdgeTurnSet, EntityKind, EvalOptions, Evaluation, Formula,
    GeomPred, LoftMatch, LoftSection, LoopProgram, NamePat, Node, Operand, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg,
    SelectRefusal, Selector, StableName, StationMove, SurfaceKindSet, TurnUnread, select_where,
};
use geom::SurfaceKind;
use geom_core::{Point3, Tol, Vec3};

type P = [f64; 3];

fn doc() -> ProfileDoc {
    ProfileDoc::empty_derived("an-edges-turn-is-its-angle-of-material", Tol::witness())
}
fn prism(doc: ProfileDoc, lp: LoopProgram<Formula>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![lp.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    )
}
fn subtract(doc: ProfileDoc, a: RecipeNodeId, b: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(a)),
            tool: Bodies::spelled(vec![b.into()]),
        },
    )
}
fn union(doc: ProfileDoc, a: RecipeNodeId, b: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    )
}
fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}
fn ask(
    ev: &Evaluation<f64>,
    at: RecipeNodeId,
    atoms: &[GeomPred],
) -> Result<Vec<StableName>, SelectRefusal> {
    select_where(
        ev,
        at,
        &Selector::of(NamePat::of_kind(EntityKind::Edge)),
        atoms,
        &doc().var_env::<f64>(),
        Tol::witness(),
    )
}
fn turning(t: &[EdgeTurn]) -> GeomPred {
    GeomPred::EdgeTurn(EdgeTurnSet::of(t.iter().copied()))
}
fn held(ev: &Evaluation<f64>, at: RecipeNodeId) -> std::sync::Arc<topo::AtRestBody<f64>> {
    let value = ev.value(at).unwrap_or_else(|| panic!("{:?}", ev.stand(at)));
    value
        .payload
        .output_body(0)
        .unwrap()
        .holding()
        .finished(Tol::witness())
        .unwrap()
}

fn entities(entry: &editor_core::names::Entry) -> Vec<EntityRef> {
    match entry {
        editor_core::names::Entry::Unique(e) => vec![*e],
        editor_core::names::Entry::Tied(es) => es.to_vec(),
    }
}

/// The part of a small circle about `p`, square to `t`, that is in the solid.
fn filled(p: Point3<f64>, t: Vec3<f64>, inside: &dyn Fn(P) -> bool) -> f64 {
    let t = [t.x, t.y, t.z];
    let n = t.iter().map(|x| x * x).sum::<f64>().sqrt();
    let t = t.map(|x| x / n);
    let k = (0..3)
        .min_by(|&a, &b| t[a].abs().total_cmp(&t[b].abs()))
        .unwrap();
    let mut e = [0.0; 3];
    e[k] = 1.0;
    let cross = |a: P, b: P| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let u = cross(t, e);
    let n = u.iter().map(|x| x * x).sum::<f64>().sqrt();
    let u = u.map(|x| x / n);
    let v = cross(t, u);
    let (count, r) = (7200, 1e-4);
    let hits = (0..count)
        .filter(|&i| {
            let (s, c) =
                ((f64::from(i) + 0.37) * std::f64::consts::TAU / f64::from(count)).sin_cos();
            inside([
                p.x + r * (c * u[0] + s * v[0]),
                p.y + r * (c * u[1] + s * v[1]),
                p.z + r * (c * u[2] + s * v[2]),
            ])
        })
        .count();
    hits as f64 / f64::from(count)
}

/// Every edge's turn, asked through the selection, is its measured angle's.
fn agrees(
    label: &str,
    doc: &ProfileDoc,
    at: RecipeNodeId,
    inside: &dyn Fn(P) -> bool,
) -> [usize; 3] {
    let ev = eval(doc);
    let body = held(&ev, at);
    let table = ev.table_at(at).unwrap();
    let mut counts = [0; 3];
    let mut seen = 0;
    let mut bad = Vec::new();
    for (i, turn) in EdgeTurn::ALL.into_iter().enumerate() {
        for name in ask(&ev, at, &[turning(&[turn])]).unwrap() {
            for EntityRef { key, .. } in entities(table.lookup(&name).unwrap()) {
                let EntityKey::Edge(e) = key else {
                    panic!("an edge")
                };
                counts[i] += 1;
                seen += 1;
                let c = body.edge(e).unwrap().certified().unwrap();
                let (t0, t1) = c.params();
                for s in [0.27, 0.5, 0.81] {
                    let (p, d) = c.carrier().ders1(t0 + s * (t1 - t0));
                    let f = filled(p, d, inside);
                    let want = if (f - 0.5).abs() < 2e-3 {
                        EdgeTurn::Smooth
                    } else if f < 0.5 {
                        EdgeTurn::Convex
                    } else {
                        EdgeTurn::Concave
                    };
                    if !(1e-3..=0.999).contains(&f) || want != turn {
                        bad.push(format!("{turn:?} but {:.2} deg at {p:?}", f * 360.0));
                    }
                }
            }
        }
    }
    assert_eq!(seen, body.edges().count(), "{label}: every edge");
    assert!(bad.is_empty(), "{label}: {bad:#?}");
    counts
}

fn in_box(p: P, lo: P, hi: P) -> bool {
    (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k])
}
fn plate(p: P) -> bool {
    in_box(p, [0.0; 3], [3.0, 1.0, 0.5])
}
fn rod(p: P, (x, y): (f64, f64), r: f64) -> bool {
    (p[0] - x).hypot(p[1] - y) <= r
}
/// The plate and a rod of radius `r` at `at`, from `z0`, `h` high.
fn plate_and_rod(
    at: (f64, f64),
    r: f64,
    z0: f64,
    h: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, a) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
    let (doc, c) = prism(doc, LoopProgram::circle(at.0, at.1, r).unwrap(), h);
    let (doc, c) = slid(doc, a, c, [0.0, 0.0, z0]);
    (doc, a, c)
}

#[test]
fn drilled_bossed_and_broken_out() {
    let at = (1.5, 0.5);
    let (d, a, c) = plate_and_rod(at, 0.2, -0.5, 2.0);
    let (d, cut) = subtract(d, a, c);
    agrees("drilled through", &d, cut, &|p| {
        plate(p) && !rod(p, at, 0.2)
    });
    let (d, a, c) = plate_and_rod(at, 0.2, 0.2, 2.0);
    let (d, cut) = subtract(d, a, c);
    agrees("blind hole", &d, cut, &|p| {
        plate(p) && !(rod(p, at, 0.2) && p[2] >= 0.2)
    });
    let (d, a, c) = plate_and_rod(at, 0.2, 0.2, 2.0);
    let (d, sum) = union(d, a, c);
    agrees("round boss", &d, sum, &|p| {
        plate(p) || (rod(p, at, 0.2) && (0.2..=2.2).contains(&p[2]))
    });
    let off = (1.5, 0.1);
    let (d, a, c) = plate_and_rod(off, 0.2, -0.5, 2.0);
    let (d, cut) = subtract(d, a, c);
    agrees("hole breaking the side", &d, cut, &|p| {
        plate(p) && !rod(p, off, 0.2)
    });
    let (d, a, c) = plate_and_rod(off, 0.2, -0.5, 2.0);
    let (d, sum) = union(d, a, c);
    agrees("rod breaking the side", &d, sum, &|p| {
        plate(p) || (rod(p, off, 0.2) && (-0.5..=1.5).contains(&p[2]))
    });
}

#[test]
fn pocket_boss_void_and_a_mirror() {
    let cut_out = |p: P| plate(p) && !in_box(p, [1.0, 0.25, 0.2], [2.0, 0.75, 1.2]);
    let (d, a) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
    let (d, t) = block_on(d, a, (1.0, 2.0), (0.25, 0.75), 0.2, 1.0);
    let (d, pocket) = subtract(d, a, t);
    agrees("pocket", &d, pocket, &cut_out);
    let plane = fixture::plane_on(&d, pocket, [5.0, 0.5, 0.25], [1.0, 0.0, 0.0]);
    let (d, image) = insert(
        d,
        Node::Mirror {
            body: pocket.into(),
            plane,
        },
    );
    agrees("mirrored pocket", &d, image, &|p| {
        cut_out([10.0 - p[0], p[1], p[2]])
    });

    let (d, a) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
    let (d, t) = block_on(d, a, (1.0, 2.0), (0.25, 0.75), 0.1, 0.3);
    let (d, hollow) = subtract(d, a, t);
    let n = agrees("void", &d, hollow, &|p| {
        plate(p) && !in_box(p, [1.0, 0.25, 0.1], [2.0, 0.75, 0.4])
    });
    assert_eq!(n, [12, 0, 12]);
}

/// A tool turned out of every axis, so the boolean's edges are at angles
/// that are no right ones; then a turned copy of the result.
#[test]
fn a_tilted_tool_and_a_turned_copy() {
    // Columns of a rotation, and the tool's corner.
    let r = [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]];
    let at = [1.4, 0.3, 0.3];
    let tilted = move |p: P| {
        let d = [p[0] - at[0], p[1] - at[1], p[2] - at[2]];
        let q: P = std::array::from_fn(|k| (0..3).map(|i| r[k][i] * d[i]).sum());
        in_box(q, [0.0; 3], [0.7, 0.6, 0.9])
    };
    for joined in [false, true] {
        let (d, a) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
        let (d, t) = block(d, (0.0, 0.7), (0.0, 0.6), 0.9);
        let frame = editor_core::test_support::pose(r, at);
        let (d, t) = fixture::against(d, a, t, &frame);
        let (d, out) = if joined {
            union(d, a, t)
        } else {
            subtract(d, a, t)
        };
        let inside = |p: P| {
            if joined {
                plate(p) || tilted(p)
            } else {
                plate(p) && !tilted(p)
            }
        };
        let n = agrees(
            if joined { "tilted join" } else { "tilted cut" },
            &d,
            out,
            &inside,
        );
        let world = editor_core::test_support::pose(r, [31.3, -12.7, 7.1]);
        let (d, copy) = fixture::in_world(d, out, &world);
        let ev = eval(&d);
        let body = held(&ev, copy);
        let moved = body.vertex_points().any(|(_, p)| p.x > 10.0);
        let back = |p: P| {
            if !moved {
                return inside(p);
            }
            let d = [p[0] - 31.3, p[1] + 12.7, p[2] - 7.1];
            inside(std::array::from_fn(|k| {
                (0..3).map(|i| r[k][i] * d[i]).sum()
            }))
        };
        assert_eq!(agrees("turned copy", &d, copy, &back), n);
    }
}

#[test]
fn fillets_and_a_ball() {
    let (d, a) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
    let sharp = ask(
        &eval(&d),
        a,
        &[turning(&[EdgeTurn::Convex, EdgeTurn::Concave])],
    )
    .unwrap();
    let (d, round) = insert(
        d,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(a, 0), sharp),
        },
    );
    let hi = [3.0, 1.0, 0.5];
    agrees("rounded all over", &d, round, &|p| {
        let d2: f64 = (0..3)
            .map(|k| (p[k] - p[k].clamp(0.1, hi[k] - 0.1)).powi(2))
            .sum();
        d2 <= 0.01
    });

    let l = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let (d, ell) = prism(doc(), LoopProgram::polygon(l).unwrap(), 1.0);
    let notch = ask(&eval(&d), ell, &[turning(&[EdgeTurn::Concave])]).unwrap();
    assert_eq!(notch.len(), 1);
    let (d, round) = insert(
        d,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(ell, 0), notch),
        },
    );
    agrees("a rounded notch", &d, round, &|p| {
        let base = (p[0] <= 1.0 || p[1] <= 1.0) && in_box(p, [0.0; 3], [2.0, 2.0, 1.0]);
        let (a, b) = (p[0] - 1.0, p[1] - 1.0);
        let fill = (0.0..=0.1).contains(&a)
            && (0.0..=0.1).contains(&b)
            && (a - 0.1).hypot(b - 0.1) >= 0.1
            && (0.0..=1.0).contains(&p[2]);
        base || fill
    });

    let half = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(-0.3)]),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point([len(0.0), len(0.3)]),
            b: scl(1.0),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (d, p) = insert(
        doc(),
        Node::Profile(ProfileProgram {
            loops: vec![half.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let axis = editor_core::Pose2Def::moved(
        editor_core::SketchAxis::Y,
        [
            Formula::zero(editor_core::Dimension::Length),
            Formula::zero(editor_core::Dimension::Length),
        ],
        Formula::zero(editor_core::Dimension::Angle),
    )
    .into();
    let (d, ball) = insert(
        d,
        Node::Revolve {
            profile: p.into(),
            axis,
            angle: ang(std::f64::consts::TAU),
        },
    );
    let n = agrees("a ball", &d, ball, &|p| {
        p.iter().map(|x| x * x).sum::<f64>() <= 0.09
    });
    assert_eq!((n[0], n[2]), (0, 0));
}

fn stack(
    doc: ProfileDoc,
    loops: Vec<LoopProgram<Formula>>,
    matching: LoftMatch<Formula>,
) -> (ProfileDoc, RecipeNodeId) {
    let mut doc = doc;
    let mut ids = Vec::new();
    for lp in loops {
        let (next, p) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![lp.into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        doc = next;
        ids.push(p);
    }
    let then = ids[1..]
        .iter()
        .enumerate()
        .map(|(i, &p)| LoftSection {
            id: None,
            profile: p.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: len(i as f64 + 1.0),
            }],
        })
        .collect();
    insert(
        doc,
        Node::Loft {
            first: ids[0].into(),
            then,
            matching,
            v_degree: Formula::count(1),
            first_id: None,
        },
    )
}

/// A corner that is convex at the base and concave at the top: its strut is
/// parted where the walls are flat, and each piece turns its own way.
#[test]
fn an_edge_parted_at_a_vertex() {
    let (a, b) = (
        [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (1.0, 2.5), (0.0, 2.0)],
        [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (1.0, 1.5), (0.0, 2.0)],
    );
    let loops = vec![
        LoopProgram::polygon(a).unwrap(),
        LoopProgram::polygon(b).unwrap(),
    ];
    let (d, loft) = stack(doc(), loops, LoftMatch::InOrder);
    let n = agrees("a parted strut", &d, loft, &|p| {
        if !(0.0..=1.0).contains(&p[2]) {
            return false;
        }
        let at: Vec<(f64, f64)> = a
            .iter()
            .zip(&b)
            .map(|(a, b)| (a.0 + p[2] * (b.0 - a.0), a.1 + p[2] * (b.1 - a.1)))
            .collect();
        let mut inside = false;
        for i in 0..5 {
            let (s, t) = (at[i], at[(i + 1) % 5]);
            if (s.1 > p[1]) != (t.1 > p[1]) && p[0] < s.0 + (p[1] - s.1) * (t.0 - s.0) / (t.1 - s.1)
            {
                inside = !inside
            }
        }
        inside
    });
    assert_eq!(n, [15, 0, 1]);
}

/// **A loft that wraps a hexagon to an octagon has seams with no kept
/// class, and neither kinds nor role part them from the seams that have
/// one.** So the turn refuses with those kinds ahead of it as without them,
/// counting the other, and answers for the rims alone.
#[test]
fn zz_probe() {
    let ring = |n: u32, r: f64, by: f64, sq: f64| {
        let at = |k: u32| by + std::f64::consts::TAU * f64::from(k) / f64::from(n);
        let corners: Vec<_> = (0..n).map(|k| (r * at(k).cos(), sq * r * at(k).sin())).collect();
        LoopProgram::polygon(corners).unwrap()
    };
    for n in [6, 7, 8] {
        for (by, sq) in [(0.2, 1.0), (0.5, 1.0), (0.0, 0.7), (0.0, 0.4), (0.2, 0.4), (0.3, 0.6), (0.4, 0.3), (0.6, 0.5), (0.8, 0.6)] {
            for last in [None, Some((0.9, 0.1, 0.8))] {
                let mut rings = vec![ring(n, 1.0, 0.0, 1.0), ring(n, 0.8, by, sq)];
                rings.extend(last.map(|(r, by, sq)| ring(n, r, by, sq)));
                let (d, loft) = stack(doc(), rings, LoftMatch::InOrder);
                let ev = eval(&d);
                let Ok(_) = ev.usable(loft) else { eprintln!("PROBE {n} {by} {sq} {last:?} refuses {:?}", ev.node_error(loft).map(|e| e.to_string().chars().take(160).collect::<String>())); continue };
                let body = held(&ev, loft);
                let flat = body.faces().filter(|(f, _)| matches!(body.face_surface(*f), Ok(geom::Surface::Plane { .. }))).count();
                let turns: Vec<_> = body.edges().map(|(e, _)| format!("{:?}", topo::query::edge_turn(&*body, e))).collect();
                let n_of = |w: &str| turns.iter().filter(|t| t.contains(w)).count();
                eprintln!("PROBE {n} {by} {sq} {last:?}: planes {flat} of {} edges {} convex {} concave {} unclassed {} other {:?}", body.faces().count(), turns.len(), n_of("Convex"), n_of("Concave"), n_of("Unclassed"), turns.iter().filter(|t| !t.contains("Conv") && !t.contains("Conc") && !t.contains("Uncl")).count());
            }
        }
    }
}

#[test]
fn a_wrapped_lofts_unread_seams_are_like_its_read_ones() {
    let ring = |n: u32, r: f64| {
        let at = |k: u32| std::f64::consts::TAU * f64::from(k) / f64::from(n);
        let corners: Vec<_> = (0..n).map(|k| (r * at(k).cos(), r * at(k).sin())).collect();
        LoopProgram::polygon(corners).unwrap()
    };
    let (d, loft) = stack(doc(), vec![ring(6, 1.0), ring(8, 0.8)], LoftMatch::Wrap);
    let ev = eval(&d);
    let body = held(&ev, loft);
    let table = ev.table_at(loft).unwrap();
    let just = SurfaceKindSet::just;
    let seams = GeomPred::AdjacentKinds(just(SurfaceKind::Nurbs), just(SurfaceKind::Nurbs));
    let rims = GeomPred::AdjacentKinds(just(SurfaceKind::Plane), just(SurfaceKind::Nurbs));

    let mut turns = [0; 2];
    for name in ask(&ev, loft, std::slice::from_ref(&seams)).unwrap() {
        assert!(matches!(name.path[0], RoleSeg::LoftSeam(_)), "{name:?}");
        let EntityKey::Edge(e) = entities(table.lookup(&name).unwrap())[0].key else {
            panic!("an edge");
        };
        match topo::query::edge_turn(&*body, e) {
            Ok(EdgeTurn::Convex) => turns[0] += 1,
            Err(TurnUnread::Unclassed) => turns[1] += 1,
            other => panic!("{name:?} reads {other:?}"),
        }
    }
    assert_eq!(turns, [12, 2], "seams read convex, and unread");

    let sharp = turning(&[EdgeTurn::Convex, EdgeTurn::Concave]);
    for atoms in [vec![sharp.clone()], vec![seams, sharp.clone()]] {
        match ask(&ev, loft, &atoms) {
            Err(SelectRefusal::TurnUnread { others: 1, .. }) => {}
            other => panic!("{atoms:?}: {other:?}"),
        }
    }
    assert_eq!(ask(&ev, loft, &[rims, sharp]).unwrap().len(), 14);
}
