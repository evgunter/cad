//! **A document opens a shell at faces that share an edge**, and names every
//! part of the result: an L-shaped bar at one end and each of its sides, and at
//! both ends and each side. Beside the L's re-entrant corner the hollow's edge
//! runs on past the bar's, so a part of it is left.

#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::corpus::{self, body_of, eval, failures};
use crate::fixture::{self, len, minted};
use editor_core::names::{EntityKind, Entry, RoleSeg};
use editor_core::{CapEnd, LoopProgram, Node, ProfileProgram, StableName};
use geom_core::Tol;

const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (40.0, 0.0),
    (40.0, 15.0),
    (15.0, 15.0),
    (15.0, 40.0),
    (0.0, 40.0),
];
const HIGH: f64 = 25.0;
const T: f64 = 2.0;

/// The hollow's area in the L with side `opened` at its place and every other
/// moved in.
fn hollow(opened: usize) -> f64 {
    let into = |side: usize| if side == opened { 0.0 } else { T };
    let (low, right, foot, leg, top, left) = (into(0), into(1), into(2), into(3), into(4), into(5));
    (40.0 - right - left) * (15.0 - low - foot) + (15.0 - left - leg) * (25.0 - top + foot)
}

#[test]
fn an_l_shaped_bar_opened_at_its_ends_and_a_side_is_named_whole() {
    let mut r = corpus::Recorder::new();
    let outline = L.map(|(x, y)| (x * 1e-3, y * 1e-3));
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon(outline).expect("an L").into()],
        ids: Vec::new(),
        on: None,
    }));
    let bar = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(HIGH * 1e-3),
        slide: editor_core::straight(),
    });
    let blank = eval::<f64>(&r.doc);
    let caps =
        [CapEnd::Start, CapEnd::End].map(|end| minted(EntityKind::Face, bar, RoleSeg::Cap(end)));
    let table = blank.table_at(bar).expect("the bar");
    let mut sides: Vec<(usize, StableName)> = Vec::new();
    for (name, entry) in table.iter() {
        let Entry::Unique(at) = entry else { continue };
        let editor_core::names::EntityKey::Face(face) = at.key else {
            continue;
        };
        if caps.contains(name) {
            continue;
        }
        let of = body_of(&blank, bar);
        let bounds = of.edges().filter(|(_, edge)| {
            let hes = [edge.he_plus, edge.he_minus];
            hes.iter().any(|&he| of.face_of_half_edge(he) == Some(face))
        });
        // The middle of the side, by its corners.
        let mut corners = Vec::new();
        for (edge, _) in bounds {
            let (a, b) = of.edge_vertices(edge).expect("two ends");
            corners.extend([a, b].map(|v| topo::readback::vertex_point(&of, v).expect("a point")));
        }
        let n = corners.len() as f64;
        let mean =
            |of: fn(&geom_core::Point3<f64>) -> f64| corners.iter().map(of).sum::<f64>() * 1e3 / n;
        let at = (mean(|p| p.x), mean(|p| p.y));
        let side = (0..6)
            .find(|&k| {
                let (a, b) = (L[k], L[(k + 1) % 6]);
                ((a.0 + b.0) / 2.0 - at.0).hypot((a.1 + b.1) / 2.0 - at.1) < 1e-6
            })
            .expect("a side of the L");
        sides.push((side, name.clone()));
    }
    assert_eq!(sides.len(), 6);

    let tol = Tol::witness();
    for ends in 1..=2 {
        let mut doc = r.doc.clone();
        let mut shell = |open: Vec<StableName>| {
            let node = Node::shell(bar, len(T * 1e-3), crate::fixture::flat(open));
            let (with, id) = fixture::insert(doc.clone(), node);
            doc = with;
            id
        };
        let at_the_ends = shell(caps[..ends].to_vec());
        let opened: Vec<_> = sides
            .iter()
            .map(|(side, name)| {
                let mut open = caps[..ends].to_vec();
                open.push(name.clone());
                (*side, name, shell(open))
            })
            .collect();
        let ev = eval::<f64>(&doc);
        let bad = failures(&ev);
        assert!(bad.is_empty(), "{ends} ends:\n{}", bad.join("\n"));
        let names = |node| -> BTreeSet<StableName> {
            let table = ev.table_at(node).expect("a value");
            let each = table.iter().map(|(name, entry)| {
                assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
                let mut name = name.clone();
                if name.node == node {
                    // The same role, whichever of the shells it is in.
                    name.node = at_the_ends;
                }
                name
            });
            each.collect()
        };
        let faces = |all: BTreeSet<StableName>| -> BTreeSet<StableName> {
            let its = all.into_iter().filter(|n| n.kind == EntityKind::Face);
            its.collect()
        };
        let before = faces(names(at_the_ends));
        for (side, name, node) in opened {
            let after = faces(names(node));
            let inner = minted(
                EntityKind::Face,
                at_the_ends,
                RoleSeg::Inner(name.clone().into()),
            );
            // The opened side and the hollow's behind it go, and no other wall
            // changes its name.
            let gone: Vec<_> = before.difference(&after).collect();
            assert!(gone.contains(&name) && gone.contains(&&inner), "{side}");
            let is_wall =
                |n: &&&StableName| n.node == bar || matches!(n.path[..], [RoleSeg::Inner(_)]);
            assert_eq!(
                gone.iter().filter(is_wall).count(),
                2,
                "side {side}: {gone:?}"
            );
            let body = topo::test_support::finished(
                "the shell",
                topo::Body::clone(&body_of(&ev, node)),
                tol,
            );
            let got = topo::test_support::pinned_volume("the shell", &body, tol).volume * 1e9;
            let want = 975.0 * HIGH - hollow(side) * (HIGH - T * (2 - ends) as f64);
            assert!(
                (got - want).abs() < 1e-9 * want,
                "side {side}: {got}, want {want}"
            );
        }
    }
}
