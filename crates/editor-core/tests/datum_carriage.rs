//! **A datum decides nothing alone** (D10 `[placement.datums]`): it
//! mints its turn deciding only the pole over the session box, and each
//! reader decides the turn where it uses it. A read through the datum's
//! roll (its whole frame, a profile drawn on it) decides it over the
//! reader's own points; a read of its `z` axis, `xy` plane or origin, at
//! the datum's origin.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use crate::fixture::{self, ang, len};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{
    CapEnd, Coord, DrawnOn, Evaluation, LoopProgram, Mate, MateFault, Node, NodeErrorKind,
    NodeResult, Operand, Orientation, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg,
    SignedAxis, TargetAxis, VarId,
};
use geom_core::Tol;

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &editor_core::EvalOptions::default())
}

/// A `2 × 2 × 1` box on its own `xy`, its copy in the world spun `tilt`
/// about `x` and slid up `z` so its top cap stands about `height` from
/// the origin: the document, the box and its copy.
fn tilted_block(tilt: f64, height: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("datum_carriage_block", Tol::witness());
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])
                    .expect("finite corners"),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
        },
    );
    let (doc, copy) = fixture::in_world_by(
        doc,
        body,
        vec![
            (Coord::Spin(Some(TargetAxis::X)), ang(tilt)),
            (Coord::Spin(Some(TargetAxis::Y)), ang(0.0)),
            (Coord::Spin(Some(TargetAxis::Z)), ang(0.0)),
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::slide(TargetAxis::Z), len(height - 1.0)),
        ],
    );
    (doc, body, copy)
}

/// A world datum mated flush on `end` of `body`'s copy under `orient`,
/// its every value zero: the document and the datum.
fn datum_on(
    doc: ProfileDoc,
    (body, copy): (RecipeNodeId, RecipeNodeId),
    end: CapEnd,
    orient: Orientation,
) -> (ProfileDoc, RecipeNodeId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let cap = Operand::select(
        editor_core::BodyRead::plain(Operand::from(copy)),
        vec![fixture::fname(body, RoleSeg::Cap(end))],
    );
    let mate = Mate {
        on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
        to: fixture::plane(cap).into(),
        orient,
    };
    let (doc, _) = fixture::mated(doc, datum, mate, &[]);
    (doc, datum)
}

/// The orientation `x: +x, z: −z`: backwards on a top cap, whose
/// outward normal is about `+z`.
fn backwards() -> Orientation {
    Orientation::new(SignedAxis::PlusX, SignedAxis::MinusZ).expect("two axes")
}

/// A square of side `side` drawn on `datum`'s frame and extruded `side`:
/// the document, the profile and the boss.
fn boss_on(
    doc: ProfileDoc,
    datum: RecipeNodeId,
    side: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)])
                    .expect("finite corners"),
            ],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(own),
                faces: Vec::new(),
            }),
        }),
    );
    let (doc, boss) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(side),
        },
    );
    (doc, profile, boss)
}

/// A cube of side `side` resting its start cap on `to`, under the
/// identity orientation, its every value zero: the document and the
/// cube's placement.
fn cube_on(doc: ProfileDoc, to: RoleRead<Operand>, side: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, outline) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (side, 0.0),
            (side, side),
            (0.0, side),
        ]])),
    );
    let (doc, source) = fixture::insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(side),
        },
    );
    let (doc, placement) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(source))),
    );
    let start = Operand::select(
        Operand::from(source),
        vec![fixture::fname(source, RoleSeg::Cap(CapEnd::Start))],
    );
    let mate = Mate {
        on: fixture::plane(start).into(),
        to,
        orient: Orientation::IDENTITY,
    };
    let (doc, _) = fixture::mated(doc, placement, mate, &[]);
    (doc, placement)
}

/// `node`'s result: `Ok` where it built, its refusal, or `None` where it
/// never ran for a refused input.
fn outcome(ev: &Evaluation<f64>, node: RecipeNodeId) -> Result<(), Option<&NodeErrorKind>> {
    match ev.nodes.get(&node) {
        Some(NodeResult::Ok(_)) => Ok(()),
        Some(NodeResult::Failed(refused)) => Err(Some(&refused.kind)),
        Some(NodeResult::Poisoned { .. }) => Err(None),
        other => panic!("{node:?} runs: {other:?}"),
    }
}

/// Whether `refused` is `datum`'s mate refusing backwards.
fn datum_backwards(refused: &NodeErrorKind, datum: RecipeNodeId) -> bool {
    matches!(
        refused,
        NodeErrorKind::Mate(fault)
            if matches!(**fault, MateFault::Backwards { mate, .. } if mate.placement == datum)
    )
}

/// The edge of the least turn's band over `arm`: its pole verdict's or
/// its conditioning's, whichever is wider.
fn band(arm: f64) -> f64 {
    let tol = Tol::witness();
    (tol.k() * tol.eps() / arm).max(geom_core::test_support::least_turn_band_edge(tol, arm))
}

/// **A wide boss drawn on a near-pole datum refuses where the equal
/// cube placed on the face refuses, and a small one builds**: a read of
/// the datum's whole frame uses its roll at the reader's own points. The
/// datum stands flush on a top cap `10` from the origin, under the
/// backwards orientation, tilted between the bands of a unit boss (its
/// arm under `63`: its reach, the frame's origin and the cap's) and of a
/// cube of side `500` placed on the cap (`500·√3 + 10`). The datum
/// itself decides its pole over the session box alone, so it lands.
#[test]
fn a_boss_on_a_near_pole_datum_is_decided_over_its_own_points() {
    let height = 10.0;
    let (small, cube) = (
        2.0 * (2f64.sqrt() + 3.0 * height),
        500.0 * 3f64.sqrt() + height,
    );
    assert!(
        1.5 * band(small) < band(cube),
        "FIXTURE: the unit boss's band {} sits inside the cube's {}",
        band(small),
        band(cube)
    );
    let tilt = (band(small) * band(cube)).sqrt();
    let (doc, body, copy) = tilted_block(tilt, height);
    let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
    let (doc, _, wide) = boss_on(doc, datum, 500.0);
    let (doc, _, unit) = boss_on(doc, datum, 1.0);
    let ev = eval(&doc);
    let (got, small) = (outcome(&ev, datum), outcome(&ev, unit));
    assert!(got.is_ok(), "the datum lands at tilt {tilt}: {got:?}");
    assert!(
        small.is_ok(),
        "the unit boss builds at tilt {tilt}: {small:?}"
    );
    let refused = match outcome(&ev, wide) {
        Err(Some(refused)) => refused,
        // The profile refused first, its loops already past the band.
        Err(None) => ev
            .nodes
            .values()
            .find_map(|r| match r {
                NodeResult::Failed(f) if datum_backwards(&f.kind, datum) => Some(&f.kind),
                _ => None,
            })
            .expect("a refused input"),
        Ok(()) => panic!("the wide boss builds at tilt {tilt}"),
    };
    assert!(
        datum_backwards(refused, datum),
        "the wide boss refuses the datum backwards at tilt {tilt}: {refused:?}"
    );
    // The equal cube placed on the face directly.
    let (doc, body, copy) = tilted_block(tilt, height);
    let cap = Operand::select(
        editor_core::BodyRead::plain(Operand::from(copy)),
        vec![fixture::fname(body, RoleSeg::Cap(CapEnd::End))],
    );
    let (direct, placed) = cube_on_oriented(doc, fixture::plane(cap).into(), 500.0, backwards());
    let ev = eval(&direct);
    let got = outcome(&ev, placed);
    assert!(
        matches!(got, Err(Some(NodeErrorKind::Mate(f))) if matches!(**f, MateFault::Backwards { .. })),
        "the equal cube placed on the face refuses backwards at tilt {tilt}: {got:?}"
    );
}

/// [`cube_on`] under `orient`, its cube's own `xy` mated flush (its
/// start cap flipped, as a face's chart mates one).
fn cube_on_oriented(
    doc: ProfileDoc,
    to: RoleRead<Operand>,
    side: f64,
    orient: Orientation,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, outline) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (side, 0.0),
            (side, side),
            (0.0, side),
        ]])),
    );
    let (doc, source) = fixture::insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(side),
        },
    );
    let (doc, placement) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(source))),
    );
    let start = Operand::select(
        Operand::from(source),
        vec![fixture::fname(source, RoleSeg::Cap(CapEnd::Start))],
    );
    let mate = Mate {
        on: fixture::flip(fixture::plane(start)).into(),
        to,
        orient,
    };
    let (doc, _) = fixture::mated(doc, placement, mate, &[]);
    (doc, placement)
}

/// **A read of a near-pole datum's `xy` plane is decided at the
/// datum's origin, whatever the reader's reach**: a cube of side `500`
/// rests on the plane. At a tilt inside the band over the datum's own
/// arm (the cap's `10` from the origin) it refuses the datum backwards,
/// though the datum, deciding its pole over the session box alone,
/// lands; at a tilt past that band and inside the cube's own reach's, it
/// builds where a boss of its size drawn on the frame refuses.
#[test]
fn a_read_of_a_datums_xy_plane_is_decided_at_its_origin() {
    let height = 10.0;
    let session = 3f64.sqrt() * geom_core::Lever::<f64>::session_box().length();
    let tol = Tol::witness();
    let at_origin = 3.0 * height;
    let (inside, past) = (
        (tol.k() * tol.eps() / session * band(at_origin)).sqrt(),
        (band(at_origin) * band(500.0 * 3f64.sqrt())).sqrt(),
    );
    assert!(
        4.0 * tol.k() * tol.eps() / session < band(at_origin),
        "FIXTURE: the session box's pole sits inside the datum's own band"
    );
    for (tilt, lands) in [(inside, false), (past, true)] {
        let (doc, body, copy) = tilted_block(tilt, height);
        let (doc, datum) = datum_on(doc, (body, copy), CapEnd::End, backwards());
        let own = doc.output(datum, 0).expect("a datum defines its frame");
        let (doc, cube) = cube_on_oriented(
            doc,
            RoleRead::through(Operand::Var(own), PoseRole::Xy),
            500.0,
            Orientation::IDENTITY,
        );
        let (doc, _, wide) = boss_on(doc, datum, 500.0);
        let ev = eval(&doc);
        let got = outcome(&ev, datum);
        assert!(got.is_ok(), "the datum lands at tilt {tilt}: {got:?}");
        match outcome(&ev, cube) {
            Ok(()) => assert!(
                lands,
                "the cube builds inside the datum's band, tilt {tilt}"
            ),
            Err(Some(refused)) => assert!(
                !lands && datum_backwards(refused, datum),
                "the cube refuses the datum backwards inside its band alone, tilt {tilt}: \
                 {refused:?}"
            ),
            Err(None) => panic!("the cube's inputs ran at tilt {tilt}"),
        }
        assert!(
            outcome(&ev, wide).is_err(),
            "a boss of the cube's size on the frame refuses at tilt {tilt}"
        );
    }
}

/// **A datum flush on a face through its space's origin carries what
/// reads it**: the box's start cap at `z = 0`, unturned. A cube rested
/// on its `xy` plane uses its turn at the datum's origin, where it moves
/// no point (its arm is zero), and a boss drawn on its frame decides it
/// over the boss's own points: both build. The orientation `x: +x,
/// z: −z` is the nearest one on a cap facing `−z`.
#[test]
fn a_datum_flush_on_a_cap_at_the_origin_carries_its_readers() {
    let (doc, body, copy) = tilted_block(0.0, 1.0);
    let (doc, datum) = datum_on(doc, (body, copy), CapEnd::Start, backwards());
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let (doc, cube) = cube_on(doc, RoleRead::through(Operand::Var(own), PoseRole::Xy), 1.0);
    let (doc, profile, boss) = boss_on(doc, datum, 0.5);
    let ev = eval(&doc);
    for (what, node) in [
        ("datum", datum),
        ("cube", cube),
        ("profile", profile),
        ("boss", boss),
    ] {
        let got = outcome(&ev, node);
        assert!(got.is_ok(), "the {what} builds: {got:?}");
    }
}
