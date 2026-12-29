use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{desc, insert, len, table};
use editor_core::{Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;
type Members = fn(ProfileDoc) -> (ProfileDoc, Vec<RecipeNodeId>);
/// `outline` over z from 0 to 1, placed against `root` at its own place.
fn prism_on(
    doc: ProfileDoc,
    root: RecipeNodeId,
    outline: &[(f64, f64)],
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![outline.to_vec()])));
    let (doc, prism) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    crate::fixture::slid(doc, root, prism, [0.0; 3])
}

/// A plate, a block that stands on it, and a post between the block's wall and
/// `far` in y, where the plate's edge is at 6.
fn post_between(doc: ProfileDoc, far: f64) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let (doc, wall) = block(doc, (0.0, 4.0), (0.0, 4.0), 3.0);
    let (doc, plate) = block_on(doc, wall, (0.0, 4.0), (0.0, 6.0), -1.0, 1.0);
    let post = [(1.0, 5.0), (2.0, 4.0), (3.0, 5.0), (2.0, far)];
    let (doc, post) = prism_on(doc, wall, &post);
    (doc, vec![wall, plate, post])
}

/// A slab, and two walls on it that close a ring where they touch along an
/// upright line, and meet flush at its far side.
fn ring_closed_at_a_corner(doc: ProfileDoc) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let (doc, slab) = block(doc, (0.0, 8.0), (0.0, 8.0), 1.0);
    let (doc, slab) = block_on(doc, slab, (0.0, 8.0), (0.0, 8.0), -1.0, 1.0);
    let low = [
        (4.0, 1.0),
        (1.0, 1.0),
        (1.0, 7.0),
        (4.0, 7.0),
        (4.0, 6.0),
        (2.0, 6.0),
        (2.0, 2.0),
    ];
    let high = [
        (4.0, 1.0),
        (7.0, 1.0),
        (7.0, 7.0),
        (4.0, 7.0),
        (4.0, 6.0),
        (6.0, 6.0),
        (6.0, 2.0),
    ];
    let (doc, low) = prism_on(doc, slab, &low);
    let (doc, high) = prism_on(doc, slab, &high);
    (doc, vec![slab, low, high])
}

#[test]
fn zz() {
    std::fs::write("/tmp/ZZ", "").unwrap();
    for cut in [true, false] {
        eprintln!("N ===== cut {cut}");
        if !cut {
            std::fs::write("/tmp/NOCUT", "").unwrap();
        }
        each();
    }
    panic!("shown");
}
fn each() {
    let scenes: [(&str, Members); 3] = [
        ("post6", |doc| post_between(doc, 6.0)),
        ("post5.5", |doc| post_between(doc, 5.5)),
        ("ring", ring_closed_at_a_corner),
    ];
    for (what, fixture) in scenes {
        let mut first: Option<Vec<String>> = None;
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let doc = ProfileDoc::empty_derived("zz", Tol::witness());
            let (doc, m) = fixture(doc);
            let (doc, u) = insert(
                doc,
                Node::Union {
                    members: editor_core::Bodies::spelled(
                        order.iter().map(|&i| m[i].into()).collect(),
                    ),
                },
            );
            eprintln!("N {what} {order:?}");
            let ev = run(&doc);
            match failure(&ev, u) {
                Some(e) => eprintln!("N   REFUSED {e:?}"),
                None => {
                    let own = u.to_string();
                    let mut n: Vec<String> = table(&ev, u)
                        .iter()
                        .map(|(n, e)| {
                            format!(
                                "{} = {}",
                                n.to_string().replace(&own, "U"),
                                match e {
                                    editor_core::names::Entry::Unique(_) => 1,
                                    editor_core::names::Entry::Tied(es) => es.len(),
                                }
                            )
                        })
                        .collect();
                    n.sort();
                    let mut diff = vec![];
                    if let Some(f) = &first {
                        for x in f {
                            if !n.contains(x) {
                                diff.push(format!("-{x}"));
                            }
                        }
                        for x in &n {
                            if !f.contains(x) {
                                diff.push(format!("+{x}"));
                            }
                        }
                    }
                    eprintln!("N   ok {} names, {} differ", n.len(), diff.len());
                    for d in diff {
                        eprintln!("N      {d}");
                    }
                    if first.is_none() {
                        first = Some(n);
                    }
                }
            }
        }
    }
}
