//! **A finished face that a face of each operand holds is named for both,
//! where its whole outline runs along edges of both.** A lump of a frame and a
//! plug that stands clear in its hole, met with a plate whose top is on the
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

/// The faces of `node`'s body whose corners are all at [`TOP`], each with its
/// number of corners and its one name.
fn tops(run: &Evaluation<f64>, node: RecipeNodeId) -> Vec<(usize, StableName)> {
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
        let level = heights.iter().all(|z| (z - TOP).abs() < 1e-9);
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
        (0.3137431443255298, -1.9752380209455087),
        (1.9755149545193895, -0.3119946545539747),
        (0.9071922428511546, 1.7824147201228708),
        (-1.4148393141071274, 1.4135875336380388),
        (-1.781611027588948, -0.9087695782614273),
    ];
    let hole = vec![
        (0.680394182138366, 1.3368110400921531),
        (-1.0611294855803455, 1.0601906502285292),
        (-1.336208270691711, -0.6815771836960705),
        (0.23530735824414734, -1.4814285157091316),
        (1.4816362158895422, -0.233995990915481),
    ];
    let plug = vec![
        (-0.45162165254490183, 0.4760031971622567),
        (-0.4910099400994604, -0.1604173920487642),
        (0.1096275323547195, -0.5790291580578009),
        (0.6471417509511108, -0.18340446763097773),
        (0.3324899193147605, 0.4334594619108164),
    ];
    let plate = vec![(-1.2, -3.0), (3.0, -3.0), (3.0, 1.2), (-1.2, 1.2)];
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
    let (doc, plug) = prism(doc, plug, TOP);
    let (doc, plug) = against(doc, blank, plug, &still);
    let (doc, plate) = prism(doc, plate, 2.0 * TOP);
    let (doc, plate) = against(doc, blank, plate, &sunk(TOP));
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
    let [(_, plate_top)] = &tops(&run, plate)[..] else {
        panic!("the plate has one top");
    };
    let [(5, plug_top)] = &tops(&run, plug)[..] else {
        panic!("the plug has one top, of five corners");
    };
    for (at, (lump, node)) in met.into_iter().enumerate() {
        assert_eq!(
            tops(&run, lump).len(),
            2,
            "{at}: the frame's top and the plug's"
        );
        let named = tops(&run, node);
        let of_plug: Vec<_> = named.iter().filter(|(_, n)| cites(n, plug_top)).collect();
        let [(5, name)] = of_plug[..] else {
            panic!("{at}: one face of five corners is the plug's top: {named:#?}");
        };
        assert!(
            cites(name, plate_top),
            "{at}: not the plate's too: {name:?}"
        );
    }
}
