//! **A finished face that a face of each operand holds is named for both,
//! where its whole outline runs along edges of both.** A lump of a frame open
//! on one side and a plug that stands clear in it, met with a plate whose top is on the
//! plane of theirs. The plug's top is a face of the result: the plug's top
//! holds it, and the plate's top does. The sides are straight and along no
//! axis, so the copies of one edge can be a rounding apart in direction.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{against, desc, insert, len, table};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, BodyRead, BooleanValue, CancelToken, EvalOptions, Evaluation, Node, Operand,
    ProfileDoc, RecipeNodeId, StableName, ValuePayload, names::EntityKey, names::Entry,
};
use geom_core::{RigidMotion, Tol, Vec3};

type Outline = Vec<(f64, f64)>;

/// The height of the three tops, off the frame's own bottom.
const TOP: f64 = 0.5;

fn prism(doc: ProfileDoc, outline: Outline, tall: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![outline])));
    let slide = editor_core::straight();
    let (profile, distance) = (profile.into(), len(tall));
    insert(
        doc,
        Node::Extrude {
            profile,
            distance,
            slide,
        },
    )
}

/// The faces of `node`'s body whose corners are all at the height `at` of its own
/// coordinates, each with its number of corners and its one name.
fn tops(run: &Evaluation<f64>, node: RecipeNodeId, at: f64) -> Vec<(usize, StableName)> {
    let value = run
        .value(node)
        .unwrap_or_else(|| panic!("the node builds: {:?}", run.stand(node)));
    let body = match &value.payload {
        ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body(),
        ValuePayload::Body(body) => body.body(),
        other => panic!("a body, not {other:?}"),
    };
    let named = table(run, node).iter().filter_map(|(name, entry)| {
        let Entry::Unique(held) = entry else {
            return None;
        };
        let EntityKey::Face(face) = held.key else {
            return None;
        };
        let heights: Vec<f64> = (body.vertex_points())
            .filter(|&(v, _)| body.faces_of_vertex(v).unwrap().contains(&face))
            .map(|(_, p)| p.z)
            .collect();
        let level = heights.iter().all(|z| (z - at).abs() < 1e-9);
        level.then(|| (heights.len(), name.clone()))
    });
    named.collect()
}

/// Whether `name` cites `other`.
fn cites(name: &StableName, other: &StableName) -> bool {
    format!("{name:?}").contains(&format!("{other:?}"))
}

/// The plug's top in the plate's and the lump's intersection cites the plug's
/// top and the plate's, whichever of the frame and the plug the lump lists
/// first and whichever of the plate and the lump is met with the other. Red
/// where the plug's top is unread for the plug, since the node then refuses
/// its names, and where either holder is dropped.
#[test]
fn a_flush_plugs_top_cites_the_plug_and_the_plate() {
    let outer = vec![
        (-2.0, 2.4492935982947064e-16),
        (-3.6739403974420594e-16, -2.0),
        (2.0, 0.0),
        (1.2246467991473532e-16, 2.0),
    ];
    let hole = vec![
        (-1.5, 1.8369701987210297e-16),
        (-2.755455298081545e-16, -1.5),
        (1.5, 0.0),
        (9.184850993605148e-17, 1.5),
    ];
    let gap = vec![(-3.0, -3.0), (-0.4, -3.0), (-0.4, 3.0), (-3.0, 3.0)];
    let plug = vec![
        (0.05009999999999987, -0.3036),
        (0.1094999999999999, 0.08250000000000002),
        (-0.18210000000000007, 0.17160000000000003),
        (-0.2803800000000001, -0.10541999999999996),
    ];
    let plate = vec![(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];
    let sunk = |by: f64| RigidMotion::translation(Vec3::new(0.0, 0.0, -by)).unwrap();
    let still = sunk(0.0);

    let doc = ProfileDoc::empty_derived("a_flush_plug", Tol::witness());
    let (doc, blank) = prism(doc, outer, TOP);
    let (doc, through) = prism(doc, hole, 3.0);
    let (doc, through) = against(doc, blank, through, &sunk(1.0));
    let (doc, frame) = insert(
        doc,
        Node::Subtract {
            from: blank.into(),
            tool: through.into(),
        },
    );
    let (doc, gap) = prism(doc, gap, 3.0);
    let (doc, gap) = against(doc, blank, gap, &sunk(1.0));
    let (doc, frame) = insert(
        doc,
        Node::Subtract {
            from: frame.into(),
            tool: gap.into(),
        },
    );
    let (doc, plug) = prism(doc, plug, TOP);
    let (doc, plug) = against(doc, blank, plug, &still);
    let (doc, plate) = prism(doc, plate, 1.0 + TOP);
    let (doc, plate) = against(doc, blank, plate, &sunk(1.0));
    let of = |a, b| {
        let read = |node| BodyRead::plain(Operand::output(node, 0));
        Bodies::spelled(vec![read(a), read(b)])
    };
    let mut doc = doc;
    let mut met = Vec::new();
    for (a, b) in [(frame, plug), (plug, frame)] {
        let (with, lump) = insert(doc, Node::Union { members: of(a, b) });
        doc = with;
        for (a, b) in [(plate, lump), (lump, plate)] {
            let (with, node) = insert(doc, Node::Intersect { members: of(a, b) });
            doc = with;
            met.push((lump, node));
        }
    }
    let run = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let [(_, plate_top)] = &tops(&run, plate, 1.0 + TOP)[..] else {
        panic!("the plate has one top");
    };
    let [(4, plug_top)] = &tops(&run, plug, TOP)[..] else {
        panic!("the plug has one top, of four corners");
    };
    for (at, (lump, node)) in met.into_iter().enumerate() {
        assert_eq!(
            tops(&run, lump, TOP).len(),
            2,
            "{at}: the frame's top and the plug's"
        );
        let named = tops(&run, node, TOP);
        let of_plug: Vec<_> = named.iter().filter(|(_, n)| cites(n, plug_top)).collect();
        let [(4, name)] = of_plug[..] else {
            panic!("{at}: one face of four corners is the plug's top: {named:#?}");
        };
        assert!(
            cites(name, plate_top),
            "{at}: not the plate's too: {name:?}"
        );
    }
}
