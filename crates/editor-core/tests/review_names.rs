//! Review probe, on the helpers of `a_square_shells_names`.
//! **What a shell whose walls end square calls its walls' ends**
//! (`RoleSeg::WallEnd`, `EndCorner`, `EndRunOn`, `EndSide`), on prisms drafted so that
//! the mouth narrows: which cells there are, and what of them an edit of the
//! draft across upright keeps.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::corpus::{body_of, eval, failures};
use crate::fixture::{self, ang, fname, len};
use editor_core::names::{EntityKey, Entry, NameTable};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::resolve::{Resolution, ResolveError, RunCtx, resolve, resolve_with_prior};
use editor_core::{
    CapEnd, DocEdit, EntityKind, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg,
    SlotId, StableName, apply,
};
use geom_core::Tol;

const DEG: f64 = core::f64::consts::PI / 180.0;
const T: f64 = 0.125;

/// A prism of `outline`, 2 high, with each side of `leans` drafted from the
/// base by its degrees in turn, and shelled at [`T`] with the top open.
struct Tub {
    doc: ProfileDoc,
    drafts: Vec<RecipeNodeId>,
    shell: RecipeNodeId,
}

fn tub(outline: &[(f64, f64)], leans: &[(&[u32], f64)]) -> Tub {
    let doc = ProfileDoc::empty_derived("a_square_shells_names", Tol::witness());
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline.to_vec()])));
    let (mut doc, prism) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let mut target = prism;
    let mut drafts = Vec::new();
    for &(sides, lean) in leans {
        let read = Operand::output(target, 0);
        let base = fixture::plane_on(&doc, read.clone(), [0.0; 3], [0.0, 0.0, 1.0]);
        let walls = sides
            .iter()
            .map(|&i| fname(prism, fixture::wall(&doc, prism, i)));
        let pull = RoleRead::through(base.read.clone(), PoseRole::Normal);
        let node = Node::draft(read, walls.collect(), base, pull, ang(lean * DEG));
        (doc, target) = fixture::insert(doc, node);
        drafts.push(target);
    }
    let open = topo::Opening::of([top(prism)], topo::OpeningMode::Square);
    let (doc, shell) = fixture::insert(doc, Node::shell(target, len(T), Some(open)));
    Tub { doc, drafts, shell }
}

fn top(prism: RecipeNodeId) -> StableName {
    fname(prism, RoleSeg::Cap(CapEnd::End))
}

/// The evaluation, with the shell built and at rest.
#[track_caller]
fn built(doc: &ProfileDoc, shell: RecipeNodeId) -> Evaluation<f64> {
    let ev = eval::<f64>(doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let body = body_of(&ev, shell);
    assert_eq!(topo::validate_geometric(&body, Tol::witness()), Ok(()));
    ev
}

fn key_of(table: &NameTable, name: &StableName) -> EntityKey {
    match table.lookup(name) {
        Some(Entry::Unique(at)) => at.key,
        other => panic!("{name:?} is one entity's, and not {other:?}"),
    }
}

/// How many faces of the shell are a `Rim` and a `WallEnd`, edges an
/// `EndCorner` and an `EndRunOn`, and vertices an `EndCorner`. Each name is
/// one entity's. A wall's end has the edge it is named for, or a piece of
/// it, on its boundary,
/// the edge up the side of an end runs from the hollow's corner to the vertex
/// that has its name, and an edge that runs on past a corner has the wall's
/// end that it is named for beside it.
fn ends(tub: &Tub, ev: &Evaluation<f64>) -> [usize; 6] {
    let table = ev.table_at(tub.shell).expect("evaluated");
    let body = body_of(ev, tub.shell);
    let edge = |key| match key {
        EntityKey::Edge(edge) => edge,
        other => panic!("an edge, and not {other:?}"),
    };
    let beside = |of| {
        let edge = body.get_edge(of).expect("live");
        [edge.he_plus, edge.he_minus].map(|he| body.face_of_half_edge(he).expect("bounds a face"))
    };
    let ends_of = |of| {
        let (from, to) = body.edge_vertices(of).expect("live");
        [from, to]
    };
    // An edge that a neighbour's flat end divides is there in its pieces.
    let pieces = |of: &StableName| {
        let of = of.clone();
        let rows = table.iter().filter(move |(name, _)| {
            let own = name.path.strip_prefix(&of.path[..]);
            name.kind == of.kind
                && name.node == of.node
                && matches!(own, Some([] | [RoleSeg::Fragment(_)]))
        });
        rows.map(|(name, _)| key_of(table, name))
    };
    let mut found = [0; 6];
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?}: {entry:?}");
        let [seg] = &name.path[..] else { continue };
        if name.node != tub.shell {
            continue;
        }
        let key = key_of(table, name);
        match (seg, key) {
            (RoleSeg::Rim(_), EntityKey::Face(_)) => found[0] += 1,
            (RoleSeg::WallEnd(of), EntityKey::Face(face)) => {
                found[1] += 1;
                let [of] = &of[..] else {
                    panic!("one edge names it, and not {of:?}")
                };
                assert!(
                    pieces(of).any(|on| beside(edge(on)).contains(&face)),
                    "{name:?}"
                );
            }
            (RoleSeg::EndCorner(_), EntityKey::Edge(_)) => found[2] += 1,
            (
                RoleSeg::EndRunOn { edge: of, .. } | RoleSeg::EndSide { edge: of, .. },
                EntityKey::Edge(on),
            ) => {
                let end = RoleSeg::WallEnd(vec![(**of).clone()]);
                let end = key_of(table, &fname(tub.shell, end));
                assert!(beside(on).map(EntityKey::Face).contains(&end), "{name:?}");
                let RoleSeg::EndSide { at, .. } = seg else {
                    found[3] += 1;
                    continue;
                };
                found[4] += 1;
                let [low, high] = [RoleSeg::Inner(at.clone()), RoleSeg::EndCorner(at.clone())]
                    .map(|seg| key_of(table, &fixture::minted(EntityKind::Vertex, tub.shell, seg)));
                let stands = ends_of(on).map(EntityKey::Vertex);
                assert!(stands == [low, high] || stands == [high, low], "{name:?}");
            }
            (RoleSeg::EndCorner(_), EntityKey::Vertex(_)) => found[5] += 1,
            (RoleSeg::Inner(_) | RoleSeg::OutputBody, _) => {}
            other => panic!("{name:?} at {other:?}"),
        }
    }
    found
}

/// Where the draft of `tub` numbered `nth` is `degrees`.
fn leaning(tub: &Tub, nth: usize, degrees: f64) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node: tub.drafts[nth],
        slot: SlotId::DraftAngle,
        value: ang(degrees * DEG).into(),
        fresh: Vec::new(),
    };
    apply(&tub.doc, &edit, Tol::witness())
        .expect("the angle edits")
        .doc
}

const BOX: [(f64, f64); 4] = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
const ELL: [(f64, f64); 6] = [
    (0.0, 0.0),
    (4.0, 0.0),
    (4.0, 1.5),
    (1.5, 1.5),
    (1.5, 4.0),
    (0.0, 4.0),
];

/// **Each end has a name of its own**: on a cup drafted evenly, on one whose
/// ends stand at different heights, and on an L, whose ends run on past the
/// inward corner until they meet.
#[test]
fn every_end_of_a_square_shells_walls_is_named() {
    for (what, outline, leans, want) in [
        (
            "an even cup",
            &BOX[..],
            &[(&[0, 1, 2, 3][..], 8.0)][..],
            [0, 4, 4, 0, 0, 0],
        ),
        (
            "one side leans",
            &BOX[..],
            &[(&[0][..], 8.0)][..],
            [1, 1, 0, 0, 2, 2],
        ),
        (
            "two sides that meet lean by 5 and 12 degrees",
            &BOX[..],
            &[(&[0][..], 5.0), (&[1][..], 12.0)][..],
            [1, 2, 1, 0, 3, 3],
        ),
        (
            "an L of which one inner side leans",
            &ELL[..],
            &[(&[2][..], 8.0)][..],
            [1, 1, 0, 1, 2, 2],
        ),
        (
            "an L of which the inner sides lean by 5 and 12 degrees",
            &ELL[..],
            &[(&[2][..], 5.0), (&[3][..], 12.0)][..],
            [1, 2, 1, 0, 3, 3],
        ),
        (
            "an L",
            &ELL[..],
            &[(&[0, 1, 2, 3, 4, 5][..], 8.0)][..],
            [0, 6, 6, 0, 0, 0],
        ),
    ] {
        let tub = tub(outline, leans);
        let ev = built(&tub.doc, tub.shell);
        assert_eq!(ends(&tub, &ev), want, "{what}");
    }
}

/// **A draft edited across upright keeps every name of a cell that both
/// bodies have**: the outside, the hollow and the mouth's edges, all of them.
/// The walls' ends come from the opened face, so each of their names is gone
/// past upright, and its reader is told so by the name, with where it was and
/// with nothing offered in its place; and so for the rim on the way back.
#[test]
fn a_draft_edited_across_upright_keeps_what_both_bodies_have() {
    let tub = tub(&BOX, &[(&[0, 1, 2, 3], 8.0)]);
    let widening = leaning(&tub, 0, -8.0);
    let (narrow, wide) = (built(&tub.doc, tub.shell), built(&widening, tub.shell));
    assert_eq!(ends(&tub, &narrow), [0, 4, 4, 0, 0, 0]);
    assert_eq!(ends(&tub, &wide), [1, 0, 0, 0, 0, 0]);

    // By role: how many names each body has that the other does not.
    let only = |has: &Evaluation<f64>, not: &Evaluation<f64>| {
        let (has, not) = [has, not].map(|ev| ev.table_at(tub.shell).unwrap()).into();
        let mut only = BTreeMap::<&'static str, Vec<StableName>>::new();
        for (name, _) in has.iter().filter(|(name, _)| not.lookup(name).is_none()) {
            let role = match &name.path[..] {
                [RoleSeg::WallEnd(_)] => "end",
                [RoleSeg::EndCorner(_)] => "corner",
                [RoleSeg::Rim(_)] => "rim",
                other => panic!("{other:?} is on one body alone"),
            };
            only.entry(role).or_default().push(name.clone());
        }
        only
    };
    let (gone, come) = (only(&narrow, &wide), only(&wide, &narrow));
    let count =
        |of: &BTreeMap<_, Vec<_>>| of.iter().map(|(&r, n)| (r, n.len())).collect::<Vec<_>>();
    assert_eq!(count(&gone), [("corner", 4), ("end", 4)]);
    assert_eq!(count(&come), [("rim", 1)]);

    let lost =
        |old: (&ProfileDoc, &Evaluation<f64>), new: (&ProfileDoc, &Evaluation<f64>), name| {
            let at = fixture::out(old.0, tub.shell);
            let [old, new] = [old, new].map(|(doc, eval)| RunCtx { doc, eval });
            assert!(matches!(
                resolve(old, at, name),
                Ok(Resolution::Resolved(_))
            ));
            let Ok(Resolution::Failed(failed)) = resolve_with_prior(new, old, at, name) else {
                panic!("{name:?} still finds something")
            };
            let ResolveError::Vanished {
                name: said,
                last_good,
                ..
            } = failed.error
            else {
                panic!("{:?}", failed.error)
            };
            assert_eq!(&said, name);
            assert!(last_good.is_some(), "where {name:?} was");
            assert!(failed.offers.is_empty(), "{name:?}: {:?}", failed.offers);
        };
    let (narrow, wide) = ((&tub.doc, &narrow), (&widening, &wide));
    for name in gone.values().flatten() {
        lost(narrow, wide, name);
    }
    for name in come.values().flatten() {
        lost(wide, narrow, name);
    }
}

/// Where each named cell stands: a vertex, an edge's middle of its ends, the
/// mean of a face's corners.
fn places(tub: &Tub, ev: &Evaluation<f64>) -> BTreeMap<StableName, [f64; 3]> {
    let table = ev.table_at(tub.shell).expect("evaluated");
    let body = body_of(ev, tub.shell);
    let at = |v| {
        let p = body.vertex_points().find(|(k, _)| *k == v).expect("live").1;
        [p.x, p.y, p.z]
    };
    let mean = |of: Vec<[f64; 3]>| {
        let n = of.len() as f64;
        let mut m = [0.0; 3];
        for p in &of {
            for i in 0..3 {
                m[i] += p[i] / n;
            }
        }
        m
    };
    let mut out = BTreeMap::new();
    for (name, entry) in table.iter() {
        let Entry::Unique(at_) = entry else {
            println!("TIED {name:?}");
            continue;
        };
        let place = match at_.key {
            EntityKey::Vertex(v) => at(v),
            EntityKey::Edge(e) => {
                let (a, b) = body.edge_vertices(e).expect("live");
                mean(vec![at(a), at(b)])
            }
            EntityKey::Face(f) => {
                let mut all = Vec::new();
                for (e, d) in body.edges() {
                    let sides =
                        [d.he_plus, d.he_minus].map(|he| body.face_of_half_edge(he).expect("f"));
                    if sides.contains(&f) {
                        let (a, b) = body.edge_vertices(e).expect("live");
                        all.extend([at(a), at(b)]);
                    }
                }
                mean(all)
            }
            _ => continue,
        };
        out.insert(name.clone(), place);
    }
    out
}

fn compare(
    what: &str,
    a: &BTreeMap<StableName, [f64; 3]>,
    b: &BTreeMap<StableName, [f64; 3]>,
    far: f64,
) {
    let role = |n: &StableName| {
        let s = format!("{:?}/{:?}", n.kind, n.path.first());
        s.chars()
            .take_while(|c| !"({ ".contains(*c) || s.len() < 3)
            .collect::<String>()
            + &s.split("Some(")
                .nth(1)
                .unwrap_or("")
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect::<String>()
    };
    let count = |x: &BTreeMap<StableName, [f64; 3]>, y: &BTreeMap<StableName, [f64; 3]>| {
        let mut c = BTreeMap::<String, usize>::new();
        for n in x.keys().filter(|n| !y.contains_key(*n)) {
            *c.entry(role(n)).or_default() += 1;
        }
        c
    };
    println!(
        "NAMES {what}: both {}, only first {:?}, only second {:?}",
        a.keys().filter(|n| b.contains_key(*n)).count(),
        count(a, b),
        count(b, a)
    );
    for (n, p) in a {
        if let Some(q) = b.get(n) {
            let d = (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt();
            if d > far {
                println!("  MOVED {d:.3} {} {p:.3?} -> {q:.3?}", role(n));
            }
        }
    }
}

fn mode_of(tub: &Tub, mode: topo::OpeningMode) -> ProfileDoc {
    let Some(Node::Shell { open, .. }) = tub.doc.node(tub.shell) else {
        panic!("a shell")
    };
    let faces = open.opening().expect("open").faces;
    let open = editor_core::ShellOpen::Faces(topo::Opening {
        faces: Operand::Var(faces),
        mode,
    });
    let edit = DocEdit::SetShellOpen {
        node: tub.shell,
        open,
        fresh: Vec::new(),
    };
    apply(&tub.doc, &edit, Tol::witness()).expect("applies").doc
}

#[test]
fn review_names() {
    // Which of two ends is the lower changes places.
    for (what, outline) in [("box", &BOX[..]), ("ell", &ELL[..])] {
        let sides: [u32; 2] = if what == "box" { [0, 1] } else { [2, 3] };
        let t = tub(outline, &[(&[sides[0]][..], 5.0), (&[sides[1]][..], 12.0)]);
        let one = built(&t.doc, t.shell);
        let two = built(&leaning(&t, 0, 14.0), t.shell);
        let level = built(&leaning(&t, 0, 12.0), t.shell);
        let back = built(&leaning(&t, 0, -5.0), t.shell);
        let p = places(&t, &one);
        compare(
            &format!("{what}: 5,12 to 14,12"),
            &p,
            &places(&t, &two),
            0.3,
        );
        compare(
            &format!("{what}: 5,12 to 12,12"),
            &p,
            &places(&t, &level),
            0.3,
        );
        compare(
            &format!("{what}: 5,12 to -5,12"),
            &p,
            &places(&t, &back),
            0.4,
        );
        let flat = built(&mode_of(&t, topo::OpeningMode::Flat), t.shell);
        compare(
            &format!("{what}: square to flat"),
            &p,
            &places(&t, &flat),
            0.05,
        );
        // The same body with the drafts made in the other order.
        let u = tub(outline, &[(&[sides[1]][..], 12.0), (&[sides[0]][..], 5.0)]);
        let other = built(&u.doc, u.shell);
        compare(
            &format!("{what}: drafts in the other order"),
            &p,
            &places(&u, &other),
            1e-9,
        );
    }
    // What the document says of a refusal on a face of the cut.
    let t = tub(&BOX, &[(&[0, 1, 2, 3][..], 8.0)]);
    let _ = t;
}
