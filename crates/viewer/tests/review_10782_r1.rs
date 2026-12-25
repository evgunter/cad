//! Probe of PR 10782, reviewer R1: the placement editor on a document that
//! holds a flag mate and a pivot mate.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use crate::fixture::{self, len};
use editor_core::pose::PoseDef;
use editor_core::{Coord, Formula, Node, Operand, ProfileDoc, RecipeNodeId, StableName};
use pncad::geom_core::Tol;
use viewer::placement::PlacementEditor;

fn prism(doc: ProfileDoc, x: f64, y: f64, z: f64) -> (ProfileDoc, RecipeNodeId) {
    let outline = vec![(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)];
    let (doc, p) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(z),
            slide: editor_core::straight(),
        },
    )
}

fn cell(body: RecipeNodeId, name: &StableName) -> Operand {
    Operand::select(Operand::output(body, 0), vec![name.clone()])
}

#[test]
fn r1_the_editor_opens_on_a_flag_and_a_pivot_mate() {
    let tol = Tol::witness();
    let (doc, base) = prism(ProfileDoc::empty_derived("r1_viewer", tol), 4.0, 3.0, 1.0);
    let (doc, body) = prism(doc, 2.0, 1.5, 0.5);
    let put = |doc, b| {
        fixture::insert(
            doc,
            fixture::stood(editor_core::BodyRead::plain(Operand::output(b, 0))),
        )
    };
    let (doc, stood) = put(doc, base);
    let (doc, copy) = put(doc, body);
    let (doc, pin) = put(doc, body);
    let ev = fixture::run(&doc, &editor_core::EvalOptions::default());
    let face = |b, n: [f64; 3]| {
        editor_core::all_faces(&ev, b)
            .into_iter()
            .find(|f| {
                let f = editor_core::face_frame(&ev, b, f).unwrap();
                let a = f.axis * f.sense.signed(1.0);
                (a.x * n[0] + a.y * n[1] + a.z * n[2] - 1.0).abs() < 1e-9
            })
            .unwrap()
    };
    let edge = |b, z: f64| {
        editor_core::all_edges(&ev, b)
            .into_iter()
            .find(|e| {
                let e = editor_core::edge_frame(&ev, b, e).unwrap();
                e.axis.x.abs() > 0.9 && e.origin.y.abs() < 1e-9 && (e.origin.z - z).abs() < 1e-9
            })
            .unwrap()
    };
    let vertex = |b, z: f64| {
        editor_core::all_vertices(&ev, b)
            .into_iter()
            .find(|v| {
                let p = editor_core::vertex_position(&ev, b, v).unwrap();
                p.x.abs() < 1e-9 && p.y.abs() < 1e-9 && (p.z - z).abs() < 1e-9
            })
            .unwrap()
    };
    let flag = |b, at, n, z| {
        Operand::Pose(Box::new(PoseDef::Flag {
            face: cell(at, &face(b, n)),
            edge: cell(at, &edge(b, z)),
        }))
    };
    let pivot = |b, at, z| {
        Operand::Pose(Box::new(PoseDef::PivotAt {
            face: cell(at, &face(b, [0.0, 0.0, 1.0])),
            vertex: cell(at, &vertex(b, z)),
        }))
    };
    let flush = fixture::mate(
        flag(body, body, [0.0, 0.0, -1.0], 0.0),
        fixture::flip(flag(base, stood, [0.0, 0.0, 1.0], 1.0)),
    );
    let (doc, _) = fixture::mated(doc, copy, flush, &[(Coord::Slide(None), len(0.25))]);
    let seated = fixture::same(pivot(body, body, 0.5), pivot(base, stood, 1.0));
    let (doc, _) = fixture::mated(doc, pin, seated, &[]);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    for placement in [copy, pin] {
        let tool = PlacementEditor::edit(doc, placement).expect("a placement");
        let draft = tool
            .proposal(doc, ev, tol)
            .unwrap_or_else(|e| panic!("proposes: {e:?}"));
        for v in &draft.values {
            eprintln!("VIEW {:?} by {} from {:?}", v.coord, v.by, v.from);
        }
        assert!(draft.dropped.is_empty(), "{:?}", draft.dropped);
        let Some(Node::Place { constraints, .. }) = doc.node(placement).map(|n| n.authored(doc))
        else {
            panic!("a placement")
        };
        let held: Vec<_> = constraints
            .iter()
            .filter_map(|c| c.mate().cloned())
            .collect();
        eprintln!(
            "VIEW same mates {}",
            format!("{:?}", draft.mates).contains(&format!("{:?}", held[0]))
        );
        let _: Vec<Formula> = draft.values.iter().map(|v| v.by.clone()).collect();
        for row in tool.rows() {
            eprintln!("VIEW row {row:?}");
        }
    }
    let states = session.history().len();
    for placement in [copy, pin] {
        let op = {
            let (doc, ev) = session.landed_pair().expect("landed");
            PlacementEditor::edit(doc, placement)
                .unwrap()
                .proposal(doc, ev, tol)
                .unwrap()
                .op()
        };
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
    }
    eprintln!("VIEW history {states} -> {}", session.history().len());
}
