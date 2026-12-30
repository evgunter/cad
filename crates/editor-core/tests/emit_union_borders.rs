//! **A split face's pieces are named by the divider walls they border**
//! (N2's `Borders`), in a union in every member order and in a pair
//! boolean alike.
//!
//! An obstacle is a connected part of a face's region that no piece of
//! it holds; a divider is one that borders two or more pieces; a piece
//! is qualified by the walls it meets a divider along, each cited by its
//! parent. The fixture table below states each split parent's pieces as
//! the sets of walls they border, by the wall's member and plane, and
//! holds every member order to it and to one table. The sets were
//! written against a rasterized planar truth of the same definition
//! (the obstacle-mechanism measurement), not read off the emitter.
//!
//! A boss standing on one piece, a notch in one, a feature on one piece
//! aligned with a divider elsewhere: each is an obstacle bordering one
//! piece, so none is cited. Further rows hold a tie that nothing divides
//! as a tie, a split's names under an edit that moves its divider, the
//! names of a tie's divided candidate under an edit that moves the
//! divider onto the other, a curved divider to the pair boolean's own
//! answer, and a merged wall a slot divides.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::blocks::{block, block_on, failure, run};
use crate::corpus::body_of;
use crate::emit_shared_rim_several::permutations;
use crate::emit_union_flush_names::parent_of;
use crate::fixture::{axes_at, slid, value_slot};
use crate::fixture::{face_vertices, insert, len, on_frame, out, step, table};

use editor_core::{
    Coord, DocEdit, EntityKind, Evaluation, LoopEntry, LoopProgram, NameTable, NamedCell, Node,
    NodeErrorKind, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, StableName, TargetAxis,
    names::EntityKey, names::Entry, names::Qualifier,
};
use geom_core::Tol;

/// `doc` with the placement `placed` slid to `to` along `axis` of its
/// target's own frame: a slide is a coordinate on the target's own axes,
/// its start cap where the identity orientation puts the copy's.
fn moved(doc: ProfileDoc, placed: RecipeNodeId, axis: TargetAxis, to: f64) -> ProfileDoc {
    let slot = value_slot(&doc, placed, Coord::slide(axis));
    let by = to;
    step(
        doc,
        DocEdit::SetParam {
            node: placed,
            slot,
            value: len(by).into(),
            fresh: Vec::new(),
        },
    )
    .0
}

/// A union of `members` in the order `order` picks.
fn union_of(
    doc: ProfileDoc,
    members: &[RecipeNodeId],
    order: &[usize],
) -> (ProfileDoc, RecipeNodeId) {
    let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| members[i]).collect();
    crate::fixture::union_over(doc, &ordered)
}

/// Each uniquely named face of `union`'s table → the centroid of its
/// vertices, modulo a conventional vertex's position
/// ([`crate::fixture::point_modulo_position`]).
fn face_centroids(ev: &Evaluation<f64>, union: RecipeNodeId) -> BTreeMap<StableName, [f64; 3]> {
    let body = body_of(ev, union);
    let mut out = BTreeMap::new();
    for (name, entry) in table(ev, union).iter() {
        let (EntityKind::Face, Entry::Unique(e)) = (name.kind, entry) else {
            continue;
        };
        let EntityKey::Face(f) = e.key else { continue };
        let ps: Vec<_> = face_vertices(&body, f)
            .into_iter()
            .filter_map(|v| crate::fixture::point_modulo_position(&body, v))
            .collect();
        let mut c = [0.0; 3];
        for p in &ps {
            c[0] += p.x;
            c[1] += p.y;
            c[2] += p.z;
        }
        let n = ps.len() as f64;
        out.insert(name.clone(), [c[0] / n, c[1] / n, c[2] / n]);
    }
    out
}

/// One member of a fixture.
#[derive(Clone)]
enum Mem {
    /// An axis-aligned block: x, y, (z0, dz).
    Block((f64, f64), (f64, f64), (f64, f64)),
    /// A prism: plan loops at z0, extruded dz.
    Prism(Vec<Vec<(f64, f64)>>, f64, f64),
    /// A profile in the xz plane at y = y1, extruded toward −y by dy.
    Side(Vec<(f64, f64)>, f64, f64),
    /// A rod about the z axis: its radius, its foot's z and its height.
    Rod(f64, f64, f64),
    /// A rod as [`Mem::Rod`] is, turned about its axis by an angle in degrees.
    Turned(f64, f64, f64, f64),
    /// A profile in the yz plane at x = x0, extruded toward +x by dx.
    Along(Vec<(f64, f64)>, f64, f64),
}

/// `m`, drawn in its own coordinates, and placed against `root` where it
/// stands — or, with no root, the root itself, which stands at its own
/// origin. Returns the operand: the placement, or the root.
fn add(doc: ProfileDoc, root: Option<RecipeNodeId>, m: &Mem) -> (ProfileDoc, RecipeNodeId) {
    let identity = ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let ((doc, body), at) = match m {
        Mem::Block(x, y, (z0, dz)) => (
            block(doc, *x, *y, *dz),
            axes_at([0.0, 0.0, *z0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ),
        Mem::Prism(loops, z0, dz) => {
            let (doc, p) = on_frame(doc, identity.0, identity.1, identity.2, loops.clone());
            (
                extrude(doc, p, *dz),
                axes_at([0.0, 0.0, *z0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            )
        }
        &Mem::Rod(r, z0, dz) => return add(doc, root, &Mem::Turned(r, z0, dz, 0.0)),
        Mem::Turned(r, z0, dz, degrees) => {
            let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
            let mut profile = crate::fixture::desc(vec![square]);
            profile.loops = vec![
                LoopProgram::Circle {
                    centre: [len(0.0), len(0.0)],
                    radius: len(*r),
                }
                .into(),
            ];
            let (doc, p) = insert(doc, Node::Profile(profile));
            let (sin, cos) = degrees.to_radians().sin_cos();
            (
                extrude(doc, p, *dz),
                // `0.0 - sin`, not `-sin`: a rod that is not turned can be the root.
                axes_at([0.0, 0.0, *z0], [cos, sin, 0.0], [0.0 - sin, cos, 0.0]),
            )
        }
        Mem::Along(pts, x0, dx) => {
            let (doc, p) = on_frame(doc, identity.0, identity.1, identity.2, vec![pts.clone()]);
            (
                extrude(doc, p, *dx),
                axes_at([*x0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            )
        }
        Mem::Side(pts, y1, dy) => {
            let (doc, p) = on_frame(doc, identity.0, identity.1, identity.2, vec![pts.clone()]);
            (
                extrude(doc, p, *dy),
                axes_at([0.0, *y1, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            )
        }
    };
    match root {
        Some(root) => crate::fixture::against(doc, root, body, &at),
        None => {
            assert!(
                at.is_identity_bits(),
                "a root member stands at its own origin"
            );
            (doc, body)
        }
    }
}

/// `profile` extruded `distance` up its own `z`.
fn extrude(doc: ProfileDoc, profile: RecipeNodeId, distance: f64) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(distance),
            slide: editor_core::straight(),
        },
    )
}

/// A regular `n`-gon about `(cx, cy)` of circumradius `r`, a vertex
/// half a step off the x axis; clockwise when `rev` (a bore).
fn ngon(cx: f64, cy: f64, r: f64, n: usize, rev: bool) -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = (0..n)
        .map(|k| {
            let t = 2.0 * core::f64::consts::PI * (k as f64 + 0.5) / n as f64;
            (cx + r * t.cos(), cy + r * t.sin())
        })
        .collect();
    if rev {
        v.reverse();
    }
    v
}

/// A 16-gon tube about (1.5, 1.0), radii 0.6 and 0.4, from z 0.5 for 1.5.
fn ptube() -> Mem {
    Mem::Prism(
        vec![
            ngon(1.5, 1.0, 0.6, 16, false),
            ngon(1.5, 1.0, 0.4, 16, true),
        ],
        0.5,
        1.5,
    )
}

/// The plate every union fixture stands on: `[0,3] × [0,2] × [0,1]`.
fn plate() -> Mem {
    Mem::Block((0.0, 3.0), (0.0, 2.0), (0.0, 1.0))
}

/// A member face's label: its member's label and its plane, `x=1.40`
/// for an axis-aligned one and `slant` otherwise.
fn plane_label(ev: &Evaluation<f64>, node: RecipeNodeId, of: &StableName) -> String {
    let key = match table(ev, node).lookup(of) {
        Some(Entry::Unique(e)) => e.key,
        Some(Entry::Tied(es)) => es[0].key,
        None => panic!("{of:?} is not named by node {node:?}"),
    };
    let EntityKey::Face(f) = key else {
        panic!("{of:?} is no face")
    };
    let body = body_of(ev, node);
    let s = body.face_surface(f).unwrap();
    let topo::Surface::Plane { frame, .. } = s else {
        return "curved".to_owned();
    };
    let (origin, normal) = (frame.origin(), frame.axis());
    let (n, o) = (normal.to_array(), origin.to_array());
    for (i, axis) in ["x", "y", "z"].into_iter().enumerate() {
        if (n[i].abs() - 1.0).abs() < 1e-9 {
            return format!("{axis}={:.2}", o[i]);
        }
    }
    "slant".to_owned()
}

/// A face name's label, `member:plane`, read in the table of the node
/// that minted what it cites: a `From` a labelled member's read, read
/// in that member's table; a `Merged` of them; a `From` any other read,
/// by what it carries; or an operand's own name.
fn label(
    ev: &Evaluation<f64>,
    doc: &ProfileDoc,
    labels: &BTreeMap<RecipeNodeId, &str>,
    n: &StableName,
) -> String {
    match n.path.as_slice() {
        [RoleSeg::From { read, of }] => {
            match doc
                .defined_by(*read)
                .map(|(member, _)| member)
                .filter(|member| labels.contains_key(member))
            {
                Some(member) => format!("{}:{}", labels[&member], plane_label(ev, member, of)),
                None => label(ev, doc, labels, of),
            }
        }
        [RoleSeg::Merged(set)] => set
            .iter()
            .map(|c| label(ev, doc, labels, c))
            .collect::<Vec<_>>()
            .join("+"),
        _ => {
            let at = holder(doc, labels, n);
            format!("{}:{}", labels[&at], plane_label(ev, at, n))
        }
    }
}

/// The labelled member that holds `n`, a name minted at `n.node`: that
/// node itself, or a placement of it, whose copy carries its source's
/// names verbatim.
fn holder(doc: &ProfileDoc, labels: &BTreeMap<RecipeNodeId, &str>, n: &StableName) -> RecipeNodeId {
    labels
        .keys()
        .copied()
        .find(|&id| {
            id == n.node
                || matches!(doc.node(id), Some(editor_core::Node::Place { source, .. })
                    if doc.operation_of(source.read) == Some(n.node))
        })
        .unwrap_or_else(|| panic!("no labelled member holds {n:?}"))
}

/// `node`'s split parents, each as the sorted list of its pieces' wall
/// sets (a tied row counts once per candidate).
fn splits(
    ev: &Evaluation<f64>,
    doc: &ProfileDoc,
    node: RecipeNodeId,
    labels: &BTreeMap<RecipeNodeId, &str>,
) -> BTreeMap<String, Vec<Vec<String>>> {
    let mut out: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
    for (name, entry) in table(ev, node).iter() {
        let Some(RoleSeg::Fragment(Qualifier::Borders(walls))) = name.path.last() else {
            continue;
        };
        if name.kind != EntityKind::Face {
            continue;
        }
        let parent = label(ev, doc, labels, &parent_of(name));
        let mut set: Vec<String> = walls.iter().map(|w| label(ev, doc, labels, w)).collect();
        set.sort();
        let count = match entry {
            Entry::Unique(_) => 1,
            Entry::Tied(es) => es.len(),
        };
        for _ in 0..count {
            out.entry(parent.clone()).or_default().push(set.clone());
        }
    }
    for sets in out.values_mut() {
        sets.sort();
    }
    out
}

/// One fixture: its members by label, a pair boolean over the first two
/// or else a union in every member order, and each split parent's
/// expected wall sets.
struct Fixture {
    label: &'static str,
    members: Vec<(&'static str, Mem)>,
    pair: Option<PairOp>,
    expect: Vec<(&'static str, Vec<Vec<String>>)>,
}

/// Runs `fx` in every member order: each publishes, all publish one
/// table (every name binding a face with the same centroid), and the
/// split parents' wall sets are `fx.expect`. Returns the orders run.
fn check(fx: &Fixture) -> usize {
    let (doc, ids) = placed(
        ProfileDoc::empty_derived(fx.label, Tol::witness()),
        &fx.members,
    );
    let labels: BTreeMap<RecipeNodeId, &str> = ids
        .iter()
        .zip(&fx.members)
        .map(|(&id, (l, _))| (id, *l))
        .collect();
    let orders: Vec<Vec<usize>> = match fx.pair {
        Some(_) => vec![vec![0, 1]],
        None => permutations(&(0..ids.len()).collect::<Vec<_>>()),
    };
    let want: BTreeMap<String, Vec<Vec<String>>> = fx
        .expect
        .iter()
        .map(|(p, sets)| {
            let mut sets: Vec<Vec<String>> = sets
                .iter()
                .map(|s| {
                    let mut s = s.clone();
                    s.sort();
                    s
                })
                .collect();
            sets.sort();
            ((*p).to_owned(), sets)
        })
        .collect();
    let mut first: Option<(String, BTreeMap<StableName, [f64; 3]>)> = None;
    for order in &orders {
        let (d, n) = match fx.pair {
            Some(op) => insert(doc.clone(), op.node(ids[0], ids[1])),
            None => {
                let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
                crate::fixture::union_over(doc.clone(), &ordered)
            }
        };
        let ev = run(&d);
        let at = format!("{} {order:?}", fx.label);
        assert!(failure(&ev, n).is_none(), "{at}: {:?}", failure(&ev, n));
        assert_eq!(splits(&ev, &d, n, &labels), want, "{at}: the wall sets");
        let c = face_centroids(&ev, n);
        match &first {
            None => first = Some((at, c)),
            Some((first_at, fc)) => {
                assert_eq!(
                    fc.keys().collect::<Vec<_>>(),
                    c.keys().collect::<Vec<_>>(),
                    "{first_at} against {at}: the published faces"
                );
                for (name, p) in fc {
                    let q = c[name];
                    let d = (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt();
                    assert!(d < 1e-9, "{first_at} against {at}: {name:?} moved {d}");
                }
            }
        }
    }
    orders.len()
}

/// A union fixture.
fn u(
    label: &'static str,
    members: Vec<(&'static str, Mem)>,
    expect: Vec<(&'static str, Vec<Vec<String>>)>,
) -> Fixture {
    Fixture {
        label,
        members,
        pair: None,
        expect,
    }
}

/// Which two-operand boolean node a pair fixture builds.
#[derive(Clone, Copy)]
enum PairOp {
    Union,
    Subtract,
}

impl PairOp {
    /// The node of this kind over `a` and `b`.
    fn node(self, a: RecipeNodeId, b: RecipeNodeId) -> editor_core::AuthoredNode {
        match self {
            Self::Union => Node::Union {
                members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
            },
            Self::Subtract => Node::Subtract {
                from: a.into(),
                tool: b.into(),
            },
        }
    }
}

/// A pair-boolean fixture over the first two members.
fn pair(
    label: &'static str,
    op: PairOp,
    members: Vec<(&'static str, Mem)>,
    expect: Vec<(&'static str, Vec<Vec<String>>)>,
) -> Fixture {
    Fixture {
        label,
        members,
        pair: Some(op),
        expect,
    }
}

/// `Mem::Block` shorthand.
fn b(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Mem {
    Mem::Block(x, y, z)
}

/// A wall set, as labels.
fn w(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|l| (*l).to_owned()).collect()
}

/// The walls of the 16-gon tube `member` (see [`ptube`]) a piece
/// outside it (`bore` false) or inside its bore borders: all sixteen,
/// four of them axis-aligned, plus `more`.
fn ring(member: &str, bore: bool, more: &[&str]) -> Vec<String> {
    ring_arc(member, bore, 16, more)
}

/// `slant` of a ring's slanted walls and the named axis-aligned ones.
fn ring_arc(member: &str, bore: bool, slant: usize, more: &[&str]) -> Vec<String> {
    let axis: &[&str] = match (bore, slant) {
        (false, 16) => &["x=0.91", "x=2.09", "y=0.41", "y=1.59"],
        (true, 16) => &["x=1.11", "x=1.89", "y=0.61", "y=1.39"],
        _ => &[],
    };
    let mut out: Vec<String> = (0..slant.min(12))
        .map(|_| format!("{member}:slant"))
        .collect();
    out.extend(axis.iter().map(|a| format!("{member}:{a}")));
    out.extend(more.iter().map(|m| (*m).to_owned()));
    out
}

/// The slab through the plate's top that divides it in two.
fn slab() -> Mem {
    b((1.4, 1.6), (-1.0, 3.0), (0.5, 1.5))
}

/// The slab's bottom, inside the plate but for its two ends.
fn slab_bottom() -> (&'static str, Vec<Vec<String>>) {
    (
        "slab:z=0.50",
        vec![w(&["plate:y=0.00"]), w(&["plate:y=2.00"])],
    )
}

/// **Three overlapping strips across a plate** (the review's refusing
/// case): the three strips' footprints are ONE obstacle, so the top's
/// two pieces border the outermost walls only, and each strip's bottom
/// and the middle strip's side are divided where the plate and the
/// next strip cover them.
#[test]
fn three_overlapping_strips_are_one_divider() {
    check(&u(
        "three_strips",
        vec![
            ("plate", plate()),
            ("s1", b((1.0, 1.3), (-1.0, 3.0), (0.5, 1.3))),
            ("s2", b((1.2, 1.6), (-1.1, 3.1), (0.47, 1.53))),
            ("s3", b((1.5, 1.8), (-1.2, 3.2), (0.44, 1.16))),
        ],
        vec![
            ("plate:z=1.00", vec![w(&["s1:x=1.00"]), w(&["s3:x=1.80"])]),
            (
                "s1:z=0.50",
                vec![
                    w(&["plate:y=0.00", "s2:x=1.20"]),
                    w(&["plate:y=2.00", "s2:x=1.20"]),
                ],
            ),
            (
                "s2:z=0.47",
                vec![
                    w(&["plate:y=0.00", "s3:x=1.50"]),
                    w(&["plate:y=2.00", "s3:x=1.50"]),
                ],
            ),
            (
                "s3:x=1.50",
                vec![
                    w(&["plate:y=0.00", "s2:y=-1.10", "s2:z=0.47"]),
                    w(&["plate:y=2.00", "s2:y=3.10", "s2:z=0.47"]),
                ],
            ),
            (
                "s3:z=0.44",
                vec![w(&["plate:y=0.00"]), w(&["plate:y=2.00"])],
            ),
        ],
    ));
}

/// **A boss standing on one piece is never cited**, and a boss
/// straddling the slab is part of the divider: its walls divide the top
/// with the slab's, and both are cited.
#[test]
fn a_boss_on_one_piece_is_not_cited_and_one_straddling_the_divider_is() {
    check(&u(
        "slab_boss",
        vec![
            ("plate", plate()),
            ("slab", slab()),
            ("boss", b((0.4, 0.8), (0.8, 1.2), (0.47, 1.03))),
        ],
        vec![
            (
                "plate:z=1.00",
                vec![w(&["slab:x=1.40"]), w(&["slab:x=1.60"])],
            ),
            slab_bottom(),
        ],
    ));
    check(&u(
        "straddling_boss",
        vec![
            ("plate", plate()),
            ("slab", slab()),
            ("boss", b((1.2, 1.8), (0.8, 1.2), (0.47, 1.03))),
        ],
        vec![
            (
                "plate:z=1.00",
                vec![
                    w(&["boss:x=1.20", "boss:y=0.80", "boss:y=1.20", "slab:x=1.40"]),
                    w(&["boss:x=1.80", "boss:y=0.80", "boss:y=1.20", "slab:x=1.60"]),
                ],
            ),
            (
                "boss:y=0.80",
                vec![
                    w(&["plate:z=1.00", "slab:x=1.40"]),
                    w(&["plate:z=1.00", "slab:x=1.60"]),
                ],
            ),
            (
                "boss:y=1.20",
                vec![
                    w(&["plate:z=1.00", "slab:x=1.40"]),
                    w(&["plate:z=1.00", "slab:x=1.60"]),
                ],
            ),
            (
                "boss:z=1.50",
                vec![w(&["slab:x=1.40"]), w(&["slab:x=1.60"])],
            ),
            slab_bottom(),
        ],
    ));
}

/// **A boss whose corner touches the divider is part of it.** A
/// diamond's corner rests on the slab's wall, so its footprint meets the
/// slab's only at that point, and through its closure the two are one
/// obstacle (N2): the left piece cites the diamond's walls beside the
/// slab's.
#[test]
fn a_boss_whose_corner_touches_the_divider_is_part_of_it() {
    check(&u(
        "corner_boss",
        corner_boss_members(),
        vec![
            (
                "plate:z=1.00",
                vec![
                    w(&[
                        "boss:slant",
                        "boss:slant",
                        "boss:slant",
                        "boss:slant",
                        "slab:x=1.40",
                    ]),
                    w(&["slab:x=1.60"]),
                ],
            ),
            slab_bottom(),
        ],
    ));
}

/// The corner boss's members: the plate, the slab across it, and a
/// diamond prism whose corner edge lies in the slab's `x = 1.4` wall and
/// crosses the plate's top.
fn corner_boss_members() -> Vec<(&'static str, Mem)> {
    vec![
        ("plate", plate()),
        ("slab", slab()),
        (
            "boss",
            Mem::Prism(
                vec![vec![(1.4, 1.0), (1.0, 1.4), (0.6, 1.0), (1.0, 0.6)]],
                0.47,
                1.03,
            ),
        ),
    ]
}

/// `members` in `doc`, each placed by [`add`] against the first.
fn placed(mut doc: ProfileDoc, members: &[(&'static str, Mem)]) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let mut ids = Vec::new();
    for (_, m) in members {
        let (d, id) = add(doc, ids.first().copied(), m);
        doc = d;
        ids.push(id);
    }
    (doc, ids)
}

/// The corner boss's members in `doc` ([`placed`]).
pub(crate) fn corner_boss(doc: ProfileDoc) -> (ProfileDoc, Vec<RecipeNodeId>) {
    placed(doc, &corner_boss_members())
}

/// A row cell's label, `member:place`: a face by [`label`], an edge by
/// where its two ends stand, `x=1.40,y=1.00` for one parallel to `z`.
fn cell_label(
    ev: &Evaluation<f64>,
    doc: &ProfileDoc,
    labels: &BTreeMap<RecipeNodeId, &str>,
    cell: &NamedCell,
) -> String {
    let NamedCell::Entity { name, .. } = cell else {
        panic!("a boolean's row names entities: {cell:?}")
    };
    match name.kind {
        EntityKind::Face => label(ev, doc, labels, name),
        EntityKind::Edge => edge_label(ev, doc, labels, name),
        other => panic!("a corner's meeting names a {other:?}: {name:?}"),
    }
}

/// [`label`] for an edge name: its member, and where its ends stand.
fn edge_label(
    ev: &Evaluation<f64>,
    doc: &ProfileDoc,
    labels: &BTreeMap<RecipeNodeId, &str>,
    n: &StableName,
) -> String {
    let place = |node: RecipeNodeId, of: &StableName| {
        let Some(Entry::Unique(e)) = table(ev, node).lookup(of) else {
            panic!("{of:?} is not named once by node {node:?}")
        };
        let EntityKey::Edge(k) = e.key else {
            panic!("{of:?} is no edge")
        };
        let body = body_of(ev, node);
        let edge = body.get_edge(k).unwrap();
        let [p, q] = [edge.he_plus, edge.he_minus].map(|he| {
            let v = body.get_half_edge(he).unwrap().start;
            body.get_point(body.get_vertex(v).unwrap().point)
                .unwrap()
                .to_array()
        });
        if (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9 {
            format!("x={:.2},y={:.2}", p[0], p[1])
        } else {
            "slant".to_owned()
        }
    };
    match n.path.as_slice() {
        [RoleSeg::From { read, of }] => match doc
            .defined_by(*read)
            .map(|(member, _)| member)
            .filter(|member| labels.contains_key(member))
        {
            Some(member) => format!("{}:{}", labels[&member], place(member, of)),
            None => edge_label(ev, doc, labels, of),
        },
        _ => {
            let at = holder(doc, labels, n);
            format!("{}:{}", labels[&at], place(at, n))
        }
    }
}

/// **The corner boss's corner is one point, logged alike in every
/// member order and in every pair boolean.** The boss's corner edge lies
/// in the slab's wall and crosses the plate's top, so a step folding the
/// plate onto the other two decides two pierces of the plate's top, the
/// edge's and the wall's, one point. Each order's union logs that
/// decision once, its one meeting of three cells: the boss's edge at
/// (1.4, 1.0), the slab's wall `x = 1.4` and the plate's top `z = 1`.
/// The plate's union and intersection with the slab-and-boss union, in
/// both orders, and the subtract of the plate from that union build and
/// log the same meeting.
///
/// *Breaks if* a step holds the decision out of its log, spells it in
/// other cells, or a pair boolean refuses the row's cells as no input's.
#[test]
fn the_corner_boss_logs_its_corner_alike_in_every_order_and_every_pair_boolean() {
    let members = corner_boss_members();
    let corner = ["boss:x=1.40,y=1.00", "plate:z=1.00", "slab:x=1.40"];
    let meeting = |what: &str, doc: &ProfileDoc, ids: &[RecipeNodeId], n: RecipeNodeId| {
        let ev = run(doc);
        assert!(failure(&ev, n).is_none(), "{what}: {:?}", failure(&ev, n));
        let labels: BTreeMap<RecipeNodeId, &str> = ids
            .iter()
            .zip(&members)
            .map(|(&id, (l, _))| (id, *l))
            .collect();
        let meetings: Vec<Vec<String>> = ev
            .value(n)
            .expect("the node evaluates")
            .coincidences
            .iter()
            .filter(|r| r.relation == topo::Relation::Meet && r.cells.len() == 3)
            .map(|r| {
                let mut cells: Vec<String> = r
                    .cells
                    .iter()
                    .map(|c| cell_label(&ev, doc, &labels, c))
                    .collect();
                cells.sort();
                cells
            })
            .collect();
        assert_eq!(meetings, [corner], "{what}: its one meeting of three cells");
    };
    let fresh = || corner_boss(ProfileDoc::empty_derived("corner_boss", Tol::witness()));
    for order in permutations(&[0, 1, 2]) {
        let (doc, ids) = fresh();
        let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
        let (doc, n) = crate::fixture::union_over(doc, &ordered);
        meeting(&format!("the union in order {order:?}"), &doc, &ids, n);
    }
    type Pair = fn(RecipeNodeId, RecipeNodeId) -> editor_core::AuthoredNode;
    let pairs: [(&str, Pair); 5] = [
        ("union, the boss first", |u, p| PairOp::Union.node(u, p)),
        ("union, the plate first", |u, p| PairOp::Union.node(p, u)),
        ("intersect, the boss first", |u, p| Node::Intersect {
            members: editor_core::Bodies::spelled(vec![u.into(), p.into()]),
        }),
        ("intersect, the plate first", |u, p| Node::Intersect {
            members: editor_core::Bodies::spelled(vec![p.into(), u.into()]),
        }),
        ("the plate subtracted", |u, p| PairOp::Subtract.node(u, p)),
    ];
    for (what, node) in pairs {
        let (doc, ids) = fresh();
        let (doc, boss_on_slab) = crate::fixture::union_over(doc, &[ids[1], ids[2]]);
        let (doc, n) = insert(doc, node(boss_on_slab, ids[0]));
        meeting(what, &doc, &ids, n);
    }
}

/// **A member that engulfs the members before it** leaves the fold a
/// result in its own keys, holding none of their region: what they
/// discarded borders nothing after it. A bar across its top divides the
/// top alike in every order.
#[test]
fn a_member_engulfing_the_others_reads_only_what_follows_it() {
    check(&u(
        "engulfed",
        vec![
            ("plate", plate()),
            ("slab", slab()),
            ("big", b((-0.5, 3.5), (-1.5, 3.5), (-0.5, 3.0))),
            ("bar", b((1.0, 1.2), (-2.0, 4.0), (2.0, 1.0))),
        ],
        vec![
            ("big:z=2.50", vec![w(&["bar:x=1.00"]), w(&["bar:x=1.20"])]),
            ("bar:z=2.00", vec![w(&["big:y=-1.50"]), w(&["big:y=3.50"])]),
        ],
    ));
}

/// The T-junction's top: three pieces, told apart by the stem's walls.
fn t_top() -> (&'static str, Vec<Vec<String>>) {
    (
        "plate:z=1.00",
        vec![
            w(&["s1:x=1.40"]),
            w(&["s1:x=1.60", "s2:y=1.45"]),
            w(&["s1:x=1.60", "s2:y=1.55"]),
        ],
    )
}

/// The T-junction's members: a square plate, a slab across it, and a
/// stem from the slab to past the plate's far side.
fn t_members() -> Vec<(&'static str, Mem)> {
    vec![
        ("plate", b((0.0, 3.0), (0.0, 3.0), (0.0, 1.0))),
        ("s1", b((1.4, 1.6), (-1.0, 4.0), (0.5, 1.5))),
        ("s2", b((1.5, 3.5), (1.45, 1.55), (0.47, 1.23))),
    ]
}

/// **A T-junction divides the top in three**, one table in all six
/// member orders — the per-PR witness of the order-free claim.
#[test]
fn a_t_junction_divides_in_three() {
    let bottom = (
        "s1:z=0.50",
        vec![w(&["plate:y=0.00"]), w(&["plate:y=3.00"])],
    );
    check(&u("t_junction", t_members(), vec![t_top(), bottom]));
}

/// **A boss aligned with the T's stem on the other piece is not cited**
/// (the aligned-feature case that reframed N2): the boss borders one
/// piece.
#[test]
fn an_aligned_boss_on_the_other_piece_is_not_cited() {
    let bottom = (
        "s1:z=0.50",
        vec![w(&["plate:y=0.00"]), w(&["plate:y=3.00"])],
    );
    let mut members = t_members();
    members.push(("r", b((0.4, 0.8), (1.45, 1.9), (0.44, 0.86))));
    check(&u("aligned_boss", members, vec![t_top(), bottom]));
}

/// **A boss moved to abut the slab joins the divider, and the border
/// delta says so.** The boss stands on the left piece; slid right until
/// it overlaps the slab, it is part of the obstacle between the pieces,
/// so the left piece's name changes. Resolving the old name answers the
/// walls it gained — the boss's three free walls — and nothing lost,
/// and the right piece, untouched, is no counterpart.
#[test]
fn a_boss_moved_onto_the_divider_is_the_border_delta() {
    let doc = ProfileDoc::empty_derived("boss-abuts", Tol::witness());
    let (doc, plate) = add(doc, None, &plate());
    let (doc, slab_id) = add(doc, Some(plate), &slab());
    let (doc, tr) = add(doc, Some(plate), &b((0.4, 0.8), (0.8, 1.2), (0.47, 1.03)));
    let (doc, u) = union_of(doc, &[plate, slab_id, tr], &[0, 1, 2]);
    let doc2 = moved(doc.clone(), tr, TargetAxis::X, 0.65);
    let (plate_read, tr_read) = (out(&doc, plate), out(&doc, tr));
    let pieces = |ev: &Evaluation<f64>| -> BTreeSet<StableName> {
        table(ev, u)
            .iter()
            .filter(|(n, _)| {
                n.kind == EntityKind::Face
                    && matches!(n.path.first(), Some(RoleSeg::From { read, .. }) if *read == plate_read)
                    && matches!(n.path.last(), Some(RoleSeg::Fragment(Qualifier::Borders(_))))
            })
            .map(|(n, _)| n.clone())
            .collect()
    };
    let (ev1, ev2) = (run(&doc), run(&doc2));
    for ev in [&ev1, &ev2] {
        assert!(failure(ev, u).is_none(), "{:?}", failure(ev, u));
    }
    let (before, after) = (pieces(&ev1), pieces(&ev2));
    let gone: Vec<&StableName> = before.difference(&after).collect();
    let [left] = gone.as_slice() else {
        panic!("exactly the left piece's name changes: {before:?} -> {after:?}");
    };
    let res = crate::fixture::resolve_at_mint(
        editor_core::RunCtx {
            doc: &doc2,
            eval: &ev2,
        },
        left,
    );
    let editor_core::Resolution::Failed(f) = res else {
        panic!("the old name no longer resolves: {res:?}");
    };
    let editor_core::ResolveError::Vanished { diagnosis, .. } = f.error else {
        panic!("{:?}", f.error)
    };
    let editor_core::resolve::Diagnosis::BorderDelta { gone, new, .. } = diagnosis else {
        panic!("expected the border delta, got {diagnosis:?}")
    };
    assert!(
        gone.is_empty(),
        "the left piece still borders the slab: {gone:?}"
    );
    assert_eq!(new.len(), 3, "the boss's three free walls: {new:?}");
    assert!(
        new.iter().all(
            |n| matches!(n.path.first(), Some(RoleSeg::From { read, .. }) if *read == tr_read)
        ),
        "every new wall is the boss's: {new:?}"
    );
}

/// **A staircase divider, one member or three**: every wall along the
/// stair's edge is cited by the piece on its side.
#[test]
fn a_staircase_cites_every_wall_along_its_side() {
    check(&u(
        "staircase",
        vec![
            ("plate", plate()),
            (
                "stair",
                Mem::Prism(
                    vec![vec![
                        (1.0, -1.0),
                        (1.2, -1.0),
                        (1.2, 0.9),
                        (1.7, 0.9),
                        (1.7, 3.0),
                        (1.5, 3.0),
                        (1.5, 1.1),
                        (1.0, 1.1),
                    ]],
                    0.5,
                    1.5,
                ),
            ),
        ],
        vec![
            (
                "plate:z=1.00",
                vec![
                    w(&["stair:x=1.00", "stair:x=1.50", "stair:y=1.10"]),
                    w(&["stair:x=1.20", "stair:x=1.70", "stair:y=0.90"]),
                ],
            ),
            (
                "stair:z=0.50",
                vec![w(&["plate:y=0.00"]), w(&["plate:y=2.00"])],
            ),
        ],
    ));
    check(&u(
        "staircase3",
        vec![
            ("plate", plate()),
            ("s1", b((1.0, 1.2), (-1.0, 1.05), (0.5, 1.5))),
            ("s2", b((1.05, 1.65), (0.9, 1.1), (0.47, 1.33))),
            ("s3", b((1.5, 1.7), (0.95, 3.0), (0.44, 1.16))),
        ],
        vec![(
            "plate:z=1.00",
            vec![
                w(&[
                    "s1:x=1.00",
                    "s1:y=1.05",
                    "s2:x=1.05",
                    "s2:y=1.10",
                    "s3:x=1.50",
                ]),
                w(&[
                    "s1:x=1.20",
                    "s2:x=1.65",
                    "s2:y=0.90",
                    "s3:x=1.70",
                    "s3:y=0.95",
                ]),
            ],
        )],
    ));
}

/// **A tube cuts an island out of the top, and a slab divides tube and
/// top alike**: the island borders the bore, the rest the outer wall;
/// with a slab across, each quarter borders the slab and the stretch of
/// tube wall on its side, and the slab's top, inside and outside the
/// bore, borders the tube walls it meets.
#[test]
fn a_tube_islands_the_top_and_a_slab_divides_tube_and_top() {
    check(&u(
        "ptube_on_plate",
        vec![("plate", plate()), ("tube", ptube())],
        vec![(
            "plate:z=1.00",
            vec![ring("tube", false, &[]), ring("tube", true, &[])],
        )],
    ));
    let quarter = |x: &str, y: [&str; 2], x_slab: &str| {
        let mut v = ring_arc("tube", false, 6, &[x_slab]);
        v.extend([x, y[0], y[1]].map(|a| format!("tube:{a}")));
        v
    };
    check(&u(
        "ptube_slab",
        vec![
            ("plate", plate()),
            ("tube", ptube()),
            ("slab", b((1.45, 1.55), (-1.0, 3.0), (0.47, 1.03))),
        ],
        vec![
            (
                "plate:z=1.00",
                vec![
                    quarter("x=0.91", ["y=0.41", "y=1.59"], "slab:x=1.45"),
                    quarter("x=1.11", ["y=0.61", "y=1.39"], "slab:x=1.45"),
                    quarter("x=1.89", ["y=0.61", "y=1.39"], "slab:x=1.55"),
                    quarter("x=2.09", ["y=0.41", "y=1.59"], "slab:x=1.55"),
                ],
            ),
            (
                "slab:x=1.45",
                vec![
                    w(&["plate:y=0.00", "plate:z=1.00", "tube:y=0.41"]),
                    w(&["plate:y=2.00", "plate:z=1.00", "tube:y=1.59"]),
                    w(&["plate:z=1.00", "tube:y=0.61", "tube:y=1.39"]),
                ],
            ),
            (
                "slab:x=1.55",
                vec![
                    w(&["plate:y=0.00", "plate:z=1.00", "tube:y=0.41"]),
                    w(&["plate:y=2.00", "plate:z=1.00", "tube:y=1.59"]),
                    w(&["plate:z=1.00", "tube:y=0.61", "tube:y=1.39"]),
                ],
            ),
            (
                "slab:z=0.47",
                vec![w(&["plate:y=0.00"]), w(&["plate:y=2.00"])],
            ),
            (
                "slab:z=1.50",
                vec![
                    w(&["tube:y=0.41"]),
                    w(&["tube:y=0.61", "tube:y=1.39"]),
                    w(&["tube:y=1.59"]),
                ],
            ),
        ],
    ));
}

/// **A ring rib and a cup**: an island's piece borders the inner walls
/// and the rest the outer ones, on the plate's top and on the lid a
/// tube holds up alike.
#[test]
fn islands_under_a_ring_rib_and_a_cup_border_their_inner_walls() {
    check(&u(
        "ring_rib",
        vec![
            ("plate", plate()),
            (
                "rib",
                Mem::Prism(
                    vec![
                        vec![(1.0, 0.5), (2.0, 0.5), (2.0, 1.5), (1.0, 1.5)],
                        vec![(1.2, 0.7), (1.2, 1.3), (1.8, 1.3), (1.8, 0.7)],
                    ],
                    0.5,
                    1.5,
                ),
            ),
        ],
        vec![(
            "plate:z=1.00",
            vec![
                w(&["rib:x=1.00", "rib:x=2.00", "rib:y=0.50", "rib:y=1.50"]),
                w(&["rib:x=1.20", "rib:x=1.80", "rib:y=0.70", "rib:y=1.30"]),
            ],
        )],
    ));
    check(&u(
        "cup_on_plate",
        vec![
            ("plate", plate()),
            ("tube", ptube()),
            ("lid", b((0.8, 2.2), (0.3, 1.7), (1.9, 0.3))),
        ],
        vec![
            (
                "lid:z=1.90",
                vec![ring("tube", false, &[]), ring("tube", true, &[])],
            ),
            (
                "plate:z=1.00",
                vec![ring("tube", false, &[]), ring("tube", true, &[])],
            ),
        ],
    ));
}

/// **Overhangs and an arch reach over a piece without touching the
/// top**: only what stands in the top's plane is an obstacle, so the
/// pieces border the tall slab alone, whatever spans above them.
#[test]
fn what_spans_above_the_top_is_not_cited() {
    let tall = || b((1.4, 1.6), (-1.0, 3.0), (0.5, 2.5));
    let top = |m: &'static str| {
        (
            "plate:z=1.00",
            vec![w(&[&format!("{m}:x=1.40")]), w(&[&format!("{m}:x=1.60")])],
        )
    };
    let bottom = |m: &'static str| {
        (
            if m == "tall" {
                "tall:z=0.50"
            } else {
                "slab:z=0.50"
            },
            vec![w(&["plate:y=0.00"]), w(&["plate:y=2.00"])],
        )
    };
    check(&u(
        "overhang",
        vec![
            ("plate", plate()),
            ("tall", tall()),
            (
                "hook",
                Mem::Side(
                    vec![
                        (0.4, 0.47),
                        (0.8, 0.47),
                        (0.8, 2.2),
                        (1.5, 2.2),
                        (1.5, 2.45),
                        (0.4, 2.45),
                    ],
                    1.2,
                    0.4,
                ),
            ),
        ],
        vec![top("tall"), bottom("tall")],
    ));
    check(&u(
        "overhang4",
        vec![
            ("plate", plate()),
            ("tall", tall()),
            ("post", b((0.4, 0.8), (0.8, 1.2), (0.47, 2.03))),
            ("beam", b((0.5, 1.5), (0.85, 1.15), (2.2, 0.25))),
        ],
        vec![top("tall"), bottom("tall")],
    ));
    check(&u(
        "arch_over_slab",
        vec![
            ("plate", plate()),
            ("slab", slab()),
            (
                "arch",
                Mem::Side(
                    vec![
                        (0.8, 0.47),
                        (1.0, 0.47),
                        (1.0, 2.1),
                        (2.0, 2.1),
                        (2.0, 0.47),
                        (2.2, 0.47),
                        (2.2, 2.4),
                        (0.8, 2.4),
                    ],
                    1.2,
                    0.4,
                ),
            ),
        ],
        vec![top("slab"), bottom("slab")],
    ));
}

/// **The pair boolean reads the same rule**: a union and the subtracts
/// that slot or groove a plate, each piece bordering the cutter's walls
/// on its side, cited by the cutter's own names.
#[test]
fn the_pair_boolean_names_its_pieces_by_the_same_rule() {
    let groove = |z0: f64| {
        Mem::Prism(
            vec![
                ngon(1.5, 1.0, 0.6, 16, false),
                ngon(1.5, 1.0, 0.4, 16, true),
            ],
            z0,
            3.0,
        )
    };
    let halves = |m: &str| vec![w(&[&format!("{m}:x=1.40")]), w(&[&format!("{m}:x=1.60")])];
    let islanded = |m: &str| vec![ring(m, false, &[]), ring(m, true, &[])];
    for fx in [
        pair(
            "pair_union_slab",
            PairOp::Union,
            vec![("plate", plate()), ("slab", slab())],
            vec![("plate:z=1.00", halves("slab")), slab_bottom()],
        ),
        pair(
            "pair_union_ptube",
            PairOp::Union,
            vec![("plate", plate()), ("tube", ptube())],
            vec![("plate:z=1.00", islanded("tube"))],
        ),
        pair(
            "sub_through_slot",
            PairOp::Subtract,
            vec![
                ("plate", plate()),
                ("slot", b((1.4, 1.6), (-1.0, 3.0), (-1.0, 3.0))),
            ],
            vec![
                ("plate:y=0.00", halves("slot")),
                ("plate:y=2.00", halves("slot")),
                ("plate:z=0.00", halves("slot")),
                ("plate:z=1.00", halves("slot")),
            ],
        ),
        pair(
            "sub_blind_slot",
            PairOp::Subtract,
            vec![
                ("plate", plate()),
                ("slot", b((1.4, 1.6), (-1.0, 3.0), (0.5, 3.0))),
            ],
            vec![("plate:z=1.00", halves("slot"))],
        ),
        pair(
            "sub_through_groove",
            PairOp::Subtract,
            vec![("plate", plate()), ("groove", groove(-1.0))],
            vec![
                ("plate:z=0.00", islanded("groove")),
                ("plate:z=1.00", islanded("groove")),
            ],
        ),
        pair(
            "sub_blind_groove",
            PairOp::Subtract,
            vec![("plate", plate()), ("groove", groove(0.5))],
            vec![("plate:z=1.00", islanded("groove"))],
        ),
    ] {
        check(&fx);
    }
}

/// `parts` put together as an `Assemble` in `order` and cut from the block
/// `[x, y, z]`, labelled `block`; and the union that holds the same pieces of
/// the parts' faces that the cut leaves: the parts, and four slabs that cover
/// all of the plane but the block, each showing the block's wall on its side
/// and labelled `block` too. That holds of a face at a height inside `z`.
struct CutAndUnion {
    doc: ProfileDoc,
    labels: BTreeMap<RecipeNodeId, &'static str>,
    cut: RecipeNodeId,
    union: RecipeNodeId,
}

impl CutAndUnion {
    fn of(parts: &[(&'static str, Mem)], order: &[usize], [x, y, z]: [(f64, f64); 3]) -> Self {
        let far = (-9.0, 9.0);
        // Each slab at heights of its own, so that no two share a plane.
        let slab = |x, y, k: f64| ("block", b(x, y, (z.0 - k, z.1 - z.0 + 3.0 * k)));
        let mut members = parts.to_vec();
        members.push(("block", b(x, y, (z.0, z.1 - z.0))));
        members.extend([
            slab((far.0, x.0), far, 0.01),
            slab((x.1, far.1), far, 0.02),
            slab(far, (far.0, y.0), 0.03),
            slab(far, (y.1, far.1), 0.04),
        ]);
        let doc = ProfileDoc::empty_derived("a_cut_and_its_union", Tol::witness());
        let (doc, ids) = placed(doc, &members);
        let labels = ids.iter().zip(&members).map(|(&id, (l, _))| (id, *l));
        let labels = labels.collect();
        let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
        let read = ordered.iter().map(|&id| id.into()).collect();
        let (doc, seat) = insert(
            doc,
            Node::Assemble {
                members: editor_core::Bodies::spelled(read),
            },
        );
        let (block, slabs) = (ids[parts.len()], &ids[parts.len() + 1..]);
        let (doc, cut) = insert(doc, PairOp::Subtract.node(block, seat));
        let all = [&ordered[..], slabs].concat();
        let (doc, union) = crate::fixture::union_over(doc, &all);
        Self {
            doc,
            labels,
            cut,
            union,
        }
    }

    /// What `node` holds of the face `of`, as [`splits`] gives it, a wall
    /// merged of several told as each of them: the cut merges the two halves
    /// of a rod's wall, and the union cites each.
    fn pieces(&self, ev: &Evaluation<f64>, node: RecipeNodeId, of: &str) -> Vec<Vec<String>> {
        assert!(failure(ev, node).is_none(), "{:?}", failure(ev, node));
        let mut found = splits(ev, &self.doc, node, &self.labels);
        let mut pieces = found.remove(of).unwrap_or_default();
        for walls in &mut pieces {
            let each = walls.iter().flat_map(|w| w.split('+').map(str::to_owned));
            *walls = each.collect();
            walls.sort();
        }
        pieces.sort();
        pieces
    }

    /// What `node` names each vertex that it holds at `at`: `post:corner`
    /// for a corner of that member, `post:edge` and the face for a point where
    /// an upright edge of it crosses one, and a point of a seam by the seam's
    /// two faces.
    fn vertices(&self, ev: &Evaluation<f64>, node: RecipeNodeId, at: [f64; 3]) -> Vec<String> {
        assert!(failure(ev, node).is_none(), "{:?}", failure(ev, node));
        let body = body_of(ev, node);
        let stands = |key: EntityKey| {
            let EntityKey::Vertex(v) = key else {
                return false;
            };
            let p = topo::readback::vertex_point(&body, v).unwrap().to_array();
            p.iter().zip(at).all(|(p, at)| (p - at).abs() < 1e-9)
        };
        let mut found = Vec::new();
        for (name, entry) in table(ev, node).iter() {
            let cells = match entry {
                Entry::Unique(cell) => std::slice::from_ref(cell),
                Entry::Tied(cells) => cells.as_slice(),
            };
            let here = cells.iter().filter(|cell| stands(cell.key)).count();
            if here > 0 {
                let said = self.vertex_label(ev, &parent_of(name));
                found.extend(std::iter::repeat_n(said, here));
            }
        }
        found.sort();
        found
    }

    fn vertex_label(&self, ev: &Evaluation<f64>, n: &StableName) -> String {
        match n.path.as_slice() {
            [RoleSeg::From { of, .. }] => self.vertex_label(ev, of),
            [RoleSeg::CapVertex(..)] => {
                let member = holder(&self.doc, &self.labels, n);
                format!("{}:corner", self.labels[&member])
            }
            [RoleSeg::LateralEdge(..)] => {
                let member = holder(&self.doc, &self.labels, n);
                format!("{}:edge", self.labels[&member])
            }
            [RoleSeg::Crossing { edge, face, .. }] => {
                let edge = self.vertex_label(ev, edge);
                format!("{edge} x {}", label(ev, &self.doc, &self.labels, face))
            }
            [RoleSeg::Seam { a, b }] => {
                let face = |f| label(ev, &self.doc, &self.labels, f);
                format!("{} x {}", face(a), face(b))
            }
            _ => panic!("no corner, crossing or point of a seam: {n:?}"),
        }
    }
}

/// What the cut of [`CutAndUnion`] leaves of the plate's top is `want`, and
/// what its union does, in every order of the parts.
fn check_cut_by_parts(
    at: &str,
    parts: &[(&'static str, Mem)],
    block: [(f64, f64); 3],
    want: &[&[&str]],
) {
    check_cut_faces(at, parts, block, &[("plate:z=0.20", want)]);
}

/// As [`check_cut_by_parts`], of each face that `want` names.
fn check_cut_faces(
    at: &str,
    parts: &[(&'static str, Mem)],
    block: [(f64, f64); 3],
    want: &[(&str, &[&[&str]])],
) {
    for order in permutations(&(0..parts.len()).collect::<Vec<_>>()) {
        let both = CutAndUnion::of(parts, &order, block);
        let ev = run(&both.doc);
        for (which, node) in [("union", both.union), ("cut", both.cut)] {
            for &(face, want) in want {
                let got = both.pieces(&ev, node, face);
                assert_eq!(
                    got,
                    wall_sets(want),
                    "{at} {order:?}: {face} of the {which}"
                );
            }
        }
    }
}

/// The plate a tool lies on, 2 long, 1 wide and 0.2 high, and a bar on it
/// from end to end between `y`. The rims at the bar's ends run flush with the
/// plate's, so none crosses another
/// (`work/borders/a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named.md`).
fn bar(label: &'static str, y: (f64, f64)) -> (&'static str, Mem) {
    (label, b((-1.0, 1.0), y, (0.2, 0.2)))
}

/// `sets` of walls as [`splits`] gives them.
fn wall_sets(sets: &[&[&str]]) -> Vec<Vec<String>> {
    let sorted = |set: &&[&str]| {
        let mut set = w(set);
        set.sort();
        set
    };
    let mut sets: Vec<_> = sets.iter().map(sorted).collect();
    sets.sort();
    sets
}

/// The plate of [`bar`].
fn plate_of_a_tool() -> (&'static str, Mem) {
    ("plate", b((-1.0, 1.0), (-0.5, 0.5), (0.0, 0.2)))
}

/// **A face of a cut's tool is divided by what the fusing of its parts took
/// of it and what the cut left out of it, as one.** A bar lies across a
/// plate and a block is cut by the two, so the plate's top is left on each
/// side of the bar. Where the bar's strip runs out past the block, the strip
/// and all of the top beyond the block touch, and are one obstacle: each piece
/// cites the bar's side and every wall of the block that it meets. Where the
/// block holds the plate's length the strip touches nothing beyond it, and
/// what lies past a wall of the block along the bar borders one piece alone,
/// which does not cite it.
///
/// *Breaks if* the fold that fused the tool is not read (the cut then
/// refuses, or cites the block's walls alone), or its regions and the cut's
/// are read apart.
#[test]
fn a_tools_face_is_divided_by_the_fusing_and_the_cut_together() {
    let parts = [plate_of_a_tool(), bar("bar", (-0.2, 0.2))];
    let (low, high) = ("bar:y=-0.20", "bar:y=0.20");
    let (along_low, along_high) = ("block:y=-0.40", "block:y=0.40");
    let block = |x| [x, (-0.4, 0.4), (0.1, 0.3)];
    check_cut_by_parts(
        "neither end",
        &parts,
        block((-1.2, 1.3)),
        &[&[low], &[high]],
    );
    let end = "block:x=0.30";
    let want: [&[&str]; 2] = [&[low, end, along_low], &[high, end, along_high]];
    check_cut_by_parts("one end", &parts, block((-1.2, 0.3)), &want);
    let (west, east) = ("block:x=-0.90", "block:x=-0.30");
    let want: [&[&str]; 2] = [
        &[low, west, east, along_low],
        &[high, west, east, along_high],
    ];
    check_cut_by_parts("both ends", &parts, block((-0.9, -0.3)), &want);
}

/// **The strips of several bars are one obstacle where each runs out past the
/// block**, through the plate's top beyond it: with two bars and with three,
/// in every order of the parts.
#[test]
fn a_tools_face_under_several_bars_is_named_in_every_order() {
    let left = bar("left", (-0.3, -0.2));
    let right = bar("right", (0.2, 0.3));
    let block = [(-0.9, 0.8), (-0.4, 0.4), (0.1, 0.3)];
    let (west, east) = ("block:x=-0.90", "block:x=0.80");
    let low: &[&str] = &["left:y=-0.30", west, east, "block:y=-0.40"];
    let high: &[&str] = &["right:y=0.30", west, east, "block:y=0.40"];
    let two = [plate_of_a_tool(), left.clone(), right.clone()];
    let mid: &[&str] = &["left:y=-0.20", "right:y=0.20", west, east];
    check_cut_by_parts("two bars", &two, block, &[low, mid, high]);
    let three = [plate_of_a_tool(), left, bar("mid", (-0.05, 0.05)), right];
    let mids: [&[&str]; 2] = [
        &["left:y=-0.20", "mid:y=-0.05", west, east],
        &["mid:y=0.05", "right:y=0.20", west, east],
    ];
    check_cut_by_parts("three bars", &three, block, &[low, mids[0], mids[1], high]);
}

/// **A tool whose fusing cuts a face apart at a point is named as the union of
/// its parts is.** A wedge lies on a plate from one end, and its tip meets the
/// side of a bar that lies there from the other, so the plate's top is two
/// regions. Where the plate is fused last, the boolean divides its top after
/// its join, and the edge along the bar with it (`topo`'s
/// `boolean/cut_apart.rs`). The bar has a tongue in the plate, past the block:
/// parts that rest on each other and touch elsewhere too are fused where an
/// overlap joins them alone
/// (`work/seal/a-cut-by-a-tool-whose-pieces-also-meet-at-a-line-refuses.md`).
///
/// *Breaks if* what a step of the fusing lost is not read on the pieces of an
/// edge that the step divided: the pieces then do not cite the bar's side.
#[test]
fn a_tools_face_that_the_fusing_cuts_apart_at_a_point_is_two_in_every_order() {
    let wedge = vec![(0.0, 1.0), (2.0, 2.0), (0.0, 3.0)];
    let bar = [
        (2.0, 1.0),
        (3.6, 1.0),
        (3.6, 0.5),
        (3.9, 0.5),
        (3.9, 1.0),
        (4.0, 1.0),
        (4.0, 3.0),
        (2.0, 3.0),
    ];
    let parts = [
        ("plate", b((0.0, 4.0), (0.0, 4.0), (0.0, 1.0))),
        ("wedge", Mem::Prism(vec![wedge], 1.0, 2.0)),
        ("bar", Mem::Side(bar.to_vec(), 2.5, 1.0)),
    ];
    let (tip, side) = ("wedge:slant", "bar:x=2.00");
    let (west, east) = ("block:x=0.50", "block:x=3.50");
    let want: [&[&str]; 2] = [
        &[tip, side, "bar:y=1.50", west, east],
        &[tip, side, "bar:y=2.50", west, east],
    ];
    let block = [(0.5, 3.5), (-1.0, 5.0), (-1.0, 4.0)];
    check_cut_faces(
        "a wedge to a bar",
        &parts,
        block,
        &[("plate:z=1.00", &want)],
    );
}

/// **A tool in two places is fused in each**, and a cut reads each fusing in
/// its own keys: a plate with a bar on it, and further along another plate,
/// bare or with a bar of its own. The first plate's top is divided the same
/// either way, by its own bar and by the block's wall that the bar runs out
/// past. The second stands inside the block's length, so its bar alone divides
/// it.
///
/// *Breaks if* an edge that one place's fusing ended with is read as another's
/// of the same key: the cut then refuses, or leaves out the bar's side.
#[test]
fn a_tool_in_two_places_is_divided_in_each_by_its_own_bar() {
    let far = ("far", b((2.0, 4.0), (-0.5, 0.5), (0.0, 0.2)));
    let its_bar = ("its bar", b((2.0, 4.0), (-0.1, 0.3), (0.2, 0.2)));
    let bare = [plate_of_a_tool(), bar("bar", (-0.2, 0.2)), far];
    let barred: Vec<_> = bare.iter().cloned().chain([its_bar]).collect();
    let block = [(-0.95, 4.05), (-0.4, 0.4), (0.1, 0.3)];
    let west = "block:x=-0.95";
    let near: &[&[&str]] = &[
        &["bar:y=-0.20", west, "block:y=-0.40"],
        &["bar:y=0.20", west, "block:y=0.40"],
    ];
    let whole: &[&[&str]] = &[];
    let split: &[&[&str]] = &[&["its bar:y=-0.10"], &["its bar:y=0.30"]];
    for (at, parts, far) in [("bare", &bare[..], whole), ("barred", &barred, split)] {
        let want = [("plate:z=0.20", near), ("far:z=0.20", far)];
        check_cut_faces(at, parts, block, &want);
    }
}

/// **A round part divides as a bar does.** A post stands on the plate, and the
/// block is a slot narrower than it: what the post took of the top and all of
/// the top beyond the block are one obstacle, and each piece cites the post's
/// wall, both halves of it.
#[test]
fn a_tools_face_round_a_post_is_divided_by_it() {
    let parts = [plate_of_a_tool(), ("post", Mem::Rod(0.3, 0.2, 0.2))];
    let post = "post:curved";
    let sides = ["block:y=-0.10", "block:y=0.10"];
    let want: [&[&str]; 2] = [
        &[post, post, "block:x=-0.70", sides[0], sides[1]],
        &[post, post, "block:x=0.80", sides[0], sides[1]],
    ];
    let block = [(-0.7, 0.8), (-0.1, 0.1), (0.1, 0.3)];
    check_cut_by_parts("a post", &parts, block, &want);
}

/// **A strip that comes to a point.** The bar's end is a point, and the block
/// is slid along it. With the point past the block's wall the strip runs out
/// through the wall, and divides. With the point inside the block the top is
/// in one piece round it. With the point on the wall the strip and the top
/// beyond the block meet at that point alone, and that is enough to make them
/// one obstacle, so the pieces cite the block's walls. The cut holds the
/// point as a vertex on each side of the bar's end, and each is the bar's own
/// corner.
#[test]
fn a_strip_that_ends_in_a_point_on_the_blocks_wall_touches_what_lies_beyond_it() {
    let pointed = |x: f64| {
        let (near, end) = (x + 0.2, 1.0);
        let ring = vec![(x, 0.0), (near, -0.2), (end, -0.2), (end, 0.2), (near, 0.2)];
        [plate_of_a_tool(), ("bar", Mem::Prism(vec![ring], 0.2, 0.2))]
    };
    let block = [(-0.9, 1.2), (-0.4, 0.4), (0.1, 0.3)];
    let west = "block:x=-0.90";
    let want: [&[&str]; 2] = [
        &["bar:slant", "bar:y=-0.20", west, "block:y=-0.40"],
        &["bar:slant", "bar:y=0.20", west, "block:y=0.40"],
    ];
    check_cut_by_parts("past the wall", &pointed(-0.95), block, &want);
    check_cut_by_parts("inside", &pointed(-0.8), block, &[]);
    check_cut_by_parts("on the wall", &pointed(-0.9), block, &want);
    for order in [[0, 1], [1, 0]] {
        let on_it = CutAndUnion::of(&pointed(-0.9), &order, block);
        let ev = run(&on_it.doc);
        assert_eq!(
            on_it.vertices(&ev, on_it.cut, [-0.9, 0.0, 0.2]),
            ["bar:corner"; 2],
            "{order:?}"
        );
    }
}

/// **A vertex is no corner of a part none of whose faces reaches it.** A
/// post stands with a corner of its foot on an upright edge of the slab beside
/// it, and that edge lies in the block's wall. The cut holds the point as two
/// vertices. The post's foot comes to one, which is the post's corner. The
/// other has the slab's side and the block's wall alone, and is a point of
/// their seam.
#[test]
fn a_vertex_that_no_face_of_a_parts_corner_reaches_is_not_that_corner() {
    let post = vec![(1.0, 2.0), (2.0, 1.0), (3.0, 2.0), (2.0, 3.0)];
    let slab = vec![(0.0, 1.0), (1.0, 0.0), (2.0, 1.0), (1.0, 2.0)];
    let parts = [
        ("slab", Mem::Prism(vec![slab], 0.0, 3.0)),
        ("post", Mem::Prism(vec![post], 2.0, 2.0)),
    ];
    for order in [[0, 1], [1, 0]] {
        let cut = CutAndUnion::of(&parts, &order, [(1.0, 2.0), (0.0, 2.0), (0.0, 3.0)]);
        let ev = run(&cut.doc);
        assert_eq!(
            cut.vertices(&ev, cut.cut, [2.0, 1.0, 2.0]),
            ["block:x=2.00 x slab:slant", "post:corner"],
            "{order:?}"
        );
    }
}

/// **Where one vertex was parted from another, an edge of a part is named at
/// both.** An upright edge of a post lies in a side of the wedge beside it, and
/// runs through the block's bottom. The cut holds the point as two vertices,
/// one on each side of the edge, and the boolean classified the edge at one of
/// them.
#[test]
fn an_edge_on_another_parts_side_is_crossed_at_both_vertices_of_the_point() {
    let post = vec![(1.0, 2.0), (2.0, 1.0), (3.0, 2.0), (2.0, 3.0)];
    let wedge = vec![(4.0, 1.0), (3.0, 3.0), (3.0, 1.0)];
    let parts = [
        ("post", Mem::Prism(vec![post], 0.0, 3.0)),
        ("wedge", Mem::Prism(vec![wedge], 0.0, 4.0)),
    ];
    for order in [[0, 1], [1, 0]] {
        let cut = CutAndUnion::of(&parts, &order, [(1.0, 4.0), (1.0, 3.0), (1.0, 4.0)]);
        let ev = run(&cut.doc);
        assert_eq!(
            cut.vertices(&ev, cut.cut, [3.0, 2.0, 1.0]),
            ["post:edge x block:z=1.00"; 2],
            "{order:?}"
        );
    }
}

/// The tied-prongs block (`resolve_group_membership`'s fixture): a
/// 4×4×4 block with a U-shaped fork cut through it, whose two slot
/// ceilings are ONE face of the fork, so the block's table ties them.
/// Returns the document, the cut block and the block, the root a later
/// member is placed against.
fn tied_prongs() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("union-dividing-tie", Tol::witness());
    let (doc, a) = block(doc, (0.0, 4.0), (0.0, 4.0), 4.0);
    let (doc, p) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![
            (2.0, 1.0),
            (6.0, 1.0),
            (6.0, 3.0),
            (2.0, 3.0),
            (2.0, 2.5),
            (5.0, 2.5),
            (5.0, 1.5),
            (2.0, 1.5),
        ]],
    );
    let (doc, u) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, u) = slid(doc, a, u, [0.0, 0.0, 1.0]);
    let (doc, sub) = insert(
        doc,
        Node::Subtract {
            from: a.into(),
            tool: u.into(),
        },
    );
    (doc, sub, a)
}

/// The faces of `union`'s table that descend from a face `member`'s own
/// table ties, as (name, whether the row is tied).
fn from_tied(
    ev: &Evaluation<f64>,
    doc: &ProfileDoc,
    union: RecipeNodeId,
    member: RecipeNodeId,
) -> Vec<(StableName, bool)> {
    let own = table(ev, member);
    let member_read = out(doc, member);
    table(ev, union)
        .iter()
        .filter(|(n, _)| n.kind == EntityKind::Face)
        .filter(|(n, _)| {
            matches!(parent_of(n).path.as_slice(), [RoleSeg::From { read, of }]
                if *read == member_read && matches!(own.lookup(of), Some(Entry::Tied(_))))
        })
        .map(|(n, e)| (n.clone(), matches!(e, Entry::Tied(_))))
        .collect()
}

/// **A bar that divides neither of two tied faces leaves them tied.**
/// A notching bar at x 3.9..4.1 closes the far end of one slot, notching
/// one of the two tied slot ceilings; a closing bar there spans both
/// slots and notches both. Neither divides a ceiling: tied member faces
/// are separate parents, each held whole, so both stay the tie's
/// candidates under one name, in both member orders. Moving the notching
/// bar to the other slot (a y edit) must not hand either ceiling a
/// unique name.
#[test]
fn a_bar_that_divides_no_tied_face_leaves_the_tie() {
    let (doc, sub, root) = tied_prongs();
    for (label, y, dy) in [("notching", (0.8, 1.7), 1.5), ("closing", (0.8, 3.2), 0.1)] {
        let (doc, tr) = block_on(doc.clone(), root, (3.9, 4.1), y, 2.5, 1.0);
        for order in permutations(&[0, 1]) {
            let (doc1, u) = union_of(doc.clone(), &[sub, tr], &order);
            let doc2 = moved(doc1.clone(), tr, TargetAxis::Y, dy);
            let mut seen = Vec::new();
            for (at, d) in [("before", &doc1), ("after", &doc2)] {
                let ev = run(d);
                assert!(
                    failure(&ev, u).is_none(),
                    "{label} {order:?} {at}: {:?}",
                    failure(&ev, u)
                );
                let rows = from_tied(&ev, d, u, sub);
                assert!(
                    !rows.is_empty(),
                    "{label} {order:?} {at}: no face descends from the tie"
                );
                for (n, tied) in &rows {
                    assert!(tied, "{label} {order:?} {at}: {n:?} is unique");
                }
                seen.push(rows.into_iter().map(|(n, _)| n).collect::<BTreeSet<_>>());
            }
            assert_eq!(
                seen[0], seen[1],
                "{label} {order:?}: the edit renamed the tie"
            );
        }
    }
}

/// **A split's names hold under an edit that moves its splitting
/// feature.** A block `a` = `[0,1]³` and two slabs through its top (x
/// 0.2..0.3 and 0.6..0.7), each a placed copy. Sliding the
/// first slab 0.05 along x keeps every piece: in every member order,
/// the same face names are published before and after, and each denotes
/// the same piece, moved by no more than the slide.
#[test]
fn a_split_keeps_its_names_when_the_splitting_feature_moves() {
    let doc = ProfileDoc::empty_derived("union-dividing-edit", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, tr) = block_on(doc, a, (0.2, 0.3), (-1.0, 2.0), 0.5, 2.5);
    let (doc, s2) = block_on(doc, a, (0.6, 0.7), (-1.0, 2.0), 0.5, 2.5);
    let mut checked = 0;
    for order in permutations(&[0, 1, 2]) {
        let (doc1, u) = union_of(doc.clone(), &[a, tr, s2], &order);
        let a_read = out(&doc1, a);
        let doc2 = moved(doc1.clone(), tr, TargetAxis::X, 0.05);
        let (ev1, ev2) = (run(&doc1), run(&doc2));
        for ev in [&ev1, &ev2] {
            assert!(failure(ev, u).is_none(), "{order:?}: {:?}", failure(ev, u));
        }
        let (c1, c2) = (face_centroids(&ev1, u), face_centroids(&ev2, u));
        assert_eq!(
            c1.keys().collect::<Vec<_>>(),
            c2.keys().collect::<Vec<_>>(),
            "{order:?}: the edit changed the published faces"
        );
        for (n, p) in &c1 {
            let q = c2[n];
            let d = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
            assert!(d <= 0.05 + 1e-9, "{order:?}: {n:?} moved {d}");
            checked += 1;
        }
        // The top is three pieces, told apart by the slab walls each
        // borders.
        let top_pieces = c1
            .keys()
            .filter(|n| {
                matches!(n.path.first(), Some(RoleSeg::From { read, .. }) if *read == a_read)
                    && n.path.len() == 2
            })
            .count();
        assert!(
            top_pieces >= 3,
            "{order:?}: {top_pieces} pieces of a's faces"
        );
    }
    assert!(checked > 0);
}

/// **A divider is a discriminator among a tie's candidates, so an edit
/// that moves it onto the other candidate moves each name with its
/// role** (N2's repair by a discriminator, N4's narrowing; ratified on
/// PR 3523). A bar at x 2.9..3.1, y 0.8..1.7 crosses the lower of the
/// tied-prongs block's two tied slot ceilings and splits it: its pieces
/// are named by the bar wall each borders, and the upper ceiling, now
/// the tie's only whole candidate, keeps the bare tied name narrowed to
/// `Unique`. Moving the bar 1.5 up in y makes it cross the upper ceiling
/// instead, and the names follow: the two `Borders` pieces now lie on
/// the upper ceiling and the bare name on the lower, in both member
/// orders. (The slot floors, which nothing divides, stay tied.) Changing this is changing that ruling, so it re-baselines on
/// purpose.
#[test]
fn a_divider_moved_onto_the_other_tied_face_moves_the_names_with_it() {
    const LOWER: f64 = 1.25;
    const UPPER: f64 = 2.75;
    let (doc, sub, root) = tied_prongs();
    let (doc, tr) = block_on(doc, root, (2.9, 3.1), (0.8, 1.7), 2.5, 1.0);
    let labels = BTreeMap::from([(sub, "sub"), (tr, "bar")]);
    for order in permutations(&[0, 1]) {
        let (doc1, u) = union_of(doc.clone(), &[sub, tr], &order);
        let doc2 = moved(doc1.clone(), tr, TargetAxis::Y, 1.5);
        let mut by_role = Vec::new();
        for (at, d) in [("before", &doc1), ("after", &doc2)] {
            let ev = run(d);
            assert!(
                failure(&ev, u).is_none(),
                "{order:?} {at}: {:?}",
                failure(&ev, u)
            );
            let c = face_centroids(&ev, u);
            let mut role: BTreeMap<String, (StableName, f64)> = BTreeMap::new();
            let ceiling = from_tied(&ev, d, u, sub)
                .into_iter()
                .filter(|(n, _)| label(&ev, d, &labels, &parent_of(n)) == "sub:z=3.00");
            for (n, tied) in ceiling {
                assert!(!tied, "{order:?} {at}: {n:?} is still tied");
                let key = match n.path.last() {
                    Some(RoleSeg::Fragment(Qualifier::Borders(walls))) => walls
                        .iter()
                        .map(|w| label(&ev, d, &labels, w))
                        .collect::<Vec<_>>()
                        .join("+"),
                    _ => "bare".to_owned(),
                };
                let y = c[&n][1];
                assert!(
                    role.insert(key.clone(), (n, y)).is_none(),
                    "{order:?} {at}: two faces under {key}"
                );
            }
            assert_eq!(
                role.keys().map(String::as_str).collect::<Vec<_>>(),
                ["bar:x=2.90", "bar:x=3.10", "bare"],
                "{order:?} {at}: the faces descending from the tie"
            );
            by_role.push(role);
        }
        for (key, want) in [
            ("bar:x=2.90", [LOWER, UPPER]),
            ("bar:x=3.10", [LOWER, UPPER]),
            ("bare", [UPPER, LOWER]),
        ] {
            let (n0, y0) = &by_role[0][key];
            let (n1, y1) = &by_role[1][key];
            assert_eq!(n0, n1, "{order:?}: the edit renamed {key}");
            assert!(
                (y0 - want[0]).abs() < 1e-9 && (y1 - want[1]).abs() < 1e-9,
                "{order:?}: {key} lies at y {y0} before and {y1} after, not {want:?}"
            );
        }
    }
}

/// A cylinder of radius 0.3 about its own `z` from its own origin, for
/// `length`: the profile's two semicircles its rims.
pub(crate) fn rod(doc: ProfileDoc, length: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, disc) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle_split(0.0, 0.0, 0.3, 2, 0.0)
                    .unwrap()
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(length),
            slide: editor_core::straight(),
        },
    )
}

/// A [`rod`] placed against `target` about the axis through `c` along
/// `x × y`, from `c` for `length`: the placement.
pub(crate) fn cylinder(
    doc: ProfileDoc,
    target: RecipeNodeId,
    c: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    length: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, cyl) = rod(doc, length);
    crate::fixture::against(doc, target, cyl, &axes_at(c, x, y))
}

/// **A curved divider names in the union as it does in the pair
/// boolean.** A cylinder lying along y across the plate's top divides
/// it in two with curved walls. `Borders` reads no plane, so the face
/// pieces need none, and the seam between the plate's top and the
/// cylinder's wall is two separate lines (x = 1.2 and x = 1.8) that no
/// direction separates: each piece is named by its two ends (N2's
/// `Ends`), which differ in the lateral edge of the cylinder each line
/// runs into. So the pair boolean names, and so does the union in
/// either member order, with one table between the two orders. (The
/// top's two pieces border the one lower half-wall, so they are N2's
/// tie; no edge is.)
#[test]
fn a_curved_divider_names_as_the_pair_boolean_does() {
    let doc = ProfileDoc::empty_derived("union-dividing-across", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 3.0), 1.0);
    let (doc, cyl) = cylinder(
        doc,
        plate,
        [1.5, 4.0, 1.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        5.0,
    );
    let (pair_doc, pair) = insert(
        doc.clone(),
        Node::Union {
            members: editor_core::Bodies::spelled(vec![plate.into(), cyl.into()]),
        },
    );
    // The edge pieces each table names by their ends: (seam head, the
    // pieces' qualifiers), the head's sides read as a set.
    let ends_groups = |t: &NameTable| -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for (name, entry) in t.iter() {
            assert!(
                name.kind != EntityKind::Edge || matches!(entry, Entry::Unique(_)),
                "a tied edge: {name:?} {entry:?}"
            );
            if name.kind == EntityKind::Edge
                && matches!(
                    name.path.last(),
                    Some(RoleSeg::Fragment(Qualifier::Ends(_)))
                )
            {
                *out.entry(format!("{:?}", name.path.first())).or_default() += 1;
            }
        }
        out
    };
    let pair_ev = run(&pair_doc);
    assert!(
        failure(&pair_ev, pair).is_none(),
        "the pair boolean names: {:?}",
        failure(&pair_ev, pair)
    );
    let alone = ends_groups(table(&pair_ev, pair));
    assert!(
        alone.values().any(|&n| n == 2),
        "the seam along the wall is two pieces told apart by their ends: {alone:?}"
    );
    let mut tables = Vec::new();
    for order in permutations(&[0, 1]) {
        let (docx, u) = union_of(doc.clone(), &[plate, cyl], &order);
        let ev = run(&docx);
        assert!(
            failure(&ev, u).is_none(),
            "{order:?}: the union names: {:?}",
            failure(&ev, u)
        );
        let t = table(&ev, u);
        assert_eq!(
            ends_groups(t).values().copied().collect::<Vec<_>>(),
            alone.values().copied().collect::<Vec<_>>(),
            "{order:?}: the union cuts its edges as the pair boolean does"
        );
        tables.push(t.iter().map(|(n, _)| n.clone()).collect::<BTreeSet<_>>());
    }
    assert_eq!(tables[0], tables[1], "the names depend on member order");
}

/// **A merged face cut in two is two pieces of one parent.** A cylinder
/// boss of radius 0.3 sunk into a plate keeps its wall as the profile's
/// two semicircular pieces; a slab subtracted across it along y cuts
/// each piece in two, and the subtract merges the two cosurface pieces
/// on each side of the slot. Both merges list the same two pieces, so
/// they are one parent, `Merged` of both, held as two faces; each is
/// qualified by the slab wall it borders (N2) rather than both
/// publishing the parent's bare name.
///
/// Each seam chord where a slab wall meets a merged face cites the
/// merged face's parent ([`assert_wall_chords_cite_the_merged_parent`]).
/// The boss is joined by a pair boolean and by a union in both member
/// orders.
#[test]
fn a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls() {
    let doc = ProfileDoc::empty_derived("sunk-boss-slot", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 3.0), 1.0);
    let (doc, boss) = cylinder(
        doc,
        plate,
        [1.5, 1.5, 0.5],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        1.0,
    );
    let (doc, slab) = block_on(doc, plate, (1.4, 1.6), (-1.0, 4.0), 0.8, 1.2);
    let (pair_doc, pair) = insert(
        doc.clone(),
        Node::Union {
            members: editor_core::Bodies::spelled(vec![plate.into(), boss.into()]),
        },
    );
    let mut joins = vec![("pair".to_owned(), pair_doc, pair)];
    for order in permutations(&[0, 1]) {
        let (d, u) = union_of(doc.clone(), &[plate, boss], &order);
        joins.push((format!("union {order:?}"), d, u));
    }
    for (label, doc, joined) in joins {
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: joined.into(),
                tool: slab.into(),
            },
        );
        let ev = run(&doc);
        assert!(
            failure(&ev, joined).is_none(),
            "{label}: the boss joins the plate: {:?}",
            failure(&ev, joined)
        );
        assert!(
            failure(&ev, cut).is_none(),
            "{label}: the slot names: {:?}",
            failure(&ev, cut)
        );
        assert_wall_chords_cite_the_merged_parent(&label, &ev, boss, cut, 4);
    }
}

/// **A seam chord on the boss wall cites the merged wall's parent.**
/// The boss of [`cylinder`] about (1.5, 1.5), radius 0.3, keeps its
/// wall as two pieces, read off the boss's own table. Every edge of
/// `out`'s table running up that wall (both ends on it, at one x and y)
/// is a seam chord against a wall of the other operand, and the merged
/// face beside it is cited by its parent, which lists both pieces,
/// never by the piece the chord lies on (N3). The chords on one slot
/// wall are two pieces of one seam, told apart by their `Ends` (N2);
/// `chords` of them stand.
fn assert_wall_chords_cite_the_merged_parent(
    label: &str,
    ev: &Evaluation<f64>,
    boss: RecipeNodeId,
    out: RecipeNodeId,
    chords: usize,
) {
    use crate::fixture::{ends, point};
    let on_wall = |p: geom_core::Point3<f64>| ((p.x - 1.5).hypot(p.y - 1.5) - 0.3).abs() < 1e-9;
    let pieces = wall_pieces(ev, boss);
    let body = body_of(ev, out);
    let mut seams: BTreeMap<RoleSeg, usize> = BTreeMap::new();
    for (name, entry) in table(ev, out).iter() {
        let Entry::Unique(ent) = entry else { continue };
        let EntityKey::Edge(e) = ent.key else {
            continue;
        };
        let [p0, p1] = ends(&body, e).map(|v| point(&body, v));
        if !(on_wall(p0) && on_wall(p1) && (p0.x - p1.x).abs() < 1e-9 && (p0.y - p1.y).abs() < 1e-9)
        {
            continue;
        }
        let [
            head @ RoleSeg::Seam { a, b },
            RoleSeg::Fragment(Qualifier::Ends(_)),
        ] = name.path.as_slice()
        else {
            panic!("{label}: a chord up the boss wall is a piece of a seam, by its ends: {name}");
        };
        let cites_both = |side: &StableName| pieces.iter().all(|p| side.to_string().contains(p));
        assert!(
            cites_both(a) != cites_both(b),
            "{label}: the chord at ({:.3}, {:.3}) cites, on one side, the merged wall's \
             parent over both pieces: {name}",
            p0.x,
            p0.y
        );
        *seams.entry(head.clone()).or_default() += 1;
    }
    assert_eq!(
        seams.values().sum::<usize>(),
        chords,
        "{label}: the chords up the boss wall"
    );
    assert!(
        seams.values().all(|&n| n == 2),
        "{label}: each slot wall's seam with the merged wall is two pieces: {seams:?}"
    );
}

/// **A slot across a sunk boss, turned 90°, names.** The boss of
/// [`a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls`],
/// with the slab running along x instead (x −1..4, y 1.4..1.6, from
/// z = 0.8 up): its walls cross the boss's curved wall, and the seam
/// chains along that wall are named by their ends, where they were once
/// ranked along a plane the wall does not have.
#[test]
fn a_slot_along_x_across_a_sunk_boss_names() {
    let doc = ProfileDoc::empty_derived("sunk-boss-slot-x", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 3.0), 1.0);
    let (doc, boss) = cylinder(
        doc,
        plate,
        [1.5, 1.5, 0.5],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        1.0,
    );
    let (doc, slab) = block_on(doc, plate, (-1.0, 4.0), (1.4, 1.6), 0.8, 1.2);
    let (pair_doc, pair) = insert(
        doc.clone(),
        Node::Union {
            members: editor_core::Bodies::spelled(vec![plate.into(), boss.into()]),
        },
    );
    let mut joins = vec![("pair".to_owned(), pair_doc, pair)];
    for order in permutations(&[0, 1]) {
        let (d, u) = union_of(doc.clone(), &[plate, boss], &order);
        joins.push((format!("union {order:?}"), d, u));
    }
    for (label, doc, joined) in joins {
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: joined.into(),
                tool: slab.into(),
            },
        );
        let ev = run(&doc);
        assert!(
            failure(&ev, cut).is_none(),
            "{label}: the slot names: {:?}",
            failure(&ev, cut)
        );
        // Seam heads → the pieces named by their ends under each.
        let mut chains: BTreeMap<String, usize> = BTreeMap::new();
        for (name, entry) in table(&ev, cut).iter() {
            if name.kind != EntityKind::Edge {
                continue;
            }
            assert!(
                matches!(entry, Entry::Unique(_)),
                "{label}: a tied edge: {name:?}"
            );
            if let ([head, ..], Some(RoleSeg::Fragment(Qualifier::Ends(_)))) =
                (name.path.as_slice(), name.path.last())
            {
                *chains.entry(format!("{head:?}")).or_default() += 1;
            }
        }
        assert!(
            chains.values().any(|&n| n >= 2),
            "{label}: some chain is two or more pieces told apart by their ends: {chains:?}"
        );
    }
}

/// The plate `[0,3]² × [0,1]` and the sunk boss of [`cylinder`] joined
/// by a two-member union: the document, the plate, the boss and the
/// union.
fn sunk_boss_joined() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("sunk-boss-joined", Tol::witness());
    let (doc, [plate, boss]) = crate::wire_legal_union_refusals::plate_and_boss(doc);
    let (doc, joined) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![plate.into(), boss.into()]),
        },
    );
    (doc, plate, boss, joined)
}

/// The boss's two wall pieces, as its own table names them, said by tag.
pub(crate) fn wall_pieces(ev: &Evaluation<f64>, boss: RecipeNodeId) -> [String; 2] {
    let boss_body = body_of(ev, boss);
    let pieces: Vec<String> = table(ev, boss)
        .iter()
        .filter_map(|(name, entry)| match entry {
            Entry::Unique(ent) => match ent.key {
                EntityKey::Face(f)
                    if topo::query::face_surface_kind(&boss_body, f)
                        == Some(geom::SurfaceKind::Cylinder) =>
                {
                    Some(name.to_string())
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    let [p0, p1] = pieces.as_slice() else {
        panic!("the boss wall is two pieces: {pieces:?}");
    };
    [p0.clone(), p1.clone()]
}

/// `node`'s face names, said by tag with `node`'s own tag replaced by
/// `NODE`, so two nodes' tables compare modulo their ids.
fn face_names_modulo(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeSet<String> {
    let tag = node.to_string();
    table(ev, node)
        .iter()
        .filter(|(name, _)| name.kind == EntityKind::Face)
        .map(|(name, _)| name.to_string().replace(&tag, "NODE"))
        .collect()
}

/// `name` as an operation at `node` that continued the body read through
/// `read` would spell it: with the wrapper of that read off, wherever the
/// name cites one.
fn as_continued(name: &StableName, node: RecipeNodeId, read: editor_core::VarId) -> StableName {
    let each = |names: &[StableName]| -> Vec<StableName> {
        let mut names: Vec<_> = names.iter().map(|n| as_continued(n, node, read)).collect();
        names.sort();
        names
    };
    let mut now = match name.path.first() {
        Some(RoleSeg::From { read: r, of }) if name.node == node && *r == read => {
            let mut now = StableName::clone(of);
            now.path.extend(name.path[1..].iter().cloned());
            now
        }
        _ => name.clone(),
    };
    for seg in &mut now.path {
        match seg {
            RoleSeg::Merged(names) | RoleSeg::Fragment(Qualifier::Borders(names)) => {
                *names = each(names);
            }
            _ => {}
        }
    }
    now
}

/// Every row `node`'s table holds, said by tag with `node`'s own tag
/// replaced by `NODE`, so the tables of two nodes, or of one node over
/// two member orders, compare whole.
pub(crate) fn names_modulo(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeSet<String> {
    let tag = node.to_string();
    table(ev, node)
        .iter()
        .map(|(name, _)| name.to_string().replace(&tag, "NODE"))
        .collect()
}

/// Every one of `tables`, one per member order in `orders`, is the
/// first: the names do not depend on member order.
pub(crate) fn one_table<O: std::fmt::Debug>(
    label: &str,
    orders: &[O],
    tables: &[BTreeSet<String>],
) {
    assert_eq!(tables.len(), orders.len(), "{label}: every order named");
    let Some(first) = tables.first() else {
        panic!("{label}: no member order named");
    };
    for (order, t) in orders.iter().zip(tables).skip(1) {
        assert_eq!(
            t,
            first,
            "{label}: member order {order:?} names otherwise than {:?}; only there {:?}, only \
             in the first {:?}",
            orders[0],
            t.difference(first).collect::<Vec<_>>(),
            first.difference(t).collect::<Vec<_>>(),
        );
    }
}

/// **A bar through a sunk boss names its merged wall as the slot does.**
///
/// The plate and sunk boss joined by a union; a bar x 1.4 to 1.6,
/// y 0.5 to 2.5, z 0.8 to 2.0 joined to that union by a second union.
/// The bar cuts each wall piece in two, and the judgement of the two
/// members merges the two cosurface pieces on each side of the bar:
/// two faces of the FIRST member, which that merge links (N2's first
/// clause), so the wall is one parent held as two faces. The union
/// names, alike in both member orders, and its faces are the
/// subtract's of the same bar (the sunk-boss slot of
/// [`a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls`])
/// modulo the two nodes' ids and the read that the union wraps the joined
/// body's names in, which the subtract passes on, but for the bar's cap each keeps: the
/// union its top, the slot its floor. Each chord where a bar wall meets
/// the merged wall cites its parent.
#[test]
fn a_bar_through_a_sunk_boss_names_its_merged_wall_as_the_slot_does() {
    let (doc, plate, boss, joined) = sunk_boss_joined();
    let (doc, bar) = block_on(doc, plate, (1.4, 1.6), (0.5, 2.5), 0.8, 1.2);
    let (sub_doc, cut) = insert(
        doc.clone(),
        Node::Subtract {
            from: joined.into(),
            tool: bar.into(),
        },
    );
    let sub_ev = run(&sub_doc);
    assert!(
        failure(&sub_ev, cut).is_none(),
        "the slot names: {:?}",
        failure(&sub_ev, cut)
    );
    let slot = face_names_modulo(&sub_ev, cut);
    let orders = [[joined, bar], [bar, joined]];
    let mut tables = Vec::new();
    for order in orders {
        let (docx, barred) = crate::fixture::union_over(doc.clone(), &order);
        let ev = run(&docx);
        assert!(
            failure(&ev, barred).is_none(),
            "{order:?}: the barred union names: {:?}",
            failure(&ev, barred)
        );
        assert_wall_chords_cite_the_merged_parent(&format!("{order:?}"), &ev, boss, barred, 4);
        let read = docx.output(joined, 0).expect("the joined body");
        let tag = barred.to_string();
        let union: BTreeSet<String> = table(&ev, barred)
            .iter()
            .filter(|(name, _)| name.kind == EntityKind::Face)
            .map(|(name, _)| as_continued(name, barred, read).to_string())
            .map(|said| said.replace(&tag, "NODE"))
            .collect();
        let only_union: Vec<&String> = union.difference(&slot).collect();
        let only_slot: Vec<&String> = slot.difference(&union).collect();
        assert!(
            matches!(
                (only_union.as_slice(), only_slot.as_slice()),
                ([top], [floor]) if top.starts_with("the end cap of node ")
                    && **top == floor.replacen("the start cap", "the end cap", 1)
            ),
            "{order:?}: the faces one names and the other does not are the bar's top in the \
             union and its floor in the slot: {only_union:?} against {only_slot:?}"
        );
        tables.push(names_modulo(&ev, barred));
    }
    one_table("bar", &orders, &tables);
}

/// **A half-block intersect of a sunk boss names its wall as one merged
/// face.** The plate and sunk boss joined by a union, intersected with a
/// block x 0 to 1.5, z 0.5 to 2.0: the block's wall at x = 1.5 opens the
/// boss wall's ring, and the judgement merges the two wall pieces' left
/// halves, two faces of one member, into one half-cylinder. That merge
/// links them (N2's first clause), so the face is cited by the `Merged`
/// parent of both pieces, in both member orders.
#[test]
fn a_half_block_intersect_of_a_sunk_boss_names_its_wall_as_one_merged_face() {
    let (doc, plate, boss, joined) = sunk_boss_joined();
    let (doc, half) = block_on(doc, plate, (0.0, 1.5), (0.0, 3.0), 0.5, 1.5);
    let orders = [[joined, half], [half, joined]];
    let mut tables = Vec::new();
    for order in orders {
        let (docx, both) = intersect_over(doc.clone(), &order);
        let ev = run(&docx);
        assert!(
            failure(&ev, both).is_none(),
            "{order:?}: the intersect names: {:?}",
            failure(&ev, both)
        );
        let pieces = wall_pieces(&ev, boss);
        let citing: Vec<(String, usize)> = face_names_modulo(&ev, both)
            .into_iter()
            .map(|n| {
                let cites = pieces.iter().filter(|p| n.contains(p.as_str())).count();
                (n, cites)
            })
            .filter(|(_, cites)| *cites > 0)
            .collect();
        assert!(
            matches!(citing.as_slice(), [(name, 2)] if name.starts_with("the merged face of")),
            "{order:?}: one face cites the wall, by the merged parent of both pieces: {citing:?}"
        );
        tables.push(names_modulo(&ev, both));
    }
    one_table("half", &orders, &tables);
}

/// **A sunk boss joined to its plate keeps its wall's two pieces.** The
/// boss's wall ring stays closed in the union, so no merge holds both
/// pieces and nothing links them: each is its own parent, named as
/// piece 0 and as piece 1 of the profile step, in both member orders.
#[test]
fn a_sunk_boss_joined_to_its_plate_names_its_wall_pieces_apart() {
    let doc = ProfileDoc::empty_derived("sunk-boss-joined", Tol::witness());
    let (doc, [plate, boss]) = crate::wire_legal_union_refusals::plate_and_boss(doc);
    let orders = [[plate, boss], [boss, plate]];
    let mut tables = Vec::new();
    for order in orders {
        let (docx, joined) = crate::fixture::union_over(doc.clone(), &order);
        let ev = run(&docx);
        assert!(
            failure(&ev, joined).is_none(),
            "{order:?}: the union names: {:?}",
            failure(&ev, joined)
        );
        let pieces = wall_pieces(&ev, boss);
        let citing: Vec<String> = face_names_modulo(&ev, joined)
            .into_iter()
            .filter(|n| pieces.iter().any(|p| n.contains(p.as_str())))
            .collect();
        let [a, b] = citing.as_slice() else {
            panic!("{order:?}: two faces cite the wall: {citing:?}");
        };
        for (name, piece) in [(a, "piece 0"), (b, "piece 1")] {
            assert!(
                name.starts_with(&format!("the side wall over {piece} of")),
                "{order:?}: the wall piece is named as its own {piece}: {name}"
            );
        }
        tables.push(names_modulo(&ev, joined));
    }
    one_table("joined", &orders, &tables);
}

/// An intersect of `members` in that order, inserted afresh: its node
/// id follows the order, which [`names_modulo`] reads past.
fn intersect_over(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Intersect {
            members: editor_core::Bodies::spelled(members.iter().map(|&m| m.into()).collect()),
        },
    )
}

/// Every face of `node` that cites a piece of the boss's wall cites
/// both, by their `Merged` parent, and at least one does.
fn wall_cited_merged(label: &str, ev: &Evaluation<f64>, boss: RecipeNodeId, node: RecipeNodeId) {
    let pieces = wall_pieces(ev, boss);
    let citing: Vec<String> = face_names_modulo(ev, node)
        .into_iter()
        .filter(|n| pieces.iter().any(|p| n.contains(p.as_str())))
        .collect();
    assert!(!citing.is_empty(), "{label}: a face cites the wall");
    for n in &citing {
        assert!(
            pieces.iter().all(|p| n.contains(p.as_str())),
            "{label}: a face citing the wall cites both its pieces, by their merged parent: {n}"
        );
    }
}

/// The orders of `members`, every one.
fn every_order_of(members: [RecipeNodeId; 3]) -> Vec<Vec<RecipeNodeId>> {
    permutations(&[0, 1, 2])
        .into_iter()
        .map(|o| o.into_iter().map(|i| members[i]).collect())
        .collect()
}

/// **A merge a later fold step makes names in every member order.** The
/// plate and sunk boss joined; a cap block x and y 1 to 2, z 1.3 to 1.8
/// over the boss's top, whose floor meets the wall in a seam on each
/// wall piece; and the bar of
/// [`a_bar_through_a_sunk_boss_names_its_merged_wall_as_the_slot_does`],
/// whose judgement with the joined pair merges the two pieces. Folded
/// in last, the bar's step merges the cap's two seams along with the
/// pieces and spells the edge `Merged` of them; folded earlier, the
/// seams are minted against the merged wall. Either way the edge lies
/// off every member edge, between the cap's floor and the merged wall,
/// so it is a piece of their seam, and all six orders name with one
/// table, the wall cited by its merged parent.
#[test]
fn a_cap_and_a_bar_over_a_sunk_boss_name_alike_in_every_order() {
    let (doc, plate, boss, joined) = sunk_boss_joined();
    let (doc, cap) = block_on(doc, plate, (1.0, 2.0), (1.0, 2.0), 1.3, 0.5);
    let (doc, bar) = block_on(doc, plate, (1.4, 1.6), (0.5, 2.5), 0.8, 1.2);
    let orders = every_order_of([joined, cap, bar]);
    let mut tables = Vec::new();
    for order in &orders {
        let (docx, u) = crate::fixture::union_over(doc.clone(), order);
        let ev = run(&docx);
        assert!(
            failure(&ev, u).is_none(),
            "{order:?}: the union names: {:?}",
            failure(&ev, u)
        );
        wall_cited_merged(&format!("{order:?}"), &ev, boss, u);
        tables.push(names_modulo(&ev, u));
    }
    one_table("cap, bar", &orders, &tables);
}

/// **A three-member intersect over a sunk boss names in every order.**
/// The plate and sunk boss joined, the half block of
/// [`a_half_block_intersect_of_a_sunk_boss_names_its_wall_as_one_merged_face`],
/// and a block over the whole plate, z 0.2 to 1.3: the half block's
/// judgement merges the two wall pieces' left halves, and where its
/// step comes after the big block's, it merges the seams the big
/// block's top made on the two pieces, spelled `Merged` of them. All six
/// orders name with one table, the wall cited by its merged parent.
#[test]
fn a_three_member_intersect_of_a_sunk_boss_names_alike_in_every_order() {
    let (doc, plate, boss, joined) = sunk_boss_joined();
    let (doc, half) = block_on(doc, plate, (0.0, 1.5), (0.0, 3.0), 0.5, 1.5);
    let (doc, big) = block_on(doc, plate, (0.0, 3.0), (0.0, 3.0), 0.2, 1.1);
    let orders = every_order_of([joined, half, big]);
    let mut tables = Vec::new();
    for order in &orders {
        let (docx, u) = intersect_over(doc.clone(), order);
        let ev = run(&docx);
        assert!(
            failure(&ev, u).is_none(),
            "{order:?}: the intersect names: {:?}",
            failure(&ev, u)
        );
        wall_cited_merged(&format!("{order:?}"), &ev, boss, u);
        tables.push(names_modulo(&ev, u));
    }
    one_table("half, big", &orders, &tables);
}

/// A plate `[0,3] × [0,2] × [0,1]` with a V-notch cut into its far
/// side, its apex at (1.5, 1.2).
fn notched_plate() -> Mem {
    Mem::Prism(
        vec![vec![
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (1.8, 2.0),
            (1.5, 1.2),
            (1.2, 2.0),
            (0.0, 2.0),
        ]],
        0.0,
        1.0,
    )
}

/// **Lost regions that meet only at a notch's apex** are read as one
/// obstacle, in every member order. `m` covers the notched plate's far
/// side up to the apex, so the top loses a region on each side of the
/// notch, the two touching at the apex alone, and the top's edge along
/// `m`'s wall runs through the apex, joined there. The kernel discards
/// the two regions as two faces; meeting at a point, they are one
/// obstacle through their closure (N2). It and `s`'s footprint divide
/// the top, so the right piece, which borders the right region only,
/// cites `m`'s end wall `x = 2` beside it.
#[test]
fn regions_meeting_only_at_a_notch_apex_are_read_as_one_obstacle() {
    check(&u(
        "notch_apex",
        vec![
            ("plate", notched_plate()),
            ("m", b((-1.0, 2.0), (1.2, 3.0), (0.5, 1.5))),
            ("s", b((0.6, 0.8), (-1.0, 1.3), (0.47, 1.53))),
        ],
        vec![
            (
                "plate:z=1.00",
                vec![
                    w(&["m:x=2.00", "m:y=1.20", "s:x=0.80"]),
                    w(&["m:y=1.20", "s:x=0.60"]),
                ],
            ),
            (
                "m:y=1.20",
                vec![
                    w(&["plate:x=0.00", "plate:z=1.00", "s:x=0.60"]),
                    w(&["plate:z=1.00", "s:x=0.80"]),
                ],
            ),
        ],
    ));
}

/// **Two members' discards that meet only at a notch's apex** are one
/// obstacle too, as [`regions_meeting_only_at_a_notch_apex_are_read_as_one_obstacle`]:
/// `m` is two members abutting at the apex's `x`, so each region is its
/// own member's discard, and what makes them one is the join at the
/// apex, which makes one edge of both members' seams, and `s`'s later
/// split of that edge, whose pieces lead back to it.
#[test]
fn two_members_regions_meeting_only_at_a_notch_apex_are_read_as_one_obstacle() {
    check(&u(
        "notch_apex_two",
        vec![
            ("plate", notched_plate()),
            ("m1", b((-1.0, 1.5), (1.2, 3.0), (0.5, 1.5))),
            ("m2", b((1.5, 2.0), (1.2, 3.0), (0.47, 1.53))),
            ("s", b((0.6, 0.8), (-1.0, 1.3), (0.44, 1.56))),
        ],
        vec![
            (
                "m1:y=1.20",
                vec![w(&["plate:x=0.00", "plate:z=1.00", "s:x=0.60"])],
            ),
            (
                "m1:y=1.20+m2:y=1.20",
                vec![w(&["plate:z=1.00", "s:x=0.80"])],
            ),
            (
                "plate:z=1.00",
                vec![
                    w(&["m1:y=1.20", "s:x=0.60"]),
                    w(&["m1:y=1.20+m2:y=1.20", "m2:x=2.00", "s:x=0.80"]),
                ],
            ),
        ],
    ));
}

/// **A wall through a notch's apex** names alike in every member order.
/// `m` covers the notched plate's far side up to the apex, and `s2`'s
/// footprint ends at the apex's `x`, so the left region beyond `m`'s
/// wall, the right one and `s2`'s footprint all meet at the apex. That
/// point is one obstacle's whether the apex survives as a vertex (when
/// `s2` folds in first) or the output stage joins it away: the left
/// piece borders `m`'s wall, and the right piece `m`'s end wall too.
#[test]
fn a_wall_through_a_notch_apex_names_alike_in_every_order() {
    check(&u(
        "notch_apex_wall",
        vec![
            ("plate", notched_plate()),
            ("m", b((-1.0, 2.0), (1.2, 3.0), (0.5, 1.5))),
            ("s2", b((1.5, 1.7), (-1.0, 1.3), (0.47, 1.53))),
        ],
        vec![
            (
                "plate:z=1.00",
                vec![
                    w(&["m:y=1.20", "s2:x=1.50"]),
                    w(&["m:x=2.00", "m:y=1.20", "s2:x=1.70"]),
                ],
            ),
            (
                "m:y=1.20",
                vec![
                    w(&["plate:x=0.00", "plate:z=1.00", "s2:x=1.50"]),
                    w(&["plate:z=1.00", "s2:x=1.70"]),
                ],
            ),
            (
                "s2:x=1.50",
                vec![
                    w(&["m:y=1.20", "plate:y=0.00", "plate:z=1.00"]),
                    w(&["m:z=0.50", "plate:slant"]),
                ],
            ),
            ("s2:z=0.47", vec![w(&["plate:slant"]), w(&["plate:y=0.00"])]),
        ],
    ));
}

/// **An earlier seam split and joined away in one step** names alike in
/// every order. `m1`'s wall meets the top along a seam that `m2`, an
/// L whose leg crosses the plate and whose arm overlaps `m1` flush with
/// its wall, cuts at the leg; the arm covers `m1`'s end wall, so the
/// piece the cut minted is joined into the arm's seam in the same step.
/// The right piece's edge along the walls reaches `m1`'s discard
/// through that piece's lineage (`topo::BooleanNaming::killed_lineage`).
#[test]
fn an_earlier_seam_split_and_joined_away_in_one_step_names_alike() {
    check(&u(
        "split_join",
        vec![
            ("plate", plate()),
            ("m1", b((1.5, 2.5), (1.2, 3.0), (0.5, 1.5))),
            (
                "m2",
                Mem::Prism(
                    vec![vec![
                        (1.9, -1.0),
                        (2.0, -1.0),
                        (2.0, 3.0),
                        (0.5, 3.0),
                        (0.5, 1.2),
                        (1.9, 1.2),
                    ]],
                    0.5,
                    1.0,
                ),
            ),
        ],
        vec![
            ("m1:z=0.50+m2:z=0.50", vec![w(&["plate:y=2.00"])]),
            ("m2:z=0.50", vec![w(&["plate:y=0.00"])]),
            (
                "m2:z=1.50",
                vec![w(&["m1:x=1.50"]), w(&["m1:y=1.20+m2:y=1.20"])],
            ),
            (
                "plate:z=1.00",
                vec![
                    w(&["m1:x=2.50", "m1:y=1.20+m2:y=1.20", "m2:x=2.00"]),
                    w(&["m1:y=1.20+m2:y=1.20", "m2:x=0.50", "m2:x=1.90"]),
                ],
            ),
        ],
    ));
}

/// **A held edge wholly inside a dropped face**: the plate less a
/// pocket, its floor at z 0.5, unioned with a bar `b` whose top is
/// flush with the floor and wider than it, so the floor's four edges lie
/// inside `b`'s top with both ends at vertex-on-face contacts. The pair
/// union and both member orders publish one set of names: whichever
/// copy of the coincident tops the boolean drops is cut along the
/// floor's outline, so its lost part borders the floor's edges. Red
/// before the cut: the pair union and the union `[a, b]` refused that
/// a piece borders no recorded discard.
#[test]
fn a_pocket_floor_held_inside_a_dropped_face_names_alike() {
    let doc = ProfileDoc::empty_derived("held-pocket", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 2.0), 1.0);
    let (doc, pocket) = block_on(doc, plate, (1.0, 2.0), (0.8, 1.2), 0.5, 1.5);
    let (doc, a) = insert(
        doc,
        Node::Subtract {
            from: plate.into(),
            tool: pocket.into(),
        },
    );
    let (doc, bar) = block_on(doc, plate, (0.5, 2.5), (-1.0, 3.0), 0.0, 0.5);
    let labels: BTreeMap<RecipeNodeId, &str> =
        [(plate, "plate"), (pocket, "pocket"), (a, "a"), (bar, "b")].into();
    let mut runs = vec![(
        "pair".to_owned(),
        insert(
            doc.clone(),
            Node::Union {
                members: editor_core::Bodies::spelled(vec![a.into(), bar.into()]),
            },
        ),
    )];
    for order in permutations(&[0, 1]) {
        runs.push((
            format!("{order:?}"),
            union_of(doc.clone(), &[a, bar], &order),
        ));
    }
    let mut sets = Vec::new();
    for (at, (d, n)) in runs {
        let ev = run(&d);
        assert!(failure(&ev, n).is_none(), "{at}: {:?}", failure(&ev, n));
        sets.push((at, splits(&ev, &d, n, &labels)));
    }
    for (at, got) in &sets[1..] {
        assert_eq!(got, &sets[0].1, "{at} against {}: the wall sets", sets[0].0);
    }
}

/// `node`'s face pieces named by their walls, each as its own plane
/// with its walls' planes, sorted (a tied row counts once per
/// candidate): [`splits`] read by geometry, for members whose names
/// [`label`] does not read.
fn plane_splits(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for (name, entry) in table(ev, node).iter() {
        let Some(RoleSeg::Fragment(Qualifier::Borders(walls))) = name.path.last() else {
            continue;
        };
        if name.kind != EntityKind::Face {
            continue;
        }
        let mut set: Vec<String> = walls.iter().map(|w| named_plane(ev, w)).collect();
        set.sort();
        let count = match entry {
            Entry::Unique(_) => 1,
            Entry::Tied(es) => es.len(),
        };
        for _ in 0..count {
            out.push((plane_label(ev, node, name), set.clone()));
        }
    }
    out.sort();
    out
}

/// The plane of the face `n` names, read in the table of the node that
/// minted it, or through the read it was taken from where that table
/// does not hold it.
fn named_plane(ev: &Evaluation<f64>, n: &StableName) -> String {
    match (table(ev, n.node).lookup(n), n.path.as_slice()) {
        (Some(_), _) => plane_label(ev, n.node, n),
        (None, [RoleSeg::From { of, .. }]) => named_plane(ev, of),
        (None, _) => panic!("{n:?} is named by no table it cites"),
    }
}

/// One letterform prism: `poly` on its own xy, extruded `depth` along
/// its own z; with `on`, its copy placed against that body on the frame
/// `(u, v)` through the origin.
fn letter(
    doc: ProfileDoc,
    on: Option<RecipeNodeId>,
    poly: &[(f64, f64)],
    (u, v): ([f64; 3], [f64; 3]),
    depth: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![poly.to_vec()])),
    );
    let (doc, prism) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(depth),
            slide: editor_core::straight(),
        },
    );
    match on {
        None => {
            crate::fixture::own_frame([0.0; 3], u, v);
            (doc, prism)
        }
        Some(root) => crate::fixture::against(doc, root, prism, &axes_at([0.0; 3], u, v)),
    }
}

/// **The tour's silhouette names through an intersect of an
/// intersect**: an H on xy extruded +z, a T on yz extruded +x and a C
/// on zx extruded +y; `two` = H ∩ T and `three` = C ∩ `two`. In
/// `three`, `two`'s T-shaped face at x = 2 coincides with the C's two
/// arm tips there: the bar and the stem's foot are held through them,
/// and the stem between is lost and borders both. Red when a sector
/// the C holds is read off a wide corner's other half: the lost stem
/// was recorded as held, and the arm tips' pieces bordered no discard
/// between them. Each member order builds and names its pieces by the
/// same walls, read by their planes.
#[test]
fn the_silhouette_letters_name_through_an_intersect_of_an_intersect() {
    let h = [
        (0.0, 0.0),
        (0.5, 0.0),
        (0.5, 1.25),
        (1.5, 1.25),
        (1.5, 0.0),
        (2.0, 0.0),
        (2.0, 3.0),
        (1.5, 3.0),
        (1.5, 1.75),
        (0.5, 1.75),
        (0.5, 3.0),
        (0.0, 3.0),
    ];
    let t = [
        (1.25, 0.0),
        (1.75, 0.0),
        (1.75, 2.5),
        (3.0, 2.5),
        (3.0, 3.0),
        (0.0, 3.0),
        (0.0, 2.5),
        (1.25, 2.5),
    ];
    let c = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.5, 2.0),
        (2.5, 0.5),
        (0.5, 0.5),
        (0.5, 2.0),
        (0.0, 2.0),
    ];
    let doc = ProfileDoc::empty_derived("silhouette", Tol::witness());
    let (doc, h) = letter(doc, None, &h, ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), 3.0);
    let (doc, t) = letter(doc, Some(h), &t, ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), 2.0);
    let (doc, c) = letter(doc, Some(h), &c, ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), 3.0);
    let mut sets = Vec::new();
    for (hs, cs) in [(false, false), (true, false), (false, true), (true, true)] {
        let (doc, two) = insert(
            doc.clone(),
            Node::Intersect {
                members: editor_core::Bodies::spelled(if hs {
                    vec![t.into(), h.into()]
                } else {
                    vec![h.into(), t.into()]
                }),
            },
        );
        let (doc, three) = insert(
            doc,
            Node::Intersect {
                members: editor_core::Bodies::spelled(if cs {
                    vec![two.into(), c.into()]
                } else {
                    vec![c.into(), two.into()]
                }),
            },
        );
        let ev = run(&doc);
        let at = format!(
            "{}, {}",
            if hs { "T ∩ H" } else { "H ∩ T" },
            if cs { "two ∩ C" } else { "C ∩ two" }
        );
        assert!(
            failure(&ev, two).is_none(),
            "{at}: two: {:?}",
            failure(&ev, two)
        );
        assert!(
            failure(&ev, three).is_none(),
            "{at}: three: {:?}",
            failure(&ev, three)
        );
        sets.push((at, plane_splits(&ev, three)));
    }
    for (at, got) in &sets[1..] {
        assert_eq!(got, &sets[0].1, "{at} against {}: the wall sets", sets[0].0);
    }
}

/// A stepped plate, `[0,3] × [0,2] × [0,2]` less an L pocket above
/// `z = 1`: its lower top `plate:z=1.00` is `[0,2] × [0,1] ∪
/// [0,1] × [1,1.5]`, and its riser `plate:y=1.00` stands at `y = 1` for
/// `x` in `[1,2]`. Returns the document, the plate, and the members
/// `more` after it, labelled.
fn stepped_plate_and(
    label: &'static str,
    more: Vec<(&'static str, Mem)>,
) -> (
    ProfileDoc,
    Vec<RecipeNodeId>,
    BTreeMap<RecipeNodeId, &'static str>,
) {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, blk) = add(doc, None, &b((0.0, 3.0), (0.0, 2.0), (0.0, 2.0)));
    let pocket = vec![vec![
        (-1.0, -1.0),
        (2.0, -1.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 1.5),
        (-1.0, 1.5),
    ]];
    let (doc, pk) = add(doc, Some(blk), &Mem::Prism(pocket, 1.0, 2.0));
    let (mut doc, plate) = insert(
        doc,
        Node::Subtract {
            from: blk.into(),
            tool: pk.into(),
        },
    );
    let mut ids = vec![plate];
    let mut labels = BTreeMap::from([(plate, "plate")]);
    for (l, m) in more {
        let (d, id) = add(doc, Some(blk), &m);
        doc = d;
        ids.push(id);
        labels.insert(id, l);
    }
    (doc, ids, labels)
}

/// Each split parent's wall sets, as [`splits`] reads them.
type Splits = BTreeMap<String, Vec<Vec<String>>>;

/// A node's [`Splits`], or why it refuses.
type SplitsRead = Result<Splits, Box<NodeErrorKind>>;

/// `node`'s split parents' wall sets, or why it refuses.
fn read_splits(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    labels: &BTreeMap<RecipeNodeId, &str>,
) -> SplitsRead {
    let ev = run(doc);
    match failure(&ev, node) {
        None => Ok(splits(&ev, doc, node, labels)),
        Some(e) => Err(Box::new(e.clone())),
    }
}

/// What the union of `ids` in each member order decides: its split
/// parents' wall sets, or why it refuses.
fn splits_by_order(
    doc: &ProfileDoc,
    ids: &[RecipeNodeId],
    labels: &BTreeMap<RecipeNodeId, &str>,
) -> Vec<(Vec<usize>, SplitsRead)> {
    permutations(&(0..ids.len()).collect::<Vec<_>>())
        .into_iter()
        .map(|order| {
            let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
            let (d, n) = crate::fixture::union_over(doc.clone(), &ordered);
            (order, read_splits(&d, n, labels))
        })
        .collect()
}

/// What [`stepped_plate_and`] and [`labelled`] return: the document, its
/// members, and their labels.
type Members = (
    ProfileDoc,
    Vec<RecipeNodeId>,
    BTreeMap<RecipeNodeId, &'static str>,
);

/// Every member order of the union of `members` publishes one set of
/// split parents, `right` among them.
fn right_in_every_order(
    label: &str,
    (doc, ids, labels): &Members,
    right: &[(&str, Vec<Vec<String>>)],
) {
    assert_right(label, &splits_by_order(doc, ids, labels), right);
}

/// Every order of `read` publishes one set of split parents, `right`
/// among them: `right` is judged by hand, and what it leaves out has to
/// agree.
fn assert_right(
    label: &str,
    read: &[(Vec<usize>, SplitsRead)],
    right: &[(&str, Vec<Vec<String>>)],
) {
    let right: Splits = right
        .iter()
        .map(|(parent, sets)| {
            let mut sets = sets.clone();
            sets.iter_mut().for_each(|s| s.sort());
            sets.sort();
            ((*parent).to_owned(), sets)
        })
        .collect();
    let holds = |got: &Splits| {
        right
            .iter()
            .all(|(parent, sets)| got.get(parent) == Some(sets))
    };
    let agreed = read
        .iter()
        .find_map(|(_, got)| got.as_ref().ok().filter(|got| holds(got)));
    let wrong: Vec<String> = read
        .iter()
        .filter(|(_, got)| agreed.is_none() || got.as_ref().ok() != agreed)
        .map(|(order, got)| format!("{order:?}: {got:?}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "{label}: {} of {} orders are wrong. Right: {right:?}. The first wrong: {}. An order that \
         is right: {agreed:?}",
        wrong.len(),
        read.len(),
        wrong[0]
    );
}

/// The diamond of the joined-seam rows: a prism whose upper corner in
/// plan is `(x, 1)`.
fn diamond(x: f64) -> (&'static str, Mem) {
    (
        "dia",
        Mem::Prism(
            vec![vec![(x + 0.15, 0.8), (x, 1.0), (x - 0.15, 0.8), (x, 0.6)]],
            0.47,
            0.56,
        ),
    )
}

/// `n` copies of the wall `dia:slant`, then `more`.
fn with_diamond(more: &[&str]) -> Vec<String> {
    w(&[&["dia:slant"; 4], more].concat())
}

/// What the bottom of a bar `t` across the stepped plate borders: the
/// plate lies under all of it but its two ends.
fn bar_bottom() -> (&'static str, Vec<Vec<String>>) {
    ("t:z=0.50", vec![w(&["plate:y=0.00"]), w(&["plate:y=2.00"])])
}

/// **Which half of a joined seam an obstacle touches decides whether it
/// is cited.** `m` covers the stepped plate's pocket extension, so its
/// wall at `y = 1` merges with the riser, and the lower top's edge there
/// is joined at `x = 1`: `m`'s lost region borders only the half at
/// `x ≤ 1`.
///
/// - `t` crosses `m` and the lower top, so the two are one divider. A
///   diamond's corner on the riser's half touches no lost region of the
///   top and is not cited; one on `m`'s half, at `(0.75, 1, 1)`, touches
///   `m`'s and is part of the divider.
/// - A `t` that crosses the riser's half alone, at `x` in `[1.5, 1.7]`,
///   meets no lost region of `m`'s, so only `t` divides.
///
/// West of `t` the top meets `m`'s wall where it is not merged with the
/// riser, so that piece cites `m`'s wall alone.
#[test]
fn an_obstacle_on_a_joined_seam_is_cited_by_the_half_it_touches() {
    let m = || ("m", b((-0.5, 1.3), (1.0, 1.6), (0.5, 2.2)));
    let t = |x| ("t", b(x, (-1.0, 3.0), (0.5, 2.5)));
    let far = stepped_plate_and("joined_far_half", vec![m(), t((0.4, 0.6)), diamond(1.6)]);
    right_in_every_order(
        "far half",
        &far,
        &[
            (
                "plate:z=1.00",
                vec![
                    w(&["m:y=1.00", "t:x=0.40"]),
                    w(&["plate:y=1.00+m:y=1.00", "t:x=0.60"]),
                ],
            ),
            (
                "plate:z=2.00",
                vec![
                    w(&["m:y=1.60", "t:x=0.40"]),
                    w(&["m:x=1.30", "m:y=1.60", "t:x=0.60"]),
                ],
            ),
            bar_bottom(),
        ],
    );
    let near = stepped_plate_and("joined_near_half", vec![m(), t((0.2, 0.4)), diamond(0.75)]);
    right_in_every_order(
        "near half",
        &near,
        &[
            (
                "plate:z=1.00",
                vec![
                    w(&["m:y=1.00", "t:x=0.20"]),
                    with_diamond(&["plate:y=1.00+m:y=1.00", "t:x=0.40"]),
                ],
            ),
            (
                "plate:z=2.00",
                vec![
                    w(&["m:y=1.60", "t:x=0.20"]),
                    w(&["m:x=1.30", "m:y=1.60", "t:x=0.40"]),
                ],
            ),
            bar_bottom(),
        ],
    );
    let beside = stepped_plate_and("joined_beside", vec![m(), t((1.5, 1.7))]);
    right_in_every_order(
        "beside",
        &beside,
        &[
            ("plate:y=1.00", vec![w(&["t:x=1.70"])]),
            ("plate:y=1.00+m:y=1.00", vec![w(&["t:x=1.50"])]),
            ("plate:z=1.00", vec![w(&["t:x=1.50"]), w(&["t:x=1.70"])]),
            ("plate:z=2.00", vec![w(&["t:x=1.50"]), w(&["t:x=1.70"])]),
            bar_bottom(),
        ],
    );
}

/// **A wall that runs on past a corner is cited on one side of it.** The
/// top is an L with its inner corner at `(1, 1)`. `wall` covers its arm
/// past `y = 1`, and runs on along the L's own side at `y = 1` for `x > 1`,
/// where the top ends and lost nothing. `post` stands in the corner and
/// cuts the top in two, so the left piece cites both and the right piece
/// `post` alone.
#[test]
fn a_wall_that_runs_past_a_corner_is_cited_on_one_side_of_it() {
    right_in_every_order(
        "past a corner",
        &labelled(
            "past_a_corner",
            vec![
                (
                    "ell",
                    Mem::Prism(
                        vec![vec![
                            (0.0, 0.0),
                            (2.0, 0.0),
                            (2.0, 1.0),
                            (1.0, 1.0),
                            (1.0, 2.0),
                            (0.0, 2.0),
                        ]],
                        0.0,
                        1.0,
                    ),
                ),
                ("wall", b((-1.0, 2.0), (1.0, 3.0), (0.5, 1.0))),
                ("post", b((1.0, 1.2), (-1.0, 1.1), (0.47, 1.06))),
            ],
        ),
        &[(
            "ell:z=1.00",
            vec![w(&["post:x=1.00", "wall:y=1.00"]), w(&["post:x=1.20"])],
        )],
    );
}

/// The stepped plate with `m` in two, `m1` over `x` in `[-0.5, 0.7]` and
/// `m2` over `[0.6, 1.3]`, so the lower top's edge at `y = 1` can be
/// joined in several steps; and a diamond whose corner is at `(x, 1)`.
fn twice_joined(label: &'static str, x: f64) -> Members {
    stepped_plate_and(
        label,
        vec![
            ("m1", b((-0.5, 0.7), (1.0, 1.6), (0.5, 2.2))),
            ("m2", b((0.6, 1.3), (1.0, 1.6), (0.5, 2.2))),
            ("t", b((0.2, 0.4), (-1.0, 3.0), (0.5, 2.5))),
            diamond(x),
        ],
    )
}

/// The split parents of [`twice_joined`] besides the lower top.
fn twice_joined_and(top: Vec<Vec<String>>) -> Vec<(&'static str, Vec<Vec<String>>)> {
    vec![
        ("plate:z=1.00", top),
        (
            "plate:z=2.00",
            vec![
                w(&["m1:y=1.60", "t:x=0.20"]),
                w(&["m2:x=1.30", "m1:y=1.60+m2:y=1.60", "t:x=0.40"]),
            ],
        ),
        bar_bottom(),
    ]
}

/// **A corner on the near half of a seam joined in several steps** is
/// part of the divider, as in
/// [`an_obstacle_on_a_joined_seam_is_cited_by_the_half_it_touches`].
#[test]
fn a_corner_on_the_near_half_of_a_seam_joined_twice_is_part_of_the_divider() {
    right_in_every_order(
        "near, joined twice",
        &twice_joined("joined_twice_near", 0.75),
        &twice_joined_and(vec![
            w(&["m1:y=1.00", "t:x=0.20"]),
            with_diamond(&["plate:y=1.00+m1:y=1.00+m2:y=1.00", "t:x=0.40"]),
        ]),
    );
}

/// **A corner on the far half of a seam joined in several steps** is
/// not cited, as in
/// [`an_obstacle_on_a_joined_seam_is_cited_by_the_half_it_touches`].
#[test]
fn a_corner_on_the_far_half_of_a_seam_joined_twice_is_not_cited() {
    right_in_every_order(
        "far, joined twice",
        &twice_joined("joined_twice_far", 1.6),
        &twice_joined_and(vec![
            w(&["m1:y=1.00", "t:x=0.20"]),
            w(&["plate:y=1.00+m1:y=1.00+m2:y=1.00", "t:x=0.40"]),
        ]),
    );
}

/// **An edge that runs along two lost regions meets both of them.** The
/// plate's piece south of `y = 3` borders `b`'s lost region, which divides
/// the top, and east of the notch `a`'s, which borders that piece alone.
/// Their walls are one, `a:y=3 + b:y=3`, so the piece's side there is one
/// edge. Reading that edge's borders at `a`'s region alone leaves the piece
/// no divider.
#[test]
fn an_edge_along_two_lost_regions_meets_both() {
    let notched = vec![
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 6.0),
        (5.0, 6.0),
        (5.0, 3.0),
        (4.0, 3.0),
        (4.0, 6.0),
        (0.0, 6.0),
    ];
    right_in_every_order(
        "one edge, two lost regions",
        &labelled(
            "one_edge_two_regions",
            vec![
                ("p", Mem::Prism(vec![notched], 0.0, 2.0)),
                ("a", b((4.0, 7.0), (3.0, 6.0), (1.0, 4.0))),
                ("b", b((0.0, 4.0), (3.0, 4.0), (-1.0, 5.0))),
            ],
        ),
        &[(
            "p:z=2.00",
            vec![w(&["a:y=3.00+b:y=3.00"]), w(&["b:y=4.00"])],
        )],
    );
}

/// **An edge along two lost regions that cross**: `a` stands on an L and
/// `b` runs through it and out of the L's foot, their walls at `x = 2` one.
#[test]
fn an_edge_along_two_lost_regions_that_cross_meets_both() {
    let ell = vec![
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 3.0),
        (4.0, 3.0),
        (4.0, 4.0),
        (0.0, 4.0),
    ];
    right_in_every_order(
        "one edge, two crossing regions",
        &labelled(
            "one_edge_two_crossing",
            vec![
                ("p", Mem::Prism(vec![ell], 0.0, 2.0)),
                ("a", b((2.0, 3.0), (0.0, 3.0), (2.0, 5.0))),
                ("b", b((2.0, 8.0), (1.0, 2.0), (1.0, 3.0))),
            ],
        ),
        &[(
            "p:z=2.00",
            vec![
                w(&["a:x=3.00", "b:y=1.00"]),
                w(&["a:x=2.00+b:x=2.00", "a:x=3.00", "a:y=3.00", "b:y=2.00"]),
            ],
        )],
    );
}

/// `from` cut by `tool`, read as [`read_splits`] does.
fn cut((doc, _, labels): &Members, from: RecipeNodeId, tool: RecipeNodeId) -> SplitsRead {
    let (doc, node) = insert(
        doc.clone(),
        Node::Subtract {
            from: from.into(),
            tool: tool.into(),
        },
    );
    read_splits(&doc, node, labels)
}

/// **A tool that rests on the top loses region over the top's edge**, held
/// in the tool's sense turned. The slot `a` divides the top, and `b` rests on
/// it north of the slot and overhangs it past `x = 3`. That part of `b`'s
/// bottom is lost, borders one piece and touches no slot, so `p`'s wall there
/// is not cited. Read in its own sense, the tool's bottom faces against the
/// top, and the reading refuses.
#[test]
fn a_tool_resting_on_the_top_loses_its_overhang_in_the_tops_sense() {
    let ell = vec![
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 1.0),
        (3.0, 1.0),
        (3.0, 7.0),
        (0.0, 7.0),
    ];
    let (doc, ids, labels) = labelled(
        "a_tool_resting_on_the_top",
        vec![
            ("p", Mem::Prism(vec![ell], 0.0, 2.0)),
            ("a", b((0.0, 9.0), (1.0, 2.0), (1.0, 2.0))),
            ("b", b((1.0, 4.0), (3.0, 4.0), (2.0, 1.0))),
        ],
    );
    let read: Vec<_> = [[1, 2], [2, 1]]
        .into_iter()
        .map(|order| {
            let (doc, tool) = crate::fixture::union_over(doc.clone(), &order.map(|i| ids[i]));
            let at = (doc, ids.clone(), labels.clone());
            (order.to_vec(), cut(&at, ids[0], tool))
        })
        .collect();
    assert_right(
        "a tool resting on the top",
        &read,
        &[
            ("p:z=2.00", vec![w(&["p:y=1.00+a:y=1.00"])]),
            ("p:z=2.00+b:z=2.00", vec![w(&["a:y=2.00"])]),
        ],
    );
}

/// **A face divided along a line cites the walls that meet it there.** The
/// keel `k` cuts a groove from below whose tip reaches the top along
/// `x = 3`, so it takes no area there, and the line is all the top lost.
#[test]
fn a_top_parted_along_a_line_cites_the_slants_that_part_it() {
    let at = labelled(
        "a_top_parted_along_a_line",
        vec![
            ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 2.0))),
            (
                "k",
                Mem::Side(vec![(3.0, 2.0), (1.0, -1.0), (5.0, -1.0)], 7.0, 8.0),
            ),
        ],
    );
    let read = [(vec![0, 1], cut(&at, at.1[0], at.1[1]))];
    let slants = vec![w(&["k:slant"]), w(&["k:slant"])];
    assert_right("a keel", &read, &[("p:z=2.00", slants)]);
}

/// The tool orders of `from − tools` over `members`, each read as
/// [`read_splits`] does.
fn cut_by_order((doc, ids, labels): &Members) -> Vec<(Vec<usize>, SplitsRead)> {
    permutations(&(1..ids.len()).collect::<Vec<_>>())
        .into_iter()
        .map(|order| {
            let tool = order.iter().map(|&i| ids[i].into()).collect();
            let (doc, node) = insert(
                doc.clone(),
                Node::Subtract {
                    from: ids[0].into(),
                    tool: editor_core::Bodies::spelled(tool),
                },
            );
            (order, read_splits(&doc, node, labels))
        })
        .collect()
}

/// **A wall that a later cut parts still cites what an earlier cut left it
/// at.** The groove `a` leaves its slant at the block's bottom, along one edge
/// from `y = 2` to `5`. The post `c` then takes the middle of the slant, and
/// the far piece's edge was split off the middle's, which died with it. Both
/// pieces meet the bottom, in either order of the tools, and with a second
/// groove `b` beside `a`.
#[test]
fn a_slant_that_a_post_parts_cites_the_bottom_on_both_sides() {
    let groove =
        |xs: [f64; 3], y1, dy| Mem::Side(vec![(xs[0], 2.0), (xs[1], -1.0), (xs[2], -1.0)], y1, dy);
    let p = ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 2.0)));
    let a = ("a", groove([4.0, 2.0, 5.5], 5.0, 3.0));
    let second = ("b", groove([3.0, 1.0, 4.0], 4.0, 1.0));
    let c = ("c", b((4.0, 5.0), (3.0, 4.0), (0.0, 3.0)));
    for (label, members) in [
        ("two tools", vec![p.clone(), a.clone(), c.clone()]),
        ("three tools", vec![p, a, second, c]),
    ] {
        let at = labelled("a_slant_that_a_post_parts", members);
        for (order, read) in cut_by_order(&at) {
            let read = read.unwrap();
            let far = |set: &Vec<String>| set.contains(&"c:y=4.00".to_owned());
            let bottom = |set: &&Vec<String>| set.contains(&"p:z=0.00".to_owned());
            let slants: Vec<_> = read["a:slant"].iter().filter(|s| far(s)).collect();
            assert!(!slants.is_empty(), "{label} {order:?}: {read:?}");
            assert!(slants.iter().all(bottom), "{label} {order:?}: {slants:?}");
        }
    }
}

/// **A boss flush with a hole's rim cites its sides there.** The shape of
/// [`a_plates_top_parted_by_posts_beside_an_arced_hole_is_named_by_their_walls`]
/// with straight edges: the hole is a square with a step of the plate let
/// into its south side, and the boss stands on the whole square. The plate's
/// top is dropped but where the step, and the two posts, held it up: all
/// round the boss, so its face meets what was dropped along all four sides.
#[test]
fn a_boss_flush_with_a_holes_rim_cites_its_sides_there() {
    let plate = vec![
        vec![(0.0, 0.0), (20.0, 0.0), (20.0, 12.0), (0.0, 12.0)],
        vec![
            (8.0, 4.0),
            (8.0, 8.0),
            (12.0, 8.0),
            (12.0, 4.0),
            (11.0, 4.0),
            (11.0, 5.0),
            (9.0, 5.0),
            (9.0, 4.0),
        ],
    ];
    let (doc, ids, labels) = labelled(
        "a_boss_flush_with_a_hole",
        vec![
            ("p", Mem::Prism(plate, 0.0, 2.0)),
            ("boss", b((8.0, 12.0), (4.0, 8.0), (2.0, 3.0))),
            ("l", b((2.0, 6.0), (5.0, 7.0), (1.0, 4.0))),
            ("r", b((14.0, 18.0), (5.0, 7.0), (1.0, 4.0))),
            ("beam", b((3.0, 17.0), (6.0, 6.5), (3.0, 2.0))),
        ],
    );
    let read: Vec<_> = permutations(&[1, 2, 3, 4])
        .into_iter()
        .map(|order| {
            let joined: Vec<_> = order.iter().map(|&i| ids[i]).collect();
            let (doc, joined) = crate::fixture::union_over(doc.clone(), &joined);
            let at = (doc, ids.clone(), labels.clone());
            (order, cut(&at, joined, ids[0]))
        })
        .collect();
    assert_right(
        "a boss flush with a hole",
        &read,
        &[
            (
                "p:z=2.00",
                vec![
                    w(&["l:x=2.00", "l:x=6.00", "l:y=5.00", "l:y=7.00"]),
                    w(&["r:x=14.00", "r:x=18.00", "r:y=5.00", "r:y=7.00"]),
                ],
            ),
            // The boss is the body's, whose names pass on, and `p` the tool's.
            (
                "boss:z=2.00+p:z=2.00",
                vec![w(&[
                    "boss:x=12.00",
                    "boss:x=8.00",
                    "boss:y=4.00",
                    "boss:y=8.00",
                ])],
            ),
        ],
    );
}

/// **A wall along one member's rim is cited from across it, whichever came
/// first.** `p`'s top ends and `q`'s begins at `y = 1`, and the two are one
/// face. `w` stands on `q` from there and `s` on `p` up to there, and what
/// they cover meets along that line, so they are one divider. The piece to
/// the right runs along `w`'s wall there on `p`'s side, where the region
/// lost across it was `q`'s.
#[test]
fn a_wall_along_a_rim_is_cited_from_the_other_members_side() {
    right_in_every_order(
        "one rim, two members",
        &labelled(
            "one_rim_two_members",
            vec![
                ("p", b((0.0, 6.0), (0.0, 1.0), (0.0, 2.0))),
                ("q", b((2.0, 6.0), (1.0, 4.0), (0.0, 2.0))),
                ("w", b((1.0, 5.0), (1.0, 2.0), (1.0, 3.0))),
                ("s", b((2.0, 3.0), (-1.0, 1.0), (1.0, 2.0))),
            ],
        ),
        &[
            ("p:z=2.00", vec![w(&["s:x=2.00"])]),
            (
                "p:z=2.00+q:z=2.00",
                vec![w(&["s:x=3.00", "w:x=5.00", "w:y=1.00", "w:y=2.00"])],
            ),
        ],
    );
}

/// **A wall on the line that two members meet along.** `a` and `c` touch at
/// `x = 0` and their tops are one face. `m` covers `a`'s up to that line, `t`
/// cuts it, and `s`'s slant passes through the corner at the origin. The
/// piece right of `t` runs along `m`'s wall at `x = 0` on `c`'s side, and
/// `s`'s slant under `m` ends at the corner, on the wall at `y = 0`. With
/// `c` running on past the corner, `long`, that wall is `a`'s alone. Some
/// orders refuse a step, and every order that builds has the one right table.
fn a_wall_where_two_members_meet(label: &'static str, long: bool) {
    let at = labelled(
        label,
        vec![
            ("a", b((-3.0, 0.0), (-2.0, 0.0), (0.0, 1.0))),
            (
                "c",
                b((0.0, 3.0), (-2.0, if long { 2.0 } else { 0.0 }), (0.0, 1.0)),
            ),
            ("m", b((-1.0, 0.0), (-1.0, 1.3), (0.998, 0.004))),
            (
                "s",
                Mem::Prism(vec![vec![(1.1, -1.1), (1.1, 1.6), (-1.6, 1.6)]], 0.4, 1.0),
            ),
            ("t", b((-1.2, -0.9), (-3.0, 2.0), (0.3, 1.5))),
        ],
    );
    let read = splits_by_order(&at.0, &at.1, &at.2);
    let (built, refused): (Vec<_>, Vec<_>) = read.into_iter().partition(|(_, got)| got.is_ok());
    assert_eq!(built.len(), 80, "{label}: the orders that build");
    for (order, got) in &refused {
        assert!(
            matches!(got, Err(e) if matches!(**e, NodeErrorKind::FoldStep { .. })),
            "{label} {order:?}: {got:?}"
        );
    }
    let mut right = w(&["m:x=0.00", "m:y=-1.00", "s:slant", "s:x=1.10", "t:x=-0.90"]);
    let mut wall = "a:y=0.00+c:y=0.00";
    if long {
        right.push("s:y=1.60".to_owned());
        wall = "a:y=0.00";
    }
    for (order, got) in &built {
        let got = got.as_ref().unwrap();
        let mut tops = got["a:z=1.00+c:z=1.00"].clone();
        tops.iter_mut().for_each(|t| t.sort());
        right.sort();
        assert_eq!(tops, [right.clone()], "{label} {order:?}: the top");
        assert!(
            got["s:slant"].iter().any(|s| s.contains(&wall.to_owned())),
            "{label} {order:?}: the slant: {got:?}"
        );
    }
    let first = built[0].1.as_ref().unwrap();
    let agree = built
        .iter()
        .all(|(_, got)| got.as_ref().ok() == Some(first));
    assert!(agree, "{label}: the orders that build differ");
}

/// [`a_wall_where_two_members_meet`], both ending at the corner.
#[test]
fn a_wall_where_two_members_end_together_is_cited_in_every_order() {
    a_wall_where_two_members_meet("two members end together", false);
}

/// [`a_wall_where_two_members_meet`], one running on past the corner.
#[test]
fn a_wall_where_one_member_runs_on_is_cited_in_every_order() {
    a_wall_where_two_members_meet("one member runs on", true);
}

/// **Three members' edges on one line.** `p`, `r` and `q` end at `y = 2`,
/// each over its own part, and `w` covers `p` and `r` up to there. What is
/// left of the one face they make, right of the divider `t`, runs along
/// `w`'s wall on `q`'s side.
#[test]
fn a_wall_along_three_members_rims_is_cited_in_every_order() {
    right_in_every_order(
        "one line, three members",
        &labelled(
            "one_line_three_members",
            vec![
                ("p", b((0.0, 3.0), (0.0, 2.0), (0.0, 2.0))),
                ("q", b((2.0, 7.0), (2.0, 4.0), (0.0, 2.0))),
                ("r", b((3.0, 9.0), (0.0, 2.0), (0.0, 2.0))),
                ("w", b((1.0, 5.0), (1.0, 2.0), (1.0, 3.0))),
                ("t", b((2.0, 2.5), (-1.0, 2.0), (1.0, 2.5))),
            ],
        ),
        &[
            ("p:z=2.00", vec![w(&["t:x=2.00", "w:x=1.00", "w:y=1.00"])]),
            (
                "p:z=2.00+q:z=2.00+r:z=2.00",
                vec![w(&[
                    "p:y=2.00+w:y=2.00+t:y=2.00",
                    "t:x=2.50",
                    "w:x=5.00",
                    "w:y=1.00",
                ])],
            ),
        ],
    );
}

/// **An intersect's one step**, which every order gets alike. `b`'s top is
/// part of the face that `p`'s is, and what it lost over `p`'s notch borders
/// the first piece along `y = 2` and lies across `x = 6` from the second.
#[test]
fn an_intersects_piece_cites_the_rim_that_the_other_operand_lost_across() {
    let notched = vec![
        (0.0, 0.0),
        (7.0, 0.0),
        (7.0, 5.0),
        (6.0, 5.0),
        (6.0, 2.0),
        (3.0, 2.0),
        (3.0, 5.0),
        (0.0, 5.0),
    ];
    let (doc, ids, labels) = labelled(
        "intersect_across_a_rim",
        vec![
            ("p", Mem::Prism(vec![notched], 0.0, 2.0)),
            ("a", b((6.0, 7.0), (3.0, 9.0), (1.0, 3.0))),
            ("b", b((5.0, 6.0), (-1.0, 7.0), (-1.0, 3.0))),
        ],
    );
    let read: Vec<_> = [[1, 2], [2, 1]]
        .into_iter()
        .map(|order| {
            let (doc, tool) = crate::fixture::union_over(doc.clone(), &order.map(|i| ids[i]));
            let (doc, node) = intersect_over(doc, &[ids[0], tool]);
            (order.to_vec(), read_splits(&doc, node, &labels))
        })
        .collect();
    assert_right(
        "an intersect",
        &read,
        &[
            ("p:z=2.00", vec![w(&["a:y=3.00", "p:x=6.00"])]),
            (
                "p:z=2.00+b:z=2.00",
                vec![w(&["b:x=5.00", "b:x=6.00", "p:y=0.00", "p:y=2.00"])],
            ),
        ],
    );
}

/// `c`, `d` and `b` abut or overlap, `a` covers `b` and `d` past `c`'s edge at
/// `y = 5`, and `e` crosses `c`: the walls that `c`'s two pieces cite, the
/// small one's first.
fn covered_past_an_edge(label: &'static str, tops: [Mem; 3], a: Mem, e: Mem, walls: [&[&str]; 2]) {
    let [c, d, b] = tops;
    let members = vec![("c", c), ("d", d), ("b", b), ("a", a), ("e", e)];
    let [small, large] = walls.map(|walls| vec![w(walls)]);
    right_in_every_order(
        label,
        &labelled(label, members),
        &[("c:z=2.00", small), ("c:z=2.00+d:z=2.00", large)],
    );
}

/// What `a` covers after `b` and `d` merged is one lost region that holds area
/// of each. Only `b`'s part lies along the small piece of `c`, which `b` is no
/// part of, so that piece meets `e` alone.
#[test]
fn a_region_lost_from_two_merged_tops_borders_each_along_its_own_part() {
    covered_past_an_edge(
        "a merged top, covered",
        [
            b((2.0, 7.0), (0.0, 5.0), (0.0, 2.0)),
            b((4.0, 7.0), (3.0, 8.0), (0.0, 2.0)),
            b((0.0, 6.0), (5.0, 8.0), (0.0, 2.0)),
        ],
        b((2.0, 9.0), (5.0, 8.0), (1.0, 2.0)),
        b((3.0, 4.0), (-1.0, 5.0), (1.0, 2.0)),
        [&["e:x=3.00"], &["a:y=5.00", "e:x=4.00"]],
    );
}

/// `d`'s part of what `a` covers stands clear of what `e` does, which `b`'s
/// alone touches. So they are two obstacles, and `a`'s divides nothing.
#[test]
fn a_region_lost_from_two_merged_tops_touches_another_by_each_ones_own_part() {
    covered_past_an_edge(
        "a merged top, clear",
        [
            b((2.0, 9.0), (0.0, 5.0), (0.0, 2.0)),
            b((6.0, 9.0), (3.0, 8.0), (0.0, 2.0)),
            b((0.0, 8.0), (5.0, 8.0), (0.0, 2.0)),
        ],
        b((2.0, 10.0), (5.0, 8.0), (1.0, 2.0)),
        b((3.0, 4.0), (-1.0, 5.0), (1.0, 2.0)),
        [&["e:x=3.00"], &["e:x=4.00"]],
    );
}

/// `a` covers all of `c`'s top and a part of `b`'s and of `d`'s, and the two
/// parts stand 1 apart in the one region that is lost. `d` overlaps `c` there,
/// so its own region, where it joins last, shares area with `c`'s part and not
/// with `b`'s. `b`'s part borders the large piece alone: `a`'s wall at `x = 2`
/// is no divider's.
#[test]
fn two_parts_of_one_lost_region_that_stand_apart_are_two_obstacles() {
    let ell = vec![
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 3.0),
        (9.0, 3.0),
        (9.0, 5.0),
        (0.0, 5.0),
    ];
    right_in_every_order(
        "parts apart",
        &labelled(
            "parts apart",
            vec![
                ("b", Mem::Prism(vec![ell], 0.0, 2.0)),
                ("c", b((4.0, 6.0), (0.0, 3.0), (0.0, 2.0))),
                ("d", b((5.0, 9.0), (0.0, 3.0), (0.0, 2.0))),
                ("a", b((2.0, 7.0), (-1.0, 3.0), (1.0, 2.0))),
                ("e", b((7.0, 8.0), (-1.0, 6.0), (1.0, 3.0))),
            ],
        ),
        &[
            ("b:z=2.00", vec![w(&["a:y=3.00", "e:x=7.00"])]),
            ("b:z=2.00+d:z=2.00", vec![w(&["e:x=8.00"])]),
        ],
    );
}

/// `c` fills a U that is `b`'s, and `a` covers all of `c`'s top and a part of
/// each arm of the U: `b`'s part of the region that is lost is two pieces,
/// which stand 2 apart. The one that `e` does not touch borders the large piece
/// alone: `a`'s wall at `x = 2` is no divider's.
#[test]
fn two_pieces_of_one_members_part_of_a_lost_region_are_two_obstacles() {
    let u = vec![
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 3.0),
        (6.0, 3.0),
        (6.0, 0.0),
        (9.0, 0.0),
        (9.0, 5.0),
        (0.0, 5.0),
    ];
    right_in_every_order(
        "two arms",
        &labelled(
            "two arms",
            vec![
                ("b", Mem::Prism(vec![u], 0.0, 2.0)),
                ("c", b((4.0, 6.0), (0.0, 3.0), (0.0, 2.0))),
                ("a", b((2.0, 7.0), (-1.0, 3.0), (1.0, 3.0))),
                ("e", b((7.0, 8.0), (-1.0, 6.0), (1.0, 4.0))),
            ],
        ),
        &[(
            "b:z=2.00",
            vec![w(&["a:y=3.00", "e:x=7.00"]), w(&["e:x=8.00"])],
        )],
    );
}

/// `p` is a plate with a pocket that `f` and `s` partly fill, and `r` and `e` run
/// across both, `e` over all of `s`. What `e` covers of `p` is a piece on either
/// side of the pocket. The one at `y = 1` is a notch in the piece that is `p`'s
/// alone, so no wall is cited there.
#[test]
fn a_rib_across_a_filled_pocket_covers_the_plate_in_two_pieces() {
    let rim = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 9.0), (0.0, 9.0)];
    let pocket = vec![(2.0, 2.0), (2.0, 7.0), (8.0, 7.0), (8.0, 2.0)];
    right_in_every_order(
        "a rib across a pocket",
        &labelled(
            "a rib across a pocket",
            vec![
                ("p", Mem::Prism(vec![rim, pocket], 0.0, 2.0)),
                ("f", b((5.0, 6.0), (5.0, 7.0), (0.0, 2.0))),
                ("s", b((7.0, 8.0), (1.0, 7.0), (0.0, 2.0))),
                ("r", b((3.0, 5.0), (4.0, 9.0), (1.0, 2.0))),
                ("e", b((7.0, 8.0), (1.0, 10.0), (1.0, 3.0))),
            ],
        ),
        &[("p:z=2.00", vec![w(&["e:x=8.00", "r:x=3.00"])])],
    );
}

/// `h` and `g` are rods about one axis. `h` covers all of `g`'s top, and parts of
/// `k`'s and `m`'s that stand 2 apart, each with an arc of the one rim. `a` lies
/// on `m`'s part alone, so its walls are no divider's. Four of its orders.
#[test]
fn two_parts_with_arcs_of_one_rim_are_two_obstacles() {
    let (doc, ids, labels) = labelled(
        "arcs of one rim",
        vec![
            ("k", b((-4.0, 5.0), (-2.0, -1.0), (0.0, 2.0))),
            ("g", Mem::Rod(1.75, 0.0, 2.0)),
            ("m", b((-3.0, 4.0), (1.0, 5.0), (0.0, 2.0))),
            ("n", b((3.0, 4.0), (-4.0, 2.0), (0.0, 2.0))),
            ("a", b((-1.0, 3.0), (1.0, 4.0), (1.0, 3.0))),
            ("h", Mem::Rod(2.25, 1.0, 2.0)),
        ],
    );
    let read: Vec<_> = [
        [4, 0, 1, 5, 3, 2],
        [0, 1, 2, 3, 4, 5],
        [2, 3, 5, 1, 0, 4],
        [5, 4, 3, 2, 1, 0],
    ]
    .into_iter()
    .map(|order| {
        let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
        let (d, n) = crate::fixture::union_over(doc.clone(), &ordered);
        (order.to_vec(), read_splits(&d, n, &labels))
    })
    .collect();
    let rim = || vec![w(&["h:curved+h:curved"])];
    assert_right(
        "arcs of one rim",
        &read,
        &[("k:z=2.00", rim()), ("k:z=2.00+m:z=2.00+n:z=2.00", rim())],
    );
}

/// `a` lies apart from `t`, so the result of `t`'s step with it can be `a`
/// alone, in `a`'s own keys: what is recorded after is of `a`'s edges there
/// and not of `t`'s.
#[test]
fn a_rim_of_a_member_that_replaced_the_first_is_that_members() {
    right_in_every_order(
        "t inside a",
        &labelled(
            "t inside a",
            vec![
                ("a", b((0.0, 5.0), (0.0, 2.0), (0.0, 2.0))),
                ("t", b((4.3, 4.6), (0.3, 0.6), (0.3, 0.3))),
                ("b", b((-2.0, 3.0), (2.0, 7.0), (0.0, 2.0))),
                ("c", b((2.0, 3.0), (0.0, 2.0), (1.0, 3.0))),
            ],
        ),
        &[
            ("a:z=2.00", vec![w(&["c:x=3.00"])]),
            ("a:z=2.00+b:z=2.00", vec![w(&["c:x=2.00", "c:y=2.00"])]),
        ],
    );
}

/// A step can mint the edge along which the next member meets the
/// accumulation: `c` and `d` end together at `y = 5`, on one line that no
/// edge of one member is.
#[test]
fn a_wall_along_an_edge_that_a_step_minted_is_cited_in_every_order() {
    let ell = vec![
        (2.0, 0.0),
        (5.0, 0.0),
        (5.0, 5.0),
        (3.0, 5.0),
        (3.0, 7.0),
        (2.0, 7.0),
    ];
    right_in_every_order(
        "a minted rim",
        &labelled(
            "a minted rim",
            vec![
                ("c", b((0.0, 2.0), (2.0, 5.0), (0.0, 2.0))),
                ("d", b((2.0, 3.0), (3.0, 5.0), (0.0, 2.0))),
                ("e", b((2.0, 3.0), (3.0, 5.0), (-1.0, 4.0))),
                ("b", Mem::Prism(vec![ell], 0.0, 2.0)),
            ],
        ),
        &[
            ("b:z=2.00", vec![w(&["e:y=5.00"])]),
            (
                "c:z=2.00+b:z=2.00",
                vec![w(&["e:x=2.00", "e:x=3.00", "e:y=3.00"])],
            ),
        ],
    );
}

/// Joining, `a` has the edge along which its top borders what `b` cut off it
/// split in its carve, through one that the carve killed and the result has no key
/// for.
#[test]
fn an_intersects_wall_is_cited_through_an_edge_that_the_carve_killed() {
    let stepped = vec![
        (0.0, 0.0),
        (7.0, 0.0),
        (7.0, 2.0),
        (5.0, 2.0),
        (5.0, 5.0),
        (0.0, 5.0),
    ];
    let (doc, ids, labels) = labelled(
        "intersect_of_a_carved_union",
        vec![
            ("a", Mem::Prism(vec![stepped], 0.0, 2.0)),
            ("b", b((0.0, 2.0), (2.0, 5.0), (0.0, 3.0))),
            ("c", b((0.0, 5.0), (5.0, 7.0), (0.0, 2.0))),
            ("d", b((3.0, 5.0), (0.0, 7.0), (0.0, 2.0))),
        ],
    );
    let read: Vec<_> = permutations(&[1, 2, 3])
        .into_iter()
        .flat_map(|order| {
            let union: Vec<_> = order.iter().map(|&i| ids[i]).collect();
            let (doc, union) = crate::fixture::union_over(doc.clone(), &union);
            let read = |members: [_; 2]| {
                let (doc, node) = intersect_over(doc.clone(), &members);
                read_splits(&doc, node, &labels)
            };
            let first = [&[0], &order[..]].concat();
            let last = [&order[..], &[0]].concat();
            [
                (first, read([ids[0], union])),
                (last, read([union, ids[0]])),
            ]
        })
        .collect();
    assert_right(
        "an intersect of a carved union",
        &read,
        &[
            ("a:z=2.00", vec![w(&["a:y=5.00", "b:x=2.00", "b:y=2.00"])]),
            (
                "a:z=2.00+c:z=2.00+d:z=2.00",
                vec![w(&["a:y=5.00", "d:x=3.00"])],
            ),
        ],
    );
}

/// **A tool resting on the top, by where its lost region lies.** `b` rests on
/// `p`'s top and `c` crosses it, and `b` is cut from `p` with `c`, or joined
/// to them.
///
/// - Over `p`'s notch, `b`'s bottom is lost *across* `p`'s rim from the top.
///   Cut, it is held in the top's sense, so it is region of the one face and
///   `p`'s walls round the notch are cited. Joined, it faces down on a top
///   that faces up, and is region of `b`'s bottom alone.
/// - Past `p`'s edge at `y = 6`, `b`'s bottom is no part of the top that it
///   rests on, and neither piece of the top cites a wall there.
#[test]
fn a_resting_tools_lost_bottom_is_cited_across_the_rim() {
    let notched = vec![
        (0.0, 0.0),
        (5.0, 0.0),
        (5.0, 6.0),
        (4.0, 6.0),
        (4.0, 4.0),
        (1.0, 4.0),
        (1.0, 6.0),
        (0.0, 6.0),
    ];
    let over_a_notch = |c| {
        vec![
            ("p", Mem::Prism(vec![notched.clone()], 0.0, 2.0)),
            ("b", b((1.0, 9.0), (4.0, 5.0), (2.0, 2.0))),
            ("c", c),
        ]
    };
    let past_the_edge = || {
        vec![
            ("p", b((0.0, 6.0), (0.0, 6.0), (0.0, 2.0))),
            ("b", b((1.0, 5.0), (3.0, 9.0), (2.0, 2.0))),
            ("c", b((-1.0, 9.0), (2.0, 3.0), (1.0, 2.0))),
        ]
    };
    let cut_away = |label: &'static str, members, right: &[(&str, Vec<Vec<String>>)]| {
        let (doc, ids, labels) = labelled(label, members);
        let read: Vec<_> = [[1, 2], [2, 1]]
            .into_iter()
            .map(|order| {
                let (doc, tool) = crate::fixture::union_over(doc.clone(), &order.map(|i| ids[i]));
                let at = (doc, ids.clone(), labels.clone());
                (order.to_vec(), cut(&at, ids[0], tool))
            })
            .collect();
        assert_right(label, &read, right);
    };
    cut_away(
        "cut, across",
        over_a_notch(b((2.0, 5.0), (1.0, 4.0), (1.0, 2.0))),
        &[
            (
                "p:z=2.00",
                vec![w(&["c:x=2.00", "c:y=1.00", "p:x=1.00", "p:y=4.00"])],
            ),
            (
                "p:z=2.00+b:z=2.00",
                vec![w(&["c:y=4.00", "p:x=4.00", "p:x=5.00"])],
            ),
        ],
    );
    cut_away(
        "cut, past the edge",
        past_the_edge(),
        &[
            ("p:z=2.00", vec![w(&["c:y=2.00"])]),
            ("p:z=2.00+b:z=2.00", vec![w(&["c:y=3.00"])]),
        ],
    );
    right_in_every_order(
        "joined, across",
        &labelled(
            "joined, across",
            over_a_notch(b((2.0, 3.0), (-1.0, 9.0), (1.0, 2.0))),
        ),
        &[(
            "p:z=2.00",
            vec![
                w(&["c:x=2.00"]),
                w(&["b:y=4.00", "c:x=3.00"]),
                w(&["b:y=5.00"]),
            ],
        )],
    );
    right_in_every_order(
        "joined, past the edge",
        &labelled("joined, past the edge", past_the_edge()),
        &[(
            "p:z=2.00",
            vec![
                w(&["c:y=2.00"]),
                w(&["b:x=1.00", "c:y=3.00"]),
                w(&["b:x=5.00", "c:y=3.00"]),
            ],
        )],
    );
}

/// A prism whose edge lies on the wall of a rod of radius 3, from inside, at
/// `degrees` about its axis, and runs past both its ends.
fn wedge_in_a_rod(degrees: f64) -> Mem {
    let (y, x) = degrees.to_radians().sin_cos();
    let at = |u: f64, v: f64| (3.0 * x + u * x - v * y, 3.0 * y + u * y + v * x);
    let tri = vec![at(0.0, 0.0), at(-1.0, 0.5), at(-1.0, -0.5)];
    Mem::Prism(vec![tri], -1.0, 6.0)
}

/// The cells of each row of `node` that says that an edge lies on a wall, with
/// what it says of the two.
fn edges_on_walls(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<(topo::Relation, Vec<NamedCell>)> {
    let ev = run(doc);
    let rows = ev.stand(node).ok().unwrap().coincidences().to_vec();
    let on_wall = |row: &&editor_core::NamedCoincidence| row.site == topo::DecisionSite::LineOnFace;
    let rows = rows.iter().filter(on_wall);
    rows.map(|row| (row.relation, row.cells.clone())).collect()
}

/// **A rod's wall that tools part along a ruling each is named alike in every
/// order, and each tool's edge is said to lie in the half that it lies in.** The
/// tools reach the wall from inside, along a line and no more. The first cut
/// leaves the wall's two halves one face, and the rows of a later one are about
/// its edge and the half, as the tool's own judgement against the rod says.
#[test]
fn a_tools_edge_on_a_rods_wall_is_in_the_half_that_holds_it() {
    // The halves part at 0 and 180 degrees.
    for degrees in [&[90.0, 270.0][..], &[60.0, 120.0], &[30.0, 100.0, 250.0]] {
        let wedges = degrees.iter().map(|&d| wedge_in_a_rod(d));
        let mut members = vec![("p", Mem::Rod(3.0, 0.0, 4.0))];
        members.extend(["a", "b", "c"].into_iter().zip(wedges));
        let at = labelled("a_rod_parted_along_rulings", members);
        let read = cut_by_order(&at);
        let first = read[0].1.as_ref().unwrap();
        let walls = first.iter().filter(|(of, _)| of.starts_with("p:curved"));
        let pieces: usize = walls.map(|(_, pieces)| pieces.len()).sum();
        assert_eq!(pieces, degrees.len(), "{first:?}");
        let alike = |got: &SplitsRead| got.as_ref().ok() == Some(first);
        assert!(read.iter().all(|(_, got)| alike(got)), "{read:?}");
        for tools in permutations(&(1..at.1.len()).collect::<Vec<_>>()) {
            let (doc, ids, _) = &at;
            let tool = tools.iter().map(|&i| ids[i].into()).collect();
            let (doc, node) = insert(
                doc.clone(),
                Node::Subtract {
                    from: ids[0].into(),
                    tool: editor_core::Bodies::spelled(tool),
                },
            );
            for (relation, cells) in edges_on_walls(&doc, node) {
                let two = (relation, cells.len()) == (topo::Relation::OnCarrier, 2);
                assert!(two, "{tools:?}: {relation:?} {cells:?}");
            }
        }
    }
}

/// **An edge that two of a wall's cells hold is said to lie in both, and in no
/// other.** Two rods stacked end on end have a wall of four quarters, two at
/// each side, which the first cut leaves one face. The second tool's edge runs
/// up two of them.
#[test]
fn a_tools_edge_up_two_rods_walls_is_in_the_two_quarters_that_hold_it() {
    let members = vec![
        ("p", Mem::Rod(3.0, 0.0, 2.0)),
        ("q", Mem::Rod(3.0, 2.0, 2.0)),
        ("a", wedge_in_a_rod(90.0)),
        ("b", wedge_in_a_rod(250.0)),
    ];
    let (doc, ids, _) = labelled("two_rods_parted_along_rulings", members);
    let (doc, rods) = crate::fixture::union_over(doc, &ids[..2]);
    for tools in [[2, 3], [3, 2]] {
        let (doc, node) = insert(
            doc.clone(),
            Node::Subtract {
                from: rods.into(),
                tool: editor_core::Bodies::spelled(tools.map(|i| ids[i].into()).to_vec()),
            },
        );
        let rows = edges_on_walls(&doc, node);
        let meets: Vec<_> = rows
            .iter()
            .filter(|(relation, _)| *relation == topo::Relation::Meet)
            .collect();
        let [(_, meet)] = meets.as_slice() else {
            panic!("{tools:?}: one row of the second tool's edge: {rows:?}")
        };
        assert_eq!(
            meet.len(),
            3,
            "{tools:?}: the edge and two quarters: {meet:?}"
        );
        // Each pair of the row's edge and a quarter is a judged row's.
        let judged = rows.iter().filter(|(relation, cells)| {
            *relation == topo::Relation::OnCarrier && cells.iter().all(|c| meet.contains(c))
        });
        assert_eq!(judged.count(), 2, "{tools:?}: {rows:?}");
    }
}

/// **A cut along rulings of rods stacked end on end builds in every order of
/// its tools.** Until the last tool the rims between the rods wait, so each
/// earlier tool's edge crosses them, and each crossing is named. Red where
/// such a crossing leads to no class that the cut read there.
#[test]
fn tools_edges_across_the_rims_of_stacked_rods_are_named_in_every_order() {
    let two: &[(f64, f64)] = &[(0.0, 2.0), (2.0, 2.0)];
    let three: &[(f64, f64)] = &[(0.0, 1.0), (1.0, 1.0), (2.0, 2.0)];
    for (rods, degrees) in [
        (two, &[60.0, 120.0][..]),
        (two, &[30.0, 100.0, 250.0]),
        (three, &[90.0, 250.0]),
    ] {
        let labels = ["p", "q", "r"].into_iter();
        let mut members: Vec<_> = labels
            .zip(rods.iter().map(|&(z, dz)| Mem::Rod(3.0, z, dz)))
            .collect();
        let wedges = degrees.iter().map(|&d| wedge_in_a_rod(d));
        members.extend(["a", "b", "c"].into_iter().zip(wedges));
        let (doc, ids, _) = labelled("stacked_rods_parted_along_rulings", members);
        let (doc, body) = crate::fixture::union_over(doc, &ids[..rods.len()]);
        for tools in permutations(&(rods.len()..ids.len()).collect::<Vec<_>>()) {
            let (doc, node) = insert(
                doc.clone(),
                Node::Subtract {
                    from: body.into(),
                    tool: editor_core::Bodies::spelled(
                        tools.iter().map(|&t| ids[t].into()).collect(),
                    ),
                },
            );
            let stood = run(&doc)
                .stand(node)
                .map(|_| ())
                .map_err(|e| format!("{e:?}"));
            assert_eq!(stood, Ok(()), "{} rods, {degrees:?}: {tools:?}", rods.len());
        }
    }
}

/// **Two rods that overlap along their axis unite with a post past both in
/// every order, wherever each rod's circle starts.** Where the post comes last,
/// the step before it leaves the rods' walls parted along a rim, and the other
/// rod's own seam ends on that rim. Red where that point has no name: the two
/// orders with the post last then refuse.
#[test]
fn rods_whose_circles_start_apart_unite_with_a_post_in_every_order() {
    for (first, second) in [(0.0, 60.0), (20.0, 200.0), (0.0, 0.0)] {
        let members = vec![
            ("p", b((0.5, 1.5), (-0.3, 0.3), (0.0, 2.5))),
            ("a", Mem::Turned(1.0, 0.0, 1.0, first)),
            ("b", Mem::Turned(1.0, 0.7, 0.9, second)),
        ];
        let (doc, ids, _) = labelled("rods_that_start_apart", members);
        for order in permutations(&[0, 1, 2]) {
            let (doc, node) = crate::fixture::union_over(
                doc.clone(),
                &order.iter().map(|&i| ids[i]).collect::<Vec<_>>(),
            );
            let stood = run(&doc)
                .stand(node)
                .map(|_| ())
                .map_err(|e| format!("{e:?}"));
            assert_eq!(stood, Ok(()), "starts {first} and {second}: {order:?}");
        }
    }
}

/// **A line that several tools divide a face along is cited by all of them.**
/// A groove cut from below takes no area of the top where its tip reaches it,
/// and parts it along a line, here at `x = 3`. Which tool's line completes
/// the division turns on their order, and what the finished top lost does
/// not. Each piece cites the slants on its own side, and the walls of a slot
/// that the line runs into. The grooves lean apart, so that no two slants
/// are one wall.
#[test]
fn a_face_divided_along_a_line_cites_every_tool_on_it() {
    let wide = |y1, dy| Mem::Side(vec![(3.0, 2.0), (1.0, -1.0), (5.0, -1.0)], y1, dy);
    let narrow = |y1, dy| Mem::Side(vec![(3.0, 2.0), (1.5, -1.0), (4.5, -1.0)], y1, dy);
    let p = || ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 2.0)));
    // An L whose inner corner is at `x = 3`, so that the line ends at one.
    let ell = vec![
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (6.0, 3.0),
        (6.0, 6.0),
        (0.0, 6.0),
    ];
    let both = || vec![w(&["a:slant", "b:slant"]); 2];
    for (label, members, top) in [
        (
            "end to end",
            vec![p(), ("a", wide(3.0, 4.0)), ("b", narrow(7.0, 4.0))],
            both(),
        ),
        (
            "overlapping",
            vec![p(), ("a", wide(4.0, 5.0)), ("b", narrow(7.0, 5.0))],
            both(),
        ),
        (
            "from an inner corner",
            vec![
                ("p", Mem::Prism(vec![ell], 0.0, 2.0)),
                ("a", wide(5.0, 2.0)),
                ("b", narrow(7.0, 2.0)),
            ],
            both(),
        ),
        (
            "three",
            vec![
                p(),
                ("a", wide(2.0, 3.0)),
                ("b", narrow(4.0, 2.0)),
                ("c", wide(7.0, 3.0)),
            ],
            vec![w(&["a:slant", "b:slant", "c:slant"]); 2],
        ),
        (
            "into a slot",
            vec![
                p(),
                ("a", wide(3.0, 4.0)),
                ("b", b((2.5, 3.5), (3.0, 7.0), (1.0, 2.0))),
            ],
            vec![
                w(&["a:slant", "b:x=2.50", "b:y=3.00"]),
                w(&["a:slant", "b:x=3.50", "b:y=3.00"]),
            ],
        ),
        (
            "through a slot",
            vec![
                p(),
                ("a", wide(2.5, 3.5)),
                ("b", narrow(7.0, 3.5)),
                ("c", b((2.0, 4.0), (2.5, 3.5), (1.0, 2.0))),
            ],
            vec![
                w(&["a:slant", "b:slant", "c:x=2.00", "c:y=2.50", "c:y=3.50"]),
                w(&["a:slant", "b:slant", "c:x=4.00", "c:y=2.50", "c:y=3.50"]),
            ],
        ),
        (
            "up to a slot across",
            vec![
                p(),
                ("a", wide(2.0, 2.5)),
                ("b", b((-1.0, 9.0), (2.0, 3.0), (1.0, 2.0))),
            ],
            vec![
                w(&["a:slant", "b:y=2.00"]),
                w(&["a:slant", "b:y=2.00"]),
                w(&["b:y=3.00"]),
            ],
        ),
    ] {
        let at = labelled("divided_along_a_line", members);
        assert_right(label, &cut_by_order(&at), &[("p:z=2.00", top)]);
    }
}

/// The same line under a block that rests on the top on one side of it: the
/// piece there is held by the block's bottom too, and both pieces cite both
/// tools.
#[test]
fn a_face_divided_along_a_line_beside_a_resting_tool_cites_every_tool_on_it() {
    let groove = |half, y1, dy| {
        Mem::Side(
            vec![(3.0, 2.0), (3.0 - half, -1.0), (3.0 + half, -1.0)],
            y1,
            dy,
        )
    };
    let at = labelled(
        "divided_beside_a_resting_tool",
        vec![
            ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 2.0))),
            ("a", groove(2.0, 3.0, 4.0)),
            ("b", groove(1.0, 7.0, 4.0)),
            ("r", b((3.0, 6.0), (1.0, 4.0), (2.0, 2.0))),
        ],
    );
    let slants = || vec![w(&["a:slant", "b:slant"])];
    assert_right(
        "a resting tool",
        &cut_by_order(&at),
        &[("p:z=2.00", slants()), ("p:z=2.00+r:z=2.00", slants())],
    );
}

/// The same line in a floor that a slot leaves, which is the slot's face, and
/// so the joining operand's where a groove was cut before it. In the four
/// orders that cut the slot before one of the grooves, each piece of the floor
/// cites both, and `p`'s sides past which the slot's floor was lost. The other
/// two refuse the corner where the grooves meet
/// (`work/partorder/two-grooves-that-meet-end-to-end-refuse-their-corner.md`).
#[test]
fn a_slots_floor_divided_along_a_line_cites_every_tool_on_it() {
    let groove =
        |left, right, y1| Mem::Side(vec![(3.0, 1.0), (left, -1.0), (right, -1.0)], y1, 4.0);
    let at = labelled(
        "a_floor_divided_along_a_line",
        vec![
            ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 3.0))),
            ("f", b((1.0, 9.0), (-1.0, 7.0), (1.0, 3.0))),
            ("a", groove(2.0, 4.0, 3.0)),
            ("b", groove(2.3, 3.6, 7.0)),
        ],
    );
    let read = cut_by_order(&at).into_iter();
    let read: Vec<_> = read.filter(|(order, _)| order[2] != 1).collect();
    assert_eq!(read.len(), 4);
    assert_right(
        "a slot's floor",
        &read,
        &[(
            "f:z=1.00",
            vec![
                w(&["a:slant", "b:slant", "p:y=0.00", "p:y=6.00"]),
                w(&["a:slant", "b:slant", "p:x=8.00", "p:y=0.00", "p:y=6.00"]),
            ],
        )],
    );
}

/// `a`'s line ends inside the top where `b`'s crosses, and neither divides it.
/// The corner that the two lines meet at is held as several, each beside a
/// line that the top lost, so each is told by the slants there.
#[test]
fn a_corner_where_two_slits_meet_is_named() {
    let at = labelled(
        "two_slits_that_meet",
        vec![
            ("p", b((0.0, 7.0), (0.0, 9.0), (0.0, 2.0))),
            (
                "a",
                Mem::Side(vec![(1.0, 2.0), (-0.25, -1.0), (2.25, -1.0)], 6.0, 5.0),
            ),
            (
                "b",
                Mem::Along(vec![(6.0, 2.0), (5.5, -1.0), (6.5, -1.0)], -1.0, 6.0),
            ),
        ],
    );
    let read = cut_by_order(&at).into_iter();
    let read: Vec<_> = read.filter(|(order, _)| *order == [1, 2]).collect();
    let end = ("p:x=0.00", vec![w(&["b:slant"]); 2]);
    assert_right("two slits that meet", &read, &[end]);
    let named = read[0].1.as_ref().unwrap();
    assert!(!named.contains_key("p:z=2.00"), "one top: {named:?}");
}

/// **A slit that divides nothing is cited by nobody.** The groove `a` stops
/// inside the top, so the top runs round the end of its line and is one piece
/// on both sides of it. Alone it leaves the top whole; beside the slot `b`
/// each piece cites the slot's walls.
#[test]
fn a_slit_that_divides_nothing_is_cited_by_nobody() {
    let p = || ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 2.0)));
    let a = || {
        let groove = vec![(2.0, 2.0), (1.0, -1.0), (3.0, -1.0)];
        ("a", Mem::Side(groove, 4.0, 2.0))
    };
    let slot = ("b", b((5.0, 6.0), (-1.0, 7.0), (1.0, 2.0)));
    let alone = labelled("an_idle_slit", vec![p(), a()]);
    for (order, read) in cut_by_order(&alone) {
        let read = read.unwrap();
        assert!(!read.contains_key("p:z=2.00"), "{order:?}: {read:?}");
    }
    let beside = labelled("an_idle_slit_beside_a_slot", vec![p(), a(), slot]);
    assert_right(
        "beside a slot",
        &cut_by_order(&beside),
        &[("p:z=2.00", vec![w(&["b:x=5.00"]), w(&["b:x=6.00"])])],
    );
}

/// **A wall two grooves meet in is cited on both sides of the second.** `a`
/// and `b` cut grooves from below whose tips meet at `(3, 3, 2)`. `b` leaves
/// two slivers of `a`'s end wall at `y = 3`, one each side of it, and each
/// meets `b`'s slant and the bottom. The corner at the tips is held as
/// several vertices, and one tool's corner there was fused into the other's
/// before that one was split, so a slant's edge ends at a copy that the
/// fused corner itself never had.
#[test]
fn slivers_of_a_wall_between_two_grooves_cite_the_slant_they_meet() {
    let keel = |x0, x1, y1| Mem::Side(vec![(3.0, 2.0), (x0, -1.0), (x1, -1.0)], y1, 4.0);
    let (doc, ids, labels) = labelled(
        "slivers_between_two_grooves",
        vec![
            ("p", b((0.0, 8.0), (0.0, 6.0), (0.0, 2.0))),
            ("a", keel(1.0, 5.0, 3.0)),
            ("b", keel(1.5, 4.5, 7.0)),
        ],
    );
    for order in [[1, 2], [2, 1]] {
        let tool = order.iter().map(|&i| ids[i].into()).collect();
        let (doc, node) = insert(
            doc.clone(),
            Node::Subtract {
                from: ids[0].into(),
                tool: editor_core::Bodies::spelled(tool),
            },
        );
        let sliver = w(&["b:slant", "p:z=0.00"]);
        assert_eq!(
            read_splits(&doc, node, &labels).unwrap()["a:y=3.00"],
            [sliver.clone(), sliver],
            "tools in the order {order:?}"
        );
    }
}

/// `members`, the first the root, each labelled.
fn labelled(label: &'static str, members: Vec<(&'static str, Mem)>) -> Members {
    let (doc, ids) = placed(ProfileDoc::empty_derived(label, Tol::witness()), &members);
    let labels = ids
        .iter()
        .zip(&members)
        .map(|(&id, (l, _))| (id, *l))
        .collect();
    (doc, ids, labels)
}

/// Two tops `a`, over `x` in `[0, 1]`, and `c`, over `[from, 2]` and `up`
/// higher; a U `d` round them that makes the three one face; `m`, over
/// the place where `a` and `c` meet; and `t`, which cuts `d`'s far arm.
/// The top is left in two pieces, and what `m` covers lies between them.
fn covered_contact(label: &'static str, (from, up): (f64, f64), m: Mem) -> Members {
    labelled(
        label,
        vec![
            ("a", b((0.0, 1.0), (0.0, 1.0), (0.0, 1.0))),
            ("c", b((from, 2.0), (0.0, 1.0), (0.0, 1.0 + up))),
            (
                "d",
                Mem::Prism(
                    vec![vec![
                        (-1.0, 0.0),
                        (0.0, 0.0),
                        (0.0, 3.0),
                        (2.0, 3.0),
                        (2.0, 0.0),
                        (3.0, 0.0),
                        (3.0, 4.0),
                        (-1.0, 4.0),
                    ]],
                    0.0,
                    1.0,
                ),
            ),
            ("m", m),
            ("t", b((0.9, 1.1), (2.5, 4.5), (0.5, 1.0))),
        ],
    )
}

/// The split parents of [`covered_contact`], `m`'s two walls labelled.
fn covered_contact_and(m0: &str, m1: &str) -> Vec<(&'static str, Vec<Vec<String>>)> {
    vec![
        ("a:z=1.00+d:z=1.00", vec![w(&[m0, "t:x=0.90"])]),
        ("c:z=1.00+d:z=1.00", vec![w(&[m1, "t:x=1.10"])]),
        ("t:z=0.50", vec![w(&["d:y=3.00"]), w(&["d:y=4.00"])]),
    ]
}

/// **Two lost regions that meet under a third member are one divider.**
/// `m` covers the contact of `a` and `c`, so an order that folds it
/// before either loses `a`'s half of the rectangle in one step and `c`'s
/// in another, and no step holds the line the two halves meet along.
#[test]
fn lost_regions_that_meet_under_a_third_member_are_one_divider() {
    right_in_every_order(
        "covered contact",
        &covered_contact(
            "covered_contact",
            (1.0, 0.0),
            b((0.5, 1.5), (-0.5, 1.5), (-0.5, 2.0)),
        ),
        &covered_contact_and("m:x=0.50", "m:x=1.50"),
    );
}

/// `m` for [`covered_contact`]: a prism through both tops whose two side
/// walls meet `z = 1` at `x = 0.5` and `x = 1.5`, at `degrees`.
fn leaning(degrees: f64) -> Mem {
    let h = 0.002;
    let s = h / degrees.to_radians().tan();
    Mem::Side(
        vec![
            (0.5 - s, 1.0 - h),
            (1.5 + s, 1.0 - h),
            (1.5 - s, 1.0 + h),
            (0.5 + s, 1.0 + h),
        ],
        1.5,
        2.0,
    )
}

/// **[`covered_contact`] with its tops `0.3 ε` apart and `m`'s walls
/// leaning**: every order that is named has the one right table.
///
/// *Not yet*: an order in which two rims at the two heights are joined
/// before `m` arrives, `c` with `a` or with `d`, refuses its names
/// (`work/partorder/near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders.md`).
fn leaning_over_a_covered_contact(label: &'static str, from: f64, degrees: f64) {
    let at = covered_contact(label, (from, 0.3 * Tol::witness().eps()), leaning(degrees));
    let (joined_first, named): (Vec<_>, Vec<_>) = splits_by_order(&at.0, &at.1, &at.2)
        .into_iter()
        .partition(|(order, _)| {
            let place = |i| order.iter().position(|&o| o == i);
            let [a, c, d, m] = [0, 1, 2, 3].map(place);
            c < m && (a < m || d < m)
        });
    assert_right(label, &named, &covered_contact_and("m:slant", "m:slant"));
    for (order, got) in joined_first {
        assert!(
            matches!(&got, Err(e) if matches!(**e, NodeErrorKind::Naming(_))),
            "{label} {order:?}: {got:?}"
        );
    }
}

/// **[`covered_contact`] with its tops `0.3 ε` apart, under upright
/// walls**, where `a` and `c` overlap.
#[test]
fn near_coplanar_tops_under_upright_walls_have_one_divider() {
    right_in_every_order(
        "near-coplanar tops",
        &covered_contact(
            "near_coplanar_upright",
            (0.9, 0.3 * Tol::witness().eps()),
            Mem::Side(
                vec![(0.5, 0.998), (1.5, 0.998), (1.5, 1.002), (0.5, 1.002)],
                1.5,
                2.0,
            ),
        ),
        &covered_contact_and("m:x=0.50", "m:x=1.50"),
    );
}

/// [`leaning_over_a_covered_contact`] at 3 degrees.
#[test]
fn near_coplanar_tops_under_walls_at_3_degrees_have_one_divider() {
    leaning_over_a_covered_contact("near_coplanar_3", 1.0, 3.0);
}

/// [`leaning_over_a_covered_contact`] at 1 degree.
#[test]
fn near_coplanar_tops_under_walls_at_1_degree_have_one_divider() {
    leaning_over_a_covered_contact("near_coplanar_1", 0.9, 1.0);
}

/// [`leaning_over_a_covered_contact`] at 0.3 degrees, where the walls
/// carry `0.3 ε` of height to `57 ε` along the tops.
#[test]
fn near_coplanar_tops_under_walls_at_a_third_of_a_degree_have_one_divider() {
    leaning_over_a_covered_contact("near_coplanar_03", 1.0, 0.3);
}

/// **Three members at a point.** `b1` and `b2` meet the top of `a` in
/// two triangles whose corners at the origin touch, on `a`'s edge at
/// `y = 0`; `t` crosses the top and `b1`. Where the two triangles touch
/// they are one divider with `t`, and where `a` stops `30 ε` short of
/// the origin they are apart and `b2` is on the right piece alone. The
/// same is said with the plan turned.
#[test]
fn a_corner_at_a_third_members_corner_is_part_of_its_divider() {
    let eps = Tol::witness().eps();
    for turn in [0.0_f64, 0.3] {
        for off in [0.0, 0.3, -0.3, 30.0, -30.0] {
            // Turned at -30 ε the naming refuses in band before it reads
            // a face, in every order.
            if turn != 0.0 && off == -30.0 {
                continue;
            }
            let y = off * eps;
            let r = |p: &[(f64, f64)], z0, dz| {
                let (s, c) = turn.sin_cos();
                let plan = p.iter().map(|&(x, y)| (c * x - s * y, s * x + c * y));
                Mem::Prism(vec![plan.collect()], z0, dz)
            };
            let at = labelled(
                "three_at_a_point",
                vec![
                    (
                        "a",
                        r(&[(-3.0, -2.0), (3.0, -2.0), (3.0, y), (-3.0, y)], 0.0, 1.0),
                    ),
                    ("b1", r(&[(-1.0, -1.0), (1.3, 1.3), (-1.0, 1.3)], 0.5, 1.1)),
                    ("b2", r(&[(1.1, -1.1), (1.1, 1.6), (-1.6, 1.6)], 0.4, 1.4)),
                    (
                        "t",
                        r(
                            &[(-1.2, -3.0), (-0.8, -3.0), (-0.8, 2.0), (-1.2, 2.0)],
                            0.3,
                            1.8,
                        ),
                    ),
                ],
            );
            let axis = |label: &'static str| match (turn == 0.0, label) {
                (true, l) => l,
                (false, l) if l.starts_with("t:") => "t:slant",
                (false, _) => "b2:slant",
            };
            let mut right = w(&[axis("t:x=-0.80"), "b1:slant"]);
            if off > -1.0 {
                right.extend(w(&["b2:slant", axis("b2:x=1.10")]));
            }
            right_in_every_order(
                &format!("turned {turn}, off {off} ε"),
                &at,
                &[("a:z=1.00", vec![w(&[axis("t:x=-1.20")]), right])],
            );
        }
    }
}

/// **A cut's dividers on a joined edge**: the subtract's reading of
/// [`an_obstacle_on_a_joined_seam_is_cited_by_the_half_it_touches`]. The
/// body's plan is an L, and `m` cuts its short arm off at `y = 1`, flush
/// with the L's own wall there, so the top's edge at `y = 1` is joined at
/// `x = 1` and `m`'s cut borders only the half at `x ≤ 1`. The slot `t`
/// divides the top. Each order of the tools has one table.
#[test]
fn a_cut_on_a_joined_edge_is_cited_by_the_half_it_touches() {
    let body = || {
        (
            "l",
            Mem::Prism(
                vec![vec![
                    (0.0, 0.0),
                    (2.0, 0.0),
                    (2.0, 1.0),
                    (1.0, 1.0),
                    (1.0, 1.5),
                    (0.0, 1.5),
                ]],
                0.0,
                1.0,
            ),
        )
    };
    let m = || ("m", b((-0.5, 1.3), (1.0, 1.6), (-0.5, 2.0)));
    let t = |x| ("t", b(x, (-1.0, 3.0), (0.5, 2.5)));
    let wall = "l:y=1.00+m:y=1.00";
    for (label, tools, top) in [
        (
            "far half",
            vec![m(), t((0.4, 0.6)), diamond(1.6)],
            vec![w(&["t:x=0.40", wall]), w(&["t:x=0.60", wall])],
        ),
        (
            "near half",
            vec![m(), t((0.2, 0.4)), diamond(0.75)],
            vec![w(&["t:x=0.20", wall]), with_diamond(&["t:x=0.40", wall])],
        ),
        (
            "beside",
            vec![m(), t((1.5, 1.7))],
            vec![w(&["t:x=1.50"]), w(&["t:x=1.70"])],
        ),
    ] {
        let mut members = vec![body()];
        members.extend(tools);
        let (doc, ids, labels) = labelled("cut_on_a_joined_edge", members);
        let read: Vec<_> = permutations(&(1..ids.len()).collect::<Vec<_>>())
            .into_iter()
            .map(|order| {
                let tool = order.iter().map(|&i| ids[i].into()).collect();
                let (d, n) = insert(
                    doc.clone(),
                    Node::Subtract {
                        from: ids[0].into(),
                        tool: editor_core::Bodies::spelled(tool),
                    },
                );
                (order, read_splits(&d, n, &labels))
            })
            .collect();
        assert_right(label, &read, &[("l:z=1.00", top)]);
    }
}

/// **An intersect's dividers on a joined edge.** `u`, a U, is cut across
/// its two arms by `p` and `q`, each a step in plan: `p`'s wall at
/// `y = 1.5` runs to `x = 0.5` and `q`'s on from there, so the left
/// arm's edge there is joined out of both. All three tops are at
/// `z = 1` and all three ends at `y = 3`. What the top lost lies round
/// both arms but for their flush ends, so each piece cites the walls on
/// its other three sides; the bottom is `u`'s alone and lost only what
/// joined the arms.
#[test]
fn an_intersects_joined_edge_divides_alike_in_every_order() {
    let step = |low: f64, high: f64| {
        Mem::Prism(
            vec![vec![
                (-1.0, low),
                (0.5, low),
                (0.5, high),
                (4.0, high),
                (4.0, 3.0),
                (-1.0, 3.0),
            ]],
            -1.0,
            2.0,
        )
    };
    let (doc, ids, labels) = labelled(
        "intersect_joined_edge",
        vec![
            (
                "u",
                Mem::Prism(
                    vec![vec![
                        (0.0, 0.0),
                        (3.0, 0.0),
                        (3.0, 3.0),
                        (2.0, 3.0),
                        (2.0, 1.0),
                        (1.0, 1.0),
                        (1.0, 3.0),
                        (0.0, 3.0),
                    ]],
                    0.0,
                    1.0,
                ),
            ),
            ("p", step(1.5, 1.25)),
            ("q", step(1.25, 1.5)),
        ],
    );
    let read: Vec<_> = permutations(&[0, 1, 2])
        .into_iter()
        .map(|order| {
            let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
            let (d, n) = intersect_over(doc.clone(), &ordered);
            (order, read_splits(&d, n, &labels))
        })
        .collect();
    assert_right(
        "an intersect",
        &read,
        &[
            (
                "u:z=1.00+p:z=1.00+q:z=1.00",
                vec![
                    w(&["u:x=0.00", "u:x=1.00", "p:y=1.50+q:y=1.50"]),
                    w(&["u:x=2.00", "u:x=3.00", "q:y=1.50"]),
                ],
            ),
            (
                "u:z=0.00",
                vec![w(&["p:y=1.50+q:y=1.50"]), w(&["q:y=1.50"])],
            ),
        ],
    );
}

/// Every member order of the union of `ids` publishes, with one table
/// and with one `read` of its result, which it returns.
fn one_table_in_every_order<R: PartialEq + std::fmt::Debug>(
    label: &str,
    doc: &ProfileDoc,
    ids: &[RecipeNodeId],
    read: impl Fn(&Evaluation<f64>, &ProfileDoc, RecipeNodeId) -> R,
) -> R {
    let orders = permutations(&(0..ids.len()).collect::<Vec<_>>());
    let mut tables = Vec::new();
    let mut first: Option<(&Vec<usize>, R)> = None;
    for order in &orders {
        let ordered: Vec<RecipeNodeId> = order.iter().map(|&i| ids[i]).collect();
        let (d, n) = crate::fixture::union_over(doc.clone(), &ordered);
        let ev = run(&d);
        assert!(
            failure(&ev, n).is_none(),
            "{label} {order:?}: the union names: {:?}",
            failure(&ev, n)
        );
        let got = read(&ev, &d, n);
        match &first {
            None => first = Some((order, got)),
            Some((at, want)) => {
                assert_eq!(&got, want, "{label} {order:?} against {at:?}: the read");
            }
        }
        tables.push(names_modulo(&ev, n));
    }
    one_table(label, &orders, &tables);
    first.expect("a union has a member order").1
}

/// The plate, a slab, and `big`, which is flush with the plate's top and
/// engulfs the slab: `big`, a side profile extruded along `y`, has low tops
/// flush with the plate's top at `z = 1` and a rise over `x` in `[1.3, 1.7]`
/// that covers the slab `[1.4, 1.6] × [-1, 3] × [0.5, 1.5]`. The plate's top
/// merges with `big`'s low tops, and the rise divides the merged face, each
/// piece citing the rise wall it borders: the splits that every member order
/// reads.
fn a_flush_member_over_a_slab() -> (Members, Splits) {
    let doc = ProfileDoc::empty_derived("flush_engulf", Tol::witness());
    let (doc, pl) = add(doc, None, &plate());
    let (doc, slab) = add(doc, Some(pl), &b((1.4, 1.6), (-1.0, 3.0), (0.5, 1.5)));
    let big = Mem::Side(
        vec![
            (-0.5, -0.5),
            (3.5, -0.5),
            (3.5, 1.0),
            (1.7, 1.0),
            (1.7, 2.0),
            (1.3, 2.0),
            (1.3, 1.0),
            (-0.5, 1.0),
        ],
        3.5,
        5.0,
    );
    let (doc, big) = add(doc, Some(pl), &big);
    let labels = BTreeMap::from([(pl, "plate"), (slab, "slab"), (big, "big")]);
    let want: Splits = BTreeMap::from([(
        "plate:z=1.00+big:z=1.00".to_owned(),
        vec![w(&["big:x=1.30"]), w(&["big:x=1.70"])],
    )]);
    ((doc, vec![pl, slab, big], labels), want)
}

/// **A member flush with the plate's top over a slab it engulfs**
/// ([`a_flush_member_over_a_slab`]) names in every member order.
#[test]
fn a_flush_member_engulfing_a_slab_names_alike_in_every_order() {
    let ((doc, ids, labels), want) = a_flush_member_over_a_slab();
    let got = one_table_in_every_order("flush engulf", &doc, &ids, |ev, d, n| {
        splits(ev, d, n, &labels)
    });
    assert_eq!(
        got, want,
        "the merged top's pieces, each by the rise wall it borders"
    );
}

/// **A seam that a later step joined still divides**: the plate and the
/// flush member first, then the slab ([`a_flush_member_over_a_slab`]). A
/// step's output stage joins seams end to end, and the naming reads each
/// piece of the merged top's border through those joins, from the seam that
/// is gone to the edge that holds it. Red when a seam that a join ended is
/// dropped from [`topo::BooleanNaming::seam_edges`].
#[test]
fn a_seam_that_a_later_step_joined_still_divides() {
    let ((doc, ids, labels), want) = a_flush_member_over_a_slab();
    let (doc, n) = union_of(doc, &ids, &[0, 2, 1]);
    let ev = run(&doc);
    assert!(failure(&ev, n).is_none(), "{:?}", failure(&ev, n));
    assert_eq!(splits(&ev, &doc, n, &labels), want);
}

/// **Three boxes, one covering the contact of the other two**, name in
/// every member order: `a = [0,1]³`, `c = [1,2] × [0,1]²` touching it
/// at `x = 1`, and `m = [0.5,1.5] × [-0.5,1.5]²` over that contact.
#[test]
fn a_box_over_the_contact_of_two_names_alike_in_every_order() {
    let doc = ProfileDoc::empty_derived("three_boxes", Tol::witness());
    let (doc, a) = add(doc, None, &b((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)));
    let (doc, c) = add(doc, Some(a), &b((1.0, 2.0), (0.0, 1.0), (0.0, 1.0)));
    let (doc, m) = add(doc, Some(a), &b((0.5, 1.5), (-0.5, 1.5), (-0.5, 2.0)));
    one_table_in_every_order("three boxes", &doc, &[a, m, c], |_, _, _| ());
}

/// **Two caps meeting face to face over a sunk boss, with a bar
/// across**, name in every member order: the plate and boss joined,
/// caps over `x` in `[1, 1.5]` and `[1.5, 2]` at different heights,
/// and the bar of
/// [`a_cap_and_a_bar_over_a_sunk_boss_name_alike_in_every_order`];
/// and so does the union of the joined pair and one cap, with the
/// other cap and the bar.
#[test]
fn two_caps_meeting_over_a_sunk_boss_and_a_bar_name_alike_in_every_order() {
    let (doc, plate, _, joined) = sunk_boss_joined();
    let (doc, c1) = block_on(doc, plate, (1.0, 1.5), (1.0, 2.0), 1.3, 0.5);
    let (doc, c2) = block_on(doc, plate, (1.5, 2.0), (1.0, 2.0), 1.2, 0.6);
    let (doc, bar) = block_on(doc, plate, (1.4, 1.6), (0.5, 2.5), 0.8, 1.2);
    one_table_in_every_order("caps, bar", &doc, &[joined, c1, c2, bar], |_, _, _| ());
    let (doc, with_c2) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![joined.into(), c2.into()]),
        },
    );
    one_table_in_every_order(
        "cap, bar over a cap",
        &doc,
        &[with_c2, c1, bar],
        |_, _, _| (),
    );
}

/// A closed chain through `corners`, each with the bulge of the edge
/// leaving it.
fn arced_loop(corners: &[(f64, f64, f64)]) -> LoopProgram<editor_core::Formula> {
    use editor_core::{ProgramArcData, ProgramStep, ProgramTarget};
    let mut steps = Vec::new();
    for (i, &(x, y, b)) in corners.iter().enumerate() {
        if i == 0 {
            steps.push(ProgramStep::Start(crate::fixture::len2([x, y])));
        }
        let target = match corners.get(i + 1) {
            Some(&(x, y, _)) => ProgramTarget::Point(crate::fixture::len2([x, y])),
            None => ProgramTarget::Start,
        };
        steps.push(if b == 0.0 {
            ProgramStep::LineTo(target)
        } else {
            let b = crate::fixture::scl(b);
            ProgramStep::ArcTo(ProgramArcData::Bulge { target, b })
        });
    }
    LoopProgram::Chain(steps)
}

/// The prism over `loops` in `doc`, `h` up from its own origin.
fn arced_prism(
    doc: ProfileDoc,
    loops: Vec<LoopEntry<editor_core::Formula>>,
    h: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    extrude(doc, p, h)
}

/// The unit square, its side from (0, 0) to (1, 0) an arc of `bulge`,
/// above its chord where negative.
fn arced_square(bulge: f64) -> LoopProgram<editor_core::Formula> {
    arced_loop(&[
        (0.0, 0.0, bulge),
        (1.0, 0.0, 0.0),
        (1.0, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ])
}

/// The plate `[-2, 3] × [-1, 2] × [0, 0.5]` with [`arced_square`] of
/// bulge −0.6 cut through it: the arc bows into the hole.
fn arc_holed_plate(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let rim = arced_loop(&[
        (-2.0, -1.0, 0.0),
        (3.0, -1.0, 0.0),
        (3.0, 2.0, 0.0),
        (-2.0, 2.0, 0.0),
    ]);
    arced_prism(doc, vec![rim.into(), arced_square(-0.6).into()], 0.5)
}

/// **A plate cut from two posts and a boss over its arced hole names each
/// piece of its top.** The boss stands on the plate over the hole
/// and past the hole's arc onto a lens of the plate's top; the posts run
/// into the plate either side of it, and a beam joins the three. Less the
/// plate, the result holds the plate's top where each post stood, bordered
/// by that post's four walls, and the lens under the boss, one face with the
/// boss's bottom over the hole. The rest of the plate's top is dropped. It
/// lies across the boss's curved side from the lens, and across the boss's
/// three straight sides, which stand on the hole's rim, from the bottom, so
/// the face is bordered by all four
/// ([`a_boss_flush_with_a_holes_rim_cites_its_sides_there`]). With the lens's ring wound by its corners, the
/// discard was the hole's rest and not the plate's: the pieces bordered
/// no discard, and the subtract refused to name them.
#[test]
fn a_plates_top_parted_by_posts_beside_an_arced_hole_is_named_by_their_walls() {
    let doc = ProfileDoc::empty_derived("posts_beside_an_arc", Tol::witness());
    let (doc, plate) = arc_holed_plate(doc);
    let (doc, boss) = arced_prism(doc, vec![arced_square(-0.2).into()], 0.5);
    let up = axes_at([0.0, 0.0, 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, boss) = crate::fixture::against(doc, plate, boss, &up);
    let (doc, left) = add(doc, Some(plate), &b((-1.5, -0.5), (0.1, 0.9), (0.25, 0.75)));
    let (doc, right) = add(doc, Some(plate), &b((1.5, 2.5), (0.1, 0.9), (0.25, 0.75)));
    let (doc, beam) = add(doc, Some(plate), &b((-1.2, 2.2), (0.3, 0.7), (0.8, 0.4)));
    let (doc, joined) = crate::fixture::union_over(doc, &[boss, left, right, beam]);
    let (doc, cut) = insert(doc, PairOp::Subtract.node(joined, plate));
    let ev = run(&doc);
    assert!(failure(&ev, cut).is_none(), "{:?}", failure(&ev, cut));
    let tops: Vec<_> = plane_splits(&ev, cut)
        .into_iter()
        .filter(|(plane, _)| plane == "z=0.50")
        .map(|(_, walls)| walls)
        .collect();
    assert_eq!(
        tops,
        [
            w(&["curved", "x=0.00", "x=1.00", "y=1.00"]),
            w(&["x=-0.50", "x=-1.50", "y=0.10", "y=0.90"]),
            w(&["x=1.50", "x=2.50", "y=0.10", "y=0.90"])
        ],
        "the plate's top, by the walls each piece meets the dropped rest along"
    );
}
