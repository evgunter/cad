//! **What a blend answers within one solid**, over random boxes cut out of
//! or fused onto its host. The digest of the answers is what the reach
//! rule said before it read other solids apart; a run of this file at both
//! commits compares them.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use crate::fixture::{self, insert, len};
use editor_core::{
    Bodies, BodyRead, Node, Operand, ProfileDoc, RecipeNodeId, names::EntityKey, names::Entry,
};
use geom_core::Tol;

type Pt = (f64, f64);

fn prism(
    doc: ProfileDoc,
    on: Option<RecipeNodeId>,
    ring: Vec<Pt>,
    z: Pt,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(vec![ring])));
    let (doc, b) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(z.1 - z.0),
            slide: editor_core::straight(),
        },
    );
    match on {
        None => {
            let read = fixture::body_read(&doc, b.into());
            insert(doc, fixture::stood(BodyRead::plain(read)))
        }
        Some(on) => fixture::slid(doc, on, b, [0.0, 0.0, z.0]),
    }
}

fn answers(n: u64, seed: u64) -> Vec<String> {
    let mut out = Vec::new();
    let mut s = seed;
    let mut unit = || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for k in 0..n {
        // A host with a concave edge at (1, 1) and convex ones about it.
        let ell = vec![(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)];
        let (doc, l) = prism(
            ProfileDoc::empty_derived("one", Tol::witness()),
            None,
            ell,
            (0., 1.),
        );
        // Convex edge (2, 1), or the concave one.
        let concave = k % 2 == 0;
        let (cx, cy) = if concave { (1.2, 1.0) } else { (1.8, 0.8) };
        let (x, y) = (cx + 0.4 * (unit() - 0.5), cy + 0.5 * (unit() - 0.5));
        let (hx, hy) = (0.02 + 0.2 * unit(), 0.02 + 0.2 * unit());
        let z = [(0.3, 0.6), (-0.5, 1.5), (0.5, 1.5)][(unit() * 3.) as usize];
        let ring = vec![
            (x - hx, y - hy),
            (x + hx, y - hy),
            (x + hx, y + hy),
            (x - hx, y + hy),
        ];
        let (doc, q) = prism(doc, Some(l), ring, z);
        let cut = unit() < if concave { 0.3 } else { 0.9 };
        let (doc, one) = insert(
            doc,
            if cut {
                Node::Subtract {
                    from: BodyRead::plain(l),
                    tool: Bodies::spelled(vec![q.into()]),
                }
            } else {
                Node::Union {
                    members: Bodies::spelled(vec![l.into(), q.into()]),
                }
            },
        );
        let ev = crate::blocks::run(&doc);
        let Some(value) = ev.value(one).and_then(|v| v.payload.output_body(0).ok()) else {
            out.push(format!("{k} host refused"));
            continue;
        };
        if value.body().solids().count() != 1 {
            out.push(format!("{k} several solids"));
            continue;
        }
        let body = fixture::in_space(value);
        let (ex, ey) = if concave { (1., 1.) } else { (2., 1.) };
        let on = |v| {
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            (p.x - ex).abs() < 1e-12 && (p.y - ey).abs() < 1e-12
        };
        let picked: Vec<_> = fixture::table(&ev, one)
            .iter()
            .filter_map(|(name, entry)| match entry {
                Entry::Unique(r) => match r.key {
                    EntityKey::Edge(e) => {
                        let (a, b) = body.edge_vertices(e).unwrap();
                        (on(a) && on(b)).then(|| name.clone())
                    }
                    _ => None,
                },
                Entry::Tied(_) => None,
            })
            .collect();
        if picked.is_empty() {
            out.push(format!("{k} no edge"));
            continue;
        }
        for round in [true, false] {
            let selection = Operand::select(one, picked.clone());
            let node = if round {
                Node::Fillet {
                    radius: len(0.4),
                    selection,
                }
            } else {
                Node::Chamfer {
                    distance: len(0.4),
                    selection,
                }
            };
            let (doc, f) = insert(doc.clone(), node);
            let ev = crate::blocks::run(&doc);
            out.push(match fixture::own_failure(&ev, f) {
                Some(e) => format!(
                    "{k} concave {concave} cut {cut} round {round}: {:?} // {}",
                    e.kind, e.kind
                ),
                None => {
                    let b = ev
                        .value(f)
                        .unwrap()
                        .payload
                        .output_body(0)
                        .unwrap()
                        .holding()
                        .finished(Tol::witness())
                        .unwrap();
                    let v = topo::test_support::pinned_volume("v", &b, Tol::witness()).volume;
                    format!("{k} concave {concave} cut {cut} round {round}: built {v:.12}")
                }
            });
        }
    }
    out
}

/// Prints each answer; compare the output of two commits.
#[test]
fn one_solid_answers() {
    let n = std::env::var("PROBE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let all = answers(n, 11);
    for a in &all {
        println!("ONE {a}");
    }
    assert!(all.iter().any(|a| a.contains("built")) || n < 4);
}
