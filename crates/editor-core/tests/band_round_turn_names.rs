//! **A corner with a round rim, through the document.** A half-disc plate,
//! drawn as an arc and its diameter and extruded, has its whole top rim
//! rounded or bevelled by name. Each of the two corners mints one
//! `Mitre { vertex }`, one `TurnFoot { vertex }` and one foot on the top;
//! a replay names every entity alike, and so does the document after an
//! edit of the size, whose body is the one the kernel builds at that size.
//! An edit past the size where the two bands come apart refuses at the
//! node, and an edit back builds again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use crate::fixture::{insert, len, scl, table};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, CapEnd, DocEdit, EntityKind, EvalOptions, Evaluation, LoopProgram, Node,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg,
    SlotId, StableName, apply,
};
use geom_core::Tol;

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// The names that `node` minted and `keep` selects, sorted.
fn named(ev: &Evaluation<f64>, node: RecipeNodeId, keep: fn(&RoleSeg) -> bool) -> Vec<StableName> {
    let mut v: Vec<StableName> = table(ev, node)
        .iter()
        .filter(|(n, _)| n.node == node && n.path.first().is_some_and(keep))
        .map(|(n, _)| n.clone())
        .collect();
    v.sort();
    v
}

/// The volume that `node`'s body holds is `truth`, within its certified pad.
fn holds(what: &str, ev: &Evaluation<f64>, node: RecipeNodeId, truth: f64) {
    let tol = Tol::witness();
    let v = ev.usable(node).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let body = v.payload.output_body(0).expect("one body").body().clone();
    let m = topo::mass_properties(
        &topo::test_support::finished("the blended plate", body, tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("certified volume")
    .enclosure;
    assert!(m.volume_pad < 1e-6 + 100.0 * tol.eps(), "{what}: {m:?}");
    assert!(
        (m.volume - truth).abs() < m.volume_pad + 1e-9,
        "{what}: {} against {truth}, ±{}",
        m.volume,
        m.volume_pad
    );
}

/// The section of the half disc of radius 1 with both its sides moved in
/// by `g`: the segment of the disc of radius `1 − g` above `y = g`.
fn section(g: f64) -> f64 {
    let r = 1.0 - g;
    r * r * (g / r).acos() - g * (r * r - g * g).sqrt()
}

/// What the plate, 1 high, keeps, by Simpson's rule over the ball's angle
/// or the bevel's depth.
fn kept(chamfer: bool, size: f64) -> f64 {
    const N: u32 = 800;
    let (b, f): (f64, Box<dyn Fn(f64) -> f64>) = if chamfer {
        (size, Box::new(section))
    } else {
        (
            FRAC_PI_2,
            Box::new(move |t: f64| section(size * (1.0 - t.sin())) * size * t.sin()),
        )
    };
    let h = b / f64::from(N);
    let inner: f64 = (1..N)
        .map(|i| f(f64::from(i) * h) * if i % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    section(0.0) * (1.0 - size) + (f(0.0) + inner + f(b)) * h / 3.0
}

#[test]
fn a_half_discs_corners_are_named_and_keep_their_names_across_an_edit() {
    let doc = ProfileDoc::empty_derived("band_round_turn_names", Tol::witness());
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start([len(-1.0), len(0.0)].into()),
        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), len(0.0)].into())),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Start,
            b: scl(1.0),
        }),
    ]);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, plate) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let rim: Vec<StableName> = table(&run(&doc), plate)
        .iter()
        .filter(|(n, _)| {
            n.kind == EntityKind::Edge
                && matches!(n.path.first(), Some(RoleSeg::RimEdge(CapEnd::End, _)))
        })
        .map(|(n, _)| n.clone())
        .collect();
    assert_eq!(rim.len(), 2, "the top's arc and its diameter: {rim:?}");
    for chamfer in [false, true] {
        let node = if chamfer {
            Node::chamfer(plate, len(0.1), rim.clone())
        } else {
            Node::fillet(plate, len(0.1), rim.clone())
        };
        let (doc, blend) = insert(doc.clone(), node);
        let ev = run(&doc);
        for (what, keep) in [
            (
                "a mitre",
                (|s| matches!(s, RoleSeg::Mitre { .. })) as fn(&RoleSeg) -> bool,
            ),
            ("a turn foot", |s| matches!(s, RoleSeg::TurnFoot { .. })),
            ("a foot on the top", |s| {
                matches!(s, RoleSeg::FootVertex { .. })
            }),
        ] {
            let mut here = named(&ev, blend, keep);
            here.dedup();
            assert_eq!(here.len(), 2, "chamfer {chamfer}: {what} at each corner");
        }
        let all = named(&ev, blend, |_| true);
        assert_eq!(all, named(&run(&doc), blend, |_| true), "a replay's names");
        holds("as first built", &ev, blend, kept(chamfer, 0.1));

        let resized = |doc: &ProfileDoc, size: f64| {
            apply(
                doc,
                &DocEdit::SetParam {
                    node: blend,
                    slot: if chamfer {
                        SlotId::ChamferDistance
                    } else {
                        SlotId::Radius
                    },
                    value: len(size).into(),
                    fresh: Vec::new(),
                },
                Tol::witness(),
            )
            .expect("the size edit applies")
            .doc
        };
        let grown = resized(&doc, 0.3);
        let ev = run(&grown);
        assert_eq!(
            all,
            named(&ev, blend, |_| true),
            "chamfer {chamfer}: the names after the size edit"
        );
        holds("after the size edit", &ev, blend, kept(chamfer, 0.3));

        let past = resized(&grown, 0.6);
        let refused = format!("{:?}", run(&past).node_error(blend));
        assert!(refused.contains("BandsApart"), "0.6 at R = 1: {refused}");
        let back = run(&resized(&past, 0.1));
        assert_eq!(all, named(&back, blend, |_| true), "the names, back at 0.1");
    }
}
