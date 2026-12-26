//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_split_that_touches_a_rim_is_named::{Rim, bored, split_at_the_touch};
use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{insert, len};
use crate::union_member_orders_decide_alike as decide_alike;
use editor_core::names::{EntityKey, Entry};
use editor_core::test_support::{axes_at, in_world};
use editor_core::{Bodies, Node, Operand, ProfileDoc, RecipeNodeId, SplitHalf};
use geom_core::Tol;

type Span = ((f64, f64), (f64, f64), f64, f64);

fn world_block(doc: ProfileDoc, (x, y, z, dz): Span) -> (ProfileDoc, RecipeNodeId) {
    let (doc, b) = block(doc, x, y, dz);
    let at = axes_at([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    in_world(doc, b, &at, Tol::witness())
}

fn show(what: &str, doc: &ProfileDoc, node: RecipeNodeId, p: Option<[f64; 3]>) {
    let ev = run(doc);
    if let Some(e) = failure(&ev, node) {
        println!("== {what}: REFUSED {e:?}");
        return;
    }
    let Some(v) = ev.value(node) else {
        println!("== {what}: no value {:?}", ev.node_error(node).map(|e| format!("{:?}", e.kind)));
        return;
    };
    let Ok(body) = v.payload.output_body(0) else {
        println!("== {what}: empty");
        return;
    };
    let body = body.body();
    let var = ev.output_var(node, 0).unwrap();
    let table = ev.table(var).unwrap();
    println!("== {what}: builds, {} names", table.iter().count());
    let mut at: Vec<(geom_core::Point3<f64>, topo::VertexKey)> = vec![];
    for (k, d) in body.vertices() {
        at.push((*body.get_point(d.point).unwrap(), k));
    }
    let shared = |k: topo::VertexKey| {
        let q = at.iter().find(|x| x.1 == k).unwrap().0;
        at.iter().filter(|x| (x.0 - q).norm() < 1e-7).count() > 1
            || p.is_some_and(|p| (q.x - p[0]).abs() + (q.y - p[1]).abs() + (q.z - p[2]).abs() < 1e-7)
    };
    for (n, e) in table.iter() {
        let es = match e {
            Entry::Unique(e) => vec![*e],
            Entry::Tied(es) => es.clone(),
        };
        if es.iter().any(|e| matches!(e.key, EntityKey::Vertex(v) if shared(v))) {
            let ps: Vec<_> = es
                .iter()
                .map(|e| match e.key {
                    EntityKey::Vertex(v) => {
                        let q = at.iter().find(|x| x.1 == v).unwrap().0;
                        format!("{v:?}@({:.3},{:.3},{:.3})", q.x, q.y, q.z)
                    }
                    k => format!("{k:?}"),
                })
                .collect();
            println!("   {n}\n        -> {ps:?}");
        }
    }
}

fn union(members: &[Operand]) -> editor_core::AuthoredNode {
    Node::Union {
        members: Bodies::spelled(members.iter().map(|m| m.clone().into()).collect()),
    }
}
fn intersect(members: &[Operand]) -> editor_core::AuthoredNode {
    Node::Intersect {
        members: Bodies::spelled(members.iter().map(|m| m.clone().into()).collect()),
    }
}

#[test]
fn probe_half() {
    let (s, c) = 0.4_f64.sin_cos();
    let touch = [c, s, 0.0];
    let xs: Vec<(&str, Span)> = vec![
        ("sunk", ((-2.5, -1.5), (-0.5, 0.5), 0.2, 0.5)),
        ("peg", ((-1.9, -1.6), (-1.9, -1.6), -0.5, 0.5)),
        ("apart", ((6.0, 7.0), (6.0, 7.0), 0.0, 1.0)),
        ("plate", ((-2.0, 0.0), (-2.0, 2.0), 1.0, 0.5)),
        ("floor", ((-2.0, 2.0), (-2.0, 2.0), -0.5, 0.5)),
        ("corner at touch below", ((c, c + 0.3), (s, s + 0.3), -0.5, 0.5)),
        ("block round touch", ((c - 0.1, c + 0.1), (s - 0.1, s + 0.1), -0.1, 0.2)),
        ("block round touch big", ((-3.0, 3.0), (-3.0, 3.0), -1.0, 3.0)),
        ("one side of touch", ((c - 0.3, c + 0.3), (s, s + 0.4), -0.5, 0.5)),
        ("one side of touch, thro", ((c - 0.3, c + 0.3), (s, s + 0.4), -0.5, 1.0)),
    ];
    for (what, span) in xs {
        for rim in [Rim::Closed(std::f64::consts::PI), Rim::TwoArcs] {
            let base = || {
                let doc = ProfileDoc::empty_derived("carried", Tol::witness());
                let (doc, b) = bored(doc, rim);
                let (doc, sp) = split_at_the_touch(doc, b, 1.0, [0.3, 0.4]);
                let (doc, x) = world_block(doc, span);
                let h = Operand::output(sp, SplitHalf::Below.port());
                (doc, sp, h, Operand::Node(x))
            };
            let (doc, _, h, x) = base();
            let (d, u) = insert(doc.clone(), union(&[h.clone(), x.clone()]));
            show(&format!("{what} {rim:?} [half, x]"), &d, u, Some(touch));
            let (d, u) = insert(doc.clone(), union(&[x.clone(), h.clone()]));
            show(&format!("{what} {rim:?} [x, half]"), &d, u, Some(touch));
            let (d, u) = insert(doc.clone(), intersect(&[h.clone(), x.clone()]));
            show(&format!("{what} {rim:?} meet [half, x]"), &d, u, Some(touch));
            let (d, u) = insert(doc.clone(), Node::Subtract { from: h.clone().into(), tool: Bodies::spelled(vec![x.clone().into()]) });
            show(&format!("{what} {rim:?} half - x"), &d, u, Some(touch));
            let (d, y) = world_block(doc.clone(), ((-0.2, 0.2), (-1.8, -1.5), 0.5, 1.0));
            let (d, u) = insert(d, Node::Subtract { from: h.clone().into(), tool: Bodies::spelled(vec![x.clone().into(), Operand::Node(y).into()]) });
            show(&format!("{what} {rim:?} half - [x, y]"), &d, u, Some(touch));
        }
    }
}

#[test]
fn probe_prism_cube() {
    for perm in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        for (what, span) in [
            ("big", ((-5.0, 5.0), (-5.0, 5.0), -5.0, 15.0)),
            ("far", ((6.0, 7.0), (6.0, 7.0), 0.0, 1.0)),
        ] {
            let doc = ProfileDoc::empty_derived("carried", Tol::witness());
            let (doc, m) = decide_alike::prism_and_cube(doc);
            let (doc, x) = block_on(doc, m[0], span.0, span.1, span.2, span.3);
            let ms = [m[0], m[1], x].map(Operand::Node);
            let ms: Vec<_> = perm.iter().map(|&i| ms[i].clone()).collect();
            let node = if what == "big" { intersect(&ms) } else { union(&ms) };
            let (d, u) = insert(doc.clone(), node);
            show(&format!("prism cube {what} {perm:?}"), &d, u, Some([1.0; 3]));
            if perm == [0, 1, 2] {
                let (d, i) = insert(doc.clone(), intersect(&ms[..2]));
                show("prism ∩ cube", &d, i, Some([1.0; 3]));
                let (d, u) = insert(d, intersect(&[Operand::Node(i), ms[2].clone()]));
                show("(prism ∩ cube) ∩ x", &d, u, Some([1.0; 3]));
                let (d, i) = insert(doc.clone(), union(&ms[..2]));
                let (d, u) = insert(d, union(&[Operand::Node(i), ms[2].clone()]));
                show("(prism ∪ cube) ∪ x", &d, u, Some([1.0; 3]));
            }
        }
    }
    let _ = len(1.0);
}

#[test]
fn probe_moat() {
    let dia = vec![(2.0, 0.0), (4.0, 2.0), (2.0, 4.0), (0.0, 2.0)];
    let pin = vec![(1.5, 1.5), (2.5, 1.5), (2.5, 2.5), (1.5, 2.5)];
    let (ev, cut, _) = crate::split_pinch_keeps::moat_split_in(dia.clone(), pin, dia);
    println!("moat: {:?}", ev.node_error(cut).map(|e| format!("{:?}", e.kind)));
}

/// The bored block with its material past the touching plane cut off by a
/// block, or met by the block on the other side: a pinch whose two vertices tie.
fn tied(doc: ProfileDoc, rim: Rim, cut: bool) -> (ProfileDoc, RecipeNodeId) {
    let (doc, b) = bored(doc, rim);
    let ((sp, cp), (sf, cf)) = (0.3_f64.sin_cos(), 0.4_f64.sin_cos());
    let (u, v) = ([-sf, cf, 0.0], [-sp * cf, -sp * sf, cp]);
    let (doc, big) = block(doc, (-7.0, 7.0), (-7.0, 7.0), 9.0);
    let at = if cut { axes_at([cf, sf, 0.0], u, v) } else { axes_at([cf, sf, 0.0], v, u) };
    let (doc, big) = in_world(doc, big, &at, Tol::witness());
    if cut {
        insert(doc, Node::Subtract { from: b.into(), tool: Bodies::spelled(vec![Operand::Node(big).into()]) })
    } else {
        insert(doc, intersect(&[Operand::Node(b), Operand::Node(big)]))
    }
}

#[test]
fn probe_tied() {
    let (s, c) = 0.4_f64.sin_cos();
    let touch = Some([c, s, 0.0]);
    let sunk: Span = ((-2.5, -1.5), (-0.5, 0.5), 0.2, 0.6);
    let peg: Span = ((-1.8, -1.4), (-1.8, -1.4), -0.5, 1.0);
    let inner: Span = ((-1.5, 1.5), (-1.4, 1.4), -0.3, 0.7);
    let outer: Span = ((-1.7, 1.7), (-1.6, 1.6), -0.4, 1.0);
    for cut in [true, false] {
        for rim in [Rim::TwoArcs, Rim::Closed(std::f64::consts::PI)] {
            let doc = ProfileDoc::empty_derived("carried", Tol::witness());
            let (doc, t) = tied(doc, rim, cut);
            let w = format!("tied cut={cut} {rim:?}");
            show(&w, &doc, t, touch);
            for (what, pair) in [("clear", [sunk, peg]), ("held", [inner, outer])] {
                let (doc, x) = world_block(doc.clone(), pair[0]);
                let (doc, y) = world_block(doc, pair[1]);
                let m = [t, x, y].map(Operand::Node);
                for order in [vec![0, 1], vec![1, 0], vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2], vec![2, 0, 1], vec![1, 2, 0], vec![2, 1, 0]] {
                    let ms: Vec<_> = order.iter().map(|&i| m[i].clone()).collect();
                    let node = if what == "clear" { union(&ms) } else { intersect(&ms) };
                    let (d, n) = insert(doc.clone(), node);
                    show(&format!("{w} {what} {order:?}"), &d, n, touch);
                }
                if what == "clear" {
                    let (d, n) = insert(doc.clone(), Node::Subtract { from: m[0].clone().into(), tool: Bodies::spelled(vec![m[1].clone().into(), m[2].clone().into()]) });
                    show(&format!("{w} less two"), &d, n, touch);
                    let (d, n) = insert(doc.clone(), Node::Subtract { from: m[0].clone().into(), tool: Bodies::spelled(vec![m[1].clone().into()]) });
                    show(&format!("{w} less one"), &d, n, touch);
                }
            }
        }
    }
}

/// What every other operation does with a body pinched already.
#[test]
fn probe_downstream() {
    let (s, c) = 0.4_f64.sin_cos();
    let touch = Some([c, s, 0.0]);
    let rim = Rim::TwoArcs;
    for how in ["split", "tied", "united"] {
        let doc = ProfileDoc::empty_derived("carried", Tol::witness());
        let (doc, h, node, port) = if how == "tied" {
            let (doc, t) = tied(doc, rim, true);
            (doc, Operand::Node(t), t, 0)
        } else {
            let (doc, b) = bored(doc, rim);
            let (doc, sp) = split_at_the_touch(doc, b, 1.0, [0.3, 0.4]);
            let port = SplitHalf::Below.port();
            if how == "united" {
                let (doc, x) = world_block(doc, ((-1.8, -1.4), (-1.8, -1.4), -0.5, 1.0));
                let (doc, u) = insert(doc, union(&[Operand::output(sp, port), Operand::Node(x)]));
                (doc, Operand::Node(u), u, 0)
            } else {
                (doc, Operand::output(sp, port), sp, port)
            }
        };
        let (d, far) = world_block(doc.clone(), ((-9.0, -8.0), (0.0, 1.0), 0.0, 1.0));
        let (d, n) = insert(d, union(&[h.clone(), Operand::Node(far)]));
        show(&format!("{how}: united"), &d, n, touch);
        let (d, far) = world_block(d, ((-9.0, -8.0), (4.0, 5.0), 0.0, 1.0));
        let (d, n) = insert(d, union(&[Operand::Node(far), Operand::Node(n)]));
        show(&format!("{how}: united twice"), &d, n, touch);
        let at = axes_at([0.0, 0.0, 5.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
        let (d, placed) = in_world(doc.clone(), h.clone(), &at, Tol::witness());
        show(&format!("{how}: placed"), &d, placed, None);
        let (d, n) = insert(d, union(&[h.clone(), Operand::Node(placed)]));
        show(&format!("{how}: with its copy"), &d, n, touch);
        for (what, on, u, v) in [
            ("flat", [0.0, 0.0, 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ("through the touch and the axis", [c, s, 0.0], [c, s, 0.0], [0.0, 0.0, 1.0]),
            ("at the far side", [-1.5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ] {
            let placed = editor_core::Placed::of(&doc, Vec::new(), editor_core::test_support::moves_at(&axes_at(on, u, v)));
            let world = Operand::Var(editor_core::VarId::WORLD);
            let (d, datum) = insert(doc.clone(), Node::datum(world, placed.bundle()));
            let frame = d.output(datum, 0).unwrap();
            let tool = editor_core::pose::RoleRead::through(Operand::Var(frame), editor_core::pose::PoseRole::Xy);
            let (d, sp) = insert(d, Node::Split { target: h.clone().into(), tool });
            for half in [SplitHalf::Above, SplitHalf::Below] {
                let ev = run(&d);
                if let Some(e) = failure(&ev, sp) {
                    println!("== {how}: split {what} REFUSED {e:?}");
                    break;
                }
                let part = Operand::output(sp, half.port());
                let at = axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
                let (d, p) = in_world(d.clone(), part, &at, Tol::witness());
                show(&format!("{how}: split {what} {half:?}"), &d, p, touch);
            }
        }
        let ev = run(&doc);
        let var = ev.output_var(node, port).unwrap();
        let table = ev.table(var).unwrap();
        let framed = ev.value(node).unwrap().payload.output_body(u32::from(port)).unwrap();
        let body = framed.body();
        // The upright edge at the block's far corner.
        let far = |v| {
            let p = crate::fixture::point(body, v);
            (p.x + 2.0).abs() + (p.y - 2.0).abs() < 1e-6
        };
        let edge = table.iter().find_map(|(n, e)| match e {
            Entry::Unique(e) => match e.key {
                EntityKey::Edge(k) if crate::fixture::ends(body, k).into_iter().all(far) => Some(n.clone()),
                _ => None,
            },
            Entry::Tied(_) => None,
        });
        if let Some(edge) = edge {
            let (d, f) = insert(doc.clone(), Node::Fillet { radius: len(0.1), selection: Operand::select(h.clone(), vec![edge]) });
            show(&format!("{how}: filleted"), &d, f, touch);
        } else {
            println!("== {how}: no far edge");
        }
        let (d, f) = insert(doc.clone(), Node::Shell { thickness: len(0.05), open: Operand::select(h.clone(), vec![]) });
        show(&format!("{how}: shelled"), &d, f, touch);
    }
}
